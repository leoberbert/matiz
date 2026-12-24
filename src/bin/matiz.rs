//! `matiz` command line tool.

use std::process::ExitCode;

use matiz::{extract_from_path, Base16, ExtractOptions, Mode, Scheme, SchemeOptions};

const USAGE: &str = "\
matiz: color schemes from wallpapers

Usage: matiz <image> [options]

Options:
  -f, --format <fmt>     output format (default: preview)
  -t, --template <file>  fill a pywal-style template instead of --format
  -l, --light            light scheme (default: dark)
  -n, --colors <n>       colors to extract (default: 8)
      --contrast <x>     minimum text contrast, WCAG ratio (default: 4.5)
      --pull <x>         how far accents lean towards the wallpaper, 0-1 (default: 0.5)
  -h, --help             show this help
  -V, --version          show the version

Formats:
  preview, palette, json (pywal), alacritty, kitty, foot, wezterm, ghostty,
  xresources, css, base16 (tinted-theming YAML)";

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

fn parse<T: std::str::FromStr + PartialOrd>(
    v: String,
    lo: T,
    hi: T,
    err: &str,
) -> Result<T, String> {
    v.parse()
        .ok()
        .filter(|x| *x >= lo && *x <= hi)
        .ok_or_else(|| err.to_string())
}

fn run(args: Vec<String>) -> Result<String, String> {
    let mut path = None;
    let mut format = "preview".to_string();
    let mut template = None;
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
            "-t" | "--template" => template = Some(value(&a)?),
            "-n" | "--colors" => {
                ex.colors = parse(value(&a)?, 1, 64, "--colors must be between 1 and 64")?;
            }
            "--contrast" => {
                sc.min_contrast =
                    parse(value(&a)?, 1.0, 21.0, "--contrast must be between 1 and 21")?;
            }
            "--pull" => {
                sc.hue_pull = parse(value(&a)?, 0.0, 1.0, "--pull must be between 0 and 1")?;
            }
            s if s.starts_with('-') => return Err(format!("unknown option {s}\n\n{USAGE}")),
            _ if path.is_none() => path = Some(a),
            _ => return Err("only one image can be given".into()),
        }
    }
    let path = path.ok_or(format!("missing image\n\n{USAGE}"))?;
    let palette = extract_from_path(&path, &ex).map_err(|e| format!("{path}: {e}"))?;
    let scheme = Scheme::terminal16(&palette, &sc);

    if let Some(t) = template {
        let text = std::fs::read_to_string(&t).map_err(|e| format!("{t}: {e}"))?;
        return Ok(scheme.render(&text));
    }

    Ok(match format.as_str() {
        "palette" => palette
            .iter()
            .map(|s| format!("{} {:5.1}%\n", s.rgb, s.weight * 100.0))
            .collect(),
        "preview" => scheme.to_ansi_preview(),
        "json" => scheme.to_json(),
        "alacritty" => scheme.to_alacritty(),
        "kitty" => scheme.to_kitty(),
        "foot" => scheme.to_foot(),
        "wezterm" => scheme.to_wezterm(),
        "ghostty" => scheme.to_ghostty(),
        "xresources" => scheme.to_xresources(),
        "css" => scheme.to_css(),
        "base16" => {
            let name = std::path::Path::new(&path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "matiz".into());
            Base16::from_palette(&palette, &sc).to_yaml(&name)
        }
        other => return Err(format!("unknown format {other}\n\n{USAGE}")),
    })
}
