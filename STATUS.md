# SigmaOS-image-viewer — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-image-viewer` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Image metadata engine — decoder-free format detection + header dimensions (PNG/JPEG/GIF/WebP/BMP/SVG/TIFF/AVIF)
- **Working State:** **Implemented — metadata engine + CLI complete**
- **Declared Maturity:** `Beta`
- **Test Evidence:** 12 unit tests (magic-byte detection for 8 formats, PNG IHDR/GIF LSD/BMP DIB/JPEG SOF-scan/WebP VP8X-LE24/SVG attrs+viewBox/TIFF IFD dims, probe round-trip, unknown fallback); fmt/clippy clean; verified live on real system PNGs (debian-logo 48x48, cab_extract 22x22)
- **Primary Language & Build:** `Rust` (`Cargo.toml`)

## 2. Architecture

- `src/format.rs` — magic-byte `detect()` → `ImageFormat` (PNG/JPEG/GIF/WEBP RIFF/BMP/TIFF ftyp AVIF/HEIC/SVG sniff) + extensions + names.
- `src/dims.rs` — per-format header parsers: PNG IHDR, JPEG SOF0–15 marker scan (skips APPn/COM), GIF LSD, WebP VP8/VP8L/VP8X (24-bit LE canvas), BMP BITMAPINFO/CORE, SVG width/height/viewBox attrs, TIFF IFD0 tags 256/257 (LE+BE).
- `src/lib.rs` — `probe()` reads ≤256 KiB, returns `ImageInfo` (format/dims/size/mime); `render_text`.
- `src/main.rs` — `sigmaos-image-viewer info|formats` CLI with `--json`.

## 3. What's next

- Actual display backend: pixel decode (PNG via `png` crate, JPEG via `zune-jpeg`/`jpeg-decoder`) + wgpu/softbuffer or compositor layer-shell surface.
- EXIF orientation handling (JPEG APP1) — dims currently ignore rotation.
- Multi-frame (GIF animation, TIFF pages, AVIF sequences) metadata.
- Thumbnail cache generation for SigmaOS-files previews.
