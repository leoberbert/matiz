# matiz

**Color schemes from wallpapers, in Rust.** `matiz` extracts the palette of an image and turns it into a readable 16-color terminal scheme (dark or light), ready for Alacritty, kitty, foot, WezTerm, Ghostty, Base16, pywal templates or CSS.

*Matiz* is Portuguese for "hue".

[![CI](https://github.com/leoberbert/matiz/actions/workflows/ci.yml/badge.svg)](https://github.com/leoberbert/matiz/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/license-MIT-34D399)

- 🎯 **Perceptual extraction:** k-means clustering in the Oklab color space, deterministic, with near-duplicate colors merged.
- 🔴 **Red stays red:** the six ANSI accents keep their standard hues and only lean towards the wallpaper's colors, up to a configurable limit.
- 👓 **Guaranteed contrast:** every text color meets a minimum WCAG contrast ratio against the background (4.5 by default; 7 for the foreground).
- 🌗 **Dark and light** schemes from the same image.
- 📦 **Library first:** a small API, no `unsafe`, and an optional `image` dependency. Pass raw pixels if you already have them.
- 🧩 **Base16** schemes (tinted-theming YAML) built with the same rules.
- 📝 **pywal-compatible templates:** `{color1}`, `{color1.strip}`, `{background.rgb}`… your existing pywal templates work.
- 🖥️ **Optional CLI** with output for pywal JSON, Alacritty, kitty, foot, WezTerm, Ghostty, X resources, CSS and Base16.

> [!NOTE]
> Early stage. The API may change before 1.0.

## Library

```toml
[dependencies]
matiz = "0.2"
```

```rust
use matiz::{extract_from_path, ExtractOptions, Scheme, SchemeOptions};

let palette = extract_from_path("wallpaper.jpg", &ExtractOptions::default())?;
for swatch in palette.iter() {
    println!("{} {:.1}%", swatch.rgb, swatch.weight * 100.0);
}

let dark = Scheme::terminal16(&palette, &SchemeOptions::default());
let light = Scheme::terminal16(&palette, &SchemeOptions::light());
std::fs::write("alacritty-colors.toml", dark.to_alacritty())?;

// Any pywal-style template:
let css = dark.render("body {{ background: {background}; color: {foreground}; }}");

// Base16, for tools that use tinted-theming schemes:
let b16 = matiz::Base16::from_palette(&palette, &SchemeOptions::default());
println!("{}", b16.to_yaml("my-wallpaper"));
```

Without the `image` feature (`default-features = false`), use `matiz::extract(&pixels, &opts)` with `&[[u8; 3]]` sRGB pixels.

### Options

| `ExtractOptions` | Default | |
| --- | --- | --- |
| `colors` | 8 | Maximum number of colors |
| `max_samples` | 65 536 | Pixels are subsampled to about this many |
| `merge_distance` | 0.04 | Clusters closer than this (Oklab ΔE) are merged |
| `seed` | fixed | Same input and seed, same palette |

| `SchemeOptions` | Default | |
| --- | --- | --- |
| `mode` | `Dark` | `Dark` or `Light` |
| `min_contrast` | 4.5 | Minimum WCAG contrast of text colors |
| `min_contrast_dim` | 3.0 | Minimum contrast of color 8 (comments) |
| `hue_pull` | 0.5 | How far accents move towards the wallpaper hues (0 to 1) |
| `max_hue_shift` | 25° | Maximum shift away from the standard ANSI hue |
| `min_hue_separation` | 30° | Minimum hue gap kept between neighbouring accents |
| `min_chroma`, `max_chroma` | 0.08, 0.19 | Accent saturation range (Oklch chroma) |

## Command line

```sh
cargo install matiz --features cli
```

Prebuilt binaries for Linux (x86_64, aarch64) and Windows are attached to each [release](https://github.com/leoberbert/matiz/releases).

```text
matiz <image> [options]

  -f, --format <fmt>     output format (default: preview)
  -t, --template <file>  fill a pywal-style template instead of --format
  -l, --light            light scheme (default: dark)
  -n, --colors <n>       colors to extract (default: 8)
      --contrast <x>     minimum text contrast, WCAG ratio (default: 4.5)
      --pull <x>         how far accents lean towards the wallpaper, 0-1 (default: 0.5)

Formats: preview, palette, json (pywal), alacritty, kitty, foot, wezterm,
         ghostty, xresources, css, base16
```

```sh
matiz ~/Pictures/wall.jpg                      # truecolor preview in the terminal
matiz ~/Pictures/wall.jpg -f alacritty > ~/.config/alacritty/colors.toml
matiz ~/Pictures/wall.jpg -f json > ~/.cache/wal/colors.json   # pywal-style JSON
matiz ~/Pictures/wall.jpg -t ~/.config/wal/templates/colors-rofi.rasi > ~/.cache/colors.rasi
matiz ~/Pictures/wall.jpg --light -f base16 > wall-light.yaml
```

### Templates

| Placeholder | Output |
| --- | --- |
| `{background}`, `{foreground}`, `{cursor}`, `{color0}` … `{color15}` | `#1a2b3c` |
| `{color1.strip}` | `1a2b3c` |
| `{color1.rgb}` | `26,43,60` |
| `{color1.red}`, `{color1.green}`, `{color1.blue}` | `26` |
| `{color1.xrgba}` | `1a/2b/3c/ff` |
| `{{`, `}}` | `{`, `}` |

Unknown placeholders are left as they are.

To see how a wallpaper turns out, render a preview image with the wallpaper, its palette and both schemes:

```sh
cargo run --release --example swatch -- wall.jpg preview.png
```

## How it works

1. **Extract:** the image is downscaled to 512 px, converted to Oklab and clustered with k-means++ (deterministic seed). Clusters closer than `merge_distance` are merged, and colors are sorted by how much of the image they cover.
2. **Background and foreground** take the hue of the dominant color, with low chroma: a tinted near-black (or near-white) instead of pure black.
3. **Accents:** for each ANSI hue (red, green, yellow, blue, magenta, cyan), the closest colorful swatch within 45° pulls the hue by `hue_pull`, limited to `max_hue_shift`, and lends its chroma, without moving closer than `min_hue_separation` to a neighbouring accent. Calm wallpapers give calmer accents.
4. **Lightness by hue:** like hand-made themes, yellow is lighter and red darker than the other accents, so red, orange and yellow stay apart even on low-chroma wallpapers.
5. **Contrast:** each text color moves in lightness, away from the background, until it reaches the minimum contrast. Colors outside sRGB are gamut-mapped by reducing chroma, keeping lightness and hue.

## Development

```sh
cargo fmt --check
cargo clippy --all-features --all-targets -- -D warnings
cargo test --all-features
```

`tests/fixtures.rs` runs the whole pipeline on six public domain paintings and photos (`tests/fixtures/SOURCES.md`), checks contrast and that no two accents look alike, and compares the output with `tests/snapshots/`. After an intended change, regenerate the snapshots with `MATIZ_BLESS=1 cargo test --test fixtures` and review the diff.

## License

MIT © Leonardo Berbert
