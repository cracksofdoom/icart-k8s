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

type Envelope struct {
	EventID       uuid.UUID `json:"event_id"`
	EventType     string    `json:"event_type"`
	OccurredAt    string    `json:"occurred_at"`
	Producer      string    `json:"producer"`
	CorrelationID uuid.UUID `json:"correlation_id"`
	TraceContext  *string   `json:"trace_context"`
	Data          any       `json:"data"`
}

type EventBus interface {
	Publish(context.Context, string, string, []byte) error
}

type KafkaBus struct{ Client *kgo.Client }

func NewKafkaBus(brokers string) (*KafkaBus, error) {
	client, err := kgo.NewClient(kgo.SeedBrokers(strings.Split(brokers, ",")...), kgo.RequiredAcks(kgo.AllISRAcks()))
	if err != nil {
		return nil, err
	}
	return &KafkaBus{Client: client}, nil
}

func (bus *KafkaBus) Publish(ctx context.Context, topic, key string, payload []byte) error {
	return bus.Client.ProduceSync(ctx, &kgo.Record{Topic: topic, Key: []byte(key), Value: payload}).FirstErr()
}

func (bus *KafkaBus) Close() { bus.Client.Close() }

func WriteOutbox(ctx context.Context, tx pgx.Tx, producer string, aggregateID, correlationID uuid.UUID, eventType string, data any) error {
	id, err := uuid.NewV7()
	if err != nil {
		return err
	}
	envelope := Envelope{EventID: id, EventType: eventType, OccurredAt: time.Now().UTC().Format(time.RFC3339Nano), Producer: producer, CorrelationID: correlationID, Data: data}
	encoded, err := json.Marshal(envelope)
	if err != nil {
		return err
	}
	_, err = tx.Exec(ctx, "INSERT INTO outbox(id,aggregate_id,event_type,payload) VALUES($1,$2,$3,$4)", id, aggregateID, eventType, encoded)
	return err
}

func Topic(eventType string) (string, error) {
	parts := strings.Split(eventType, ".")
	if len(parts) != 4 || parts[3] != "v1" {
		return "", errors.New("invalid event type")
	}
	return strings.NewReplacer(".", "-", "_", "-").Replace(strings.Join(parts[:3], ".")), nil
}

func RunRelay(ctx context.Context, pool *pgxpool.Pool, bus EventBus, logger *slog.Logger) {
	ticker := time.NewTicker(time.Second)
	defer ticker.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
			if err := relayOne(ctx, pool, bus); err != nil {
				logger.Error("outbox relay failed", "error", err)
			}
		}
	}
}

func relayOne(ctx context.Context, pool *pgxpool.Pool, bus EventBus) error {
	tx, err := pool.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	var id, aggregateID uuid.UUID
	var eventType string
	var payload []byte
	err = tx.QueryRow(ctx, "SELECT id,aggregate_id,event_type,payload FROM outbox WHERE published_at IS NULL ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1").Scan(&id, &aggregateID, &eventType, &payload)
	if errors.Is(err, pgx.ErrNoRows) {
		return nil
	}
	if err != nil {
		return err
	}
	topic, err := Topic(eventType)
	if err != nil {
		return err
	}
	if err := bus.Publish(ctx, topic, aggregateID.String(), payload); err != nil {
		return err
	}
	if _, err := tx.Exec(ctx, "UPDATE outbox SET published_at=now(),updated_at=now() WHERE id=$1", id); err != nil {
		return err
	}
	return tx.Commit(ctx)
}
