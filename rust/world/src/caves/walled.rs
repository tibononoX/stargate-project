//! A cave's walls where it lies in the land (docs/rust-plan/27-caves.md, C3 and C5): its mesh, each corner with how much land lies over it and how much of the sky it
//! sees through what is open of it; and that opening as one flat oval, through which the sun comes in.
use base::sums::{atan2, cos, length, mix, sin, sqrt};
use core::f64::consts::PI;
use base::stream::Stream;
use forms::caves::mesh::{Corner, Mesh};
use forms::caves::drips;
use forms::caves::field::{Field, Land};
use forms::caves::nets::net;
use forms::caves::sheets::{Block, Cave, Sheets};
use forms::rocks::families::Family;
use forms::rocks::kinds::{Place, Stone, Way};
use forms::rocks::whole::{CORNER, Form, form_of};

use super::Site;
use crate::map::ways::{V3, dot};
use crate::worlds::{Ground, Own, Placed};

/// Its opening is told in so many pieces along it, and across, at the most.
const PIECES: [usize; 2] = [10, 3];
/// Who sees which of them is asked at one ring in so many, at these places across it, in half widths; on the way at so many places at the least and the most, so far
/// apart between, m.
const ASKED: usize = 4;
const ACROSS: [f64; 5] = [-0.8, -0.4, 0.0, 0.4, 0.8];
const LOOKS: [f64; 2] = [10.0, 40.0];
const APART: f64 = 1.5;
/// Where it is no wider each way than this, m, its middle tells for all of it.
const NARROW: f64 = 4.0;
/// What its walls give back of what falls on them.
const BACK: f64 = 0.25;
/// A piece nearer than this many times its size (both squared) is told by its edges.
const NEAR: f64 = 14.0;
/// The hole in the land, and what is drawn of the walls (`cave.wgsl`), go so much past where the two meet, m: the land is drawn some centimetres off its own height.
const PAST: f64 = 0.08;
/// A corner is on the lid's edge to so much, m.
const ON: f64 = 1e-7;
/// By its floor that is earth, trodden out over the grass so far, m, and told from its walls by these (`Corner`'s land over it): at the lid's edge, at its end.
const SPILT: f64 = 0.6;
const SPILLS: [f32; 2] = [-100.0, -101.0];
/// So much of the way out it has come down to the land.
const DOWN: f32 = 0.2;
/// How much of the sky that by its floor sees at least: it stands on the land.
const IN_THE_OPEN: f64 = 0.9;
/// So many shapes of blocks; one is that much wider than its floor hides of it.
const SHAPES: usize = 4;
const SUNK: f64 = 0.1;
/// What of its walls stands farther out of the land than this, m, is left out.
const OUT_OF_IT: f32 = 0.1;
/// How many of its rings have a loose rock beside them, each side; their own draws.
const BESIDE: f64 = 0.22;
const LOOSE: u32 = 2702;

