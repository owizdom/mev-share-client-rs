use mev_share_client_rs::{
    MevShareClient, MevShareClientBuilder, MevShareNetworks, EventHandler, EventHandlerId,
    PendingTransaction, PendingBundle, TransactionOptions, BundleParams, InclusionSettings,
    BundleBodyItem, HintPreferences, DefaultEventHandler,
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

    println!("MEV-Share client created successfully!");
    println!("Network: {}", client.network().name());
    println!("Chain ID: {}", client.network().chain_id());

    // Example: Subscribe to events
    let handler = DefaultEventHandler::new(
        |tx: PendingTransaction| {
            println!("Received pending transaction: {:?}", tx.hash);
        },
        |bundle: PendingBundle| {
            println!("Received pending bundle: {:?}", bundle.hash);
        },
    );

    let handler_id = client.subscribe(handler).await?;
    println!("Subscribed to events with ID: {:?}", handler_id);

    // Example: Send a transaction with hints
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

    // Note: You would need to create and sign a transaction first
    // let signed_tx = "0x..."; // Your signed transaction
    // let result = client.send_transaction(signed_tx, tx_options).await?;
    // println!("Transaction result: {:?}", result);

    // Example: Send a bundle
    let bundle_params = BundleParams {
        inclusion: InclusionSettings {
            block: 1000000,
            max_block: Some(1000005),
        },
        body: vec![
            // BundleBodyItem::Hash { hash: "0x...".parse()? },
            // BundleBodyItem::Transaction { tx: "0x...".to_string(), can_revert: false },
        ],
        privacy: None,
    };

    // let bundle_result = client.send_bundle(bundle_params).await?;
    // println!("Bundle result: {:?}", bundle_result);

    // Example: Get event history info
    let history_info = client.get_event_history_info().await?;
    println!("Event history info: {:?}", history_info);

    // Start the stream (this will run indefinitely)
    println!("Starting event stream...");
    client.start_stream().await?;

    Ok(())
}
