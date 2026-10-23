# Paste
### A minimal [Pastebin](https://pastebin.com/) clone built with Rust and Axum

![](img/paste.webp)

## Features

- Create pastes via a simple web interface
- View pastes with syntax highlighting using [highlight.js](https://highlightjs.org/)
- Copy paste content to clipboard with a single click
- View raw paste content
- Mnemonic url generated from BIP39 wordlist (e.g., "apple.orange")
- Temporary by default with a 24 hour expiration
- 1MB paste size limit
- At most 128MB of pastes held at once (`MAX_STORED_BYTES`); past that new pastes get 507 until space frees up
- 30 pastes per client IP per 10 minutes (`PASTES_PER_WINDOW`, `RATE_WINDOW_SECS`), by the `CF-Connecting-IP` header the front door sets; past that 429

## Prerequisites

- Rust and Cargo installed (https://rustup.rs/) for local development
- Docker and Docker Compose (optional, for containerized deployment)

## Development
 - Run the application with
    ```bash
    cargo run
    ```

 - Open your browser and navigate to: http://localhost:3000

 - For live reload during development, install [cargo-watch](https://github.com/watchexec/cargo-watch) and run:
    ```bash
    cargo watch -x run
    ```

## Deployment
- Build and start the container
   ```bash
   docker compose up --build
   ```

- Run in detached mode
   ```bash
   docker compose up -d
   ```

## Tests

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`tests/e2e.rs` starts the server on a free port (`PORT`, default 3000) and
creates and reads pastes over HTTP.

## CI and deployment

[.forgejo/workflows/ci.yml](.forgejo/workflows/ci.yml) runs the checks above,
then on `main` builds the image on azalab-0 and pushes
`git.aza.network/aza/paste:latest` (plus `sha-<7>` and
`main-<12>-<run>` tags). The homelab Deployment runs `:latest` with
`imagePullPolicy: Always`, so a new image is live once the pod restarts.
