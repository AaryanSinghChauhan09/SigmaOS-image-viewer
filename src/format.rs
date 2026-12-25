//! Image format detection by magic bytes.

/// Supported raster/vector formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// PNG (`\x89PNG`).
    Png,
    /// JPEG (`\xFF\xD8`).
    Jpeg,
    /// GIF87a/89a.
    Gif,
    /// WebP (RIFF....WEBP).
    WebP,
    /// BMP (`BM`).
    Bmp,
    /// SVG (XML with `<svg`).
    Svg,
    /// TIFF (`II*`/`MM*`).
    Tiff,
    /// AVIF/HEIC (`ftyp` brand) — metadata limited.
    Avif,
    /// Unknown/unsupported.
    Unknown,
}

impl ImageFormat {
    /// Canonical name.
    pub fn name(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpeg",
            ImageFormat::Gif => "gif",
            ImageFormat::WebP => "webp",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Svg => "svg",
            ImageFormat::Tiff => "tiff",
            ImageFormat::Avif => "avif",
            ImageFormat::Unknown => "unknown",
        }
    }
    /// Common file extensions.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            ImageFormat::Png => &["png"],
            ImageFormat::Jpeg => &["jpg", "jpeg", "jpe"],
            ImageFormat::Gif => &["gif"],
            ImageFormat::WebP => &["webp"],
            ImageFormat::Bmp => &["bmp", "dib"],
            ImageFormat::Svg => &["svg", "svgz"],
            ImageFormat::Tiff => &["tif", "tiff"],
            ImageFormat::Avif => &["avif", "heic", "heif"],
            ImageFormat::Unknown => &[],
        }
    }
}

/// Detect format from the first bytes of a file.
pub fn detect(head: &[u8]) -> ImageFormat {
    if head.len() >= 8 && &head[..8] == b"\x89PNG\r\n\x1a\n" {
        return ImageFormat::Png;
    }
    if head.len() >= 3 && head[0] == 0xFF && head[1] == 0xD8 && head[2] == 0xFF {
        return ImageFormat::Jpeg;
    }
    if head.len() >= 6 && (&head[..6] == b"GIF87a" || &head[..6] == b"GIF89a") {
        return ImageFormat::Gif;
    }
    if head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        return ImageFormat::WebP;
    }
    if head.len() >= 2 && &head[..2] == b"BM" {
        return ImageFormat::Bmp;
    }
    if head.len() >= 4 && (&head[..4] == b"II*\x00" || &head[..4] == b"MM\x00*") {
        return ImageFormat::Tiff;
    }
    if head.len() >= 12 && &head[4..8] == b"ftyp" {
        let brand = &head[8..12];
        if brand == b"avif" || brand == b"avis" {
            return ImageFormat::Avif;
        }
        // heic/heix/mif1 also ftyp — treat as Avif-family for now
        if matches!(brand, b"heic" | b"heix" | b"hevc" | b"mif1" | b"msf1") {
            return ImageFormat::Avif;
        }
    }
    // SVG: look for '<' + optional BOM/whitespace + '<svg' or '<?xml' ... '<svg'
    if looks_like_svg(head) {
        return ImageFormat::Svg;
    }
    ImageFormat::Unknown
}

fn looks_like_svg(head: &[u8]) -> bool {
    // Cheap check: contains b"<svg" within first 2KB and starts with '<' or BOM/space.
    let limit = head.len().min(2048);
    let window = &head[..limit];
    let needle = b"<svg";
    window.windows(needle.len()).any(|w| w == needle)
        && window
            .iter()
            .find(|&&b| !b.is_ascii_whitespace() && b != 0xEF && b != 0xBB && b != 0xBF)
            .map(|&b| b == b'<')
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_formats() {
        assert_eq!(detect(b"\x89PNG\r\n\x1a\n...."), ImageFormat::Png);
        assert_eq!(detect(&[0xFF, 0xD8, 0xFF, 0xE0]), ImageFormat::Jpeg);
        assert_eq!(detect(b"GIF89a...."), ImageFormat::Gif);
        assert_eq!(detect(b"RIFF\x00\x00\x00\x00WEBPVP8 "), ImageFormat::WebP);
        assert_eq!(detect(b"BMxxxx"), ImageFormat::Bmp);
        assert_eq!(detect(b"II*\x00xxxx"), ImageFormat::Tiff);
        assert_eq!(detect(b"\x00\x00\x00\x18ftypavif"), ImageFormat::Avif);
        assert_eq!(
            detect(b"<?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
            ImageFormat::Svg
        );
        assert_eq!(detect(b"random data"), ImageFormat::Unknown);
    }

    #[test]
    fn extensions_nonempty_for_known() {
        assert!(!ImageFormat::Png.extensions().is_empty());
        assert!(ImageFormat::Unknown.extensions().is_empty());
    }
}
