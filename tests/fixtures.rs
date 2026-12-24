//! Regression tests on real images (public domain, see `fixtures/SOURCES.md`).
//!
//! Each fixture has a snapshot in `tests/snapshots/`. To accept intended
//! changes, run `MATIZ_BLESS=1 cargo test --test fixtures` and review the diff.

#![cfg(feature = "image")]

use std::path::{Path, PathBuf};

use matiz::{extract_from_path, Base16, ExtractOptions, Mode, Rgb, Scheme, SchemeOptions};

const FIXTURES: [&str; 6] = [
    "great-wave",
    "starry-night",
    "impression-sunrise",
    "blue-marble",
    "pillars",
    "pearl-earring",
];

/// Smallest Oklab distance allowed between two accents of one scheme.
const MIN_DE: f32 = 0.045;

fn dir(sub: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(sub)
}

fn modes() -> [SchemeOptions; 2] {
    [SchemeOptions::default(), SchemeOptions::light()]
}

fn delta_e(a: Rgb, b: Rgb) -> f32 {
    a.to_oklab().distance2(b.to_oklab()).sqrt()
}

/// Everything a snapshot records for one image.
fn describe(name: &str) -> String {
    let path = dir("fixtures").join(format!("{name}.jpg"));
    let palette = extract_from_path(&path, &ExtractOptions::default()).unwrap();
    let mut out = String::from("palette:\n");
    for s in palette.iter() {
        out.push_str(&format!("  {} {:.3}\n", s.rgb, s.weight));
    }
    for o in modes() {
        let m = if o.mode == Mode::Dark {
            "dark"
        } else {
            "light"
        };
        let t = Scheme::terminal16(&palette, &o);
        out.push_str(&format!(
            "terminal16 {m}: bg {} fg {}\n ",
            t.background, t.foreground
        ));
        for c in t.colors {
            out.push_str(&format!(" {c}"));
        }
        out.push('\n');
        let b = Base16::from_palette(&palette, &o);
        out.push_str(&format!("base16 {m}:\n "));
        for c in b.colors {
            out.push_str(&format!(" {c}"));
        }
        out.push('\n');
    }
    out
}

/// Hex colors may differ by a rounding step between platforms (`cbrt`,
/// `powf`), so snapshots compare each channel with a small tolerance.
fn same_within(a: &str, b: &str, tol: i32) -> bool {
    let ta: Vec<&str> = a.split_whitespace().collect();
    let tb: Vec<&str> = b.split_whitespace().collect();
    ta.len() == tb.len()
        && ta.iter().zip(&tb).all(|(x, y)| {
            if x == y {
                return true;
            }
            match (Rgb::from_hex(x), Rgb::from_hex(y)) {
                (Some(p), Some(q)) if x.starts_with('#') => {
                    (i32::from(p.r) - i32::from(q.r)).abs() <= tol
                        && (i32::from(p.g) - i32::from(q.g)).abs() <= tol
                        && (i32::from(p.b) - i32::from(q.b)).abs() <= tol
                }
                _ => match (x.parse::<f32>(), y.parse::<f32>()) {
                    (Ok(p), Ok(q)) => (p - q).abs() <= 0.002,
                    _ => false,
                },
            }
        })
}

#[test]
fn snapshots_match() {
    let bless = std::env::var_os("MATIZ_BLESS").is_some();
    let mut failed = Vec::new();
    for name in FIXTURES {
        let got = describe(name);
        let snap = dir("snapshots").join(format!("{name}.txt"));
        if bless {
            std::fs::create_dir_all(snap.parent().unwrap()).unwrap();
            std::fs::write(&snap, &got).unwrap();
            continue;
        }
        let want = std::fs::read_to_string(&snap)
            .unwrap_or_else(|_| panic!("missing {snap:?}; run with MATIZ_BLESS=1"));
        if !same_within(&got, &want, 2) {
            failed.push(format!("--- {name} expected\n{want}+++ {name} got\n{got}"));
        }
    }
    assert!(
        failed.is_empty(),
        "snapshots changed:\n{}",
        failed.join("\n")
    );
}

#[test]
fn real_images_meet_contrast() {
    for name in FIXTURES {
        let path = dir("fixtures").join(format!("{name}.jpg"));
        let palette = extract_from_path(&path, &ExtractOptions::default()).unwrap();
        for o in modes() {
            let t = Scheme::terminal16(&palette, &o);
            assert!(t.foreground.contrast(t.background) >= 7.0, "{name} fg");
            for i in (1..=6).chain(9..=14) {
                let c = t.colors[i].contrast(t.background);
                assert!(c >= o.min_contrast, "{name} {:?} color{i}: {c:.2}", o.mode);
            }
            let b = Base16::from_palette(&palette, &o);
            for (i, c) in b.colors.iter().enumerate().skip(8) {
                let r = c.contrast(b.colors[0]);
                assert!(
                    r >= o.min_contrast,
                    "{name} {:?} base{i:02X}: {r:.2}",
                    o.mode
                );
            }
        }
    }
}

#[test]
fn real_images_give_distinct_accents() {
    for name in FIXTURES {
        let path = dir("fixtures").join(format!("{name}.jpg"));
        let palette = extract_from_path(&path, &ExtractOptions::default()).unwrap();
        for o in modes() {
            let t = Scheme::terminal16(&palette, &o);
            for i in 1..=6 {
                for j in i + 1..=6 {
                    let d = delta_e(t.colors[i], t.colors[j]);
                    assert!(
                        d >= MIN_DE,
                        "{name} {:?} color{i}/color{j} ΔE {d:.3}",
                        o.mode
                    );
                }
            }
            let b = Base16::from_palette(&palette, &o);
            for i in 8..15 {
                for j in i + 1..15 {
                    let d = delta_e(b.colors[i], b.colors[j]);
                    assert!(
                        d >= MIN_DE,
                        "{name} {:?} base{i:02X}/base{j:02X} ΔE {d:.3}",
                        o.mode
                    );
                }
            }
        }
    }
}
