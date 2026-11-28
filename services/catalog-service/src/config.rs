use anyhow::{Context, bail};
use std::{env, net::SocketAddr};

pub struct Config {
    pub database_url: String,
    pub redis_addr: String,
    pub kafka_brokers: String,
    pub jwt_secret: String,
    pub bind_addr: SocketAddr,
}
impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;
        let redis_addr = env::var("REDIS_ADDR").context("REDIS_ADDR is required")?;
        let kafka_brokers = env::var("KAFKA_BROKERS").context("KAFKA_BROKERS is required")?;
        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET is required")?;
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must contain at least 32 bytes")
        }
        let raw = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3004".to_owned());
        let raw = if raw.starts_with(':') {
            format!("0.0.0.0{raw}")
        } else {
            raw
        };
        let bind_addr = raw.parse().context("BIND_ADDR must be a socket address")?;
        Ok(Self {
            database_url,
            redis_addr,
            kafka_brokers,
            jwt_secret,
            bind_addr,
        })
    }
}
