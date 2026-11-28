package order

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"math"
	"net/mail"
	"sort"
	"strings"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"icart/order-service/internal/outbox"
)

var ErrInvalid = errors.New("invalid order")
var ErrConflict = errors.New("idempotency key conflict")

type Service struct{ DB *pgxpool.Pool }

func (service Service) Create(ctx context.Context, userID uuid.UUID, key string, request CreateRequest) (View, error) {
	if userID == uuid.Nil || len(key) < 8 || len(key) > 128 || len(request.Items) == 0 || len(request.Items) > 100 {
		return View{}, ErrInvalid
	}
	address, err := mail.ParseAddress(request.Email)
	if err != nil || address.Address != request.Email || len(request.Email) > 254 || len(request.Phone) > 24 {
		return View{}, ErrInvalid
	}
	digits := strings.Map(func(r rune) rune {
		if r >= '0' && r <= '9' {
			return r
		}
		return -1
	}, request.Phone)
	digits = strings.TrimPrefix(digits, "00")
	if strings.HasPrefix(digits, "2560") {
		digits = "256" + digits[4:]
	} else if strings.HasPrefix(digits, "0") {
		digits = "256" + digits[1:]
	} else if !strings.HasPrefix(digits, "256") {
		digits = "256" + digits
	}
	if len(digits) != 12 || !strings.HasPrefix(digits, "256") {
		return View{}, ErrInvalid
	}
	prefix := digits[3:6]
	if !(prefix >= "760" && prefix <= "789" || prefix >= "310" && prefix <= "319" || prefix >= "390" && prefix <= "399" || prefix >= "700" && prefix <= "705" || prefix >= "750" && prefix <= "759") {
		return View{}, ErrInvalid
	}
	request.Phone = "+" + digits
	sort.Slice(request.Items, func(i, j int) bool { return request.Items[i].ProductID.String() < request.Items[j].ProductID.String() })
	for i, item := range request.Items {
		if item.ProductID == uuid.Nil || item.Quantity < 1 || item.Quantity > 1_000_000 || (i > 0 && item.ProductID == request.Items[i-1].ProductID) {
			return View{}, ErrInvalid
		}
	}
	encoded, err := json.Marshal(request)
	if err != nil {
		return View{}, err
	}
	hash := sha256.Sum256(encoded)
	tx, err := service.DB.Begin(ctx)
	if err != nil {
		return View{}, err
	}
	defer tx.Rollback(ctx)
	id, priorHash, err := ByKey(ctx, tx, userID, key)
	if err == nil {
		if !bytes.Equal(hash[:], priorHash) {
			return View{}, ErrConflict
		}
		return ByID(ctx, service.DB, id)
	}
	if !errors.Is(err, pgx.ErrNoRows) {
		return View{}, err
	}
	id, err = uuid.NewV7()
	if err != nil {
		return View{}, err
	}
	view := View{ID: id, UserID: userID, State: "PENDING", Phone: request.Phone, Email: request.Email, Items: make([]Item, 0, len(request.Items))}
	for _, entry := range request.Items {
		name, price, currency, err := Price(ctx, tx, entry.ProductID)
		if errors.Is(err, pgx.ErrNoRows) {
			return View{}, ErrInvalid
		}
		if err != nil {
			return View{}, err
		}
		if view.Currency == "" {
			view.Currency = currency
		} else if view.Currency != currency {
			return View{}, ErrInvalid
		}
		if price < 0 || price > math.MaxInt64/entry.Quantity {
			return View{}, ErrInvalid
		}
		line := price * entry.Quantity
		if view.TotalMinor > math.MaxInt64-line {
			return View{}, ErrInvalid
		}
		view.TotalMinor += line
		view.Items = append(view.Items, Item{ProductID: entry.ProductID, Name: name, PriceMinor: price, Quantity: entry.Quantity})
	}
	if view.Currency != "UGX" || view.TotalMinor < 500 || view.TotalMinor > 10_000_000 {
		return View{}, ErrInvalid
	}
	if err := Insert(ctx, tx, view, key, hash[:]); err != nil {
		return View{}, err
	}
	if err := outbox.Write(ctx, tx, id, "order.order.created.v1", map[string]any{"order_id": id, "user_id": userID, "total_minor": view.TotalMinor, "currency": view.Currency}); err != nil {
		return View{}, err
	}
	if err := outbox.Audit(ctx, tx, id, "PENDING"); err != nil {
		return View{}, err
	}
	if err := tx.Commit(ctx); err != nil {
		return View{}, err
	}
	return view, nil
}
