//! The reference drawing (rust-plan/13, step 0): a view drawn as the game draws it, against the same view drawn from the land's finest truth, its
//! difference told in the colour the eye sees (CIELAB's ΔE, 1976), part by part.
//!
//! The reference: the same eye, the same window, drawn `TIMES` as wide and tall and each `TIMES` by `TIMES` of its pixels averaged in linear light;
//! every pixel of it read from its map's finest level, as if one stood there (each level wherever it is held, as the bake reads its own: `every_level`),
//! no page baked for afar shown (`Afar::off`), its mesh `TIMES` as fine as well (from 100 km up its points are 1.5 km apart as drawn, and the relief's
//! light and shade are its mesh's: against the same mesh, what was missing of the mountains was missing from both). Its map's finest squares are many more than its room holds (128): so it is drawn a part of the window at
//! a time, each part as large as its squares fit in the room, those squares pinned (`Made::pin`), the rest of that picture left. What is finer than
//! a pixel of it (a quarter of the window's) is as the land's own rules give it at that size: the reference is the game's land at its finest map, four
//! times as fine, not a truth finer than that.
use base::jobs::Pool;
use draw::scene::Scene;
use world::map::ways::{V3, aside};
use world::moment::{At, Chart, Moment};
use world::tiles::{TileKey, finest};

use crate::bench;
use crate::card::Card;
use crate::flown::Flown;
use crate::pops::{Over, drawn};

/// Each pixel of the reference the mean of so many each way.
pub const TIMES: usize = 4;
/// The squares under the reference's window found at its pixels so many apart each way (and its edges): a square is hundreds of pixels wide.
const EVERY: usize = 8;
/// The land under a pixel looked for between so far under its ground and so far over it, m: its lowest valley and highest peak within the view.
const DEPTHS: [f64; 2] = [-4000.0, 9000.0];
/// The most frames a part is waited for while its squares are made.
const WAITED: usize = 600;
/// The most times its land's shadow is waited for.
const SHADED: usize = 10;

/// Every level of its map read wherever it is held, as if the eye stood there, each come in: its frames as the bake's (draw `afar.rs`). If `so`.
pub fn every_level(m: &mut Moment, so: bool) {
    for f in [&mut *m.frame, &mut *m.sky].into_iter().filter(|_| so) {
        f.u_levelReach = [1000.0f32; 4].into();
        f.u_levelSeen = [1.0f32; 4].into();
        f.u_fade = [[1.0f32; 4].into(); 32];
    }
}

/// Where an eye stood (the moment's `stood`): its place from the planet's middle, m, and its right, up and back, in the planet's own frame; the
/// tangents of half its window's width and height.
type Stood = ([f64; 3], [[f64; 3]; 3], [f32; 2]);

/// The ways (from the planet's middle, its own frame) a pixel sees its land at, at the lowest and highest the land may be: none past its edge.
/// `x`, `y`: across and down the window, 0 to 1.
fn ways_of(&(p, [right, up, back], wide): &Stood, (x, y): (f64, f64), radii: [f64; 2]) -> impl Iterator<Item = V3> {
    let (sx, sy) = ((2.0 * x - 1.0) * f64::from(wide[0]), (1.0 - 2.0 * y) * f64::from(wide[1]));
    let d: V3 = core::array::from_fn(|k| sx * right[k] + sy * up[k] - back[k]);
    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let d = d.map(|v| v / n);
    let b = p[0] * d[0] + p[1] * d[1] + p[2] * d[2];
    let c = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
    radii.into_iter().filter_map(move |r| {
        let disc = b * b - (c - r * r);
        (disc >= 0.0).then(|| {
            let t = -b - disc.sqrt();
            let at: V3 = core::array::from_fn(|k| p[k] + t * d[k]);
            let l = (at[0] * at[0] + at[1] * at[1] + at[2] * at[2]).sqrt();
            at.map(|v| v / l)
        })
    })
}

/// A part of the window, in blocks of `EVERY` pixels: across from, to; down from, to.
type Part = [usize; 4];

