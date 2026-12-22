//! The ground's detail by its size, seen from afar (9b, l; the owner's even rule, 2026-12-22: each size from 1 to 32 km within 1.5 times its
//! neighbours, no size standing out, judged on the land's colour before the air). Straight down over the place `--at` names (or by the gate), at
//! so many heights, the land drawn without its air (`Flown::before_air`); in the middle of the picture, where a pixel is about as wide as under the
//! eye, how much its lightness varies at each size, an octave apart: what a band of sizes adds between two blurs (each three boxes, as wide as
//! the sizes), its water left out (read round it, never across it), as its mean square (of 255, squared): its power. Even, no octave holds
//! much more than the next.
use base::jobs::Pool;
use draw::scene::Scene;
use world::moment::{At, Chart};

use crate::bench;
use crate::card::Card;
use crate::flown::Flown;
use crate::pops::Over;

/// The sizes, m: 1, 2, 4, 8, 16 and 32 km (six bands between seven blurs, an octave apart).
pub const BANDS: usize = 6;
const SMALLEST: f64 = 1000.0;
/// The size a band between a blur and the next, twice as wide, answers most to, over the blur's spread (the boxes' mean square): pi times the
/// root of 6 over the log of 4.
const BLUR: f64 = 6.535;
/// The even rule: no band more than so many times its neighbour.
pub const EVEN: f64 = 1.5;
/// A band of sizes less than so many pixels wide is not read: the picture cannot hold it.
const FEWEST: f64 = 6.0;

/// The size a band is centred on, m.
pub fn band_size(band: usize) -> f64 {
    SMALLEST * 2f64.powi(band as i32)
}

/// Lightness, (2 R + 5 G + B) / 8, and whether it is land: water is bluer than it is red by a fifth of its brightness and more, and as blue as green.
fn lightness(rgba: &[u8]) -> (Vec<f32>, Vec<f32>) {
    rgba.chunks_exact(4)
        .map(|p| {
            let [r, g, b] = [p[0], p[1], p[2]].map(f32::from);
            let water = b - r > 0.2 * (r + g + b) / 3.0 + 6.0 && b >= g - 4.0;
            ((2.0 * r + 5.0 * g + b) / 8.0, if water { 0.0 } else { 1.0 })
        })
        .unzip()
}

/// A box `a` whole pixels each way and `f` of the next, along each row or down each column: the mean of what lies within the picture.
fn boxed(v: &[f32], [w, h]: [usize; 2], (a, f): (usize, f64), rows: bool) -> Vec<f32> {
    let (lines, along) = if rows { (h, w) } else { (w, h) };
    let at = |line: usize, k: usize| if rows { line * w + k } else { k * w + line };
    let mut out = vec![0.0; v.len()];
    for line in 0..lines {
        let mut sum = 0.0f64;
        for k in 0..a.min(along) {
            sum += f64::from(v[at(line, k)]);
        }
        for k in 0..along {
            if k + a < along {
                sum += f64::from(v[at(line, k + a)]);
            }
            if k > a {
                sum -= f64::from(v[at(line, k - a - 1)]);
            }
            let (mut all, mut n) = (sum, ((k + a).min(along - 1) + 1 - k.saturating_sub(a)) as f64);
            if k > a {
                (all, n) = (all + f * f64::from(v[at(line, k - a - 1)]), n + f);
            }
            if k + a + 1 < along {
                (all, n) = (all + f * f64::from(v[at(line, k + a + 1)]), n + f);
            }
            out[at(line, k)] = (all / n) as f32;
        }
    }
    out
}

/// A box's spread (its mean square), `a` whole pixels each way and `f` of the next.
fn box_spread(a: usize, f: f64) -> f64 {
    let a = a as f64;
    (a * (a + 1.0) * (2.0 * a + 1.0) / 3.0 + 2.0 * f * (a + 1.0) * (a + 1.0)) / (2.0 * a + 1.0 + 2.0 * f)
}

/// Blurred so wide (its spread, pixels) by three boxes each way, as wide as each other, their widths not whole pixels: what three give.
fn blurred(v: &[f32], size: [usize; 2], spread: f64) -> Vec<f32> {
    let each = spread * spread / 3.0;
    if each < 0.01 {
        return v.to_vec();
    }
    let a = (0..).find(|a| box_spread(a + 1, 0.0) > each).unwrap_or(0);
    // (Its fraction found by halving: the spread grows with it.)
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        if box_spread(a, mid) < each { lo = mid } else { hi = mid }
    }
    let mut out = v.to_vec();
    for rows in [true, false] {
        for _ in 0..3 {
            out = boxed(&out, size, (a, lo), rows);
        }
    }
    out
}

