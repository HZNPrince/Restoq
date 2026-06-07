use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::{
    domain::inventory::{InventoryEvent, StockSnapshot},
    errors::AppResult,
};

#[derive(Clone)]
pub struct PostgresStore {
    pool: PgPool,
}

impl PostgresStore {
    pub async fn connect(database_url: &str) -> AppResult<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .connect(database_url)
            .await?;

        let store = Self { pool };
        store.init_schema().await?;
        Ok(store)
    }

    async fn init_schema(&self) -> AppResult<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS inventory_events (
                id UUID PRIMARY KEY,
                sku TEXT NOT NULL,
                product_name TEXT NOT NULL,
                category TEXT NOT NULL,
                variant TEXT,
                event_type TEXT NOT NULL,
                quantity INTEGER NOT NULL,
                unit_cost DOUBLE PRECISION,
                sale_price DOUBLE PRECISION,
                occurred_at TIMESTAMPTZ NOT NULL
            );

            CREATE TABLE IF NOT EXISTS stock_snapshots (
                sku TEXT PRIMARY KEY,
                product_name TEXT NOT NULL,
                category TEXT NOT NULL,
                variant TEXT,
                quantity_on_hand INTEGER NOT NULL,
                units_sold INTEGER NOT NULL,
                units_received INTEGER NOT NULL,
                damaged_units INTEGER NOT NULL,
                revenue DOUBLE PRECISION NOT NULL,
                cost_basis DOUBLE PRECISION NOT NULL,
                last_updated TIMESTAMPTZ NOT NULL
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn insert_event(&self, event: &InventoryEvent) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO inventory_events (
                id, sku, product_name, category, variant, event_type, quantity,
                unit_cost, sale_price, occurred_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(event.id)
        .bind(&event.sku)
        .bind(&event.product_name)
        .bind(&event.category)
        .bind(&event.variant)
        .bind(event.event_type.as_str())
        .bind(event.quantity)
        .bind(event.unit_cost)
        .bind(event.sale_price)
        .bind(event.timestamp)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn upsert_snapshot(&self, snapshot: &StockSnapshot) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO stock_snapshots (
                sku, product_name, category, variant, quantity_on_hand, units_sold,
                units_received, damaged_units, revenue, cost_basis, last_updated
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (sku) DO UPDATE SET
                product_name = EXCLUDED.product_name,
                category = EXCLUDED.category,
                variant = EXCLUDED.variant,
                quantity_on_hand = EXCLUDED.quantity_on_hand,
                units_sold = EXCLUDED.units_sold,
                units_received = EXCLUDED.units_received,
                damaged_units = EXCLUDED.damaged_units,
                revenue = EXCLUDED.revenue,
                cost_basis = EXCLUDED.cost_basis,
                last_updated = EXCLUDED.last_updated
            "#,
        )
        .bind(&snapshot.sku)
        .bind(&snapshot.product_name)
        .bind(&snapshot.category)
        .bind(&snapshot.variant)
        .bind(snapshot.quantity_on_hand)
        .bind(snapshot.units_sold)
        .bind(snapshot.units_received)
        .bind(snapshot.damaged_units)
        .bind(snapshot.revenue)
        .bind(snapshot.cost_basis)
        .bind(snapshot.last_updated)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
