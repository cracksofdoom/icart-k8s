package proxy

import (
	"errors"
	"log/slog"
	"net/http"
	"net/http/httputil"
	"net/url"
	"sync"
	"time"

	"icart/api-gateway/internal/config"
	"icart/common/httpx"

	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
)

type breaker struct {
	mu        sync.Mutex
	transport http.RoundTripper
	failures  int
	openUntil time.Time
}

func (b *breaker) RoundTrip(req *http.Request) (*http.Response, error) {
	b.mu.Lock()
	if time.Now().Before(b.openUntil) {
		b.mu.Unlock()
		return nil, errors.New("upstream circuit open")
	}
	b.mu.Unlock()
	resp, err := b.transport.RoundTrip(req)
	b.mu.Lock()
	defer b.mu.Unlock()
	if err != nil || resp.StatusCode >= 500 {
		b.failures++
		if b.failures >= 3 {
			b.openUntil = time.Now().Add(15 * time.Second)
			b.failures = 0
		}
	} else {
		b.failures = 0
	}
	return resp, err
}

func upstream(rawURL string, logger *slog.Logger) http.Handler {
	target, err := url.Parse(rawURL)
	if err != nil || target.Scheme == "" || target.Host == "" {
		panic("validated upstream URL required")
	}
	p := httputil.NewSingleHostReverseProxy(target)
	p.Transport = &breaker{transport: &http.Transport{MaxIdleConns: 50, MaxIdleConnsPerHost: 10, IdleConnTimeout: 30 * time.Second, ResponseHeaderTimeout: 5 * time.Second}}
	p.ErrorHandler = func(w http.ResponseWriter, r *http.Request, err error) {
		logger.Error("upstream request failed", "path", r.URL.Path, "request_id", middleware.GetReqID(r.Context()), "error", err)
		httpx.Failure(w, http.StatusServiceUnavailable, "UPSTREAM_UNAVAILABLE", "upstream service unavailable", middleware.GetReqID(r.Context()))
	}
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		id := middleware.GetReqID(r.Context())
		r.Header.Set("X-Request-ID", id)
		w.Header().Set("X-Request-ID", id)
		p.ServeHTTP(w, r)
	})
}

func Register(r chi.Router, cfg config.Config, logger *slog.Logger) {
	for _, route := range []struct {
		path string
		url  string
	}{
		{"/api/v1/auth/*", cfg.IdentityURL},
		{"/api/v1/cart", cfg.CartURL}, {"/api/v1/cart/*", cfg.CartURL},
		{"/api/v1/inventory", cfg.InventoryURL}, {"/api/v1/inventory/*", cfg.InventoryURL},
		{"/api/v1/products", cfg.CatalogURL}, {"/api/v1/products/*", cfg.CatalogURL},
		{"/api/v1/categories", cfg.CatalogURL}, {"/api/v1/categories/*", cfg.CatalogURL},
		{"/api/v1/orders", cfg.OrderURL}, {"/api/v1/orders/*", cfg.OrderURL},
	} {
		r.Handle(route.path, upstream(route.url, logger))
	}
}
