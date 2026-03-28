use axum::{
    extract::{
        ws::{Message, WebSocket},
        WebSocketUpgrade,
    },
    response::IntoResponse,
};
use futures_util::StreamExt;

use crate::state::AppState;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    state: axum::extract::State<AppState>,
) -> impl IntoResponse {

    ws.on_upgrade(move |socket| {
        handle_socket(socket, state.0)
    })
}

async fn handle_socket(
    mut socket: WebSocket,
    state: AppState,
) {
    let mut pubsub = state
        .redis
        .get_async_pubsub()
        .await
        .unwrap();

    let _: () = pubsub
        .subscribe("fills")
        .await
        .unwrap();

    let mut stream = pubsub.on_message();

    while let Some(msg) = stream.next().await {
        let payload =
            msg.get_payload::<String>().unwrap();

        if socket
            .send(Message::Text(payload))
            .await
            .is_err()
        {
            break;
        }
    }
}
