use redis::{AsyncCommands, aio::ConnectionManager};

use crate::errors::AppResult;

#[derive(Clone)]
pub struct RedisCache {
    manager: ConnectionManager,
}

impl RedisCache {
    pub async fn connect(redis_url: &str) -> AppResult<Self> {
        let client = redis::Client::open(redis_url)?;
        let manager = ConnectionManager::new(client).await?;
        Ok(Self { manager })
    }

    pub async fn get_json<T>(&self, key: &str) -> AppResult<Option<T>>
    where
        T: serde::de::DeserializeOwned,
    {
        let mut manager = self.manager.clone();
        let value: Option<String> = manager.get(key).await?;
        value
            .map(|payload| serde_json::from_str(&payload))
            .transpose()
            .map_err(Into::into)
    }

    pub async fn set_json<T>(&self, key: &str, value: &T, ttl_seconds: u64) -> AppResult<()>
    where
        T: serde::Serialize,
    {
        let mut manager = self.manager.clone();
        let payload = serde_json::to_string(value)?;
        let _: () = manager.set_ex(key, payload, ttl_seconds).await?;
        Ok(())
    }
}
