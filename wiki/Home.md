# SigmaOS-image-viewer

Image metadata engine — decoder-free format detection + header dimensions (PNG/JPEG/GIF/WebP/BMP/SVG/TIFF/AVIF)

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-image-viewer`
- **Depends on:** none declared
- **Test evidence:** `12 unit tests; cargo test green; live probe on system PNGs verified`
- **Next milestone:** Pixel decode + display backend, EXIF orientation, thumbnails

## Modules

- `dims`
- `format`

## Overview

Image metadata engine for SigmaOS — decoder-free format detection and
header parsing for PNG, JPEG, GIF, WebP, BMP, SVG, TIFF, and AVIF/HEIC.

Inspired by `gwenview`/`eog` info panels, `file`, and `exiftool`. Reads
only the first 256 KiB of each file — no image decoding, no heavy deps.

## Commands

```sh
sigmaos-image-viewer info <file...> [--json]
sigmaos-image-viewer formats
```

## Build & Test

```sh
cargo build
cargo test            # 12 tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

- **Category:** Graphics
- **Language:** Rust
- **License:** GPL-3.0-or-later
- **Provides:** `sigmaos-image-viewer`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-image-viewer)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
