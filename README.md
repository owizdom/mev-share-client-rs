# MEV-Share Client (Rust)

A Rust client library for Flashbots MEV-Share, providing a high-performance interface to interact with the MEV-Share protocol.

## Features

- **Full MEV-Share Protocol Support**: Send transactions, bundles, and subscribe to events
- **Multiple Network Support**: Ethereum Mainnet, Goerli, Sepolia, and custom networks
- **WebSocket Streaming**: Real-time event streaming for pending transactions and bundles
- **Bundle Simulation**: Test bundles before sending them
- **Event History**: Query historical MEV-Share events
- **Type Safety**: Comprehensive Rust types for all MEV-Share operations
- **Async/Await**: Built on Tokio for high-performance async operations

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
mev-share-client-rs = "0.1.0"
ethers = { version = "2.0", features = ["rustls"] }
tokio = { version = "1.0", features = ["full"] }
```

## Quick Start

### Basic Usage

```rust
use mev_share_client_rs::{MevShareClient, MevShareNetworks, EventHandler, PendingTransaction, PendingBundle, DefaultEventHandler};
use ethers::providers::{JsonRpcProvider, Provider};
use ethers::signers::{LocalWallet, Signer};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set up provider and signer
    let provider = Arc::new(Provider::<JsonRpcProvider>::try_from("https://eth-goerli.g.alchemy.com/v2/YOUR_API_KEY")?);
    let wallet = LocalWallet::new(&mut rand::thread_rng());
    let auth_signer = Arc::new(wallet);

    // Create MEV-Share client for Goerli
    let client = MevShareClient::use_ethereum_goerli(provider, auth_signer)?;

    // Subscribe to events
    let handler = DefaultEventHandler::new(
        |tx: PendingTransaction| {
            println!("Received pending transaction: {:?}", tx.hash);
        },
        |bundle: PendingBundle| {
            println!("Received pending bundle: {:?}", bundle.hash);
        },
    );

    let handler_id = client.subscribe(handler).await?;
    
    // Start the event stream
    client.start_stream().await?;

    Ok(())
}
```

### Send a Transaction

```rust
use mev_share_client_rs::{MevShareClient, TransactionOptions, HintPreferences};
use ethers::types::{TransactionRequest, U256};

// Create transaction options with hints
let tx_options = TransactionOptions {
    hints: HintPreferences {
        logs: true,
        calldata: false,
        function_selector: true,
        contract_address: true,
        tx_hash: false,
    },
    max_block_number: Some(1000000),
    builders: Some(vec!["flashbots".to_string()]),
};

// Send the transaction
let result = client.send_transaction(&signed_tx_hex, tx_options).await?;
```

### Send a Bundle

```rust
use mev_share_client_rs::{BundleParams, InclusionSettings, BundleBodyItem};

let bundle_params = BundleParams {
    inclusion: InclusionSettings {
        block: target_block,
        max_block: Some(target_block + 5),
    },
    body: vec![
        BundleBodyItem::Hash { hash: target_tx_hash },
        BundleBodyItem::Transaction { 
            tx: signed_backrun_tx, 
            can_revert: false 
        },
    ],
    privacy: None,
};

let result = client.send_bundle(bundle_params).await?;
```

### Simulate a Bundle

```rust
use mev_share_client_rs::{SimBundleOptions};

let sim_options = SimBundleOptions {
    parent_block: Some(target_block - 1),
    block_number: Some(target_block),
    coinbase: None,
    timestamp: None,
    gas_limit: None,
    base_fee: None,
    timeout: None,
};

let result = client.simulate_bundle(bundle_params, Some(sim_options)).await?;
```

## Network Support

The client supports multiple networks out of the box:

```rust
// Ethereum Mainnet
let client = MevShareClient::use_ethereum_mainnet(provider, auth_signer)?;

// Ethereum Goerli
let client = MevShareClient::use_ethereum_goerli(provider, auth_signer)?;

