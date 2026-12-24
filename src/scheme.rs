//! Turning a palette into a 16-color terminal scheme with readable contrast.

use crate::color::{hue_distance, Oklch, Rgb};
use crate::extract::Palette;

/// Dark or light scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Dark,
    Light,
}

/// Options for [`Scheme::terminal16`].
#[derive(Debug, Clone)]
pub struct SchemeOptions {
    pub mode: Mode,
    /// Minimum WCAG contrast of the accent colors and the foreground against
    /// the background. Default: 4.5 (WCAG AA for normal text).
    pub min_contrast: f32,
    /// Minimum contrast of color 8 ("bright black", usually comments). Default: 3.0.
    pub min_contrast_dim: f32,
    /// How far (0..1) each accent hue moves towards the closest wallpaper hue.
    /// 0 keeps standard ANSI hues; 1 copies the wallpaper. Default: 0.5.
    pub hue_pull: f32,
    /// Maximum hue shift away from the standard ANSI hue, in degrees, so red
    /// still looks red. Default: 25.
    pub max_hue_shift: f32,
    /// Minimum hue distance kept between neighbouring accents, in degrees, so
    /// that two accents never collapse onto the same wallpaper color (for
    /// example orange and yellow on a beige wallpaper). Default: 30.
    pub min_hue_separation: f32,
    /// Accent chroma range in Oklch. Default: 0.08..=0.19.
    pub min_chroma: f32,
    pub max_chroma: f32,
}

impl Default for SchemeOptions {
    fn default() -> Self {
        Self {
            mode: Mode::Dark,
            min_contrast: 4.5,
            min_contrast_dim: 3.0,
            hue_pull: 0.5,
            max_hue_shift: 25.0,
            min_hue_separation: 30.0,
            min_chroma: 0.08,
            max_chroma: 0.19,
        }
    }
}

impl SchemeOptions {
    pub fn light() -> Self {
        Self {
            mode: Mode::Light,
            ..Self::default()
        }
    }
}

/// A terminal color scheme: special colors plus the 16 ANSI colors.
#[derive(Debug, Clone, PartialEq)]
pub struct Scheme {
    pub mode: Mode,
    pub background: Rgb,
    pub foreground: Rgb,
    pub cursor: Rgb,
    pub selection_background: Rgb,
    pub selection_foreground: Rgb,
    /// ANSI colors 0–15: black, red, green, yellow, blue, magenta, cyan,
    /// white, then the bright variants in the same order.
    pub colors: [Rgb; 16],
}

/// Standard Oklch hues of ANSI red, green, yellow, blue, magenta and cyan.
pub(crate) const ACCENT_HUES: [f32; 6] = [25.0, 145.0, 95.0, 260.0, 330.0, 200.0];

/// Below this chroma a swatch counts as grey and does not steer hues.
const GREY_CHROMA: f32 = 0.04;

