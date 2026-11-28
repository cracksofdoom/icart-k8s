package bootstrap

import (
	"context"
	"errors"
	"log/slog"
	"net/http"
	"os/signal"
	"syscall"
	"time"

	"icart/api-gateway/internal/auth"
	"icart/api-gateway/internal/config"
	"icart/api-gateway/internal/health"
	"icart/api-gateway/internal/proxy"
	"icart/api-gateway/internal/ratelimit"

	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
	"github.com/redis/go-redis/v9"
)

func Run(cfg config.Config, logger *slog.Logger) error {
	rdb := redis.NewClient(&redis.Options{Addr: cfg.RedisAddr, PoolSize: 10, DialTimeout: 2 * time.Second, ReadTimeout: 2 * time.Second, WriteTimeout: 2 * time.Second})
	defer rdb.Close()
	r := chi.NewRouter()
	r.Use(middleware.RequestID, middleware.Recoverer, middleware.Timeout(12*time.Second))
	r.Use(auth.CORS(cfg.AllowedOrigin))
	r.Use(auth.BodyLimit(1 << 20))
	r.Use(ratelimit.Middleware(rdb, logger))
	r.Use(auth.Middleware(cfg.JWTSecret))
	r.Get("/healthz", health.Live)
	r.Get("/readyz", health.Ready(rdb))
	proxy.Register(r, cfg, logger)
	server := &http.Server{Addr: cfg.BindAddr, Handler: r, ReadHeaderTimeout: 5 * time.Second, ReadTimeout: 15 * time.Second, WriteTimeout: 15 * time.Second, IdleTimeout: 60 * time.Second}
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()
	go func() {
		<-ctx.Done()
		shutdownCtx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
		defer cancel()
		if err := server.Shutdown(shutdownCtx); err != nil {
			logger.Error("shutdown failed", "error", err)
		}
	}()
	logger.Info("gateway listening", "address", cfg.BindAddr)
	err := server.ListenAndServe()
	if errors.Is(err, http.ErrServerClosed) {
		return nil
	}
	return err
}