// Ethereum Sepolia
let client = MevShareClient::use_ethereum_sepolia(provider, auth_signer)?;

// Custom network
let network = MevShareNetworks::custom(
    "custom".to_string(),
    12345,
    "wss://custom-mev-share.com".to_string(),
    "https://custom-relay.com".to_string(),
)?;
let client = MevShareClient::new(network, provider, auth_signer)?;
```

## Event Handling

### Custom Event Handlers

```rust
use mev_share_client_rs::{EventHandler, PendingTransaction, PendingBundle};

struct MyEventHandler {
    // Your state here
}

impl EventHandler for MyEventHandler {
    fn handle_transaction(&self, tx: PendingTransaction) {
        // Handle pending transaction
        println!("New transaction: {:?}", tx.hash);
    }

    fn handle_bundle(&self, bundle: PendingBundle) {
        // Handle pending bundle
        println!("New bundle: {:?}", bundle.hash);
    }
}

let handler = MyEventHandler { /* ... */ };
let handler_id = client.subscribe(handler).await?;
```

### Unsubscribing

```rust
client.unsubscribe(handler_id).await?;
```

## Event History

Query historical MEV-Share events:

```rust
use mev_share_client_rs::{EventHistoryQuery};

// Get event history info
let info = client.get_event_history_info().await?;
println!("Total events: {}", info.count);

// Query recent events
let query = EventHistoryQuery {
    limit: Some(100),
    offset: Some(0),
    block_start: Some(1000000),
    block_end: Some(1000100),
    timestamp_start: None,
    timestamp_end: None,
};

let events = client.get_event_history(query).await?;
```

## Examples

The repository includes several examples:

- `basic_usage.rs` - Basic client setup and event subscription
- `send_transaction.rs` - Send a transaction with hints
- `backrun_example.rs` - Backrun bot that watches for opportunities
- `event_history.rs` - Query historical events

Run an example:

```bash
cargo run --example basic_usage
cargo run --example send_transaction
cargo run --example backrun_example
cargo run --example event_history
```

## API Reference

### MevShareClient

The main client struct providing all MEV-Share functionality.

#### Methods

- `new(network, provider, auth_signer)` - Create a new client
- `use_ethereum_mainnet(provider, auth_signer)` - Create client for mainnet
- `use_ethereum_goerli(provider, auth_signer)` - Create client for Goerli
- `use_ethereum_sepolia(provider, auth_signer)` - Create client for Sepolia
- `send_transaction(signed_tx, options)` - Send a transaction
- `send_bundle(bundle_params)` - Send a bundle
- `simulate_bundle(bundle_params, options)` - Simulate a bundle
- `subscribe(handler)` - Subscribe to events
- `unsubscribe(handler_id)` - Unsubscribe from events
- `start_stream()` - Start the event stream
- `get_event_history_info()` - Get event history information
- `get_event_history(query)` - Query event history

### Types

- `TransactionOptions` - Options for sending transactions
- `BundleParams` - Parameters for sending bundles
- `HintPreferences` - Privacy hints for transactions
- `PendingTransaction` - Pending transaction from event stream
- `PendingBundle` - Pending bundle from event stream
- `MevShareEvent` - Event from the stream (transaction or bundle)
- `EventHandler` - Trait for handling events

## Error Handling

The library uses `thiserror` for comprehensive error handling:

```rust
use mev_share_client_rs::{MevShareError, Result};

match client.send_transaction(&tx, options).await {
    Ok(result) => println!("Success: {:?}", result),
    Err(MevShareError::TransactionFailed { message }) => {
        println!("Transaction failed: {}", message);
    }
    Err(e) => println!("Other error: {}", e),
}
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [Flashbots](https://flashbots.net/) for the MEV-Share protocol
- [Ethers.rs](https://github.com/gakonst/ethers-rs) for Ethereum integration
- [Tokio](https://tokio.rs/) for async runtime
