use anyhow::{Context, bail};
use reqwest::Client;
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone)]
pub struct MarzPay {
    client: Client,
    base: String,
    key: String,
    secret: String,
}

#[derive(Debug)]
pub enum Collection {
    Pending(Option<String>),
    Succeeded(String),
    Failed(String),
}

impl MarzPay {
    pub fn new(
        base: Option<String>,
        key: Option<String>,
        secret: Option<String>,
    ) -> anyhow::Result<Self> {
        let base = base.unwrap_or_else(|| "https://wallet.wearemarz.com/api/v1".into());
        if !base.starts_with("https://")
            && !base.starts_with("http://127.0.0.1:")
            && !base.starts_with("http://localhost:")
        {
            bail!("MARZPAY_BASE_URL must be HTTPS (or localhost for tests)");
        }
        Ok(Self {
            client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .context("MarzPay HTTP client")?,
            base: base.trim_end_matches('/').to_owned(),
            key: key.unwrap_or_default(),
            secret: secret.unwrap_or_default(),
        })
    }

    pub fn configured(&self) -> bool {
        !self.key.is_empty() && !self.secret.is_empty()
    }

    pub async fn create(
        &self,
        reference: Uuid,
        phone: &str,
        amount: i64,
    ) -> anyhow::Result<Collection> {
        let response = self.client.post(format!("{}/collect-money", self.base))
            .basic_auth(&self.key, Some(&self.secret))
            .json(&json!({"amount": amount, "phone_number": phone, "country": "UG", "method": "mobile_money", "reference": reference.to_string()}))
            .send().await.context("collection request failed")?;
        let status = response.status();
        let body: Value = response
            .json()
            .await
            .context("invalid collection response")?;
        if !status.is_success() {
            bail!(
                "MarzPay collection rejected: HTTP {status}, code {}",
                body["error_code"].as_str().unwrap_or("unknown")
            );
        }
        let transaction = &body["data"]["transaction"];
        if body["status"] != "success"
            || transaction["reference"].as_str() != Some(reference.to_string().as_str())
        {
            bail!("MarzPay returned a mismatched collection");
        }
        let uuid = transaction["uuid"]
            .as_str()
            .context("missing transaction UUID")?;
        Uuid::parse_str(uuid).context("invalid transaction UUID")?;
        Ok(classify(
            transaction["status"].as_str().unwrap_or("processing"),
            uuid,
        ))
    }

    pub async fn by_reference(&self, reference: Uuid) -> anyhow::Result<Option<Collection>> {
        let response = self
            .client
            .get(format!("{}/transactions", self.base))
            .basic_auth(&self.key, Some(&self.secret))
            .query(&[
                ("reference", reference.to_string()),
                ("type", "collection".to_owned()),
            ])
            .send()
            .await
            .context("transaction lookup failed")?;
        if !response.status().is_success() {
            bail!("MarzPay transaction lookup rejected");
        }
        let body: Value = response
            .json()
            .await
            .context("invalid transaction lookup response")?;
        let rows = body["data"]["transactions"]
            .as_array()
            .context("missing transactions")?;
        let transaction = rows
            .iter()
            .find(|row| row["reference"].as_str() == Some(reference.to_string().as_str()));
        let Some(transaction) = transaction else {
            return Ok(None);
        };
        let uuid = transaction["uuid"]
            .as_str()
            .context("missing transaction UUID")?;
        Uuid::parse_str(uuid).context("invalid transaction UUID")?;
        Ok(Some(classify(
            transaction["status"].as_str().unwrap_or("processing"),
            uuid,
        )))
    }

    pub async fn details(
        &self,
        uuid: &str,
        reference: Uuid,
        amount: i64,
    ) -> anyhow::Result<Collection> {
        let id = Uuid::parse_str(uuid).context("invalid transaction UUID")?;
        let response = self
            .client
            .get(format!("{}/collect-money/{id}", self.base))
            .basic_auth(&self.key, Some(&self.secret))
            .send()
            .await
            .context("collection lookup failed")?;
        if !response.status().is_success() {
            bail!("MarzPay collection lookup rejected");
        }
        let body: Value = response
            .json()
            .await
            .context("invalid collection lookup response")?;
        let transaction = &body["data"]["transaction"];
        if body["status"] != "success"
            || transaction["uuid"].as_str() != Some(uuid)
            || transaction["reference"].as_str() != Some(reference.to_string().as_str())
            || body["data"]["collection"]["amount"]["raw"].as_i64() != Some(amount)
            || body["data"]["collection"]["amount"]["currency"].as_str() != Some("UGX")
        {
            bail!("MarzPay collection details do not match payment");
        }
        Ok(classify(
            transaction["status"].as_str().unwrap_or("processing"),
            uuid,
        ))
    }
}

fn classify(status: &str, uuid: &str) -> Collection {
    match status {
        "successful" | "completed" => Collection::Succeeded(uuid.to_owned()),
        "failed" | "cancelled" => Collection::Failed(uuid.to_owned()),
        _ => Collection::Pending(Some(uuid.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        routing::{get, post},
    };

    #[tokio::test]
    async fn collection_is_pending_until_verified_by_details() {
        let reference = Uuid::new_v4();
        let transaction = Uuid::new_v4();
        let create = move |Json(body): Json<Value>| async move {
            assert_eq!(body["reference"], reference.to_string());
            assert_eq!(body["phone_number"], "+256781230949");
            Json(
                json!({"status":"success","data":{"transaction":{"uuid":transaction,"reference":reference,"status":"processing"}}}),
            )
        };
        let details = move || async move {
            Json(
                json!({"status":"success","data":{"transaction":{"uuid":transaction,"reference":reference,"status":"successful"},"collection":{"amount":{"raw":1000,"currency":"UGX"}}}}),
            )
        };
        let lookup = move || async move {
            Json(
                json!({"status":"success","data":{"transactions":[{"uuid":transaction,"reference":reference,"status":"successful"}]}}),
            )
        };
        let app = Router::new()
            .route("/collect-money", post(create))
            .route("/collect-money/{uuid}", get(details))
            .route("/transactions", get(lookup));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        let provider = MarzPay::new(
            Some(format!("http://{address}")),
            Some("key".into()),
            Some("secret".into()),
        )
        .unwrap();
        assert!(matches!(
            provider
                .create(reference, "+256781230949", 1000)
                .await
                .unwrap(),
            Collection::Pending(Some(_))
        ));
        assert!(matches!(
            provider
                .details(&transaction.to_string(), reference, 1000)
                .await
                .unwrap(),
            Collection::Succeeded(_)
        ));
        assert!(matches!(
            provider.by_reference(reference).await.unwrap(),
            Some(Collection::Succeeded(_))
        ));
        assert!(
            provider
                .details(&transaction.to_string(), reference, 2000)
                .await
                .is_err()
        );
    }
}
