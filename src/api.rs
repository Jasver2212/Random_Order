use std::sync::{Arc, Mutex};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use rand::RngExt;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::database::{add_order, delete_order_by_id, get_all_orders, OrderRow};

pub type DbState = Arc<Mutex<Connection>>;

#[derive(Serialize)]
pub struct OrderResponse {
    pub id: i64,
    pub order_number: String,
    pub product_name: String,
    pub quantity: i64,
    pub price: i64,
}

impl From<OrderRow> for OrderResponse {
    fn from(row: OrderRow) -> Self {
        Self {
            id: row.id,
            order_number: row.order_number,
            product_name: row.product_name,
            quantity: row.quantity,
            price: row.price,
        }
    }
}

#[derive(Deserialize)]
pub struct CreateOrderRequest {
    pub product_name: String,
    pub quantity: u16,
    pub price: u16,
}

fn generate_order_number() -> String {
    let mut rng = rand::rng();
    let num: u32 = rng.random_range(100_000..=999_999);
    format!("ORD-{num}")
}

pub fn create_router(state: DbState) -> Router {
    Router::new()
        .route("/orders", get(list_orders).post(create_order))
        .route("/orders/{id}", delete(delete_order))
        .with_state(state)
}

async fn list_orders(
    State(state): State<DbState>,
) -> Result<Json<Vec<OrderResponse>>, StatusCode> {
    let conn = state.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rows = get_all_orders(&conn).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let orders = rows.into_iter().map(OrderResponse::from).collect();

    Ok(Json(orders))
}

async fn create_order(
    State(state): State<DbState>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), StatusCode> {
    let trimmed_name = payload.product_name.trim();
    if trimmed_name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let order_number = generate_order_number();

    let conn = state.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    add_order(
        &conn,
        &order_number,
        trimmed_name,
        payload.quantity,
        payload.price,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let id = conn.last_insert_rowid();

    Ok((
        StatusCode::CREATED,
        Json(OrderResponse {
            id,
            order_number,
            product_name: trimmed_name.to_string(),
            quantity: payload.quantity as i64,
            price: payload.price as i64,
        }),
    ))
}

async fn delete_order(
    State(state): State<DbState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let conn = state.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let deleted = delete_order_by_id(&conn, id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if deleted == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}