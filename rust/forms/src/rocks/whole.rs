//! A kind's stone, whole: its pieces skinned, worn or left as they broke, fitted to its kind's ball, the light left in its hollows and at its foot
//! worked out; the same at a middle level, folded from it, its outline kept; and in as few faces as its outline takes, for the sun's far shadows.
use std::collections::HashMap;

use base::stream::Stream;
use base::sums::{cos, exp, length, sin, sqrt};

use super::breaks::Piece;
use super::kinds::{FORM, Stone};
use super::skin::{Skin, noise, skin_of, split, weather};
use super::solid::{Side, joined, solid};
use super::ways::{Laid, laid_out};
use super::{SUNK, V3, add, cross, dot, mul, smooth, sub, unit};
use crate::mesh::fold::Folder;
use crate::species::seed_in;

/// Numbers a corner: its place, its way out, then three of its own: where it lies across its rock's beds, of the model's size; how light it is there;
/// how much of an edge it is with its side's own way out (`edged`).
pub const CORNER: usize = 9;
/// How far across a stone's model is, m: what its size is times.
pub const ACROSS: f64 = 1.0;
/// Triangles a form at the most, in full and at its middle level.
pub const FULL_MOST: usize = 3400;
pub const MIDDLE_MOST: usize = 800;
/// A mesh: its corners, `CORNER` numbers each; its triangles, three corners' each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub corners: Vec<f32>,
    pub triangles: Vec<u16>,
}
/// A form of a kind: its model, its middle level, its few faces; its shape as whoever walks meets it; how it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub full: Mesh,
    pub middle: Mesh,
    pub rough: Mesh,
    pub shape: super::shape::Shape,
    pub buried: f64,
    pub dip: f64,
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
fn left_at(p: V3, n: V3, (others, hides): (&[&Vec<Side>], &[[V3; 3]]), rays: &[V3; 40]) -> f64 {
    let u = unit(cross(n, if n[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let v = cross(n, u);
    // (No way goes to what lies all behind it.)
    let before: Vec<[V3; 3]> = hides.iter().filter(|f| f.iter().any(|c| dot(sub(*c, p), n) > 0.0)).copied().collect();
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
                if out <= into {
                    break;
                }
            }
            if out > into + 1e-4 {
                far = far.min(into);
            }
        }
        if !before.is_empty() {
            far = far.min(super::arches::met(p, way, &before));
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

/// A piece's skin, worn by weather, or as it broke, its edges drawn in.
fn skinned(p: &Piece, own: i32, fine: f64) -> Skin {
    if let Some(d) = &p.drawn {
        return d.skin.clone();
    }
    let mut sides = p.sides.clone();
    sides.push(Side { n: [0.0, -1.0, 0.0], d: SUNK + 0.12 });
    let faces = joined(&solid(&sides), 0.35 * p.rim + 0.008);
    let worn = p.wear > 0;
    let mut skin = skin_of(&faces, if worn { 0.0 } else { p.rim }, if worn { fine } else { 0.5 });
    if worn {
        weather(&mut skin, p.wear, p.rough, own);
        return skin;
    }
    // (Its edges drawn in a little, unevenly, and its sides never quite flat: as broken rock is.)
    for j in 0..skin.at.len() {
        let (q, e) = (skin.at[j], skin.edge[j]);
        let its = noise(mul(q, 4.3), own);
        skin.out[j] = unit(add(skin.out[j], mul([noise(mul(q, 2.3), 7), noise(mul(q, 2.3), 8), noise(mul(q, 2.3), 9)], 0.1)));
        skin.at[j] = sub(q, mul(skin.out[j], p.rim * e * e * (0.36 + 0.26 * its)));
    }
    skin
}
/// The same skin in so many triangles at the most, folded where it is flattest; its ways out from the faces round each corner, but across an edge.
fn folded(skin: &Skin, most: usize) -> Skin {
    let tris: Vec<u32> = skin.triangles.iter().flatten().map(|i| *i as u32).collect();
    let mut fold = Folder::new(skin.at.iter().flatten().copied().collect(), &tris, |_| 1.0);
    fold.down(0.004, most as f64);
    let (at, left) = fold.now();
    let place = |i: u32| -> V3 { core::array::from_fn(|k| at[3 * i as usize + k]) };
    let faces: Vec<[u32; 3]> = left.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let ways: Vec<V3> = faces.iter().map(|t| cross(sub(place(t[1]), place(t[0])), sub(place(t[2]), place(t[0])))).collect();
    let mut round: HashMap<u32, Vec<usize>> = HashMap::new();
    for (f, t) in faces.iter().enumerate() {
        for i in t {
            round.entry(*i).or_default().push(f);
        }
    }
    let mut out = Skin::default();
    let mut had: HashMap<(u32, [i32; 3]), usize> = HashMap::new();
    // (The sides there are; a triangle's is the one that lies most as it does.)
    let mut sides: Vec<V3> = Vec::new();
    for n in skin.side.iter().flatten() {
        if !sides.contains(n) {
            sides.push(*n);
        }
    }
    let mut again: HashMap<(usize, usize), usize> = HashMap::new();
    for (f, t) in faces.iter().enumerate() {
        let own = unit(ways[f]);
        let corner = t.map(|i| {
            let way = unit(round[&i].iter().filter(|o| dot(unit(ways[**o]), own) > 0.75).fold([0.0; 3], |sum, o| add(sum, ways[*o])));
            *had.entry((i, way.map(|v| (v * 24.0).round() as i32))).or_insert_with(|| {
                let p = place(i);
                // (How much of an edge it is: as the corner of the whole skin it is nearest.)
                let near = (0..skin.at.len()).fold((f64::INFINITY, 0), |best, j| {
                    let d = sub(skin.at[j], p);
                    let d = dot(d, d);
                    if d < best.0 { (d, j) } else { best }
                });
                // (Its triangle folded to nothing: as the whole skin was there.)
                out.corner(p, if way == [0.0; 3] { skin.out[near.1] } else { way }, skin.edge[near.1], None)
            })
        });
        let side = (0..sides.len()).max_by(|a, b| dot(sides[*a], own).total_cmp(&dot(sides[*b], own)));
        let Some(s) = side else {
            out.triangles.push(corner);
            continue;
        };
        // (Told by its first corner: one of its side's own already, one of none yet, or one more in the same place.)
        let is = |out: &Skin, of: Option<V3>| (0..3).find(|k| out.side[corner[*k]] == of);
        let k = is(&out, Some(sides[s])).or_else(|| is(&out, None)).unwrap_or(0);
        let mut first = corner[k];
        if out.side[first].is_some_and(|n| n != sides[s]) {
            first = *again.entry((first, s)).or_insert_with(|| {
                let (at, way, edge) = (out.at[first], out.out[first], out.edge[first]);
                out.corner(at, way, edge, None)
            });
        }
        out.side[first] = Some(sides[s]);
        out.triangles.push([first, corner[(k + 1) % 3], corner[(k + 2) % 3]]);
    }
    out
}

/// How much of an edge a corner is and its side's own way out, in one number the card reads whole (draw/shaders/stones/kinds.wgsl `stoneEdge_`, `stoneSide_`):
/// 8 bits each for how much, then for that way as a point of an eight-sided solid laid flat; a worn stone's, which has no sides, 0 there.
pub fn edged(edge: f64, side: Option<V3>) -> f64 {
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 254.0).round() + 1.0;
    let way = side.map_or(0.0, |n| {
        let all = n[0].abs() + n[1].abs() + n[2].abs();
        let (x, y) = (n[0] / all, n[1] / all);
        let turned = |a: f64, b: f64| (1.0 - b.abs()) * if a < 0.0 { -1.0 } else { 1.0 };
        let [u, v] = if n[2] < 0.0 { [turned(x, y), turned(y, x)] } else { [x, y] };
        byte(0.5 + 0.5 * u) + 256.0 * byte(0.5 + 0.5 * v)
    });
    (edge.clamp(0.0, 1.0) * 255.0).round() + 256.0 * way
}

/// What is told of a corner's light, and written: every skin's corners of a level, those of them its ground does not hide.
struct Lit<'a> {
    pieces: &'a [Piece],
    solids: &'a [Vec<Side>],
    hides: &'a [[V3; 3]],
    rays: [V3; 40],
}
impl Lit<'_> {
    /// How light a place of a piece is, its way out n: its ground's and its other pieces' shade, its own tone.
    fn at(&self, i: usize, p: V3, n: V3) -> f64 {
        let others: Vec<&Vec<Side>> = self.solids.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, s)| s).collect();
        (if p[1] < -SUNK { 0.5 } else { 0.56 + 0.46 * smooth(0.25, 0.95, left_at(add(p, mul(n, 0.012)), n, (&others, self.hides), &self.rays)) }) * self.pieces[i].tone
    }
    /// A level's corners and its triangles; where each piece's corners begin.
    fn told(&self, skins: &[Skin], light: &mut [Vec<Option<f64>>]) -> (Vec<f64>, Vec<u16>, Vec<usize>) {
        let (mut corners, mut triangles, mut starts) = (Vec::new(), Vec::new(), Vec::new());
        for (i, skin) in skins.iter().enumerate() {
            starts.push(corners.len() / CORNER);
            light[i].resize(skin.at.len(), None);
            let mut told: HashMap<usize, usize> = HashMap::new();
            for t in &skin.triangles {
                if t.iter().all(|j| skin.at[*j][1] < -SUNK) {
                    continue;
                }
                // (The first of the three tells its pixels their side: one of its own.)
                let first = (0..3).find(|k| skin.side[t[*k]].is_some()).unwrap_or(0);
                for j in &[t[first], t[(first + 1) % 3], t[(first + 2) % 3]] {
                    let k = *told.entry(*j).or_insert_with(|| {
                        let (k, at, out) = (corners.len() / CORNER, skin.at[*j], skin.out[*j]);
                        corners.extend(at);
                        corners.extend(out);
                        corners.push(dot(self.pieces[i].up, at));
                        corners.push(*light[i][*j].get_or_insert_with(|| self.at(i, at, out)));
                        corners.push(if self.pieces[i].wear > 0 { edged(0.35 * skin.edge[*j], None) } else { edged(skin.edge[*j], skin.side[*j]) });
                        k
                    });
                    triangles.push(k as u16);
                }
            }
        }
        (corners, triangles, starts)
    }
}
/// Made as much narrower as those of its corners need that stand out of its ball (made after it was fitted, between one over its ground and one under
/// it, by a little, near the ground), its heights as they are.
/// Its near mesh and its middle one alike: each by its own, a tower's middle one stood wider than its near one, and it was seen to change.
fn within_ball(meshes: [&mut [f64]; 2], (high, radius): (f64, f64)) {
    let mut narrow = 1f64;
    for c in meshes.iter().flat_map(|m| m.chunks_exact(CORNER)) {
        let (x, y, z) = (c[0], c[1].max(0.0), c[2]);
        if c[1] > -0.01 && length([x, y - high, z]) > radius {
            narrow = narrow.min(sqrt((radius * radius - (y - high) * (y - high)).max(0.0)) / length([x, z]));
        }
    }
    if narrow < 1.0 {
        for c in meshes.into_iter().flat_map(|m| m.chunks_exact_mut(CORNER)) {
            c[0] *= narrow;
            c[2] *= narrow;
        }
    }
}

