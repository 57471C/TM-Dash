# TM-Dash Design

Locked decisions from the planning session (Dec 2026), updated with live probe of `marker`.

## Purpose

Single web dashboard for the headless Linux Mint workstation (`marker`). Monitors system resources and the three staff-facing apps. Acts as the hub for LS-Trainer maintenance signalling so training runs can claim the GPUs cleanly.

## Current reality (probe 17 Dec 2026)

| App        | How it runs now                          | Actual listen          |
|------------|------------------------------------------|------------------------|
| LS-Marker  | systemd system unit `ls-marker.service` (enabled) | 0.0.0.0:8080 (vite preview) |
| TM-LMS     | tmux session `lms` (debug cargo binary)  | 0.0.0.0:8081           |
| TM-Scan server | setsid/nohup via scripts/start-server.sh | **no TCP port** (unix socketpair only) |
| TM-Scan UI | setsid/nohup via scripts/start-client.sh | *:5173 (vite dev)      |
| LS-Trainer TUI | not running                           | binary at ~/ls-trainer-tui |
| Caddy      | **parked** (removed)                     | nothing on 80/443      |

Only `ls-marker.service` survives reboot. Linger is on for terry. No user units exist.

## Caddy — parked

Tried both path-based and subdomain approaches.

- Path-based (`/lms`, `/scan`, …) broke app-generated links because the apps assume they live at `/`.
- Subdomains (`scan.marker.local` etc.) require either hosts-file edits on every client or a local DNS server. Not acceptable right now (don’t want to touch other PCs).

Caddy has been stopped/disabled/removed. Revisit when:
- we add a local DNS server (or router DNS) so `*.marker.local` resolves for everyone, or
- the apps are taught a base path, or
- we decide the hosts-file cost is worth it.

Until then, hit the apps on their real ports:
- Marker: `:8080`
- LMS: `:8081`
- Scan UI: `:5173`
- Dash (when built): `:8090`

Static `static/training.html` remains available if we want a simple fallback page later.

Hostname: `marker`, `marker.local`, `marker.triplem.local` (Avahi). LAN IP 192.168.10.151.

## Signalling flow (Trainer is boss)

Shared secret key (env / config). LAN only.

1. LS-Trainer TUI calls `POST /api/training/prepare?key=...` on Dash.
2. Dash tells the other apps to enter maintenance:
   - **TM-LMS**: hard cut. Bounce streams, show static page.
   - **TM-Scan**: drain current document (finish OCR/processing), stop intake watcher, then report ready. No existing drain — we add the simple one. (Server has no HTTP today; we will add a small localhost listener or use the existing review app.)
   - **LS-Marker**: instant boot (existing `/api/system/maintenance` POST).
3. Each app calls back `POST /api/apps/{name}/ready?key=...` when stopped/drained.
4. When all three are ready, Dash replies to Trainer: clear to train.
5. Dash puts itself into maintenance or exits (Trainer can re-launch it via systemd).
6. Trainer runs the job.
7. On finish, Trainer restarts Dash. Dash tells the others to exit maintenance.

## Existing useful endpoints

- LMS: `GET /api/health` → `{"ok":true}`
- Marker: `GET/POST /api/system/maintenance` (admin) → `{"maintenance":false,"message":""}`
- Scan: no public health port. `scripts/status.sh` and review app `/server-status` (admin cookie).

## Status endpoints (to be added)

Dash polls. Minimum:

- **LMS**: active sessions / video streams.
- **Scan**: state (idle / processing / draining / maintenance), queue depths.
- **Marker**: active users / claims.
- **Trainer**: training or not (the signal).

## System metrics

CPU/RAM/disk/network via `sysinfo`. Arc GPU: `intel_gpu_top` exists but currently crashes (`get_num_gts` assertion). Two Arc Pro (8086:e223) + iGPU. No `xpu-smi`. Per-process RSS for the apps.

## Process management going forward

Convert the manual ones to systemd system units matching `ls-marker.service` style only when the apps are stable enough (LMS and Scan are still in active dev).

- `tm-lms.service`
- `tm-scan.service` (or separate server + client units)
- `tm-dash.service`

## Auth

`admin` / `admin` for now.

## Stack notes

Mirror Vite + SvelteKit + Biome from TM-LMS. No Python.

## Non-goals for v1

- Fancy historical graphs.
- Complex auth.
- Perfect cookie isolation.
- 30-second Marker warning.
- Caddy / pretty hostnames (parked).
