//! Application configuration loaded from environment variables.

use std::env;

/// Application settings.
#[derive(Debug, Clone)]
pub struct Config {
    /// Application display name.
    pub app_name: String,
    /// Secret key for JWT signing.
    pub secret_key: String,
    /// Static API key for legacy device auth.
    pub api_key: String,
    /// JWT token lifetime in minutes.
    pub access_token_expire_minutes: u64,
    /// JWT algorithm (currently only HS256).
    pub algorithm: String,
    /// Address the server binds to.
    pub bind_addr: String,
    /// CORS allowed origins.
    pub cors_origins: Vec<String>,
    /// PostgreSQL connection URL.
    pub database_url: String,
}

impl Config {
    /// Load configuration from environment variables (with sane defaults).
    pub fn from_env() -> Self {
        Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "IoT Platform API".into()),
            secret_key: env::var("SECRET_KEY")
                .ok()
                .filter(|value| !value.is_empty())
                .expect("SECRET_KEY must be set"),
            api_key: env::var("API_KEY")
                .ok()
                .filter(|value| !value.is_empty())
                .expect("API_KEY must be set"),
            access_token_expire_minutes: env::var("ACCESS_TOKEN_EXPIRE_MINUTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            algorithm: "HS256".into(),
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8000".into()),
            cors_origins: env::var("CORS_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:3000,http://localhost:8000".into())
                .split(',')
                .map(|s| s.trim().to_string())
                .collect(),
            database_url: env::var("DATABASE_URL")
                .ok()
                .filter(|value| !value.is_empty())
                .expect("DATABASE_URL must be set"),
        }
    }
}