impl Scheme {
    /// Builds a 16-color scheme from a palette.
    ///
    /// The background and foreground take the hue of the dominant color; the
    /// six accents keep recognisable ANSI hues pulled towards the wallpaper,
    /// and every text color is adjusted until it meets the requested contrast.
    pub fn terminal16(palette: &Palette, opts: &SchemeOptions) -> Scheme {
        let dark = opts.mode == Mode::Dark;
        let plan = Plan::new(palette, opts);
        let (dom, bg, bg_rgb) = (plan.dom, plan.bg, plan.bg_rgb);
        let text = |l: f32, c: f32, h: f32, min: f32| plan.text(l, c, h, min);

        let fg = text(
            if dark { 0.92 } else { 0.25 },
            0.015,
            dom.h,
            opts.min_contrast.max(7.0),
        );

        let accents = plan.accents(&ACCENT_HUES);
        let accents = [
            accents[0], accents[1], accents[2], accents[3], accents[4], accents[5],
        ];

        let (normal_l, bright_l) = if dark { (0.72, 0.82) } else { (0.50, 0.42) };
        let mut colors = [Rgb::new(0, 0, 0); 16];
        for (i, a) in accents.iter().enumerate() {
            let lift = hue_lift(a.h, dark);
            colors[1 + i] = text(normal_l + lift, a.c, a.h, opts.min_contrast);
            colors[9 + i] = text(
                bright_l + lift,
                (a.c * 1.1).min(opts.max_chroma),
                a.h,
                opts.min_contrast,
            );
        }

        if dark {
            colors[0] = Oklch::new(bg.l + 0.10, bg.c, bg.h).to_rgb();
            colors[8] = text(0.55, bg.c, bg.h, opts.min_contrast_dim);
            colors[7] = text(0.82, 0.01, dom.h, opts.min_contrast);
            colors[15] = text(0.97, 0.005, dom.h, opts.min_contrast);
        } else {
            colors[0] = text(0.30, bg.c, bg.h, opts.min_contrast);
            colors[8] = text(0.55, bg.c, bg.h, opts.min_contrast_dim);
            // White on a light background cannot be readable; keep the
            // conventional light greys so programs that draw white boxes work.
            colors[7] = Oklch::new(0.86, 0.01, dom.h).to_rgb();
            colors[15] = Oklch::new(0.93, 0.005, dom.h).to_rgb();
        }

        let sel_accent = accents[3]; // blue-ish, tinted by the wallpaper
        let selection_background = if dark {
            Oklch::new(bg.l + 0.14, sel_accent.c * 0.5, sel_accent.h)
        } else {
            Oklch::new(bg.l - 0.12, sel_accent.c * 0.4, sel_accent.h)
        }
        .to_rgb();

        Scheme {
            mode: opts.mode,
            background: bg_rgb,
            foreground: fg,
            cursor: fg,
            selection_background,
            selection_foreground: fg,
            colors,
        }
    }
}

/// Shared decisions for every scheme built from one palette.
pub(crate) struct Plan<'o> {
    pub(crate) opts: &'o SchemeOptions,
    pub(crate) dark: bool,
    pub(crate) dom: Oklch,
    pub(crate) bg: Oklch,
    pub(crate) bg_rgb: Rgb,
    colorful: Vec<Oklch>,
    mean_c: f32,
}

impl<'o> Plan<'o> {
    pub(crate) fn new(palette: &Palette, opts: &'o SchemeOptions) -> Self {
        let dark = opts.mode == Mode::Dark;
        let dom = palette
            .dominant()
            .map(|s| s.oklab.to_oklch())
            .unwrap_or(Oklch::new(0.5, 0.0, 250.0));
        let bg = if dark {
            Oklch::new(0.18, (dom.c * 0.5).min(0.035), dom.h)
        } else {
            Oklch::new(0.97, (dom.c * 0.3).min(0.02), dom.h)
        }
        .clip_to_gamut();
        // Colorful swatches steer the accents; calm wallpapers give calmer accents.
        let colorful: Vec<Oklch> = palette
            .iter()
            .map(|s| s.oklab.to_oklch())
            .filter(|c| c.c >= GREY_CHROMA)
            .collect();
        let mean_c = if colorful.is_empty() {
            opts.min_chroma
        } else {
            colorful.iter().map(|c| c.c).sum::<f32>() / colorful.len() as f32
        };
        Self {
            opts,
            dark,
            dom,
            bg,
            bg_rgb: bg.to_rgb(),
            colorful,
            mean_c,
        }
    }

