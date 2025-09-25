use crate::error::{MevShareError, Result};
use crate::network::MevShareNetworks;
use crate::types::MevShareNetwork;
use crate::stream::{MevShareStream, StreamBuilder};
use crate::types::{
    BundleParams, BundleResult, BundleSimulationResult, EventHandler, EventHandlerId,
    EventHistoryInfo, EventHistoryQuery, MevShareEvent, SimBundleOptions, TransactionOptions,
    TransactionResult,
};
use ethers::providers::Provider;
use ethers::signers::LocalWallet;
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Main MEV-Share client
#[derive(Clone)]
pub struct MevShareClient {
    network: MevShareNetwork,
    client: Client,
    provider: Arc<Provider<ethers::providers::Http>>,
    auth_signer: Arc<LocalWallet>,
    stream: Arc<RwLock<Option<MevShareStream>>>,
}

impl MevShareClient {
    /// Create a new MEV-Share client
    pub fn new(
        network: MevShareNetwork,
        provider: Arc<Provider<ethers::providers::Http>>,
        auth_signer: Arc<LocalWallet>,
    ) -> Result<Self> {
        network.validate()?;

        Ok(Self {
            network,
            client: Client::new(),
            provider,
            auth_signer,
            stream: Arc::new(RwLock::new(None)),
        })
    }

    /// Create client for Ethereum Mainnet
    pub fn use_ethereum_mainnet(
        provider: Arc<Provider<ethers::providers::Http>>,
        auth_signer: Arc<LocalWallet>,
    ) -> Result<Self> {
        Self::new(MevShareNetworks::ethereum_mainnet(), provider, auth_signer)
    }

    /// Create client for Ethereum Goerli
    pub fn use_ethereum_goerli(
        provider: Arc<Provider<ethers::providers::Http>>,
        auth_signer: Arc<LocalWallet>,
    ) -> Result<Self> {
        Self::new(MevShareNetworks::ethereum_goerli(), provider, auth_signer)
    }

    /// Create client for Ethereum Sepolia
    pub fn use_ethereum_sepolia(
        provider: Arc<Provider<ethers::providers::Http>>,
        auth_signer: Arc<LocalWallet>,
    ) -> Result<Self> {
        Self::new(MevShareNetworks::ethereum_sepolia(), provider, auth_signer)
    }

    /// Create client from network configuration
    pub fn from_network(
        provider: Arc<Provider<ethers::providers::Http>>,
        auth_signer: Arc<LocalWallet>,
        chain_id: u64,
    ) -> Result<Self> {
        let network = MevShareNetworks::from_chain_id(chain_id)?;
        Self::new(network, provider, auth_signer)
    }

    /// Send a transaction to MEV-Share
    pub async fn send_transaction(
        &self,
        signed_tx: &str,
        options: TransactionOptions,
    ) -> Result<TransactionResult> {
        let url = format!("{}/mev/v1/sendTransaction", self.network.api_url());
        
        let payload = json!({
            "tx": signed_tx,
            "hints": options.hints,
            "maxBlockNumber": options.max_block_number,
            "builders": options.builders
        });

        let response = self
            .client
            .post(&url)
            .json(&payload)
            .send()
            .await?;

        if response.status().is_success() {
            let result: TransactionResult = response.json().await?;
            Ok(result)
        } else {
            let error_text = response.text().await?;
            Err(MevShareError::TransactionFailed {
                message: error_text,
            })
        }
    }

    /// Send a bundle to MEV-Share
    pub async fn send_bundle(&self, bundle: BundleParams) -> Result<BundleResult> {
        let url = format!("{}/mev/v1/sendBundle", self.network.api_url());
        
        let response = self
            .client
            .post(&url)
            .json(&bundle)
            .send()
            .await?;

        if response.status().is_success() {
            let result: BundleResult = response.json().await?;
            Ok(result)
        } else {
            let error_text = response.text().await?;
            Err(MevShareError::BundleSimulationFailed {
                message: error_text,
            })
        }
    }

