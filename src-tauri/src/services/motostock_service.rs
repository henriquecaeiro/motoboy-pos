use crate::integrations::motostock::client::{
    validate_base_url, validate_timeout, MotoStockClient,
};
use crate::integrations::motostock::error::MotoStockError;
use crate::integrations::motostock::models::{
    ApiHealth, AssistantHealth, AssistantResponse, InventorySnapshotBatchRequest,
    InventorySnapshotRequest, MotoStockProductCatalog, PredictionRequest, PredictionResponse,
    RecommendationsResponse, RecommendationsSummary, RefreshResponse, SaleBatchRequest,
    SaleItemRequest,
};
use crate::models::motostock::{
    InventoryOutboxPayload, MotoStockBackfillResult, MotoStockConnectionStatus,
    MotoStockForecastInput, MotoStockProductMapping, MotoStockProductMappingInput,
    MotoStockSettings, MotoStockSettingsInput, MotoStockSyncResult, MotoStockSyncStatus,
    SaleOutboxPayload,
};
use crate::repositories::motostock_repository;
use crate::AppState;

const MAX_SYNC_EVENTS: i64 = 1000;

fn lock_error(error: impl ToString) -> String {
    format!("Local database lock failed: {}", error.to_string())
}

fn client_error(error: MotoStockError) -> String {
    error.friendly_message()
}

fn open_client(connection: &rusqlite::Connection) -> Result<MotoStockClient, String> {
    let settings = motostock_repository::get_settings(connection)?;
    MotoStockClient::from_settings(&settings).map_err(client_error)
}

pub fn get_settings(state: &AppState) -> Result<MotoStockSettings, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::get_settings(&connection)
}

pub fn update_settings(
    state: &AppState,
    input: MotoStockSettingsInput,
) -> Result<MotoStockSettings, String> {
    let api_base_url = validate_base_url(&input.api_base_url).map_err(client_error)?;
    validate_timeout(input.api_timeout_seconds).map_err(client_error)?;
    let settings = MotoStockSettings {
        api_base_url,
        api_timeout_seconds: input.api_timeout_seconds,
    };
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::save_settings(&connection, &settings)
}

pub fn check_connection(state: &AppState) -> Result<MotoStockConnectionStatus, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    let settings = motostock_repository::get_settings(&connection)?;
    drop(connection);
    let client = MotoStockClient::from_settings(&settings).map_err(client_error)?;

    let api_result: Result<ApiHealth, MotoStockError> = client.check_health();
    let assistant_result: Result<AssistantHealth, MotoStockError> = client.check_assistant_health();
    Ok(MotoStockConnectionStatus {
        api: api_result.as_ref().ok().cloned(),
        assistant: assistant_result.as_ref().ok().cloned(),
        api_error: api_result.err().map(client_error),
        assistant_error: assistant_result.err().map(client_error),
    })
}

pub fn get_catalog(state: &AppState) -> Result<MotoStockProductCatalog, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    let client = open_client(&connection)?;
    drop(connection);
    client.list_products().map_err(client_error)
}

pub fn list_mappings(state: &AppState) -> Result<Vec<MotoStockProductMapping>, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::list_mappings(&connection)
}

pub fn list_unmapped_products(
    state: &AppState,
) -> Result<Vec<crate::models::product::Product>, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::list_unmapped_products(&connection)
}

pub fn save_mapping(
    state: &AppState,
    input: MotoStockProductMappingInput,
) -> Result<MotoStockProductMapping, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    let client = open_client(&connection)?;
    drop(connection);
    let catalog = client.list_products().map_err(client_error)?;
    if !catalog
        .products
        .iter()
        .any(|product| product == input.motostock_product_name.trim())
    {
        return Err("Selecione um produto existente no catálogo MotoStock.".into());
    }
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::save_mapping(&connection, &input)
}

pub fn delete_mapping(state: &AppState, local_product_id: i64) -> Result<(), String> {
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::delete_mapping(&connection, local_product_id)
}

pub fn get_sync_status(state: &AppState) -> Result<MotoStockSyncStatus, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::get_sync_status(&connection)
}

