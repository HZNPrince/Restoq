use axum::{
    Router,
    routing::{get, post},
};
use tower_http::trace::TraceLayer;

use crate::{
    handlers::{
        events::{create_event, get_recent_events},
        health::get_health,
        metrics::get_summary,
        recommendations::get_restock_recommendations,
        stock::get_stock,
    },
    state::AppState,
};

pub fn create_routes(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(get_health))
        .route("/api/events", post(create_event).get(get_recent_events))
        .route("/api/stock/{sku}", get(get_stock))
        .route(
            "/api/recommendations/restock",
            get(get_restock_recommendations),
        )
        .route("/api/metrics/summary", get(get_summary))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