/// The parts the window is drawn by, each with the squares under it: halved, the longer way, till its squares fit in `room`.
fn parts_of(keys: &[Vec<TileKey>], corners: [usize; 2], room: usize) -> Result<Vec<(Part, Vec<TileKey>)>, String> {
    let under = |p: Part| {
        let mut all: Vec<TileKey> = Vec::new();
        for y in p[2]..=p[3] {
            for x in p[0]..=p[1] {
                for k in &keys[y * corners[0] + x] {
                    if !all.contains(k) {
                        all.push(*k);
                    }
                }
            }
        }
        all
    };
    let (mut out, mut left) = (Vec::new(), vec![[0, corners[0] - 1, 0, corners[1] - 1]]);
    while let Some(p) = left.pop() {
        let all = under(p);
        if all.len() <= room {
            out.push((p, all));
            continue;
        }
        let (w, h) = (p[1] - p[0], p[3] - p[2]);
        if w <= 1 && h <= 1 {
            return Err(format!("{} squares under one block of {EVERY} pixels: more than the room's {room}", all.len()));
        }
        if w >= h {
            let m = p[0] + w / 2;
            left.extend([[p[0], m, p[2], p[3]], [m, p[1], p[2], p[3]]]);
        } else {
            let m = p[2] + h / 2;
            left.extend([[p[0], p[1], p[2], m], [p[0], p[1], m, p[3]]]);
        }
    }
    Ok(out)
}

/// A picture `TIMES` as wide and tall made as wide as `size`, each of its pixels the mean of those it covers, in linear light.
fn shrunk(big: &[u8], [w, h]: [usize; 2]) -> Vec<u8> {
    let lin: Vec<f32> = (0..=255u8)
        .map(|v| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        })
        .collect();
    let back = |v: f32| {
        let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    let wide = w * TIMES;
    let mut out = vec![255u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 3];
            for yy in 0..TIMES {
                let row = ((y * TIMES + yy) * wide + x * TIMES) * 4;
                for p in big[row..row + TIMES * 4].chunks_exact(4) {
                    for c in 0..3 {
                        sum[c] += lin[usize::from(p[c])];
                    }
                }
            }
            for c in 0..3 {
                out[(y * w + x) * 4 + c] = back(sum[c] / (TIMES * TIMES) as f32);
            }
        }
    }
    out
}

/// Straight down over `o`, at so many heights (km): each view as drawn and as its reference, compared; their pictures written to `seen`-<km>-drawn.rgba
/// and -reference.rgba (the window's size, raw), if told. `again`: the references are read from there, as such a measure wrote them before, not drawn
/// (minutes each): for what is drawn otherwise since, the land's truth and its rules up close as they were.
pub fn measured(card: &Card, pool: &Pool, (f, o): (&mut Flown, Over), scene: &mut Scene, heights: &[f64], (seen, again): (Option<&str>, bool)) -> Result<String, String> {
    let size = scene.size();
    let [w, h] = size.map(|v| v as usize);
    let mut out = format!(
        "the land as drawn against its reference ({TIMES} x {TIMES} as fine, its map's finest level everywhere, no page baked), {w} by {h}, ΔE of {} parts:\n",
        PARTS[0] * PARTS[1]
    );
    for high in heights {
        let began = std::time::Instant::now();
        f.at = At::on_chart(&Chart::default(), o.flat, o.ground + high * 1000.0, 0.0, core::f64::consts::FRAC_PI_2, f.over.radius());
        f.over.follow(&mut f.at);
        shaded(card, pool, f, scene, (8, 400))?;
        let as_drawn = bench::picture(card, scene)?;
        let (pages, most) = (f.over.land.afar.many(), f.over.land.afar.most);
        let written = seen.map(|to| ["drawn", "reference"].map(|which| format!("{to}-{high}-{which}.rgba")));
        let kept = written.as_ref().filter(|_| again).map(|w| std::fs::read(&w[1]).map_err(|e| format!("{}: {e}", w[1]))).transpose()?;
        let (reference, drawn_by, squares) = match kept.filter(|k| k.len() == as_drawn.len()) {
            Some(k) => (k, 0, 0),
            None => {
                let stood = (f.moment.stood.at, f.moment.stood.axes, f.moment.stood.wide);
                scene.resize(&card.device, &card.queue, size.map(|v| v * TIMES as u32))?;
                let was = f.detail();
                f.detailed(was.finer(TIMES as f64));
                let made = reference(card, pool, f, scene, (&stood, o));
                f.reference = false;
                f.detailed(was);
                f.made.pin(&[]);
                scene.resize(&card.device, &card.queue, size)?;
                let (big, drawn_by, squares) = made?;
                (shrunk(&big, [w, h]), drawn_by, squares)
            }
        };
        for (name, bytes) in written.iter().flatten().zip([&as_drawn, &reference]) {
            std::fs::write(name, bytes).map_err(|e| format!("{name}: {e}"))?;
        }
        let parts = compared(&as_drawn, &reference, [w, h]);
        let mean = |k: usize| parts.iter().map(|p| p[k]).sum::<f64>() / parts.len() as f64;
        let worst = (0..parts.len()).max_by(|a, b| parts[*a][1].total_cmp(&parts[*b][1])).unwrap_or(0);
        let over = parts.iter().filter(|p| p[1] > AIM).count();
        let px = 2.0 * high * 1000.0 * f64::from(f.wide) / w as f64;
        out += &format!(
            "{high:>7.0} km ({px:.0} m a pixel): {:5.2} by the parts' means, {:5.2} by their points; the worst part at {},{} by {:5.2}; {over:3} parts over {AIM}; {drawn_by} drawings, {squares} squares, {:.0} s; pages held {:?}, {} wanted ({most} at the most)\n",
            mean(0),
            mean(1),
            worst % PARTS[0],
            worst / PARTS[0],
            parts[worst][1],
            began.elapsed().as_secs_f64(),
            pages.0,
            pages.1
        );
    }
    Ok(out)
}

