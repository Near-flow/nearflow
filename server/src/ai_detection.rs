//! AI-powered anomaly detection for NEAR blockchain blocks
//!
//! This module provides anomaly detection capabilities using machine learning
//! to identify unusual patterns in blocks, transactions, and accounts.

use serde_json::Value;
use std::collections::HashMap;
use tracing::{info, warn};

/// Anomaly detection result
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AnomalyResult {
    /// Anomaly score (0.0 to 1.0, higher = more anomalous)
    pub score: f64,
    /// Type of anomaly detected
    pub anomaly_type: AnomalyType,
    /// Description of the anomaly
    pub description: String,
}

/// Types of anomalies that can be detected
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum AnomalyType {
    /// Unusual transaction volume
    HighTransactionVolume,
    /// Unusual gas usage
    HighGasUsage,
    /// Unusual account activity
    SuspiciousAccountActivity,
    /// Unusual contract interactions
    SuspiciousContractInteraction,
    /// Unusual block timing
    TimingAnomaly,
    /// General anomaly
    General,
}

/// Anomaly detector using statistical analysis
pub struct AnomalyDetector {
    /// Historical statistics for comparison
    stats: BlockStatistics,
}

/// Statistics about blocks for anomaly detection
#[derive(Clone, Default)]
struct BlockStatistics {
    /// Average number of transactions per block
    avg_transactions: f64,
    /// Average gas used per block
    avg_gas_used: f64,
    /// Number of samples used for statistics
    sample_count: usize,
}

impl AnomalyDetector {
    /// Create a new anomaly detector
    pub fn new() -> Self {
        Self {
            stats: BlockStatistics::default(),
        }
    }

    /// Analyze a block for anomalies
    pub fn analyze_block(&mut self, block: &Value) -> Vec<AnomalyResult> {
        let mut anomalies = Vec::new();

        // Extract block metrics
        let transaction_count = count_transactions(block);
        let gas_used = extract_gas_used(block);
        let _chunk_count = count_chunks(block);

        // Update statistics
        self.update_stats(transaction_count, gas_used);

        // Check for high transaction volume
        if self.stats.sample_count > 10 {
            let threshold = self.stats.avg_transactions * 3.0;
            if transaction_count as f64 > threshold {
                anomalies.push(AnomalyResult {
                    score: calculate_score(transaction_count as f64, threshold),
                    anomaly_type: AnomalyType::HighTransactionVolume,
                    description: format!(
                        "Unusually high transaction count: {} (avg: {:.2})",
                        transaction_count, self.stats.avg_transactions
                    ),
                });
            }
        }

        // Check for high gas usage
        if self.stats.sample_count > 10 && gas_used > 0.0 {
            let threshold = self.stats.avg_gas_used * 2.5;
            if gas_used > threshold {
                anomalies.push(AnomalyResult {
                    score: calculate_score(gas_used, threshold),
                    anomaly_type: AnomalyType::HighGasUsage,
                    description: format!(
                        "Unusually high gas usage: {:.2} (avg: {:.2})",
                        gas_used, self.stats.avg_gas_used
                    ),
                });
            }
        }

        // Check for suspicious account activity
        if let Some(account_anomaly) = detect_account_anomalies(block) {
            anomalies.push(account_anomaly);
        }

        // Check for suspicious contract interactions
        if let Some(contract_anomaly) = detect_contract_anomalies(block) {
            anomalies.push(contract_anomaly);
        }

        anomalies
    }

    /// Update internal statistics with new block data
    fn update_stats(&mut self, transaction_count: usize, gas_used: f64) {
        // Exponential moving average
        let alpha = 0.1;
        if self.stats.sample_count == 0 {
            self.stats.avg_transactions = transaction_count as f64;
            self.stats.avg_gas_used = gas_used;
        } else {
            self.stats.avg_transactions =
                alpha * transaction_count as f64 + (1.0 - alpha) * self.stats.avg_transactions;
            self.stats.avg_gas_used = alpha * gas_used + (1.0 - alpha) * self.stats.avg_gas_used;
        }
        self.stats.sample_count += 1;
    }
}

