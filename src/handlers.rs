use axum::{
    extract::State,
    Json,
};

use uuid::Uuid;

use crate::models::{Order, OrderBookResponse};
use crate::redis_queue::push_order;
use crate::state::AppState;

pub async fn create_order(
    State(state): State<AppState>,
    Json(mut order): Json<Order>,
) -> Json<u64> {

    order.id =
        Uuid::new_v4().as_u128() as u64;

    push_order(&state.redis, &order)
        .await
        .unwrap();

    Json(order.id)
}

pub async fn get_orderbook(
    State(state): State<AppState>,
) -> Json<OrderBookResponse> {
    let orderbook =
        state.orderbook.lock().unwrap();

    Json(orderbook.snapshot())
}
