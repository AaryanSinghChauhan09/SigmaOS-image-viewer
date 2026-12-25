//! Per-format dimension parsers — header-only, no full decode.

use crate::format::ImageFormat;

/// Parsed intrinsic size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dimensions {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Extract dimensions for `format` from `data` (may be a prefix of the file).
pub fn dimensions(format: ImageFormat, data: &[u8]) -> Option<Dimensions> {
    match format {
        ImageFormat::Png => png_dims(data),
        ImageFormat::Jpeg => jpeg_dims(data),
        ImageFormat::Gif => gif_dims(data),
        ImageFormat::WebP => webp_dims(data),
        ImageFormat::Bmp => bmp_dims(data),
        ImageFormat::Svg => svg_dims(data),
        ImageFormat::Tiff => tiff_dims(data),
        ImageFormat::Avif | ImageFormat::Unknown => None,
    }
}

fn be16(d: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*d.get(off)?, *d.get(off + 1)?]))
}
fn le24(d: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes([
        *d.get(off)?,
        *d.get(off + 1)?,
        *d.get(off + 2)?,
        0,
    ]))
}
fn be32(d: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_be_bytes([
        *d.get(off)?,
        *d.get(off + 1)?,
        *d.get(off + 2)?,
        *d.get(off + 3)?,
    ]))
}
fn le16(d: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*d.get(off)?, *d.get(off + 1)?]))
}
fn le32(d: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes([
        *d.get(off)?,
        *d.get(off + 1)?,
        *d.get(off + 2)?,
        *d.get(off + 3)?,
    ]))
}

fn png_dims(d: &[u8]) -> Option<Dimensions> {
    // signature(8) + len(4) + "IHDR"(4) + width(4) + height(4)
    if d.len() < 24 || &d[12..16] != b"IHDR" {
        return None;
    }
    Some(Dimensions {
        width: be32(d, 16)?,
        height: be32(d, 20)?,
    })
}

fn gif_dims(d: &[u8]) -> Option<Dimensions> {
    // header(6) + LSD width(2) + height(2)
    if d.len() < 10 {
        return None;
    }
    Some(Dimensions {
        width: be16(d, 6)? as u32,
        height: be16(d, 8)? as u32,
    })
}

fn bmp_dims(d: &[u8]) -> Option<Dimensions> {
    // file header 14 bytes; DIB header size at 14; width/height at 18/22 (BITMAPINFOHEADER)
    if d.len() < 26 {
        return None;
    }
    let dib_size = le32(d, 14)?;
    if dib_size == 12 {
        // BITMAPCOREHEADER: u16 width/height at 18/20
        return Some(Dimensions {
            width: le16(d, 18)? as u32,
            height: le16(d, 20)? as u32,
        });
    }
    let w = le32(d, 18)? as i32;
    let h = le32(d, 22)? as i32;
    Some(Dimensions {
        width: w.unsigned_abs(),
        height: h.unsigned_abs(), // top-down BMPs have negative height
    })
}

fn jpeg_dims(d: &[u8]) -> Option<Dimensions> {
    // scan markers: FF xx len(2) payload; SOF markers C0..CF except C4/C8/CC
    let mut i = 2; // skip SOI
    while i + 4 <= d.len() {
        if d[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = d[i + 1];
        // standalone markers without length
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            i += 2;
            continue;
        }
        let len = be16(d, i + 2)? as usize;
        if len < 2 || i + 2 + len > d.len() {
            return None;
        }
        let is_sof = (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC);
        if is_sof {
            // payload: precision(1) height(2) width(2)
            return Some(Dimensions {
                height: be16(d, i + 5)? as u32,
                width: be16(d, i + 7)? as u32,
            });
        }
        i += 2 + len;
    }
    None
}

