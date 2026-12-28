use base::sums;

use super::crew::Crew;

/// A way from a planet's middle, in its own frame, its axis up (or any three numbers).
pub type V3 = [f64; 3];

pub const RAD: f64 = core::f64::consts::PI / 180.0;
/// Numbers a cell of `GlobeMap::cells`: its height, its warmth, its rain, how mountainous.
pub const CHANNELS: usize = 4;

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// `Math.hypot` as the JavaScript of today's game works it out: every way on the map goes by it, and a cell's neighbour hangs on its last bit.
pub fn long<const N: usize>(v: [f64; N]) -> f64 {
    let most = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if most == 0.0 {
        return 0.0;
    }
    let (mut sum, mut lost) = (0.0, 0.0);
    for x in v {
        let x = x.abs() / most;
        let more = x * x - lost;
        let now = sum + more;
        lost = (now - sum) - more;
        sum = now;
    }
    sums::sqrt(sum) * most
}
pub fn unit(v: V3) -> V3 {
    let n = match long(v) {
        0.0 => 1.0,
        n => n,
    };
    [v[0] / n, v[1] / n, v[2] / n]
}
pub fn bell(v: f64, width: f64) -> f64 {
    sums::exp(-(v * v) / (width * width))
}
/// The angle between two ways.
pub fn angle(a: V3, b: V3) -> f64 {
    sums::acos(dot(a, b).min(1.0).max(-1.0))
}

pub fn face_way(face: usize, s: f64, t: f64) -> V3 {
    unit(face_point(face, s, t))
}
pub fn face_point(face: usize, s: f64, t: f64) -> V3 {
    on_cube(face, 2.0 * s - 1.0, 2.0 * t - 1.0)
}
fn on_cube(face: usize, a: f64, b: f64) -> V3 {
    match face {
        0 => [1.0, -b, -a],
        1 => [-1.0, -b, a],
        2 => [a, 1.0, b],
        3 => [a, -1.0, -b],
        4 => [a, -b, 1.0],
        _ => [-a, -b, -1.0],
    }
}
/// And back: which face, where on it.
pub fn way_face(d: V3) -> (usize, f64, f64) {
    let [x, y, z] = d;
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    let (face, sc, tc, ma) = if ax >= ay && ax >= az {
        if x > 0.0 { (0, -z, -y, ax) } else { (1, z, -y, ax) }
    } else if ay >= az {
        if y > 0.0 { (2, x, z, ay) } else { (3, x, -z, ay) }
    } else if z > 0.0 {
        (4, x, -y, az)
    } else {
        (5, -x, -y, az)
    };
    (face, (sc / ma + 1.0) / 2.0, (tc / ma + 1.0) / 2.0)
}
/// The cell a way of any length is in, of a map of `size` cells a face's side.
pub fn cell_of(d: V3, size: usize) -> usize {
    let (face, s, t) = way_face(d);
    let at = |v: f64| ((v * size as f64) as usize).min(size - 1);
    (face * size + at(t)) * size + at(s)
}
/// A face's cell (i, j), or one just past its edges: the next face's cell there.
pub fn cell_around(face: usize, i: i32, j: i32, size: usize) -> usize {
    let n = size as i32;
    if i >= 0 && j >= 0 && i < n && j < n {
        return (face * size + j as usize) * size + i as usize;
    }
    let at = |k: i32| (2.0 * (f64::from(k) + 0.5)) / size as f64 - 1.0;
    cell_of(on_cube(face, at(i), at(j)), size)
}

/// How far aside a map is read: a noise of so many m, by so much of the way.
pub struct Warp {
    pub size: f64,
    pub by: f64,
}
/// (By 0.03, some 114 km either way over 260, whole valleys were squashed to a third of their width and drawn out into combs. The rules have it as
/// `ASIDE_`, `rules/made/globe.wgsl`.)
pub const WARP: Warp = Warp { size: 260_000.0, by: 0.01 };
/// The way d read so far aside, so that its cells' edges never run straight.
pub fn aside(d: V3, radius_km: f64) -> V3 {
    let k = (radius_km * 1000.0) / WARP.size;
    let [x, y, z] = [d[0] * k, d[1] * k, d[2] * k];
    unit([
        d[0] + WARP.by * (noise3(x, y, z, 72) - 0.5),
        d[1] + WARP.by * (noise3(x + 7.0, y + 7.0, z + 7.0, 73) - 0.5),
        d[2] + WARP.by * (noise3(x + 15.0, y + 15.0, z + 15.0, 74) - 0.5),
    ])
}
/// And back: the place of the planet whose land is read at the way q of its map, to a few metres. What its map alone tells (a cell's middle, a river's way through
/// it, a lake) is so far from where it is drawn: up to some 30 km on the Earth.
pub fn laid(q: V3, radius_km: f64) -> V3 {
    (0..12).fold(q, |d, _| {
        let read = aside(d, radius_km);
        unit(core::array::from_fn(|k| q[k] + d[k] - read[k]))
    })
}

