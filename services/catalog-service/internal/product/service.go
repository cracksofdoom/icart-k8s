package product

import (
	"context"
	"encoding/json"
	"errors"
	"log/slog"
	"math/rand"
	"strings"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/redis/go-redis/v9"
	"icart/common/events"
)

type Service struct {
	Repo   Repository
	Cache  *redis.Client
	Logger *slog.Logger
}

func valid(input WriteRequest) bool {
	return input.CategoryID != uuid.Nil && len(strings.TrimSpace(input.Name)) >= 2 && input.PriceMinor >= 0 && len(input.Currency) == 3
}

func (service Service) ByID(ctx context.Context, id uuid.UUID) (Product, error) {
	key := "catalog:product:" + id.String()
	value, err := service.Cache.Get(ctx, key).Bytes()
	if err == nil {
		var p Product
		if json.Unmarshal(value, &p) == nil {
			return p, nil
		}
	}
	if err != nil && !errors.Is(err, redis.Nil) {
		service.Logger.Warn("catalog cache read failed", "error", err)
	}
	p, err := service.Repo.ByID(ctx, id)
	if err != nil {
		return p, err
	}
	encoded, err := json.Marshal(p)
	if err == nil {
		if err := service.Cache.Set(ctx, key, encoded, time.Duration(60+rand.Intn(30))*time.Second).Err(); err != nil {
			service.Logger.Warn("catalog cache write failed", "error", err)
		}
	}
	return p, nil
}

func (service Service) Create(ctx context.Context, input WriteRequest) (Product, error) {
	if !valid(input) {
		return Product{}, errors.New("invalid product")
	}
	id, err := uuid.NewV7()
	if err != nil {
		return Product{}, err
	}
	p := Product{ID: id, CategoryID: input.CategoryID, Name: strings.TrimSpace(input.Name), Description: input.Description, PriceMinor: input.PriceMinor, Currency: strings.ToUpper(input.Currency)}
	tx, err := service.Repo.DB.Begin(ctx)
	if err != nil {
		return Product{}, err
	}
	defer tx.Rollback(ctx)
	if err := service.Repo.Create(ctx, tx, p); err != nil {
		return Product{}, err
	}
	if err := events.WriteOutbox(ctx, tx, "catalog-service", p.ID, p.ID, "catalog.product.created.v1", map[string]any{"product_id": p.ID, "name": p.Name, "price_minor": p.PriceMinor, "currency": p.Currency}); err != nil {
		return Product{}, err
	}
	return p, tx.Commit(ctx)
}

func (service Service) Update(ctx context.Context, id uuid.UUID, input WriteRequest) (Product, error) {
	if !valid(input) {
		return Product{}, errors.New("invalid product")
	}
	if _, err := service.Repo.ByID(ctx, id); err != nil {
		return Product{}, err
	}
	p := Product{ID: id, CategoryID: input.CategoryID, Name: strings.TrimSpace(input.Name), Description: input.Description, PriceMinor: input.PriceMinor, Currency: strings.ToUpper(input.Currency)}
	tx, err := service.Repo.DB.Begin(ctx)
	if err != nil {
		return Product{}, err
	}
	defer tx.Rollback(ctx)
	if err := service.Repo.Update(ctx, tx, p); err != nil {
		return Product{}, err
	}
	if err := events.WriteOutbox(ctx, tx, "catalog-service", p.ID, p.ID, "catalog.product.updated.v1", map[string]any{"product_id": p.ID, "name": p.Name, "price_minor": p.PriceMinor, "currency": p.Currency}); err != nil {
		return Product{}, err
	}
	if err := tx.Commit(ctx); err != nil {
		return Product{}, err
	}
	if err := service.Cache.Del(ctx, "catalog:product:"+id.String()).Err(); err != nil {
		service.Logger.Warn("catalog cache invalidation failed", "error", err)
	}
	return p, nil
}

func IsNotFound(err error) bool { return errors.Is(err, pgx.ErrNoRows) }
