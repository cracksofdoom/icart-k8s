package category

import (
	"net/http"
	"strings"

	"github.com/go-chi/chi/v5"
	"github.com/google/uuid"
	"github.com/jackc/pgx/v5/pgxpool"
	commonauth "icart/common/auth"
	"icart/common/httpx"
)

type Category struct {
	ID   uuid.UUID `json:"id"`
	Name string    `json:"name"`
}

func Routes(r chi.Router, pool *pgxpool.Pool, secret []byte) {
	r.Get("/api/v1/categories", func(w http.ResponseWriter, req *http.Request) {
		rows, err := pool.Query(req.Context(), "SELECT id,name FROM categories ORDER BY name LIMIT 100")
		if err != nil {
			httpx.Failure(w, 500, "INTERNAL", "database error", "")
			return
		}
		defer rows.Close()
		items := []Category{}
		for rows.Next() {
			var item Category
			if err := rows.Scan(&item.ID, &item.Name); err != nil {
				httpx.Failure(w, 500, "INTERNAL", "database error", "")
				return
			}
			items = append(items, item)
		}
		if rows.Err() != nil {
			httpx.Failure(w, 500, "INTERNAL", "database error", "")
			return
		}
		httpx.JSON(w, 200, items)
	})
	r.Post("/api/v1/categories", commonauth.RequireAdmin(secret, func(w http.ResponseWriter, req *http.Request) {
		var input struct {
			Name string `json:"name"`
		}
		if httpx.DecodeJSON(w, req, &input) != nil || len(strings.TrimSpace(input.Name)) < 2 {
			httpx.Failure(w, 400, "INVALID_REQUEST", "name is required", "")
			return
		}
		id, err := uuid.NewV7()
		if err != nil {
			httpx.Failure(w, 500, "INTERNAL", "cannot create ID", "")
			return
		}
		item := Category{ID: id, Name: strings.TrimSpace(input.Name)}
		if _, err := pool.Exec(req.Context(), "INSERT INTO categories(id,name) VALUES($1,$2)", item.ID, item.Name); err != nil {
			httpx.Failure(w, 409, "CONFLICT", "category already exists", "")
			return
		}
		httpx.JSON(w, 201, item)
	}))
}
