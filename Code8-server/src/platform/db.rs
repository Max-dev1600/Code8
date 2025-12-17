use std::{env, path::PathBuf, time::Duration};

use sea_orm::{DatabaseConnection, DbErr, RuntimeErr, SqlxPostgresConnector};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use tracing::info;

const DEFAULT_MAX_CONNECTIONS: u32 = 5;
const DEFAULT_CONNECT_TIMEOUT_SECS: u64 = 10;

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub url: String,
    pub ca_cert_path: PathBuf,
    pub client_cert_path: PathBuf,
    pub client_key_path: PathBuf,
    pub max_connections: u32,
    pub connect_timeout: Duration,
}

impl DbConfig {
    pub fn from_env() -> Result<Self, DbErr> {
        let url = env::var("DATABASE_URL")
            .map_err(|_| DbErr::Conn(RuntimeErr::Internal("DATABASE_URL is not set".into())))?;

        let ca_cert_path = env::var("DB_CA_CERT_PATH")
            .map(PathBuf::from)
            .map_err(|_| DbErr::Conn(RuntimeErr::Internal("DB_CA_CERT_PATH is not set".into())))?;

        let client_cert_path = env::var("DB_CLIENT_CERT_PATH")
            .map(PathBuf::from)
            .map_err(|_| DbErr::Conn(RuntimeErr::Internal("DB_CLIENT_CERT_PATH is not set".into())))?;

        let client_key_path = env::var("DB_CLIENT_KEY_PATH")
            .map(PathBuf::from)
            .map_err(|_| DbErr::Conn(RuntimeErr::Internal("DB_CLIENT_KEY_PATH is not set".into())))?;

        Ok(Self {
            url,
            ca_cert_path,
            client_cert_path,
            client_key_path,
            max_connections: DEFAULT_MAX_CONNECTIONS,
            connect_timeout: Duration::from_secs(DEFAULT_CONNECT_TIMEOUT_SECS),
        })
    }
}

fn map_sqlx_err(err: sqlx::Error) -> DbErr {
    DbErr::Conn(RuntimeErr::SqlxError(err))
}

fn build_pg_options(cfg: &DbConfig) -> Result<PgConnectOptions, DbErr> {
    let mut opts = cfg
        .url
        .parse::<PgConnectOptions>()
        .map_err(map_sqlx_err)?;

    opts = opts
        .ssl_mode(PgSslMode::VerifyFull)
        .ssl_root_cert(&cfg.ca_cert_path)
        .ssl_client_cert(&cfg.client_cert_path)
        .ssl_client_key(&cfg.client_key_path);

    Ok(opts)
}

pub async fn init_db() -> Result<DatabaseConnection, DbErr> {
    let cfg = DbConfig::from_env()?;
    let opts = build_pg_options(&cfg)?;

    let pool = PgPoolOptions::new()
        .max_connections(cfg.max_connections)
        .acquire_timeout(cfg.connect_timeout)
        .test_before_acquire(true)
        .connect_with(opts)
        .await
        .map_err(map_sqlx_err)?;

    // Connectivity check
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .map_err(map_sqlx_err)?;

    info!("database connection established with TLS (SeaORM + CockroachDB)");

    Ok(SqlxPostgresConnector::from_sqlx_postgres_pool(pool))
}
