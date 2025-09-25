use crate::error::{MevShareError, Result};
use crate::types::{MevShareEvent, EventHandler, EventHandlerId};
use futures::{SinkExt, StreamExt};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use url::Url;

/// WebSocket stream manager for MEV-Share events
pub struct MevShareStream {
    handlers: Arc<RwLock<std::collections::HashMap<EventHandlerId, Arc<dyn EventHandler>>>>,
    network_url: String,
}

impl MevShareStream {
    /// Create a new stream manager
    pub fn new(network_url: String) -> Self {
        Self {
            handlers: Arc::new(RwLock::new(std::collections::HashMap::new())),
            network_url,
        }
    }

    /// Subscribe to events with a handler
    pub async fn subscribe<H>(&self, handler: H) -> Result<EventHandlerId>
    where
        H: EventHandler + 'static,
    {
        let handler_id = EventHandlerId::new();
        let handler = Arc::new(handler);
        
        {
            let mut handlers = self.handlers.write().await;
            handlers.insert(handler_id, handler);
        }

        Ok(handler_id)
    }

    /// Unsubscribe from events
    pub async fn unsubscribe(&self, handler_id: EventHandlerId) -> Result<()> {
        let mut handlers = self.handlers.write().await;
        handlers.remove(&handler_id);
        Ok(())
    }

    /// Start the stream and process events
    pub async fn start(&self) -> Result<()> {
        let url = Url::parse(&self.network_url)
            .map_err(|_| MevShareError::StreamConnectionFailed {
                message: "Invalid stream URL".to_string(),
            })?;

        let (ws_stream, _) = connect_async(url)
            .await
            .map_err(|e| MevShareError::StreamConnectionFailed {
                message: format!("Failed to connect to WebSocket: {}", e),
            })?;

        let (mut write, mut read) = ws_stream.split();

        // Send subscription message
        let subscribe_msg = serde_json::json!({
            "id": 1,
            "method": "eth_subscribe",
            "params": ["mevShare"]
        });

        write
            .send(Message::Text(subscribe_msg.to_string()))
            .await
            .map_err(|e| MevShareError::StreamConnectionFailed {
                message: format!("Failed to send subscription: {}", e),
            })?;

        // Process incoming messages
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = self.process_message(text).await {
                        tracing::error!("Error processing message: {}", e);
                    }
                }
                Ok(Message::Close(_)) => {
                    tracing::info!("WebSocket connection closed");
                    break;
                }
                Err(e) => {
                    tracing::error!("WebSocket error: {}", e);
                    return Err(MevShareError::StreamConnectionFailed {
                        message: format!("WebSocket error: {}", e),
                    });
                }
                _ => {}
            }
        }

        Ok(())
    }

    /// Process incoming WebSocket messages
    async fn process_message(&self, text: String) -> Result<()> {
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| MevShareError::SerializationError(e))?;

        // Check if this is a subscription confirmation
        if value.get("id").is_some() && value.get("result").is_some() {
            tracing::info!("Successfully subscribed to MEV-Share stream");
            return Ok(());
        }

        // Check if this is an event notification
        if let Some(params) = value.get("params") {
            if let Some(result) = params.get("result") {
                if let Ok(event) = serde_json::from_value::<MevShareEvent>(result.clone()) {
                    self.dispatch_event(event).await;
                }
            }
        }

        Ok(())
    }

    /// Dispatch event to all registered handlers
    async fn dispatch_event(&self, event: MevShareEvent) {
        let handlers = self.handlers.read().await;
        
        for handler in handlers.values() {
            match &event {
                MevShareEvent::Transaction(tx) => {
                    handler.handle_transaction(tx.clone());
                }
                MevShareEvent::Bundle(bundle) => {
                    handler.handle_bundle(bundle.clone());
                }
            }
        }
    }
}

/// Stream builder for creating and configuring streams
pub struct StreamBuilder {
    network_url: Option<String>,
}

impl StreamBuilder {
    /// Create a new stream builder
    pub fn new() -> Self {
        Self { network_url: None }
    }

    /// Set the network URL
    pub fn network_url(mut self, url: String) -> Self {
        self.network_url = Some(url);
        self
    }

    /// Build the stream
    pub fn build(self) -> Result<MevShareStream> {
        let network_url = self.network_url
            .ok_or_else(|| MevShareError::InvalidNetwork)?;

        Ok(MevShareStream::new(network_url))
    }
}

impl Default for StreamBuilder {
    fn default() -> Self {
        Self::new()
    }
}
