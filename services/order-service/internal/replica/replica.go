package replica

import (
	"crypto/subtle"
	"net/http"
	"strings"

	"github.com/go-chi/chi/v5"
	"github.com/google/uuid"
	"github.com/jackc/pgx/v5/pgxpool"
	"icart/common/httpx"
)

type Product struct {
	ProductID  uuid.UUID `json:"product_id"`
	Name       string    `json:"name"`
	PriceMinor int64     `json:"price_minor"`
	Currency   string    `json:"currency"`
}

func Routes(r chi.Router, pool *pgxpool.Pool, token string) {
	r.Post("/internal/v1/replica/products", func(w http.ResponseWriter, req *http.Request) {
		if subtle.ConstantTimeCompare([]byte(req.Header.Get("X-Internal-Token")), []byte(token)) != 1 {
			httpx.Failure(w, 401, "UNAUTHORIZED", "internal token required", "")
			return
		}
		var product Product
		if httpx.DecodeJSON(w, req, &product) != nil || product.ProductID == uuid.Nil || strings.TrimSpace(product.Name) == "" || product.PriceMinor < 0 || len(product.Currency) != 3 {
			httpx.Failure(w, 400, "INVALID_REQUEST", "invalid product snapshot", "")
			return
		}
		_, err := pool.Exec(req.Context(), "INSERT INTO product_replica(product_id,name,price_minor,currency) VALUES($1,$2,$3,$4) ON CONFLICT(product_id) DO UPDATE SET name=EXCLUDED.name,price_minor=EXCLUDED.price_minor,currency=EXCLUDED.currency,updated_at=now()", product.ProductID, product.Name, product.PriceMinor, strings.ToUpper(product.Currency))
		if err != nil {
			httpx.Failure(w, 500, "INTERNAL", "replica update failed", "")
			return
		}
		httpx.JSON(w, 200, product)
	})
}
