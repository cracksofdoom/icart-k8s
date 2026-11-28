package outbox

import (
	"context"
	"encoding/json"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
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

func Write(ctx context.Context, tx pgx.Tx, orderID uuid.UUID, eventType string, data any) error {
	id, err := uuid.NewV7()
	if err != nil {
		return err
	}
	envelope := Envelope{EventID: id, EventType: eventType, OccurredAt: time.Now().UTC().Format(time.RFC3339Nano), Producer: "order-service", CorrelationID: orderID, Data: data}
	encoded, err := json.Marshal(envelope)
	if err != nil {
		return err
	}
	_, err = tx.Exec(ctx, "INSERT INTO outbox(id,aggregate_id,event_type,payload) VALUES($1,$2,$3,$4)", id, orderID, eventType, encoded)
	return err
}

func Audit(ctx context.Context, tx pgx.Tx, orderID uuid.UUID, action string) error {
	id, err := uuid.NewV7()
	if err != nil {
		return err
	}
	_, err = tx.Exec(ctx, "INSERT INTO audit_log(id,order_id,action) VALUES($1,$2,$3)", id, orderID, action)
	return err
}
