package saga

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"strings"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"icart/order-service/internal/order"
	"icart/order-service/internal/outbox"
)

type work struct {
	ID         uuid.UUID
	State      string
	TotalMinor int64
	Currency   string
	PaymentID  uuid.UUID
	Phone      string
	Email      string
}
type client struct {
	http                            *http.Client
	inventoryURL, paymentURL, token string
}

func Run(ctx context.Context, pool *pgxpool.Pool, inventoryURL, paymentURL, token string, logger *slog.Logger) {
	c := client{http: &http.Client{Timeout: 5 * time.Second}, inventoryURL: strings.TrimRight(inventoryURL, "/"), paymentURL: strings.TrimRight(paymentURL, "/"), token: token}
	ticker := time.NewTicker(time.Second)
	defer ticker.Stop()
	for {
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
			job, err := claim(ctx, pool)
			if errors.Is(err, pgx.ErrNoRows) {
				continue
			}
			if err != nil {
				logger.Error("saga claim failed", "error", err)
				continue
			}
			if err := c.process(ctx, pool, job); err != nil {
				logger.Error("saga step failed", "order_id", job.ID, "state", job.State, "error", err)
				postpone(ctx, pool, job.ID)
			}
		}
	}
}

func claim(ctx context.Context, pool *pgxpool.Pool) (work, error) {
	var job work
	err := pool.QueryRow(ctx, `UPDATE orders SET processing_until=now()+interval '30 seconds'
        WHERE id=(SELECT id FROM orders WHERE state IN ('PENDING','STOCK_RESERVED','PAID') AND (processing_until IS NULL OR processing_until<now()) ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1)
        RETURNING id,state,total_minor,currency,COALESCE(payment_id,'00000000-0000-0000-0000-000000000000'::uuid),COALESCE(phone,''),COALESCE(email,'')`).Scan(&job.ID, &job.State, &job.TotalMinor, &job.Currency, &job.PaymentID, &job.Phone, &job.Email)
	return job, err
}

func postpone(ctx context.Context, pool *pgxpool.Pool, id uuid.UUID) {
	_, _ = pool.Exec(ctx, "UPDATE orders SET processing_until=now()+interval '5 seconds' WHERE id=$1", id)
}

func transition(ctx context.Context, pool *pgxpool.Pool, id uuid.UUID, from, to string, paymentID uuid.UUID) error {
	tx, err := pool.Begin(ctx)
	if err != nil {
		return err
	}
	defer tx.Rollback(ctx)
	var current string
	if err := tx.QueryRow(ctx, "SELECT state FROM orders WHERE id=$1 FOR UPDATE", id).Scan(&current); err != nil {
		return err
	}
	if current != from {
		return fmt.Errorf("expected %s, got %s", from, current)
	}
	_, err = tx.Exec(ctx, "UPDATE orders SET state=$2,payment_id=CASE WHEN $3::uuid='00000000-0000-0000-0000-000000000000' THEN payment_id ELSE $3 END,processing_until=NULL,updated_at=now() WHERE id=$1", id, to, paymentID)
	if err != nil {
		return err
	}
	eventType := "order.order." + strings.ToLower(to) + ".v1"
	var email, phone string
	if err := tx.QueryRow(ctx, "SELECT COALESCE(email,''),COALESCE(phone,'') FROM orders WHERE id=$1", id).Scan(&email, &phone); err != nil {
		return err
	}
	if err := outbox.Write(ctx, tx, id, eventType, map[string]any{"order_id": id, "state": to, "email": email, "phone": phone}); err != nil {
		return err
	}
	if err := outbox.Audit(ctx, tx, id, to); err != nil {
		return err
	}
	return tx.Commit(ctx)
}

