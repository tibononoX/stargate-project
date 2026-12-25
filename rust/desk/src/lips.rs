//! The lips of soil round the rocks sunk in their ground (phase 9, x; today's `mounds.ts`): the ground pushed up a little against each, highest at the
//! rock, as high as it lies deep, so that it looks as if it had been there a long time. Seen in depth by the land's own pixels near the eye
//! (`draw/shaders/made/bulges.wgsl` `moundAt`), its mesh never moved. The nearest go in a block of numbers (`Mounds_`), binned in a grid round the
//! eye so that a pixel looks at the few beside it alone; told again only when the rocks near or the eye's cell change.
use base::bytemuck::Zeroable;
use base::num::V4;
use draw::bound::made::Mounds_;
use forms::rocks::shape::{SIDE, Shape};
use world::map::covers::QuickBiome as Q;
use world::moment::Chart;
use world::numbers::covers::{COVERS, Cover};
use world::patch::trees::Tile;

/// How many lips the block holds; its grid's cells a side, how many of them a cell keeps; how far round the eye it reaches, m.
const MOST: usize = 96;
const GRID: usize = 32;
const SLOTS: usize = 4;
const HALF: f64 = 12.0;
/// Room for so many tiles of rocks from the start: the list is kept while the eye is too high for any (ticket 13).
const TILES: usize = 256;
/// A cell's side, m; how far the eye goes before the block is told again.
const CELL: f64 = 2.0 * HALF / GRID as f64;
const STEP: f64 = 2.0;
/// The least lip that counts and the highest, m; how high one is, of how deep its rock lies and of how wide it is.
const LEAST: f64 = 0.004;
const TOP: f64 = 0.1;
const SUNK: f64 = 0.35;
const BY: f64 = 0.025;
/// Where a lip starts, of the way from its rock's middle to its edge: under it. How wide it is, of that, and a little more, m (the shader's).
const INSET: f64 = 0.8;
const WIDE: f64 = 0.5625;
const PLUS: f64 = 0.03;
/// The lowest a lip is seen, m; how wide round a stone its ground is changed (its ripples dying down, `stoneBy`), of where its lip starts, and a little more, m.
const SEEN: f64 = 0.0015;
const ROUND: f64 = 0.55;
const MORE: f64 = 0.02;
/// How far sideways the land's pixels look for one at the most, m.
const SIDEWAYS: f64 = 0.3;
/// How high over its ground the eye may be for them to be told at all, m: the land's relief in depth ends 10 m from it.
pub const HIGH: f64 = 12.0;

/// Whether a cover (`numbers::covers`) has soil for a lip: not bare rock, nor lava still bare.
pub fn soil(cover: u8) -> bool {
    !matches!(COVERS.get(usize::from(cover)), Some(Cover::Map(Q::BareRock | Q::LavaPlain) | Cover::FreshLava))
}

