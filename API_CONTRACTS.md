# API Contracts

Shared secret key passed as `?key=...` or `X-Dash-Key` header. Same value on all apps. LAN only.

## Dash endpoints (this app, :8090)

### Dashboard status

```
GET /api/status
```

No key. Polled by the dashboard. `system` is a cached sample (about every 2s) from `sysinfo`:

```json
{
  "system": {
    "hostname": "marker",
    "os": "Linux (Linux Mint 22.3)",
    "kernel": "7.0.0-42-generic",
    "arch": "x86_64",
    "uptime_secs": 0,
    "cpu": {
      "brand": "Intel(R) Core(TM) Ultra 9 285K",
      "physical_cores": 24,
      "logical_cores": 24,
      "usage_percent": 0.0,
      "cores": [{ "name": "cpu0", "usage_percent": 0.0, "frequency_mhz": 800 }]
    },
    "memory": {
      "total_mb": 0,
      "used_mb": 0,
      "available_mb": 0,
      "swap_total_mb": 0,
      "swap_used_mb": 0
    },
    "load": { "one": 0.0, "five": 0.0, "fifteen": 0.0 },
    "disks": [
      {
        "name": "/dev/nvme1n1p2",
        "mount": "/",
        "filesystem": "ext4",
        "total_mb": 0,
        "used_mb": 0,
        "available_mb": 0
      }
    ],
    "networks": [{ "name": "eno1", "rx_bytes": 0, "tx_bytes": 0, "rx_bps": 0, "tx_bps": 0 }],
    "sampled_at": 0
  },
  "apps": [{ "name": "LS-Marker", "port": 8080, "note": "vite preview" }]
}
```

`usage_percent` is 0–100. Network rates are bytes per second since the previous sample. Virtual mounts (tmpfs, snap, `/proc`, `/sys`, `/run`) and virtual NICs (`lo`, `veth`, `docker`, bridges) are left out. GPU is not in this payload yet.

### Training control (called by LS-Trainer TUI)

```
POST /api/training/prepare?key=SECRET
```
Starts the maintenance sequence. Returns immediately with a job id or status. Dash then contacts the other apps.

```
GET /api/training/status?key=SECRET
```
Returns `{ "state": "idle" | "preparing" | "ready" | "training" | "stopping", "apps": { "lms": "ready", ... } }`

```
POST /api/training/complete?key=SECRET
```
Called by Trainer when the job finishes. Dash exits maintenance and tells the others to resume.

### App callbacks (called by LMS / Scan / Marker)

```
POST /api/apps/{name}/ready?key=SECRET
```
`{name}` is `lms`, `scan`, or `marker`. Body optional: `{ "drained": true, "details": "..." }`

## App endpoints (to be implemented on each)

### Maintenance

```
POST /api/maintenance/start?key=SECRET
```
- LMS: hard cut streams, switch to static page.
- Scan: finish current document, stop intake watcher, then call back ready.
- Marker: instant lock / boot users.

```
POST /api/maintenance/stop?key=SECRET
```
Exit maintenance, resume normal operation.

### Status (polled by Dash)

```
GET /api/status?key=SECRET
```
Suggested shape:

```json
{
  "state": "ok" | "maintenance" | "draining",
  "users": 0,
  "activity": "idle" | "processing" | "streaming",
  "details": {}
}
```

Exact fields can grow. Keep it cheap.

## Notes

- All endpoints should be localhost-only or protected by the key.
- Dash is the only process that needs to be reachable on the LAN (via Caddy). The others stay on 127.0.0.1.
- During training, Caddy can fall back to a static `training.html` if Dash is down.
