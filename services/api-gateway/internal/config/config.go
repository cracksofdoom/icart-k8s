package config

import (
	"errors"
	"os"
)

type Config struct {
	BindAddr      string
	AllowedOrigin string
	JWTSecret     []byte
	RedisAddr     string
	IdentityURL   string
	CartURL       string
	InventoryURL  string
	CatalogURL    string
	OrderURL      string
}

func FromEnv() (Config, error) {
	get := func(key string) (string, error) {
		value := os.Getenv(key)
		if value == "" {
			return "", errors.New(key + " is required")
		}
		return value, nil
	}
	var cfg Config
	var err error
	secret, err := get("JWT_SECRET")
	if err != nil {
		return cfg, err
	}
	if len(secret) < 32 {
		return cfg, errors.New("JWT_SECRET must contain at least 32 bytes")
	}
	cfg.JWTSecret = []byte(secret)
	cfg.RedisAddr, err = get("REDIS_ADDR")
	if err != nil {
		return cfg, err
	}
	cfg.IdentityURL, err = get("IDENTITY_URL")
	if err != nil {
		return cfg, err
	}
	cfg.CartURL, err = get("CART_URL")
	if err != nil {
		return cfg, err
	}
	cfg.InventoryURL, err = get("INVENTORY_URL")
	if err != nil {
		return cfg, err
	}
	cfg.CatalogURL, err = get("CATALOG_URL")
	if err != nil {
		return cfg, err
	}
	cfg.OrderURL, err = get("ORDER_URL")
	if err != nil {
		return cfg, err
	}
	cfg.BindAddr = os.Getenv("BIND_ADDR")
	if cfg.BindAddr == "" {
		cfg.BindAddr = ":3000"
	}
	cfg.AllowedOrigin = os.Getenv("ALLOWED_ORIGIN")
	if cfg.AllowedOrigin == "" {
		cfg.AllowedOrigin = "http://localhost:3000"
	}
	return cfg, nil
}
