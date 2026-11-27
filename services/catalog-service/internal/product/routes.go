package product

import (
	"log/slog"

	"github.com/go-chi/chi/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/redis/go-redis/v9"
	commonauth "icart/common/auth"
)

func Routes(r chi.Router, pool *pgxpool.Pool, cache *redis.Client, secret []byte, logger *slog.Logger) {
	controller := Controller{Service: Service{Repo: Repository{DB: pool}, Cache: cache, Logger: logger}}
	r.Get("/api/v1/products", controller.List)
	r.Get("/api/v1/products/{id}", controller.Get)
	r.Post("/api/v1/products", commonauth.RequireAdmin(secret, controller.Create))
	r.Patch("/api/v1/products/{id}", commonauth.RequireAdmin(secret, controller.Update))
}
