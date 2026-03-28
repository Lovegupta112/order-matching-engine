use redis::AsyncCommands;

use crate::models::Order;
use crate::state::AppState;

pub async fn run_matcher(
    state: AppState,
) {
    let mut conn =
        state.redis
        .get_multiplexed_async_connection()
        .await
        .unwrap();

    loop {
        let result: Option<[String; 2]> =
            conn.brpop("order_queue", 0.0)
                .await
                .expect("Failed to BRPOP order_queue");

        let Some([_, payload]) = result else {
            continue;
        };

        let order: Order =
            serde_json::from_str(&payload)
                .unwrap();

        let fills = {
            let mut orderbook =
                state.orderbook.lock().unwrap();
            orderbook.process_order(order)
        };

        for fill in fills {
            let msg =
                serde_json::to_string(&fill)
                    .unwrap();

            let _: () =
                conn.publish("fills", msg)
                    .await
                    .unwrap();
        }
    }
}