    /// Hue and chroma (lightness 0) of one accent per target hue (degrees).
    ///
    /// Each accent leans towards the closest colorful swatch, but never by
    /// more than `max_hue_shift`, and never so far towards another target
    /// that the two end up closer than `min_hue_separation`.
    pub(crate) fn accents(&self, targets: &[f32]) -> Vec<Oklch> {
        let o = self.opts;
        targets
            .iter()
            .map(|&target| {
                let near = self
                    .colorful
                    .iter()
                    .filter(|c| hue_distance(c.h, target) <= 45.0)
                    .min_by(|a, b| hue_distance(a.h, target).total_cmp(&hue_distance(b.h, target)));
                let (h, c) = match near {
                    Some(n) => {
                        let want = signed_hue_delta(target, n.h) * o.hue_pull.clamp(0.0, 1.0);
                        // Room before getting too close to a neighbouring target,
                        // which may itself move half the gap towards us.
                        let room = |dir: f32| {
                            targets
                                .iter()
                                .filter(|&&t| t != target)
                                .filter(|&&t| signed_hue_delta(target, t).signum() == dir)
                                .map(|&t| {
                                    ((hue_distance(target, t) - o.min_hue_separation) / 2.0)
                                        .max(0.0)
                                })
                                .fold(o.max_hue_shift, f32::min)
                        };
                        let shift = want.clamp(-room(-1.0), room(1.0));
                        ((target + shift).rem_euclid(360.0), n.c)
                    }
                    None => (target, self.mean_c * 1.2),
                };
                Oklch::new(0.0, c.clamp(o.min_chroma, o.max_chroma), h)
            })
            .collect()
    }

    /// A color with at least `min` contrast against the background.
    pub(crate) fn text(&self, l: f32, c: f32, h: f32, min: f32) -> Rgb {
        readable(Oklch::new(l, c, h), self.bg_rgb, min, self.dark)
    }
}

/// Per-hue lightness offset that keeps neighbouring accents apart.
///
/// Red, orange and yellow sit only 30–40° apart; at the same lightness and a
/// modest chroma they blur together. Real themes separate them by lightness
/// too (yellow lightest, red darkest on dark backgrounds), and so does this.
pub(crate) fn hue_lift(h: f32, dark: bool) -> f32 {
    let bump = |center: f32, width: f32| (1.0 - hue_distance(h, center) / width).max(0.0);
    if dark {
        0.08 * bump(100.0, 35.0) + 0.02 * bump(60.0, 20.0) - 0.04 * bump(25.0, 20.0)
    } else {
        -0.05 * bump(100.0, 30.0) + 0.04 * bump(60.0, 20.0) - 0.03 * bump(25.0, 20.0)
    }
}

/// Signed shortest hue difference `to - from`, in `-180.0..=180.0` degrees.
fn signed_hue_delta(from: f32, to: f32) -> f32 {
    let d = (to - from).rem_euclid(360.0);
    if d > 180.0 {
        d - 360.0
    } else {
        d
    }
}

