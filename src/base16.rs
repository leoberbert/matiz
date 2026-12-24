//! Base16 schemes (<https://github.com/tinted-theming/home>).

use crate::color::{Oklch, Rgb};
use crate::extract::Palette;
use crate::scheme::{hue_lift, Mode, Plan, SchemeOptions};

/// A Base16 scheme: `base00`–`base07` are the background-to-foreground ramp,
/// `base08`–`base0F` are the accents.
#[derive(Debug, Clone, PartialEq)]
pub struct Base16 {
    pub mode: Mode,
    /// `base00` … `base0F`.
    pub colors: [Rgb; 16],
}

/// Base16 accent hues in Oklch: red, orange, yellow, green, cyan, blue, magenta, brown.
const HUES: [f32; 8] = [25.0, 55.0, 95.0, 145.0, 200.0, 260.0, 330.0, 50.0];

impl Base16 {
    /// Builds a Base16 scheme with the same rules as [`crate::Scheme::terminal16`]:
    /// tinted background, recognisable accent hues and guaranteed contrast.
    pub fn from_palette(palette: &Palette, opts: &SchemeOptions) -> Base16 {
        let plan = Plan::new(palette, opts);
        let (bg, dom, dark) = (plan.bg, plan.dom, plan.dark);
        let mut c = [Rgb::new(0, 0, 0); 16];

        // Ramp: base00 background … base07 brightest (dark) or darkest (light).
        let dir = if dark { 1.0 } else { -1.0 };
        c[0] = plan.bg_rgb;
        c[1] = Oklch::new(bg.l + dir * 0.05, bg.c, bg.h).to_rgb();
        c[2] = Oklch::new(bg.l + dir * 0.11, bg.c, bg.h).to_rgb();
        c[3] = plan.text(
            if dark { 0.55 } else { 0.60 },
            bg.c,
            bg.h,
            opts.min_contrast_dim,
        );
        c[4] = plan.text(
            if dark { 0.72 } else { 0.45 },
            0.012,
            dom.h,
            opts.min_contrast,
        );
        c[5] = plan.text(
            if dark { 0.88 } else { 0.30 },
            0.012,
            dom.h,
            opts.min_contrast.max(7.0),
        );
        c[6] = plan.text(
            if dark { 0.94 } else { 0.22 },
            0.008,
            dom.h,
            opts.min_contrast,
        );
        c[7] = plan.text(
            if dark { 0.98 } else { 0.15 },
            0.005,
            dom.h,
            opts.min_contrast,
        );

        let l = if dark { 0.72 } else { 0.50 };
        // Brown (base0F) sits between red and orange; keep it out of the
        // separation rules so it does not pin its neighbours.
        let mut accents = plan.accents(&HUES[..7]);
        accents.extend(plan.accents(&HUES[7..]));
        for (i, a) in accents.into_iter().enumerate() {
            // base0F (brown / deprecated) stays muted.
            let chroma = if i == 7 { (a.c * 0.5).min(0.07) } else { a.c };
            let light = if i == 7 {
                l - 0.08 * dir
            } else {
                l + hue_lift(a.h, dark)
            };
            c[8 + i] = plan.text(light, chroma, a.h, opts.min_contrast);
        }

        Base16 {
            mode: opts.mode,
            colors: c,
        }
    }

    /// tinted-theming YAML (`scheme-system: base16`).
    pub fn to_yaml(&self, name: &str) -> String {
        let variant = if self.mode == Mode::Dark {
            "dark"
        } else {
            "light"
        };
        let mut s = format!(
            "system: \"base16\"\nname: \"{}\"\nauthor: \"matiz\"\nvariant: \"{variant}\"\npalette:\n",
            name.replace('"', "'")
        );
        for (i, c) in self.colors.iter().enumerate() {
            s.push_str(&format!("  base{i:02X}: \"{c}\"\n"));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::{extract, ExtractOptions};

    fn palettes() -> Vec<Palette> {
        let mk = |v: &[([u8; 3], usize)]| {
            let px: Vec<[u8; 3]> = v
                .iter()
                .flat_map(|&(c, n)| std::iter::repeat(c).take(n))
                .collect();
            extract(&px, &ExtractOptions::default())
        };
        vec![
            mk(&[([10, 20, 50], 6000), ([250, 110, 20], 4000)]),
            mk(&[([235, 230, 215], 9000), ([40, 120, 60], 1000)]),
            Palette { swatches: vec![] },
        ]
    }

    #[test]
    fn accents_and_text_are_readable_on_base00() {
        for mode in [Mode::Dark, Mode::Light] {
            let o = SchemeOptions {
                mode,
                ..Default::default()
            };
            for p in palettes() {
                let b = Base16::from_palette(&p, &o);
                let bg = b.colors[0];
                assert!(b.colors[5].contrast(bg) >= 7.0, "base05 in {mode:?}");
                assert!(b.colors[3].contrast(bg) >= o.min_contrast_dim);
                for (i, color) in b.colors.iter().enumerate().skip(8) {
                    let c = color.contrast(bg);
                    assert!(c >= o.min_contrast, "base{i:02X} {c} in {mode:?}");
                }
            }
        }
    }

    #[test]
    fn ramp_moves_away_from_the_background() {
        for mode in [Mode::Dark, Mode::Light] {
            let o = SchemeOptions {
                mode,
                ..Default::default()
            };
            let b = Base16::from_palette(&palettes()[0], &o);
            let l: Vec<f32> = b.colors[..8].iter().map(|c| c.to_oklch().l).collect();
            let ok = if mode == Mode::Dark {
                l.windows(2).all(|w| w[1] > w[0])
            } else {
                l.windows(2).all(|w| w[1] < w[0])
            };
            assert!(ok, "{mode:?} ramp not monotonic: {l:?}");
        }
    }

    #[test]
    fn orange_and_yellow_stay_distinct_on_beige() {
        let px: Vec<[u8; 3]> = std::iter::repeat([214, 196, 160])
            .take(6000)
            .chain(std::iter::repeat([175, 135, 75]).take(4000))
            .collect();
        let p = extract(&px, &ExtractOptions::default());
        let o = SchemeOptions {
            hue_pull: 1.0,
            max_hue_shift: 45.0,
            ..Default::default()
        };
        let b = Base16::from_palette(&p, &o);
        let (orange, yellow) = (b.colors[9].to_oklch(), b.colors[10].to_oklch());
        let d = crate::color::hue_distance(orange.h, yellow.h);
        assert!(
            d >= 18.0,
            "orange {orange:?} and yellow {yellow:?} only {d:.1}° apart"
        );
    }

    #[test]
    fn yaml_lists_sixteen_entries() {
        let y = Base16::from_palette(&palettes()[0], &SchemeOptions::default()).to_yaml("wall");
        assert!(y.contains("system: \"base16\""));
        assert_eq!(y.matches("  base0").count(), 16);
        assert!(y.contains("base0A: \"#") && y.contains("base0F: \"#"));
    }
}
