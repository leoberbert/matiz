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

### Installation

```toml
[dependencies]
matiz = "0.2"
```

| Feature | Default | What it adds |
| --- | --- | --- |
| `image` | yes | Reading PNG, JPEG and WebP (`extract_from_path`, `extract_from_image`) through the `image` crate, re-exported as `matiz::image` |
| `cli` | no | The `matiz` binary |

If your app already has the pixels (a screenshot buffer, a GTK texture, a decoded frame), drop the image decoders:

```toml
matiz = { version = "0.2", default-features = false }
```

### Quick start

```rust,no_run
use matiz::{extract_from_path, ExtractOptions, Scheme, SchemeOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Extract the palette of a wallpaper.
    let palette = extract_from_path("wallpaper.jpg", &ExtractOptions::default())?;

    // 2. Build a terminal scheme from it.
    let scheme = Scheme::terminal16(&palette, &SchemeOptions::default());

    // 3. Write it in the format your program reads.
    std::fs::write("colors.toml", scheme.to_alacritty())?;
    Ok(())
}
```

The pipeline has three steps, each usable on its own: **extract** a [`Palette`](#1-extracting-a-palette) from an image, turn it into a [`Scheme` or `Base16`](#2-building-a-scheme), and [export](#3-exporting) it.

### 1. Extracting a palette

From a file (needs the `image` feature):

```rust,no_run
use matiz::{extract_from_path, ExtractOptions};

fn example() -> Result<(), matiz::image::ImageError> {
    let palette = extract_from_path("wallpaper.jpg", &ExtractOptions::default())?;
    Ok(())
}
```

From an image you already decoded with the `image` crate (use the re-export so the versions match):

```rust,no_run
use matiz::{extract_from_image, image, ExtractOptions};

fn example() -> Result<(), matiz::image::ImageError> {
    let img = image::open("wallpaper.png")?;
    let palette = extract_from_image(&img, &ExtractOptions::default());
    Ok(())
}
```

From raw sRGB pixels, with no dependencies at all:

```rust
use matiz::{extract, ExtractOptions};

// One [r, g, b] per pixel, in any order. Here: 70% navy, 30% orange.
let mut pixels = vec![[18, 32, 64]; 700];
pixels.extend(vec![[240, 140, 40]; 300]);

let palette = extract(&pixels, &ExtractOptions::default());
assert_eq!(palette.len(), 2);
```

Large images are subsampled automatically: `extract_from_*` first shrinks the image to 512 px, and `extract` keeps about `max_samples` pixels. Extraction is deterministic: the same image and options always give the same palette.

#### Reading the palette

A `Palette` holds `Swatch`es sorted from the most to the least common color:

```rust
use matiz::Palette;

fn example(palette: &Palette) {
    let main = palette.dominant().expect("palette is empty only for empty input");
    println!("main color {} covers {:.0}% of the image", main.rgb, main.weight * 100.0);

    for swatch in palette.iter() {
        let lch = swatch.oklab.to_oklch();
        println!(
            "{}  {:5.1}%  lightness {:.2}  chroma {:.2}  hue {:3.0}°",
            swatch.rgb, swatch.weight * 100.0, lch.l, lch.c, lch.h
        );
    }
}
```

| `Swatch` field | Type | Meaning |
| --- | --- | --- |
| `rgb` | `Rgb` | The color in 8-bit sRGB; prints as `#rrggbb` |
| `oklab` | `Oklab` | The same color in Oklab (`to_oklch()` for lightness, chroma and hue) |
| `weight` | `f32` | Share of the image, `0.0..=1.0`; all weights add up to 1 |

#### Extraction options

```rust
use matiz::ExtractOptions;

let opts = ExtractOptions {
    colors: 12,           // more, finer colors (default 8)
    merge_distance: 0.02, // merge only very similar colors (default 0.04)
    ..Default::default()
};
```

See [Options](#options) for every field.

### 2. Building a scheme

#### Terminal (16 colors)

```rust
use matiz::{Palette, Scheme, SchemeOptions};

fn example(palette: &Palette) {
    let dark = Scheme::terminal16(palette, &SchemeOptions::default());
    let light = Scheme::terminal16(palette, &SchemeOptions::light());

    println!("background {} foreground {}", dark.background, dark.foreground);
    println!("red {} bright red {}", dark.colors[1], dark.colors[9]);
}
```

| `Scheme` field | Use |
| --- | --- |
| `background`, `foreground` | Default background and text |
| `cursor` | Cursor color (same as the foreground) |
| `selection_background`, `selection_foreground` | Selected text |
| `colors[0..8]` | ANSI black, red, green, yellow, blue, magenta, cyan, white |
| `colors[8..16]` | The bright variants, in the same order (`colors[8]` is usually used for comments) |
| `mode` | `Mode::Dark` or `Mode::Light` |

What is guaranteed, for every image:

- the foreground has a WCAG contrast of at least 7 against the background;
- colors 1–6 and 9–14 reach `min_contrast` (4.5 by default); in dark schemes also 7 and 15;
- color 8 reaches `min_contrast_dim` (3.0 by default);
- each accent stays within `max_hue_shift` of its standard ANSI hue, so red still reads as red.

In light schemes colors 7 and 15 stay light grey, as programs expect "white" to be light; they are not meant for text on the light background.

#### Tuning the look

```rust
use matiz::{Mode, SchemeOptions};

// Closer to the wallpaper: accents lean further towards its colors.
let vivid = SchemeOptions { hue_pull: 0.9, max_hue_shift: 35.0, ..Default::default() };

// Classic ANSI hues, only the background and foreground follow the wallpaper.
let classic = SchemeOptions { hue_pull: 0.0, ..Default::default() };

// Stricter accessibility (WCAG AAA) on a light background.
let aaa = SchemeOptions { mode: Mode::Light, min_contrast: 7.0, ..Default::default() };
```

#### Base16

For tools and editors that use [Base16](https://github.com/tinted-theming/home) schemes: `base00`–`base07` are the background-to-foreground ramp, `base08`–`base0F` the accents (red, orange, yellow, green, cyan, blue, magenta, brown). The same contrast rules apply.

```rust
use matiz::{Base16, Palette, SchemeOptions};

fn example(palette: &Palette) {
    let b16 = Base16::from_palette(palette, &SchemeOptions::default());
    let red = b16.colors[0x08];
    let yaml = b16.to_yaml("my-wallpaper"); // tinted-theming YAML
}
```

### 3. Exporting

| Method | Output | Typical file |
| --- | --- | --- |
| `to_alacritty()` | Alacritty TOML | `~/.config/alacritty/colors.toml` (import it) |
| `to_kitty()` | kitty settings | `~/.config/kitty/colors.conf` (`include colors.conf`) |
| `to_foot()` | foot `[colors]` | `~/.config/foot/colors.ini` (`include=`) |
| `to_wezterm()` | WezTerm color scheme | `~/.config/wezterm/colors/matiz.toml` |
| `to_ghostty()` | Ghostty theme | `~/.config/ghostty/themes/matiz` |
| `to_xresources()` | X resources | `~/.Xresources` (`xrdb -merge`) |
| `to_json()` | pywal-style `colors.json` | `~/.cache/wal/colors.json` |
| `to_css()` | CSS custom properties (`--matiz-color1`…) | a stylesheet |
| `to_ansi_preview()` | Truecolor blocks to print in a terminal | stdout |
| `render(template)` | Any text with pywal placeholders | anything |
| `Base16::to_yaml(name)` | tinted-theming YAML | Base16 builders |

Templates use pywal's placeholders, so pywal templates work unchanged:

```rust
use matiz::Scheme;

fn example(scheme: &Scheme) {
    let rofi = scheme.render(
        "* {{ background: {background}; foreground: {foreground}; accent: {color4}; }}",
    );
    let hypr = scheme.render("col.active_border = rgb({color4.strip})");
}
```

See [Templates](#templates) for every placeholder.

### Using it in an application

Apply the colors directly instead of writing a file. For example, the 16 colors as `(r, g, b)` floats for a GTK/VTE terminal, a GUI theme or a shader:

```rust
use matiz::Scheme;

fn example(scheme: &Scheme) {
    let to_f32 = |c: matiz::Rgb| [c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0];

    let palette16: Vec<[f32; 3]> = scheme.colors.iter().copied().map(to_f32).collect();
    let background = to_f32(scheme.background);
    let foreground = to_f32(scheme.foreground);
}
```

Follow the system light/dark preference by building both schemes once and switching:

```rust
use matiz::{Palette, Scheme, SchemeOptions};

fn example(palette: &Palette) {
    let (dark, light) = (
        Scheme::terminal16(palette, &SchemeOptions::default()),
        Scheme::terminal16(palette, &SchemeOptions::light()),
    );
    let prefers_dark = true; // from your toolkit's settings
    let active = if prefers_dark { &dark } else { &light };
}
```

Extraction is fast (the image is reduced to 512 px first), but run it off the UI thread for large wallpapers, and cache the result by file path and modification time if you regenerate on every start.

### Color utilities

The color types are public and handy on their own:

```rust
use matiz::{Oklch, Rgb};

let bg = Rgb::from_hex("#101418").unwrap();
let text = Rgb::new(220, 225, 230);
assert!(text.contrast(bg) >= 7.0);        // WCAG contrast ratio, 1..=21
println!("{}", text.to_hex());            // "#dce1e6"

let lch = text.to_oklch();                // lightness, chroma, hue
let teal = Oklch::new(0.75, 0.30, 190.0).to_rgb(); // gamut-mapped to sRGB
```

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
