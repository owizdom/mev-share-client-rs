use mev_share_client_rs::{
    MevShareClient, EventHistoryQuery,
};
use ethers::providers::Provider;
use ethers::signers::{LocalWallet, Signer};
use std::sync::Arc;
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Set up provider and signer
    let provider = Arc::new(Provider::try_from("https://eth-goerli.g.alchemy.com/v2/YOUR_API_KEY")?);
    let wallet = LocalWallet::new(&mut rand::thread_rng());
    let auth_signer = Arc::new(wallet);

    // Create MEV-Share client for Goerli
    let client = MevShareClient::use_ethereum_goerli(provider, auth_signer)?;

    println!("MEV-Share client created for network: {}", client.network().name());

    // Get event history information
    println!("Fetching event history info...");
    let history_info = client.get_event_history_info().await?;
    
    println!("Event History Info:");
    println!("  Total events: {}", history_info.count);
    println!("  Min block: {}", history_info.min_block);
    println!("  Max block: {}", history_info.max_block);
    println!("  Min timestamp: {}", history_info.min_timestamp);
    println!("  Max timestamp: {}", history_info.max_timestamp);
    println!("  Max limit per request: {}", history_info.max_limit);

    // Query recent events
    println!("\nFetching recent events...");
    let query = EventHistoryQuery {
        limit: Some(10),
        offset: Some(0),
        block_start: Some(history_info.max_block.saturating_sub(1000)),
        block_end: Some(history_info.max_block),
        timestamp_start: None,
        timestamp_end: None,
    };

    let events = client.get_event_history(query).await?;
    
    println!("Found {} recent events:", events.len());
    for (i, event) in events.iter().enumerate() {
        match event {
            mev_share_client_rs::MevShareEvent::Transaction(tx) => {
                println!("  {}: Transaction {:?}", i + 1, tx.hash);
                if let Some(value) = tx.value {
                    println!("    Value: {} wei", value);
                }
                if let Some(gas_price) = tx.gas_price {
                    println!("    Gas Price: {} gwei", gas_price / 1_000_000_000);
                }
            }
            mev_share_client_rs::MevShareEvent::Bundle(bundle) => {
                println!("  {}: Bundle {:?}", i + 1, bundle.hash);
            }
        }
    }

    // Query events by timestamp
    println!("\nFetching events from last hour...");
    let current_timestamp = chrono::Utc::now().timestamp() as u64;
    let one_hour_ago = current_timestamp - 3600;

    let query = EventHistoryQuery {
        limit: Some(20),
        offset: Some(0),
        block_start: None,
        block_end: None,
        timestamp_start: Some(one_hour_ago),
        timestamp_end: Some(current_timestamp),
    };

    let recent_events = client.get_event_history(query).await?;
    
    println!("Found {} events from the last hour:", recent_events.len());
    for (i, event) in recent_events.iter().enumerate() {
        match event {
            mev_share_client_rs::MevShareEvent::Transaction(tx) => {
                println!("  {}: Transaction {:?}", i + 1, tx.hash);
            }
            mev_share_client_rs::MevShareEvent::Bundle(bundle) => {
                println!("  {}: Bundle {:?}", i + 1, bundle.hash);
            }
        }
    }

    Ok(())
}
