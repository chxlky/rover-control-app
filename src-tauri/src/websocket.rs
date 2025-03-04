use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::{error::Error as StdError, sync::Arc, time::Duration};
use tokio::{net::TcpStream, sync::Mutex as TokioMutex, time::sleep};
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};

type WsStreamType = Option<WebSocketStream<MaybeTlsStream<TcpStream>>>;
type BoxedError = Box<dyn StdError + Send + Sync + 'static>;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct InputState {
    pub input_type: String,
    pub data: serde_json::Value,
}

#[derive(Clone)]
pub struct WebSocketClient {
    ws_stream: Arc<TokioMutex<WsStreamType>>,
    url: String,
    last_message: Arc<TokioMutex<Option<InputState>>>,
    null_message_count: Arc<TokioMutex<usize>>,
}

impl WebSocketClient {
    pub async fn new(url: &str) -> Result<Self, BoxedError> {
        let client = Self {
            ws_stream: Arc::new(TokioMutex::new(None)),
            url: url.to_string(),
            last_message: Arc::new(TokioMutex::new(None)),
            null_message_count: Arc::new(TokioMutex::new(0)),
        };

        client.connect().await?;
        Ok(client)
    }

    async fn connect(&self) -> Result<(), BoxedError> {
        let (ws_stream, _) = connect_async(&self.url).await?;
        let mut guard = self.ws_stream.lock().await;
        *guard = Some(ws_stream);
        println!("WebSocket connected to {}", self.url);
        Ok(())
    }

    fn is_null_message(&self, input: &InputState) -> bool {
        if let Some(data) = input.data.as_object() {
            let all_keys_false = data.get("key_w").and_then(|v| v.as_bool()).unwrap_or(false)
                == false
                && data.get("key_a").and_then(|v| v.as_bool()).unwrap_or(false) == false
                && data.get("key_s").and_then(|v| v.as_bool()).unwrap_or(false) == false
                && data.get("key_d").and_then(|v| v.as_bool()).unwrap_or(false) == false;

            let speed_zero = data.get("speed").and_then(|v| v.as_u64()).unwrap_or(1) == 0;

            return all_keys_false && speed_zero;
        }

        false
    }


    pub async fn send_input(&self, input_state: InputState) -> Result<(), BoxedError> {

        let should_send = {
            let mut last_msg = self.last_message.lock().await;

            if self.is_null_message(&input_state) {
                let mut count = self.null_message_count.lock().await;

                if *count >= 5 || last_msg.as_ref() == Some(&input_state) {
                    return Ok(());
                }

                *count += 1;
            } else {
                let mut count = self.null_message_count.lock().await;
                *count = 0;
            }

            if last_msg.as_ref() == Some(&input_state) {
                false
            } else {
                *last_msg = Some(input_state.clone());
                true
            }
        };

        if !should_send {
            return Ok(());
        }

        let mut retries = 0;
        while retries < 3 {
            let mut guard = self.ws_stream.lock().await;
            
            if guard.is_none() {
                drop(guard);
                if let Err(e) = self.connect().await {
                    println!("Reconnection attempt {} failed: {}", retries + 1, e);
                    sleep(Duration::from_secs(1)).await;
                    retries += 1;
                    continue;
                }
                guard = self.ws_stream.lock().await;
            }

            if let Some(ws) = guard.as_mut() {
                let message = serde_json::to_string(&input_state)?;
                match ws.send(Message::Text(message.into())).await {
                    Ok(_) => return Ok(()),
                    Err(e) => {
                        println!("Failed to send message: {}", e);
                        *guard = None;
                        drop(guard);
                        sleep(Duration::from_secs(1)).await;
                        retries += 1;
                    }
                }
            }
        }
        Err("Failed to send message after retries".into())
    }

    pub async fn receive(&self) -> Result<Option<String>, BoxedError> {
        let mut ws = self.ws_stream.lock().await;
        if let Some(ws_stream) = ws.as_mut() {
            let message = ws_stream.next().await;
            match message {
                Some(Ok(Message::Text(text))) => Ok(Some(text.to_string())),
                _ => Ok(None),
            }
        } else {
            Ok(None)
        }
    }

}
