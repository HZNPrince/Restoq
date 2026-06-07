use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::state::AppState;

pub async fn get_summary(State(state): State<AppState>) -> Json<Value> {
    let summary = state.inventory.summary().await;
    Json(json!({ "summary": summary }))
}
