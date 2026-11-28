package health

import (
	"github.com/jackc/pgx/v5/pgxpool"
	"icart/common/httpx"
	"net/http"
)

func Live(w http.ResponseWriter, _ *http.Request) {
	httpx.JSON(w, 200, map[string]string{"status": "ok"})
}
func Ready(pool *pgxpool.Pool) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if pool.Ping(r.Context()) != nil {
			httpx.Failure(w, 503, "UNAVAILABLE", "database unavailable", "")
			return
		}
		httpx.JSON(w, 200, map[string]string{"status": "ready"})
	}
}
