use std::time::Duration;

use rdkafka::{
    ClientConfig,
    producer::{FutureProducer, FutureRecord},
};

use crate::{
    domain::inventory::InventoryEvent,
    errors::{AppError, AppResult},
};

#[derive(Clone)]
pub struct KafkaEventProducer {
    producer: FutureProducer,
    topic: String,
}

impl KafkaEventProducer {
    pub fn new(brokers: &str, topic: String) -> AppResult<Self> {
        let producer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "5000")
            .create()
            .map_err(|error| AppError::Kafka(error.to_string()))?;

        Ok(Self { producer, topic })
    }

    pub async fn publish_inventory_event(&self, event: &InventoryEvent) -> AppResult<()> {
        let payload = serde_json::to_string(event)?;
        let record = FutureRecord::to(&self.topic)
            .key(&event.sku)
            .payload(&payload);

        self.producer
            .send(record, Duration::from_secs(5))
            .await
            .map_err(|(error, _)| AppError::Kafka(error.to_string()))?;

        Ok(())
    }
}