/// The four cells round a way, and how far between them it is.
pub struct Around {
    pub cells: [usize; 4],
    pub u: f64,
    pub v: f64,
}
pub fn around(size: usize, d: V3) -> Around {
    let (face, s, t) = way_face(d);
    let (x, y) = (s * size as f64 - 0.5, t * size as f64 - 0.5);
    let (i, j) = (x.floor(), y.floor());
    let (a, b) = (i as i32, j as i32);
    let at = |i, j| cell_around(face, i, j, size);
    Around { cells: [at(a, b), at(a + 1, b), at(a, b + 1), at(a + 1, b + 1)], u: x - i, v: y - j }
}
impl Around {
    /// What each of the four holds, told between them.
    pub fn mix(&self, of: impl Fn(usize) -> f64) -> f64 {
        let ([a, b, c, e], u, v) = (self.cells, self.u, self.v);
        (of(a) * (1.0 - u) + of(b) * u) * (1.0 - v) + (of(c) * (1.0 - u) + of(e) * u) * v
    }
}
/// A map's numbers the way d, between its cells, kept in 32 bits.
pub fn map_at(cells: &[f32], size: usize, d: V3) -> [f32; CHANNELS] {
    let a = around(size, d);
    core::array::from_fn(|k| a.mix(|c| f64::from(cells[c * CHANNELS + k])) as f32)
}
/// The same of a list of one number a cell.
pub fn one_at(values: &[f32], size: usize, d: V3) -> f64 {
    around(size, d).mix(|c| f64::from(values[c]))
}
/// How much of a lake there is the way d, its level (m: the lakes' own cells' alone, so that it lies level all over), and how much of its sea's level.
pub fn lake_at(lakes: &[f32], surface: &[f32], size: usize, d: V3) -> (f64, f64, f64) {
    let a = around(size, d);
    let (mut share, mut level, mut sea) = (0.0, 0.0, 0.0);
    for (k, c) in a.cells.into_iter().enumerate() {
        let by = (if k & 1 == 1 { a.u } else { 1.0 - a.u }) * (if k >> 1 == 1 { a.v } else { 1.0 - a.v });
        let (lake, high) = (f64::from(lakes[c]), f64::from(surface[c]));
        let w = by * lake;
        share += w;
        level += w * high;
        if lake == 0.0 && high >= 0.0 {
            sea += by;
        }
    }
    (share, if share > 0.0 { level / share } else { 0.0 }, sea)
}

/// Each cell's neighbours, 8 a cell (-1: none), across the cube's faces too.
pub fn neighbours_of(size: usize, crew: Crew<'_>) -> Vec<i32> {
    let of = |c: usize| {
        let (i, j, f) = (c % size, c / size % size, c / size / size);
        let (mut mine, mut k) = ([-1; 8], 0);
        for dj in [-1.0, 0.0, 1.0] {
            for di in [-1.0, 0.0, 1.0] {
                if di == 0.0 && dj == 0.0 {
                    continue;
                }
                // (Off its face, the face's plane goes on: the way there is on the next face.)
                let b = cell_of(face_way(f, (i as f64 + 0.5 + di) / size as f64, (j as f64 + 0.5 + dj) / size as f64), size);
                if b != c && !mine[..k].contains(&(b as i32)) {
                    mine[k] = b as i32;
                    k += 1;
                }
            }
        }
        mine
    };
    crew.fill(6 * size * size, of).into_flattened()
}
/// A cell's neighbours, those there are, in their order.
pub fn beside(neighbours: &[i32], c: usize) -> impl Iterator<Item = usize> + '_ {
    neighbours[c * 8..c * 8 + 8].iter().filter(|b| **b >= 0).map(|b| *b as usize)
}

/// The cells of a map and what all its steps ask of them: their middles, their share of the sphere, who is beside whom.
pub struct Grid {
    pub size: usize,
    pub ways: Vec<V3>,
    pub areas: Vec<f32>,
    /// The areas' sum.
    pub total: f64,
    pub neighbours: Vec<i32>,
}
impl Grid {
    pub fn new(size: usize, crew: Crew<'_>) -> Grid {
        let n = size * size * 6;
        let at = |k: usize| (k as f64 + 0.5) / size as f64;
        let ways = crew.fill(n, |c| face_way(c / size / size, at(c % size), at(c / size % size)));
        let of = |k: usize| (2.0 * (k as f64 + 0.5)) / size as f64 - 1.0;
        let areas: Vec<f32> = crew.fill(n, |c| {
            let (a, b) = (of(c % size), of(c / size % size));
            (1.0 / sums::pow(1.0 + a * a + b * b, 1.5)) as f32
        });
        Grid { size, ways, total: total(&areas), areas, neighbours: neighbours_of(size, crew) }
    }
    pub fn len(&self) -> usize {
        self.ways.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ways.is_empty()
    }
    pub fn area(&self, c: usize) -> f64 {
        f64::from(self.areas[c])
    }
    /// The angle between two cells' middles.
    pub fn angle(&self, a: usize, b: usize) -> f64 {
        angle(self.ways[a], self.ways[b])
    }
}
pub fn total(values: &[f32]) -> f64 {
    values.iter().fold(0.0, |s, v| s + f64::from(*v))
}

