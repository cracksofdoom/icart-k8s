package order

import (
	"errors"
	"net/http"
	"strings"

	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	commonauth "icart/common/auth"
	"icart/common/httpx"
)

type Controller struct {
	Service Service
	Secret  []byte
}

func (controller Controller) claims(w http.ResponseWriter, r *http.Request) (uuid.UUID, string, bool) {
	token := strings.TrimPrefix(r.Header.Get("Authorization"), "Bearer ")
	claims, err := commonauth.VerifyHS256(token, controller.Secret)
	if err != nil {
		httpx.Failure(w, 401, "UNAUTHORIZED", "valid bearer token required", middleware.GetReqID(r.Context()))
		return uuid.Nil, "", false
	}
	id, err := uuid.Parse(claims.Sub)
	if err != nil {
		httpx.Failure(w, 401, "UNAUTHORIZED", "invalid subject", middleware.GetReqID(r.Context()))
		return uuid.Nil, "", false
	}
	return id, claims.Role, true
}

func (controller Controller) Create(w http.ResponseWriter, r *http.Request) {
	userID, _, ok := controller.claims(w, r)
	if !ok {
		return
	}
	key := r.Header.Get("Idempotency-Key")
	var request CreateRequest
	if httpx.DecodeJSON(w, r, &request) != nil {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid JSON", middleware.GetReqID(r.Context()))
		return
	}
	view, err := controller.Service.Create(r.Context(), userID, key, request)
	if errors.Is(err, ErrInvalid) {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid order or missing product replica", middleware.GetReqID(r.Context()))
		return
	}
	if errors.Is(err, ErrConflict) {
		httpx.Failure(w, 409, "CONFLICT", "idempotency key reused with different request", middleware.GetReqID(r.Context()))
		return
	}
	if err != nil {
		httpx.Failure(w, 500, "INTERNAL", "order create failed", middleware.GetReqID(r.Context()))
		return
	}
	httpx.JSON(w, 202, view)
}

func (controller Controller) Get(w http.ResponseWriter, r *http.Request) {
	userID, role, ok := controller.claims(w, r)
	if !ok {
		return
	}
	id, err := uuid.Parse(chi.URLParam(r, "id"))
	if err != nil {
		httpx.Failure(w, 400, "INVALID_REQUEST", "invalid order id", middleware.GetReqID(r.Context()))
		return
	}
	view, err := ByID(r.Context(), controller.Service.DB, id)
	if errors.Is(err, pgx.ErrNoRows) {
		httpx.Failure(w, 404, "NOT_FOUND", "order not found", middleware.GetReqID(r.Context()))
		return
	}
	if err != nil {
		httpx.Failure(w, 500, "INTERNAL", "order read failed", middleware.GetReqID(r.Context()))
		return
	}
	if view.UserID != userID && role != "admin" {
		httpx.Failure(w, 403, "FORBIDDEN", "order belongs to another user", middleware.GetReqID(r.Context()))
		return
	}
	httpx.JSON(w, 200, view)
}
