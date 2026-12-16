# Agent notes

- Mirror Vite / SvelteKit / Biome versions and config from TM-LMS. A11y rules are off.
- Path-based Caddy on hostname `marker`. Dash on 8090.
- Shared secret key for all signalling. LAN only.
- Trainer can restart Dash. Dash coordinates maintenance on LMS / Scan / Marker.
- Scan needs a simple drain (finish current doc, stop intake).
- Marker is instant boot.
- LMS is hard cut.
- Static `static/training.html` for Caddy fallback when Dash is down.
- Systemd units to match existing apps on the host.
