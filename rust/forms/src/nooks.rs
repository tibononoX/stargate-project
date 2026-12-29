//! How open each place by a thing is to the light all round (the owner, 2026-12-29: "Can you bake some ambient occlusion in the ship's textures, inside and out?"): worked out once from its own
//! triangles, on a grid of places round it, and read by its surfaces wherever they are drawn (`draw/shaders/nooks.wgsl`). At each place, how much is open the six ways of the thing's own frame: a
//! surface reads the three it is turned to, so that nothing of what is behind it is in it, however thin it is. What stands in the way counts the less the further it is, by its field's own
//! length. A triangle stands in the way from the side it is seen from alone, as the card draws it: no surface shades itself. Pure.
use crate::jumper::V3;
use crate::jumper::mesh::{cross, dot, mul, sub};
use base::sums::length;

/// Three corners of a triangle, wound as it is seen from.
pub type Tri = [V3; 3];

/// A grid of places: its least corner, how far apart they are, m, how many each way, and how many more over those it is worked out with, for what stands there; from how far off a thing counts for a third
/// of what it does by it, m; whether what is on the one side of the ship's middle is on the other too (its places are told for x from `at` up alone, `size` with it, that a whole number of cells from the middle); whether its least height is the ground, that
/// is itself as dark as little light gets to it. Where it is in the picture it shares: the first of its slices across, the first of its rows up.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub at: V3,
    pub cell: f64,
    pub size: [usize; 3],
    pub over: usize,
    pub fades: f64,
    pub mirrored: bool,
    pub grounded: bool,
    pub laid: [usize; 2],
}
/// A field worked out, four bytes a place, x first, then y, then z: how open it is towards +x, +y and +z, and how much of the light off the ground is left there by what stands over that; then the same
/// towards -x, -y and -z.
pub struct Open {
    pub ahead: Vec<[u8; 4]>,
    pub back: Vec<[u8; 4]>,
}

/// So many directions a face of a cube, each way: ninety-six in all, the same whichever way one is turned. (An even number: with one in the middle, those that go just along a straight wall, half of which it hides, would all miss it.)
const EACH: usize = 4;
/// How much more a surface stands in the way than it covers of the places it is by: it is laid on those either side of it.
const LAID: f64 = 1.8;

/// The grid as it is worked out, all of it, its two sides both.
struct Grid {
    at: V3,
    cell: f64,
    n: [usize; 3],
    /// The first of its places across that is told.
    from: usize,
}
impl Grid {
    fn of(f: &Field) -> Grid {
        let [x, y, z] = [f.size[0], f.size[1] + f.over, f.size[2]];
        if !f.mirrored {
            return Grid { at: f.at, cell: f.cell, n: [x, y, z], from: 0 };
        }
        // (All of it from the one side to the other, what is told of it beginning so many places from the middle.)
        let inner = (f.at[0] / f.cell).round() as usize;
        let half = inner + x;
        Grid { at: [-(half as f64) * f.cell, f.at[1], f.at[2]], cell: f.cell, n: [2 * half, y, z], from: half + inner }
    }
    fn many(&self) -> usize {
        self.n.iter().product()
    }
    /// From one place to the next each way.
    fn steps(&self) -> [usize; 3] {
        [1, self.n[0], self.n[0] * self.n[1]]
    }
}
/// What of a surface is at a place, by which of the six ways it faces most: its area by its way out, m².
type Faces = [[f32; 3]; 6];
/// What stands at the places anything does: which, how much of it in all, and how much of it the place itself is before.
struct Stands {
    places: Vec<u32>,
    faces: Vec<Faces>,
    before: Vec<Faces>,
}
const NONE: u32 = u32::MAX;

