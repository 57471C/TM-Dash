# Agent notes

- Mirror Vite / SvelteKit / Biome versions and config from TM-LMS. A11y rules are off.
- Caddy is parked. Path-based broke links; subdomains needed client hosts/DNS changes. Hit apps on real ports for now (Marker 8080, LMS 8081, Scan 5173, Dash 8090).
- Shared secret key for all signalling. LAN only.
- Trainer can restart Dash. Dash coordinates maintenance on LMS / Scan / Marker.
- Scan needs a simple drain (finish current doc, stop intake).
- Marker is instant boot.
- LMS is hard cut.
- Static `static/training.html` remains for possible later use.
- Systemd units only when apps are stable (currently only LS-Marker has one).

## Swarm instructions

Work only on the TM-Dash side until it is as complete as possible.
Read `TASKS.md` for the parallelizable checklist.
Read `API_CONTRACTS.md` and `DESIGN.md` for the locked behaviour.
Do not touch the other repos (TM-LMS, TM-Scan, LS-Marker, LS-Trainer) yet.
