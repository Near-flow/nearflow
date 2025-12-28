//! Contract and transaction filtering logic
//!
//! This module provides filtering capabilities for blocks, transactions, and receipts
//! based on contract addresses, account IDs, and transaction types.

use serde_json::Value;
use std::collections::HashSet;

/// Filter criteria for blocks and transactions
#[derive(Clone, Debug, Default)]
pub struct FilterCriteria {
    /// Contract addresses to filter by (empty = all contracts)
    pub contracts: HashSet<String>,
    /// Account IDs to filter by (empty = all accounts)
    pub accounts: HashSet<String>,
    /// Transaction types to filter by (empty = all types)
    pub transaction_types: HashSet<String>,
}

impl FilterCriteria {
    /// Create a new empty filter (matches everything)
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if a block matches the filter criteria
    pub fn matches_block(&self, block: &Value) -> bool {
        // If no filters are set, match everything
        if self.contracts.is_empty()
            && self.accounts.is_empty()
            && self.transaction_types.is_empty()
        {
            return true;
        }

        // Check chunks and their transactions/receipts
        if let Some(chunks) = block.get("chunks").and_then(|v| v.as_array()) {
            for chunk in chunks {
                if self.matches_chunk(chunk) {
                    return true;
                }
            }
        }

        false
    }

    /// Check if a chunk matches the filter criteria
    fn matches_chunk(&self, chunk: &Value) -> bool {
        // Check transactions in the chunk
        if let Some(transactions) = chunk.get("transactions").and_then(|v| v.as_array()) {
            for tx in transactions {
                if self.matches_transaction(tx) {
                    return true;
                }
            }
        }

        // Check receipts in the chunk
        if let Some(receipts) = chunk.get("receipts").and_then(|v| v.as_array()) {
            for receipt in receipts {
                if self.matches_receipt(receipt) {
                    return true;
                }
            }
        }

        false
    }

    /// Check if a transaction matches the filter criteria
    fn matches_transaction(&self, tx: &Value) -> bool {
        // Check transaction type filter
        if !self.transaction_types.is_empty() {
            let tx_type = get_transaction_type(tx);
            if !self.transaction_types.contains(&tx_type) {
                return false;
            }
        }

        // Check account filter (sender or receiver)
        if !self.accounts.is_empty() {
            let sender = tx
                .pointer("/transaction/signer_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let receiver = tx
                .pointer("/transaction/receiver_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            if !self.accounts.contains(sender) && !self.accounts.contains(receiver) {
                return false;
            }
        }

        // Check contract filter (receiver_id is typically the contract)
        if !self.contracts.is_empty() {
            let receiver = tx
                .pointer("/transaction/receiver_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            if !self.contracts.contains(receiver) {
                return false;
            }
        }

        true
    }

    /// Check if a receipt matches the filter criteria
    fn matches_receipt(&self, receipt: &Value) -> bool {
        // Check account filter (receiver_id)
        if !self.accounts.is_empty() {
            let receiver = receipt
                .pointer("/receipt/receiver_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            if !self.accounts.contains(receiver) {
                return false;
            }
        }

        // Check contract filter
        if !self.contracts.is_empty() {
            let receiver = receipt
                .pointer("/receipt/receiver_id")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            if !self.contracts.contains(receiver) {
                return false;
            }
        }

        true
    }
}

/// Extract transaction type from a transaction JSON
fn get_transaction_type(tx: &Value) -> String {
    // Check for function call
    if tx.pointer("/transaction/actions/0/FunctionCall").is_some() {
        return "FunctionCall".to_string();
    }

    // Check for transfer
    if tx.pointer("/transaction/actions/0/Transfer").is_some() {
        return "Transfer".to_string();
    }

    // Check for deploy contract
    if tx.pointer("/transaction/actions/0/DeployContract").is_some() {
        return "DeployContract".to_string();
    }

    // Check for stake
    if tx.pointer("/transaction/actions/0/Stake").is_some() {
        return "Stake".to_string();
    }

    // Check for add key
    if tx.pointer("/transaction/actions/0/AddKey").is_some() {
        return "AddKey".to_string();
    }

    // Check for delete key
    if tx.pointer("/transaction/actions/0/DeleteKey").is_some() {
        return "DeleteKey".to_string();
    }

    // Check for delete account
    if tx.pointer("/transaction/actions/0/DeleteAccount").is_some() {
        return "DeleteAccount".to_string();
    }

    // Default to unknown
    "Unknown".to_string()
}

/// Parse filter criteria from query parameters
pub fn parse_filters(
    contracts: Option<&str>,
    accounts: Option<&str>,
    transaction_types: Option<&str>,
) -> FilterCriteria {
    let mut criteria = FilterCriteria::new();

    if let Some(contracts_str) = contracts {
        for contract in contracts_str.split(',') {
            let contract = contract.trim().to_string();
            if !contract.is_empty() {
                criteria.contracts.insert(contract);
            }
        }
    }

    if let Some(accounts_str) = accounts {
        for account in accounts_str.split(',') {
            let account = account.trim().to_string();
            if !account.is_empty() {
                criteria.accounts.insert(account);
            }
        }
    }

    if let Some(types_str) = transaction_types {
        for tx_type in types_str.split(',') {
            let tx_type = tx_type.trim().to_string();
            if !tx_type.is_empty() {
                criteria.transaction_types.insert(tx_type);
            }
        }
    }

    criteria
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_filter_by_contract() {
        let mut criteria = FilterCriteria::new();
        criteria.contracts.insert("contract.near".to_string());

        let block = json!({
            "chunks": [{
                "transactions": [{
                    "transaction": {
                        "receiver_id": "contract.near",
                        "signer_id": "user.near"
                    }
                }]
            }]
        });

        assert!(criteria.matches_block(&block));
    }

    #[test]
    fn test_filter_by_account() {
        let mut criteria = FilterCriteria::new();
        criteria.accounts.insert("user.near".to_string());

        let block = json!({
            "chunks": [{
                "transactions": [{
                    "transaction": {
                        "receiver_id": "contract.near",
                        "signer_id": "user.near"
                    }
                }]
            }]
        });

        assert!(criteria.matches_block(&block));
    }

    #[test]
    fn test_filter_by_transaction_type() {
        let mut criteria = FilterCriteria::new();
        criteria.transaction_types.insert("FunctionCall".to_string());

        let block = json!({
            "chunks": [{
                "transactions": [{
                    "transaction": {
                        "actions": [{
                            "FunctionCall": {
                                "method_name": "transfer"
                            }
                        }]
                    }
                }]
            }]
        });

        assert!(criteria.matches_block(&block));
    }

    #[test]
    fn test_empty_filter_matches_all() {
        let criteria = FilterCriteria::new();

        let block = json!({
            "chunks": [{
                "transactions": [{
                    "transaction": {
                        "receiver_id": "contract.near"
                    }
                }]
            }]
        });

        assert!(criteria.matches_block(&block));
    }
}

