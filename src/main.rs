mod commands;
mod networking;
mod persistance;
mod storage;

use tokio::signal;

use crate::storage::Storage;

#[tokio::main]
async fn main() {
    // Bind to connection on port 6379
    println!("Redis-lite server starting...");

    let storage = Storage::new();

    persistance::load_from_file(&storage);

    let store_for_shutdown = storage.clone();

    tokio::spawn(async move {
        signal::ctrl_c()
            .await
            .expect("Failed to listen for shutdown signal");
        println!("Shutting down...");
        persistance::save_to_file(&store_for_shutdown);
        std::process::exit(0);
    });

    if let Err(e) = networking::run_tcp_server("127.0.0.1:6379", storage).await {
        eprintln!("Server error: {}", e);
    }
}
