//! WebSocket protocol handler for real-time block streaming
//!
//! This module provides WebSocket support for streaming NEAR blocks to clients
//! with support for filtering and subscription management.

use axum::{
    extract::{Query, State, WebSocketUpgrade},
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info, warn};

use crate::filter::FilterCriteria;
use crate::redis_stream;
use crate::stream::StreamState;

/// WebSocket message types
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    /// Block data message
    Block {
        height: u64,
        block: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        anomalies: Option<Vec<crate::ai_detection::AnomalyResult>>,
    },
    /// Error message
    Error { message: String },
    /// Ping message for keep-alive
    Ping,
    /// Pong response
    Pong,
    /// Subscription update
    SubscriptionUpdate { filters: FilterUpdate },
}

/// Filter update message
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FilterUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_types: Option<Vec<String>>,
}

/// WebSocket query parameters
#[derive(Deserialize)]
pub struct WsQuery {
    from_height: Option<u64>,
    contract: Option<String>,
    account: Option<String>,
    transaction_type: Option<String>,
}

/// Handle WebSocket upgrade and connection
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<StreamState>,
    Query(query): Query<WsQuery>,
) -> Response {
    info!("WebSocket connection requested");
    ws.on_upgrade(|socket| handle_socket(socket, state, query))
}

/// Handle WebSocket connection
async fn handle_socket(
    socket: axum::extract::ws::WebSocket,
    state: StreamState,
    query: WsQuery,
) {
    let (mut sender, mut receiver) = socket.split();

    // Parse filter criteria
    let mut filter_criteria = crate::filter::parse_filters(
        query.contract.as_deref(),
        query.account.as_deref(),
        query.transaction_type.as_deref(),
    );

    info!(
        from_height = ?query.from_height,
        "WebSocket client connected"
    );

    // Initialize anomaly detector
    let mut anomaly_detector = crate::ai_detection::AnomalyDetector::new();

    // Get Redis connection
    let redis_conn = state.redis_conn();

    // Channel for filter updates from receiver task
    let (filter_tx, mut filter_rx) = tokio::sync::mpsc::unbounded_channel();
    
    // Channel for messages to send
    let (msg_tx, mut msg_rx) = mpsc::unbounded_channel::<axum::extract::ws::Message>();
    let msg_tx_for_receiver = msg_tx.clone();

    // Handle incoming messages (for ping/pong and filter updates)
    tokio::spawn(async move {
        while let Some(msg) = receiver.next().await {
            match msg {
                Ok(axum::extract::ws::Message::Text(text)) => {
                    if let Ok(ws_msg) = serde_json::from_str::<WsMessage>(&text) {
                        match ws_msg {
                            WsMessage::Ping => {
                                let _ = msg_tx_for_receiver.send(axum::extract::ws::Message::Text(
                                    serde_json::to_string(&WsMessage::Pong)
                                        .unwrap_or_else(|_| "{}".to_string())
                                        .into(),
                                ));
                            }
                            WsMessage::SubscriptionUpdate { filters } => {
                                // Send filter update to main task
                                let _ = filter_tx.send(filters);
                            }
                            _ => {}
                        }
                    }
                }
                Ok(axum::extract::ws::Message::Close(_)) => {
                    info!("WebSocket client disconnected");
                    break;
                }
                Err(e) => {
                    error!(error = ?e, "WebSocket error");
                    break;
                }
                _ => {}
            }
        }
    });

    // Task to send messages from channel to WebSocket
    let mut sender_task = sender;
    tokio::spawn(async move {
        while let Some(msg) = msg_rx.recv().await {
            if let Err(e) = sender_task.send(msg).await {
                error!(error = ?e, "Failed to send WebSocket message");
                break;
            }
        }
    });

    // Send catch-up blocks first
    {
        let mut conn = redis_conn.lock().await;
        match redis_stream::get_catchup_blocks(&mut conn, query.from_height).await {
            Ok(blocks) => {
                for (height, block, _) in blocks {
                    // Apply filters
                    if filter_criteria.matches_block(&block) {
                        // Detect anomalies
                        let anomalies = anomaly_detector.analyze_block(&block);
                        let anomalies_opt = if anomalies.is_empty() {
                            None
                        } else {
                            Some(anomalies)
                        };

                        let msg = WsMessage::Block {
                            height,
                            block,
                            anomalies: anomalies_opt,
                        };

                        let _ = msg_tx.send(axum::extract::ws::Message::Text(
                            serde_json::to_string(&msg).unwrap_or_else(|_| "{}".to_string()).into(),
                        ));
                    }
                }
            }
            Err(e) => {
                error!(error = ?e, "Failed to get catch-up blocks");
                let error_msg = WsMessage::Error {
                    message: format!("Failed to get catch-up blocks: {}", e),
                };
                let _ = msg_tx.send(axum::extract::ws::Message::Text(
                    serde_json::to_string(&error_msg).unwrap_or_else(|_| "{}".to_string()).into(),
                ));
                return;
            }
        }
    }

    // Stream new blocks
    let mut last_id: Option<String> = None;
    loop {
        tokio::select! {
            // Check for filter updates
            Some(filters) = filter_rx.recv() => {
                if let Some(contracts) = filters.contracts {
                    filter_criteria.contracts = contracts.into_iter().collect();
                }
                if let Some(accounts) = filters.accounts {
                    filter_criteria.accounts = accounts.into_iter().collect();
                }
                if let Some(types) = filters.transaction_types {
                    filter_criteria.transaction_types = types.into_iter().collect();
                }
                info!("Filter criteria updated");
            }
            // Read blocks from Redis
            result = async {
                let mut conn = redis_conn.lock().await;
                redis_stream::read_blocks(&mut conn, last_id.clone()).await
            } => {
                match result {
                    Ok(reply) => {
                        for stream_key in reply.keys {
                            for entry in stream_key.ids {
                                // Parse height and block
                                let height: u64 = entry
                                    .map
                                    .get("height")
                                    .and_then(|v| match v {
                                        redis::Value::BulkString(s) => {
                                            String::from_utf8(s.clone()).ok()
                                        }
                                        redis::Value::SimpleString(s) => Some(s.clone()),
                                        _ => None,
                                    })
                                    .and_then(|s| s.parse().ok())
                                    .unwrap_or(0);

                                let block_json = entry
                                    .map
                                    .get("block")
                                    .and_then(|v| match v {
                                        redis::Value::BulkString(s) => {
                                            String::from_utf8(s.clone()).ok()
                                        }
                                        redis::Value::SimpleString(s) => Some(s.clone()),
                                        _ => None,
                                    })
                                    .unwrap_or_default();

                                if let Ok(block) = serde_json::from_str::<Value>(&block_json) {
                                    // Apply filters
                                    if filter_criteria.matches_block(&block) {
                                        // Detect anomalies
                                        let anomalies = anomaly_detector.analyze_block(&block);
                                        let anomalies_opt = if anomalies.is_empty() {
                                            None
                                        } else {
                                            Some(anomalies)
                                        };

                                        let msg = WsMessage::Block {
                                            height,
                                            block,
                                            anomalies: anomalies_opt,
                                        };

                                        let _ = msg_tx.send(axum::extract::ws::Message::Text(
                                            serde_json::to_string(&msg)
                                                .unwrap_or_else(|_| "{}".to_string())
                                                .into(),
                                        ));
                                    }
                                }

                                last_id = Some(entry.id);
                            }
                        }
                    }
                    Err(e) => {
                        error!(error = ?e, "Error reading from Redis");
                        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                    }
                }
            }
        }
    }
}

