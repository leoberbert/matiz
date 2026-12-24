# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [0.2.0] - unreleased

### Added

- Base16 schemes: `Base16::from_palette` and tinted-theming YAML with `to_yaml`.
- pywal-compatible templates: `Scheme::render` fills `{color1}`, `{color1.strip}`, `{color1.rgb}`, `{background.xrgba}` and friends, so existing pywal templates work.
- Exports for WezTerm (`to_wezterm`), Ghostty (`to_ghostty`) and X resources (`to_xresources`).
- CLI: `--template <file>`, `--pull <0-1>` and the `wezterm`, `ghostty`, `xresources` and `base16` formats.
- `SchemeOptions::min_hue_separation` (default 30°): accents never lean so far towards the same wallpaper color that they become hard to tell apart.
- `matiz::image`: re-export of the `image` crate, so callers decode with a matching version.
- Library guide in the README (extraction from files, decoded images or raw pixels; reading palettes; schemes, Base16 and exports; using the colors inside an application), compiled and run as doctests.
- Regression tests on six public domain images, with snapshots and checks for contrast and distinct accents.
- Release workflow: CLI binaries for Linux x86_64 and aarch64 and Windows x64, checksums, and crates.io publishing when `CARGO_REGISTRY_TOKEN` is set.

### Changed

- Accents get a per-hue lightness offset (yellow lighter, red darker), so red, orange and yellow stay distinct on low-chroma wallpapers. Generated colors differ slightly from 0.1.

## [0.1.0]

### Added

- Palette extraction with deterministic k-means++ in Oklab, merging near-duplicate colors.
- 16-color terminal schemes, dark and light, with recognisable ANSI hues and guaranteed WCAG contrast.
- Exports: pywal JSON, Alacritty, kitty, foot, CSS variables and a truecolor preview.
- `matiz` CLI (feature `cli`) and the `swatch` example that renders a preview PNG.
