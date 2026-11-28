use anyhow::{Result, bail};
use api_gateway_domain::Upstream;
use reqwest::Url;
use std::env;

pub struct Upstreams {
    pub identity: Url,
    pub cart: Url,
    pub inventory: Url,
    pub catalog: Url,
    pub order: Url,
}

impl Upstreams {
    pub fn get(&self, upstream: Upstream) -> &Url {
        match upstream {
            Upstream::Identity => &self.identity,
            Upstream::Cart => &self.cart,
            Upstream::Inventory => &self.inventory,
            Upstream::Catalog => &self.catalog,
            Upstream::Order => &self.order,
        }
    }
}

pub struct Config {
    pub bind_addr: String,
    pub allowed_origin: String,
    pub jwt_secret: String,
    pub redis_addr: String,
    pub upstreams: Upstreams,
}

fn required(key: &str) -> Result<String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        _ => bail!("{key} is required"),
    }
}

fn upstream_url(key: &str) -> Result<Url> {
    let url = Url::parse(&required(key)?)?;
    if url.host_str().is_none() || !matches!(url.scheme(), "http" | "https") {
        bail!("{key} must be an absolute http(s) URL");
    }
    Ok(url)
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let jwt_secret = required("JWT_SECRET")?;
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must contain at least 32 bytes");
        }
        let redis_addr = required("REDIS_ADDR")?;
        let upstreams = Upstreams {
            identity: upstream_url("IDENTITY_URL")?,
            cart: upstream_url("CART_URL")?,
            inventory: upstream_url("INVENTORY_URL")?,
            catalog: upstream_url("CATALOG_URL")?,
            order: upstream_url("ORDER_URL")?,
        };
        Ok(Self {
            bind_addr: env::var("BIND_ADDR")
                .ok()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| ":3000".into()),
            allowed_origin: env::var("ALLOWED_ORIGIN")
                .ok()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "http://localhost:3000".into()),
            jwt_secret,
            redis_addr,
            upstreams,
        })
    }
}
