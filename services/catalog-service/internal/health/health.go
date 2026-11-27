package health

import (
	"net/http"

	"github.com/go-chi/chi/v5/middleware"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/redis/go-redis/v9"
	"icart/common/httpx"
)

func Live(w http.ResponseWriter, _ *http.Request) {
	httpx.JSON(w, 200, map[string]string{"status": "ok"})
}

func Ready(pool *pgxpool.Pool, rdb *redis.Client) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if pool.Ping(r.Context()) != nil || rdb.Ping(r.Context()).Err() != nil {
			httpx.Failure(w, 503, "UNAVAILABLE", "dependency unavailable", middleware.GetReqID(r.Context()))
			return
		}
		httpx.JSON(w, 200, map[string]string{"status": "ready"})
	}
}
