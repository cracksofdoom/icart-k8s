use super::{sender::Sender, service};
use notification_service_domain::{DEAD_LETTER_TOPIC, MAX_ATTEMPTS, backoff};
use rdkafka::{
    Message,
    consumer::{CommitMode, Consumer, StreamConsumer},
    producer::{FutureProducer, FutureRecord},
};
use sqlx::PgPool;
use std::time::Duration;

/// Consumes order events. Each record is retried up to `MAX_ATTEMPTS` times
/// with exponential backoff, then published to the dead-letter topic.
/// The offset is committed only after delivery or dead-lettering.
pub async fn run(consumer: StreamConsumer, producer: FutureProducer, db: PgPool, sender: Sender) {
    loop {
        let message = match consumer.recv().await {
            Ok(message) => message,
            Err(error) => {
                tracing::error!(%error,"notification fetch failed");
                tokio::time::sleep(Duration::from_secs(1)).await;
                continue;
            }
        };
        let payload = message.payload().unwrap_or_default().to_vec();
        let key = message.key().map(<[u8]>::to_vec);

        let mut failure = None;
        for attempt in 1..=MAX_ATTEMPTS {
            match service::deliver(&db, &sender, &payload, attempt).await {
                Ok(()) => {
                    failure = None;
                    break;
                }
                Err(error) => {
                    tracing::error!(%error,attempt,"notification delivery failed");
                    failure = Some(error);
                    if attempt < MAX_ATTEMPTS {
                        tokio::time::sleep(backoff(attempt)).await;
                    }
                }
            }
        }
        if let Some(error) = failure {
            dead_letter(&producer, key.as_deref(), &payload).await;
            tracing::error!(%error,"notification moved to dead letter topic");
        }
        if let Err(error) = consumer.commit_message(&message, CommitMode::Sync) {
            tracing::error!(%error,"notification offset commit failed");
        }
    }
}

async fn dead_letter(producer: &FutureProducer, key: Option<&[u8]>, payload: &[u8]) {
    loop {
        let mut record = FutureRecord::<[u8], [u8]>::to(DEAD_LETTER_TOPIC).payload(payload);
        if let Some(key) = key {
            record = record.key(key);
        }
        match producer.send(record, Duration::from_secs(5)).await {
            Ok(_) => return,
            Err((error, _)) => {
                tracing::error!(%error,"dead letter publish failed");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}
