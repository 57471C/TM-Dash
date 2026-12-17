mod metrics;

use axum::extract::State;
use axum::{routing::get, Json, Router};
use metrics::MetricsHandle;
use serde::Serialize;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;

#[derive(Serialize)]
struct AppStatus {
    name: String,
    port: u16,
    note: String,
}

#[derive(Serialize)]
struct Status {
    system: metrics::SystemInfo,
    apps: Vec<AppStatus>,
}

async fn status(State(metrics): State<MetricsHandle>) -> Json<Status> {
    let system = metrics.snapshot();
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

fn router(metrics: MetricsHandle) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/status", get(status))
        .layer(CorsLayer::permissive())
        .with_state(metrics)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let metrics = MetricsHandle::start();
    let app = router(metrics);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8090));
    tracing::info!("TM-Dash listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn status_endpoint_returns_live_metrics() {
        let metrics = MetricsHandle::start();
        let app = router(metrics);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let body = tokio::task::spawn_blocking(move || {
            use std::io::{Read, Write};
            let mut stream = std::net::TcpStream::connect(addr).unwrap();
            stream
                .write_all(
                    b"GET /api/status HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                )
                .unwrap();
            let mut buf = Vec::new();
            stream.read_to_end(&mut buf).unwrap();
            String::from_utf8(buf).unwrap()
        })
        .await
        .unwrap();

        let json = body
            .split_once("\r\n\r\n")
            .map(|(_, rest)| rest)
            .unwrap_or("");
        let value: serde_json::Value = serde_json::from_str(json).expect(json);
        let system = &value["system"];
        assert!(system["memory"]["total_mb"].as_u64().unwrap_or(0) > 0);
        assert!(system["cpu"]["logical_cores"].as_u64().unwrap_or(0) > 0);
        assert!(system["cpu"]["cores"].as_array().unwrap().len() > 0);
        assert!(system["uptime_secs"].as_u64().unwrap_or(0) > 0);
        assert!(system["load"]["one"].is_number());
        assert!(system["disks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|disk| disk["mount"] == "/"));
        assert!(system["networks"].is_array());
        assert!(system["sampled_at"].as_u64().unwrap_or(0) > 0);
        assert!(value["apps"].as_array().unwrap().len() >= 3);
    }
}
