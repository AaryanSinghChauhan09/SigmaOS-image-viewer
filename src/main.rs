#![forbid(unsafe_code)]

use sigmaos_image_viewer::{probe, render_text, ImageInfo};
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> &'static str {
    "Usage: sigmaos-image-viewer <command> [files...] [options]\n\
     \n\
     Commands:\n\
     \x20 info <file...> [--json]   Probe format + dimensions for each file\n\
     \x20 formats                   List supported formats\n\
     \x20 -h, --help                Show this help"
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!("{}", usage());
        return Ok(if args.is_empty() {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    let json = args.iter().any(|a| a == "--json");
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();

    match positional.first().map(|s| s.as_str()) {
        Some("formats") => {
            use sigmaos_image_viewer::ImageFormat;
            for f in [
                ImageFormat::Png,
                ImageFormat::Jpeg,
                ImageFormat::Gif,
                ImageFormat::WebP,
                ImageFormat::Bmp,
                ImageFormat::Svg,
                ImageFormat::Tiff,
                ImageFormat::Avif,
            ] {
                println!(
                    "{:<6} {:<24} {}",
                    f.name(),
                    sigmaos_image_viewer::mime(f),
                    f.extensions().join(", ")
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Some("info") => {
            let files = &positional[1..];
            if files.is_empty() {
                return Err("info requires at least one file".into());
            }
            let mut infos: Vec<ImageInfo> = Vec::new();
            let mut failures = 0;
            for f in files {
                match probe(&PathBuf::from(f)) {
                    Ok(i) => infos.push(i),
                    Err(e) => {
                        eprintln!("{}: {e}", f);
                        failures += 1;
                    }
                }
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&infos).unwrap());
            } else {
                for i in &infos {
                    print!("{}", render_text(i));
                }
            }
            if failures > 0 {
                return Err(format!("{failures} file(s) failed"));
            }
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(format!(
            "unknown command '{}'\n{}",
            positional
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            usage()
        )),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("sigmaos-image-viewer: {e}");
            ExitCode::from(2)
        }
    }
}
