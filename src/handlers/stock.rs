use axum::{
    Json,
    extract::{Path, State},
};

use crate::{domain::inventory::StockSnapshot, errors::AppResult, state::AppState};

pub async fn get_stock(
    State(state): State<AppState>,
    Path(sku): Path<String>,
) -> AppResult<Json<StockSnapshot>> {
    let snapshot = state.inventory.get_stock(&sku).await?;
    Ok(Json(snapshot))
}
