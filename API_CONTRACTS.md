# API Contracts

Shared secret key passed as `?key=...` or `X-Dash-Key` header. Same value on all apps. LAN only.

## Dash endpoints (this app, :8090)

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
