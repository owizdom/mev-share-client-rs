use thiserror::Error;

#[derive(Error, Debug)]
pub enum MevShareError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("WebSocket error: {0}")]
    WebSocketError(#[from] tokio_tungstenite::tungstenite::Error),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Ethers error: {0}")]
    EthersError(#[from] ethers::providers::ProviderError),
    
    #[error("URL parsing error: {0}")]
    UrlError(#[from] url::ParseError),
    
    #[error("Invalid network configuration")]
    InvalidNetwork,
    
    #[error("Authentication failed")]
    AuthenticationFailed,
    
    #[error("Bundle simulation failed: {message}")]
    BundleSimulationFailed { message: String },
    
    #[error("Transaction failed: {message}")]
    TransactionFailed { message: String },
    
    #[error("Stream connection failed: {message}")]
    StreamConnectionFailed { message: String },
    
    #[error("Invalid transaction: {message}")]
    InvalidTransaction { message: String },
    
    #[error("Invalid bundle: {message}")]
    InvalidBundle { message: String },
    
    #[error("Network error: {message}")]
    NetworkError { message: String },
    
    #[error("Timeout error: {message}")]
    TimeoutError { message: String },
}

pub type Result<T> = std::result::Result<T, MevShareError>;

