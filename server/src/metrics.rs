//! Background system metrics for `GET /api/status`.
//!
//! CPU usage and network rates need two samples. A thread refreshes every
//! couple of seconds and the request handler only clones the latest snapshot.

use serde::Serialize;
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, Networks, RefreshKind, System};

const SAMPLE_INTERVAL: Duration = Duration::from_secs(2);

/// Virtual filesystems and mount trees that are not useful on the dashboard.
const SKIP_FS: &[&str] = &[
    "autofs",
    "binfmt_misc",
    "bpf",
    "cgroup",
    "cgroup2",
    "configfs",
    "debugfs",
    "devpts",
    "devtmpfs",
    "efivarfs",
    "fuse.gvfsd-fuse",
    "fuse.portal",
    "fuse.snapfuse",
    "fusectl",
    "hugetlbfs",
    "mqueue",
    "nsfs",
    "overlay",
    "proc",
    "pstore",
    "ramfs",
    "rpc_pipefs",
    "securityfs",
    "squashfs",
    "sysfs",
    "tmpfs",
    "tracefs",
];

const SKIP_MOUNT_PREFIXES: &[&str] = &[
    "/dev",
    "/proc",
    "/run",
    "/snap",
    "/sys",
    "/var/lib/snapd",
    "/var/snap",
];

/// Virtual or container interfaces. Physical and tunnel interfaces stay.
const SKIP_IFACE_PREFIXES: &[&str] = &[
    "br-", "docker", "dummy", "ifb", "lo", "tunl", "veth", "virbr",
];

#[derive(Clone, Serialize)]
pub struct CpuCore {
    pub name: String,
    pub usage_percent: f32,
    pub frequency_mhz: u64,
}

#[derive(Clone, Serialize)]
pub struct CpuInfo {
    pub brand: String,
    pub physical_cores: Option<usize>,
    pub logical_cores: usize,
    /// Aggregate usage, 0–100, from the `cpu` line in `/proc/stat`.
    pub usage_percent: f32,
    pub cores: Vec<CpuCore>,
}

#[derive(Clone, Serialize)]
pub struct MemoryInfo {
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
    pub swap_total_mb: u64,
    pub swap_used_mb: u64,
}

#[derive(Clone, Serialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub filesystem: String,
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
}

#[derive(Clone, Serialize)]
pub struct NetworkInfo {
    pub name: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    /// Receive rate since the previous sample. Zero on the first sample.
    pub rx_bps: u64,
    pub tx_bps: u64,
}

#[derive(Clone, Serialize)]
pub struct LoadInfo {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

#[derive(Clone, Serialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub arch: String,
    pub uptime_secs: u64,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub load: LoadInfo,
    pub disks: Vec<DiskInfo>,
    pub networks: Vec<NetworkInfo>,
    /// Unix seconds when this snapshot was taken.
    pub sampled_at: u64,
}

#[derive(Clone)]
pub struct MetricsHandle {
    inner: Arc<RwLock<SystemInfo>>,
}

impl MetricsHandle {
    /// Take one real sample (blocks briefly so CPU usage is non-zero), then
    /// keep refreshing on a background thread.
    pub fn start() -> Self {
        let mut probe = Probe::new();
        // Strictly longer than sysinfo's minimum, which uses `>`.
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL + Duration::from_millis(50));
        let first = probe.sample();
        let inner = Arc::new(RwLock::new(first));
        let background = inner.clone();
        std::thread::Builder::new()
            .name("metrics".into())
            .spawn(move || loop {
                std::thread::sleep(SAMPLE_INTERVAL);
                let snap = probe.sample();
                *background.write().unwrap_or_else(|err| err.into_inner()) = snap;
            })
            .expect("spawn metrics sampler");
        tracing::info!(
            interval_secs = SAMPLE_INTERVAL.as_secs(),
            "system metrics sampler started"
        );
        Self { inner }
    }

    pub fn snapshot(&self) -> SystemInfo {
        self.inner
            .read()
            .unwrap_or_else(|err| err.into_inner())
            .clone()
    }
}

