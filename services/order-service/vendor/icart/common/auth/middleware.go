package auth

import (
	"net/http"
	"strings"

	"icart/common/httpx"
)

func RequireAdmin(secret []byte, next http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		token := strings.TrimPrefix(r.Header.Get("Authorization"), "Bearer ")
		claims, err := VerifyHS256(token, secret)
		if err != nil {
			httpx.Failure(w, http.StatusUnauthorized, "UNAUTHORIZED", "valid bearer token required", r.Header.Get("X-Request-ID"))
			return
		}
		if claims.Role != "admin" {
			httpx.Failure(w, http.StatusForbidden, "FORBIDDEN", "admin role required", r.Header.Get("X-Request-ID"))
			return
		}
		next(w, r)
	}
}
