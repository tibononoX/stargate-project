//! A world's rock of a form, whole: its pieces skinned, worn or left as they broke, fitted to its form's ball, the light left in its hollows and at
//! its foot worked out; and the same in as few faces as its outline takes, for the sun's far shadows.
use std::collections::HashMap;

use base::stream::Stream;
use base::sums::{cos, exp, length, sin, sqrt};
use rules::environment::Rock;

use super::breaks::pieces_of;
use super::skin::{Skin, noise, skin_of, split, weather};
use super::solid::{Side, joined, solid};
use super::{BALLS, FORMS, Form, SUNK, STONES, V3, add, cross, dot, mul, smooth, sub, unit};

/// Numbers a corner: its place, its way out, then three of its own: its tint (the whole number a rock is known by) and, in its fraction, where it
/// lies across its rock's beds; how light it is there; how much of an edge it is.
pub const CORNER: usize = 9;
/// How much of its tint's fraction says where a corner lies across its rock's beds: from -1 to 1 of the model's size.
pub const BED: f64 = 0.4;
/// A mesh: its corners, `CORNER` numbers each; its triangles, three corners' each.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub corners: Vec<f32>,
    pub triangles: Vec<u16>,
    /// Its shape as whoever walks meets it; none: one made of few faces, for far shadows.
    pub shape: Option<super::shape::Shape>,
}

/// Ways over half a sphere, as many as light comes from (the more the nearer its middle: a face's own share of each).
fn rays() -> [V3; 40] {
    core::array::from_fn(|i| {
        let r = sqrt((i as f64 + 0.5) / 40.0);
        let a = i as f64 * 2.399963;
        [r * cos(a), sqrt(1.0 - r * r), r * sin(a)]
    })
}
/// How much light is left at a place of a rock, its way out n: what its ground and its other pieces near by hide of it, 0 to 1.
fn left_at(p: V3, n: V3, others: &[&Vec<Side>], rays: &[V3; 40]) -> f64 {
    let u = unit(cross(n, if n[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let v = cross(n, u);
    let mut sum = 0.0;
    for [x, y, z] in rays {
        let way = add(add(mul(u, *x), mul(n, *y)), mul(v, *z));
        let mut far = if way[1] < -1e-3 { (p[1] / -way[1]).max(0.0) } else { f64::INFINITY };
        for sides in others {
            let (mut into, mut out) = (0f64, f64::INFINITY);
            for s in sides.iter() {
                let (k, over) = (dot(s.n, way), s.d - dot(s.n, p));
                if k.abs() < 1e-9 {
                    if over < 0.0 {
                        out = -1.0;
                    }
                } else if k > 0.0 {
                    out = out.min(over / k);
                } else {
                    into = into.max(over / k);
                }
            }
            if out > into + 1e-4 {
                far = far.min(into);
            }
        }
        sum += if far == f64::INFINITY { 1.0 } else { 1.0 - exp(-far / 0.3) };
    }
    sum / 40.0
}

/// How much bigger and from where a rock is to be taken so that what of it is over its ground just fills its ball, its middle over its foot.
fn fitted(skins: &[Skin], (high, radius): (f64, f64)) -> (f64, V3) {
    let all: Vec<V3> = skins.iter().flat_map(|s| s.at.iter()).filter(|p| p[1] > -0.005).map(|p| [p[0], p[1].max(0.0), p[2]]).collect();
    let mid = |k: usize| (all.iter().fold(f64::INFINITY, |m, p| m.min(p[k])) + all.iter().fold(f64::NEG_INFINITY, |m, p| m.max(p[k]))) / 2.0;
    let (x, z) = (mid(0), mid(2));
    let most = |s: f64| all.iter().fold(f64::NEG_INFINITY, |m, p| m.max(length([(p[0] - x) * s, p[1] * s - high, (p[2] - z) * s])));
    let (mut low, mut top) = (0.05, 8.0);
    for _ in 0..50 {
        let s = (low + top) / 2.0;
        if most(s) > radius {
            top = s;
        } else {
            low = s;
        }
    }
    (low, [x, 0.0, z])
}

/// A world's rock of a form, in its bedrock; `tint`: the whole number its corners are told by. Its foot at y 0, what is deeper than `SUNK` left out;
/// over its ground it fills its form's ball whatever its bedrock.
pub fn rock_mesh(rock: Rock, form: Form, seed: u32, tint: f64) -> Mesh {
    let k = FORMS.iter().position(|f| *f == form).unwrap_or(0);
    let mut random = Stream::new(seed, 2300 + k as u32);
    let pieces = pieces_of(rock, form, &mut random);
    let stones = k >= FORMS.len() - STONES;
    let mut skins: Vec<Skin> = pieces
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mut sides = p.sides.clone();
            sides.push(Side { n: [0.0, -1.0, 0.0], d: SUNK + 0.12 });
            let faces = joined(&solid(&sides), 0.35 * p.rim + 0.008);
            let worn = p.wear > 0;
            let mut skin = skin_of(&faces, if worn { 0.0 } else { p.rim }, if worn { if stones { 0.15 } else { 0.165 } } else { 0.5 });
            let own = (31 * k + i) as i32;
            if worn {
                weather(&mut skin, p.wear, p.rough, own);
            } else {
                // (Its edges drawn in a little, unevenly, and its sides never quite flat: as broken rock is.)
                for j in 0..skin.at.len() {
                    let (q, e) = (skin.at[j], skin.edge[j]);
                    let its = noise(mul(q, 4.3), own);
                    skin.out[j] = unit(add(skin.out[j], mul([noise(mul(q, 2.3), 7), noise(mul(q, 2.3), 8), noise(mul(q, 2.3), 9)], 0.1)));
                    skin.at[j] = sub(q, mul(skin.out[j], p.rim * e * e * (0.36 + 0.26 * its)));
                }
            }
            skin
        })
        .collect();
    let (scale, from) = fitted(&skins, BALLS[k]);
    let solids: Vec<Vec<Side>> = pieces.iter().map(|p| p.sides.iter().map(|s| Side { n: s.n, d: (s.d - dot(s.n, from)) * scale * if p.wear > 0 { 0.97 } else { 1.0 } }).collect()).collect();
    let (rays, many) = (rays(), pieces.len());
    let mut corners: Vec<f64> = Vec::new();
    let mut starts: Vec<usize> = Vec::new();
    let mut triangles: Vec<u16> = Vec::new();
    for (i, skin) in skins.iter_mut().enumerate() {
        starts.push(corners.len() / CORNER);
        let others: Vec<&Vec<Side>> = solids.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, s)| s).collect();
        for p in &mut skin.at {
            *p = mul(sub(*p, from), scale);
        }
        let tone = pieces[i].tone;
        let mut light: Vec<Option<f64>> = Vec::new();
        let mut lit = |skin: &Skin, j: usize| -> f64 {
            if light.len() <= j {
                light.resize(j + 1, None);
            }
            *light[j].get_or_insert_with(|| {
                let (p, n) = (skin.at[j], skin.out[j]);
                (if p[1] < -SUNK { 0.5 } else { 0.56 + 0.46 * smooth(0.25, 0.95, left_at(add(p, mul(n, 0.012)), n, &others, &rays)) }) * tone
            })
        };
        // (Finer where the light goes quickly, under a ledge or against another block: or its shade would run along whole triangles.)
        let least = if many > 6 { 0.3 } else if many > 3 { 0.2 } else { 0.1 };
        split(skin, &mut |s, a, b| {
            let (la, lb) = (lit(s, a), lit(s, b));
            (la - lb).abs() > 0.15 && length(sub(s.at[a], s.at[b])) > least
        });
        let mut told: HashMap<usize, usize> = HashMap::new();
        for t in &skin.triangles {
            if t.iter().all(|j| skin.at[*j][1] < -SUNK) {
                continue;
            }
            for j in t {
                let k = *told.entry(*j).or_insert_with(|| {
                    let k = corners.len() / CORNER;
                    let (at, out) = (skin.at[*j], skin.out[*j]);
                    corners.extend(at);
                    corners.extend(out);
                    corners.push(tint + BED * dot(pieces[i].up, at).min(1.0).max(-1.0));
                    corners.push(lit(skin, *j));
                    corners.push(skin.edge[*j] * if pieces[i].wear > 0 { 0.35 } else { 1.0 });
                    k
                });
                triangles.push(k as u16);
            }
        }
    }
    // (Corners made after it was fitted, between one over its ground and one under it, may stand out of its ball by a little, near the ground: it is
    // made as much narrower as they need, its heights as they are.)
    let (high, radius) = BALLS[k];
    let mut narrow = 1f64;
    for c in corners.chunks_exact(CORNER) {
        let (x, y, z) = (c[0], c[1].max(0.0), c[2]);
        if c[1] > -0.01 && length([x, y - high, z]) > radius {
            narrow = narrow.min(sqrt((radius * radius - (y - high) * (y - high)).max(0.0)) / length([x, z]));
        }
    }
    if narrow < 1.0 {
        for c in corners.chunks_exact_mut(CORNER) {
            c[0] *= narrow;
            c[2] *= narrow;
        }
    }
    let shape = Some(super::shape::shape_of(&corners, &triangles, &starts, radius));
    Mesh { corners: corners.into_iter().map(|v| v as f32).collect(), triangles, shape }
}