    /// Simulate a bundle
    pub async fn simulate_bundle(
        &self,
        bundle: BundleParams,
        options: Option<SimBundleOptions>,
    ) -> Result<BundleSimulationResult> {
        let url = format!("{}/mev/v1/simulateBundle", self.network.api_url());
        
        let mut payload = json!({
            "bundle": bundle
        });

        if let Some(opts) = options {
            payload["simOptions"] = json!(opts);
        }

        let response = self
            .client
            .post(&url)
            .json(&payload)
            .send()
            .await?;

        if response.status().is_success() {
            let result: BundleSimulationResult = response.json().await?;
            Ok(result)
        } else {
            let error_text = response.text().await?;
            Err(MevShareError::BundleSimulationFailed {
                message: error_text,
            })
        }
    }

    /// Get event history information
    pub async fn get_event_history_info(&self) -> Result<EventHistoryInfo> {
        let url = format!("{}/mev/v1/eventHistory/info", self.network.api_url());
        
        let response = self.client.get(&url).send().await?;

        if response.status().is_success() {
            let info: EventHistoryInfo = response.json().await?;
            Ok(info)
        } else {
            let error_text = response.text().await?;
            Err(MevShareError::NetworkError {
                message: error_text,
            })
        }
    }

    /// Get event history
    pub async fn get_event_history(&self, query: EventHistoryQuery) -> Result<Vec<MevShareEvent>> {
        let url = format!("{}/mev/v1/eventHistory", self.network.api_url());
        
        let response = self
            .client
            .get(&url)
            .query(&query)
            .send()
            .await?;

        if response.status().is_success() {
            let events: Vec<MevShareEvent> = response.json().await?;
            Ok(events)
        } else {
            let error_text = response.text().await?;
            Err(MevShareError::NetworkError {
                message: error_text,
            })
        }
    }

    /// Subscribe to events
    pub async fn subscribe<H>(&self, handler: H) -> Result<EventHandlerId>
    where
        H: EventHandler + 'static,
    {
        let mut stream_guard = self.stream.write().await;
        
        if stream_guard.is_none() {
            *stream_guard = Some(
                StreamBuilder::new()
                    .network_url(self.network.stream_url().to_string())
                    .build()?,
            );
        }

        let stream = stream_guard.as_ref().unwrap();
        stream.subscribe(handler).await
    }

    /// Unsubscribe from events
    pub async fn unsubscribe(&self, handler_id: EventHandlerId) -> Result<()> {
        let stream_guard = self.stream.read().await;
        
        if let Some(stream) = stream_guard.as_ref() {
            stream.unsubscribe(handler_id).await?;
        }

        Ok(())
    }

    /// Start the event stream
    pub async fn start_stream(&self) -> Result<()> {
        let stream_guard = self.stream.read().await;
        
        if let Some(stream) = stream_guard.as_ref() {
            stream.start().await?;
        } else {
            return Err(MevShareError::StreamConnectionFailed {
                message: "Stream not initialized".to_string(),
            });
        }

        Ok(())
    }

    /// Get the current network
    pub fn network(&self) -> &MevShareNetwork {
        &self.network
    }

    /// Get the provider
    pub fn provider(&self) -> &Arc<Provider<ethers::providers::Http>> {
        &self.provider
    }

    /// Get the auth signer
    pub fn auth_signer(&self) -> &Arc<LocalWallet> {
        &self.auth_signer
    }
}

/// Builder for creating MEV-Share clients
pub struct MevShareClientBuilder {
    network: Option<MevShareNetwork>,
    provider: Option<Arc<Provider<ethers::providers::Http>>>,
    auth_signer: Option<Arc<LocalWallet>>,
}

impl MevShareClientBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            network: None,
            provider: None,
            auth_signer: None,
        }
    }

    /// Set the network
    pub fn network(mut self, network: MevShareNetwork) -> Self {
        self.network = Some(network);
        self
    }

    /// Set the provider
    pub fn provider(mut self, provider: Arc<Provider<ethers::providers::Http>>) -> Self {
        self.provider = Some(provider);
        self
    }

    /// Set the auth signer
    pub fn auth_signer(mut self, auth_signer: Arc<LocalWallet>) -> Self {
        self.auth_signer = Some(auth_signer);
        self
    }

    /// Build the client
    pub fn build(self) -> Result<MevShareClient> {
        let network = self.network.ok_or_else(|| MevShareError::InvalidNetwork)?;
        let provider = self.provider.ok_or_else(|| MevShareError::InvalidNetwork)?;
        let auth_signer = self.auth_signer.ok_or_else(|| MevShareError::InvalidNetwork)?;

        MevShareClient::new(network, provider, auth_signer)
    }
}

impl Default for MevShareClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}
