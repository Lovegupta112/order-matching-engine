use redis::Client;
use std::sync::{Arc, Mutex};
use crate::orderbook::OrderBook;

#[derive(Clone)]
pub struct AppState {
    pub redis: Client,
    pub orderbook: Arc<Mutex<OrderBook>>,
}