pub fn sync_pending(state: &AppState) -> Result<MotoStockSyncResult, String> {
    let client = {
        let connection = state.db.lock().map_err(lock_error)?;
        open_client(&connection)?
    };

    let (sales, snapshots, mut result) = {
        let connection = state.db.lock().map_err(lock_error)?;
        let pending =
            motostock_repository::list_outbox_events(&connection, "pending", MAX_SYNC_EVENTS)?;
        let mut sales = Vec::new();
        let mut snapshots = Vec::new();
        let mut result = MotoStockSyncResult::default();

        for event in pending {
            match prepare_event(&connection, &event) {
                Ok(PreparedEvent::Sale(payload)) => {
                    motostock_repository::mark_attempt(&connection, event.id)?;
                    sales.push((event.id, payload));
                }
                Ok(PreparedEvent::Snapshot(payload)) => {
                    motostock_repository::mark_attempt(&connection, event.id)?;
                    snapshots.push((event.id, payload));
                }
                Err(PrepareError::Blocked(message)) => {
                    motostock_repository::mark_blocked(&connection, event.id, &message)?;
                    result.blocked += 1;
                    result.errors.push(message);
                }
                Err(PrepareError::Failed(message)) => {
                    motostock_repository::mark_failed(&connection, event.id, &message)?;
                    result.failed += 1;
                    result.errors.push(message);
                }
            }
        }
        result.attempted = (sales.len() + snapshots.len()) as i64;
        (sales, snapshots, result)
    };

    if !sales.is_empty() {
        let payload = SaleBatchRequest {
            sales: sales.iter().map(|(_, item)| item.clone()).collect(),
        };
        match client.send_sales_batch(&payload) {
            Ok(_) => {
                let connection = state.db.lock().map_err(lock_error)?;
                for (event_id, _) in sales {
                    motostock_repository::mark_synced(&connection, event_id)?;
                    result.synced += 1;
                }
            }
            Err(error) => {
                let message = client_error(error);
                let connection = state.db.lock().map_err(lock_error)?;
                for (event_id, _) in sales {
                    motostock_repository::mark_failed(&connection, event_id, &message)?;
                    result.failed += 1;
                }
                result.errors.push(message);
            }
        }
    }

    if !snapshots.is_empty() {
        let payload = InventorySnapshotBatchRequest {
            snapshots: snapshots.iter().map(|(_, item)| item.clone()).collect(),
        };
        match client.send_inventory_batch(&payload) {
            Ok(_) => {
                let connection = state.db.lock().map_err(lock_error)?;
                for (event_id, _) in snapshots {
                    motostock_repository::mark_synced(&connection, event_id)?;
                    result.synced += 1;
                }
            }
            Err(error) => {
                let message = client_error(error);
                let connection = state.db.lock().map_err(lock_error)?;
                for (event_id, _) in snapshots {
                    motostock_repository::mark_failed(&connection, event_id, &message)?;
                    result.failed += 1;
                }
                result.errors.push(message);
            }
        }
    }

    Ok(result)
}

pub fn retry_failed(state: &AppState) -> Result<MotoStockSyncResult, String> {
    {
        let connection = state.db.lock().map_err(lock_error)?;
        motostock_repository::retry_failed(&connection)?;
    }
    sync_pending(state)
}

pub fn backfill_history(state: &AppState) -> Result<MotoStockBackfillResult, String> {
    let mut connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::backfill_sales(&mut connection)
}

pub fn queue_current_inventory(state: &AppState) -> Result<MotoStockBackfillResult, String> {
    let mut connection = state.db.lock().map_err(lock_error)?;
    motostock_repository::queue_current_inventory_snapshots(&mut connection)
}

pub fn get_latest_recommendations(
    state: &AppState,
    horizon_days: Option<i64>,
) -> Result<Option<RecommendationsResponse>, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    let client = open_client(&connection)?;
    drop(connection);
    client
        .get_latest_recommendations(horizon_days)
        .map_err(client_error)
}

pub fn refresh_recommendations(
    state: &AppState,
    horizon_days: i64,
) -> Result<RefreshResponse, String> {
    if !(1..=30).contains(&horizon_days) {
        return Err("O horizonte deve estar entre 1 e 30 dias.".into());
    }
    let sync = sync_pending(state)?;
    let status = get_sync_status(state)?;
    if status.blocked > 0 {
        return Err(format!(
            "Existem {} eventos bloqueados por falta de mapping. Resolva os mappings antes de atualizar.",
            status.blocked
        ));
    }
    if sync.failed > 0 || status.failed > 0 {
        return Err(
            "Há eventos que falharam na sincronização. Tente novamente antes de atualizar.".into(),
        );
    }
    let connection = state.db.lock().map_err(lock_error)?;
    let client = open_client(&connection)?;
    drop(connection);
    client
        .refresh_recommendations(horizon_days)
        .map_err(client_error)
}

