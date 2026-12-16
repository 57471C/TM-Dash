# TM-Dash

Central monitoring and control dashboard for the headless Linux Mint workstation (`marker`).

Hides the port mess behind a single Caddy reverse proxy on the hostname `marker`, shows system and per-app status, and acts as the hub for training-mode maintenance signalling from LS-Trainer.

## Stack

- Frontend: Vite + SvelteKit + TypeScript + Tailwind CSS (versions mirrored from TM-LMS)
- Lint/format: Biome 2.6.11 (a11y rules off)
- Backend: Rust + Axum
- Reverse proxy: Caddy (central, path-based)
- Process management: systemd system units (matching LS-Marker)

## Paths (via Caddy on port 80)

- `http://marker/` → TM-Dash (this app, backend on 8090)
- `http://marker/lms` → TM-LMS (8081)
- `http://marker/scan` → TM-Scan UI (5173)
- `http://marker/marker` → LS-Marker (8080)

## Auth

Basic `admin` / `admin` for now (LAN high-trust).

See `DESIGN.md` for the full signalling flow, API contracts, maintenance behaviour, and systemd notes.
