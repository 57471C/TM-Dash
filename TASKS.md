# TM-Dash Tasks (Dash side only)

Goal: make this app as complete as possible before touching the other repos.
Caddy is parked. Hit Dash on :8090, others on their real ports.

Shared secret: `DASH_KEY` env var (see `.env.example`). Accept as `?key=` or `X-Dash-Key` header.

## Backend (Rust / Axum, `server/`)

- [ ] Real system metrics in `/api/status` (CPU per-core or aggregate, RAM, disk, network if easy, load, uptime). Use `sysinfo`.
- [ ] GPU metrics if possible. `intel_gpu_top` exists but crashes. Prefer sysfs / DRM if cheap; otherwise note "unavailable".
- [ ] Per-app status polling:
  - LMS: `GET http://127.0.0.1:8081/api/health` (already exists) + future richer status.
  - Marker: `GET http://127.0.0.1:8080/api/system/maintenance` (already exists).
  - Scan: no public endpoint yet — stub as "unknown" or try the review UI if safe.
- [ ] Training hub endpoints (see `API_CONTRACTS.md`):
  - `POST /api/training/prepare`
  - `GET /api/training/status`
  - `POST /api/training/complete`
  - `POST /api/apps/{name}/ready`
- [ ] In-memory state for training lifecycle (idle / preparing / ready / training / stopping). Persist is optional for v1.
- [ ] When prepare is called, attempt to call the other apps' maintenance endpoints (they don't all exist yet — log and continue).
- [ ] Basic auth middleware for the UI routes or a simple `/api/login` that sets a cookie (`admin` / `admin`). Key-protected endpoints stay key-only.
- [ ] systemd unit example (`tm-dash.service`) matching the style of `ls-marker.service`.

## Frontend (SvelteKit, `src/`)

- [ ] Polished dark dashboard (modern, not raw JSON).
  - System cards: CPU, RAM, load, uptime, hostname.
  - App cards for Marker / LMS / Scan with status, port, last-seen.
  - Training state banner (idle / preparing / training / etc.).
- [ ] Auto-refresh (every 2–5 s) without full page reload.
- [ ] Simple login page if we add auth (or hard-coded for now).
- [ ] Links to the other apps (direct ports for now: `:8080`, `:8081`, `:5173`).
- [ ] Tailwind only. No extra UI lib unless it's zero-config and matches the stack. Biome a11y off.

## Shared / docs

- [ ] Keep `API_CONTRACTS.md` and `DESIGN.md` accurate as endpoints land.
- [ ] `.env.example` stays current.
- [ ] `static/training.html` is fine as-is for later.

## Out of scope (other apps)

Do not modify TM-LMS, TM-Scan, LS-Marker, or LS-Trainer yet. Stub or log when their maintenance endpoints are missing.

## Definition of done for Dash side

- `cargo run` in `server/` serves `/api/health`, `/api/status`, and the training endpoints.
- `npm run dev` shows a usable dashboard that live-updates system + app status.
- Training prepare/complete flow works end-to-end against stubs.
- systemd unit file exists and is documented.
- Auth is at least `admin`/`admin` or clearly noted as open on LAN.