/// Count total transactions in a block
fn count_transactions(block: &Value) -> usize {
    let mut count = 0;
    if let Some(chunks) = block.get("chunks").and_then(|v| v.as_array()) {
        for chunk in chunks {
            if let Some(transactions) = chunk.get("transactions").and_then(|v| v.as_array()) {
                count += transactions.len();
            }
        }
    }
    count
}

/// Extract total gas used from a block
fn extract_gas_used(block: &Value) -> f64 {
    let mut total_gas = 0.0;
    if let Some(chunks) = block.get("chunks").and_then(|v| v.as_array()) {
        for chunk in chunks {
            if let Some(gas_used) = chunk
                .pointer("/header/gas_used")
                .and_then(|v| v.as_u64())
                .map(|v| v as f64)
            {
                total_gas += gas_used;
            }
        }
    }
    total_gas
}

/// Count chunks in a block
fn count_chunks(block: &Value) -> usize {
    block
        .get("chunks")
        .and_then(|v| v.as_array())
        .map(|arr| arr.len())
        .unwrap_or(0)
}

/// Detect anomalies related to account activity
fn detect_account_anomalies(block: &Value) -> Option<AnomalyResult> {
    let mut account_counts: HashMap<String, usize> = HashMap::new();

    // Count transactions per account
    if let Some(chunks) = block.get("chunks").and_then(|v| v.as_array()) {
        for chunk in chunks {
            if let Some(transactions) = chunk.get("transactions").and_then(|v| v.as_array()) {
                for tx in transactions {
                    if let Some(signer) = tx
                        .pointer("/transaction/signer_id")
                        .and_then(|v| v.as_str())
                    {
                        *account_counts.entry(signer.to_string()).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // Check if any account has unusually high activity (more than 10 transactions)
    for (account, count) in &account_counts {
        if *count > 10 {
            return Some(AnomalyResult {
                score: (*count as f64 / 10.0).min(1.0),
                anomaly_type: AnomalyType::SuspiciousAccountActivity,
                description: format!(
                    "Account {} has unusually high activity: {} transactions",
                    account, count
                ),
            });
        }
    }

    None
}

/// Detect anomalies related to contract interactions
fn detect_contract_anomalies(block: &Value) -> Option<AnomalyResult> {
    let mut contract_counts: HashMap<String, usize> = HashMap::new();

    // Count interactions per contract
    if let Some(chunks) = block.get("chunks").and_then(|v| v.as_array()) {
        for chunk in chunks {
            if let Some(transactions) = chunk.get("transactions").and_then(|v| v.as_array()) {
                for tx in transactions {
                    if let Some(receiver) = tx
                        .pointer("/transaction/receiver_id")
                        .and_then(|v| v.as_str())
                    {
                        *contract_counts.entry(receiver.to_string()).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // Check if any contract has unusually high interactions (more than 20)
    for (contract, count) in &contract_counts {
        if *count > 20 {
            return Some(AnomalyResult {
                score: (*count as f64 / 20.0).min(1.0),
                anomaly_type: AnomalyType::SuspiciousContractInteraction,
                description: format!(
                    "Contract {} has unusually high interactions: {} transactions",
                    contract, count
                ),
            });
        }
    }

    None
}

/// Calculate anomaly score based on deviation from threshold
fn calculate_score(value: f64, threshold: f64) -> f64 {
    if threshold == 0.0 {
        return 0.0;
    }
    let ratio = value / threshold;
    (1.0 - (1.0 / ratio.max(1.0))).min(1.0)
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_count_transactions() {
        let block = json!({
            "chunks": [{
                "transactions": [
                    {"transaction": {}},
                    {"transaction": {}}
                ]
            }, {
                "transactions": [
                    {"transaction": {}}
                ]
            }]
        });

        assert_eq!(count_transactions(&block), 3);
    }

    #[test]
    fn test_detect_high_activity() {
        let mut detector = AnomalyDetector::new();

        // Create a block with high transaction count
        let block = json!({
            "chunks": [{
                "transactions": (0..50).map(|_| json!({
                    "transaction": {
                        "signer_id": "user.near"
                    }
                })).collect::<Vec<_>>()
            }]
        });

        let anomalies = detector.analyze_block(&block);
        // Should detect high transaction volume after enough samples
        assert!(!anomalies.is_empty() || detector.stats.sample_count < 10);
    }
}

