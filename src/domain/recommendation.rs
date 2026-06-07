use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestockRecommendation {
    pub sku: String,
    pub product_name: String,
    pub current_stock: i32,
    pub recommended_quantity: i32,
    pub risk_level: RiskLevel,
    pub reason: String,
}
