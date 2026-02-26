use axum::Router;
use tower_http::cors::{CorsLayer, Any};
use std::{net::SocketAddr, path::PathBuf};
use crate::{embed::serve_ui, routes::api_router, state::AppState};

pub struct ServerConfig {
    pub pearity_dir: PathBuf,
    pub port: u16,
    pub open_browser: bool,
}

#[tokio::main]
pub async fn start_server(config: ServerConfig) -> anyhow::Result<()> {
    if !config.pearity_dir.exists() {
        anyhow::bail!("Not a Pearity repository: {:?}. Run `pearity init` first.", config.pearity_dir);
    }

    let state = AppState::new(config.pearity_dir);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .nest("/api", api_router())
        .fallback(serve_ui)
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], config.port));
    let url = format!("http://localhost:{}", config.port);

    println!("Pearity UI running at {}", url);

    if config.open_browser {
        let url_clone = url.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let _ = open::that(&url_clone);
        });
    }

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c().await.expect("failed to listen for ctrl-c");
    println!("\nShutting down Pearity UI...");
}