/// Which of the six ways one is most: x, y, z, then the same back.
fn most(n: V3) -> usize {
    let k = (0..3).fold(0, |m, k| if n[k].abs() > n[m].abs() { k } else { m });
    if n[k] < 0.0 { k + 3 } else { k }
}
impl Stands {
    fn of(g: &Grid, triangles: impl Iterator<Item = Tri>) -> Stands {
        let mut which = vec![NONE; g.many()];
        let mut all = Stands { places: Vec::new(), faces: Vec::new(), before: Vec::new() };
        for t in triangles {
            all.lay(g, &mut which, t);
        }
        all
    }
    /// A triangle laid on the places by it, in pieces half as wide as those are apart.
    fn lay(&mut self, g: &Grid, which: &mut [u32], [a, b, c]: Tri) {
        let (u, v) = (sub(b, a), sub(c, a));
        let n = mul(cross(u, v), 0.5);
        if length(n) < 1e-12 {
            return;
        }
        let long = length(u).max(length(v)).max(length(sub(c, b)));
        let pieces = (long / (0.5 * g.cell)).ceil().clamp(1.0, 400.0) as usize;
        let (each, side) = (mul(n, 1.0 / (pieces * pieces) as f64), most(n));
        let one = 1.0 / pieces as f64;
        for i in 0..pieces {
            for j in 0..pieces - i {
                for third in &[1.0 / 3.0, 2.0 / 3.0][..if j + 1 < pieces - i { 2 } else { 1 }] {
                    let (s, t) = ((i as f64 + third) * one, (j as f64 + third) * one);
                    self.point(g, which, [0, 1, 2].map(|k| a[k] + u[k] * s + v[k] * t), each, side);
                }
            }
        }
    }
    /// A piece of one shared between the eight places round it.
    fn point(&mut self, g: &Grid, which: &mut [u32], p: V3, n: V3, side: usize) {
        let q = [0, 1, 2].map(|k| (p[k] - g.at[k]) / g.cell - 0.5);
        let low = q.map(f64::floor);
        let steps = g.steps();
        for corner in 0..8usize {
            let (mut at, mut share, mut off_it) = (0usize, 1.0, 0.0);
            for k in 0..3 {
                let up = (corner >> k) & 1;
                let i = low[k] + up as f64;
                off_it += n[k] * (i - q[k]);
                if i < 0.0 || i >= g.n[k] as f64 {
                    share = 0.0;
                    break;
                }
                let off = q[k] - low[k];
                share *= if up == 1 { off } else { 1.0 - off };
                at += i as usize * steps[k];
            }
            if share < 1e-3 {
                continue;
            }
            if which[at] == NONE {
                which[at] = self.places.len() as u32;
                self.places.push(at as u32);
                self.faces.push([[0.0; 3]; 6]);
                self.before.push([[0.0; 3]; 6]);
            }
            let all = [&mut self.faces, &mut self.before];
            for to in all.into_iter().take(if off_it >= 0.0 { 2 } else { 1 }) {
                let to = &mut to[which[at] as usize][side];
                (0..3).for_each(|k| to[k] += (n[k] * share) as f32);
            }
        }
    }
}

/// A way one looks: which of the three it goes most, how much of all there is to see it stands for.
struct Way {
    d: V3,
    most: usize,
    share: f64,
}
fn ways() -> Vec<Way> {
    let at = |k: usize| (2 * k + 1) as f64 / EACH as f64 - 1.0;
    let mut all = Vec::with_capacity(6 * EACH * EACH);
    for side in 0..6 {
        for i in 0..EACH {
            for j in 0..EACH {
                let (axis, on) = (side % 3, if side < 3 { 1.0 } else { -1.0 });
                let mut d = [0.0; 3];
                (d[axis], d[(axis + 1) % 3], d[(axis + 2) % 3]) = (on, at(i), at(j));
                let far = length(d);
                all.push(Way { d: mul(d, 1.0 / far), most: axis, share: far.powi(-3) });
            }
        }
    }
    all
}
/// How much is hidden from each told place of what it would see: each of the six ways, then the ground's own light; how much of each there is in all.
struct Hidden {
    sums: [Vec<f32>; 7],
    whole: [f64; 7],
}
/// Where the light off the ground is summed.
const OFF_GROUND: usize = 6;

