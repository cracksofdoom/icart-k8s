package product

import (
	"net/http"
	"strconv"

	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
	"github.com/google/uuid"
	"icart/common/httpx"
)

type Controller struct{ Service Service }

func (controller Controller) Get(w http.ResponseWriter, r *http.Request) {
	id, err := uuid.Parse(chi.URLParam(r, "id"))
	if err != nil {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid product id", middleware.GetReqID(r.Context()))
		return
	}
	p, err := controller.Service.ByID(r.Context(), id)
	if IsNotFound(err) {
		httpx.Failure(w, 404, "NOT_FOUND", "product not found", middleware.GetReqID(r.Context()))
		return
	}
	if err != nil {
		httpx.Failure(w, 500, "INTERNAL", "product read failed", middleware.GetReqID(r.Context()))
		return
	}
	httpx.JSON(w, 200, p)
}

func (controller Controller) List(w http.ResponseWriter, r *http.Request) {
	limit := 20
	if text := r.URL.Query().Get("limit"); text != "" {
		parsed, err := strconv.Atoi(text)
		if err != nil || parsed < 1 || parsed > 100 {
			httpx.Failure(w, 400, "INVALID_REQUEST", "limit must be 1 to 100", middleware.GetReqID(r.Context()))
			return
		}
		limit = parsed
	}
	cursor, category := uuid.Nil, uuid.Nil
	var err error
	if text := r.URL.Query().Get("cursor"); text != "" {
		cursor, err = uuid.Parse(text)
		if err != nil {
			httpx.Failure(w, 400, "INVALID_REQUEST", "invalid cursor", middleware.GetReqID(r.Context()))
			return
		}
	}
	if text := r.URL.Query().Get("category_id"); text != "" {
		category, err = uuid.Parse(text)
		if err != nil {
			httpx.Failure(w, 400, "INVALID_REQUEST", "invalid category id", middleware.GetReqID(r.Context()))
			return
		}
	}
	items, err := controller.Service.Repo.List(r.Context(), cursor, category, r.URL.Query().Get("name"), limit+1)
	if err != nil {
		httpx.Failure(w, 500, "INTERNAL", "product list failed", middleware.GetReqID(r.Context()))
		return
	}
	next := ""
	if len(items) > limit {
		items = items[:limit]
		next = items[len(items)-1].ID.String()
	}
	httpx.JSON(w, 200, map[string]any{"items": items, "next_cursor": next})
}

func (controller Controller) Create(w http.ResponseWriter, r *http.Request) {
	var input WriteRequest
	if httpx.DecodeJSON(w, r, &input) != nil || !valid(input) {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid product", middleware.GetReqID(r.Context()))
		return
	}
	p, err := controller.Service.Create(r.Context(), input)
	if err != nil {
		httpx.Failure(w, 500, "INTERNAL", "product create failed", middleware.GetReqID(r.Context()))
		return
	}
	httpx.JSON(w, 201, p)
}

func (controller Controller) Update(w http.ResponseWriter, r *http.Request) {
	id, err := uuid.Parse(chi.URLParam(r, "id"))
	if err != nil {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid product id", middleware.GetReqID(r.Context()))
		return
	}
	var input WriteRequest
	if httpx.DecodeJSON(w, r, &input) != nil || !valid(input) {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid product", middleware.GetReqID(r.Context()))
		return
	}
	p, err := controller.Service.Update(r.Context(), id, input)
	if IsNotFound(err) {
		httpx.Failure(w, 404, "NOT_FOUND", "product not found", middleware.GetReqID(r.Context()))
		return
	}
	if err != nil {
		httpx.Failure(w, 500, "INTERNAL", "product update failed", middleware.GetReqID(r.Context()))
		return
	}
	httpx.JSON(w, 200, p)
}
