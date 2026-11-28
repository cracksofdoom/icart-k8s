package main

import (
	"context"
	"encoding/json"
	"errors"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	"github.com/go-chi/chi/v5"
	"github.com/google/uuid"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/twmb/franz-go/pkg/kgo"
)

type envelope struct {
	EventID   uuid.UUID       `json:"event_id"`
	EventType string          `json:"event_type"`
	Data      json.RawMessage `json:"data"`
}

func main() {
	if len(os.Args) == 2 && os.Args[1] == "--healthcheck" {
		response, err := (&http.Client{Timeout: 2 * time.Second}).Get("http://127.0.0.1:3007/readyz")
		if err != nil || response.StatusCode != 200 {
			os.Exit(1)
		}
		_ = response.Body.Close()
		return
	}
	logger := slog.New(slog.NewJSONHandler(os.Stdout, nil))
	dbURL, brokers := os.Getenv("DATABASE_URL"), os.Getenv("KAFKA_BROKERS")
	if dbURL == "" || brokers == "" {
		logger.Error("DATABASE_URL and KAFKA_BROKERS are required")
		os.Exit(1)
	}
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()
	pool, err := pgxpool.New(ctx, dbURL)
	if err != nil {
		logger.Error("database setup failed", "error", err)
		os.Exit(1)
	}
	defer pool.Close()
	if err := pool.Ping(ctx); err != nil {
		logger.Error("database unavailable", "error", err)
		os.Exit(1)
	}
	if len(os.Args) == 2 && os.Args[1] == "--migrate" {
		sql, err := os.ReadFile("migrations/000001_init.up.sql")
		if err == nil {
			_, err = pool.Exec(ctx, string(sql))
		}
		if err != nil {
			logger.Error("migration failed", "error", err)
			os.Exit(1)
		}
		return
	}
	client, err := kgo.NewClient(kgo.SeedBrokers(strings.Split(brokers, ",")...), kgo.ConsumerGroup("icart-notification-v1"), kgo.ConsumeTopics("order-order-confirmed", "order-order-cancelled", "payment-payment-failed", "order.order.confirmed", "order.order.cancelled", "payment.payment.failed"), kgo.DisableAutoCommit())
	if err != nil {
		logger.Error("kafka setup failed", "error", err)
		os.Exit(1)
	}
	defer client.Close()
	go consume(ctx, client, pool, logger)
	r := chi.NewRouter()
	r.Get("/healthz", func(w http.ResponseWriter, _ *http.Request) { w.WriteHeader(200) })
	r.Get("/readyz", func(w http.ResponseWriter, req *http.Request) {
		if pool.Ping(req.Context()) != nil {
			http.Error(w, "database unavailable", 503)
			return
		}
		w.WriteHeader(200)
	})
	addr := os.Getenv("BIND_ADDR")
	if addr == "" {
		addr = ":3007"
	}
	server := &http.Server{Addr: addr, Handler: r, ReadHeaderTimeout: 5 * time.Second}
	go func() {
		<-ctx.Done()
		shutdown, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		_ = server.Shutdown(shutdown)
	}()
	logger.Info("notification listening", "address", addr)
	if err := server.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
		logger.Error("server failed", "error", err)
		os.Exit(1)
	}
}

func consume(ctx context.Context, client *kgo.Client, pool *pgxpool.Pool, logger *slog.Logger) {
	for ctx.Err() == nil {
		fetches := client.PollFetches(ctx)
		if err := fetches.Err(); err != nil {
			if ctx.Err() != nil {
				return
			}
			logger.Error("notification fetch failed", "error", err)
			time.Sleep(time.Second)
			continue
		}
		fetches.EachRecord(func(record *kgo.Record) {
			var err error
			for attempt := 1; attempt <= 5; attempt++ {
				err = deliver(ctx, pool, logger, record.Value, attempt)
				if err == nil {
					break
				}
				logger.Error("notification delivery failed", "error", err, "attempt", attempt)
				if attempt < 5 {
					select {
					case <-ctx.Done():
						return
					case <-time.After(time.Duration(1<<uint(attempt-1)) * time.Second):
					}
				}
			}
			if err != nil {
				for ctx.Err() == nil {
					result := client.ProduceSync(ctx, &kgo.Record{Topic: "notification-delivery-dead", Key: record.Key, Value: record.Value})
					if publishErr := result.FirstErr(); publishErr == nil {
						break
					} else {
						logger.Error("dead letter publish failed", "error", publishErr)
						select {
						case <-ctx.Done():
							return
						case <-time.After(time.Second):
						}
					}
				}
				if ctx.Err() != nil {
					return
				}
				logger.Error("notification moved to dead letter topic", "error", err)
			}
			if err := client.CommitRecords(ctx, record); err != nil {
				logger.Error("notification offset commit failed", "error", err)
			}
		})
	}
}

func deliver(ctx context.Context, pool *pgxpool.Pool, logger *slog.Logger, payload []byte, attempt int) error {
	var event envelope
	if err := json.Unmarshal(payload, &event); err != nil {
		return err
	}
	if event.EventID == uuid.Nil || event.EventType == "" || len(event.Data) == 0 {
		return errors.New("invalid event envelope")
	}
	tx, err := pool.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	var exists bool
	if err := tx.QueryRow(ctx, "SELECT EXISTS(SELECT 1 FROM deliveries WHERE event_id=$1)", event.EventID).Scan(&exists); err != nil {
		return err
	}
	if exists {
		return nil
	}
	// The local provider records delivery without sending external messages.
	logger.Info("stub notification delivered", "event_id", event.EventID, "event_type", event.EventType, "channel", "email")
	if _, err := tx.Exec(ctx, "INSERT INTO deliveries(event_id,event_type,channel,status,attempt_count,payload) VALUES($1,$2,'email','SENT',$3,$4)", event.EventID, event.EventType, attempt, payload); err != nil {
		return err
	}
	return tx.Commit(ctx)
}
