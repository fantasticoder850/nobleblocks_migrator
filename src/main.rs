use anyhow::Result;
use dotenv::dotenv;
use nobleblocks_migrator::migrator::Migrator;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from .env file
    dotenv().ok();

    // Initialize tracing with more verbose output
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .init();

    info!("Starting NobleBlocks data migration");
    info!("=====================================");

    let mut migrator = Migrator::new().await?;
    
    match migrator.run_migration().await {
        Ok(_) => {
            info!("Migration completed successfully!");
            Ok(())
        }
        Err(e) => {
            error!("Migration failed: {}", e);
            Err(e)
        }
    }
}