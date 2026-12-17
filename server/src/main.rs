use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, Networks, System};
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;

#[derive(Serialize)]
struct CpuCore {
    name: String,
    usage_percent: f32,
    frequency_mhz: u64,
}

#[derive(Serialize)]
struct CpuInfo {
    brand: String,
    physical_cores: usize,
    logical_cores: usize,
    usage_percent: f32,
    cores: Vec<CpuCore>,
}

#[derive(Serialize)]
struct MemoryInfo {
    total_mb: u64,
    used_mb: u64,
    available_mb: u64,
    swap_total_mb: u64,
    swap_used_mb: u64,
}

#[derive(Serialize)]
struct LoadInfo {
    one: f64,
    five: f64,
    fifteen: f64,
}

#[derive(Serialize)]
struct DiskInfo {
    name: String,
    mount: String,
    filesystem: String,
    total_mb: u64,
    used_mb: u64,
    available_mb: u64,
}

#[derive(Serialize)]
struct NetInfo {
    name: String,
    rx_bytes: u64,
    tx_bytes: u64,
    rx_bps: u64,
    tx_bps: u64,
}

#[derive(Serialize)]
struct SystemInfo {
    hostname: String,
    os: String,
    kernel: String,
    arch: String,
    uptime_secs: u64,
    cpu: CpuInfo,
    memory: MemoryInfo,
    load: LoadInfo,
    disks: Vec<DiskInfo>,
    networks: Vec<NetInfo>,
    sampled_at: u64,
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

    let cpus = sys.cpus();
    let usage: f32 = if cpus.is_empty() {
        0.0
    } else {
        cpus.iter().map(|c| c.cpu_usage()).sum::<f32>() / cpus.len() as f32
    };

    let cores: Vec<CpuCore> = cpus
        .iter()
        .map(|c| CpuCore {
            name: c.name().to_string(),
            usage_percent: c.cpu_usage(),
            frequency_mhz: c.frequency(),
        })
        .collect();

    let brand = cpus
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "unknown".into());

    let cpu = CpuInfo {
        brand,
        physical_cores: sys.physical_core_count().unwrap_or(cpus.len()),
        logical_cores: cpus.len(),
        usage_percent: usage,
        cores,
    };

    let memory = MemoryInfo {
        total_mb: sys.total_memory() / 1024 / 1024,
        used_mb: sys.used_memory() / 1024 / 1024,
        available_mb: sys.available_memory() / 1024 / 1024,
        swap_total_mb: sys.total_swap() / 1024 / 1024,
        swap_used_mb: sys.used_swap() / 1024 / 1024,
    };

    let load_avg = System::load_average();
    let load = LoadInfo {
        one: load_avg.one,
        five: load_avg.five,
        fifteen: load_avg.fifteen,
    };

    let disks_list = Disks::new_with_refreshed_list();
    let disks: Vec<DiskInfo> = disks_list
        .iter()
        .map(|d| DiskInfo {
            name: d.name().to_string_lossy().into_owned(),
            mount: d.mount_point().to_string_lossy().into_owned(),
            filesystem: d.file_system().to_string_lossy().into_owned(),
            total_mb: d.total_space() / 1024 / 1024,
            used_mb: (d.total_space().saturating_sub(d.available_space())) / 1024 / 1024,
            available_mb: d.available_space() / 1024 / 1024,
        })
        .collect();

    let networks_list = Networks::new_with_refreshed_list();
    let networks: Vec<NetInfo> = networks_list
        .iter()
        .map(|(name, data)| NetInfo {
            name: name.clone(),
            rx_bytes: data.received(),
            tx_bytes: data.transmitted(),
            rx_bps: data.received(), // sysinfo doesn't give instant bps without delta; raw for now
            tx_bps: data.transmitted(),
        })
        .collect();

    let system = SystemInfo {
        hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
        os: System::long_os_version().unwrap_or_else(|| "unknown".into()),
        kernel: System::kernel_version().unwrap_or_else(|| "unknown".into()),
        arch: System::cpu_arch(),
        uptime_secs: System::uptime(),
        cpu,
        memory,
        load,
        disks,
        networks,
        sampled_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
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