/// A cave's walls: its mesh; at each corner, how much of the sky it sees (0 to 1), and how much land lies over it, m (less than 0: it stands out of the land).
#[derive(Clone, Debug, PartialEq)]
pub struct Walled {
    pub mesh: Mesh,
    pub sky: Vec<f32>,
    pub over: Vec<f32>,
    pub openings: [Opening; 2],
    /// The land over what of it is open, a sheet cut out of the land there: its corners, its triangles.
    pub lid: (Vec<[f32; 3]>, Vec<[u32; 3]>),
    pub gaps: [Gap; 2],
    /// How light it is on its floor so far along it, m: the share of the sky seen there.
    pub day: Vec<(f64, f32)>,
    /// The blocks on its floor, and the rock between the lid's edge and its floor or its roof there: their corners, each with how much of the sky it sees; their triangles.
    pub blocks: (Vec<(Corner, f32)>, Vec<[u32; 3]>),
    /// What dripped from its roof and rose from its floor, the same way.
    pub drips: (Vec<(Corner, f32)>, Vec<[u32; 3]>),
}
/// The rocks its blocks are, lava's and limestone's, made once by whoever has caves made.
#[derive(Default)]
pub struct Rubble([Vec<Form>; 2]);
/// Its opening as an oval, in the cave's own places: its middle; its two ways, each over how far it reaches along it, so that what is in it is less than 1 from its middle by them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opening {
    pub at: V3,
    pub axes: [V3; 2],
}
/// The lid's outline, for what grows by it: how far it reaches to each side of the cave's own z (its x, m), so many times from `from` on, `step` m apart; no `step`: none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gap {
    pub from: f32,
    pub step: f32,
    pub sides: [[f32; 2]; GAP],
}
pub const GAP: usize = 32;
impl Gap {
    /// Of so much of the lid as is `of` it.
    fn of((corners, faces): &(Vec<[f32; 3]>, Vec<[u32; 3]>), of: &dyn Fn([f64; 2]) -> bool) -> Gap {
        let there = |f: &&[u32; 3]| of([0, 2].map(|i| f.iter().map(|k| f64::from(corners[*k as usize][i])).sum::<f64>() / 3.0));
        let faces: Vec<[u32; 3]> = faces.iter().filter(there).copied().collect();
        let (low, high) = faces.iter().flatten().map(|k| corners[*k as usize][2]).fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
        if faces.is_empty() || high - low < 1e-3 {
            return Gap::default();
        }
        let step = (high - low) / (GAP - 1) as f32;
        let sides = core::array::from_fn(|k| {
            // (As far as it reaches a step either way: nothing of it is out of what lies between two of them.)
            let [near, far] = [-1.0, 1.0].map(|by| low + step * (k as f32 + by));
            let edges = faces.iter().flat_map(|f| (0..3).map(|n| [f[n], f[(n + 1) % 3]].map(|c| corners[c as usize])));
            let on = edges.filter(|[a, b]| a[2].min(b[2]) <= far && a[2].max(b[2]) >= near).flat_map(|[a, b]| {
                let long = b[2] - a[2];
                [near, far].map(|z| a[0] + (b[0] - a[0]) * if long.abs() > 1e-6 { ((z - a[2]) / long).clamp(0.0, 1.0) } else { 0.0 }).into_iter().chain((long.abs() <= 1e-6).then_some(b[0]))
            });
            let [a, b] = on.fold([f32::MAX, f32::MIN], |[a, b], x| [a.min(x), b.max(x)]);
            if a <= b { [a, b] } else { [0.0; 2] }
        });
        Gap { from: low, step, sides }
    }
    /// Whether a place of the cave's own x and z, or one so near it, is over what is open (`tuft.wgsl` `overMouth_`).
    fn over(&self, [x, z]: [f64; 2], near: f64) -> bool {
        let on = (z - f64::from(self.from)) / f64::from(self.step);
        if self.step <= 0.0 || !(0.0..=(GAP - 1) as f64).contains(&on) {
            return false;
        }
        let k = (on as usize).min(GAP - 2);
        let side = |n: usize| f64::from(self.sides[k][n]) + f64::from(self.sides[k + 1][n] - self.sides[k][n]) * (on - k as f64);
        x > side(0) - near && x < side(1) + near
    }
}
/// A piece of the opening: its middle, and its way out of the land, as long as it is large, m².
#[derive(Clone, Copy, Debug)]
struct Piece {
    at: V3,
    out: V3,
    /// Its four corners, going round it as `out` has it; how much of what is between them is open.
    round: [V3; 4],
    share: f64,
}
impl Piece {
    /// How much it fills of what a place looks at, its way out so: by its edges near it, as one spot farther off.
    fn fills(&self, at: V3, out: V3) -> f64 {
        let to = less(self.at, at);
        let (far, size) = (length(to).max(1e-6), length(self.out));
        if far * far > NEAR * size {
            return (dot(to, out) / far).max(0.0) * (dot(to, self.out) / far).max(0.0) / (PI * far * far);
        }
        let r = self.round.map(|c| less(c, at));
        let edge = |k: usize| {
            let v = cross(r[k], r[(k + 1) % 4]);
            let l = length(v);
            if l > 1e-9 { atan2(l, dot(r[k], r[(k + 1) % 4])) * dot(out, v) / l } else { 0.0 }
        };
        ((0..4).map(edge).sum::<f64>() / (2.0 * PI)).max(0.0) * self.share
    }
}
fn less(a: V3, b: V3) -> V3 {
    core::array::from_fn(|k| a[k] - b[k])
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Site {
    /// Its walls. For a job's thread: it reads the land.
    pub fn walled(&self, p: &Placed, ground: &mut Ground, own: &mut Own, rubble: &mut Rubble) -> Option<Walled> {
        let radius = p.globe.radius;
        if !ground.hold_own(p, self.chart.turn[1], own) {
            return None;
        }
        let mut mesh = Mesh::of(&*self.cave, self.open());
        let ways: Vec<V3> = mesh.corners.iter().map(|c| self.chart.way([f64::from(c.at[0]), f64::from(c.at[2])], radius)).collect();
        let mut land = vec![0.0; ways.len()];
        ground.beds(p, &ways, &mut land);
        let mut over: Vec<f32> = land.iter().zip(&mesh.corners).map(|(l, c)| (l - self.high) as f32 - c.at[1]).collect();
        // (Its mouth's, and those of a hole in a hall's roof.)
        let hole = self.cave.hole();
        let mouth = opened(&mesh, &over, &|at| !hole.is_some_and(|h| h.by(at)));
        let fell = opened(&mesh, &over, &|at| hole.is_some_and(|h| h.by(at)));
        let openings = [&mouth, &fell].map(|p| Opening::of(p));
        let pieces: Vec<Piece> = mouth.into_iter().chain(fell).collect();
        let light = self.light(&mesh, pieces);
        let mut sky: Vec<f32> = mesh.corners.iter().enumerate().map(|(n, c)| { let r = (n / mesh.ring).min(mesh.rings.len() - 1); light.seen(c, (r, mesh.rings[r]), None) }).collect();
        let land = |at: [f64; 2]| ground.bed(p, self.chart.way(at, radius)) - self.high;
        let beds = |at: &[[f64; 2]]| -> Vec<f64> {
            let mut all = vec![0.0; at.len()];
            ground.beds(p, &at.iter().map(|at| self.chart.way(*at, radius)).collect::<Vec<_>>(), &mut all);
            all.iter().map(|l| l - self.high).collect()
        };
        let field = Field::new(&*self.cave, (self.cell.i ^ (self.cell.j << 12), matches!(self.cave, Cave::Lava(_))), Land::over(&*self.cave, beds));
        let mut blocks = (Vec::new(), Vec::new());
        let mut edge = Vec::new();
        let lid = lid(&mesh, (&sky, &over), (&mut blocks, &mut edge));
        let gaps = [false, true].map(|there| Gap::of(&lid, &|at| hole.is_some_and(|h| h.by(at)) == there));
        self.blocks(&mesh, (&sky, &over), rubble, (land, &gaps), &mut blocks);
        let on = |r: usize| (0..=mesh.columns).map(|k| sky[r * mesh.ring + k]).sum::<f32>() / (mesh.columns + 1) as f32;
        let day = mesh.rings.iter().enumerate().map(|(r, s)| (*s, on(r))).collect();
        let drips = self.drips(&mesh, &sky, &field);
        self.carved(&field, &light, beds, (&mut mesh, &mut sky, &mut over));
        spilt(&edge, land, (&mut mesh, &mut sky, &mut over));
        Some(Walled { drips, blocks, openings, gaps, lid, day, mesh, sky, over })
    }
    /// The light in it: how much of each piece of the opening is seen from where, and what the walls round a place give back.
    fn light(&self, mesh: &Mesh, pieces: Vec<Piece>) -> Light<'_> {
        let many = mesh.rings.len();
        let asked: Vec<usize> = (0..many).step_by(ASKED).chain([many - 1]).collect();
        let clear: Vec<[Vec<f64>; ACROSS.len()]> = asked.iter().map(|r| {
            let s = mesh.rings[*r];
            let half = self.cave.half_at(s);
            let at = |right: f64| -> Vec<f64> { pieces.iter().map(|e| self.clear([s, right], e.at)).collect() };
            if half < NARROW {
                let middle = at(0.0);
                return ACROSS.map(|_| middle.clone());
            }
            ACROSS.map(|t| at(t * half))
        }).collect();
        let mut light = Light { of: self, pieces, clear, given: Vec::new() };
        let mut mean = vec![0.0; many];
        for (n, c) in mesh.corners.iter().enumerate() {
            let r = (n / mesh.ring).min(many - 1);
            mean[r] += light.falls(c, (r, mesh.rings[r]), None) / mesh.ring as f64;
        }
        light.given = (0..many).map(|r| {
            let reach = 1.2 * self.cave.half_at(mesh.rings[r]);
            let near = |k: &usize| (mesh.rings[*k] - mesh.rings[r]).abs() < 4.0 * reach;
            let (sum, by) = (0..many).filter(near).fold((0.0, 0.0), |(sum, by), k| {
                // (As much as it is long: its rings lie nearer to each other by its mouth.)
                let long = mesh.rings[(k + 1).min(many - 1)] - mesh.rings[k.saturating_sub(1)];
                let w = long * (-(mesh.rings[k] - mesh.rings[r]).abs() / reach).exp();
                (sum + w * mean[k], by + w)
            });
            BACK * sum / by.max(1e-9)
        }).collect();
        light
    }
    /// Its walls as its rock is built, in place of its rings' (docs/rust-plan/27-caves.md, C12): none of what stands out over the land.
    fn carved(&self, field: &Field, light: &Light, beds: impl Fn(&[[f64; 2]]) -> Vec<f64>, (mesh, sky, over): (&mut Mesh, &mut Vec<f32>, &mut Vec<f32>)) {
        let net = net(field);
        let land = beds(&net.corners.iter().map(|c| [c.at[0], c.at[2]].map(f64::from)).collect::<Vec<_>>());
        let first = mesh.corners.len() as u32;
        let beside: Vec<[f64; 2]> = net.corners.iter().map(|c| self.cave.line().beside([c.at[0], c.at[2]].map(f64::from))).collect();
        over.extend(land.iter().zip(&net.corners).map(|(l, c)| *l as f32 - c.at[1]));
        sky.extend(net.corners.iter().zip(&beside).map(|(c, b)| light.seen(c, (mesh.rings.partition_point(|r| *r < b[0]).min(mesh.rings.len() - 1), b[0]), Some(b[1]))));
        mesh.corners.extend(net.corners);
        // (Nor the wall across its way out, before its first ring.)
        let there = |f: &[u32; 3]| f.iter().any(|k| over[(first + k) as usize] > -OUT_OF_IT) && f.iter().all(|k| beside[*k as usize][0] > mesh.rings[0] + 0.1);
        mesh.faces = net.faces.iter().filter(|f| there(f)).map(|f| f.map(|k| first + k)).collect();
    }
    /// Its stones that dripped, each as light as the roof it hangs from and the floor it stands on.
    fn drips(&self, mesh: &Mesh, sky: &[f32], field: &Field) -> (Vec<(Corner, f32)>, Vec<[u32; 3]>) {
        let (mut corners, mut faces, mut light) = (Vec::new(), Vec::new(), Vec::new());
        for (n, d) in self.cave.drips().iter().enumerate() {
            let Some(h) = self.cave.at(d.at) else { continue };
            let (ring, under) = self.under(mesh, d.at);
            let [floor, roof] = [sky[ring * mesh.ring + under], sky[mesh.roof(ring, under)]];
            // (From its roof as it is now, all that fell of it gone.)
            let h = Sheets { roof: field.roof(d.at, h.roof), ..h };
            drips::laid(d, h, self.cell.i ^ n as u32, &mut corners, &mut faces);
            light.resize(corners.len(), (floor + roof) / 2.0);
        }
        (corners.into_iter().zip(light).collect(), faces)
    }
    /// The ring of its mesh by a place, and the column of its floor under it.
    fn under(&self, mesh: &Mesh, at: [f64; 2]) -> (usize, usize) {
        let [s, right] = self.cave.line().beside(at);
        let ring = mesh.rings.partition_point(|r| *r < s).min(mesh.rings.len() - 1);
        let off = |k: &usize| {
            let c = mesh.corners[ring * mesh.ring + k].at;
            (self.cave.line().beside([c[0], c[2]].map(f64::from))[1] - right).abs()
        };
        (ring, (0..=mesh.columns).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap_or(0))
    }
    /// Its blocks, each a fallen rock of its own, sunk a little in its floor, as light as the floor there; and those left round its mouth, on the land: added to `all`.
    fn blocks(&self, mesh: &Mesh, (sky, over): (&[f32], &[f32]), Rubble(both): &mut Rubble, (land, gaps): (impl Fn([f64; 2]) -> f64, &[Gap; 2]), all: &mut (Vec<(Corner, f32)>, Vec<[u32; 3]>)) {
        let (forms, family) = if let Cave::Lava(_) = self.cave { (&mut both[0], Family::Volcanic) } else { (&mut both[1], Family::Carbonate) };
        if forms.is_empty() {
            let kind = Stone::of(1, (family, Way::Fallen), &Place { mean: 8.0, half: 8.0, wets: 0.3, share: 0.2 }, (true, false));
            forms.extend((0..SHAPES).map(|n| form_of(&kind, n)));
        }
        for (n, b) in self.cave.blocks().iter().enumerate() {
            let Some(h) = self.cave.at(b.at) else { continue };
            let (ring, under) = self.under(mesh, b.at);
            laid(&forms[n % SHAPES], b, h.floor, sky[ring * mesh.ring + under], all);
        }
        // (Beside its mouth, as far as it is open.)
        let mut r = Stream::new(self.cell.i ^ (self.cell.j << 12), LOOSE);
        for ring in 0..mesh.rings.len() {
            if over[mesh.roof(ring, mesh.columns / 2)] > 0.0 || !(0.0..self.open() + 2.0).contains(&mesh.rings[ring]) {
                continue;
            }
            for [near, far] in [[0, mesh.columns], [mesh.columns, 0]] {
                let [there, out, wide, turned] = core::array::from_fn(|_| r.share());
                if there > BESIDE {
                    continue;
                }
                let [a, b] = [near, far].map(|k| mesh.corners[ring * mesh.ring + k].at.map(f64::from));
                let l = length([a[0] - b[0], a[2] - b[2]]).max(1e-6);
                let wide = 0.12 + 0.6 * wide * wide * wide;
                let off = 0.3 * wide + 1.2 * out * out;
                // (On the land, past the edge where its walls lean out over its floor's: none in the air.)
                let by = |off: f64| [a[0] + (a[0] - b[0]) / l * off, a[2] + (a[2] - b[2]) / l * off];
                let Some(at) = (0..20).map(|k| by(off + 0.2 * f64::from(k))).find(|at| !gaps.iter().any(|g| g.over(*at, 0.5 * wide))) else { continue };
                laid(&forms[(ring + near) % SHAPES], &Block { at, wide, turned: 2.0 * PI * turned }, land(at), 1.0, all);
            }
        }
    }
    /// How freely a place so far along and to its right, at half its height, looks at another: 1 with half a metre to spare all the way, 0 through its rock.
    fn clear(&self, [s, right]: [f64; 2], to: V3) -> f64 {
        let Some(h) = self.cave.here([s.max(0.0), right]) else { return 0.0 };
        let [x, z] = self.cave.line().place([s, right]);
        let from = [x, h.floor + 0.5 * (h.roof - h.floor).min(self.cave.high()), z];
        let looks = (length(less(to, from)) / APART).clamp(LOOKS[0], LOOKS[1]).ceil();
        // (Once rock is met the rest is not asked.)
        let mut stopped = false;
        let spare = (1..looks as usize).map_while(|k| {
            if stopped {
                return None;
            }
            let q: V3 = core::array::from_fn(|i| from[i] + (to[i] - from[i]) * k as f64 / looks);
            let spare = match self.cave.at([q[0], q[2]]) {
                Some(h) => (q[1] - h.floor).min(h.roof - q[1]),
                None if self.cave.line().beside([q[0], q[2]])[0] < 0.0 => 1.0,
                None => -1.0,
            };
            stopped = spare < -0.3;
            Some(spare)
        }).fold(1.0, f64::min);
        ((spare + 0.3) / 0.8).clamp(0.0, 1.0)
    }
}
/// The light that comes into a cave by what is open of it.
struct Light<'a> {
    of: &'a Site,
    pieces: Vec<Piece>,
    /// How freely each piece is seen, at one ring in `ASKED`, at `ACROSS` places over it.
    clear: Vec<[Vec<f64>; ACROSS.len()]>,
    /// What the walls round each ring give back.
    given: Vec<f64>,
}
impl Light<'_> {
    /// How much of the sky a corner by a ring (so far along) sees: of each piece of the opening, as much as it fills of what the corner looks at. `right`: how far to
    /// the middle line's right it is, if that is known.
    fn falls(&self, c: &Corner, (r, s): (usize, f64), right: Option<f64>) -> f64 {
        let (a, on) = (r / ASKED, (r % ASKED) as f64 / ASKED as f64);
        let b = (a + 1).min(self.clear.len() - 1);
        let (at, out) = (c.at.map(f64::from), c.out.map(f64::from));
        // (Between which two of the places across it stands.)
        let right = right.unwrap_or_else(|| self.of.cave.line().beside([at[0], at[2]])[1]);
        let over = ((right / self.of.cave.half_at(s) - ACROSS[0]) / (ACROSS[1] - ACROSS[0])).clamp(0.0, (ACROSS.len() - 1) as f64);
        let i = (over as usize).min(ACROSS.len() - 2);
        let across = |ring: &[Vec<f64>; ACROSS.len()], k: usize| mix(ring[i][k], ring[i + 1][k], over - i as f64);
        self.pieces.iter().enumerate().map(|(k, e)| {
            let fills = e.fills(at, out);
            if fills > 0.0 { fills * mix(across(&self.clear[a], k), across(&self.clear[b], k), on) } else { 0.0 }
        }).sum::<f64>().min(1.0)
    }
    /// The same with what the walls round it give back.
    fn seen(&self, c: &Corner, (r, s): (usize, f64), right: Option<f64>) -> f32 {
        (self.falls(c, (r, s), right) + self.given[r]).min(1.0) as f32
    }
}
/// A rock of a form laid at a height, as light as said: its corners, its triangles, added to those there are.
fn laid(form: &Form, b: &Block, high: f64, light: f32, (corners, faces): &mut (Vec<(Corner, f32)>, Vec<[u32; 3]>)) {
    let model = if b.wide > 0.6 { &form.middle } else { &form.rough };
    let (sin, cos) = (sin(b.turned), cos(b.turned));
    let turned = |v: &[f32]| [f64::from(v[0]) * cos - f64::from(v[2]) * sin, f64::from(v[1]), f64::from(v[0]) * sin + f64::from(v[2]) * cos];
    let first = corners.len() as u32;
    corners.extend(model.corners.chunks_exact(CORNER).map(|c| {
        let (at, out) = (turned(&c[..3]), turned(&c[3..6]));
        let at = [b.at[0] + at[0] * b.wide, high + (at[1] - SUNK) * b.wide, b.at[1] + at[2] * b.wide];
        // (Its sides see half as much, its hollows less.)
        (Corner { at: at.map(|v| v as f32), out: out.map(|v| v as f32) }, light * c[7].min(1.0) * (0.6 + 0.4 * out[1] as f32).max(0.2))
    }));
    faces.extend(model.triangles.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|k| first + u32::from(k))));
}
/// The land over a corner of its floor.
fn land(mesh: &Mesh, over: &[f32], r: usize, k: usize) -> V3 {
    let n = r * mesh.ring + k;
    let [x, y, z] = mesh.corners[n].at.map(f64::from);
    [x, y + f64::from(over[n]), z]
}
/// What of it is open to the sky: where the land lies between its floor and its roof, a cell between two rings and two columns each.
fn cells<'a>(mesh: &'a Mesh, over: &'a [f32], of: &'a dyn Fn([f64; 2]) -> bool) -> impl Iterator<Item = (usize, usize)> + 'a {
    let open = |r: usize, k: usize| over[r * mesh.ring + k] > 0.0 && over[mesh.roof(r, k)] < 0.0 && of([0, 2].map(|i| f64::from(mesh.corners[r * mesh.ring + k].at[i])));
    let all = (0..mesh.rings.len() - 1).flat_map(|r| (0..mesh.columns).map(move |k| (r, k)));
    all.filter(move |(r, k)| open(*r, *k) && open(r + 1, *k) && open(r + 1, k + 1) && open(*r, k + 1))
}
/// A corner of the lid: where; how far within the lid it is, by its floor and by its roof, m; how much of the sky those two see.
type Told = (V3, [f64; 4]);
/// What of a flat shape is where a number it has at each corner (`by`) is over 0.
fn cut(shape: &[Told], by: usize) -> Vec<Told> {
    let mut left = Vec::with_capacity(shape.len() + 1);
    for (k, a) in shape.iter().enumerate() {
        let b = &shape[(k + 1) % shape.len()];
        if a.1[by] > 0.0 {
            left.push(*a);
        }
        if (a.1[by] > 0.0) != (b.1[by] > 0.0) {
            let t = a.1[by] / (a.1[by] - b.1[by]);
            left.push((core::array::from_fn(|i| a.0[i] + (b.0[i] - a.0[i]) * t), core::array::from_fn(|i| a.1[i] + (b.1[i] - a.1[i]) * t)));
        }
    }
    left
}
/// The land over its opening, cut along the very lines where its floor and its roof come out of the land: by the same triangles as its walls'.
/// Between those lines and its floor or its roof, a hair apart (`PAST`), rock is put to `rocks`: seen from low the sky showed through.
/// By its floor it is told to `edge`, for the earth that is spilt there: each stretch of it, the lid on its left.
fn lid(mesh: &Mesh, (sky, over): (&[f32], &[f32]), (rocks, edge): (&mut (Vec<(Corner, f32)>, Vec<[u32; 3]>), &mut Vec<[Told; 2]>)) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let (mut corners, mut faces) = (Vec::new(), Vec::new());
    let told = |r: usize, k: usize| {
        let [floor, roof] = [r * mesh.ring + k, mesh.roof(r, k)];
        // (It ends before the walls do, where the land stands over the floor's sheet to its very end: the sky showed there.)
        let under = if r == 0 { -0.01 } else { f64::from(over[floor]) + PAST };
        (land(mesh, over, r, k), [under, PAST - f64::from(over[roof]), f64::from(sky[floor]), f64::from(sky[roof])])
    };
    for (r, k) in (0..mesh.rings.len() - 1).flat_map(|r| (0..mesh.columns).map(move |k| (r, k))) {
        for three in [[(r, k), (r + 1, k), (r + 1, k + 1)], [(r, k), (r + 1, k + 1), (r, k + 1)]] {
            let left = cut(&cut(&three.map(|(r, k)| told(r, k)), 0), 1);
            let first = corners.len() as u32;
            faces.extend((2..left.len() as u32).map(|k| [first, first + k - 1, first + k]));
            corners.extend(left.iter().map(|(at, _)| at.map(|c| c as f32)));
            for (n, a) in left.iter().enumerate() {
                let b = &left[(n + 1) % left.len()];
                if a.1[0].abs() < ON && b.1[0].abs() < ON {
                    let (dx, dz) = (b.0[0] - a.0[0], b.0[2] - a.0[2]);
                    let within = left.iter().map(|c| (c.0[2] - a.0[2]) * dx - (c.0[0] - a.0[0]) * dz).sum::<f64>();
                    edge.push(if within < 0.0 { [*a, *b] } else { [*b, *a] });
                }
                if a.1[1].abs() < ON && b.1[1].abs() < ON {
                    let first = rocks.0.len() as u32;
                    let at = |(p, told): &Told, up: f64| (Corner { at: [p[0], p[1] + up, p[2]].map(|c| c as f32), out: [0.0, 1.0, 0.0] }, told[3] as f32);
                    rocks.0.extend([at(a, -PAST), at(b, -PAST), at(b, 0.0), at(a, 0.0)]);
                    rocks.1.extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
                }
            }
        }
    }
    (corners, faces)
}
/// The earth along the edge of the lid, from its floor out over the land and down to it: added to its walls. As one with its floor, or it was a kerb in the grass, or planks.
fn spilt(edge: &[[Told; 2]], land: impl Fn([f64; 2]) -> f64, (mesh, sky, over): (&mut Mesh, &mut Vec<f32>, &mut Vec<f32>)) {
    // (Each of its corners once, going out the way between its two stretches.)
    let mut all: Vec<(V3, [f64; 2])> = Vec::new();
    let mut of = |at: V3, out: [f64; 2]| {
        let k = all.iter().position(|c| length([c.0[0] - at[0], c.0[2] - at[2]]) < 1e-3).unwrap_or_else(|| {
            all.push((at, [0.0; 2]));
            all.len() - 1
        });
        all[k].1 = [all[k].1[0] + out[0], all[k].1[1] + out[1]];
        k
    };
    let mut runs = Vec::with_capacity(edge.len());
    for [a, b] in edge {
        let (dx, dz) = (b.0[0] - a.0[0], b.0[2] - a.0[2]);
        let out = [-dz, dx];
        runs.push([of(a.0, out), of(b.0, out)]);
    }
    let first = mesh.corners.len() as u32;
    for (at, out) in all {
        let l = length(out).max(1e-9);
        // (Down on the land before it may end: under one that ended higher the sky showed.)
        let off = |far: f64, up: f64| {
            let end = [at[0] + out[0] / l * SPILT * far, at[2] + out[1] / l * SPILT * far];
            [end[0], land(end) + up, end[1]]
        };
        let down = SPILLS[0] + (SPILLS[1] - SPILLS[0]) * DOWN;
        for (at, told) in [([at[0], at[1] + PAST, at[2]], SPILLS[0]), (off(f64::from(DOWN), 0.01), down), (off(1.0, -0.03), SPILLS[1])] {
            mesh.corners.push(Corner { at: at.map(|c| c as f32), out: [0.0, 1.0, 0.0] });
            sky.push(IN_THE_OPEN as f32);
            over.push(told);
        }
    }
    for [a, b] in runs {
        let [a, b] = [a, b].map(|k| first + 3 * k as u32);
        mesh.faces.extend([[a, a + 1, b], [b, a + 1, b + 1], [a + 1, a + 2, b + 1], [b + 1, a + 2, b + 2]]);
    }
}
/// The same in pieces.
fn opened(mesh: &Mesh, over: &[f32], of: &dyn Fn([f64; 2]) -> bool) -> Vec<Piece> {
    let columns = mesh.columns;
    let land = |r: usize, k: usize| land(mesh, over, r, k);
    let cells: Vec<(usize, usize)> = cells(mesh, over, of).collect();
    let Some((first, last)) = cells.iter().map(|c| c.0).min().zip(cells.iter().map(|c| c.0).max()) else { return Vec::new() };
    let mut all = vec![([0.0; 3], [0.0; 3], 0.0, [usize::MAX, 0, usize::MAX, 0]); PIECES[0] * PIECES[1]];
    for (r, k) in cells {
        let [a, b, c, d] = [land(r, k), land(r + 1, k), land(r + 1, k + 1), land(r, k + 1)];
        let out = cross(less(c, a), less(d, b)).map(|v| v / 2.0);
        // (Out of the land, whichever way its columns run.)
        let out = if out[1] < 0.0 { out.map(|v| -v) } else { out };
        let size = length(out);
        let one = &mut all[(r - first) * PIECES[0] / (last - first + 1) * PIECES[1] + k * PIECES[1] / columns];
        for i in 0..3 {
            one.0[i] += size * (a[i] + b[i] + c[i] + d[i]) / 4.0;
            one.1[i] += out[i];
        }
        one.2 += size;
        one.3 = [one.3[0].min(r), one.3[1].max(r + 1), one.3[2].min(k), one.3[3].max(k + 1)];
    }
    all.into_iter().filter(|a| a.2 > 0.0).map(|(at, out, size, [r0, r1, k0, k1])| {
        let mut round = [land(r0, k0), land(r1, k0), land(r1, k1), land(r0, k1)];
        let whole = cross(less(round[2], round[0]), less(round[3], round[1])).map(|v| v / 2.0);
        if dot(whole, out) < 0.0 {
            round.reverse();
        }
        Piece { at: at.map(|v| v / size), out, round, share: (size / length(whole).max(1e-6)).min(1.0) }
    }).collect()
}
impl Opening {
    /// How much of the sun's light comes in through it to a place of the cave (`to`: the sun's way, in the cave), 0 to 1: as `cave.wgsl` `caveSun_` has it on its walls.
    pub fn lets(&self, at: V3, to: V3) -> f64 {
        let n = cross(self.axes[0], self.axes[1]);
        let long = length(n);
        if long < 1e-9 {
            return 0.0;
        }
        let (far, falls) = (dot(less(self.at, at), n) / long, dot(to, n) / long);
        if far * falls <= 0.0 {
            return if far.abs() < 0.3 || far * n[1] < 0.0 { 1.0 } else { 0.0 };
        }
        let t = far / falls;
        let q = core::array::from_fn(|k| at[k] + to[k] * t - self.at[k]);
        let off = length([dot(q, self.axes[0]), dot(q, self.axes[1])]);
        let soft = 0.03 + 0.012 * t * length(self.axes[0]).max(length(self.axes[1]));
        1.0 - ((off - 1.0 + soft) / (2.0 * soft)).clamp(0.0, 1.0)
    }
    /// The oval that lies as they do: as far across each way as they are spread.
    fn of(pieces: &[Piece]) -> Opening {
        let size: f64 = pieces.iter().map(|e| length(e.out)).sum();
        if size <= 0.0 {
            return Opening::default();
        }
        let sum = |of: &dyn Fn(&Piece) -> f64| pieces.iter().map(of).sum::<f64>();
        let at: V3 = core::array::from_fn(|i| sum(&|e| e.at[i] * length(e.out)) / size);
        let n: V3 = core::array::from_fn(|i| sum(&|e| e.out[i]));
        let unit = |v: V3| v.map(|c| c / length(v).max(1e-9));
        let n = unit(n);
        // (Two ways in it; how far it is spread along them, then along its own.)
        let u = unit(cross(if n[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }, n));
        let v = cross(n, u);
        let spread = |a: V3, b: V3| sum(&|e| length(e.out) * dot(less(e.at, at), a) * dot(less(e.at, at), b)) / size;
        let [uu, uv, vv] = [spread(u, u), spread(u, v), spread(v, v)];
        let (mid, off) = ((uu + vv) / 2.0, sqrt((uu - vv) * (uu - vv) / 4.0 + uv * uv));
        let turned = if uv.abs() > 1e-9 { [mid + off - vv, uv] } else if uu >= vv { [1.0, 0.0] } else { [0.0, 1.0] };
        let first = unit(core::array::from_fn(|i| turned[0] * u[i] + turned[1] * v[i]));
        let second = cross(n, first);
        // (An oval's spread is a quarter of its half length squared; as large as they are, all told.)
        let halves = [mid + off, mid - off].map(|s| 2.0 * sqrt(s.max(0.04)));
        let k = sqrt(size / (PI * halves[0] * halves[1]));
        Opening { at, axes: [first.map(|c| c / (k * halves[0])), second.map(|c| c / (k * halves[1]))] }
    }
}