struct Probe {
    sys: System,
    disks: Disks,
    networks: Networks,
    last_net: std::time::Instant,
}

impl Probe {
    fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        Self {
            sys,
            disks,
            networks,
            last_net: std::time::Instant::now(),
        }
    }

    fn sample(&mut self) -> SystemInfo {
        let elapsed = self.last_net.elapsed();
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.disks.refresh(true);
        self.networks.refresh(true);
        let info = snapshot(&self.sys, &self.disks, &self.networks, elapsed);
        self.last_net = std::time::Instant::now();
        info
    }
}

fn snapshot(sys: &System, disks: &Disks, networks: &Networks, elapsed: Duration) -> SystemInfo {
    let mut cores: Vec<CpuCore> = sys
        .cpus()
        .iter()
        .map(|cpu| CpuCore {
            name: cpu.name().to_string(),
            usage_percent: round1(cpu.cpu_usage()),
            frequency_mhz: cpu.frequency(),
        })
        .collect();
    cores.sort_by_key(|core| cpu_index(&core.name));

    let brand = sys
        .cpus()
        .iter()
        .map(|cpu| cpu.brand())
        .find(|brand| !brand.is_empty())
        .unwrap_or("")
        .to_string();

    let load = System::load_average();
    let memory = MemoryInfo {
        total_mb: mb(sys.total_memory()),
        used_mb: mb(sys.used_memory()),
        available_mb: mb(sys.available_memory()),
        swap_total_mb: mb(sys.total_swap()),
        swap_used_mb: mb(sys.used_swap()),
    };

    SystemInfo {
        hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
        os: System::long_os_version()
            .or_else(System::name)
            .unwrap_or_else(|| "unknown".into()),
        kernel: System::kernel_version().unwrap_or_else(|| "unknown".into()),
        arch: System::cpu_arch(),
        uptime_secs: System::uptime(),
        cpu: CpuInfo {
            brand,
            physical_cores: sys.physical_core_count(),
            logical_cores: cores.len(),
            usage_percent: round1(sys.global_cpu_usage()),
            cores,
        },
        memory,
        load: LoadInfo {
            one: round2(load.one),
            five: round2(load.five),
            fifteen: round2(load.fifteen),
        },
        disks: collect_disks(disks),
        networks: collect_networks(networks, elapsed),
        sampled_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    }
}

fn collect_disks(disks: &Disks) -> Vec<DiskInfo> {
    let mut out = Vec::new();
    for disk in disks.list() {
        let filesystem = disk.file_system().to_string_lossy().to_string();
        let mount = disk.mount_point().to_string_lossy().to_string();
        let total = disk.total_space();
        if !keep_disk(&filesystem, &mount, total) {
            continue;
        }
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        out.push(DiskInfo {
            name: disk.name().to_string_lossy().to_string(),
            mount,
            filesystem,
            total_mb: mb(total),
            used_mb: mb(used),
            available_mb: mb(available),
        });
    }
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}

