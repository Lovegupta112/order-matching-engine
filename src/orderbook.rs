use std::collections::{BTreeMap, VecDeque};

use crate::models::{
    Fill, Order, OrderBookLevel,
    OrderBookResponse, Side,
};

pub struct OrderBook {
    pub bids: BTreeMap<u64, VecDeque<Order>>,
    pub asks: BTreeMap<u64, VecDeque<Order>>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn process_order(&mut self, order: Order) -> Vec<Fill> {
        match order.side {
            Side::Buy => self.match_buy(order),
            Side::Sell => self.match_sell(order),
        }
    }

    pub fn snapshot(&self) -> OrderBookResponse {
        let bids = self
            .bids
            .iter()
            .rev()
            .map(|(&price, orders)| OrderBookLevel {
                price,
                qty: orders.iter().map(|order| order.qty).sum(),
            })
            .collect();

        let asks = self
            .asks
            .iter()
            .map(|(&price, orders)| OrderBookLevel {
                price,
                qty: orders.iter().map(|order| order.qty).sum(),
            })
            .collect();

        OrderBookResponse { bids, asks }
    }

    fn match_buy(&mut self, mut order: Order) -> Vec<Fill> {
        let mut fills = vec![];

        while let Some((&price, queue)) =
            self.asks.iter_mut().next()
        {
            if price > order.price {
                break;
            }

            while let Some(mut ask) = queue.pop_front() {
                let qty = order.qty.min(ask.qty);

                fills.push(Fill {
                    maker_order_id: ask.id,
                    taker_order_id: order.id,
                    price,
                    qty,
                });

                order.qty -= qty;
                ask.qty -= qty;

                if ask.qty > 0 {
                    queue.push_front(ask);
                }

                if order.qty == 0 {
                    break;
                }
            }

            if queue.is_empty() {
                self.asks.remove(&price);
            }

            if order.qty == 0 {
                break;
            }
        }

        if order.qty > 0 {
            self.bids
                .entry(order.price)
                .or_default()
                .push_back(order);
        }

        fills
    }

    fn match_sell(&mut self, mut order: Order) -> Vec<Fill> {
        let mut fills = vec![];

        while let Some((&price, queue)) =
            self.bids.iter_mut().next_back()
        {
            if price < order.price {
                break;
            }

            while let Some(mut bid) = queue.pop_front() {
                let qty = order.qty.min(bid.qty);

                fills.push(Fill {
                    maker_order_id: bid.id,
                    taker_order_id: order.id,
                    price,
                    qty,
                });

                order.qty -= qty;
                bid.qty -= qty;

                if bid.qty > 0 {
                    queue.push_front(bid);
                }

                if order.qty == 0 {
                    break;
                }
            }

            if queue.is_empty() {
                self.bids.remove(&price);
            }

            if order.qty == 0 {
                break;
            }
        }

        if order.qty > 0 {
            self.asks
                .entry(order.price)
                .or_default()
                .push_back(order);
        }

        fills
    }
}
