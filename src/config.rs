use once_cell::sync::Lazy;
use std::env;

/// Application configuration loaded at startup.
#[derive(Clone, Debug)]
pub struct Config {
    /// LINE channel access token (if set)
    pub channel_access_token: String,
    /// Postgres connection URL
    pub database_url: String,
    /// Address to bind the HTTP server to (e.g. "[::]:3001")
    pub addr: String,
}

/// Initialize configuration from environment variables.
///
/// - `LINE_CHANNEL_ACCESS_TOKEN` -> `channel_access_token` (optional)
/// - `DATABASE_URL` -> `database_url` (defaults to a local Postgres URL)
/// - `ADDR` -> `addr` (defaults to "[::]:3001")
pub fn init() -> Config {
    let channel_access_token = env::var("LINE_CHANNEL_ACCESS_TOKEN")
        .expect("LINE_CHANNEL_ACCESS_TOKEN must be set. Service will not start without it.");

    // Require DATABASE_URL to be set; fail fast if missing so service won't start with an unintended default
    let database_url = env::var("DATABASE_URL").expect(
        "DATABASE_URL must be set (e.g. postgres://user:password@host:5432/database). Service will not start without it.",
    );

    let addr = env::var("ADDR").unwrap_or_else(|_| "[::]:3001".to_string());

    Config {
        channel_access_token,
        database_url,
        addr,
    }
}

/// A global, lazily-initialized configuration value. Use `crate::config::CONFIG` from other modules.
pub static CONFIG: Lazy<Config> = Lazy::new(|| init());
