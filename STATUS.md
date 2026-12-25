# SigmaOS-image-viewer — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-image-viewer` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Image viewer component for SigmaOS — raster image display, formats, and basic markup
- **Working State:** **Scaffold — seed implementation only**
- **Component Metadata:** Name `SigmaOS-image-viewer` · Version `0.1.0` · Tier `1`
- **Declared Maturity:** `Scaffold`
- **Test Evidence:** Inline unit tests in src/main.rs
- **Next Milestone:** Real implementation
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **CI Workflows:** `ci.yml`

## 2. What's next

- Replace the seed `S` start/stop stub in `src/main.rs` with the real
  `image-viewer implementation.
- Add integration tests under `tests/` and wire `tools-sigmaos.sh check`.
