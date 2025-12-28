//! SSE streaming from Redis Streams
//!
//! This module handles:
//! - SSE stream creation with catch-up + live functionality from Redis
//! - HTTP handler for /stream endpoint

use axum::{
    extract::{Query, State},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    Json,
};
use futures::stream::{Stream, StreamExt};
use redis::aio::ConnectionManager;
use serde::Deserialize;
use serde_json::Value;
use std::{convert::Infallible, sync::Arc, time::Duration};
use tokio::sync::Mutex;
use tracing::{error, info};

/// Shared state for SSE streaming
#[derive(Clone)]
pub struct StreamState {
    redis_conn: Arc<Mutex<ConnectionManager>>,
}

impl StreamState {
    pub fn new(redis_conn: ConnectionManager) -> Self {
        Self {
            redis_conn: Arc::new(Mutex::new(redis_conn)),
        }
    }

    /// Get Redis connection for subscribing
    pub fn redis_conn(&self) -> Arc<Mutex<ConnectionManager>> {
        self.redis_conn.clone()
    }
}

/// Creates an SSE stream from Redis Streams
async fn create_sse_stream(
    redis_conn: Arc<Mutex<ConnectionManager>>,
    resume_from: Option<u64>,
    filter_criteria: crate::filter::FilterCriteria,
) -> impl Stream<Item = Result<Event, Infallible>> {
    // Get catchup blocks first
    let catchup_blocks = {
        let mut conn = redis_conn.lock().await;
        match crate::redis_stream::get_catchup_blocks(&mut conn, resume_from).await {
            Ok(blocks) => blocks,
            Err(e) => {
                error!(error = ?e, "Failed to get catchup blocks from Redis");
                Vec::new()
            }
        }
    };

    // Create catchup stream with filtering
    let filter_criteria_clone = filter_criteria.clone();
    let catchup_stream =
        futures::stream::iter(catchup_blocks.into_iter().filter_map(move |(height, block, _)| {
            if filter_criteria_clone.matches_block(&block) {
                let block_json = serde_json::to_string(&block).unwrap_or_else(|_| "null".to_string());
                Some(Ok::<_, Infallible>(
                    Event::default()
                        .event("block")
                        .id(height.to_string())
                        .data(block_json),
                ))
            } else {
                None
            }
        }));

    // Create live stream with filtering
    let live_stream = futures::stream::unfold(
        (redis_conn, None, filter_criteria),
        |(redis_conn, mut last_id, filter_criteria): (Arc<Mutex<ConnectionManager>>, Option<String>, crate::filter::FilterCriteria)| async move {
            loop {
                let mut conn = redis_conn.lock().await;

                match crate::redis_stream::read_blocks(&mut conn, last_id.clone()).await {
                    Ok(reply) => {
                        drop(conn); // Release lock

                        for stream_key in reply.keys {
                            if let Some(entry) = stream_key.ids.into_iter().next() {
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

                                last_id = Some(entry.id);

                                // Parse block and apply filter
                                if let Ok(block) = serde_json::from_str::<Value>(&block_json) {
                                    if filter_criteria.matches_block(&block) {
                                        let event = Ok::<_, Infallible>(
                                            Event::default()
                                                .event("block")
                                                .id(height.to_string())
                                                .data(block_json),
                                        );

                                        return Some((event, (redis_conn, last_id, filter_criteria)));
                                    }
                                }
                            }
                        }

                        // No messages, continue loop
                        continue;
                    }
                    Err(e) => {
                        drop(conn); // Release lock
                        error!(error = ?e, "Error reading from Redis");
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                }
            }
        },
    );

    // Chain catchup and live streams
    catchup_stream.chain(live_stream).boxed()
}

#[derive(Deserialize)]
pub struct StreamQuery {
    from_height: Option<u64>,
    #[serde(rename = "contract")]
    contract: Option<String>,
    #[serde(rename = "account")]
    account: Option<String>,
    #[serde(rename = "transaction_type")]
    transaction_type: Option<String>,
}

/// SSE endpoint handler - serves only SSE stream
pub async fn stream_handler(
    State(state): State<StreamState>,
    Query(query): Query<StreamQuery>,
) -> Response {
    // Serve SSE stream
    let resume_from = query.from_height;
    let filter_criteria = crate::filter::parse_filters(
        query.contract.as_deref(),
        query.account.as_deref(),
        query.transaction_type.as_deref(),
    );
    info!(
        ?resume_from,
        contracts = ?filter_criteria.contracts,
        accounts = ?filter_criteria.accounts,
        transaction_types = ?filter_criteria.transaction_types,
        "New SSE client connected"
    );

    let redis_conn = state.redis_conn();
    let event_stream = create_sse_stream(redis_conn, resume_from, filter_criteria).await;

    Sse::new(event_stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(30))
                .text("keep-alive"),
        )
        .into_response()
}

/// Health check endpoint
pub async fn health_handler() -> Json<&'static str> {
    Json("ok")
}