pub fn hash3(x: i32, y: i32, z: i32, n: i32) -> f64 {
    f64::from(base::stream::cell(x, y, z, n)) / 4_294_967_296.0
}
/// Soft noise in space, 0 to 1 (the rules of land have the same, in 32 bits).
pub fn noise3(x: f64, y: f64, z: f64, n: i32) -> f64 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let ease = |u: f64| u * u * (3.0 - 2.0 * u);
    let (u, v, w) = (ease(x - fx), ease(y - fy), ease(z - fz));
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let side = |j: i32, k: i32| hash3(ix, iy + j, iz + k, n) * (1.0 - u) + hash3(ix + 1, iy + j, iz + k, n) * u;
    let (a, b, c, e) = (side(0, 0), side(1, 0), side(0, 1), side(1, 1));
    (a * (1.0 - v) + b * v) * (1.0 - w) + (c * (1.0 - v) + e * v) * w
}

/// Each finer size's own turn about the planet's middle, so that no noise lines up with the cube's faces nor with the next.
#[derive(Clone, Debug)]
pub struct Turns(pub [[f64; 9]; 24]);
impl Default for Turns {
    fn default() -> Turns {
        Turns(core::array::from_fn(|i| {
            let i = i as f64;
            let [ax, ay, az] = [sums::sin(2.1 * i + 0.4), sums::cos(1.3 * i + 1.1), sums::sin(0.7 * i + 2.3)];
            let l = long([ax, ay, az]);
            let [x, y, z] = [ax / l, ay / l, az / l];
            let t = 0.6 + 0.37 * i;
            let (c, s, k) = (sums::cos(t), sums::sin(t), 1.0 - sums::cos(t));
            let (p, q, r) = (
                [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
                [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
                [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
            );
            [p[0], p[1], p[2], q[0], q[1], q[2], r[0], r[1], r[2]]
        }))
    }
}
impl Turns {
    pub fn of(&self, i: usize) -> &[f64; 9] {
        &self.0[i % self.0.len()]
    }
    pub fn turned(&self, d: V3, i: usize) -> V3 {
        let m = self.of(i);
        [m[0] * d[0] + m[1] * d[1] + m[2] * d[2], m[3] * d[0] + m[4] * d[1] + m[5] * d[2], m[6] * d[0] + m[7] * d[1] + m[8] * d[2]]
    }
    /// And back.
    pub fn back(&self, q: V3, i: usize) -> V3 {
        let m = self.of(i);
        [m[0] * q[0] + m[3] * q[1] + m[6] * q[2], m[1] * q[0] + m[4] * q[1] + m[7] * q[2], m[2] * q[0] + m[5] * q[1] + m[8] * q[2]]
    }
}

/// Soft noise over the sphere: how many sizes from a radius over `k`, each half the last, its salt, and how many sizes finer (about their mean).
#[derive(Clone, Copy)]
pub struct Soft {
    pub k: f64,
    pub octaves: usize,
    pub salt: i32,
    pub finer: usize,
}
pub fn fbm(turns: &Turns, d: V3, s: Soft) -> f64 {
    let (mut sum, mut a, mut all, mut k) = (0.0, 1.0, 0.0, s.k);
    for i in 0..s.octaves + s.finer {
        // (The finer sizes each turned its own way: square to the cube's faces, a flat coast followed them.)
        let p = if i < s.octaves { d } else { turns.turned(d, i) };
        let o = i as f64;
        let v = noise3(p[0] * k + 17.1 * o, p[1] * k + 3.3, p[2] * k - 9.7 * o, s.salt + i as i32);
        if i < s.octaves {
            sum += a * v;
            all += a;
        } else {
            sum += a * (v - 0.5);
        }
        k *= 2.03;
        a *= 0.5;
    }
    sum / all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cell_has_its_neighbours() {
        let n = neighbours_of(8, Crew(None));
        for c in 0..6 * 64 {
            let mine: Vec<usize> = beside(&n, c).collect();
            assert!(mine.len() >= 7 && mine.iter().all(|b| *b != c), "cell {c}");
        }
    }

    #[test]
    fn a_way_is_back_where_it_was() {
        for c in 0..600u32 {
            let (f, s, t) = (c as usize % 6, f64::from(c % 25) / 25.0 + 0.01, f64::from(c % 24) / 24.0 + 0.01);
            let (g, a, b) = way_face(face_way(f, s, t));
            assert!(g == f && (a - s).abs() < 1e-12 && (b - t).abs() < 1e-12);
        }
    }
}