/// The grid as it is looked through along one of its three ways, slice after slice: that way, then the two in a slice, of which places go along the first; how many each way; which of each are told.
struct Along {
    m: usize,
    u: usize,
    v: usize,
    n: [usize; 3],
    from: usize,
    told: [usize; 3],
}
impl Along {
    fn of(g: &Grid, told: [usize; 3], m: usize) -> Along {
        let [u, v] = [[1, 2], [0, 2], [0, 1]][m];
        Along { m, u, v, n: g.n, from: g.from, told }
    }
    /// The told places of one of the three.
    fn told(&self, k: usize) -> core::ops::Range<usize> {
        let first = if k == 0 { self.from } else { 0 };
        first..first + self.told[k]
    }
    /// The places anything stands at, in this order.
    fn places(&self, g: &Grid, stands: &Stands) -> Vec<u32> {
        let [_, y, z] = g.steps();
        let (nu, nv) = (self.n[self.u], self.n[self.v]);
        let put = |at: &u32| {
            let at = *at as usize;
            let p = [at % y, at / y % g.n[1], at / z];
            ((p[self.m] * nv + p[self.v]) * nu + p[self.u]) as u32
        };
        stands.places.iter().map(put).collect()
    }
    /// What was summed in this order, added in the told places' own: x first, then y, then z.
    fn add(&self, sums: &[Vec<f32>; 7], to: &mut [Vec<f32>; 7]) {
        let steps = [1, self.told[0], self.told[0] * self.told[1]];
        let (nu, nv) = (self.told[self.u], self.told[self.v]);
        for (from, to) in sums.iter().zip(to) {
            for (row, all) in from.chunks_exact(nu).enumerate() {
                let first = row / nv * steps[self.m] + row % nv * steps[self.v];
                all.iter().zip(to[first..].iter_mut().step_by(steps[self.u])).for_each(|(a, b)| *b += a);
            }
        }
    }
}
/// Four rows' places mixed, each by its share.
fn mixed(to: &mut [f32], (a, b): (&[f32], &[f32]), s: [f32; 4]) {
    let n = to.len();
    let (a0, a1, b0, b1) = (&a[..n], &a[1..n + 1], &b[..n], &b[1..n + 1]);
    for i in 0..n {
        to[i] = s[0] * a0[i] + s[1] * a1[i] + s[2] * b0[i] + s[3] * b1[i];
    }
}
/// Looked one way from every place, from the far side of the grid back: what stands at the next place that way (`stood`), and past it what that one sees, fainter by how far it is (`fades`); what each told
/// place has hidden from it, by what it is itself close before (`near`) too, added to `sums`, by those of them it goes in and how much of it. `ground`: how dark that is by its own place, where a way ends on it (x first, then z).
fn swept(a: &Along, way: &Way, (stood, near, fades): (&[f32], &[f32], f32), ground: Option<&[f32]>, (sums, into): (&mut [Vec<f32>; 7], &[(usize, f32)])) {
    let (nu, nv, nm) = (a.n[a.u], a.n[a.v], a.n[a.m]);
    // (A border of one round each slice, open; under the ground, dark.)
    let wide = nu + 2;
    let mut last = vec![0f32; wide * (nv + 2)];
    let mut next = last.clone();
    let ahead = way.d[a.m];
    let off = [a.u, a.v].map(|k| way.d[k] / ahead.abs());
    let low = off.map(f64::floor);
    let [fu, fv] = [0, 1].map(|k| (off[k] - low[k]) as f32);
    let shares = [(1.0 - fu) * (1.0 - fv), fu * (1.0 - fv), (1.0 - fu) * fv, fu * fv];
    let from = ((1.0 + low[1]) * wide as f64 + 1.0 + low[0]) as usize;
    let (tu, tv, tm) = (a.told(a.u), a.told(a.v), a.told(a.m));
    let ground = ground.filter(|_| way.d[1] < 0.0);
    let mut dark = vec![0f32; nu];
    for step in 0..nm {
        let k = if ahead > 0.0 { nm - 1 - step } else { step };
        if let (0, 1, Some(ground)) = (step, a.m, ground) {
            (0..nv).for_each(|j| last[(j + 1) * wide + 1..][..nu].copy_from_slice(&ground[j * nu..][..nu]));
        }
        for j in 0..nv {
            let row = from + j * wide;
            mixed(&mut dark, (&last[row..], &last[row + wide..]), shares);
            let stood = &stood[(k * nv + j) * nu..][..nu];
            let to = &mut next[(j + 1) * wide + 1..][..nu];
            to.iter_mut().zip(&dark).zip(stood).for_each(|((t, d), s)| *t = s + (1.0 - s) * fades * d);
            if tm.contains(&k) && tv.contains(&j) {
                dark.iter_mut().zip(&near[(k * nv + j) * nu..][..nu]).for_each(|(d, n)| *d = n + (1.0 - n) * *d);
                let at = ((k - tm.start) * tv.len() + j - tv.start) * tu.len();
                for (c, share) in into {
                    sums[*c][at..][..tu.len()].iter_mut().zip(&dark[tu.clone()]).for_each(|(sum, d)| *sum += share * d);
                }
            }
        }
        // (The ground beside a slice that stands on it: each row's first where they go up it, else the first row.)
        match (a.m, ground) {
            (0, Some(ground)) => (0..nv).for_each(|z| next[(z + 1) * wide] = ground[z * a.n[0] + k]),
            (2, Some(ground)) => next[1..][..nu].copy_from_slice(&ground[k * nu..][..nu]),
            _ => {}
        }
        core::mem::swap(&mut last, &mut next);
    }
}
/// Every way looked: past what stands there; or, where the ground is told, down on it alone (seen through what stands over it: how much of what is seen of it comes by is told already).
fn looked(f: &Field, g: &Grid, stands: &Stands, ground: Option<&[f32]>, seen: &mut Hidden) {
    let all = ways();
    let many: usize = f.size.iter().product();
    let (mut stood, mut near) = (vec![0f32; g.many()], vec![0f32; g.many()]);
    for m in 0..3 {
        let a = Along::of(g, f.size, m);
        let places = if ground.is_none() { a.places(g, stands) } else { Vec::new() };
        let mut sums = std::array::from_fn(|c| vec![0f32; if ground.is_none() == (c != OFF_GROUND) { many } else { 0 }]);
        stood.fill(0.0);
        near.fill(0.0);
        for way in all.iter().filter(|w| w.most == m && (ground.is_none() || w.d[1] < 0.0)) {
            // (One step along it, against the size of a place: how many of what is there one crosses.)
            let crossed = LAID / (way.d[m].abs() * g.cell * g.cell);
            let meets = |faces: &Faces| {
                let all: f64 = faces.iter().map(|a| -dot(a.map(f64::from), way.d)).filter(|m| *m > 0.0).sum();
                (all * crossed).min(1.0) as f32
            };
            for ((at, faces), before) in places.iter().zip(&stands.faces).zip(&stands.before) {
                (stood[*at as usize], near[*at as usize]) = (meets(faces), meets(before));
            }
            let share = |k: usize| way.d[k].abs() * way.share;
            let into: Vec<(usize, f64)> = match ground {
                None => (0..3).filter(|k| way.d[*k] != 0.0).map(|k| (if way.d[k] > 0.0 { k } else { k + 3 }, share(k))).collect(),
                Some(_) => vec![(OFF_GROUND, share(1))],
            };
            into.iter().for_each(|(c, s)| seen.whole[*c] += s);
            let into: Vec<(usize, f32)> = into.iter().map(|(c, s)| (*c, *s as f32)).collect();
            let fades = if ground.is_none() { (-(g.cell / way.d[m].abs()) / f.fades).exp() as f32 } else { 1.0 };
            swept(&a, way, (&stood, &near, fades), ground, (&mut sums, &into));
        }
        a.add(&sums, &mut seen.sums);
    }
}