/// The share of its height under its ground past which a stone pushes it up no more.
const DEEP: f64 = 0.35;
/// What a form covers of its ground, of a stone 1 m across, in its own frame: its middle, the way it is longest, half its length and half its width;
/// how deep it goes under its ground.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Footing {
    middle: [f64; 2],
    along: [f64; 2],
    half: [f64; 2],
    under: f64,
}
/// A form's, from how high its top is over each place (`Shape::heights`) and what share of its height is buried.
pub fn footing(shape: &Shape, buried: f64) -> Footing {
    let cell = 2.0 * shape.half / SIDE as f64;
    let on = |k: usize| [((k % SIDE) as f64 + 0.5) * cell - shape.half, ((k / SIDE) as f64 + 0.5) * cell - shape.half];
    let covered = || shape.heights.iter().enumerate().filter(|h| *h.1 > 0.0).map(|h| on(h.0));
    let many = covered().count();
    if many == 0 {
        return Footing::default();
    }
    let n = many as f64;
    let middle = covered().fold([0.0; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
    // (As an ellipse as spread out as it is: a quarter of its half length squared is its spread that way.)
    let [xx, xz, zz] = covered().fold([0.0; 3], |s, p| {
        let [x, z] = [p[0] - middle[0], p[1] - middle[1]];
        [s[0] + x * x / n, s[1] + x * z / n, s[2] + z * z / n]
    });
    let (mean, off) = (0.5 * (xx + zz), (0.5 * (xx - zz)).hypot(xz));
    let turned = 0.5 * (2.0 * xz).atan2(xx - zz);
    let top = shape.heights.iter().copied().fold(0.0, f32::max);
    // (No higher a lip for one deeper than this: it has lain there long, and its ground has settled round it.)
    let buried = buried.min(DEEP);
    Footing {
        middle,
        along: [turned.cos(), turned.sin()],
        half: [2.0 * (mean + off).sqrt(), 2.0 * (mean - off).max(0.0).sqrt()],
        under: f64::from(top) * buried / (1.0 - buried).max(0.1),
    }
}

/// A lip: its middle on the chart, where it starts round it, how high it is, m.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lip {
    at: [f64; 2],
    from: f64,
    high: f64,
}
/// How wide a lip is by where it starts, m.
fn wide(from: f64) -> f64 {
    WIDE * from + PLUS
}
/// How far from where it starts a stone shows on its ground, m: its lip over `SEEN`, its ripples dying down (the shader's `lipReach_`).
fn reach(l: &Lip) -> f64 {
    (wide(l.from) * (l.high / SEEN).ln().max(0.0).sqrt()).max(1.9 * (ROUND * l.from + MORE))
}
/// How much it shows `d` m from where it starts: its lip's height, m, and what else it does there, as much for a small stone as for a great one.
fn shown(l: &Lip, d: f64) -> f64 {
    if d > reach(l) {
        return 0.0;
    }
    l.high * (-(d / wide(l.from)).powi(2)).exp() + 0.03 * (-(d / (ROUND * l.from + MORE)).powi(2)).exp()
}
/// A rock's lips as it is met where it lies: `at` on the chart, its size, its turn, its ground's lean.
pub fn laid(foot: &Footing, lies: sim::met::Lies, (at, size, turn, lean): ([f64; 2], f64, f64, [f64; 2])) -> impl Iterator<Item = Lip> + use<> {
    lips(foot, (at, size), &sim::met::laid(lies, turn, [-lean[0], 1.0, -lean[1]]))
}
/// A rock's lips, where it lies: `at` on the chart, its size, `to` from its own frame to the world's (`sim::met::laid`). One round it if it is as wide as
/// it is long; two or three along it, else it would show past its flanks. None if too low to count.
pub fn lips(foot: &Footing, (at, size): ([f64; 2], f64), to: &[f64; 9]) -> impl Iterator<Item = Lip> + use<> {
    let on = |[x, z]: [f64; 2]| [to[0] * x + to[6] * z, to[2] * x + to[8] * z];
    let (middle, along) = (on(foot.middle), on(foot.along));
    let [long, across] = foot.half.map(|h| h * size);
    let high = TOP.min(SUNK * foot.under * size + BY * 0.5 * (long + across));
    let many = if high < LEAST || across <= 0.0 {
        0
    } else if long < 1.3 * across {
        1
    } else if long < 2.2 * across {
        2
    } else {
        3
    };
    let from = INSET * if many == 1 { (long * across).sqrt() } else { across };
    let out = INSET * (long - across);
    (0..many).map(move |k| {
        let by = if many == 1 { 0.0 } else { out * (2.0 * k as f64 / (many - 1) as f64 - 1.0) };
        Lip { at: [at[0] + middle[0] * size + along[0] * by, at[1] + middle[1] * size + along[1] * by], from, high }
    })
}

/// The corner of the grid round the eye, on whole steps: the same cells while it moves within one.
fn corner(eye: [f64; 2]) -> [f64; 2] {
    eye.map(|e| (e / STEP).floor() * STEP - HALF)
}
/// Each cell's lips, their numbers from 1, 0 for none.
type Cells = [[u8; SLOTS]; GRID * GRID];
/// The block's numbers, of the nearest of some lips (sorted by it, the farthest let go).
fn block(all: &mut Vec<Lip>, eye: [f64; 2], out: &mut Mounds_) {
    let off = |l: &Lip| (l.at[0] - eye[0]).hypot(l.at[1] - eye[1]) - l.from;
    // (Those that show within the grid wherever the eye goes before the block is told again: by less, one came all at once.)
    all.retain(|l| off(l) < HALF + 1.5 * STEP + reach(l));
    all.sort_unstable_by(|a, b| off(a).total_cmp(&off(b)));
    // (How far from the eye none is missing, wherever it goes before the block is told again.)
    let left = all.iter().skip(MOST).map(|l| off(l) - reach(l)).fold(f64::INFINITY, f64::min);
    let whole = if all.is_empty() { 0.0 } else { (left - 1.5 * STEP).clamp(1.0, HALF - STEP) };
    all.truncate(MOST);
    *out = Mounds_::zeroed();
    let from = corner(eye);
    let mut told: Cells = [[0; SLOTS]; GRID * GRID];
    out.moundsAt_ = V4::new(from[0] as f32, from[1] as f32, CELL as f32, whole as f32);
    for (k, l) in all.iter().enumerate() {
        out.mound_[k] = V4::new(l.at[0] as f32, l.at[1] as f32, l.from as f32, l.high as f32);
        // (In each cell it reaches, the land's pixels looking so far sideways: over the one that shows the least there, if the cell is full. The lowest
        // went first, and a stone beside a full cell had its lip cut along a straight line; so had its ripples, by a great one's lip alone.)
        let reach = l.from + reach(l) + SIDEWAYS;
        let cells = |a: usize| {
            let on = |v: f64| ((v - from[a]) / CELL).floor().clamp(0.0, GRID as f64 - 1.0) as usize;
            on(l.at[a] - reach)..=on(l.at[a] + reach)
        };
        for j in cells(1) {
            for i in cells(0) {
                let slots = &mut told[j * GRID + i];
                let shows = |l: &Lip| {
                    let off = |a: usize, n: usize| {
                        let least = from[a] + n as f64 * CELL;
                        (least - SIDEWAYS - l.at[a]).max(l.at[a] - least - CELL - SIDEWAYS).max(0.0)
                    };
                    shown(l, (off(0, i).hypot(off(1, j)) - l.from).max(0.0))
                };
                let high = |s: u8| if s == 0 { 0.0 } else { shows(&all[usize::from(s) - 1]) };
                let low = (0..SLOTS).min_by(|a, b| high(slots[*a]).total_cmp(&high(slots[*b]))).unwrap_or(0);
                if high(slots[low]) < shows(l) {
                    slots[low] = k as u8 + 1;
                }
            }
        }
    }
    for (four, cells) in out.moundCell_.iter_mut().zip(told.chunks_exact(4)) {
        *four = V4::new(i32::from_le_bytes(cells[0]), i32::from_le_bytes(cells[1]), i32::from_le_bytes(cells[2]), i32::from_le_bytes(cells[3]));
    }
}

/// The block as it was told last: from which tiles, which chart, which cell.
pub struct Lips {
    told: Option<(Chart, [f64; 2])>,
    tiles: Vec<Tile>,
    all: Vec<Lip>,
    block: Box<Mounds_>,
}
impl Default for Lips {
    fn default() -> Lips {
        Lips { told: None, tiles: Vec::with_capacity(TILES), all: Vec::with_capacity(4 * MOST), block: Box::new(Mounds_::zeroed()) }
    }
}
impl Lips {
    /// Where the lip that shows best from a place stands on the chart, of those told last: the highest for how far it is.
    pub fn best(&self, eye: [f64; 2]) -> Option<[f64; 2]> {
        let shows = |l: &Lip| l.high / (1.0 + (l.at[0] - eye[0]).hypot(l.at[1] - eye[1]));
        self.all.iter().max_by(|a, b| shows(a).total_cmp(&shows(b))).map(|l| l.at)
    }
    /// This beat's, none (`None`) where no rock is near: the tiles there are, the chart, the eye on it, and what gathers the lips of the rocks within so
    /// many m of it. Gives the block to be told to the card, if it changed.
    pub fn beat<I: Iterator<Item = Tile>>(&mut self, near: Option<(impl Fn() -> I, &Chart, [f64; 2])>, gather: impl FnOnce(&mut dyn FnMut(Lip), f64)) -> Option<&Mounds_> {
        let Some((tiles, chart, eye)) = near else {
            self.told.take()?;
            *self.block = Mounds_::zeroed();
            return Some(&self.block);
        };
        let from = corner(eye);
        if self.told.as_ref().is_some_and(|(c, f)| c == chart && *f == from) && self.tiles.iter().copied().eq(tiles()) {
            return None;
        }
        self.told = Some((*chart, from));
        self.tiles.clear();
        self.tiles.extend(tiles());
        self.all.clear();
        let all = &mut self.all;
        gather(&mut |l| all.push(l), HALF + 6.0);
        block(&mut self.all, eye, &mut self.block);
        Some(&self.block)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cell's lips, as the shader reads them.
    fn cell(b: &Mounds_, n: usize) -> [u8; SLOTS] {
        let c = b.moundCell_[n / 4];
        [c.x, c.y, c.z, c.w][n % 4].to_le_bytes()
    }
    /// What the shader works out at a place of the chart (`moundAt` of its cell's).
    fn high_at(b: &Mounds_, p: [f64; 2]) -> f64 {
        let g = [0, 1].map(|a| (p[a] - f64::from([b.moundsAt_.x, b.moundsAt_.y][a])) / f64::from(b.moundsAt_.z));
        if b.moundsAt_.w < 0.5 || g.iter().any(|v| *v < 0.0 || *v >= GRID as f64) {
            return 0.0;
        }
        cell(b, g[1] as usize * GRID + g[0] as usize).iter().filter(|k| **k > 0).fold(0.0, |most: f64, k| {
            let m = b.mound_[usize::from(*k) - 1];
            let d = ((p[0] - f64::from(m.x)).hypot(p[1] - f64::from(m.y)) - f64::from(m.z)).max(0.0);
            most.max(f64::from(m.w) * (-(d / wide(f64::from(m.z))).powi(2)).exp())
        })
    }
    /// A slab twice as long as it is wide, its long side along x, a third of it buried.
    fn slab() -> Footing {
        let half = 0.6;
        let cell = 2.0 * half / SIDE as f64;
        let heights = (0..SIDE * SIDE).map(|k| {
            let [x, z] = [((k % SIDE) as f64 + 0.5) * cell - half, ((k / SIDE) as f64 + 0.5) * cell - half];
            if (x / 0.5).powi(2) + (z / 0.25).powi(2) < 1.0 { 0.2 } else { -1.0 }
        });
        footing(&Shape { pieces: Vec::new(), heights: heights.collect(), half }, 1.0 / 3.0)
    }
    const LEVEL: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

    #[test]
    fn a_form_s_footing_is_as_long_as_wide_and_as_deep_as_it_lies() {
        let f = slab();
        assert!((f.half[0] - 0.5).abs() < 0.03 && (f.half[1] - 0.25).abs() < 0.03, "{f:?}");
        assert!(f.along[0].abs() > 0.999 && f.middle.iter().all(|m| m.abs() < 1e-6), "{f:?}");
        assert!((f.under - 0.1).abs() < 1e-6, "as much again of its height under as a third of it: {f:?}");
    }
    #[test]
    fn soil_stands_against_a_rock_and_falls_away_from_it() {
        let mut all: Vec<Lip> = lips(&slab(), ([3.0, -2.0], 1.5), &LEVEL).collect();
        assert_eq!(all.len(), 2, "two along a slab twice as long as wide");
        let mut b = Mounds_::zeroed();
        block(&mut all, [0.0, 0.0], &mut b);
        let top = SUNK * 0.1 * 1.5 + BY * 0.5 * 1.5 * 0.75;
        // (At its flank and at its end, half as high as at its highest, under it; a step away, lower; three metres away, none.)
        for (way, edge) in [([1.0, 0.0], 0.75), ([0.0, 1.0], 0.375)] {
            let at = |d: f64| high_at(&b, [3.0 + way[0] * (edge + d), -2.0 + way[1] * (edge + d)]);
            assert!(at(0.0) > 0.5 * top && at(0.0) <= 1.05 * top, "{way:?}: {} of {top}", at(0.0));
            assert!(at(0.2) < at(0.0) && at(0.4) < at(0.2) && at(3.0) == 0.0, "{way:?}");
        }
    }
    #[test]
    fn a_crowd_keeps_its_nearest_and_every_lip_shows_across_its_cells() {
        // (As many as four a cell hold, a metre and a half apart, more than the block's.)
        let mut all: Vec<Lip> = (0..400).map(|k| Lip { at: [f64::from(k % 20) * 1.5 - 15.0, f64::from(k / 20) * 1.5 - 15.0], from: 0.1, high: 0.01 + 1e-5 * f64::from(k) }).collect();
        let eye = [0.7, -0.3];
        let mut b = Mounds_::zeroed();
        block(&mut all, eye, &mut b);
        assert_eq!(all.len(), MOST);
        assert!(all.windows(2).all(|w| (w[0].at[0] - eye[0]).hypot(w[0].at[1] - eye[1]) <= (w[1].at[0] - eye[0]).hypot(w[1].at[1] - eye[1])));
        assert!((0..GRID * GRID).flat_map(|n| cell(&b, n)).all(|k| usize::from(k) <= MOST));
        // (One alone, by the edge of its cell, is there from the next cell too: no step where two meet.)
        let edge = 2.0 * CELL;
        let mut one = vec![Lip { at: [edge - 0.02, 0.5], from: 0.3, high: 0.05 }];
        block(&mut one, [0.5, 0.5], &mut b);
        let (this, next) = (high_at(&b, [edge - 0.001, 1.0]), high_at(&b, [edge + 0.001, 1.0]));
        assert!(this > 0.01 && (this - next).abs() < 1e-3, "{this} {next}");
    }
    #[test]
    fn a_full_cell_keeps_the_lips_that_show_there() {
        // (Five high ones that hardly reach a cell, a low one in its midst.)
        let mut all: Vec<Lip> = [[1.65, 0.5], [-0.9, 0.5], [0.5, 1.65], [0.5, -0.9], [1.65, 0.7]].map(|at| Lip { at, from: 0.3, high: 0.1 }).to_vec();
        all.push(Lip { at: [0.5, 0.5], from: 0.15, high: 0.02 });
        let mut b = Mounds_::zeroed();
        block(&mut all, [0.5, 0.5], &mut b);
        let n = (HALF / CELL) as usize;
        assert!(cell(&b, n * GRID + n).iter().all(|k| *k > 0), "not full");
        assert!(high_at(&b, [0.5, 0.5]) > 0.019 && b.moundsAt_.w == (HALF - STEP) as f32, "{}", high_at(&b, [0.5, 0.5]));
        // (As the shader reads them.)
        let shader = include_str!("../../draw/shaders/made/bulges.wgsl");
        assert!(shader.contains(&format!("c.y * {} + (c.x >> 2u)", GRID / 4)) && shader.contains(&format!("g.x >= {GRID}.0")));
        for part in [format!("{WIDE} * m.z + {PLUS}"), format!("{ROUND} * m.z + {MORE}"), format!("m.w / {SEEN}")] {
            assert!(shader.contains(&part), "{part}");
        }
        assert!(shader.contains("vec4i(own & 255, (own >> 8u) & 255, (own >> 16u) & 255, (own >> 24u) & 255)"));
    }
    /// The gate's legs, as the shader has them at the ground (`offLegs_`), are the ring's own there: from its inner edge to its outer one, as thin as it is.
    #[test]
    fn the_ground_meets_the_gate_s_legs_by_their_own_outline() {
        use forms::gate::layout::{BAND, RADIUS, RISE, frame_at, rim_at, ring_at, slope_at, tile_at};
        let shader = include_str!("../../draw/shaders/made/bulges.wgsl");
        let told = |name: &str| -> Vec<f64> {
            let line = shader.lines().find(|l| l.starts_with(&format!("const {name}:"))).and_then(|l| l.split_once(" = ")).expect("its line").1;
            let line = line.replace("vec2f", "").replace("vec3f", "").replace("array<, 5>", "");
            line.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|n| n.parse().ok()).collect()
        };
        let (leg, thick) = (told("LEG_"), told("LEG_THICK_"));
        assert!(leg.len() == 3 && thick.len() == 10, "{leg:?} {thick:?}");
        let centre = forms::gate::told::centre_for(forms::gate::told::Footing::Buried);
        assert!((leg[2] - centre).abs() < 2e-3, "its middle {centre} m over its ground");
        for (x, r) in [(leg[0], BAND.opening), (leg[1], BAND.outer)] {
            assert!((x.hypot(leg[2]) - r * RADIUS).abs() < 1e-3, "{x}");
        }
        for k in 0..=50 {
            let r = BAND.opening + (BAND.outer - BAND.opening) * f64::from(k) / 50.0;
            let true_ = RADIUS
                * match r {
                    r if r < BAND.tiles[0] => rim_at(r),
                    r if r < BAND.rim => tile_at(r),
                    r if r < BAND.lip => ring_at(r),
                    r if r < BAND.scales[1] => slope_at(r),
                    _ => frame_at(r),
                };
            let i = (1..4).find(|i| r * RADIUS < thick[2 * i]).unwrap_or(4);
            let [x0, y0, x1, y1] = [thick[2 * i - 2], thick[2 * i - 1], thick[2 * i], thick[2 * i + 1]];
            let its = y0 + (y1 - y0) * (r * RADIUS - x0) / (x1 - x0);
            assert!((its - true_).abs() < 0.04, "{r}: {its} m, not {true_}");
        }
        assert!((thick[1] - RISE.inside * RADIUS).abs() < 2e-3 && (thick[9] - RISE.edge * RADIUS).abs() < 2e-3);
    }
    #[test]
    fn the_block_is_told_again_only_when_the_eye_s_cell_or_the_tiles_change() {
        let tile = |i: i32| Tile { face: 0, i, j: 0, what: world::patch::trees::What::Big };
        let mut l = Lips::default();
        let chart = Chart::default();
        let mut gathered = 0;
        let mut beat = |l: &mut Lips, tiles: &[Tile], eye: [f64; 2]| l.beat(Some((|| tiles.iter().copied(), &chart, eye)), |_, _| gathered += 1).is_some();
        assert!(beat(&mut l, &[tile(1)], [0.5, 0.5]));
        assert!(!beat(&mut l, &[tile(1)], [1.5, 0.5]));
        assert!(beat(&mut l, &[tile(1)], [2.5, 0.5]));
        assert!(beat(&mut l, &[tile(1), tile(2)], [2.5, 0.5]));
        let none: Option<(fn() -> core::iter::Empty<Tile>, &Chart, [f64; 2])> = None;
        assert!(l.beat(none, |_, _| ()).is_some() && l.beat(none, |_, _| ()).is_none(), "let go once");
        assert_eq!(gathered, 3);
    }
}
