//! A solid's skin: each side flat but for a rim along its edges, where it turns softly into the next; no triangle's edge too long; then worn by
//! weather, or its broken edges drawn in.
use std::collections::HashMap;

use base::sums::{acos, length};

use super::solid::Joined;
use super::{V3, add, cross, dot, mix, mul, sub, unit};

/// A mesh: each corner's place, its way out, how much of an edge it is (1: on it; 0: within a side), the way out of the side it is of (none: on an edge,
/// two sides' own); its triangles, each with a corner of its side's own at least.
#[derive(Clone, Debug, Default)]
pub struct Skin {
    pub at: Vec<V3>,
    pub out: Vec<V3>,
    pub edge: Vec<f64>,
    pub side: Vec<Option<V3>>,
    pub triangles: Vec<[usize; 3]>,
}
impl Skin {
    pub fn corner(&mut self, at: V3, out: V3, edge: f64, side: Option<V3>) -> usize {
        self.edge.push(edge);
        self.side.push(side);
        self.out.push(out);
        self.at.push(at);
        self.at.len() - 1
    }
}

/// A face's corners so far in from its edges; as far as it has room.
fn inset(round: &[V3], n: V3, wide: f64) -> Vec<V3> {
    let all = round.len();
    let mut w = wide;
    while w > wide / 40.0 {
        let ways: Vec<V3> = (0..all).map(|i| unit(cross(n, sub(round[(i + 1) % all], round[i])))).collect();
        let moved: Vec<V3> = (0..all)
            .map(|i| {
                let (a, b) = (ways[(i + all - 1) % all], ways[i]);
                add(round[i], mul(add(a, b), w / (1.0 + dot(a, b)).max(0.15)))
            })
            .collect();
        if (0..all).all(|i| dot(sub(moved[(i + 1) % all], moved[i]), sub(round[(i + 1) % all], round[i])) > 0.0) {
            return moved;
        }
        w *= 0.62;
    }
    let middle = mul(round.iter().fold([0.0; 3], |sum, p| add(sum, *p)), 1.0 / all as f64);
    round.iter().map(|p| mix(*p, middle, 0.45)).collect()
}

/// What a corner shared by several faces is known by: a corner of the solid, or a point of an edge near one of its ends (from it, to the other).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Shared {
    Corner(usize),
    Along(usize, usize),
}

/// A solid's skin: each side flat but for a rim `rim` wide along its edges (none: 0, its edges as they are); no triangle's edge longer than `fine`.
pub fn skin_of(solid: &Joined, rim: f64, fine: f64) -> Skin {
    let mut skin = Skin::default();
    // (Along an edge its way out is the mean of its two sides', but for the last of it before each end.)
    let mut ids: HashMap<Shared, usize> = HashMap::new();
    let mut made: Vec<usize> = Vec::new();
    fn shared(skin: &mut Skin, ids: &mut HashMap<Shared, usize>, made: &mut Vec<usize>, key: Shared, p: V3, way: V3) -> usize {
        let id = *ids.entry(key).or_insert_with(|| {
            let id = skin.corner(p, [0.0; 3], 1.0, None);
            made.push(id);
            id
        });
        skin.out[id] = add(skin.out[id], way);
        id
    }
    for (n, round) in &solid.faces {
        let (n, all) = (*n, round.len());
        let places: Vec<V3> = round.iter().map(|k| solid.kept[*k]).collect();
        let outer: Vec<usize> = (0..all)
            .map(|i| {
                let p = places[i];
                let (a, b) = (unit(sub(places[(i + all - 1) % all], p)), unit(sub(places[(i + 1) % all], p)));
                shared(&mut skin, &mut ids, &mut made, Shared::Corner(round[i]), p, mul(n, acos(dot(a, b).min(1.0).max(-1.0))))
            })
            .collect();
        let inside = if rim > 0.0 { inset(&places, n, rim) } else { places.clone() };
        let inner: Vec<usize> = if rim > 0.0 { inside.iter().map(|p| skin.corner(*p, n, 0.0, Some(n))).collect() } else { outer.clone() };
        let middle = skin.corner(mul(inside.iter().fold([0.0; 3], |sum, p| add(sum, *p)), 1.0 / all as f64), n, 0.0, Some(n));
        for i in 0..all {
            let j = (i + 1) % all;
            if rim > 0.0 {
                let (o, p) = (outer[i], outer[j]);
                let near = (1.2 * rim / length(sub(places[j], places[i]))).min(0.3);
                let (from, to) = (mix(skin.at[o], skin.at[p], near), mix(skin.at[p], skin.at[o], near));
                let a = shared(&mut skin, &mut ids, &mut made, Shared::Along(o, p), from, n);
                let b = shared(&mut skin, &mut ids, &mut made, Shared::Along(p, o), to, n);
                skin.triangles.extend([[o, a, inner[i]], [a, b, inner[j]], [a, inner[j], inner[i]], [b, p, inner[j]]]);
            }
            skin.triangles.push([middle, inner[i], inner[j]]);
        }
    }
    for id in made {
        skin.out[id] = unit(skin.out[id]);
    }
    split(&mut skin, &mut |s, a, b| length(sub(s.at[a], s.at[b])) > fine);
    skin
}

