use anyhow::{Context, Result};
use std::env;

#[derive(Clone, Default)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from: String,
}

#[derive(Clone, Default)]
pub struct SmsConfig {
    pub url: String,
    pub username: String,
    pub password: String,
    pub sender_id: String,
}

pub struct Config {
    pub database_url: String,
    pub kafka_brokers: String,
    pub bind_addr: String,
    pub smtp: SmtpConfig,
    pub sms: SmsConfig,
}

fn var(key: &str) -> String {
    env::var(key).unwrap_or_default()
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let required = |key: &str| {
            env::var(key)
                .ok()
                .filter(|v| !v.is_empty())
                .with_context(|| format!("{key} is required"))
        };
        let port = var("SMTP_PORT")
            .parse::<u16>()
            .ok()
            .filter(|p| *p != 0)
            .unwrap_or(587);
        let sms_url = Some(var("SMS_API_URL"))
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| "https://www.egosms.co/api/v1/json/".into());
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            kafka_brokers: required("KAFKA_BROKERS")?,
            bind_addr: Some(var("BIND_ADDR"))
                .filter(|a| !a.is_empty())
                .unwrap_or_else(|| ":3007".into()),
            smtp: SmtpConfig {
                host: var("SMTP_HOST"),
                port,
                username: var("SMTP_USERNAME"),
                password: var("SMTP_PASSWORD"),
                from: var("SMTP_FROM"),
            },
            sms: SmsConfig {
                url: sms_url,
                username: var("SMS_USERNAME"),
                password: var("SMS_PASSWORD"),
                sender_id: var("SMS_SENDER_ID"),
            },
        })
    }
}
