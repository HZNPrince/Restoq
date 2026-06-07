use crate::state::AppState;
use futures::StreamExt;
use rdkafka::{
    ClientConfig, Message,
    consumer::{CommitMode, Consumer, StreamConsumer},
};

pub fn spawn_if_configured(state: AppState) {
    let Some(brokers) = state.config.kafka_brokers.clone() else {
        tracing::warn!("kafka consumer requested but KAFKA_BROKERS is not configured");
        return;
    };

    let topic = state.config.kafka_topic.clone();

    tokio::spawn(async move {
        let consumer: StreamConsumer = match ClientConfig::new()
            .set("group.id", "restoq-inventory-workers")
            .set("bootstrap.servers", &brokers)
            .set("enable.partition.eof", "false")
            .set("session.timeout.ms", "6000")
            .set("enable.auto.commit", "false")
            .create()
        {
            Ok(consumer) => consumer,
            Err(error) => {
                tracing::error!(?error, "failed to create kafka consumer");
                return;
            }
        };

        if let Err(error) = consumer.subscribe(&[&topic]) {
            tracing::error!(?error, topic, "failed to subscribe to kafka topic");
            return;
        }

        tracing::info!(topic, "kafka inventory consumer started");

        let mut stream = consumer.stream();
        while let Some(message_result) = stream.next().await {
            let message = match message_result {
                Ok(message) => message,
                Err(error) => {
                    tracing::warn!(?error, "failed to read kafka message");
                    continue;
                }
            };

            let Some(payload) = message.payload() else {
                tracing::warn!("skipping kafka message without payload");
                continue;
            };

            let event = match serde_json::from_slice(payload) {
                Ok(event) => event,
                Err(error) => {
                    tracing::warn!(?error, "skipping invalid inventory event payload");
                    continue;
                }
            };

            if let Err(error) = state.inventory.apply_event(event).await {
                tracing::warn!(?error, "failed to apply kafka inventory event");
                continue;
            }

            if let Err(error) = consumer.commit_message(&message, CommitMode::Async) {
                tracing::warn!(?error, "failed to commit kafka offset");
            }
        }
    });
}
