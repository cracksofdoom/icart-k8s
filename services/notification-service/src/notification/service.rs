use super::{
    model::{Envelope, MessageData},
    repository,
    sender::Sender,
};
use anyhow::{Result, anyhow, bail};
use notification_service_domain::{Channel, DeliveryStatus, content};
use serde_json::Value;
use sqlx::PgPool;

/// Delivers one event to every channel. A channel already sent or skipped
/// is not retried. The first channel failure is returned after all
/// channels have been tried.
pub async fn deliver(db: &PgPool, sender: &Sender, payload: &[u8], attempt: u32) -> Result<()> {
    let raw: Value = serde_json::from_slice(payload)?;
    let event: Envelope = serde_json::from_value(raw.clone())?;
    let Some(data) = event.data.filter(|d| !d.is_null()) else {
        bail!("invalid event envelope")
    };
    if event.event_id.is_nil() {
        bail!("invalid event envelope")
    }
    let data: MessageData = serde_json::from_value(data)?;
    if data.order_id.is_nil() {
        bail!("notification missing order ID")
    }
    let Some(message) = content(&event.event_type, &data.order_id.to_string()) else {
        bail!("unsupported notification event: {}", event.event_type)
    };
    let attempt = attempt as i32;
    let mut delivery_error = None;
    for channel in [Channel::Email, Channel::Sms] {
        let recipient = match channel {
            Channel::Email => &data.email,
            Channel::Sms => &data.phone,
        };
        let status = repository::status(db, event.event_id, channel).await?;
        if status.as_deref().is_some_and(DeliveryStatus::is_final) {
            continue;
        }
        if recipient.is_empty() {
            repository::mark_skipped(
                db,
                event.event_id,
                &event.event_type,
                channel,
                attempt,
                &raw,
            )
            .await?;
            continue;
        }
        let result = match channel {
            Channel::Email => sender.email(recipient, message.title, &message.body).await,
            Channel::Sms => sender.sms(recipient, &message.body).await,
        };
        if let Err(error) = result {
            if delivery_error.is_none() {
                delivery_error = Some(anyhow!("{} delivery: {error:#}", channel.as_str()));
            }
            continue;
        }
        repository::mark_sent(
            db,
            event.event_id,
            &event.event_type,
            channel,
            attempt,
            &raw,
        )
        .await?;
    }
    match delivery_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}
