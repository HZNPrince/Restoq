use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InventoryEventType {
    Sale,
    StockReceived,
    Return,
    Damage,
    ManualAdjustment,
}

impl InventoryEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            InventoryEventType::Sale => "SALE",
            InventoryEventType::StockReceived => "STOCK_RECEIVED",
            InventoryEventType::Return => "RETURN",
            InventoryEventType::Damage => "DAMAGE",
            InventoryEventType::ManualAdjustment => "MANUAL_ADJUSTMENT",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryEvent {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub category: String,
    pub variant: Option<String>,
    pub event_type: InventoryEventType,
    pub quantity: i32,
    pub unit_cost: Option<f64>,
    pub sale_price: Option<f64>,
    #[serde(default = "Utc::now")]
    pub timestamp: DateTime<Utc>,
}

impl InventoryEvent {
    pub fn validate(&self) -> Result<(), String> {
        if self.sku.trim().is_empty() {
            return Err("sku is required".to_string());
        }

        if self.product_name.trim().is_empty() {
            return Err("product_name is required".to_string());
        }

        if self.quantity == 0 {
            return Err("quantity must not be zero".to_string());
        }

        if self.event_type != InventoryEventType::ManualAdjustment && self.quantity < 0 {
            return Err("quantity must be positive except for manual adjustments".to_string());
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockSnapshot {
    pub sku: String,
    pub product_name: String,
    pub category: String,
    pub variant: Option<String>,
    pub quantity_on_hand: i32,
    pub units_sold: i32,
    pub units_received: i32,
    pub damaged_units: i32,
    pub revenue: f64,
    pub cost_basis: f64,
    pub last_updated: DateTime<Utc>,
}

impl StockSnapshot {
    pub fn new_from_event(event: &InventoryEvent) -> Self {
        Self {
            sku: event.sku.clone(),
            product_name: event.product_name.clone(),
            category: event.category.clone(),
            variant: event.variant.clone(),
            quantity_on_hand: 0,
            units_sold: 0,
            units_received: 0,
            damaged_units: 0,
            revenue: 0.0,
            cost_basis: 0.0,
            last_updated: event.timestamp,
        }
    }

    pub fn apply(&mut self, event: &InventoryEvent) {
        match event.event_type {
            InventoryEventType::Sale => {
                self.quantity_on_hand -= event.quantity;
                self.units_sold += event.quantity;
                self.revenue += event.sale_price.unwrap_or(0.0) * f64::from(event.quantity);
            }
            InventoryEventType::StockReceived => {
                self.quantity_on_hand += event.quantity;
                self.units_received += event.quantity;
                self.cost_basis += event.unit_cost.unwrap_or(0.0) * f64::from(event.quantity);
            }
            InventoryEventType::Return => {
                self.quantity_on_hand += event.quantity;
            }
            InventoryEventType::Damage => {
                self.quantity_on_hand -= event.quantity;
                self.damaged_units += event.quantity;
            }
            InventoryEventType::ManualAdjustment => {
                self.quantity_on_hand += event.quantity;
            }
        }

        self.product_name = event.product_name.clone();
        self.category = event.category.clone();
        self.variant = event.variant.clone();
        self.last_updated = event.timestamp;
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct InventorySummary {
    pub total_skus: usize,
    pub total_units_on_hand: i32,
    pub total_units_sold: i32,
    pub total_revenue: f64,
    pub total_damaged_units: i32,
}
