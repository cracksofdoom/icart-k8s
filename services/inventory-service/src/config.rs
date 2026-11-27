use anyhow::{Context, bail};
use std::{env, net::SocketAddr};

pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub jwt_secret: String,
    pub internal_token: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;
        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET is required")?;
        let internal_token = env::var("INTERNAL_TOKEN").context("INTERNAL_TOKEN is required")?;
        if jwt_secret.len() < 32 || internal_token.len() < 32 {
            bail!("JWT_SECRET and INTERNAL_TOKEN must contain at least 32 bytes")
        }
        let bind_addr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:3003".to_owned())
            .parse()
            .context("BIND_ADDR must be a socket address")?;
        Ok(Self {
            bind_addr,
            database_url,
            jwt_secret,
            internal_token,
        })
    }
}