/// A rock in as few faces as its outline takes, for the sun's far shadows: the flat sides that just hold it, from some ways round it.
pub fn rough_mesh(full: &Mesh) -> Mesh {
    let most: Vec<Side> = (0..16)
        .map(|i| {
            let up = 1.0 - (2.0 * (f64::from(i) + 0.5)) / 16.0;
            let a = f64::from(i) * 2.399963;
            let flat = sqrt(1.0 - up * up);
            let n = [cos(a) * flat, up, sin(a) * flat];
            let d = full.corners.chunks_exact(CORNER).fold(f64::NEG_INFINITY, |d, c| d.max(n[0] * f64::from(c[0]) + n[1] * f64::from(c[1]) + n[2] * f64::from(c[2])));
            Side { n, d: 0.97 * d }
        })
        .collect();
    let tint = full.corners.get(6).copied().unwrap_or(0.0);
    let held = joined(&solid(&most), 0.05);
    let mut out: Vec<f32> = Vec::new();
    for (n, round) in &held.faces {
        for i in 1..round.len() - 1 {
            for p in [round[0], round[i], round[i + 1]] {
                out.extend(held.kept[p].map(|v| v as f32));
                out.extend(n.map(|v| v as f32));
                out.extend([tint, 1.0, 0.0]);
            }
        }
    }
    let triangles = (0..(out.len() / CORNER) as u16).collect();
    Mesh { corners: out, triangles, shape: None }
}

/// All a world's rocks: each of its forms, and those that throw far shadows (all but its stones) in few faces.
pub struct Quarried {
    pub full: Vec<Mesh>,
    pub rough: Vec<Mesh>,
}
pub fn rocks_of(rock: Rock, seed: u32, tint: f64) -> Quarried {
    let full: Vec<Mesh> = FORMS.iter().map(|form| rock_mesh(rock, *form, seed, tint)).collect();
    let rough = full[..FORMS.len() - STONES].iter().map(rough_mesh).collect();
    Quarried { full, rough }
}
