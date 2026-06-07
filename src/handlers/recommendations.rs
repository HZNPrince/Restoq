use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::state::AppState;

pub async fn get_restock_recommendations(State(state): State<AppState>) -> Json<Value> {
    let recommendations = state.inventory.restock_recommendations().await;
    Json(json!({ "recommendations": recommendations }))
}
