use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ethers::types::{H160, H256, U256, U64};

/// Network configuration for MEV-Share
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MevShareNetwork {
    pub name: String,
    pub chain_id: u64,
    pub stream_url: String,
    pub api_url: String,
}

/// Hint preferences for transaction privacy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HintPreferences {
    #[serde(default)]
    pub logs: bool,
    #[serde(default)]
    pub calldata: bool,
    #[serde(default)]
    pub function_selector: bool,
    #[serde(default)]
    pub contract_address: bool,
    #[serde(default)]
    pub tx_hash: bool,
}

/// Transaction options for MEV-Share
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionOptions {
    pub hints: HintPreferences,
    pub max_block_number: Option<u64>,
    pub builders: Option<Vec<String>>,
}

/// Privacy settings for bundles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySettings {
    pub hints: HintPreferences,
}

/// Inclusion settings for bundles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InclusionSettings {
    pub block: u64,
    pub max_block: Option<u64>,
}

/// Bundle body item - can be either a transaction hash or signed transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BundleBodyItem {
    Hash { hash: H256 },
    Transaction { 
        tx: String, 
        #[serde(default)]
        can_revert: bool 
    },
}

/// Bundle parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleParams {
    pub inclusion: InclusionSettings,
    pub body: Vec<BundleBodyItem>,
    pub privacy: Option<PrivacySettings>,
}

/// Simulation bundle options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimBundleOptions {
    pub parent_block: Option<u64>,
    pub block_number: Option<u64>,
    pub coinbase: Option<H160>,
    pub timestamp: Option<u64>,
    pub gas_limit: Option<u64>,
    pub base_fee: Option<U256>,
    pub timeout: Option<u64>,
}

/// Pending transaction from the event stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingTransaction {
    pub hash: H256,
    pub logs: Option<Vec<Log>>,
    pub calldata: Option<String>,
    pub function_selector: Option<String>,
    pub contract_address: Option<H160>,
    pub gas_used: Option<U256>,
    pub gas_price: Option<U256>,
    pub max_fee_per_gas: Option<U256>,
    pub max_priority_fee_per_gas: Option<U256>,
    pub value: Option<U256>,
    pub to: Option<H160>,
    pub from: Option<H160>,
    pub nonce: Option<U64>,
    pub block_number: Option<u64>,
    pub transaction_index: Option<u64>,
}

/// Log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Log {
    pub address: H160,
    pub topics: Vec<H256>,
    pub data: String,
    pub block_number: Option<u64>,
    pub transaction_hash: Option<H256>,
    pub transaction_index: Option<u64>,
    pub block_hash: Option<H256>,
    pub log_index: Option<u64>,
    pub removed: Option<bool>,
}

/// Pending bundle from the event stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingBundle {
    pub hash: H256,
    pub logs: Option<Vec<Log>>,
    pub calldata: Option<String>,
    pub function_selector: Option<String>,
    pub contract_address: Option<H160>,
    pub gas_used: Option<U256>,
    pub gas_price: Option<U256>,
    pub max_fee_per_gas: Option<U256>,
    pub max_priority_fee_per_gas: Option<U256>,
    pub value: Option<U256>,
    pub to: Option<H160>,
    pub from: Option<H160>,
    pub nonce: Option<U64>,
    pub block_number: Option<u64>,
    pub transaction_index: Option<u64>,
}

/// Event types from the stream
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MevShareEvent {
    #[serde(rename = "transaction")]
    Transaction(PendingTransaction),
    #[serde(rename = "bundle")]
    Bundle(PendingBundle),
}

/// Event history info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventHistoryInfo {
    pub count: u64,
    pub min_block: u64,
    pub max_block: u64,
    pub min_timestamp: u64,
    pub max_timestamp: u64,
    pub max_limit: u64,
}

/// Event history query parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventHistoryQuery {
    pub limit: Option<u64>,
    pub offset: Option<u64>,
    pub block_start: Option<u64>,
    pub block_end: Option<u64>,
    pub timestamp_start: Option<u64>,
    pub timestamp_end: Option<u64>,
}

/// Bundle simulation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleSimulationResult {
    pub success: bool,
    pub gas_used: Option<U256>,
    pub error: Option<String>,
    pub logs: Option<Vec<Log>>,
    pub state_changes: Option<HashMap<String, String>>,
}

/// Transaction result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionResult {
    pub success: bool,
    pub hash: Option<H256>,
    pub error: Option<String>,
    pub gas_used: Option<U256>,
}

/// Bundle result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleResult {
    pub success: bool,
    pub bundle_hash: Option<H256>,
    pub error: Option<String>,
    pub gas_used: Option<U256>,
}

/// Event handler ID for unsubscribing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventHandlerId(pub uuid::Uuid);

impl EventHandlerId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }
}

/// Event handler trait for handling MEV-Share events
pub trait EventHandler: Send + Sync {
    fn handle_transaction(&self, tx: PendingTransaction);
    fn handle_bundle(&self, bundle: PendingBundle);
}

/// Default implementation of EventHandler
pub struct DefaultEventHandler<F1, F2> 
where
    F1: Fn(PendingTransaction) + Send + Sync,
    F2: Fn(PendingBundle) + Send + Sync,
{
    tx_handler: F1,
    bundle_handler: F2,
}

impl<F1, F2> DefaultEventHandler<F1, F2>
where
    F1: Fn(PendingTransaction) + Send + Sync,
    F2: Fn(PendingBundle) + Send + Sync,
{
    pub fn new(tx_handler: F1, bundle_handler: F2) -> Self {
        Self {
            tx_handler,
            bundle_handler,
        }
    }
}

impl<F1, F2> EventHandler for DefaultEventHandler<F1, F2>
where
    F1: Fn(PendingTransaction) + Send + Sync,
    F2: Fn(PendingBundle) + Send + Sync,
{
    fn handle_transaction(&self, tx: PendingTransaction) {
        (self.tx_handler)(tx);
    }

    fn handle_bundle(&self, bundle: PendingBundle) {
        (self.bundle_handler)(bundle);
    }
}
