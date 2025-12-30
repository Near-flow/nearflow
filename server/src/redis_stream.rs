//! Redis Streams integration for block distribution
//!
//! This module handles:
//! - Connecting to Redis server
//! - Publishing blocks to Redis Streams
//! - Subscribing to blocks from Redis Streams with automatic trimming

use anyhow::Result;
use redis::{
    aio::ConnectionManager,
    streams::{StreamReadOptions, StreamReadReply},
    AsyncCommands,
};
use serde_json::Value;
use tracing::info;

const STREAM_KEY: &str = "blocks";
const MAX_BLOCKS: usize = 100; // Reduced from 1000 to stay within Upstash limits

/// Setup Redis connection
pub async fn setup_redis(redis_url: &str) -> Result<ConnectionManager> {
    info!(redis_url, "Connecting to Redis");
    let client = redis::Client::open(redis_url)?;
    let conn = ConnectionManager::new(client).await?;
    Ok(conn)
}

/// Extract minimal block data for storage (reduces size significantly)
fn extract_minimal_block(block: &Value) -> Value {
    use serde_json::json;
    
    // Extract header
    let header = block.get("header").cloned().unwrap_or_else(|| json!({}));
    
    // Extract chunks with minimal transaction/receipt data for filtering
    let chunks = block.get("chunks")
        .and_then(|v| v.as_array())
        .map(|chunks| {
            chunks.iter().map(|chunk| {
                let mut minimal_chunk = json!({});
                
                // Keep transactions but only essential fields for filtering
                if let Some(txs) = chunk.get("transactions").and_then(|v| v.as_array()) {
                    let minimal_txs: Vec<Value> = txs.iter().map(|tx| {
                        let mut tx_obj = json!({});
                        if let Some(trans) = tx.get("transaction") {
                            let mut minimal_trans = json!({});
                            if let Some(signer_id) = trans.get("signer_id") {
                                minimal_trans["signer_id"] = signer_id.clone();
                            }
                            if let Some(receiver_id) = trans.get("receiver_id") {
                                minimal_trans["receiver_id"] = receiver_id.clone();
                            }
                            if let Some(actions) = trans.get("actions") {
                                minimal_trans["actions"] = actions.clone();
                            }
                            tx_obj["transaction"] = minimal_trans;
                        }
                        tx_obj
                    }).collect();
                    minimal_chunk["transactions"] = json!(minimal_txs);
                }
                
                // Keep receipts but only essential fields for filtering
                if let Some(receipts) = chunk.get("receipts").and_then(|v| v.as_array()) {
                    let minimal_receipts: Vec<Value> = receipts.iter().map(|receipt| {
                        let mut receipt_obj = json!({});
                        if let Some(rec) = receipt.get("receipt") {
                            let mut minimal_rec = json!({});
                            if let Some(receiver_id) = rec.get("receiver_id") {
                                minimal_rec["receiver_id"] = receiver_id.clone();
                            }
                            receipt_obj["receipt"] = minimal_rec;
                        }
                        receipt_obj
                    }).collect();
                    minimal_chunk["receipts"] = json!(minimal_receipts);
                }
                
                minimal_chunk
            }).collect::<Vec<_>>()
        })
        .map(|chunks| json!(chunks));
    
    // Extract gas_used if present
    let gas_used = block.get("gas_used").cloned();
    
    // Build minimal block
    let mut minimal = json!({
        "header": header,
    });
    
    if let Some(chunks) = chunks {
        minimal["chunks"] = chunks;
    }
    
    if let Some(gas_used) = gas_used {
        minimal["gas_used"] = gas_used;
    }
    
    minimal
}

/// Publish a block to Redis Streams
/// Stores a minimal representation to reduce storage size
pub async fn publish_block(
    conn: &mut ConnectionManager,
    height: u64,
    block: &Value,
) -> Result<String> {
    // Extract minimal block data to reduce storage size
    let minimal_block = extract_minimal_block(block);
    let block_json = serde_json::to_string(&minimal_block)?;

    // Use height as entry ID for efficient range queries
    let entry_id = format!("{}-0", height);

    let id: String = conn
        .xadd(
            STREAM_KEY,
            entry_id,
            &[("height", height.to_string()), ("block", block_json)],
        )
        .await?;

    // Trim to keep only latest MAX_BLOCKS
    let len: usize = conn.xlen(STREAM_KEY).await?;
    if len > MAX_BLOCKS {
        let _: () = conn
            .xtrim(STREAM_KEY, redis::streams::StreamMaxlen::Approx(MAX_BLOCKS))
            .await?;
    }

    Ok(id)
}

/// Subscribe to blocks from Redis Streams starting from a specific height or ID
pub async fn read_blocks(
    conn: &mut ConnectionManager,
    last_id: Option<String>,
) -> Result<StreamReadReply> {
    let start_id = last_id.unwrap_or_else(|| "$".to_string());

    let opts = StreamReadOptions::default().block(1000); // Block for 1 second waiting for new messages

    let results: StreamReadReply = conn
        .xread_options(&[STREAM_KEY], &[&start_id], &opts)
        .await?;

    Ok(results)
}

/// Get all blocks for catch-up (from beginning or from specific height)
pub async fn get_catchup_blocks(
    conn: &mut ConnectionManager,
    from_height: Option<u64>,
) -> Result<Vec<(u64, Value, String)>> {
    use redis::streams::StreamRangeReply;

    // If no from_height specified, return empty - client will start from live stream
    let Some(from_height) = from_height else {
        return Ok(Vec::new());
    };

    // Start from next block after from_height
    let start_id = format!("{}-0", from_height + 1);

    // Read only blocks >= from_height using XRANGE with height-based IDs
    let results: StreamRangeReply = conn.xrange(STREAM_KEY, &start_id, "+").await?;

    let mut blocks = Vec::new();

    for stream_id in results.ids {
        // Parse height and block from the entry
        let height: u64 = stream_id
            .map
            .get("height")
            .and_then(|v| match v {
                redis::Value::BulkString(s) => String::from_utf8(s.clone()).ok(),
                redis::Value::SimpleString(s) => Some(s.clone()),
                _ => None,
            })
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let block_json = stream_id
            .map
            .get("block")
            .and_then(|v| match v {
                redis::Value::BulkString(s) => String::from_utf8(s.clone()).ok(),
                redis::Value::SimpleString(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        if let Ok(block) = serde_json::from_str(&block_json) {
            blocks.push((height, block, stream_id.id.clone()));
        }
    }

    Ok(blocks)
}
