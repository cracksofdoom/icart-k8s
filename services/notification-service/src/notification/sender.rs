use crate::config::{SmsConfig, SmtpConfig};
use anyhow::{Context, Result, bail};
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
    transport::smtp::authentication::{Credentials, Mechanism},
};
use notification_service_domain::{normalize_sms_number, valid_sms_url};
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;

pub struct Sender {
    pub smtp: SmtpConfig,
    pub sms: SmsConfig,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct SmsAnswer {
    #[serde(rename = "Status", default)]
    status: String,
    #[serde(rename = "Message", default)]
    message: String,
}

impl Sender {
    pub fn new(smtp: SmtpConfig, sms: SmsConfig) -> Result<Self> {
        Ok(Self {
            smtp,
            sms,
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()?,
        })
    }

    pub async fn email(&self, recipient: &str, subject: &str, body: &str) -> Result<()> {
        let c = &self.smtp;
        if c.host.is_empty() || c.from.is_empty() {
            bail!("SMTP_HOST and SMTP_FROM must be configured")
        }
        let to: Mailbox = recipient.parse().context("invalid email address")?;
        let from: Mailbox = c.from.parse().context("invalid SMTP_FROM")?;
        let message = Message::builder()
            .from(from)
            .to(to)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body.to_owned())?;
        // 465 uses implicit TLS. Every other port requires STARTTLS.
        let builder = if c.port == 465 {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&c.host)?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&c.host)?
        };
        let mut builder = builder.port(c.port).timeout(Some(Duration::from_secs(10)));
        if !c.username.is_empty() || !c.password.is_empty() {
            if c.username.is_empty() || c.password.is_empty() {
                bail!("SMTP credentials incomplete")
            }
            builder = builder
                .credentials(Credentials::new(c.username.clone(), c.password.clone()))
                .authentication(vec![Mechanism::Plain]);
        }
        builder.build().send(message).await?;
        Ok(())
    }

    pub async fn sms(&self, recipient: &str, body: &str) -> Result<()> {
        let c = &self.sms;
        if c.username.is_empty() || c.password.is_empty() || c.sender_id.is_empty() {
            bail!("EgoSMS credentials must be configured")
        }
        if !valid_sms_url(&c.url) {
            bail!("SMS_API_URL must use HTTPS")
        }
        let phone = normalize_sms_number(recipient).context("invalid Ugandan mobile number")?;
        let payload = json!({
            "method": "SendSms",
            "userdata": {"username": c.username, "password": c.password},
            "msgdata": [{"number": phone, "message": body, "senderid": c.sender_id, "priority": "1"}],
        });
        let mut response = self.http.post(&c.url).json(&payload).send().await?;
        if !response.status().is_success() {
            bail!("EgoSMS HTTP {}", response.status().as_u16())
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() >= 16 << 10 {
                bytes.truncate(16 << 10);
                break;
            }
        }
        let answer: SmsAnswer = serde_json::from_slice(&bytes)?;
        if answer.status != "OK" {
            bail!("EgoSMS rejected message: {}", answer.message)
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, http::HeaderMap, routing::post};
    use serde_json::Value;

    async fn serve(app: Router) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://127.0.0.1:{}", addr.port())
    }

    fn sender(url: String) -> Sender {
        let sms = SmsConfig {
            url,
            username: "user".into(),
            password: "pass".into(),
            sender_id: "ICART".into(),
        };
        Sender::new(SmtpConfig::default(), sms).unwrap()
    }

    #[tokio::test]
    async fn egosms_request_and_response() {
        let app = Router::new().route(
            "/",
            post(|headers: HeaderMap, Json(p): Json<Value>| async move {
                assert_eq!(headers["content-type"], "application/json");
                assert_eq!(p["method"], "SendSms");
                assert_eq!(p["userdata"]["username"], "user");
                assert_eq!(p["userdata"]["password"], "pass");
                assert_eq!(p["msgdata"].as_array().unwrap().len(), 1);
                assert_eq!(p["msgdata"][0]["number"], "256781230949");
                assert_eq!(p["msgdata"][0]["senderid"], "ICART");
                assert_eq!(p["msgdata"][0]["priority"], "1");
                Json(json!({"Status":"OK","Message":"sent"}))
            }),
        );
        let url = serve(app).await;
        sender(url)
            .sms("+256781230949", "Order confirmed")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn egosms_rejects_non_ok() {
        let app = Router::new().route(
            "/",
            post(|| async { Json(json!({"Status":"Failed","Message":"bad sender"})) }),
        );
        let url = serve(app).await;
        assert!(
            sender(url)
                .sms("0781230949", "Order confirmed")
                .await
                .is_err()
        );
    }
}
