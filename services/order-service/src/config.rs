use anyhow::{Context, Result, bail};
use std::env;

pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub inventory_url: String,
    pub payment_url: String,
    pub kafka_brokers: String,
    pub jwt_secret: String,
    pub internal_token: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let get = |key| env::var(key).with_context(|| format!("{key} is required"));
        let config = Self {
            database_url: get("DATABASE_URL")?,
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| ":3005".into()),
            inventory_url: get("INVENTORY_URL")?,
            payment_url: get("PAYMENT_URL")?,
            kafka_brokers: get("KAFKA_BROKERS")?,
            jwt_secret: get("JWT_SECRET")?,
            internal_token: get("INTERNAL_TOKEN")?,
        };
        if config.jwt_secret.len() < 32 || config.internal_token.len() < 32 {
            bail!("JWT_SECRET and INTERNAL_TOKEN must contain at least 32 bytes");
        }
        Ok(config)
    }
}
