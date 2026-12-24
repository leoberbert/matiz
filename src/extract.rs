//! Palette extraction: k-means clustering in Oklab.

use crate::color::{Oklab, Rgb};

/// One color of an extracted palette.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swatch {
    pub rgb: Rgb,
    pub oklab: Oklab,
    /// Share of the sampled pixels assigned to this color, in `0.0..=1.0`.
    pub weight: f32,
}

/// Colors extracted from an image, sorted from the most to the least common.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub swatches: Vec<Swatch>,
}

impl Palette {
    /// The most common color.
    pub fn dominant(&self) -> Option<&Swatch> {
        self.swatches.first()
    }

    pub fn len(&self) -> usize {
        self.swatches.len()
    }

    pub fn is_empty(&self) -> bool {
        self.swatches.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Swatch> {
        self.swatches.iter()
    }
}

/// Options for [`extract`].
#[derive(Debug, Clone)]
pub struct ExtractOptions {
    /// Number of clusters (maximum number of colors). Default: 8.
    pub colors: usize,
    /// Pixels are subsampled down to about this many. Default: 65 536.
    pub max_samples: usize,
    /// k-means iterations. Default: 32.
    pub iterations: usize,
    /// Clusters closer than this (Oklab ΔE) are merged. Default: 0.04.
    pub merge_distance: f32,
    /// Seed for the deterministic k-means++ initialisation.
    pub seed: u64,
}

impl Default for ExtractOptions {
    fn default() -> Self {
        Self {
            colors: 8,
            max_samples: 65_536,
            iterations: 32,
            merge_distance: 0.04,
            seed: 0x6d61_7469_7a00_0001,
        }
    }
}

/// Extracts a palette from packed sRGB pixels (`[r, g, b]` per pixel).
///
/// The result is deterministic for the same input and options.
pub fn extract(pixels: &[[u8; 3]], opts: &ExtractOptions) -> Palette {
    if pixels.is_empty() || opts.colors == 0 {
        return Palette { swatches: vec![] };
    }

    let step = pixels.len().div_ceil(opts.max_samples.max(1));
    let samples: Vec<Oklab> = pixels
        .iter()
        .step_by(step.max(1))
        .map(|&[r, g, b]| Rgb::new(r, g, b).to_oklab())
        .collect();

    let mut rng = XorShift(opts.seed | 1);
    let k = opts.colors.min(samples.len());
    let mut centers = init_plus_plus(&samples, k, &mut rng);
    let mut assign = vec![0usize; samples.len()];

    for _ in 0..opts.iterations.max(1) {
        let mut changed = false;
        for (i, s) in samples.iter().enumerate() {
            let best = nearest(&centers, *s);
            if assign[i] != best {
                assign[i] = best;
                changed = true;
            }
        }
        let mut sums = vec![(0.0f64, 0.0f64, 0.0f64, 0usize); centers.len()];
        for (s, &a) in samples.iter().zip(&assign) {
            let e = &mut sums[a];
            e.0 += f64::from(s.l);
            e.1 += f64::from(s.a);
            e.2 += f64::from(s.b);
            e.3 += 1;
        }
        for (c, &(l, a, b, n)) in centers.iter_mut().zip(&sums) {
            if n > 0 {
                let n = n as f64;
                *c = Oklab {
                    l: (l / n) as f32,
                    a: (a / n) as f32,
                    b: (b / n) as f32,
                };
            }
        }
        if !changed {
            break;
        }
    }

    let mut counts = vec![0usize; centers.len()];
    for &a in &assign {
        counts[a] += 1;
    }
    let mut clusters: Vec<(Oklab, usize)> = centers
        .into_iter()
        .zip(counts)
        .filter(|&(_, n)| n > 0)
        .collect();

    merge_close(&mut clusters, opts.merge_distance);

    let total = samples.len() as f32;
    let mut swatches: Vec<Swatch> = clusters
        .into_iter()
        .map(|(c, n)| Swatch {
            rgb: c.to_rgb(),
            oklab: c,
            weight: n as f32 / total,
        })
        .collect();
    swatches.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    Palette { swatches }
}

/// Decodes an image file and extracts its palette.
#[cfg(feature = "image")]
pub fn extract_from_path(
    path: impl AsRef<std::path::Path>,
    opts: &ExtractOptions,
) -> Result<Palette, image::ImageError> {
    let img = image::open(path)?;
    Ok(extract_from_image(&img, opts))
}

/// Extracts the palette of an already decoded image.
#[cfg(feature = "image")]
pub fn extract_from_image(img: &image::DynamicImage, opts: &ExtractOptions) -> Palette {
    // Downscaling first is much faster than decoding every pixel into Oklab
    // and averages away noise and JPEG artefacts.
    let small = if img.width() * img.height() > 512 * 512 {
        img.thumbnail(512, 512)
    } else {
        img.clone()
    };
    let rgb = small.to_rgb8();
    let pixels: Vec<[u8; 3]> = rgb.pixels().map(|p| p.0).collect();
    extract(&pixels, opts)
}

fn nearest(centers: &[Oklab], s: Oklab) -> usize {
    let mut best = 0;
    let mut best_d = f32::INFINITY;
    for (i, c) in centers.iter().enumerate() {
        let d = c.distance2(s);
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

fn init_plus_plus(samples: &[Oklab], k: usize, rng: &mut XorShift) -> Vec<Oklab> {
    let mut centers = Vec::with_capacity(k);
    centers.push(samples[rng.below(samples.len())]);
    let mut dist: Vec<f32> = samples.iter().map(|s| s.distance2(centers[0])).collect();
    while centers.len() < k {
        let total: f64 = dist.iter().map(|&d| f64::from(d)).sum();
        if total <= 0.0 {
            break; // every sample equals an existing center
        }
        let mut target = rng.unit() * total;
        let mut pick = samples.len() - 1;
        for (i, &d) in dist.iter().enumerate() {
            target -= f64::from(d);
            if target <= 0.0 {
                pick = i;
                break;
            }
        }
        let c = samples[pick];
        centers.push(c);
        for (d, s) in dist.iter_mut().zip(samples) {
            *d = d.min(s.distance2(c));
        }
    }
    centers
}

fn merge_close(clusters: &mut Vec<(Oklab, usize)>, max_distance: f32) {
    let limit = max_distance * max_distance;
    loop {
        let mut pair = None;
        'outer: for i in 0..clusters.len() {
            for j in i + 1..clusters.len() {
                if clusters[i].0.distance2(clusters[j].0) < limit {
                    pair = Some((i, j));
                    break 'outer;
                }
            }
        }
        let Some((i, j)) = pair else { return };
        let (a, na) = clusters[i];
        let (b, nb) = clusters.swap_remove(j);
        let (wa, wb) = (na as f32, nb as f32);
        let n = wa + wb;
        clusters[i] = (
            Oklab {
                l: (a.l * wa + b.l * wb) / n,
                a: (a.a * wa + b.a * wb) / n,
                b: (a.b * wa + b.b * wb) / n,
            },
            na + nb,
        );
    }
}

/// Small deterministic PRNG, so results do not depend on a `rand` version.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_of(parts: &[([u8; 3], usize)]) -> Vec<[u8; 3]> {
        parts
            .iter()
            .flat_map(|&(c, n)| std::iter::repeat(c).take(n))
            .collect()
    }

