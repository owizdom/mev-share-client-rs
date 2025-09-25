use crate::error::{MevShareError, Result};
use crate::types::MevShareNetwork;

/// Predefined network configurations for MEV-Share
pub struct MevShareNetworks;

impl MevShareNetworks {
    /// Ethereum Mainnet configuration
    pub fn ethereum_mainnet() -> MevShareNetwork {
        MevShareNetwork {
            name: "mainnet".to_string(),
            chain_id: 1,
            stream_url: "wss://mev-share.flashbots.net".to_string(),
            api_url: "https://relay.flashbots.net".to_string(),
        }
    }

    /// Ethereum Goerli testnet configuration
    pub fn ethereum_goerli() -> MevShareNetwork {
        MevShareNetwork {
            name: "goerli".to_string(),
            chain_id: 5,
            stream_url: "wss://mev-share-goerli.flashbots.net".to_string(),
            api_url: "https://relay-goerli.flashbots.net".to_string(),
        }
    }

    /// Ethereum Sepolia testnet configuration
    pub fn ethereum_sepolia() -> MevShareNetwork {
        MevShareNetwork {
            name: "sepolia".to_string(),
            chain_id: 11155111,
            stream_url: "wss://mev-share-sepolia.flashbots.net".to_string(),
            api_url: "https://relay-sepolia.flashbots.net".to_string(),
        }
    }

    /// Create a custom network configuration
    pub fn custom(
        name: String,
        chain_id: u64,
        stream_url: String,
        api_url: String,
    ) -> Result<MevShareNetwork> {
        // Validate URLs
        url::Url::parse(&stream_url)
            .map_err(|_| MevShareError::InvalidNetwork)?;
        url::Url::parse(&api_url)
            .map_err(|_| MevShareError::InvalidNetwork)?;

        Ok(MevShareNetwork {
            name,
            chain_id,
            stream_url,
            api_url,
        })
    }

    /// Get network by chain ID
    pub fn from_chain_id(chain_id: u64) -> Result<MevShareNetwork> {
        match chain_id {
            1 => Ok(Self::ethereum_mainnet()),
            5 => Ok(Self::ethereum_goerli()),
            11155111 => Ok(Self::ethereum_sepolia()),
            _ => Err(MevShareError::InvalidNetwork),
        }
    }
}

impl MevShareNetwork {
    /// Validate the network configuration
    pub fn validate(&self) -> Result<()> {
        // Validate URLs
        url::Url::parse(&self.stream_url)
            .map_err(|_| MevShareError::InvalidNetwork)?;
        url::Url::parse(&self.api_url)
            .map_err(|_| MevShareError::InvalidNetwork)?;

        // Validate chain ID
        if self.chain_id == 0 {
            return Err(MevShareError::InvalidNetwork);
        }

        Ok(())
    }

    /// Get the WebSocket URL for streaming
    pub fn stream_url(&self) -> &str {
        &self.stream_url
    }

    /// Get the HTTP API URL
    pub fn api_url(&self) -> &str {
        &self.api_url
    }

    /// Get the chain ID
    pub fn chain_id(&self) -> u64 {
        self.chain_id
    }

    /// Get the network name
    pub fn name(&self) -> &str {
        &self.name
    }
}