/// The power of each band over the box `[x, y, w, h]` of a picture (four bytes a pixel) whose pixels are `px` m wide; none where the band is too
/// fine for the picture, or no land is read there.
pub fn powers(rgba: &[u8], size: [usize; 2], px: f64, within: [usize; 4]) -> [Option<f64>; BANDS] {
    let (light, land) = lightness(rgba);
    let lit: Vec<f32> = light.iter().zip(&land).map(|(l, m)| l * m).collect();
    // (What is read round the water, never across it: each blur of the land's lightness over the blur of where land is.)
    let blurs: Vec<(Vec<f32>, Vec<f32>)> = (0..=BANDS)
        .map(|k| {
            let spread = band_size(k) / BLUR / px;
            (blurred(&lit, size, spread), blurred(&land, size, spread))
        })
        .collect();
    let [x0, y0, w, h] = within;
    core::array::from_fn(|k| {
        if band_size(k) / px < FEWEST {
            return None;
        }
        let (mut sum, mut n) = (0.0f64, 0usize);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = y * size[0] + x;
                let ([a, am], [b, bm]) = ([blurs[k].0[i], blurs[k].1[i]], [blurs[k + 1].0[i], blurs[k + 1].1[i]]);
                // (Land here and all round, as far as the coarser blur reads.)
                if land[i] < 0.5 || bm < 0.98 {
                    continue;
                }
                let band = f64::from(a / am.max(1e-6) - b / bm.max(1e-6));
                sum += band * band;
                n += 1;
            }
        }
        (n > w * h / 20).then(|| sum / n as f64)
    })
}

/// A line of the bands' powers, and how far the most uneven neighbours are apart (times).
pub fn told(p: &[Option<f64>; BANDS]) -> String {
    let mut out = String::new();
    let mut worst: Option<(f64, usize)> = None;
    for k in 0..BANDS {
        out += &match p[k] {
            Some(v) => format!(" {v:7.2}"),
            None => "       -".into(),
        };
        if k > 0
            && let (Some(a), Some(b)) = (p[k - 1], p[k])
        {
            let times = (b / a.max(1e-9)).max(a / b.max(1e-9));
            if worst.is_none_or(|(t, _)| times > t) {
                worst = Some((times, k));
            }
        }
    }
    match worst {
        Some((t, k)) => out + &format!("  | worst {t:.2} times, {:.1} to {:.1} km{}", band_size(k - 1) / 1000.0, band_size(k) / 1000.0, if t > EVEN { " (uneven)" } else { "" }),
        None => out,
    }
}

/// Straight down over `o` at each height (km), the land drawn without its air: its bands' powers, a line a height. `seen`: where each height's
/// picture goes (`<seen>-<km>.rgba`).
pub fn measured(card: &Card, pool: &Pool, (f, o): (&mut Flown, Over), scene: &mut Scene, heights: &[f64], seen: Option<&str>) -> Result<String, String> {
    let size = scene.size().map(|v| v as usize);
    let mut out = format!("the land's lightness before the air, its power by size (of 255, squared), {} by {}, the middle half of the picture:\n{:>9}", size[0], size[1], "km:");
    for k in 0..BANDS {
        out += &format!(" {:7.1}", band_size(k) / 1000.0);
    }
    out += "\n";
    f.before_air = true;
    for high in heights {
        f.at = At::on_chart(&Chart::default(), o.flat, o.ground + high * 1000.0, 0.0, core::f64::consts::FRAC_PI_2, f.over.radius());
        f.over.follow(&mut f.at);
        crate::pops::drawn(card, pool, f, scene, (0.0, 8, 400))?;
        let picture = bench::picture(card, scene)?;
        if let Some(to) = seen {
            let name = format!("{to}-{high}.rgba");
            std::fs::write(&name, &picture).map_err(|e| format!("{name}: {e}"))?;
        }
        // (A pixel's width under the eye: the window's width over the ground there, its tangent `wide` the half of it.)
        let px = 2.0 * high * 1000.0 * f64::from(f.wide) / size[0] as f64;
        let within = [size[0] / 4, size[1] / 4, size[0] / 2, size[1] / 2];
        out += &format!("{:>6.0} km{}  ({:.0} m a pixel)\n", high, told(&powers(&picture, size, px, within)), px);
    }
    f.before_air = false;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stripes of one size light up its band, and hardly the bands an octave off; water is read round, never across.
    #[test]
    fn a_size_lights_its_own_band() {
        let (w, h, px) = (512usize, 256usize, 100.0);
        let stripes = |wave: f64| -> Vec<u8> {
            (0..w * h)
                .flat_map(|i| {
                    let x = (i % w) as f64 * px;
                    let v = (128.0 + 40.0 * (core::f64::consts::TAU * x / wave).sin()) as u8;
                    [v, v, v, 255]
                })
                .collect()
        };
        let within = [128, 64, 256, 128];
        for band in [1, 2, 3] {
            let p = powers(&stripes(band_size(band)), [w, h], px, within);
            let top = (0..BANDS).filter(|k| p[*k].is_some()).max_by(|a, b| p[*a].unwrap_or(0.0).total_cmp(&p[*b].unwrap_or(0.0)));
            assert!(top == Some(band), "{band}: {p:?}");
            assert!(p[band].unwrap_or(0.0) > 2.5 * p[band - 1].unwrap_or(0.0).max(p[band + 1].unwrap_or(0.0)), "{band}: {p:?}");
        }
        // (An even ground, a lake in it: nothing.)
        let mut lake: Vec<u8> = (0..w * h).flat_map(|_| [120u8, 130, 100, 255]).collect();
        for y in 100..150 {
            for x in 200..300 {
                lake[(y * w + x) * 4..(y * w + x) * 4 + 3].copy_from_slice(&[40, 70, 120]);
            }
        }
        assert!(powers(&lake, [w, h], px, within).iter().flatten().all(|v| *v < 1e-3));
        // (Too fine for the picture: not read.)
        assert!(powers(&stripes(band_size(0)), [w, h], 600.0, within)[0].is_none());
    }
}
