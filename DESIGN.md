# TM-Dash Design

Locked decisions from the planning session (Dec 2026).

## Purpose

Single web dashboard for the headless `marker` workstation. Monitors system resources and the three staff-facing apps. Acts as the hub for LS-Trainer maintenance signalling so training runs can claim the GPUs cleanly.

## Caddy (central, path-based)

One Caddy process owns port 80 on the host.

```
http://marker/          → 127.0.0.1:8090  (TM-Dash)
http://marker/lms       → 127.0.0.1:8081  (TM-LMS)
http://marker/scan      → 127.0.0.1:5137  (TM-Scan)
http://marker/marker    → 127.0.0.1:8080  (LS-Marker)
```

Cookie path rewriting may be needed so sessions do not leak across paths. Static "training in progress" HTML can be served directly by Caddy from disk when Dash is down (zero extra process).

Hostname `marker` is already resolvable for staff.

## Signalling flow (Trainer is boss)

Shared secret key (env / config, same on all apps). LAN only.

1. LS-Trainer TUI calls `POST /api/training/prepare?key=...` on Dash.
2. Dash tells the other apps to enter maintenance:
   - **TM-LMS**: hard cut. Bounce streams, show static "Training in progress — back later".
   - **TM-Scan**: drain current document (finish OCR/processing), stop accepting new intake, then report ready. No existing drain — we add the simple one.
   - **LS-Marker**: instant boot. No warning, no finish-your-work.
3. Each app calls back `POST /api/apps/{name}/ready?key=...` when stopped/drained.
4. When all three are ready, Dash replies to Trainer: clear to train.
5. Dash puts itself into maintenance or exits (Trainer can re-launch it via systemd).
6. Trainer runs the job.
7. On finish, Trainer restarts Dash. Dash comes up, sees no active training, and tells the others to exit maintenance.

## Status endpoints (to be added to each app)

Dash polls (or apps push heartbeats). Minimum useful data:

- **LMS**: active sessions / video streams, last activity.
- **Scan**: state (idle / processing / draining / maintenance), queue depths, in-flight job.
- **Marker**: active users / claims, last activity.
- **Trainer**: training or not (the signal itself).

## System metrics

CPU, RAM, disk, network via `sysinfo`. Arc GPU util/VRAM/temp/power if `xpu-smi` or `intel_gpu_top` is available. Per-process RSS for the apps.

## Auth

`admin` / `admin` for now.

## Process management

systemd units matching whatever the existing apps already use (user or system). Dash can later call `systemctl` for start/stop/restart.

## Stack notes

Mirror Vite + SvelteKit + Biome versions and config from TM-LMS (recent safe versions, a11y off). No Python.

## Non-goals for v1

- Fancy historical graphs (right-now status is enough).
- Complex auth or external exposure.
- Perfect cookie isolation (Caddy rewrite is acceptable).
- 30-second Marker warning (instant is fine).
