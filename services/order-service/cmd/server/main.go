package main

import (
	"context"
	"errors"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
	"github.com/jackc/pgx/v5/pgxpool"
	commonEvents "icart/common/events"
	"icart/order-service/internal/config"
	"icart/order-service/internal/events"
	"icart/order-service/internal/health"
	"icart/order-service/internal/order"
	"icart/order-service/internal/replica"
	"icart/order-service/internal/saga"
)

func main() {
	if len(os.Args) == 2 && os.Args[1] == "--healthcheck" {
		client := &http.Client{Timeout: 2 * time.Second}
		response, err := client.Get("http://127.0.0.1:3005/readyz")
		if err != nil || response.StatusCode != http.StatusOK {
			os.Exit(1)
		}
		_ = response.Body.Close()
		return
	}
	logger := slog.New(slog.NewJSONHandler(os.Stdout, nil))
	cfg, err := config.FromEnv()
	if err != nil {
		logger.Error("invalid configuration", "error", err)
		os.Exit(1)
	}
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()
	poolCfg, err := pgxpool.ParseConfig(cfg.DatabaseURL)
	if err != nil {
		logger.Error("invalid database URL", "error", err)
		os.Exit(1)
	}
	poolCfg.MaxConns = 5
	pool, err := pgxpool.NewWithConfig(ctx, poolCfg)
	if err != nil {
		logger.Error("database connection failed", "error", err)
		os.Exit(1)
	}
	defer pool.Close()
	if err = pool.Ping(ctx); err != nil {
		logger.Error("database unavailable", "error", err)
		os.Exit(1)
	}
	if len(os.Args) == 2 && os.Args[1] == "--migrate" {
		migration, err := os.ReadFile("migrations/000001_init.up.sql")
		if err == nil {
			_, err = pool.Exec(ctx, string(migration))
		}
		if err != nil {
			logger.Error("migration failed", "error", err)
			os.Exit(1)
		}
		return
	}
	r := chi.NewRouter()
	r.Use(middleware.RequestID, middleware.Recoverer, middleware.Timeout(10*time.Second))
	r.Get("/healthz", health.Live)
	r.Get("/readyz", health.Ready(pool))
	order.Routes(r, pool, cfg.JWTSecret)
	replica.Routes(r, pool, cfg.InternalToken)
	go events.ConsumeCatalog(ctx, pool, cfg.KafkaBrokers, logger)
	bus, err := commonEvents.NewKafkaBus(cfg.KafkaBrokers)
	if err != nil {
		logger.Error("kafka client failed", "error", err)
		os.Exit(1)
	}
	defer bus.Close()
	go commonEvents.RunRelay(ctx, pool, bus, logger)
	go saga.Run(ctx, pool, cfg.InventoryURL, cfg.PaymentURL, cfg.InternalToken, logger)
	server := &http.Server{Addr: cfg.BindAddr, Handler: r, ReadHeaderTimeout: 5 * time.Second, ReadTimeout: 12 * time.Second, WriteTimeout: 12 * time.Second, IdleTimeout: 60 * time.Second}
	go func() {
		<-ctx.Done()
		shutdownCtx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
		defer cancel()
		if err := server.Shutdown(shutdownCtx); err != nil {
			logger.Error("shutdown failed", "error", err)
		}
	}()
	logger.Info("order listening", "address", cfg.BindAddr)
	if err := server.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
		logger.Error("server failed", "error", err)
		os.Exit(1)
	}
}