/// Which of the told places are behind a surface, within what it is the skin of: from there a way along the grid meets a back, close by, before any front. Nothing is seen from them, and what they tell
/// would come round the foot of a wall into its corner.
fn behind(f: &Field, g: &Grid, stands: &Stands) -> Vec<bool> {
    const KEEPS: f32 = 0.7;
    const SEES: f32 = 0.35;
    let ([kx, ky, kz], [nx, ny, nz]) = (f.size, g.n);
    let steps = g.steps();
    let mut hit = vec![false; g.many()];
    // (Of what is there, how much shows its front that way and how much its back: all of it, then what the place itself is close before or behind.)
    let mut there = vec![[0f32; 4]; g.many()];
    let mut last = vec![0f32; g.many()];
    let laid = (LAID / (g.cell * g.cell)) as f32;
    for side in 0..6 {
        let (m, on) = (side % 3, side < 3);
        let shows = |faces: &Faces, back: bool| faces.iter().map(|a| if on == back { a[m] } else { -a[m] }).filter(|v| *v > 0.0).sum::<f32>();
        for ((at, all), before) in stands.places.iter().zip(&stands.faces).zip(&stands.before) {
            let (front, back) = (shows(all, false), shows(all, true));
            there[*at as usize] = [front, back, shows(before, false), back - shows(before, true)].map(|v| (v * laid).clamp(0.0, 1.0));
        }
        // (From the far side back: what is at a place, and past it what the next one sees.)
        let mut see = |at: usize, first: bool| {
            let past = if first { 0.0 } else { KEEPS * last[if on { at + steps[m] } else { at - steps[m] }] };
            let [front, back, near, own] = there[at];
            last[at] = (1.0 - front) * (back + (1.0 - back) * past);
            hit[at] |= (1.0 - near) * (own + (1.0 - own) * past) > SEES;
        };
        let along = |step: usize| if on { g.n[m] - 1 - step } else { step };
        match m {
            0 => (0..ny * nz).for_each(|row| (0..nx).for_each(|s| see(row * nx + along(s), s == 0))),
            1 => (0..nz).for_each(|z| (0..ny).for_each(|s| (0..nx).for_each(|x| see(z * steps[2] + along(s) * nx + x, s == 0)))),
            _ => (0..nz).for_each(|s| (0..steps[2]).for_each(|i| see(along(s) * steps[2] + i, s == 0))),
        }
    }
    (0..kx * ky * kz).map(|i| hit[i / (kx * ky) * steps[2] + i / kx % ky * nx + i % kx + g.from]).collect()
}
/// Each place behind a surface told what those before it by there are, in the mean; then those next to that.
fn filled(f: &Field, mut within: Vec<bool>, sums: &mut [Vec<f32>; 7]) {
    let n = f.size;
    let round: Vec<[isize; 3]> = (0..27isize).map(|k| [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1]).filter(|d| *d != [0; 3]).collect();
    for _ in 0..2 {
        let was = within.clone();
        for i in (0..was.len()).filter(|i| was[*i]) {
            let p = [i % n[0], i / n[0] % n[1], i / (n[0] * n[1])];
            let (mut many, mut mean) = (0.0, [0f32; 7]);
            for d in &round {
                let q = [0, 1, 2].map(|k| p[k] as isize + d[k]);
                if (0..3).any(|k| q[k] < 0 || q[k] >= n[k] as isize) {
                    continue;
                }
                let j = (q[2] as usize * n[1] + q[1] as usize) * n[0] + q[0] as usize;
                if !was[j] {
                    many += 1.0;
                    mean.iter_mut().zip(sums.iter()).for_each(|(m, s)| *m += s[j]);
                }
            }
            if many > 0.0 {
                within[i] = false;
                sums.iter_mut().zip(mean).for_each(|(s, m)| s[i] = m / many);
            }
        }
    }
}

