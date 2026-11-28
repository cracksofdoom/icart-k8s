# Architecture

Notification owns the `deliveries` table in `notification_db`. A Kafka consumer reads order events and delivers each one to the email and SMS channels. Each channel records its own row keyed by event ID and channel, so a replay skips channels already sent. After five failed attempts the event goes to `notification-delivery-dead`. The consumer commits the offset only after delivery or dead-lettering.
