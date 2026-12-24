//! Renders a preview PNG: the wallpaper, its palette and the generated
//! dark and light schemes.
//!
//! ```sh
//! cargo run --example swatch -- wallpaper.jpg preview.png
//! ```

use image::{imageops, Rgb as Px, RgbImage};
use matiz::{extract_from_image, ExtractOptions, Rgb, Scheme, SchemeOptions};

const W: u32 = 960;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (input, output) = match (args.next(), args.next()) {
        (Some(i), Some(o)) => (i, o),
        _ => return Err("usage: swatch <image> <output.png>".into()),
    };
    let img = image::open(&input)?;
    let palette = extract_from_image(&img, &ExtractOptions::default());
    let dark = Scheme::terminal16(&palette, &SchemeOptions::default());
    let light = Scheme::terminal16(&palette, &SchemeOptions::light());

    let thumb = img.resize(W, 420, imageops::FilterType::Triangle).to_rgb8();
    let (tw, th) = thumb.dimensions();
    let strip = 60;
    let scheme_h = 150;
    let mut out = RgbImage::from_pixel(W, th + strip + 2 * scheme_h, Px([16, 16, 16]));
    imageops::overlay(&mut out, &thumb, i64::from((W - tw) / 2), 0);

    // Palette strip, each color as wide as its share of the image.
    let mut x = 0;
    for (i, s) in palette.iter().enumerate() {
        let w = if i + 1 == palette.len() {
            W - x
        } else {
            (s.weight * W as f32).round() as u32
        };
        fill(&mut out, x, th, w, strip, s.rgb);
        x += w;
    }

    for (n, s) in [&dark, &light].into_iter().enumerate() {
        let y0 = th + strip + n as u32 * scheme_h;
        fill(&mut out, 0, y0, W, scheme_h, s.background);
        let cell = W / 8;
        for row in 0..2u32 {
            for i in 0..8u32 {
                let c = s.colors[(row * 8 + i) as usize];
                fill(
                    &mut out,
                    i * cell + 12,
                    y0 + 16 + row * 60,
                    cell - 24,
                    22,
                    c,
                );
                // A thin "text" bar to judge readability on the background.
                fill(
                    &mut out,
                    i * cell + 12,
                    y0 + 44 + row * 60,
                    (cell - 24) / 2,
                    6,
                    c,
                );
            }
        }
        fill(&mut out, 12, y0 + scheme_h - 18, 240, 6, s.foreground);
    }

    out.save(&output)?;
    for s in palette.iter() {
        println!("{} {:5.1}%", s.rgb, s.weight * 100.0);
    }
    println!("saved {output}");
    Ok(())
}

fn fill(img: &mut RgbImage, x: u32, y: u32, w: u32, h: u32, c: Rgb) {
    for yy in y..(y + h).min(img.height()) {
        for xx in x..(x + w).min(img.width()) {
            img.put_pixel(xx, yy, Px([c.r, c.g, c.b]));
        }
    }
}
