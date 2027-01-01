//! A cave's walls where it lies in the land (docs/rust-plan/27-caves.md, C3 and C5): its mesh, each corner with how much land lies over it and how much of the sky it
//! sees through what is open of it; and that opening as one flat oval, through which the sun comes in.
use base::sums::{atan2, cos, mix, sin, smooth, sqrt};
use core::f64::consts::PI;
use base::stream::Stream;
use forms::caves::build::Build;
use forms::caves::mesh::{Corner, Mesh};
use forms::caves::mouths;
use forms::caves::drips;
use forms::caves::field::{Field, Land};
use forms::caves::nets::{Net, net};
use forms::caves::sheets::{Block, Cave, Sheets, length_of};
use forms::rocks::families::Family;
use forms::rocks::kinds::{Place, Stone, Way};
use forms::rocks::whole::{CORNER, Form, form_of};

use super::Site;
use super::brows;
use super::lids::{self, Ended};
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
/// So many shapes of blocks; one is that much wider than its floor hides of it.
const SHAPES: usize = 4;
const SUNK: f64 = 0.06;
/// How many of its rings have a loose rock beside them, each side; their own draws.
const BESIDE: f64 = 0.45;
/// How much of the sky what stands on the land by it sees; less and less of it down to so far under the land, m.
const OPEN: f32 = 0.9;
const SHADES: f32 = 2.0;
/// What a pit's side or its face sees of it far under the land, facing up; whether it is one is asked so far before it, m, and it is
/// lit by so much of that where it is open no nearer: under a bed that stands out over it.
const PIT: f64 = 0.6;
const BEFORE: [(f32, f32); 4] = [(0.5, 1.0), (1.2, 0.8), (2.2, 0.55), (3.5, 0.3)];
const LOOSE: u32 = 2702;
/// Under more land than this, m, a wall's corner takes that of the cave's own coarse land: it is asked itself only where its walls may come out.
const DEEP: f32 = 3.0;
/// Its walls wander where so much land lies over them, m, from none to all they may, and so high over its floor.
const FREE: [f64; 2] = [0.3, 1.8];
const HIGH: [f64; 2] = [0.15, 0.8];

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
    /// The blocks on its floor: their corners, each with how much of the sky it sees; their triangles.
    pub blocks: (Vec<(Corner, f32)>, Vec<[u32; 3]>),
    /// What dripped from its roof and rose from its floor, the same way.
    pub drips: (Vec<(Corner, f32)>, Vec<[u32; 3]>),
    /// How near the rock each corner of those is, 1 at it to 0 a hand or two off.
    pub rooted: Vec<f32>,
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
        let (far, size) = (length_of(to).max(1e-6), length_of(self.out));
        if far * far > NEAR * size {
            return (dot(to, out) / far).max(0.0) * (dot(to, self.out) / far).max(0.0) / (PI * far * far);
        }
        let r = self.round.map(|c| less(c, at));
        let edge = |k: usize| {
            let v = cross(r[k], r[(k + 1) % 4]);
            let l = length_of(v);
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
        // (Its two sheets as rings: by them the light in it is told, what lies on its floor and what hangs in it.)
        let mesh = Mesh::of(&*self.cave, self.open());
        let ways: Vec<V3> = mesh.corners.iter().map(|c| self.chart.way([f64::from(c.at[0]), f64::from(c.at[2])], radius)).collect();
        let mut land = vec![0.0; ways.len()];
        ground.beds(p, &ways, &mut land);
        let over: Vec<f32> = land.iter().zip(&mesh.corners).map(|(l, c)| (l - self.high) as f32 - c.at[1]).collect();
        // (Its mouth's, and those of a hole in a hall's roof.)
        let hole = self.cave.hole();
        let mouth = opened(&mesh, &over, &|at| !hole.is_some_and(|h| h.by(at)));
        let fell = opened(&mesh, &over, &|at| hole.is_some_and(|h| h.by(at)));
        let openings = [&mouth, &fell].map(|p| Opening::of(p));
        let pieces: Vec<Piece> = mouth.into_iter().chain(fell).collect();
        let light = self.light(&mesh, pieces);
        let sky: Vec<f32> = mesh.corners.iter().enumerate().map(|(n, c)| { let r = (n / mesh.ring).min(mesh.rings.len() - 1); light.seen(c, (r, mesh.rings[r]), None) }).collect();
        let land = |at: [f64; 2]| ground.bed(p, self.chart.way(at, radius)) - self.high;
        let beds = |at: &[[f64; 2]]| -> Vec<f64> {
            let mut all = vec![0.0; at.len()];
            ground.beds(p, &at.iter().map(|at| self.chart.way(*at, radius)).collect::<Vec<_>>(), &mut all);
            all.iter().map(|l| l - self.high).collect()
        };
        let mut blocks = (Vec::new(), Vec::new());
        // Its walls to where they come out of the land.
        let (net, under) = self.cut(&beds);
        let walls = lids::ended(&net, &under);
        let lid = lids::lid(&walls.rim, &beds);
        let gaps = [false, true].map(|there| Gap::of(&lid, &|at| hole.is_some_and(|h| h.by(at)) == there));
        self.blocks(&mesh, (&sky, &over), rubble, (land, &gaps), &mut blocks);
        let on = |r: usize| (0..=mesh.columns).map(|k| sky[r * mesh.ring + k]).sum::<f32>() / (mesh.columns + 1) as f32;
        let day = mesh.rings.iter().enumerate().map(|(r, s)| (*s, on(r))).collect();
        let (drips, rooted) = self.drips(&mesh, &sky, &walls);
        let mut sky = self.carved(&walls, &light, &mesh.rings);
        let Ended { corners, faces, rim, mut over } = walls;
        let mut mesh = Mesh { corners, faces, ..Mesh::default() };
        let lava = matches!(self.cave, Cave::Lava(_));
        let roof = |at: [f64; 2]| self.cave.at(at).map(|h| h.roof);
        brows::browed(&rim, (self.own(), lava), (&beds, roof), (&mut mesh.corners, &mut mesh.faces), (&mut sky, &mut over));
        lids::spilt(&rim, land, (&mut mesh, &mut sky, &mut over));
        Some(Walled { rooted, drips, blocks, openings, gaps, lid, day, mesh, sky, over })
    }
    /// Its walls as their rock is built (C12), and how much land lies over each of their corners.
    fn cut(&self, beds: &dyn Fn(&[[f64; 2]]) -> Vec<f64>) -> (Net, Vec<f32>) {
        let field = self.field(beds);
        let net = net(&field);
        let place = |c: &Corner| [c.at[0], c.at[2]].map(f64::from);
        let mut under: Vec<f32> = net.corners.iter().map(|c| field.land.at(place(c)) as f32 - c.at[1]).collect();
        let near: Vec<usize> = (0..under.len()).filter(|n| under[*n] < DEEP).collect();
        let high = beds(&near.iter().map(|n| place(&net.corners[*n])).collect::<Vec<_>>());
        near.iter().zip(high).for_each(|(n, l)| under[*n] = l as f32 - net.corners[*n].at[1]);
        (net, under)
    }
    fn field(&self, beds: impl FnOnce(&[[f64; 2]]) -> Vec<f64>) -> Field<'_> {
        Field::new(&*self.cave, (self.own(), matches!(self.cave, Cave::Lava(_))), Land::over(&*self.cave, beds))
    }
    /// How its rock is built, as its walls are.
    pub fn beds(&self) -> Build {
        self.field(|at| vec![0.0; at.len()]).build
    }
    fn own(&self) -> u32 {
        self.cell.i ^ (self.cell.j << 12)
    }
    /// How far a place of its walls may wander from where it was cut, 0 to 1, under so much land, m: not on the floor one walks, nor where it comes out of the land.
    pub fn free(&self, at: [f32; 3], over: f32) -> f32 {
        let line = self.cave.line();
        let [s, right] = line.beside([at[0], at[2]].map(f64::from));
        // (The sides of its mouth, which one walks, all the way out.)
        let half = if mouths::spreads(&*self.cave, s) > 0.0 { self.cave.wide_at(s) } else { 0.85 * self.cave.half_at(s) };
        let floor = self.cave.here([s, right.clamp(-half, half)]).map_or(f64::MAX, |h| h.floor);
        (smooth(FREE[0], FREE[1], f64::from(over)) * smooth(HIGH[0], HIGH[1], f64::from(at[1]) - floor)) as f32
    }
    /// The light in it: how much of each piece of the opening is seen from where, and what the walls round a place give back.
    fn light(&self, mesh: &Mesh, pieces: Vec<Piece>) -> Light<'_> {
        let many = mesh.rings.len();
        let asked: Vec<usize> = (0..many).step_by(ASKED).chain([many - 1]).collect();
        let clear: Vec<[Vec<f64>; ACROSS.len()]> = asked.iter().map(|r| {
            let s = mesh.rings[*r];
            let half = self.cave.wide_at(s);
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
            let reach = 1.2 * self.cave.wide_at(mesh.rings[r]);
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
    /// How much of the sky each corner of those walls sees.
    fn carved(&self, walls: &Ended, light: &Light, rings: &[f64]) -> Vec<f32> {
        walls.corners.iter().zip(&walls.over).map(|(c, over)| {
            let [s, right] = self.cave.line().beside([c.at[0], c.at[2]].map(f64::from));
            let seen = light.seen(c, (rings.partition_point(|r| *r < s).min(rings.len() - 1), s), Some(right));
            // (By the land under the open sky it is as light as that: level with its opening it sees next to none of it, and a black kerb stood there.)
            if s > self.open() {
                return seen;
            }
            // (As much as a pit's side does, or its face, however deep: what stands right before it has no roof.)
            let bare = |h: Option<Sheets>| h.is_some_and(|h| h.roof > f64::from(c.at[1] + over));
            let lit = BEFORE.iter().find(|(by, _)| bare(self.cave.at([0, 2].map(|k| f64::from(c.at[k] + by * c.out[k]))).or_else(|| self.cave.here([s, 0.98 * right]))));
            lit.map_or(seen, |(_, much)| seen.max(much * mix(PIT, f64::from(OPEN), 1.0 - smooth(0.0, 1.0, f64::from(over / SHADES))) as f32 * (0.55 + 0.45 * c.out[1]).max(0.0)))
        }).collect()
    }
    /// Its stones that dripped, each as light as the roof it hangs from and the floor it stands on.
    fn drips(&self, mesh: &Mesh, sky: &[f32], walls: &Ended) -> ((Vec<(Corner, f32)>, Vec<[u32; 3]>), Vec<f32>) {
        let (mut corners, mut faces, mut light, mut rooted) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (n, d) in self.cave.drips().iter().enumerate() {
            let Some(h) = self.cave.at(d.at) else { continue };
            let (ring, under) = self.under(mesh, d.at);
            let [floor, roof] = [sky[ring * mesh.ring + under], sky[mesh.roof(ring, under)]];
            let Some((d, h)) = drips::rooted(d, h, (&walls.corners, &walls.faces)) else { continue };
            drips::laid(&d, h, self.cell.i ^ n as u32, &mut corners, &mut faces);
            rooted.extend(corners[rooted.len()..].iter().map(|c: &Corner| drips::by_its_rock(&d, h, f64::from(c.at[1])) as f32));
            // (At its root as light as the roof there, at its foot as the floor.)
            light.extend(corners[light.len()..].iter().zip(&rooted[light.len()..]).map(|(c, by)| {
                let end = if f64::from(c.at[1]) > f64::midpoint(h.floor, h.roof) { roof } else { floor };
                (floor + roof) / 2.0 * (1.0 - by) + end * by
            }));
        }
        ((corners.into_iter().zip(light).collect(), faces), rooted)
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
            // (Under the open sky it is as light as what stands on the land.)
            let open = over[mesh.roof(ring, under)] <= 0.0;
            // (Where its sides run out over lower land, on that.)
            let high = h.floor.min(land(b.at));
            laid(&forms[n % SHAPES], b, high, sky[ring * mesh.ring + under].max(if open { OPEN } else { 0.0 }), all);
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
                // (Where its floor comes out of the land: its sides go on over it.)
                let many = mesh.columns;
                let Some(near) = (0..=many).map(|k| if near == 0 { k } else { many - k }).find(|k| over[ring * mesh.ring + k] > 0.0) else { continue };
                let [a, b] = [near, far].map(|k| mesh.corners[ring * mesh.ring + k].at.map(f64::from));
                let l = length_of([a[0] - b[0], a[2] - b[2]]).max(1e-6);
                // (The most and the largest by its edge, a few some ten metres out.)
                let far = out * out * out;
                let wide = 0.16 + 1.3 * wide * wide * wide * (1.0 - 0.6 * far);
                let off = 0.3 * wide + 9.0 * far;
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
        let looks = (length_of(less(to, from)) / APART).clamp(LOOKS[0], LOOKS[1]).ceil();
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
        let over = ((right / self.of.cave.wide_at(s) - ACROSS[0]) / (ACROSS[1] - ACROSS[0])).clamp(0.0, (ACROSS.len() - 1) as f64);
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
    // (A form's own 0 is the ground a stone of the land stands in, most of it under: laid by that, the large ones were all but buried.)
    let low = model.corners.chunks_exact(CORNER).fold(f32::MAX, |low, c| low.min(c[1]));
    corners.extend(model.corners.chunks_exact(CORNER).map(|c| {
        let (at, out) = (turned(&c[..3]), turned(&c[3..6]));
        let at = [b.at[0] + at[0] * b.wide, high + (at[1] - f64::from(low) - SUNK) * b.wide * b.flat(), b.at[1] + at[2] * b.wide];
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
        let size = length_of(out);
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
        Piece { at: at.map(|v| v / size), out, round, share: (size / length_of(whole).max(1e-6)).min(1.0) }
    }).collect()
}
impl Opening {
    /// How much of the sun's light comes in through it to a place of the cave (`to`: the sun's way, in the cave), 0 to 1: as `cave.wgsl` `caveSun_` has it on its walls.
    pub fn lets(&self, at: V3, to: V3) -> f64 {
        let n = cross(self.axes[0], self.axes[1]);
        let long = length_of(n);
        if long < 1e-9 {
            return 0.0;
        }
        let (far, falls) = (dot(less(self.at, at), n) / long, dot(to, n) / long);
        if far * falls <= 0.0 {
            return if far.abs() < 0.3 || far * n[1] < 0.0 { 1.0 } else { 0.0 };
        }
        let t = far / falls;
        let q = core::array::from_fn(|k| at[k] + to[k] * t - self.at[k]);
        let off = length_of([dot(q, self.axes[0]), dot(q, self.axes[1])]);
        let soft = 0.03 + 0.012 * t * length_of(self.axes[0]).max(length_of(self.axes[1]));
        1.0 - ((off - 1.0 + soft) / (2.0 * soft)).clamp(0.0, 1.0)
    }
    /// The oval that lies as they do: as far across each way as they are spread.
    fn of(pieces: &[Piece]) -> Opening {
        let size: f64 = pieces.iter().map(|e| length_of(e.out)).sum();
        if size <= 0.0 {
            return Opening::default();
        }
        let sum = |of: &dyn Fn(&Piece) -> f64| pieces.iter().map(of).sum::<f64>();
        let at: V3 = core::array::from_fn(|i| sum(&|e| e.at[i] * length_of(e.out)) / size);
        let n: V3 = core::array::from_fn(|i| sum(&|e| e.out[i]));
        let unit = |v: V3| v.map(|c| c / length_of(v).max(1e-9));
        let n = unit(n);
        // (Two ways in it; how far it is spread along them, then along its own.)
        let u = unit(cross(if n[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }, n));
        let v = cross(n, u);
        let spread = |a: V3, b: V3| sum(&|e| length_of(e.out) * dot(less(e.at, at), a) * dot(less(e.at, at), b)) / size;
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
