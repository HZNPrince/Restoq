use crate::{config::Config, services::inventory_service::InventoryService};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub inventory: InventoryService,
}