/// A field worked out from what stands in it.
pub fn open_by(f: &Field, triangles: impl Iterator<Item = Tri>) -> Open {
    let g = Grid::of(f);
    let stands = Stands::of(&g, triangles);
    let many: usize = f.size.iter().product();
    let mut seen = Hidden { sums: std::array::from_fn(|_| vec![0f32; many]), whole: [0.0; 7] };
    looked(f, &g, &stands, None, &mut seen);
    if f.grounded {
        debug_assert!(!f.mirrored || f.at[0] == 0.0, "the ground is told from the middle");
        // (What of the light over it the ground gets, at the lowest places: that much it sends back up.)
        let ([nx, _, nz], [kx, ky, _]) = (g.n, f.size);
        let dark = |x: usize, z: usize| {
            let k = if x >= g.from { x - g.from } else { g.from - 1 - x };
            seen.sums[1][z * ky * kx + k] / seen.whole[1] as f32
        };
        let ground: Vec<f32> = (0..nz).flat_map(|z| (0..nx).map(move |x| (x, z))).map(|(x, z)| dark(x, z)).collect();
        looked(f, &g, &stands, Some(&ground), &mut seen);
    }
    filled(f, behind(f, &g, &stands), &mut seen.sums);
    let left = |c: usize, i: usize| (255.0 * (1.0 - f64::from(seen.sums[c][i]) / seen.whole[c])).round().clamp(0.0, 255.0) as u8;
    let off = |i: usize| if f.grounded { left(OFF_GROUND, i) } else { 255 };
    let ahead = (0..many).map(|i| [left(0, i), left(1, i), left(2, i), off(i)]).collect();
    Open { ahead, back: (0..many).map(|i| [left(3, i), left(4, i), left(5, i), 255]).collect() }
}

