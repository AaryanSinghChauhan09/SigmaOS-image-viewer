//! SigmaOS-image-viewer — image format detection and header metadata.
//!
//! Inspired by `gwenview`/`eog` info panels and `file`/`exiftool` header
//! probing. Decoder-free: parses PNG/JPEG/GIF/WebP/BMP/SVG/TIFF/AVIF
//! headers directly — no image decoding dependencies.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod dims;
pub mod format;

pub use dims::{dimensions, Dimensions};
pub use format::{detect, ImageFormat};

use serde::Serialize;
use std::fs;
use std::path::Path;

/// How many leading bytes to read for header probing.
const PROBE_BYTES: usize = 256 * 1024; // 256 KiB covers all tested headers

/// Image metadata report.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ImageInfo {
    /// Path probed.
    pub path: String,
    /// Detected format.
    pub format: String,
    /// Width/height in pixels when parseable.
    pub width: Option<u32>,
    /// Height.
    pub height: Option<u32>,
    /// File size in bytes.
    pub size_bytes: u64,
    /// MIME type guess.
    pub mime: String,
}

/// MIME for a format.
pub fn mime(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Gif => "image/gif",
        ImageFormat::WebP => "image/webp",
        ImageFormat::Bmp => "image/bmp",
        ImageFormat::Svg => "image/svg+xml",
        ImageFormat::Tiff => "image/tiff",
        ImageFormat::Avif => "image/avif",
        ImageFormat::Unknown => "application/octet-stream",
    }
}

/// Probe an image file: detect format + extract dimensions.
pub fn probe(path: &Path) -> std::io::Result<ImageInfo> {
    let file = fs::File::open(path)?;
    let size_bytes = file.metadata()?.len();
    use std::io::Read;
    let mut head = Vec::new();
    file.take(PROBE_BYTES as u64).read_to_end(&mut head)?;
    let format = detect(&head);
    let dims = dims::dimensions(format, &head);
    Ok(ImageInfo {
        path: path.display().to_string(),
        format: format.name().to_string(),
        width: dims.map(|d| d.width),
        height: dims.map(|d| d.height),
        size_bytes,
        mime: mime(format).to_string(),
    })
}

/// Probe all recognized image files in a directory in deterministic path order (`pix`/`xviewer` gallery parity).
pub fn probe_directory(dir: &Path) -> std::io::Result<Vec<ImageInfo>> {
    if dir
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "path traversal ('..') is disallowed",
        ));
    }
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        if p.is_file() {
            paths.push(p);
        }
    }
    paths.sort();

    let mut out = Vec::new();
    for p in paths {
        if let Ok(info) = probe(&p) {
            if info.format != "unknown" {
                out.push(info);
            }
        }
    }
    Ok(out)
}

/// Render info as text.
pub fn render_text(info: &ImageInfo) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let _ = writeln!(out, "File: {}", info.path);
    let _ = writeln!(out, "Format: {} ({})", info.format, info.mime);
    if let (Some(w), Some(h)) = (info.width, info.height) {
        let _ = writeln!(out, "Dimensions: {w}x{h}");
    } else {
        let _ = writeln!(out, "Dimensions: unknown");
    }
    let _ = writeln!(out, "Size: {} bytes", info.size_bytes);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_map() {
        assert_eq!(mime(ImageFormat::Png), "image/png");
        assert_eq!(mime(ImageFormat::Svg), "image/svg+xml");
        assert_eq!(mime(ImageFormat::Unknown), "application/octet-stream");
    }

    #[test]
    fn probe_png_file() {
        // Arrange — minimal valid PNG header
        let dir = std::env::temp_dir().join(format!("imgv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("test.png");
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&[0, 0, 0, 13]);
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&100u32.to_be_bytes());
        png.extend_from_slice(&50u32.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        std::fs::write(&p, &png).unwrap();
        // Act
        let info = probe(&p).unwrap();
        // Assert
        assert_eq!(info.format, "png");
        assert_eq!(info.width, Some(100));
        assert_eq!(info.height, Some(50));
        assert_eq!(info.mime, "image/png");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn probe_unknown_file() {
        // Arrange
        let dir = std::env::temp_dir().join(format!("imgv-u-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("data.bin");
        std::fs::write(&p, b"not an image").unwrap();
        // Act
        let info = probe(&p).unwrap();
        // Assert
        assert_eq!(info.format, "unknown");
        assert!(info.width.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn probe_directory_scans_images_and_rejects_traversal() {
        // Arrange
        let dir = std::env::temp_dir().join(format!("imgv-gal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&[0, 0, 0, 13]);
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&32u32.to_be_bytes());
        png.extend_from_slice(&16u32.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        std::fs::write(dir.join("a.png"), &png).unwrap();
        std::fs::write(dir.join("notes.txt"), b"plain text").unwrap();

        // Act
        let gallery = probe_directory(&dir).unwrap();
        let trav = probe_directory(Path::new("../gallery")).unwrap_err();
        let _ = std::fs::remove_dir_all(&dir);

        // Assert
        assert_eq!(gallery.len(), 1);
        assert_eq!(gallery[0].format, "png");
        assert_eq!(trav.kind(), std::io::ErrorKind::InvalidInput);
    }
}