/// Every edge that is too long (`long`, its two corners') cut in two, over and over, the triangles either side of it alike.
pub fn split(skin: &mut Skin, long: &mut dyn FnMut(&Skin, usize, usize) -> bool) {
    for _ in 0..7 {
        let mut halves: HashMap<(usize, usize), usize> = HashMap::new();
        let mut half = |skin: &mut Skin, a: usize, b: usize| -> Option<usize> {
            let key = (a.min(b), a.max(b));
            if let Some(had) = halves.get(&key) {
                return Some(*had);
            }
            if !long(skin, a, b) {
                return None;
            }
            let (out, edge, at) = (unit(add(skin.out[a], skin.out[b])), (skin.edge[a] + skin.edge[b]) / 2.0, mix(skin.at[a], skin.at[b], 0.5));
            let id = skin.corner(at, out, edge, skin.side[a].or(skin.side[b]));
            halves.insert(key, id);
            Some(id)
        };
        let was = std::mem::take(&mut skin.triangles);
        let mut now = Vec::with_capacity(was.len());
        for [a, b, c] in was {
            let (x, y, z) = (half(skin, a, b), half(skin, b, c), half(skin, c, a));
            let turned = |skin: &Skin, p: usize, q: usize, r: usize, pq: Option<usize>, qr: Option<usize>| -> Vec<[usize; 3]> {
                match (pq, qr) {
                    (None, _) => vec![[p, q, r]],
                    (Some(pq), None) => vec![[p, pq, r], [pq, q, r]],
                    (Some(pq), Some(qr)) => {
                        if length(sub(skin.at[p], skin.at[qr])) < length(sub(skin.at[pq], skin.at[r])) {
                            vec![[pq, q, qr], [p, pq, qr], [p, qr, r]]
                        } else {
                            vec![[pq, q, qr], [p, pq, r], [pq, qr, r]]
                        }
                    }
                }
            };
            let more = match (x, y, z) {
                (Some(x), Some(y), Some(z)) => vec![[a, x, z], [b, y, x], [c, z, y], [x, y, z]],
                (Some(_), _, None) => turned(skin, a, b, c, x, y),
                (_, Some(_), _) => turned(skin, b, c, a, y, z),
                (_, _, None) => vec![[a, b, c]],
                _ => turned(skin, c, a, b, z, x),
            };
            now.extend(more);
        }
        skin.triangles = now;
        if halves.is_empty() {
            return;
        }
    }
}

/// Soft noise in space, -1 to 1.
pub fn noise(p: V3, n: i32) -> f64 {
    let cell = p.map(f64::floor);
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let [u, v, w]: [f64; 3] = core::array::from_fn(|i| ease(p[i] - cell[i]));
    let whole = |v: f64, more: u32| ((v + f64::from(more)) as i64 as i32).cast_unsigned();
    let mut sum = 0.0;
    for c in 0..8u32 {
        let mut h = whole(cell[0], c & 1).wrapping_mul(374_761_393) ^ whole(cell[1], (c >> 1) & 1).wrapping_mul(668_265_263) ^ whole(cell[2], c >> 2).wrapping_mul(2_246_822_519) ^ n.cast_unsigned().wrapping_mul(1_274_126_177);
        h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
        let part = |on: u32, t: f64| if c & on != 0 { t } else { 1.0 - t };
        sum += f64::from(h ^ (h >> 16)) / 4_294_967_296.0 * part(1, u) * part(2, v) * part(4, w);
    }
    2.0 * sum - 1.0
}

/// Each corner's way out, from the triangles round it.
pub(super) fn ways_of(skin: &Skin) -> Vec<V3> {
    let mut ways = vec![[0.0; 3]; skin.at.len()];
    for t in &skin.triangles {
        let n = cross(sub(skin.at[t[1]], skin.at[t[0]]), sub(skin.at[t[2]], skin.at[t[0]]));
        for i in t {
            ways[*i] = add(ways[*i], n);
        }
    }
    // (Where it is folded flat its faces undo one another: up.)
    ways.into_iter().map(|n| if length(n) < 1e-12 { [0.0, 1.0, 0.0] } else { unit(n) }).collect()
}

/// Worn by weather: each corner drawn to the middle of those round it, `rounds` times (a corner of the block goes fastest, an edge next, a side
/// hardly), then uneven.
pub fn weather(skin: &mut Skin, rounds: u32, rough: f64, own: i32) {
    // (As big as it was, after: what it stands on or against it still touches.)
    let box_of = |at: &[V3]| -> [[f64; 2]; 3] { core::array::from_fn(|k| at.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])])) };
    let whole = box_of(&skin.at);
    // (Those round each, in the order they are first met: their sum is taken in it.)
    let mut round: Vec<Vec<usize>> = vec![Vec::new(); skin.at.len()];
    let mut met = |of: usize, other: usize| {
        if !round[of].contains(&other) {
            round[of].push(other);
        }
    };
    for [a, b, c] in skin.triangles.iter().copied() {
        for (of, other) in [(a, b), (a, c), (b, c), (b, a), (c, a), (c, b)] {
            met(of, other);
        }
    }
    for _ in 0..rounds {
        let was = std::mem::take(&mut skin.at);
        skin.at = was
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let sum = round[i].iter().fold([0.0; 3], |sum, j| add(sum, was[*j]));
                if round[i].is_empty() { *p } else { mix(*p, mul(sum, 1.0 / round[i].len() as f64), 0.6) }
            })
            .collect();
    }
    let worn = box_of(&skin.at);
    for p in &mut skin.at {
        *p = core::array::from_fn(|k| whole[k][0] + ((p[k] - worn[k][0]) / (worn[k][1] - worn[k][0])) * (whole[k][1] - whole[k][0]));
    }
    let ways = ways_of(skin);
    for (p, way) in skin.at.iter_mut().zip(&ways) {
        *p = add(*p, mul(*way, rough * (noise(mul(*p, 2.6), own) + 0.4 * noise(mul(*p, 6.1), own + 1))));
    }
    skin.out = ways_of(skin);
}