/// Drawn till all is there, its land's shadow as well, which is drawn again as the clock goes on (`Shade::owes`): each time a little later.
fn shaded(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, (calm, most): (usize, usize)) -> Result<(), String> {
    // (First long enough for the eye to have opened or closed to what it sees.)
    for n in 0..SHADED {
        drawn(card, pool, f, scene, (if n == 0 { 10.0 } else { 0.3 }, calm, most))?;
        if !f.over.shade.owes {
            break;
        }
    }
    Ok(())
}
/// The aim (rust-plan/13, 8): no part's points further from the reference than so much ΔE.
pub const AIM: f64 = 3.0;

/// The reference of the view `stood` sees, over `o`, in a window already `TIMES` as large: the picture, how many drawings, how many squares made.
fn reference(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, (stood, o): (&Stood, Over)) -> Result<(Vec<u8>, usize, usize), String> {
    let [w, h] = scene.size().map(|v| v as usize);
    let place = f.over.place().clone();
    let km = place.globe.radius / 1000.0;
    let level = finest(km);
    if level == 0 {
        return Err("a world with no finer levels: its map is its reference".into());
    }
    // (The ground's sphere as the eye's place is told: from the planet's middle, its radius and the eye's height over it.)
    let ground = f.over.radius() + o.ground;
    let radii = DEPTHS.map(|d| ground + d);
    let corners = [w.div_ceil(EVERY) + 1, h.div_ceil(EVERY) + 1];
    let mut keys = vec![Vec::new(); corners[0] * corners[1]];
    let mut ways = Vec::with_capacity(2);
    for (k, under) in keys.iter_mut().enumerate() {
        let (x, y) = ((k % corners[0] * EVERY).min(w) as f64, (k / corners[0] * EVERY).min(h) as f64);
        ways.clear();
        ways.extend(ways_of(stood, (x / w as f64, y / h as f64), radii).map(|d| aside(place.globe.to_map(d), km)));
        world::patch::held::under_at(level, ways.iter().copied(), under);
    }
    let room = f.made.pin_room();

    let parts = parts_of(&keys, corners, room)?;
    let squares = parts.iter().map(|p| p.1.len()).sum();
    f.reference = true;
    let mut big = vec![0u8; w * h * 4];
    for (p, keys) in &parts {
        f.made.pin(keys);
        for _ in 0..WAITED {
            drawn(card, pool, f, scene, (0.0, 1, 1))?;
            if f.made.squares().is_some_and(|s| keys.iter().all(|k| s.get(*k).is_some())) {
                break;
            }
        }
        shaded(card, pool, f, scene, (4, 200))?;
        let picture = bench::picture(card, scene)?;
        let (x0, x1, y0, y1) = (p[0] * EVERY, (p[1] * EVERY).min(w), p[2] * EVERY, (p[3] * EVERY).min(h));
        for y in y0..y1 {
            let row = (y * w + x0) * 4..(y * w + x1) * 4;
            big[row.clone()].copy_from_slice(&picture[row]);
        }
    }
    Ok((big, parts.len(), squares))
}

/// How many parts a picture is cut into to be compared, across and down.
pub const PARTS: [usize; 2] = [16, 9];

/// An 8-bit sRGB colour as CIELAB (D65): its lightness, 0 to 100, and its two ways of colour.
pub fn lab(c: [u8; 3]) -> [f64; 3] {
    let lin = c.map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    let xyz = [
        (0.4124 * lin[0] + 0.3576 * lin[1] + 0.1805 * lin[2]) / 0.95047,
        0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2],
        (0.0193 * lin[0] + 0.1192 * lin[1] + 0.9505 * lin[2]) / 1.08883,
    ];
    let f = xyz.map(|t| if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 });
    [116.0 * f[1] - 16.0, 500.0 * (f[0] - f[1]), 200.0 * (f[1] - f[2])]
}