/// Adjusts lightness (away from the background) until `contrast >= min`.
fn readable(start: Oklch, bg: Rgb, min: f32, dark: bool) -> Rgb {
    let step = if dark { 0.01 } else { -0.01 };
    let mut c = start;
    for _ in 0..100 {
        let rgb = c.to_rgb();
        if rgb.contrast(bg) >= min {
            return rgb;
        }
        c.l = (c.l + step).clamp(0.0, 1.0);
    }
    // Unreachable for sane inputs: pure white/black always contrasts enough.
    if dark {
        Rgb::new(255, 255, 255)
    } else {
        Rgb::new(0, 0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::{extract, ExtractOptions};

    fn palette_of(colors: &[([u8; 3], usize)]) -> Palette {
        let px: Vec<[u8; 3]> = colors
            .iter()
            .flat_map(|&(c, n)| std::iter::repeat(c).take(n))
            .collect();
        extract(&px, &ExtractOptions::default())
    }

    fn sample_palettes() -> Vec<Palette> {
        vec![
            palette_of(&[
                ([12, 24, 60], 6000),
                ([240, 120, 30], 2000),
                ([90, 200, 210], 2000),
            ]),
            palette_of(&[([230, 225, 210], 8000), ([60, 120, 40], 2000)]),
            palette_of(&[([128, 128, 128], 10_000)]),
            palette_of(&[([255, 0, 255], 5000), ([0, 255, 0], 5000)]),
            palette_of(&[([5, 5, 5], 9000), ([250, 250, 250], 1000)]),
            Palette { swatches: vec![] },
        ]
    }

    #[test]
    fn dark_schemes_meet_contrast() {
        let o = SchemeOptions::default();
        for p in sample_palettes() {
            let s = Scheme::terminal16(&p, &o);
            assert!(s.foreground.contrast(s.background) >= 7.0);
            for i in (1..=7).chain(9..=15) {
                let c = s.colors[i].contrast(s.background);
                assert!(c >= o.min_contrast, "color {i} contrast {c} in {p:?}");
            }
            assert!(s.colors[8].contrast(s.background) >= o.min_contrast_dim);
            assert!(s.background.luminance() < 0.05, "dark background");
        }
    }

    #[test]
    fn light_schemes_meet_contrast() {
        let o = SchemeOptions::light();
        for p in sample_palettes() {
            let s = Scheme::terminal16(&p, &o);
            assert!(s.foreground.contrast(s.background) >= 7.0);
            for i in (0..=6).chain(9..=14) {
                let c = s.colors[i].contrast(s.background);
                assert!(c >= o.min_contrast, "color {i} contrast {c} in {p:?}");
            }
            assert!(s.colors[8].contrast(s.background) >= o.min_contrast_dim);
            assert!(s.background.luminance() > 0.8, "light background");
        }
    }

    #[test]
    fn accents_keep_recognisable_hues() {
        // A strongly orange wallpaper must not turn red, yellow and green into orange.
        let p = palette_of(&[([30, 20, 10], 5000), ([255, 140, 0], 5000)]);
        let o = SchemeOptions::default();
        let s = Scheme::terminal16(&p, &o);
        for (i, &target) in ACCENT_HUES.iter().enumerate() {
            let h = s.colors[1 + i].to_oklch().h;
            assert!(
                hue_distance(h, target) <= o.max_hue_shift + 3.0,
                "slot {} hue {h} drifted from {target}",
                1 + i
            );
        }
    }

    #[test]
    fn wallpaper_hue_steers_the_matching_accent() {
        let p = palette_of(&[([20, 20, 30], 7000), ([40, 110, 255], 3000)]);
        let pulled = Scheme::terminal16(&p, &SchemeOptions::default());
        let fixed = Scheme::terminal16(
            &p,
            &SchemeOptions {
                hue_pull: 0.0,
                ..Default::default()
            },
        );
        let wall_h = Rgb::new(40, 110, 255).to_oklch().h;
        let d_pulled = hue_distance(pulled.colors[4].to_oklch().h, wall_h);
        let d_fixed = hue_distance(fixed.colors[4].to_oklch().h, wall_h);
        assert!(
            d_pulled < d_fixed,
            "blue should move towards the wallpaper blue"
        );
    }

    #[test]
    fn accents_stay_apart_on_a_one_hue_wallpaper() {
        // Beige and ochre only: every warm accent wants the same hue.
        let p = palette_of(&[
            ([214, 196, 160], 6000),
            ([170, 130, 70], 3000),
            ([90, 70, 40], 1000),
        ]);
        let o = SchemeOptions {
            hue_pull: 1.0,
            max_hue_shift: 45.0,
            ..Default::default()
        };
        let s = Scheme::terminal16(&p, &o);
        let hues: Vec<f32> = (1..=6).map(|i| s.colors[i].to_oklch().h).collect();
        for i in 0..6 {
            for j in i + 1..6 {
                let d = hue_distance(hues[i], hues[j]);
                assert!(
                    d >= o.min_hue_separation - 2.0,
                    "accents {} and {} are {d:.1}° apart",
                    i + 1,
                    j + 1
                );
            }
        }
    }

    #[test]
    fn background_takes_the_dominant_hue() {
        let p = palette_of(&[([20, 60, 30], 9000), ([200, 50, 50], 1000)]);
        let s = Scheme::terminal16(&p, &SchemeOptions::default());
        let bg_h = s.background.to_oklch().h;
        let dom_h = Rgb::new(20, 60, 30).to_oklch().h;
        assert!(hue_distance(bg_h, dom_h) < 15.0, "bg hue {bg_h} vs {dom_h}");
    }
}
