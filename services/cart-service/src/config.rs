use anyhow::{Context, bail};
use std::{env, net::SocketAddr};

pub struct Config {
    pub bind_addr: SocketAddr,
    pub redis_url: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let redis_url = env::var("REDIS_URL").context("REDIS_URL is required")?;
        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET is required")?;
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must contain at least 32 bytes")
        }
        let bind_addr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:3002".to_owned())
            .parse()
            .context("BIND_ADDR must be a socket address")?;
        Ok(Self {
            bind_addr,
            redis_url,
            jwt_secret,
        })
    }
}
