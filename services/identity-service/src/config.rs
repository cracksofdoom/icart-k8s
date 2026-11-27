use anyhow::{Context, bail};
use std::{env, net::SocketAddr};

pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub jwt_secret: String,
    pub db_max_connections: u32,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;
        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET is required")?;
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must contain at least 32 bytes");
        }
        let bind_addr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:3001".to_owned())
            .parse()
            .context("BIND_ADDR must be a socket address")?;
        let db_max_connections = env::var("DB_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "5".to_owned())
            .parse::<u32>()
            .context("DB_MAX_CONNECTIONS must be an integer")?;
        if db_max_connections == 0 || db_max_connections > 50 {
            bail!("DB_MAX_CONNECTIONS must be between 1 and 50");
        }
        Ok(Self {
            bind_addr,
            database_url,
            jwt_secret,
            db_max_connections,
        })
    }
}