fn webp_dims(d: &[u8]) -> Option<Dimensions> {
    // RIFF(12) then chunks: fourcc(4) size(4) data
    if d.len() < 20 {
        return None;
    }
    let mut off = 12usize;
    while off + 8 <= d.len() {
        let fourcc = &d[off..off + 4];
        let size = le32(d, off + 4)? as usize;
        let data = off + 8;
        if data + size > d.len() + 1 {
            // chunk size may exceed buffer for truncated reads; clamp checks below
        }
        match fourcc {
            b"VP8 " => {
                // lossy: frame tag 3 bytes, start code 9D 012A, then w/h 14-bit LE
                if d.len() < data + 10 {
                    return None;
                }
                if d[data + 3..data + 6] != [0x9D, 0x01, 0x2A] {
                    return None;
                }
                let w = (le16(d, data + 6)? & 0x3FFF) as u32;
                let h = (le16(d, data + 8)? & 0x3FFF) as u32;
                return Some(Dimensions {
                    width: w,
                    height: h,
                });
            }
            b"VP8L" => {
                // lossless: signature 0x2F then 14-bit w-1/h-1 packed
                if d.len() < data + 5 || d[data] != 0x2F {
                    return None;
                }
                let bits = le32(d, data + 1)?;
                let w = (bits & 0x3FFF) + 1;
                let h = ((bits >> 14) & 0x3FFF) + 1;
                return Some(Dimensions {
                    width: w,
                    height: h,
                });
            }
            b"VP8X" => {
                // extended: canvas w-1/h-1 as 24-bit LE at data+4/+7
                if d.len() < data + 10 {
                    return None;
                }
                // VP8X canvas dims are 24-bit little-endian (RIFF byte order)
                let w = le24(d, data + 4)? + 1;
                let h = le24(d, data + 7)? + 1;
                return Some(Dimensions {
                    width: w,
                    height: h,
                });
            }
            _ => {}
        }
        off = data + size + (size & 1); // chunks are even-aligned
    }
    None
}

fn tiff_dims(d: &[u8]) -> Option<Dimensions> {
    // II(42) MM(42): read IFD0 entry count, find tags 256/257
    let le = d.starts_with(b"II");
    let rd16 = |o: usize| -> Option<u16> {
        if le {
            le16(d, o)
        } else {
            be16(d, o)
        }
    };
    let rd32 = |o: usize| -> Option<u32> {
        if le {
            le32(d, o)
        } else {
            Some(u32::from_be_bytes([
                *d.get(o)?,
                *d.get(o + 1)?,
                *d.get(o + 2)?,
                *d.get(o + 3)?,
            ]))
        }
    };
    if d.len() < 8 || rd16(2)? != 42 {
        return None;
    }
    let ifd = rd32(4)? as usize;
    let count = rd16(ifd)? as usize;
    let mut w = None;
    let mut h = None;
    for i in 0..count.min(200) {
        let e = ifd + 2 + i * 12;
        let tag = rd16(e)?;
        let val = rd32(e + 8)?;
        match tag {
            256 => w = Some(val),
            257 => h = Some(val),
            _ => {}
        }
    }
    Some(Dimensions {
        width: w?,
        height: h?,
    })
}

fn svg_dims(d: &[u8]) -> Option<Dimensions> {
    let text = String::from_utf8_lossy(d);
    // find width/height attrs or viewBox on the <svg ...> tag
    let svg_start = text.find("<svg")?;
    let tag_end = text[svg_start..].find('>')? + svg_start;
    let tag = &text[svg_start..=tag_end];
    let w = attr_value(tag, "width").and_then(parse_svg_len);
    let h = attr_value(tag, "height").and_then(parse_svg_len);
    if let (Some(w), Some(h)) = (w, h) {
        return Some(Dimensions {
            width: w as u32,
            height: h as u32,
        });
    }
    // fall back to viewBox="minx miny w h"
    let vb = attr_value(tag, "viewBox")?;
    let nums: Vec<f64> = vb
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|s| s.parse().ok())
        .collect();
    if nums.len() == 4 {
        return Some(Dimensions {
            width: nums[2] as u32,
            height: nums[3] as u32,
        });
    }
    None
}

fn attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=");
    let pos = tag.find(&needle)? + needle.len();
    let rest = &tag[pos..];
    let quote = rest.chars().next()?;
    if quote == '"' || quote == '\'' {
        let end = rest[1..].find(quote)? + 1;
        Some(&rest[1..end])
    } else {
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '>')
            .unwrap_or(rest.len());
        Some(&rest[..end])
    }
}

