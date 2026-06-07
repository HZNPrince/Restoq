use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{domain::inventory::InventoryEvent, errors::AppResult, state::AppState};

#[derive(Debug, Deserialize)]
pub struct RecentEventsQuery {
    pub limit: Option<usize>,
}

pub async fn create_event(
    State(state): State<AppState>,
    Json(event): Json<InventoryEvent>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let snapshot = state.inventory.ingest_event(event.clone()).await?;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "status": "event_ingested",
            "event_id": event.id,
            "sku": event.sku,
            "quantity_on_hand": snapshot.quantity_on_hand
        })),
    ))
}

pub async fn get_recent_events(
    State(state): State<AppState>,
    Query(query): Query<RecentEventsQuery>,
) -> Json<Value> {
    let events = state
        .inventory
        .recent_events(query.limit.unwrap_or(25))
        .await;
    Json(json!({ "events": events }))
}
