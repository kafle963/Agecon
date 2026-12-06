use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use agentlayer_backend::{
    config::AppConfig,
    database,
    mcp,
    services::rate_limiter::RateLimiter,
};

/// Standalone Agecon MCP Server (stdio transport).
/// Logs to stderr so stdout remains clean for JSON-RPC MCP frames.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentlayer_backend=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();

    let config = AppConfig::from_env();
    let pool = database::init_pool_and_migrate(&config.database_url).await?;
    let rate_limiter = RateLimiter::new(60, 60);

    mcp::run_stdio_server(pool, rate_limiter).await?;
    Ok(())
}
