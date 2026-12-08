use axum::routing::get;
use axum::Json;
use std::net::SocketAddr;
use ridgewood_marketing_api::Municipality;
use tower_http::cors::{Any, CorsLayer};
use tokio_util::sync::CancellationToken;
use std::sync::Arc;

mod mcp_tools;

use rmcp::{
    transport::streamable_http_server::{
        StreamableHttpService, StreamableHttpServerConfig, session::local::LocalSessionManager,
    },
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ct = CancellationToken::new();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(false)
        .max_age(std::time::Duration::from_secs(3600));

    let config = StreamableHttpServerConfig::default()
        .with_cancellation_token(ct.child_token())
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_allowed_hosts(["localhost", "127.0.0.1", "ridgewood_web_api"]);
    
    let mcp_service = StreamableHttpService::new(
        || Ok(Arc::new(mcp_tools::MarketingTools)),
        LocalSessionManager::default().into(),
        config,
    );

    let app = axum::Router::new()
        .route("/towns/ridgewood", get(get_ridgewood))
        .route_service("/mcp", mcp_service)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("DEBUG: Starting MCP Server on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c().await.unwrap();
            ct.cancel();
        })
        .await?;

    Ok(())
}

async fn get_ridgewood() -> Json<Municipality> {
    Json(Municipality::get_ridgewood_data())
}
