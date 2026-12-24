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
- Release workflow: CLI binaries for Linux x86_64 and aarch64 and Windows x64, checksums, and crates.io publishing when `CARGO_REGISTRY_TOKEN` is set.

## [0.1.0]

### Added

- Palette extraction with deterministic k-means++ in Oklab, merging near-duplicate colors.
- 16-color terminal schemes, dark and light, with recognisable ANSI hues and guaranteed WCAG contrast.
- Exports: pywal JSON, Alacritty, kitty, foot, CSS variables and a truecolor preview.
- `matiz` CLI (feature `cli`) and the `swatch` example that renders a preview PNG.
