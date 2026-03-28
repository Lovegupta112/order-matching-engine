use redis::AsyncCommands;

use crate::models::Order;

pub async fn push_order(
    client: &redis::Client,
    order: &Order,
) -> redis::RedisResult<()> {

    let mut conn =
        client
            .get_multiplexed_async_connection()
            .await?;

    let payload =
        serde_json::to_string(order).unwrap();

    let _: usize =
        conn.lpush("order_queue", payload)
            .await?;

    Ok(())
}
