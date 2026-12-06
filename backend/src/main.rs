use std::net::SocketAddr;
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use agentlayer_backend::{
    config::AppConfig,
    database,
    handlers::AppState,
    routes,
    services::{agent_auth::PerAgentRateLimiter, rate_limiter::RateLimiter},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentlayer_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();

    tracing::info!("Connecting to PostgreSQL and running migrations...");
    let pool = database::init_pool_and_migrate(&config.database_url).await?;

    let rate_limiter = RateLimiter::new(config.scan_rate_limit_per_minute, 60);
    let agent_rate_limiter = RateLimiter::new(60, 60);
    let per_agent_rate_limiter = PerAgentRateLimiter::new();
    let state = AppState {
        pool: pool.clone(),
        config: config.clone(),
        rate_limiter,
        agent_rate_limiter,
        per_agent_rate_limiter,
    };

    let cors = if config.cors_origin == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    } else if let Ok(origin) = config.cors_origin.parse::<axum::http::HeaderValue>() {
        CorsLayer::new()
            .allow_origin(AllowOrigin::exact(origin))
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        tracing::warn!(
            "Invalid CORS_ORIGIN '{}'; falling back to AllowOrigin::any()",
            config.cors_origin
        );
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    let app = routes::create_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    agentlayer_backend::services::email_reply::spawn_imap_reply_poller(
        pool.clone(),
        config.clone(),
    );

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    tracing::info!("Agecon Rust backend listening on http://{addr}");
    tracing::info!("OpenAPI docs available at http://{addr}/docs");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
