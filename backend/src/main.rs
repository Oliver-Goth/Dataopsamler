//! Dataopsamler backend – Axum entry-point.

use axum::{middleware, routing::get, Json, Router};
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use dataopsamler_backend::config::Config;
use dataopsamler_backend::metrics::{setup_metrics, track_metrics};
use dataopsamler_backend::routes::api_router;
use dataopsamler_backend::state::AppState;

#[tokio::main]
async fn main() {
    // Load .env (silently ignore if missing – Docker injects env vars directly).
    let _ = dotenvy::dotenv();

    // Initialise structured logging.
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .init();

    let config = Config::from_env();
    let bind_addr = config.bind_addr.clone();

    // Ensure database schema exists.
    if let Err(e) = dataopsamler_backend::db::ensure_schema(&config.database_url).await {
        tracing::error!("database init failed: {e} — continuing with in-memory stores");
    }

    // Prometheus metrics.
    let metrics_handle = setup_metrics();

    // Build CORS layer.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Shared state.
    let state = AppState::new(config);

    // Assemble the application.
    let app = Router::new()
        .merge(api_router())
        .route(
            "/metrics",
            get(move || {
                let handle = metrics_handle.clone();
                async move { handle.render() }
            }),
        )
        .route("/", get(root))
        .layer(middleware::from_fn(track_metrics))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    tracing::info!("listening on {}", &bind_addr);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("failed to bind");

    axum::serve(listener, app).await.expect("server error");
}

async fn root() -> Json<Value> {
    Json(json!({
        "app": "dataopsamler-backend",
        "docs": "/docs is not available – this is an Axum backend",
        "health": "/api/v1/health"
    }))
}