fn collect_networks(networks: &Networks, elapsed: Duration) -> Vec<NetworkInfo> {
    let mut out: Vec<NetworkInfo> = networks
        .iter()
        .filter(|(name, _)| keep_iface(name))
        .map(|(name, data)| NetworkInfo {
            name: name.clone(),
            rx_bytes: data.total_received(),
            tx_bytes: data.total_transmitted(),
            rx_bps: bytes_per_sec(data.received(), elapsed),
            tx_bps: bytes_per_sec(data.transmitted(), elapsed),
        })
        .collect();
    if out.is_empty() {
        out = networks
            .iter()
            .filter(|(name, _)| name.as_str() != "lo")
            .map(|(name, data)| NetworkInfo {
                name: name.clone(),
                rx_bytes: data.total_received(),
                tx_bytes: data.total_transmitted(),
                rx_bps: bytes_per_sec(data.received(), elapsed),
                tx_bps: bytes_per_sec(data.transmitted(), elapsed),
            })
            .collect();
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn keep_disk(filesystem: &str, mount: &str, total_bytes: u64) -> bool {
    if total_bytes == 0 || mount.is_empty() {
        return false;
    }
    let fs = filesystem.to_ascii_lowercase();
    if SKIP_FS.iter().any(|skip| fs == *skip) {
        return false;
    }
    if SKIP_MOUNT_PREFIXES
        .iter()
        .any(|prefix| mount_under(mount, prefix))
    {
        return false;
    }
    true
}

fn mount_under(mount: &str, prefix: &str) -> bool {
    mount == prefix
        || mount.starts_with(prefix) && mount.as_bytes().get(prefix.len()) == Some(&b'/')
}

fn keep_iface(name: &str) -> bool {
    !SKIP_IFACE_PREFIXES
        .iter()
        .any(|prefix| name == *prefix || name.starts_with(prefix))
}

fn cpu_index(name: &str) -> usize {
    name.trim_start_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .unwrap_or(usize::MAX)
}

fn mb(bytes: u64) -> u64 {
    bytes / 1024 / 1024
}

fn bytes_per_sec(bytes: u64, elapsed: Duration) -> u64 {
    let secs = elapsed.as_secs_f64();
    if secs <= 0.0 {
        return 0;
    }
    (bytes as f64 / secs).round() as u64
}

fn round1(value: f32) -> f32 {
    (value * 10.0).round() / 10.0
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_filter_keeps_real_mounts() {
        assert!(keep_disk("ext4", "/", 10_000));
        assert!(keep_disk("vfat", "/boot/efi", 10_000));
        assert!(keep_disk("btrfs", "/home", 10_000));
        assert!(!keep_disk("tmpfs", "/run", 10_000));
        assert!(!keep_disk("squashfs", "/snap/code/1", 10_000));
        assert!(!keep_disk("ext4", "/proc", 10_000));
        assert!(!keep_disk("ext4", "/", 0));
        assert!(!keep_disk("devtmpfs", "/dev", 10_000));
    }

    #[test]
    fn iface_filter_drops_virtual_nics() {
        assert!(keep_iface("enp3s0"));
        assert!(keep_iface("wlan0"));
        assert!(keep_iface("tailscale0"));
        assert!(!keep_iface("lo"));
        assert!(!keep_iface("veth12ab"));
        assert!(!keep_iface("docker0"));
        assert!(!keep_iface("br-abc"));
        assert!(!keep_iface("virbr0"));
    }

    #[test]
    fn rate_uses_elapsed_window() {
        assert_eq!(bytes_per_sec(1000, Duration::from_secs(2)), 500);
        assert_eq!(bytes_per_sec(1, Duration::ZERO), 0);
    }

    #[test]
    fn cpu_names_sort_numerically() {
        assert!(cpu_index("cpu2") < cpu_index("cpu10"));
    }

    #[test]
    fn live_sample_reports_host_resources() {
        let mut probe = Probe::new();
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL + Duration::from_millis(50));
        let snap = probe.sample();

        assert!(!snap.hostname.is_empty());
        assert!(snap.uptime_secs > 0);
        assert!(snap.memory.total_mb > 0);
        assert!(snap.cpu.logical_cores > 0);
        assert_eq!(snap.cpu.cores.len(), snap.cpu.logical_cores);
        assert!(snap.cpu.usage_percent >= 0.0 && snap.cpu.usage_percent <= 100.0);
        for core in &snap.cpu.cores {
            assert!(
                core.usage_percent >= 0.0 && core.usage_percent <= 100.0,
                "{} usage {}",
                core.name,
                core.usage_percent
            );
        }
        assert!(
            snap.disks.iter().any(|disk| disk.mount == "/"),
            "expected a root mount, got {:?}",
            snap.disks
                .iter()
                .map(|disk| format!("{} {}", disk.mount, disk.filesystem))
                .collect::<Vec<_>>()
        );
        assert!(snap.sampled_at > 0);

        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL + Duration::from_millis(50));
        let again = probe.sample();
        assert_eq!(again.memory.total_mb, snap.memory.total_mb);
        assert_eq!(again.cpu.logical_cores, snap.cpu.logical_cores);
    }
}