func (c client) call(ctx context.Context, base, path, key string, body any, out any) (int, error) {
	var payload []byte
	var err error
	if body != nil {
		payload, err = json.Marshal(body)
		if err != nil {
			return 0, err
		}
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, base+path, bytes.NewReader(payload))
	if err != nil {
		return 0, err
	}
	req.Header.Set("X-Internal-Token", c.token)
	req.Header.Set("Content-Type", "application/json")
	if key != "" {
		req.Header.Set("Idempotency-Key", key)
	}
	response, err := c.http.Do(req)
	if err != nil {
		return 0, err
	}
	defer response.Body.Close()
	if response.StatusCode >= 200 && response.StatusCode < 300 && out != nil {
		if err := json.NewDecoder(io.LimitReader(response.Body, 64<<10)).Decode(out); err != nil {
			return response.StatusCode, err
		}
	}
	return response.StatusCode, nil
}

func (c client) process(ctx context.Context, pool *pgxpool.Pool, job work) error {
	switch job.State {
	case "PENDING":
		view, err := order.ByID(ctx, pool, job.ID)
		if err != nil {
			return err
		}
		items := make([]map[string]any, 0, len(view.Items))
		for _, item := range view.Items {
			items = append(items, map[string]any{"product_id": item.ProductID, "quantity": item.Quantity})
		}
		status, err := c.call(ctx, c.inventoryURL, "/api/v1/inventory/reservations", "", map[string]any{"order_id": job.ID, "items": items}, nil)
		if err != nil {
			return err
		}
		if status == 409 || status == 404 {
			return transition(ctx, pool, job.ID, "PENDING", "FAILED", uuid.Nil)
		}
		if status < 200 || status >= 300 {
			return fmt.Errorf("reserve returned %d", status)
		}
		return transition(ctx, pool, job.ID, "PENDING", "STOCK_RESERVED", uuid.Nil)
	case "STOCK_RESERVED":
		if job.Phone == "" || job.Currency != "UGX" || job.TotalMinor < 500 || job.TotalMinor > 10_000_000 {
			status, err := c.call(ctx, c.inventoryURL, "/api/v1/inventory/reservations/"+job.ID.String()+"/release", "", nil, nil)
			if err != nil || status < 200 || status >= 300 {
				return fmt.Errorf("legacy order stock release failed: status %d: %w", status, err)
			}
			return transition(ctx, pool, job.ID, "STOCK_RESERVED", "CANCELLED", uuid.Nil)
		}
		var response struct {
			Data struct {
				ID     uuid.UUID `json:"id"`
				Status string    `json:"status"`
			} `json:"data"`
		}
		status, err := c.call(ctx, c.paymentURL, "/api/v1/payments/intents", "order-"+job.ID.String(), map[string]any{"order_id": job.ID, "amount_minor": job.TotalMinor, "currency": job.Currency, "phone": job.Phone}, &response)
		if err != nil {
			return err
		}
		if status < 200 || status >= 300 {
			return fmt.Errorf("charge returned %d", status)
		}
		if response.Data.Status == "failed" {
			status, err = c.call(ctx, c.inventoryURL, "/api/v1/inventory/reservations/"+job.ID.String()+"/release", "", nil, nil)
			if err != nil || status < 200 || status >= 300 {
				return fmt.Errorf("stock release failed: status %d: %w", status, err)
			}
			return transition(ctx, pool, job.ID, "STOCK_RESERVED", "CANCELLED", uuid.Nil)
		}
		if response.Data.Status == "pending" {
			postpone(ctx, pool, job.ID)
			return nil
		}
		if response.Data.Status != "succeeded" || response.Data.ID == uuid.Nil {
			return errors.New("unexpected payment response")
		}
		return transition(ctx, pool, job.ID, "STOCK_RESERVED", "PAID", response.Data.ID)
	case "PAID":
		status, err := c.call(ctx, c.inventoryURL, "/api/v1/inventory/reservations/"+job.ID.String()+"/commit", "", nil, nil)
		if err != nil {
			return err
		}
		if status >= 200 && status < 300 {
			return transition(ctx, pool, job.ID, "PAID", "CONFIRMED", job.PaymentID)
		}
		return fmt.Errorf("stock commit returned %d", status)
	default:
		return errors.New("unknown saga state")
	}
}