    #[test]
    fn empty_input_gives_empty_palette() {
        assert!(extract(&[], &ExtractOptions::default()).is_empty());
    }

    #[test]
    fn finds_the_colors_and_their_weights() {
        let px = image_of(&[([200, 30, 30], 7000), ([20, 40, 160], 3000)]);
        let p = extract(&px, &ExtractOptions::default());
        assert_eq!(p.len(), 2, "near-duplicate clusters must be merged");
        assert_eq!(p.swatches[0].rgb, Rgb::new(200, 30, 30));
        assert_eq!(p.swatches[1].rgb, Rgb::new(20, 40, 160));
        assert!((p.swatches[0].weight - 0.7).abs() < 1e-3);
        assert!((p.swatches[1].weight - 0.3).abs() < 1e-3);
    }

    #[test]
    fn single_color_image() {
        let px = vec![[10, 200, 120]; 500];
        let p = extract(&px, &ExtractOptions::default());
        assert_eq!(p.len(), 1);
        assert_eq!(p.dominant().unwrap().rgb, Rgb::new(10, 200, 120));
        assert!((p.dominant().unwrap().weight - 1.0).abs() < 1e-6);
    }

    #[test]
    fn is_deterministic() {
        let mut px = Vec::new();
        for i in 0..20_000u32 {
            px.push([
                (i * 7 % 256) as u8,
                (i * 13 % 256) as u8,
                (i * 29 % 256) as u8,
            ]);
        }
        let o = ExtractOptions::default();
        assert_eq!(extract(&px, &o), extract(&px, &o));
    }

    #[test]
    fn respects_color_limit_and_sorting() {
        let mut px = Vec::new();
        for i in 0..30_000u32 {
            px.push([(i % 256) as u8, (i / 117 % 256) as u8, 90]);
        }
        let p = extract(
            &px,
            &ExtractOptions {
                colors: 5,
                ..Default::default()
            },
        );
        assert!(p.len() <= 5 && !p.is_empty());
        assert!(p.swatches.windows(2).all(|w| w[0].weight >= w[1].weight));
        let total: f32 = p.iter().map(|s| s.weight).sum();
        assert!((total - 1.0).abs() < 1e-3);
    }
}