pub fn predict(
    state: &AppState,
    input: MotoStockForecastInput,
) -> Result<PredictionResponse, String> {
    if !(1..=30).contains(&input.horizon_days) {
        return Err("O horizonte deve estar entre 1 e 30 dias.".into());
    }
    let connection = state.db.lock().map_err(lock_error)?;
    let mapping = motostock_repository::get_mapping(&connection, input.local_product_id)?
        .ok_or_else(|| "Selecione um produto mapeado para gerar a previsão.".to_string())?;
    let client = open_client(&connection)?;
    drop(connection);
    client
        .predict(&PredictionRequest {
            product_name: mapping.motostock_product_name,
            horizon_days: input.horizon_days,
        })
        .map_err(client_error)
}

pub fn get_summary(state: &AppState, horizon_days: i64) -> Result<RecommendationsSummary, String> {
    let connection = state.db.lock().map_err(lock_error)?;
    let client = open_client(&connection)?;
    drop(connection);
    client
        .get_recommendations_summary(horizon_days)
        .map_err(client_error)
}

pub fn ask_assistant(state: &AppState, message: String) -> Result<AssistantResponse, String> {
    let message = message.trim();
    if message.is_empty() || message.len() > 2000 {
        return Err("A mensagem deve ter entre 1 e 2000 caracteres.".into());
    }
    let connection = state.db.lock().map_err(lock_error)?;
    let client = open_client(&connection)?;
    drop(connection);
    client.ask_assistant(message).map_err(client_error)
}

enum PreparedEvent {
    Sale(SaleItemRequest),
    Snapshot(InventorySnapshotRequest),
}

enum PrepareError {
    Blocked(String),
    Failed(String),
}

fn prepare_event(
    connection: &rusqlite::Connection,
    event: &crate::models::motostock::MotoStockOutboxEvent,
) -> Result<PreparedEvent, PrepareError> {
    let local_product_id = event
        .local_product_id
        .ok_or_else(|| PrepareError::Blocked("Outbox event has no local product.".into()))?;
    let mapping = motostock_repository::get_mapping(connection, local_product_id)
        .map_err(PrepareError::Failed)?
        .ok_or_else(|| PrepareError::Blocked("Product is not mapped to MotoStock.".into()))?;

    if event.event_type == "sale_item" {
        let mut payload: SaleOutboxPayload = serde_json::from_str(&event.payload_json)
            .map_err(|_| PrepareError::Failed("Stored sale payload is invalid.".into()))?;
        payload.product_name = Some(mapping.motostock_product_name.clone());
        payload.supplier_lead_time_days = Some(mapping.supplier_lead_time_days);
        let request = SaleItemRequest {
            product_name: mapping.motostock_product_name,
            sale_date: payload.sale_date,
            quantity_sold: payload.quantity_sold,
            unit_price_brl: payload.unit_price_brl,
            total_revenue_brl: payload.total_revenue_brl,
            discount_pct: payload.discount_pct,
            current_stock_snapshot: payload.current_stock_snapshot,
            supplier_lead_time_days: mapping.supplier_lead_time_days,
            external_id: payload.external_id,
            idempotency_key: payload.idempotency_key,
        };
        return Ok(PreparedEvent::Sale(request));
    }

    if event.event_type == "inventory_snapshot" {
        let payload: InventoryOutboxPayload = serde_json::from_str(&event.payload_json)
            .map_err(|_| PrepareError::Failed("Stored inventory payload is invalid.".into()))?;
        return Ok(PreparedEvent::Snapshot(InventorySnapshotRequest {
            product_name: mapping.motostock_product_name,
            quantity_on_hand: payload.quantity_on_hand,
            supplier_lead_time_days: mapping.supplier_lead_time_days,
            observed_at: payload.observed_at,
            external_id: payload.external_id,
            idempotency_key: payload.idempotency_key,
        }));
    }

    Err(PrepareError::Failed("Unknown outbox event type.".into()))
}
