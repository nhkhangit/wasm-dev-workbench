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

## Compare inventory by product ID

Try `diff_json_keys` with two stock snapshots, using each product ID as a top-level key.

```json
{"001": 12, "002": 5, "003": 8}
```

```json
{"002": 5, "001": 9, "004": 6}
```

The result lists `004` as added, `003` as removed and `001` as changed. Product `002` moved to the first position and still has five units.

[Compare the same inventory as CSV](https://tools.geometal.store/csv-diff). The browser tool matches rows by the **Mã** column. Move the first row below the second in the new table and click **Đối chiếu**. The row numbers change and the same three IDs appear in the report.

## Reproduce a traffic estimate in the browser

[Open the capacity estimator with a sample workload](https://tools.geometal.store/capacity-estimator?dau=1000000&req=100&peak=8&payloadKb=1&readPct=99). One million daily users making 100 requests each average about 1,157 requests per second. An 8× peak raises that to about 9,259. Change the multiplier and run the estimate again to see how peak read and write rates change.

## Build & Verify

```bash
cargo test
cargo build --target wasm32-unknown-unknown --release
```
