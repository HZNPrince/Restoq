use crate::handlers::health::get_health;
use axum::Router;
use axum::routing::{get, post};

pub fn create_routes() -> Router {
    Router::new().route("/api/health", get(get_health))
}
