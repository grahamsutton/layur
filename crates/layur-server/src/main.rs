//! `layur-server` — HTTP/gRPC server entry point.
//!
//! Phase 0 scaffold. Verifies a license before binding, then exposes a
//! minimal `GET /health` endpoint. Real REST/gRPC API lands in Phase 2.

use std::net::SocketAddr;

use axum::{routing::get, Router};
use layur_license::Lifecycle;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,layur_server=debug".into()),
        )
        .init();

    let license = Lifecycle::load_from_env()?;
    license.warn_if_near_expiry();
    let license = license.require_active_or_grace()?;
    info!(state = ?license.state(), "license verified");

    let app = Router::new().route("/health", get(health));

    let addr: SocketAddr = std::env::var("LAYUR_BIND")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse()?;
    info!(%addr, "starting layur-server");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
