mod app;
mod config;
mod domains;
mod http;
mod platform;
mod routes;

use actix_web::{App, HttpServer};
use crate::app::configure_app;
use crate::config::Config;
use crate::platform::{AppError, init_db};

fn init_tracing() {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    // Ignore error if a subscriber was already set (useful in tests).
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .try_init();
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    init_tracing();

    let config = Config::from_env()?;
    let _db = init_db().await?;
    let address = config.address();

    tracing::info!(%address, "starting HTTP server");

    HttpServer::new(|| App::new().configure(configure_app))
        .bind(&address)
        .map_err(AppError::from)?
        .run()
        .await
        .map_err(AppError::from)
}
