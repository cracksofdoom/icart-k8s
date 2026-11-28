package auth

import (
	"net/http"
	"strings"

	commonauth "icart/common/auth"
	"icart/common/httpx"

	"github.com/go-chi/chi/v5/middleware"
)

func Middleware(secret []byte) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			path := r.URL.Path
			r.Header.Del("X-User-ID")
			r.Header.Del("X-User-Role")
			if r.Method == http.MethodOptions || path == "/healthz" || path == "/readyz" || strings.HasPrefix(path, "/api/v1/auth/") || (strings.HasPrefix(path, "/api/v1/cart") && path != "/api/v1/cart/merge" && r.Header.Get("X-Guest-ID") != "") || (r.Method == http.MethodGet && (strings.HasPrefix(path, "/api/v1/products") || strings.HasPrefix(path, "/api/v1/categories"))) {
				next.ServeHTTP(w, r)
				return
			}
			bearer := strings.TrimPrefix(r.Header.Get("Authorization"), "Bearer ")
			claims, err := commonauth.VerifyHS256(bearer, secret)
			if err != nil {
				httpx.Failure(w, http.StatusUnauthorized, "UNAUTHORIZED", "valid bearer token required", middleware.GetReqID(r.Context()))
				return
			}
			if strings.HasPrefix(path, "/api/v1/inventory") && claims.Role != "admin" {
				httpx.Failure(w, http.StatusForbidden, "FORBIDDEN", "admin role required", middleware.GetReqID(r.Context()))
				return
			}
			r.Header.Set("X-User-ID", claims.Sub)
			r.Header.Set("X-User-Role", claims.Role)
			next.ServeHTTP(w, r)
		})
	}
}

func CORS(origin string) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Origin") == origin {
				w.Header().Set("Access-Control-Allow-Origin", origin)
				w.Header().Set("Vary", "Origin")
				w.Header().Set("Access-Control-Allow-Methods", "GET,POST,PUT,PATCH,DELETE,OPTIONS")
				w.Header().Set("Access-Control-Allow-Headers", "Authorization,Content-Type,Idempotency-Key,X-Request-Id")
			}
			if r.Method == http.MethodOptions {
				w.WriteHeader(http.StatusNoContent)
				return
			}
			next.ServeHTTP(w, r)
		})
	}
}

func BodyLimit(bytes int64) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			r.Body = http.MaxBytesReader(w, r.Body, bytes)
			next.ServeHTTP(w, r)
		})
	}
}
