package events

import (
	"context"
	"encoding/json"
	"errors"
	"log/slog"
	"strings"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/twmb/franz-go/pkg/kgo"
)

type catalogEvent struct {
	EventID    uuid.UUID `json:"event_id"`
	EventType  string    `json:"event_type"`
	OccurredAt time.Time `json:"occurred_at"`
	Data       struct {
		ProductID  uuid.UUID `json:"product_id"`
		Name       string    `json:"name"`
		PriceMinor int64     `json:"price_minor"`
		Currency   string    `json:"currency"`
	} `json:"data"`
}

func ConsumeCatalog(ctx context.Context, pool *pgxpool.Pool, brokers string, logger *slog.Logger) {
	client, err := kgo.NewClient(kgo.SeedBrokers(strings.Split(brokers, ",")...), kgo.ConsumerGroup("icart-order-catalog-v1"), kgo.ConsumeTopics("catalog-product-created", "catalog-product-updated", "catalog.product.created", "catalog.product.updated"), kgo.DisableAutoCommit())
	if err != nil {
		logger.Error("catalog consumer setup failed", "error", err)
		return
	}
	defer client.Close()
	for ctx.Err() == nil {
		fetches := client.PollFetches(ctx)
		if err := fetches.Err(); err != nil {
			if ctx.Err() != nil {
				return
			}
			logger.Error("catalog fetch failed", "error", err)
			time.Sleep(time.Second)
			continue
		}
		fetches.EachRecord(func(record *kgo.Record) {
			for ctx.Err() == nil {
				if err := applyCatalogEvent(ctx, pool, record.Value); err != nil {
					logger.Error("catalog event failed", "error", err)
					select {
					case <-ctx.Done():
						return
					case <-time.After(time.Second):
					}
					continue
				}
				break
			}
			if ctx.Err() != nil {
				return
			}
			if err := client.CommitRecords(ctx, record); err != nil {
				logger.Error("catalog offset commit failed", "error", err)
			}
		})
	}
}

func applyCatalogEvent(ctx context.Context, pool *pgxpool.Pool, payload []byte) error {
	var event catalogEvent
	if err := json.Unmarshal(payload, &event); err != nil {
		return err
	}
	if event.EventID == uuid.Nil || event.OccurredAt.IsZero() || event.Data.ProductID == uuid.Nil || event.Data.Name == "" || event.Data.PriceMinor < 0 || len(event.Data.Currency) != 3 {
		return errors.New("invalid catalog event")
	}
	if event.EventType != "catalog.product.created.v1" && event.EventType != "catalog.product.updated.v1" {
		return errors.New("unexpected catalog event")
	}
	tx, err := pool.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	var inserted uuid.UUID
	err = tx.QueryRow(ctx, "INSERT INTO processed_messages(event_id) VALUES($1) ON CONFLICT DO NOTHING RETURNING event_id", event.EventID).Scan(&inserted)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil
	}
	if err != nil {
		return err
	}
	_, err = tx.Exec(ctx, "INSERT INTO product_replica(product_id,name,price_minor,currency,last_event_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(product_id) DO UPDATE SET name=EXCLUDED.name,price_minor=EXCLUDED.price_minor,currency=EXCLUDED.currency,last_event_at=EXCLUDED.last_event_at,updated_at=now() WHERE product_replica.last_event_at IS NULL OR product_replica.last_event_at <= EXCLUDED.last_event_at", event.Data.ProductID, event.Data.Name, event.Data.PriceMinor, strings.ToUpper(event.Data.Currency), event.OccurredAt)
	if err != nil {
		return err
	}
	return tx.Commit(ctx)
}
