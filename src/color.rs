//! Color types and conversions between sRGB, Oklab and Oklch.
//!
//! Oklab formulas from Björn Ottosson, <https://bottosson.github.io/posts/oklab/>.

use std::fmt;

/// An 8-bit sRGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses `#rrggbb` or `rrggbb`.
    pub fn from_hex(s: &str) -> Option<Self> {
        let s = s.strip_prefix('#').unwrap_or(s);
        if s.len() != 6 || !s.is_ascii() {
            return None;
        }
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
        Some(Self::new(p(0)?, p(2)?, p(4)?))
    }

    /// Lowercase `#rrggbb`.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn to_oklab(self) -> Oklab {
        let lin = [
            srgb_to_linear(self.r),
            srgb_to_linear(self.g),
            srgb_to_linear(self.b),
        ];
        Oklab::from_linear_srgb(lin)
    }

    pub fn to_oklch(self) -> Oklch {
        self.to_oklab().to_oklch()
    }

    /// WCAG 2.x relative luminance, in `0.0..=1.0`.
    pub fn luminance(self) -> f32 {
        0.2126 * srgb_to_linear(self.r)
            + 0.7152 * srgb_to_linear(self.g)
            + 0.0722 * srgb_to_linear(self.b)
    }

    /// WCAG 2.x contrast ratio between two colors, in `1.0..=21.0`.
    pub fn contrast(self, other: Rgb) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// A color in the Oklab perceptual color space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

impl Oklab {
    pub fn from_linear_srgb([r, g, b]: [f32; 3]) -> Self {
        let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
        let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
        let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
        let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
        Self {
            l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        }
    }

    /// Linear sRGB, not clamped: values outside `0.0..=1.0` are out of gamut.
    pub fn to_linear_srgb(self) -> [f32; 3] {
        let l = self.l + 0.396_337_78 * self.a + 0.215_803_76 * self.b;
        let m = self.l - 0.105_561_346 * self.a - 0.063_854_17 * self.b;
        let s = self.l - 0.089_484_18 * self.a - 1.291_485_5 * self.b;
        let (l, m, s) = (l * l * l, m * m * m, s * s * s);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }

    pub fn to_oklch(self) -> Oklch {
        let c = (self.a * self.a + self.b * self.b).sqrt();
        let h = self.b.atan2(self.a).to_degrees().rem_euclid(360.0);
        Oklch { l: self.l, c, h }
    }

    /// Converts to sRGB, clamping out-of-gamut channels.
    pub fn to_rgb(self) -> Rgb {
        let [r, g, b] = self.to_linear_srgb();
        Rgb::new(linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b))
    }

    /// Squared Euclidean distance (a perceptual ΔE²).
    pub fn distance2(self, o: Oklab) -> f32 {
        let (dl, da, db) = (self.l - o.l, self.a - o.a, self.b - o.b);
        dl * dl + da * da + db * db
    }
}

/// A color in Oklch: lightness `l` (0..1), chroma `c` (≥ 0) and hue `h` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}

impl Oklch {
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        Self { l, c, h }
    }

    pub fn to_oklab(self) -> Oklab {
        let h = self.h.to_radians();
        Oklab {
            l: self.l,
            a: self.c * h.cos(),
            b: self.c * h.sin(),
        }
    }

    pub fn in_gamut(self) -> bool {
        const EPS: f32 = 1e-4;
        self.to_oklab()
            .to_linear_srgb()
            .iter()
            .all(|v| (-EPS..=1.0 + EPS).contains(v))
    }

    /// Reduces chroma (keeping lightness and hue) until the color fits in sRGB.
    pub fn clip_to_gamut(self) -> Oklch {
        let l = self.l.clamp(0.0, 1.0);
        let base = Oklch { l, ..self };
        if base.in_gamut() {
            return base;
        }
        let (mut lo, mut hi) = (0.0, self.c);
        for _ in 0..20 {
            let mid = (lo + hi) / 2.0;
            if (Oklch { c: mid, ..base }).in_gamut() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Oklch { c: lo, ..base }
    }

    /// Gamut-mapped sRGB.
    pub fn to_rgb(self) -> Rgb {
        self.clip_to_gamut().to_oklab().to_rgb()
    }
}

/// Smallest absolute difference between two hues, in degrees (0..=180).
pub fn hue_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// Moves hue `from` towards `to` by `t` (0..1), along the shortest arc.
pub fn hue_lerp(from: f32, to: f32, t: f32) -> f32 {
    let mut d = (to - from).rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    (from + d * t).rem_euclid(360.0)
}

fn srgb_to_linear(v: u8) -> f32 {
    let v = f32::from(v) / 255.0;
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let c = Rgb::from_hex("#1a2B3c").unwrap();
        assert_eq!(c, Rgb::new(0x1a, 0x2b, 0x3c));
        assert_eq!(c.to_hex(), "#1a2b3c");
        assert!(Rgb::from_hex("#12345").is_none());
        assert!(Rgb::from_hex("zzzzzz").is_none());
    }

    #[test]
    fn oklab_round_trip_is_lossless_for_8bit() {
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(15) {
                for b in (0..=255).step_by(15) {
                    let c = Rgb::new(r, g, b);
                    assert_eq!(c.to_oklab().to_rgb(), c);
                }
            }
        }
    }

    #[test]
    fn oklab_reference_values() {
        let w = Rgb::new(255, 255, 255).to_oklab();
        assert!((w.l - 1.0).abs() < 1e-3 && w.a.abs() < 1e-3 && w.b.abs() < 1e-3);
        let k = Rgb::new(0, 0, 0).to_oklab();
        assert!(k.l.abs() < 1e-6);
        // sRGB red is about L=0.628, C=0.258, h=29.2° in Oklch.
        let red = Rgb::new(255, 0, 0).to_oklch();
        assert!((red.l - 0.628).abs() < 2e-3);
        assert!((red.c - 0.258).abs() < 2e-3);
        assert!((red.h - 29.2).abs() < 0.5);
    }

    #[test]
    fn contrast_matches_wcag() {
        let black = Rgb::new(0, 0, 0);
        let white = Rgb::new(255, 255, 255);
        assert!((black.contrast(white) - 21.0).abs() < 1e-3);
        assert!((white.contrast(white) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn gamut_clip_keeps_lightness_and_hue() {
        let wild = Oklch::new(0.7, 0.4, 145.0);
        assert!(!wild.in_gamut());
        let clipped = wild.clip_to_gamut();
        assert!(clipped.in_gamut());
        assert!((clipped.l - 0.7).abs() < 1e-6);
        assert!((clipped.h - 145.0).abs() < 1e-6);
        assert!(clipped.c < 0.4 && clipped.c > 0.05);
    }

    #[test]
    fn hue_helpers_take_the_short_way() {
        assert!((hue_distance(350.0, 10.0) - 20.0).abs() < 1e-4);
        assert!((hue_lerp(350.0, 10.0, 0.5) - 0.0).abs() < 1e-3);
        assert!((hue_lerp(10.0, 350.0, 0.5) - 0.0).abs() < 1e-3);
    }
}
