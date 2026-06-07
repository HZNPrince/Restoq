mod config;
mod domain;
mod errors;
mod handlers;
mod infra;
mod routes;
mod services;
mod state;
mod workers;

use config::Config;
use dotenvy::dotenv;
use infra::{postgres::PostgresStore, redis_cache::RedisCache};
use routes::create_routes;
use services::inventory_service::InventoryService;
use state::AppState;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[cfg(feature = "kafka")]
use infra::kafka::KafkaEventProducer;

#[tokio::main]
async fn main() {
    dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "restoq=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let redis = match &config.redis_url {
        Some(redis_url) => match RedisCache::connect(redis_url).await {
            Ok(cache) => Some(cache),
            Err(error) => {
                tracing::warn!(?error, "redis disabled because connection failed");
                None
            }
        },
        None => None,
    };

    let postgres = match &config.database_url {
        Some(database_url) => match PostgresStore::connect(database_url).await {
            Ok(store) => Some(store),
            Err(error) => {
                tracing::warn!(?error, "postgres disabled because connection failed");
                None
            }
        },
        None => None,
    };

    #[cfg(feature = "kafka")]
    let kafka = match &config.kafka_brokers {
        Some(brokers) => match KafkaEventProducer::new(brokers, config.kafka_topic.clone()) {
            Ok(producer) => Some(producer),
            Err(error) => {
                tracing::warn!(?error, "kafka producer disabled because setup failed");
                None
            }
        },
        None => None,
    };

    let inventory = InventoryService::new(
        redis,
        postgres,
        #[cfg(feature = "kafka")]
        kafka,
    );
    let state = AppState {
        config: config.clone(),
        inventory,
    };

    #[cfg(feature = "kafka")]
    if state.config.enable_kafka_consumer {
        workers::inventory_consumer::spawn_if_configured(state.clone());
    }

    #[cfg(not(feature = "kafka"))]
    if state.config.enable_kafka_consumer {
        tracing::warn!(
            "ENABLE_KAFKA_CONSUMER was set but binary was built without --features kafka"
        );
    }

    let route = create_routes(state);
    let addr = config.bind_addr();
    let listener = TcpListener::bind(&addr).await.unwrap();

    tracing::info!(addr, "Restoq inventory engine listening");
    axum::serve(listener, route).await.unwrap();
}
