//! GraphQL endpoint for querying NEAR blockchain data
//!
//! This module provides a GraphQL API for querying blocks, transactions, and accounts
//! with support for filtering and anomaly detection.

use async_graphql::{Context, Object, Schema, Subscription};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use redis::aio::ConnectionManager;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::error;

use crate::ai_detection::AnomalyDetector;
use crate::filter::FilterCriteria;
use crate::redis_stream;
use crate::stream::StreamState;

/// GraphQL schema type
pub type AppSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;

/// Create GraphQL schema
pub fn create_schema(state: StreamState) -> AppSchema {
    Schema::build(QueryRoot, MutationRoot, SubscriptionRoot)
        .data(state)
        .finish()
}

/// GraphQL query handler
pub async fn graphql_handler(
    axum::extract::Extension(schema): axum::extract::Extension<AppSchema>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

/// GraphQL query root
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Get a specific block by height
    async fn block(&self, ctx: &Context<'_>, height: u64) -> async_graphql::Result<Option<Block>> {
        let state = ctx.data::<StreamState>()?;
        let redis_conn = state.redis_conn();
        let mut conn = redis_conn.lock().await;

        // Get blocks from Redis
        let blocks = redis_stream::get_catchup_blocks(&mut conn, Some(height - 1)).await?;

        // Find the block with matching height
        for (block_height, block_data, _) in blocks {
            if block_height == height {
                return Ok(Some(Block {
                    height: block_height,
                    data: block_data,
                }));
            }
        }

        Ok(None)
    }

    /// Get recent blocks
    async fn recent_blocks(
        &self,
        ctx: &Context<'_>,
        limit: Option<usize>,
    ) -> async_graphql::Result<Vec<Block>> {
        let state = ctx.data::<StreamState>()?;
        let redis_conn = state.redis_conn();
        let mut conn = redis_conn.lock().await;

        let limit = limit.unwrap_or(10).min(100); // Max 100 blocks

        // Get recent blocks from Redis
        let blocks = redis_stream::get_catchup_blocks(&mut conn, None).await?;

        // Take the last N blocks
        let recent: Vec<Block> = blocks
            .into_iter()
            .rev()
            .take(limit)
            .map(|(height, data, _)| Block { height, data })
            .collect();

        Ok(recent)
    }
}

/// GraphQL mutation root
pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Placeholder for future mutations
    async fn ping(&self) -> String {
        "pong".to_string()
    }
}

/// GraphQL subscription root
pub struct SubscriptionRoot;

#[Subscription]
impl SubscriptionRoot {
    /// Subscribe to new blocks
    async fn blocks(
        &self,
        ctx: &Context<'_>,
        #[graphql(default)] from_height: Option<u64>,
        contract: Option<String>,
        account: Option<String>,
        transaction_type: Option<String>,
    ) -> async_graphql::Result<impl futures_util::Stream<Item = Block>> {
        let state = ctx.data::<StreamState>()?;
        let redis_conn = state.redis_conn();

        // Parse filter criteria
        let filter_criteria = crate::filter::parse_filters(
            contract.as_deref(),
            account.as_deref(),
            transaction_type.as_deref(),
        );

        // Initialize anomaly detector
        let mut anomaly_detector = AnomalyDetector::new();

        // Create stream
        let stream = futures_util::stream::unfold(
            (redis_conn, None::<String>, filter_criteria, anomaly_detector),
            move |(redis_conn, mut last_id, filter_criteria, mut anomaly_detector)| async move {
                loop {
                    let mut conn = redis_conn.lock().await;

                    match redis_stream::read_blocks(&mut conn, last_id.clone()).await {
                        Ok(reply) => {
                            drop(conn);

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

                                    if let Ok(block_data) = serde_json::from_str::<Value>(&block_json) {
                                        // Apply filters
                                        if filter_criteria.matches_block(&block_data) {
                                            // Detect anomalies
                                            let _anomalies = anomaly_detector.analyze_block(&block_data);

                                            last_id = Some(entry.id);

                                            return Some((
                                                Block {
                                                    height,
                                                    data: block_data,
                                                },
                                                (redis_conn, last_id, filter_criteria, anomaly_detector),
                                            ));
                                        }
                                    }

                                    last_id = Some(entry.id);
                                }
                            }
                        }
                        Err(e) => {
                            drop(conn);
                            error!(error = ?e, "Error reading from Redis in GraphQL subscription");
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                    }
                }
            },
        );

        Ok(stream)
    }
}

/// Block type for GraphQL
#[derive(Clone)]
pub struct Block {
    pub height: u64,
    pub data: Value,
}

#[Object]
impl Block {
    /// Block height
    async fn height(&self) -> u64 {
        self.height
    }

    /// Block hash
    async fn hash(&self) -> Option<String> {
        self.data
            .pointer("/header/hash")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    }

    /// Previous block hash
    async fn prev_hash(&self) -> Option<String> {
        self.data
            .pointer("/header/prev_hash")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    }

    /// Block timestamp
    async fn timestamp(&self) -> Option<u64> {
        self.data
            .pointer("/header/timestamp")
            .and_then(|v| v.as_u64())
    }

    /// Number of chunks
    async fn chunk_count(&self) -> usize {
        self.data
            .get("chunks")
            .and_then(|v| v.as_array())
            .map(|arr| arr.len())
            .unwrap_or(0)
    }

    /// Raw block data as JSON string
    async fn data(&self) -> String {
        serde_json::to_string(&self.data).unwrap_or_else(|_| "{}".to_string())
    }
}

