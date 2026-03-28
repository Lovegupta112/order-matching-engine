mod models;
mod orderbook;
mod redis_queue;
mod matcher;
mod handlers;
mod websocket;
mod state;

use axum::{
    routing::{get, post},
    Router,
};

use redis::Client;

use state::AppState;
use std::sync::{Arc, Mutex};

use crate::orderbook::OrderBook;

#[tokio::main]
async fn main() {

    let redis =
        Client::open("redis://127.0.0.1/")
            .unwrap();
    
    let orderbook=Arc::new(Mutex::new(OrderBook::new()));

    let state = AppState { redis,orderbook:orderbook.clone() };

    let app = Router::new()
        .route("/orders", post(handlers::create_order))
        .route("/orderbook", get(handlers::get_orderbook))
        .route("/ws", get(websocket::ws_handler))
        .with_state(state.clone());

    let matcher_state = state.clone();
    
    tokio::spawn(async move {
        matcher::run_matcher(matcher_state)
            .await;
    });

    let listener =
        tokio::net::TcpListener::bind(
            "0.0.0.0:3000",
        )
        .await
        .unwrap();

    println!("Server running on 3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
