//! # matiz
//!
//! Extract color palettes from wallpapers and images, and turn them into
//! readable terminal and UI color schemes.
//!
//! - Palette extraction with k-means in the perceptual **Oklab** space.
//! - 16-color ANSI schemes (dark or light) that keep red looking red while
//!   borrowing the wallpaper's hues.
//! - Guaranteed WCAG contrast for text colors.
//! - Base16 schemes (tinted-theming YAML).
//! - Export to pywal JSON, Alacritty, kitty, foot, WezTerm, Ghostty, X resources
//!   and CSS variables, or any pywal-style template with [`Scheme::render`].
//!
//! ```
//! use matiz::{extract, ExtractOptions, Scheme, SchemeOptions};
//!
//! // Pixels from any source: here, a tiny two-color "image".
//! let mut pixels = vec![[18, 32, 64]; 700];
//! pixels.extend(vec![[240, 140, 40]; 300]);
//!
//! let palette = extract(&pixels, &ExtractOptions::default());
//! assert_eq!(palette.len(), 2);
//!
//! let scheme = Scheme::terminal16(&palette, &SchemeOptions::default());
//! assert!(scheme.colors[1].contrast(scheme.background) >= 4.5);
//! println!("{}", scheme.to_alacritty());
//! ```
//!
//! With the default `image` feature, [`extract_from_path`] reads PNG, JPEG
//! and WebP files directly.

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

mod base16;
pub mod color;
mod export;
pub mod extract;
pub mod scheme;
mod template;

pub use base16::Base16;
pub use color::{Oklab, Oklch, Rgb};
pub use extract::{extract, ExtractOptions, Palette, Swatch};
#[cfg(feature = "image")]
pub use extract::{extract_from_image, extract_from_path};
pub use scheme::{Mode, Scheme, SchemeOptions};

/// The `image` crate used by [`extract_from_image`], re-exported so callers
/// can decode images with a matching version.
#[cfg(feature = "image")]
pub use image;

// Compile and run the README examples as doctests.
#[cfg(all(doctest, feature = "image"))]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
