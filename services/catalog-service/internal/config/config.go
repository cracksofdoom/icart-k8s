package config

import (
	"errors"
	"os"
)

type Config struct {
	DatabaseURL, RedisAddr, BindAddr, KafkaBrokers string
	JWTSecret                                      []byte
}

func FromEnv() (Config, error) {
	cfg := Config{DatabaseURL: os.Getenv("DATABASE_URL"), RedisAddr: os.Getenv("REDIS_ADDR"), BindAddr: os.Getenv("BIND_ADDR"), JWTSecret: []byte(os.Getenv("JWT_SECRET")), KafkaBrokers: os.Getenv("KAFKA_BROKERS")}
	if cfg.DatabaseURL == "" {
		return cfg, errors.New("DATABASE_URL is required")
	}
	if cfg.RedisAddr == "" {
		return cfg, errors.New("REDIS_ADDR is required")
	}
	if cfg.KafkaBrokers == "" {
		return cfg, errors.New("KAFKA_BROKERS is required")
	}
	if len(cfg.JWTSecret) < 32 {
		return cfg, errors.New("JWT_SECRET must contain at least 32 bytes")
	}
	if cfg.BindAddr == "" {
		cfg.BindAddr = ":3004"
	}
	return cfg, nil
}
