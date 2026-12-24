//! `matiz` command line tool.

use std::process::ExitCode;

use matiz::{extract_from_path, ExtractOptions, Mode, Scheme, SchemeOptions};

const USAGE: &str = "\
matiz: color schemes from wallpapers

Usage: matiz <image> [options]

Options:
  -f, --format <fmt>   preview (default), json, alacritty, kitty, foot, css, palette
  -l, --light          light scheme (default: dark)
  -n, --colors <n>     colors to extract (default: 8)
      --contrast <x>   minimum text contrast, WCAG ratio (default: 4.5)
  -h, --help           show this help
  -V, --version        show the version";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("matiz: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<String, String> {
    let mut path = None;
    let mut format = "preview".to_string();
    let mut ex = ExtractOptions::default();
    let mut sc = SchemeOptions::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "-h" | "--help" => return Ok(format!("{USAGE}\n")),
            "-V" | "--version" => return Ok(format!("matiz {}\n", env!("CARGO_PKG_VERSION"))),
            "-l" | "--light" => sc.mode = Mode::Light,
            "-f" | "--format" => format = value(&a)?,
            "-n" | "--colors" => {
                ex.colors = value(&a)?
                    .parse()
                    .ok()
                    .filter(|n| (1..=64).contains(n))
                    .ok_or("--colors must be between 1 and 64")?;
            }
            "--contrast" => {
                sc.min_contrast = value(&a)?
                    .parse()
                    .ok()
                    .filter(|x: &f32| (1.0..=21.0).contains(x))
                    .ok_or("--contrast must be between 1 and 21")?;
            }
            s if s.starts_with('-') => return Err(format!("unknown option {s}\n\n{USAGE}")),
            _ if path.is_none() => path = Some(a),
            _ => return Err("only one image can be given".into()),
        }
    }
    let path = path.ok_or(format!("missing image\n\n{USAGE}"))?;
    let palette = extract_from_path(&path, &ex).map_err(|e| format!("{path}: {e}"))?;
    if format == "palette" {
        return Ok(palette
            .iter()
            .map(|s| format!("{} {:5.1}%\n", s.rgb, s.weight * 100.0))
            .collect());
    }
    let scheme = Scheme::terminal16(&palette, &sc);
    Ok(match format.as_str() {
        "preview" => scheme.to_ansi_preview(),
        "json" => scheme.to_json(),
        "alacritty" => scheme.to_alacritty(),
        "kitty" => scheme.to_kitty(),
        "foot" => scheme.to_foot(),
        "css" => scheme.to_css(),
        other => return Err(format!("unknown format {other}")),
    })
}
