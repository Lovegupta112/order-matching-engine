# Toy Order Matching Engine (Rust)

This project implements a simple **order matching engine** for a prediction market.

Users submit orders via an HTTP API. Orders are matched using **price-time priority**, and matched fills are broadcast to connected clients via **WebSocket**.

The system supports **multiple API server instances** safely using Redis.

---


# Architecture Overview

The system is designed to ensure correctness under concurrent requests and multiple API instances.

Clients
│
├── HTTP API (multiple instances)
│
└── Redis Queue (order_queue)
│
└── Matching Worker (single)
│
└── In-Memory OrderBook
│
├── Fill Events → Redis Pub/Sub
│
└── WebSocket Clients


Key Design Decisions:

- Redis is used as a shared queue between instances
- Only one matcher processes orders
- OrderBook stored in memory
- WebSocket broadcasts fill events


---

# Features

- Submit orders via HTTP
- Price-time priority matching
- Partial fill support
- Real-time fill broadcasting
- Multi-instance safe design
- Aggregated orderbook snapshots


---


## Design Questions

### 1. How does your system handle multiple API server instances without double-matching an order?

The system supports multiple API server instances using a shared Redis queue.

Each API instance accepts incoming orders through the HTTP `/orders` endpoint. Instead of matching orders locally, every instance pushes new orders into a shared Redis list called `order_queue`.

A single dedicated matching worker continuously consumes orders from this queue using a blocking `BRPOP` operation. Because Redis removes items atomically, each order is consumed exactly once. Since only one worker performs matching, no two instances can process the same order simultaneously.

This architecture prevents race conditions and ensures that orders are never double-matched, even when multiple API servers are running.


---

### 2. What data structure did you use for the order book and why?

The order book is implemented using:
`BTreeMap<u64, VecDeque<Order>>`


Two separate maps are maintained:

- `bids`: stores buy orders
- `asks`: stores sell orders

A `BTreeMap` is used because:

- It keeps price levels automatically sorted
- It allows efficient lookup of the best price
  - Lowest ask for buy matching
  - Highest bid for sell matching
- Insert and removal operations run in **O(log n)** time
- It naturally supports price-priority matching

Each price level contains a `VecDeque<Order>`.

`VecDeque` is used because:

- It preserves FIFO order
- It ensures earlier orders at the same price are executed first
- It supports efficient `push_back()` and `pop_front()` operations

Together, `BTreeMap` and `VecDeque` provide correct **price-time priority** behavior.


---

### 3. What breaks first if this were under real production load?

The first bottleneck would likely be the **single matching worker**.

Because all orders are processed sequentially by one matching engine, system throughput is limited by the speed of that worker. Under heavy load, incoming orders would accumulate in the Redis queue, increasing processing latency.

Other potential bottlenecks include:

- CPU usage in the matching loop
- Redis queue latency
- Memory growth from large order books
- WebSocket broadcast performance

In a production system, this limitation would be addressed by **sharding the order book** across multiple matching workers. Each worker could manage a subset of markets or instruments, allowing parallel matching and improved scalability.


---

### 4. What would you build next if you had another 4 hours?

If additional development time were available, the following improvements would be implemented:

1. **Order Cancellation**
   Add support for canceling existing orders by order ID.

2. **Persistent Snapshots**
   Periodically save the order book state to disk or database to allow recovery after crashes.

3. **Load Testing**
   Implement stress tests to measure throughput, latency, and queue performance under heavy load.

4. **Metrics and Monitoring**
   Add structured logging and metrics such as:
   - Queue depth
   - Matching latency
   - Order throughput

5. **Graceful Shutdown Handling**
   Ensure Redis connections and WebSocket clients are safely closed during shutdown.

These improvements would significantly increase reliability and make the system closer to production readiness.
