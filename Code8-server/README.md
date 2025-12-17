# Code8 Server

Minimal Actix Web backend skeleton.

## Run
- `cd Code8-server`
- `cargo run`
- The server listens on `127.0.0.1:8080` by default.

## Environment
- `HOST` (default `127.0.0.1`)
- `PORT` (default `8080`)
- `RUST_LOG` (optional tracing filter, e.g. `info` or `debug`)

## Health Check
- `curl -i http://127.0.0.1:8080/health` should return `{"status":"ok"}`.
