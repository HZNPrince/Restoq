use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: Option<String>,
    pub redis_url: Option<String>,
    #[cfg(feature = "kafka")]
    pub kafka_brokers: Option<String>,
    #[cfg(feature = "kafka")]
    pub kafka_topic: String,
    pub enable_kafka_consumer: bool,
}

impl Config {
    pub fn from_env() -> Self {
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .unwrap_or(7878);

        Self {
            host,
            port,
            database_url: env::var("DATABASE_URL").ok(),
            redis_url: env::var("REDIS_URL").ok(),
            #[cfg(feature = "kafka")]
            kafka_brokers: env::var("KAFKA_BROKERS").ok(),
            #[cfg(feature = "kafka")]
            kafka_topic: env::var("KAFKA_TOPIC").unwrap_or_else(|_| "inventory.events".to_string()),
            enable_kafka_consumer: env::var("ENABLE_KAFKA_CONSUMER")
                .map(|value| value == "true" || value == "1")
                .unwrap_or(false),
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
