use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;
use sysinfo::System;
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;

#[derive(Serialize)]
struct SystemInfo {
    hostname: String,
    cpu_count: usize,
    total_memory_mb: u64,
    used_memory_mb: u64,
    load_avg: Vec<f64>,
}

#[derive(Serialize)]
struct AppStatus {
    name: String,
    port: u16,
    note: String,
}

#[derive(Serialize)]
struct Status {
    system: SystemInfo,
    apps: Vec<AppStatus>,
}

async fn status() -> Json<Status> {
    let mut sys = System::new_all();
    sys.refresh_all();

    let total = sys.total_memory() / 1024 / 1024;
    let used = sys.used_memory() / 1024 / 1024;

    let load = System::load_average();

    let system = SystemInfo {
        hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
        cpu_count: sys.cpus().len(),
        total_memory_mb: total,
        used_memory_mb: used,
        load_avg: vec![load.one, load.five, load.fifteen],
    };

    let apps = vec![
        AppStatus {
            name: "LS-Marker".into(),
            port: 8080,
            note: "vite preview".into(),
        },
        AppStatus {
            name: "TM-LMS".into(),
            port: 8081,
            note: "rust backend".into(),
        },
        AppStatus {
            name: "TM-Scan UI".into(),
            port: 5173,
            note: "vite dev".into(),
        },
    ];

    Json(Status { system, apps })
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/status", get(status))
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8090));
    tracing::info!("TM-Dash listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
