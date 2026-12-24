use axum::{
    extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};

pub async fn websocket_handler(ws: WebSocketUpgrade) -> impl IntoResponse{
    ws.on_failed_upgrade(|error| println!("Error upgrading websocket: {}", error))
        .on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(msg) = socket.recv().await {
        if let Ok(msg) = msg{
            match msg {
                Message::Text(utf8_bytes) => {
                    println!("Text received: {}", utf8_bytes);
                    let result = socket
                        .send(Message::Text(
                            format!("Echo back text: {}", utf8_bytes).into(),
                        ))
                        .await;
                    if let Err(error) = result {
                        println!("Error sending: {}", error);
                        send_close_message(&mut socket, 1011, &format!("Error occured: {}", error))
                            .await;
                        // break;
                    }
                }
                Message::Binary(bytes) => {
                    println!("Received bytes of length: {}", bytes.len());
                    let result = socket
                        .send(Message::Text(
                            format!("Received bytes of length: {}", bytes.len()).into(),
                        ))
                        .await;
                    if let Err(error) = result {
                        println!("Error sending: {}", error);
                        send_close_message(&mut socket, 1011, &format!("Error occured: {}", error))
                            .await;
                        // break;
                    }
                }
                _ => {}
            }
        }else {
            let error = msg.err().unwrap();
            println!("Error receiving message: {:?}", error);
            send_close_message(&mut socket, 1011, &format!("Error occured: {}", error)).await;
            // break;
        }
    }    
}

async fn send_close_message( socket: &mut WebSocket, code: u16, reason: &str) {
    _ = socket
        .send(Message::Close(Some(CloseFrame {
            code: code,
            reason: reason.into(),
        })))
        .await;
}