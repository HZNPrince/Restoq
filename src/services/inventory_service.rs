use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;

use crate::{
    domain::inventory::{InventoryEvent, InventorySummary, StockSnapshot},
    errors::{AppError, AppResult},
    infra::{postgres::PostgresStore, redis_cache::RedisCache},
    services::recommendation_service::RecommendationService,
};

const STOCK_CACHE_TTL_SECONDS: u64 = 300;

#[cfg(feature = "kafka")]
use crate::infra::kafka::KafkaEventProducer;

#[derive(Clone)]
pub struct InventoryService {
    events: Arc<RwLock<Vec<InventoryEvent>>>,
    stock: Arc<RwLock<HashMap<String, StockSnapshot>>>,
    redis: Option<RedisCache>,
    postgres: Option<PostgresStore>,
    #[cfg(feature = "kafka")]
    kafka: Option<KafkaEventProducer>,
    recommendations: RecommendationService,
}

impl InventoryService {
    pub fn new(
        redis: Option<RedisCache>,
        postgres: Option<PostgresStore>,
        #[cfg(feature = "kafka")] kafka: Option<KafkaEventProducer>,
    ) -> Self {
        Self {
            events: Arc::new(RwLock::new(Vec::new())),
            stock: Arc::new(RwLock::new(HashMap::new())),
            redis,
            postgres,
            #[cfg(feature = "kafka")]
            kafka,
            recommendations: RecommendationService::new(5),
        }
    }

    pub async fn ingest_event(&self, event: InventoryEvent) -> AppResult<StockSnapshot> {
        event.validate().map_err(AppError::BadRequest)?;

        #[cfg(feature = "kafka")]
        {
            if let Some(kafka) = &self.kafka {
                if let Err(error) = kafka.publish_inventory_event(&event).await {
                    tracing::warn!(?error, event_id = %event.id, "failed to publish inventory event");
                }
            }
        }

        self.apply_event(event).await
    }

    pub async fn apply_event(&self, event: InventoryEvent) -> AppResult<StockSnapshot> {
        if let Some(postgres) = &self.postgres {
            postgres.insert_event(&event).await?;
        }

        {
            let mut events = self.events.write().await;
            events.push(event.clone());
        }

        let snapshot = {
            let mut stock = self.stock.write().await;
            let snapshot = stock
                .entry(event.sku.clone())
                .or_insert_with(|| StockSnapshot::new_from_event(&event));
            snapshot.apply(&event);
            snapshot.clone()
        };

        if let Some(postgres) = &self.postgres {
            postgres.upsert_snapshot(&snapshot).await?;
        }

        if let Some(redis) = &self.redis {
            redis
                .set_json(
                    &stock_cache_key(&snapshot.sku),
                    &snapshot,
                    STOCK_CACHE_TTL_SECONDS,
                )
                .await?;
        }

        Ok(snapshot)
    }

    pub async fn get_stock(&self, sku: &str) -> AppResult<StockSnapshot> {
        if let Some(redis) = &self.redis {
            if let Some(snapshot) = redis.get_json(&stock_cache_key(sku)).await? {
                return Ok(snapshot);
            }
        }

        let snapshot = {
            let stock = self.stock.read().await;
            stock.get(sku).cloned()
        }
        .ok_or(AppError::NotFound)?;

        if let Some(redis) = &self.redis {
            redis
                .set_json(&stock_cache_key(sku), &snapshot, STOCK_CACHE_TTL_SECONDS)
                .await?;
        }

        Ok(snapshot)
    }

    pub async fn recent_events(&self, limit: usize) -> Vec<InventoryEvent> {
        let events = self.events.read().await;
        events.iter().rev().take(limit).cloned().collect()
    }

    pub async fn restock_recommendations(
        &self,
    ) -> Vec<crate::domain::recommendation::RestockRecommendation> {
        let stock = self.stock.read().await;
        stock
            .values()
            .filter_map(|snapshot| self.recommendations.restock_for_snapshot(snapshot))
            .collect()
    }

    pub async fn summary(&self) -> InventorySummary {
        let stock = self.stock.read().await;
        InventorySummary {
            total_skus: stock.len(),
            total_units_on_hand: stock
                .values()
                .map(|snapshot| snapshot.quantity_on_hand)
                .sum(),
            total_units_sold: stock.values().map(|snapshot| snapshot.units_sold).sum(),
            total_revenue: stock.values().map(|snapshot| snapshot.revenue).sum(),
            total_damaged_units: stock.values().map(|snapshot| snapshot.damaged_units).sum(),
        }
    }
}

fn stock_cache_key(sku: &str) -> String {
    format!("stock:{sku}")
}

#[cfg(test)]
mod tests {
    use crate::domain::inventory::InventoryEventType;

    use super::*;

    fn event(event_type: InventoryEventType, quantity: i32) -> InventoryEvent {
        InventoryEvent {
            id: uuid::Uuid::new_v4(),
            sku: "BLACK-SHIRT-M".to_string(),
            product_name: "Black Shirt".to_string(),
            category: "Apparel".to_string(),
            variant: Some("M / Black".to_string()),
            event_type,
            quantity,
            unit_cost: Some(400.0),
            sale_price: Some(799.0),
            timestamp: chrono::Utc::now(),
        }
    }

    #[tokio::test]
    async fn applies_stock_received_and_sale_events() {
        let service = InventoryService::new(
            None,
            None,
            #[cfg(feature = "kafka")]
            None,
        );

        service
            .ingest_event(event(InventoryEventType::StockReceived, 10))
            .await
            .unwrap();
        let snapshot = service
            .ingest_event(event(InventoryEventType::Sale, 3))
            .await
            .unwrap();

        assert_eq!(snapshot.quantity_on_hand, 7);
        assert_eq!(snapshot.units_sold, 3);
        assert_eq!(snapshot.units_received, 10);
    }
}