/// A kind's form, the `nth`, made: its foot at y 0, what is deeper than `SUNK` left out; over its ground it fills its kind's ball.
pub fn form_of(k: &Stone, nth: usize) -> Form {
    let mut random = Stream::new(seed_in(k.seed, nth as u32 + 1), FORM);
    let Laid { pieces, buried, dip } = laid_out(k, nth, &mut random);
    let many = pieces.len();
    let ball = (k.ball.centre[1], k.ball.radius);
    let mut skins: Vec<Skin> = pieces.iter().enumerate().map(|(i, p)| skinned(p, (31 * nth + i) as i32 + (k.seed % 4096) as i32, match many { 1 => 0.15, 2..=5 => 0.2, _ => 0.26 })).collect();
    let (scale, from) = fitted(&skins, ball);
    let solids: Vec<Vec<Side>> = pieces.iter().map(|p| p.sides.iter().map(|s| Side { n: s.n, d: (s.d - dot(s.n, from)) * scale * if p.wear > 0 { 0.97 } else { 1.0 } }).collect()).collect();
    let hides: Vec<[V3; 3]> = pieces.iter().filter_map(|p| p.drawn.as_ref()).flat_map(|d| d.hides.iter()).map(|t| t.map(|p| mul(sub(p, from), scale))).collect();
    let lit = Lit { pieces: &pieces, solids: &solids, hides: &hides, rays: rays() };
    let mut light: Vec<Vec<Option<f64>>> = vec![Vec::new(); many];
    // (Finer where the light goes quickly, under a ledge or against another block: or its shade would run along whole triangles.)
    let least = if many > 6 { 0.3 } else if many > 3 { 0.2 } else { 0.1 };
    for (i, skin) in skins.iter_mut().enumerate() {
        for p in &mut skin.at {
            *p = mul(sub(*p, from), scale);
        }
        // (Told as fine as it needs.)
        if pieces[i].drawn.is_some() {
            continue;
        }
        let own = &mut light[i];
        let mut there = |s: &Skin, j: usize| {
            if own.len() <= j {
                own.resize(j + 1, None);
            }
            *own[j].get_or_insert_with(|| lit.at(i, s.at[j], s.out[j]))
        };
        split(skin, &mut |s, a, b| length(sub(s.at[a], s.at[b])) > least && (there(s, a) - there(s, b)).abs() > 0.15);
    }
    let whole: usize = skins.iter().map(|s| s.triangles.len()).sum();
    let middle: Vec<Skin> = skins.iter().map(|s| folded(s, (s.triangles.len() / 4).min(MIDDLE_MOST * s.triangles.len() / whole.max(1)))).collect();
    // (What is drawn as it is told has its edges by how it turns.)
    for (i, _) in pieces.iter().enumerate().filter(|(_, p)| p.drawn.is_some()) {
        // (Its light told once a place, however many edges meet there.)
        let (skin, of) = super::arches::creased(&skins[i]);
        let own: Vec<f64> = skins[i].at.iter().zip(&skins[i].out).map(|(p, n)| lit.at(i, *p, *n)).collect();
        (skins[i], light[i]) = (skin, of.into_iter().map(|j| Some(own[j])).collect());
    }
    let (mut corners, triangles, starts) = lit.told(&skins, &mut light);
    let (mut fewer, fewer_triangles, _) = lit.told(&middle, &mut vec![Vec::new(); many]);
    within_ball([&mut corners, &mut fewer], ball);
    let stands = pieces.iter().any(|p| p.drawn.is_some());
    let mut shape = super::shape::shape_of(&corners, &triangles, &starts, ball.1);
    if stands {
        shape.opened(&corners, &triangles, starts.get(1).copied());
    }
    let mesh = |c: Vec<f64>, triangles| Mesh { corners: c.into_iter().map(|v| v as f32).collect(), triangles };
    let full = mesh(corners, triangles);
    // (What one sees through throws a shadow one sees through.)
    let rough = if stands { few_of(&hides) } else { rough_mesh(&full, ball) };
    Form { rough, full, middle: mesh(fewer, fewer_triangles), shape, buried, dip }
}

