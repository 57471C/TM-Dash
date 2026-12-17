# TM-Dash

Central monitoring and control dashboard for the headless Linux Mint workstation (`marker`).

Shows system and per-app status, and acts as the hub for training-mode maintenance signalling from LS-Trainer.

## Stack

- Frontend: Vite + SvelteKit + TypeScript + Tailwind CSS (versions mirrored from TM-LMS)
- Lint/format: Biome 2.6.11 (a11y rules off)
- Backend: Rust + Axum
- Process management: systemd system units when apps are stable (currently only LS-Marker)

## Current access (Caddy parked)

Hit the apps directly on their ports for now:

- TM-Dash (this app, when running): `:8090`
- TM-LMS: `:8081`
- TM-Scan UI: `:5173`
- LS-Marker: `:8080`

Caddy was tried (path-based and subdomains) but parked because:
- path-based broke app links, and
- subdomains needed hosts-file or DNS changes on other PCs.

Revisit later. See `DESIGN.md`.

## Auth

Basic `admin` / `admin` for now (LAN high-trust).

See `DESIGN.md` for the full signalling flow, API contracts, maintenance behaviour, and systemd notes.