/// Fields together in one picture of three ways: how wide it is (along the ship), how high, how deep (across it, a field's two halves each their own share of that); four bytes a place.
pub struct Nooks {
    pub size: [u32; 3],
    pub bytes: Vec<u8>,
}
/// How wide, how high and how deep it is, for each where it is laid.
pub fn room_for(fields: &[Field]) -> [usize; 3] {
    let most = |of: fn(&Field) -> usize| fields.iter().map(of).max().unwrap_or(1);
    [most(|f| f.size[2]), most(|f| f.laid[1] + f.size[1]), most(|f| f.laid[0] + 2 * f.size[0])]
}
pub fn together(all: &[(Field, Open)]) -> Nooks {
    let fields: Vec<Field> = all.iter().map(|(f, _)| *f).collect();
    let [w, h, d] = room_for(&fields);
    let mut bytes = vec![255u8; 4 * w * h * d];
    for (f, open) in all {
        let ([nx, ny, nz], [deep, high]) = (f.size, f.laid);
        for (k, half) in [&open.ahead, &open.back].into_iter().enumerate() {
            for (i, four) in half.iter().enumerate() {
                let (x, y, z) = (i % nx, i / nx % ny, i / (nx * ny));
                let to = 4 * (((deep + k * nx + x) * h + high + y) * w + z);
                bytes[to..to + 4].copy_from_slice(four);
            }
            debug_assert!(half.len() == nx * ny * nz);
        }
    }
    Nooks { size: [w as u32, h as u32, d as u32], bytes }
}
/// What they have of a place by a face turned `n`, a cell's width out of it: how much is open its six ways (ahead along x, y and z, then back), and how much of the ground's light is left.
fn by(f: &Field, open: &Open, p: V3, n: V3) -> [f64; 7] {
    let q = [0, 1, 2].map(|k| ((p[k] + n[k] * f.cell - f.at[k]) / f.cell).clamp(0.5, f.size[k] as f64 - 0.5) - 0.5);
    let of = |half: &[[u8; 4]], c: usize| {
        let mut sum = 0.0;
        for corner in 0..8usize {
            let (mut at, mut share) = (0, 1.0);
            for (k, step) in [1, f.size[0], f.size[0] * f.size[1]].into_iter().enumerate() {
                let up = (corner >> k) & 1;
                let off = q[k] - q[k].floor();
                share *= if up == 1 { off } else { 1.0 - off };
                at += (q[k].floor() as usize + up).min(f.size[k] - 1) * step;
            }
            sum += share * f64::from(half[at][c]) / 255.0;
        }
        sum
    };
    [of(&open.ahead, 0), of(&open.ahead, 1), of(&open.ahead, 2), of(&open.back, 0), of(&open.back, 1), of(&open.back, 2), of(&open.ahead, 3)]
}
/// How much of what a face turned `n` would see that way (`way`, of any length) by itself is open there, 0 to 1, as `nookTo_` has it on the card.
pub fn toward(f: &Field, open: &Open, p: V3, n: V3, way: V3) -> f64 {
    let turned = |v: V3| if f.mirrored && p[0] < 0.0 { [-v[0], v[1], v[2]] } else { v };
    let (p, n, way) = (turned(p), turned(n), turned(way));
    let (six, all) = (by(f, open, p, n), way.iter().map(|v| v * v).sum::<f64>());
    let of = |k: usize| if way[k] > 0.0 { six[k] } else { six[k + 3] };
    let own: f64 = (0..3).map(|k| way[k] * way[k] / all * (0.5 + 0.5 * n[k] * if way[k] > 0.0 { 1.0 } else { -1.0 })).sum();
    ((0..3).map(|k| way[k] * way[k] / all * of(k)).sum::<f64>() / own.max(0.05)).min(1.0)
}
/// How open a face turned `n` is there, 0 to 1; how much of the ground's light is left: as `nookIn_` has it.
pub fn read(f: &Field, open: &Open, p: V3, n: V3) -> [f64; 2] {
    let ground = if f.mirrored && p[0] < 0.0 { by(f, open, [-p[0], p[1], p[2]], [-n[0], n[1], n[2]])[6] } else { by(f, open, p, n)[6] };
    [toward(f, open, p, n, n), ground]
}