/// The few faces a rock one sees through hides light with, as a mesh, for the sun's far shadows.
fn few_of(hides: &[[V3; 3]]) -> Mesh {
    let corners = hides.iter().flat_map(|t| {
        let way = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])));
        let way = if way == [0.0; 3] { [0.0, 1.0, 0.0] } else { way };
        t.iter().flat_map(move |p| p.iter().copied().chain(way).chain([0.0, 1.0, 0.0]).collect::<Vec<f64>>()).collect::<Vec<f64>>()
    });
    Mesh { corners: corners.map(|v| v as f32).collect(), triangles: (0..3 * hides.len() as u16).collect() }
}
/// A rock in as few faces as its outline takes, for the sun's far shadows: the flat sides that just hold it, from some ways round it; what of their
/// corners stands out of its ball drawn in.
fn rough_mesh(full: &Mesh, (high, radius): (f64, f64)) -> Mesh {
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
    let held = joined(&solid(&most), 0.05);
    let mut out: Vec<f32> = Vec::new();
    for (n, round) in &held.faces {
        for i in 1..round.len() - 1 {
            for p in [round[0], round[i], round[i + 1]] {
                let q = sub(held.kept[p], [0.0, high, 0.0]);
                out.extend(add(mul(q, ((radius + 0.04) / length(q)).min(1.0)), [0.0, high, 0.0]).map(|v| v as f32));
                out.extend(n.map(|v| v as f32));
                out.extend([0.0, 1.0, 0.0]);
            }
        }
    }
    let triangles = (0..(out.len() / CORNER) as u16).collect();
    Mesh { corners: out, triangles }
}
