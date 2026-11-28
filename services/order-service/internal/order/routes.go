package order

import (
	"github.com/go-chi/chi/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func Routes(r chi.Router, pool *pgxpool.Pool, secret []byte) {
	controller := Controller{Service: Service{DB: pool}, Secret: secret}
	r.Post("/api/v1/orders", controller.Create)
	r.Get("/api/v1/orders/{id}", controller.Get)
}