fn parse_svg_len(s: &str) -> Option<f64> {
    // strip units: px default; accept plain numbers
    let t = s.trim().trim_end_matches("px");
    t.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::ImageFormat::*;

    #[test]
    fn png_dims_from_ihdr() {
        // Arrange — 8-byte sig + len + IHDR + w/h
        let mut d = b"\x89PNG\r\n\x1a\n".to_vec();
        d.extend_from_slice(&[0, 0, 0, 13]);
        d.extend_from_slice(b"IHDR");
        d.extend_from_slice(&640u32.to_be_bytes());
        d.extend_from_slice(&480u32.to_be_bytes());
        // Act
        let dims = dimensions(Png, &d).unwrap();
        // Assert
        assert_eq!(
            dims,
            Dimensions {
                width: 640,
                height: 480
            }
        );
    }

    #[test]
    fn gif_dims() {
        let mut d = b"GIF89a".to_vec();
        d.extend_from_slice(&320u16.to_be_bytes());
        d.extend_from_slice(&200u16.to_be_bytes());
        assert_eq!(dimensions(Gif, &d).unwrap().width, 320);
    }

    #[test]
    fn bmp_dims() {
        let mut d = vec![0u8; 54];
        d[0] = b'B';
        d[1] = b'M';
        d[14..18].copy_from_slice(&40u32.to_le_bytes()); // DIB size
        d[18..22].copy_from_slice(&800i32.to_le_bytes());
        d[22..26].copy_from_slice(&600i32.to_le_bytes());
        let dims = dimensions(Bmp, &d).unwrap();
        assert_eq!(dims.width, 800);
        assert_eq!(dims.height, 600);
    }

    #[test]
    fn jpeg_dims_scans_sof() {
        // Arrange — SOI + APP0 + SOF0
        let mut d = vec![0xFF, 0xD8];
        d.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x10]); // APP0 len 16
        d.extend_from_slice(&[0u8; 14]);
        d.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x10, 0x08]); // SOF0 len 16, precision 8
        d.extend_from_slice(&1024u16.to_be_bytes()); // height
        d.extend_from_slice(&768u16.to_be_bytes()); // width
        d.extend_from_slice(&[0u8; 9]);
        // Act
        let dims = dimensions(Jpeg, &d).unwrap();
        // Assert
        assert_eq!(
            dims,
            Dimensions {
                width: 768,
                height: 1024
            }
        );
    }

    #[test]
    fn webp_vp8x_dims() {
        // Arrange — RIFF....WEBP + VP8X chunk
        let mut d = b"RIFF".to_vec();
        d.extend_from_slice(&[0x1A, 0, 0, 0]);
        d.extend_from_slice(b"WEBP");
        d.extend_from_slice(b"VP8X");
        d.extend_from_slice(&10u32.to_le_bytes());
        d.extend_from_slice(&[0, 0, 0, 0]); // flags
        d.extend_from_slice(&[0xFF, 0xFF, 0x0F]); // w-1 = 0x0FFFFF? use 3 bytes LE
                                                  // actually w-1 24-bit LE at data+4; set to 999 → 0xE7 0x03 0x00
        d.truncate(d.len() - 3);
        d.extend_from_slice(&[0xE7, 0x03, 0x00]); // w-1 = 999
        d.extend_from_slice(&[0xCF, 0x02, 0x00]); // h-1 = 719
                                                  // Act
        let dims = dimensions(WebP, &d).unwrap();
        // Assert
        assert_eq!(dims.width, 1000);
        assert_eq!(dims.height, 720);
    }

    #[test]
    fn svg_dims_attrs_and_viewbox() {
        // Arrange
        let with_attrs =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"></svg>"#;
        let viewbox = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 150"></svg>"#;
        // Act + Assert
        assert_eq!(dimensions(Svg, with_attrs).unwrap().width, 200);
        let vb = dimensions(Svg, viewbox).unwrap();
        assert_eq!(vb.width, 300);
        assert_eq!(vb.height, 150);
    }

    #[test]
    fn tiff_dims() {
        // Arrange — little-endian TIFF, IFD0 with tags 256/257
        let mut d = Vec::new();
        d.extend_from_slice(b"II*\x00");
        d.extend_from_slice(&8u32.to_le_bytes()); // IFD offset
                                                  // pad to 8
        while d.len() < 8 {
            d.push(0);
        }
        d.extend_from_slice(&2u16.to_le_bytes()); // 2 entries
                                                  // entry: tag(2) type(2) count(4) value(4)
        d.extend_from_slice(&256u16.to_le_bytes()); // ImageWidth
        d.extend_from_slice(&4u16.to_le_bytes()); // LONG
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&800u32.to_le_bytes());
        d.extend_from_slice(&257u16.to_le_bytes()); // ImageLength
        d.extend_from_slice(&4u16.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&600u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes()); // next IFD
                                                  // Act
        let dims = dimensions(Tiff, &d).unwrap();
        // Assert
        assert_eq!(dims.width, 800);
        assert_eq!(dims.height, 600);
    }
}
