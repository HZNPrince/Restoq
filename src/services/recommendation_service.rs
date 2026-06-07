use crate::domain::{
    inventory::StockSnapshot,
    recommendation::{RestockRecommendation, RiskLevel},
};

#[derive(Clone)]
pub struct RecommendationService {
    low_stock_threshold: i32,
}

impl RecommendationService {
    pub fn new(low_stock_threshold: i32) -> Self {
        Self {
            low_stock_threshold,
        }
    }

    pub fn restock_for_snapshot(&self, snapshot: &StockSnapshot) -> Option<RestockRecommendation> {
        let sell_through_ratio = if snapshot.units_received == 0 {
            0.0
        } else {
            f64::from(snapshot.units_sold) / f64::from(snapshot.units_received)
        };

        let risk_level = if snapshot.quantity_on_hand <= self.low_stock_threshold / 2 {
            RiskLevel::High
        } else if snapshot.quantity_on_hand <= self.low_stock_threshold || sell_through_ratio >= 0.7
        {
            RiskLevel::Medium
        } else {
            RiskLevel::Low
        };

        if matches!(risk_level, RiskLevel::Low) {
            return None;
        }

        let recommended_quantity = (self.low_stock_threshold * 2 - snapshot.quantity_on_hand)
            .max(self.low_stock_threshold);

        Some(RestockRecommendation {
            sku: snapshot.sku.clone(),
            product_name: snapshot.product_name.clone(),
            current_stock: snapshot.quantity_on_hand,
            recommended_quantity,
            risk_level,
            reason: format!(
                "{} has {} units on hand, {} sold, and {:.0}% sell-through. Reorder {} units to reduce stockout risk.",
                snapshot.product_name,
                snapshot.quantity_on_hand,
                snapshot.units_sold,
                sell_through_ratio * 100.0,
                recommended_quantity
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    #[test]
    fn creates_restock_recommendation_for_low_stock() {
        let service = RecommendationService::new(5);
        let snapshot = StockSnapshot {
            sku: "BLACK-SHIRT-M".to_string(),
            product_name: "Black Shirt".to_string(),
            category: "Apparel".to_string(),
            variant: Some("M / Black".to_string()),
            quantity_on_hand: 2,
            units_sold: 8,
            units_received: 10,
            damaged_units: 0,
            revenue: 6392.0,
            cost_basis: 4000.0,
            last_updated: Utc::now(),
        };

        let recommendation = service.restock_for_snapshot(&snapshot).unwrap();

        assert_eq!(recommendation.sku, "BLACK-SHIRT-M");
        assert!(recommendation.recommended_quantity >= 5);
        assert!(matches!(recommendation.risk_level, RiskLevel::High));
    }
}
