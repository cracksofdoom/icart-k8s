package config

import (
	"errors"
	"os"
)

type Config struct {
	DatabaseURL, BindAddr, InventoryURL, PaymentURL, InternalToken, KafkaBrokers string
	JWTSecret                                                                    []byte
}

func FromEnv() (Config, error) {
	cfg := Config{DatabaseURL: os.Getenv("DATABASE_URL"), BindAddr: os.Getenv("BIND_ADDR"), InventoryURL: os.Getenv("INVENTORY_URL"), PaymentURL: os.Getenv("PAYMENT_URL"), InternalToken: os.Getenv("INTERNAL_TOKEN"), KafkaBrokers: os.Getenv("KAFKA_BROKERS"), JWTSecret: []byte(os.Getenv("JWT_SECRET"))}
	if cfg.DatabaseURL == "" || cfg.InventoryURL == "" || cfg.PaymentURL == "" {
		return cfg, errors.New("DATABASE_URL, INVENTORY_URL and PAYMENT_URL are required")
	}
	if cfg.KafkaBrokers == "" {
		return cfg, errors.New("KAFKA_BROKERS is required")
	}
	if len(cfg.JWTSecret) < 32 || len(cfg.InternalToken) < 32 {
		return cfg, errors.New("JWT_SECRET and INTERNAL_TOKEN must contain at least 32 bytes")
	}
	if cfg.BindAddr == "" {
		cfg.BindAddr = ":3005"
	}
	return cfg, nil
}