/// How far apart two colours are as the eye sees them (ΔE 1976): some 2.3 the least most eyes can tell.
pub fn delta_e(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (a, b) = (lab(a), lab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Two pictures of `size` (RGBA, rows as they are), part by part (`PARTS`, across then down): the ΔE of each part's mean colours (what is seen from
/// afar, a whole part at once), and the mean of its points' ΔE (what is seen of it up close).
pub fn compared(drawn: &[u8], reference: &[u8], [wide, tall]: [usize; 2]) -> Vec<[f64; 2]> {
    let (w, h) = (wide / PARTS[0], tall / PARTS[1]);
    (0..PARTS[0] * PARTS[1])
        .map(|k| {
            let (x0, y0) = (k % PARTS[0] * w, k / PARTS[0] * h);
            let (mut sums, mut points) = ([[0.0f64; 3]; 2], 0.0);
            for y in y0..y0 + h {
                let row = (y * wide + x0) * 4;
                for (a, b) in drawn[row..row + w * 4].chunks_exact(4).zip(reference[row..row + w * 4].chunks_exact(4)) {
                    let (a, b) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]);
                    for i in 0..3 {
                        sums[0][i] += f64::from(a[i]);
                        sums[1][i] += f64::from(b[i]);
                    }
                    points += delta_e(a, b);
                }
            }
            let n = (w * h) as f64;
            let mean = |s: [f64; 3]| s.map(|v| (v / n).round().clamp(0.0, 255.0) as u8);
            [delta_e(mean(sums[0]), mean(sums[1])), points / n]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// White is 100 light and grey has no colour; the same colour is nothing apart, black and white 100.
    #[test]
    fn colours_as_the_eye_sees_them() {
        let w = lab([255, 255, 255]);
        assert!((w[0] - 100.0).abs() < 0.01 && w[1].abs() < 0.05 && w[2].abs() < 0.05, "{w:?}");
        let g = lab([119, 119, 119]);
        assert!((g[0] - 50.0).abs() < 0.5 && g[1].abs() < 0.05, "{g:?}");
        assert!(delta_e([10, 120, 200], [10, 120, 200]) == 0.0);
        assert!((delta_e([0, 0, 0], [255, 255, 255]) - 100.0).abs() < 0.01);
    }

    /// A part that differs is told where it is, by its mean and by its points; the others are nothing apart.
    #[test]
    fn a_part_that_differs_is_found() {
        let size = [32, 18];
        let a = vec![100u8; size[0] * size[1] * 4];
        let mut b = a.clone();
        // (The part across 3, down 4: its points 6 and 7 across, 8 and 9 down, made redder.)
        for y in 8..10 {
            for x in 6..8 {
                b[(y * size[0] + x) * 4] = 160;
            }
        }
        let parts = compared(&a, &b, size);
        let k = 4 * PARTS[0] + 3;
        assert!(parts[k][0] > 10.0 && parts[k][1] > 10.0, "{:?}", parts[k]);
        assert!(parts.iter().enumerate().all(|(i, p)| i == k || p[0] == 0.0 && p[1] == 0.0));
    }

    /// A window halved till each part's squares fit: every part within the room, the window covered once, a part's squares those under it.
    #[test]
    fn a_window_drawn_by_parts_that_fit() {
        // (Each corner its own square, so a part of a by b blocks has (a + 1) (b + 1).)
        let corners = [11, 7];
        let keys: Vec<Vec<TileKey>> = (0..corners[0] * corners[1]).map(|k| vec![TileKey { level: 4, face: 0, i: k as u32, j: 0 }]).collect();
        let parts = parts_of(&keys, corners, 12).expect("parts that fit");
        assert!(parts.iter().all(|(_, k)| k.len() <= 12), "{parts:?}");
        let mut covered = vec![0; 10 * 6];
        for (p, k) in &parts {
            assert_eq!(k.len(), (p[1] - p[0] + 1) * (p[3] - p[2] + 1));
            for y in p[2]..p[3] {
                for x in p[0]..p[1] {
                    covered[y * 10 + x] += 1;
                }
            }
        }
        assert!(covered.iter().all(|c| *c == 1), "{covered:?}");
        assert!(parts_of(&keys, corners, 3).is_err(), "a block's own four corners more than the room");
    }

    /// Black and white side by side are, in linear light, a grey of half the light: 188 of 255, not 128.
    #[test]
    fn a_picture_shrunk_in_linear_light() {
        let size = [2usize, 1];
        let big: Vec<u8> =
            (0..size[0] * TIMES * size[1] * TIMES).flat_map(|k| if (k % (size[0] * TIMES)).is_multiple_of(2) { [0, 0, 0, 255] } else { [255, 255, 255, 255] }).collect();
        let small = shrunk(&big, size);
        assert_eq!(&small[..4], &[188, 188, 188, 255]);
    }
}
