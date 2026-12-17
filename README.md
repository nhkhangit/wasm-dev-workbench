# Local-First Rust WebAssembly Workbench

[![WASM Build & Test CI](https://github.com/nhkhangit/wasm-dev-workbench/actions/workflows/wasm-ci.yml/badge.svg)](https://github.com/nhkhangit/wasm-dev-workbench/actions/workflows/wasm-ci.yml)
[![Live Tools](https://img.shields.io/badge/Live%20Apps-tools.geometal.store-654FF0?style=flat-square)](https://tools.geometal.store)

A zero-server **Rust → WebAssembly** developer utility crate powering local-first browser execution — designed by **Khang Nguyen** (*Solution Architect, Geometal*).

---

## Privacy Boundary Architecture

```mermaid
flowchart LR
    Input["Sensitive Payload\n(JWT · Secret · JSON)"] -->|"In-Browser Memory Only"| WASM["Rust WASM Core\n(wasm32-unknown-unknown)"]
    WASM -->|"Instant Output"| UI["Browser UI"]
    WASM -. "0 Bytes Transmitted" .- Net["Backend Servers"]
```

## Included Local-First Utilities

- **JWT Inspector (`jwt.rs`)**: Decodes Base64URL header & payload JSON locally without leaking tokens to third-party servers.
- **Crypto Digest (`digest.rs`)**: Pure-Rust `SHA-256` and `HMAC-SHA256` hex computation.
- **Canonical JSON & Structural Diff (`json_diff.rs`)**: Deterministic key sorting and top-level key comparison (`added`, `removed`, `changed`).

## Build & Verify

```bash
cargo test
cargo build --target wasm32-unknown-unknown --release
```
