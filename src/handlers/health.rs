use axum::{Json, response::IntoResponse};

// API Endpoint function : Health get_health
pub async fn get_health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "Engine Status" : "Healthy"
    }))
}
