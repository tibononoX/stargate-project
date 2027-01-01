//! A world's trees far off, by the tile: each tile within the trees' reach of the eye made on the jobs' threads (its trees as they stand on the chart),
//! kept on the card, and drawn while it is in view: as dots, and, where it is near enough, by its trees' pictures. A beat lists no tree: only tiles.
//! The chart laid anew (every 1,500 m, `Chart::follow`), each tile within reach is moved onto it, on the card by its move (draw `Moves`), here where
//! its patches are seen and hide (`spread.rs`); none is made again (the owner, 2026-12-21: "the trees reappearing twice in this video", every tile
//! within 6.5 km let go at once and made again, a dozen at a time).
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use draw::trees::Stood;
use world::moment::{Chart, moved_by};
use world::patch::stand::Cell;
use world::patch::trees::{TILE, Tile, What};
use world::woods::{PATCH, PATCHES, Standing, Woods};
use world::worlds::Placed;

use crate::card::Card;
use crate::crests::{Crests, Heights};
use crate::loading::Haste;
use crate::sight::Sight;
use crate::spread::{Spot, Spread};

/// So many tiles asked of the jobs at a time; so many kept on the card at the most, before those out of reach are let go: 1,600 to the 6.5 km
/// trees were drawn to at every quality, as many as the square of the reach the Graphics setting gives (`kept`), to Ultra's 8 km.
const AT_ONCE: usize = 12;
const KEPT: usize = 2424;
/// So many of them a beat the card works out what would grow in, as one plays, and while none is seen (`draw::sprouts`).
const BY_THE_CARD: [usize; 2] = [1, 16];

fn kept(reach: f64) -> usize {
    ((1600.0 * (reach / 6500.0).powi(2)).ceil() as usize).min(KEPT)
}

/// How far a far tree fades out past its own chance's reach, in octaves of how many it stands for: as the dots' `FADES_` (tools/today/modules.mjs).
pub const FADES: f64 = 0.5;
/// From how many trees one stands for on it is a group of the last level, a little over (the dots' `standsNow` over 64).
const LAST_FROM: f64 = 78.0;
/// A tile's trees are listed by their chance, and counted under so many bounds of it, each √2 below the one before: those whose chance is past
/// their reach at the tile's nearest are not drawn as dots.
const CHANCES: usize = 32;

/// Which of the pool stand somewhere: a bit each.
type Kinds = [u64; 4];
/// Who works out what would grow in a tile's cells: the job that makes it; the card, if its trees are not kept already; the card, told and waited for; the card,
/// its answer there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Grows {
    #[default]
    Here,
    ByTheCard,
    Told,
    There,
}
/// Where a tile is made, by a hand of the jobs': what it is asked (the world, the chart, which kind each kind is drawn as, the tile), the woods it
/// makes it with, its own; then the tile's trees on the chart, and the ball they all stand in there. Kept from tile to tile: asking takes no memory.
#[derive(Default)]
struct Room {
    of: Option<(Arc<Placed>, Chart, Arc<[usize]>, Tile)>,
    /// How high each of the pool reaches over its foot, in its size's metres (`pool.rs` `tops`); NaN, not grown yet.
    tops: Arc<[f64]>,
    /// How tall each stands, as its bend is drawn (`pool.rs` `heights`).
    heights: Arc<[f64]>,
    woods: Option<Woods>,
    grows: Grows,
    /// What the card found would grow in its cells and round them (`Grows::There`).
    cells: Vec<Cell>,
    stood: Vec<Stood>,
    middle: [f64; 3],
    radius: f64,
    /// How high its highest tree reaches at the most, m over the gate's ground.
    top: f64,
    kinds: Kinds,
    chances: Chances,
    hides: Hides,
    /// How high its trees stand, square by square: taken with them.
    crests: Option<Box<Heights>>,
    /// Its trees by the patch, each with the patch it stands in and how high its top is, m over the gate's ground, before they are sorted; then sorted.
    by: Vec<(usize, f64, Stood)>,
    patches: Patches,
}
/// A tile's trees by the patch, for their pictures near (`Afield::beat`): sorted by the patch, where each patch's begin (and the last's end), and the
/// ball each stands in, its middle and how far round, how high at the most, m over the gate's ground.
#[derive(Default)]
struct Patches {
    trees: Vec<Stood>,
    ends: [u32; PATCHES + 1],
    balls: [[f64; 5]; PATCHES],
}
impl Patches {
    /// Its patches, the nearest to the eye first.
    fn nearest_first(&self, spot: &Spot, eye: [f64; 3]) -> [usize; PATCHES] {
        let off = self.balls.map(|[x, y, z, round, _]| spot.off_ball(eye, [x, y, z], round));
        let mut all = core::array::from_fn(|k| k);
        all.sort_unstable_by(|a: &usize, b| off[*a].total_cmp(&off[*b]).then(a.cmp(b)));
        all
    }
}
/// How far round its foot a tree's crown may reach, m.
const CROWN: f64 = 12.0;
struct There {
    /// Which tile, where it stands: what follows is on the chart it was laid on.
    spot: Spot,
    kinds: Kinds,
    chances: Chances,
    hides: Hides,
    patches: Patches,
}
/// What each of a tile's patches hides of what is behind it (`sight.rs`): where its middle is on the chart, how far round it it is whole, m, and how
/// high nothing of it is under, m over the gate's ground; NaN: it hides nothing.
type Hides = [[f64; 4]; PATCHES];
/// A patch's thick wood hides what is behind it so high over its ground, m: so many of its trees (today's glWoods.ts `SOLID`).
const THICK: (u32, f64) = (70, 8.0);
/// How high over its foot a tree whose model is not grown yet may reach, m (the tiles' balls are as high again).
const TALLEST: f64 = 60.0;
/// Where its ground is not known, a patch where trees stand all over hides by their lowest foot: so many of them (`SOLID.some`).
const SOME: u32 = 6;
/// How many of a tile's trees have a chance under each bound (1, then each √2 below), and the largest and the smallest of them.
#[derive(Clone, Copy, Default)]
struct Chances {
    under: [u32; CHANCES],
    largest: f64,
    least: f64,
}
impl Chances {
    fn of(stood: &[Stood]) -> Chances {
        let under = core::array::from_fn(|j| stood.partition_point(|s| f64::from(s.how[2]) < (-0.5 * j as f64).exp2()) as u32);
        let sizes = || stood.iter().map(|s| f64::from(s.place[3]));
        Chances { under, largest: sizes().fold(0.0, f64::max), least: sizes().fold(f64::INFINITY, f64::min) }
    }
    /// How many of its first trees may be left at all as dots seen from `off` m at the nearest (the dots' `standsFor`, `leftNow`): the rest's
    /// chance is past their reach, faded out.
    fn upto(&self, off: f64, zoom: f64) -> u32 {
        let n = (off * zoom / (self.largest.max(1e-6) * 1000.0)).powi(2).max(1.0);
        let bound = FADES.exp2() / n;
        if bound >= 1.0 || !bound.is_finite() {
            return u32::MAX;
        }
        // (The lowest of the bounds still over it: none of those past it left.)
        self.under[((-2.0 * bound.log2()).floor() as usize).min(CHANCES - 1)]
    }
    /// Whether one of its trees, from `near` to `far` m off, may be on its way from one level of groups to the next, drawn at both (the dots' `upperOf`): none while
    /// each stands for itself alone, none once all are at the last.
    fn turns(&self, near: f64, far: f64, zoom: f64) -> bool {
        far * zoom > 1000.0 * self.least && near * zoom < 1000.0 * LAST_FROM.sqrt() * self.largest
    }
}
pub struct Afield {
    /// The world its tiles are of: another, and all are made again. Which are within reach, and where (another chart, and they are moved onto it).
    world: Option<Arc<Placed>>,
    spread: Spread,
    /// The hands that make tiles, and the tile each is at.
    hands: Vec<(Hand<Room>, Option<Tile>)>,
    there: Vec<There>,
    /// Whether the card may work out what would grow there: not as `STARGATE_TREES_HERE` says, to time the one against the other.
    by_the_card: bool,
    /// How many of this world's the card did.
    by_card: usize,
    /// How high the trees of its tiles stand, for the jumper.
    pub crests: Crests,
    shown: Vec<(u64, u32, bool)>,
    /// Its tiles the eye sees this beat, how far off and which, the nearest first.
    seen: Vec<(f64, u32)>,
    /// The trees drawn by their pictures this beat: those of the patches the eye sees in the tiles near enough.
    afar: Vec<Stood>,
    /// A clearing among them, on the gate's chart (`Forest::show`): its middle and its reach, m; none drawn there by their pictures.
    pub cleared: Option<([f64; 2], f64)>,
    /// The patch they are kept to (`Forest::keep_within`): its middle a place of the planet, its reach, m; none drawn past it.
    pub kept: Option<([f64; 3], f64)>,
    /// The tiles across that patch's rim, each copied onto the card with its trees within it alone (`TRIMMED`), and their chances; the patch on
    /// the chart they were trimmed to.
    trimmed: Vec<(u64, Chances)>,
    trimmed_to: Option<([f64; 2], f64)>,
}
/// A tile's copy trimmed to a patch is kept on the card under its own number and this.
const TRIMMED: u64 = 1 << 63;
impl Default for Afield {
    fn default() -> Afield {
        let hands = (0..AT_ONCE * 6).map(|_| (Hand::new(Room::default(), tiled), None)).collect();
        Afield { world: None, by_card: 0, by_the_card: std::env::var_os("STARGATE_TREES_HERE").is_none(), spread: Spread::with_room(KEPT + AT_ONCE * 6), hands, there: Vec::with_capacity(KEPT + AT_ONCE * 6), crests: Crests::with_room(KEPT + AT_ONCE * 6), shown: Vec::with_capacity(2 * KEPT), seen: Vec::with_capacity(2 * KEPT), afar: Vec::with_capacity(1 << 15), cleared: None, kept: None, trimmed: Vec::new(), trimmed_to: None }
    }
}

/// Trees drawn by their pictures this beat, but those in a clearing (the Ascended Editor's); with none, the game's own path, asking for no memory.
fn stand_afar(afar: &mut Vec<Stood>, (cleared, kept): (Option<([f64; 2], f64)>, Option<([f64; 2], f64)>), trees: impl Iterator<Item = Stood>) {
    match (cleared, kept) {
        (None, None) => afar.extend(trees),
        _ => afar.extend(trees.filter(|s| {
            let at = [f64::from(s.place[0]), f64::from(s.place[2])];
            !cleared.is_some_and(|([cx, cz], r)| (at[0] - cx).hypot(at[1] - cz) < r) && !crate::forest::outside(kept, at)
        })),
    }
}

/// Whether a tile (its middle on the chart now, how far round) lies across the rim of the patch its trees are kept to; none, all past it.
fn across(kept: Option<([f64; 2], f64)>, middle: [f64; 3], radius: f64) -> Option<bool> {
    let Some(([x, z], r)) = kept else { return Some(false) };
    let d = base::sums::far(middle[0] - x, middle[2] - z);
    (r > 0.0 && d - radius <= r).then_some(d + radius > r)
}
/// A tile's copy trimmed to the patch: its number on the card and its chances, made the first time.
fn trimmed(trimmed: &mut Vec<(u64, Chances)>, h: &There, kept: Option<([f64; 2], f64)>, (device, scene): (&wgpu::Device, &mut Scene)) -> (u64, Chances) {
    let k = key(h.spot.tile) | TRIMMED;
    if let Some(t) = trimmed.iter().find(|t| t.0 == k) {
        return *t;
    }
    let made = (k, trim(h, kept, device, scene, k));
    trimmed.push(made);
    made
}
/// A copy of a tile across the rim of the patch its trees are kept to, put on the card under `key`: its trees within the patch alone, by their
/// chance as the dots read them (the Ascended Editor's Nature Viewer); and their chances.
fn trim(h: &There, kept: Option<([f64; 2], f64)>, device: &wgpu::Device, scene: &mut Scene, key: u64) -> Chances {
    let mut within: Vec<Stood> = h.patches.trees.iter().filter(|s| {
        let [x, _, z] = h.spot.now([s.place[0], 0.0, s.place[2]].map(f64::from));
        !crate::forest::outside(kept, [x, z])
    }).copied().collect();
    within.sort_unstable_by(|a, b| a.how[2].total_cmp(&b.how[2]));
    scene.trees.tile_put(device, key, &within, h.spot.told());
    Chances::of(&within)
}

/// What a beat is told: the world; where the eye is over it (`up`) and on the chart (`eye`); how far trees are drawn from it, m, and how far round
/// its place on the ground that is (`round`; none: none is); how far by their pictures;
/// which kind each kind's trees are drawn as; `haste`: all of them waited for, more asked at once, or those of one view; `grown`: whether its trees are all grown: none is
/// asked before, for how high each reaches goes into its tiles (their bend, what they hide).
pub struct Asks<'a> {
    pub place: &'a Arc<Placed>,
    pub up: [f64; 3],
    pub chart: &'a Chart,
    pub eye: [f64; 3],
    pub reach: f64,
    pub round: Option<f64>,
    pub pictured: f64,
    pub own: &'a Arc<[usize]>,
    /// How high each of the pool reaches over its foot, in its size's metres.
    pub tops: &'a Arc<[f64]>,
    pub heights: &'a Arc<[f64]>,
    pub haste: Haste,
    pub grown: bool,
    /// As the far trees are told it (`made::Afar::u_zoom`): how far off they are, for their thinning.
    pub zoom: f64,
}
fn key(t: Tile) -> u64 {
    key_of(t.face, t.i, t.j)
}
/// The number a tile of trees goes by: its face, its place among its face's tiles.
pub fn key_of(face: usize, i: i32, j: i32) -> u64 {
    (face as u64) << 48 | u64::from(i.cast_unsigned()) << 24 | u64::from(j.cast_unsigned())
}
/// A tree as the card is told it: its foot on the chart and its size; its turn, its light, its chance, how thick its wood is round it; its ground's way
/// up, then its half of the planet and its wood's cover (the first bit, then three); which of the pool it is drawn as.
pub fn stood(t: &Standing, [x, z]: [f64; 2], lean: [f64; 2], which: usize, bend: [f32; 4]) -> Stood {
    let l = (lean[0] * lean[0] + 1.0 + lean[1] * lean[1]).sqrt();
    Stood {
        place: [x as f32, t.foot as f32, z as f32, t.size as f32],
        how: [t.told() as f32, t.light as f32, t.chance as f32, t.thick as f32],
        how2: [(-lean[0] / l) as f32, (1.0 / l) as f32, (-lean[1] / l) as f32, f32::from(u8::from(t.south)) + 2.0 * f32::from(t.grove)],
        which: which as u32,
        bend,
    }
}

/// A tile gone on with by its job, what would grow there found by the card; none: the job finds it. (One the pool has no room for is asked for anew.)
fn goes_on(hand: &Hand<Room>, pool: &Pool, cells: Option<&[draw::sprouts::Cell]>) {
    hand.ask(pool, Need::Ahead, |r| {
        r.cells.clear();
        r.cells.extend(cells.into_iter().flatten().map(|c| Cell::from(*c)));
        r.grows = if cells.is_some() { Grows::There } else { Grows::Here };
    });
}

fn tiled(room: &mut Room, _: &Wanted<'_>) {
    let Some((p, chart, own, t)) = &room.of else { return };
    let woods = room.woods.get_or_insert_default();
    let trees = match room.grows {
        Grows::There => woods.tile_of(p, *t, &room.cells),
        Grows::ByTheCard => match woods.tile_or_told(p, *t) {
            Some(trees) => trees,
            None => {
                room.grows = Grows::Told;
                return;
            }
        },
        _ => woods.tile(p, *t),
    };
    room.grows = Grows::Here;
    let lows = woods.lows(p, *t);
    room.stood.clear();
    // (How many of its trees drawn stand in each patch, and their lowest foot.)
    let across = (TILE / PATCH) as usize;
    let mut patches = [(0u32, f64::INFINITY); PATCHES];
    room.by.clear();
    let mut crests = Box::<Heights>::default();
    // (Each one's bend, worked out as the near trees' are: `forest.rs`.)
    let bends = world::bend::tile(&world::bend::Here::of(p), p, chart, *t, &trees, |_| false);
    for (s, b) in trees.iter().zip(&bends) {
        let Some(which) = own.get(s.tree / 7).copied().filter(|o| *o != usize::MAX).map(|o| o * 7 + s.tree % 7) else { continue };
        let (at, lean) = s.on(p, chart);
        let high = room.heights.get(which).copied().filter(|h| h.is_finite()).unwrap_or(0.0);
        let size = s.size * s.shape()[1];
        // (Its true top, as its model is grown; one that lies is no matter to whoever flies.)
        if high > 0.0 {
            crests.stands([t.i * TILE, t.j * TILE], s.cell, s.foot + high * size);
        }
        room.stood.push(stood(s, at, lean, which, crate::bent::tall(crate::bent::told(b), high * size, high <= 0.0)));
        let of = |c: f64, first: i32| (((c - f64::from(first * TILE)) / f64::from(PATCH)).floor() as usize).min(across - 1);
        let k = of(s.cell[1], t.j) * across + of(s.cell[0], t.i);
        patches[k] = (patches[k].0 + 1, patches[k].1.min(s.foot));
        let tall = room.tops.get(which).copied().filter(|t| t.is_finite()).map_or(TALLEST, |t| t * size);
        room.by.push((k, s.foot + tall, *room.stood.last().expect("just put")));
    }
    room.crests = Some(crests);
    // (Each patch on the chart: its middle, and the widest round it its sides hold.)
    let r = p.globe.radius;
    let flat = |i: f64, j: f64| chart.flat(p.globe.from_map(p.lattice.way(t.face, i, j)), r);
    let ([i0, j0], side, mid) = ([f64::from(t.i * TILE), f64::from(t.j * TILE)], f64::from(TILE), f64::from(TILE) / 2.0);
    let (a, b, c, d) = (flat(i0, j0 + mid), flat(i0 + side, j0 + mid), flat(i0 + mid, j0), flat(i0 + mid, j0 + side));
    let (s, u) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let half = (s[0] * u[1] - s[1] * u[0]).abs() / s[0].hypot(s[1]).max(u[0].hypot(u[1])).max(1e-9) / (2.0 * across as f64);
    room.hides = core::array::from_fn(|k| {
        let (n, foot) = patches[k];
        let ground = lows.map(|l| l[k]).or((n >= SOME).then_some(foot));
        let high = ground.map_or(f64::NAN, |g| g + if n >= THICK.0 { THICK.1 } else { 0.0 });
        let p = f64::from(PATCH);
        let [x, z] = flat(i0 + ((k % across) as f64 + 0.5) * p, j0 + ((k / across) as f64 + 0.5) * p);
        [x, z, half, high]
    });
    // (By the patch, for their pictures: each patch's ball round its middle, as wide as its corners and a crown, as high as its tallest may be.)
    room.by.sort_by_key(|b| b.0);
    let mut pictured = Patches { trees: room.by.iter().map(|b| b.2).collect(), ..Default::default() };
    for k in 0..PATCHES {
        let (from, to) = (room.by.partition_point(|b| b.0 < k), room.by.partition_point(|b| b.0 <= k));
        pictured.ends[k + 1] = to as u32;
        let (low, high) = room.by[from..to].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), b| (l.min(f64::from(b.2.place[1])), h.max(b.1)));
        let [x, z, half, _] = room.hides[k];
        let round = half * std::f64::consts::SQRT_2 * 1.2 + CROWN;
        pictured.balls[k] = [x, (low + high) / 2.0, z, round.hypot((high - low) / 2.0), high];
    }
    room.patches = pictured;
    // (By their chance: those left as dots far off are the first.)
    room.stood.sort_unstable_by(|a, b| a.how[2].total_cmp(&b.how[2]));
    room.chances = Chances::of(&room.stood);
    // (The ball they stand in: round their middle, and as high again as a tall tree.)
    let (stood, n) = (&room.stood, room.stood.len().max(1) as f64);
    let middle: [f64; 3] = core::array::from_fn(|k| stood.iter().map(|s| f64::from(s.place[k])).sum::<f64>() / n);
    room.radius = stood.iter().map(|s| (0..3).map(|k| (f64::from(s.place[k]) - middle[k]).powi(2)).sum::<f64>().sqrt()).fold(0.0, f64::max) + 60.0;
    room.middle = middle;
    room.top = room.by.iter().map(|b| b.1).fold(f64::NEG_INFINITY, f64::max);
    room.kinds = [0; 4];
    for s in stood {
        room.kinds[(s.which as usize / 64).min(3)] |= 1 << (s.which % 64);
    }
}

impl There {
    /// One of its trees, on the chart now: its foot and its ground's way (its turn by some millionths of a radian left as it was: `Chart::moved`).
    fn stood(&self, s: &Stood) -> Stood {
        let m = self.spot.moved();
        if m == [1.0, 0.0, 0.0, 0.0] {
            return *s;
        }
        let [x, _, z] = self.spot.now([s.place[0], 0.0, s.place[2]].map(f64::from));
        let [c, n] = [m[0] as f32, m[1] as f32];
        let g = s.how2;
        Stood { place: [x as f32, s.place[1], z as f32, s.place[3]], how2: [c * g[0] - n * g[2], g[1], n * g[0] + c * g[2], g[3]], bend: crate::bent::turned(s.bend, m), ..*s }
    }
}

impl Afield {
    /// Its tiles listed in one order, whichever came first: what is drawn at one depth is then the same each time (a picture's: `views.rs`).
    pub(crate) fn in_order(&mut self) {
        self.there.sort_unstable_by_key(|h| key(h.spot.tile));
    }
    /// Its tiles let go at its next beat, to be made again.
    pub fn away(&mut self) {
        self.world = None;
    }
    /// A beat: the tiles within reach of the eye's place asked for, the nearest first; those made since, onto the card; those the eye sees (`sight`: in
    /// the view, not behind hills nor thick woods) shown. Those within `pictured` m of the eye are drawn by their trees' pictures too: `nearest`, how near the nearest tile
    /// that has each of the pool is.
    pub fn beat(&mut self, (card, scene): (&Card, &mut Scene), pool: &Pool, asks: &Asks<'_>, sight: &Sight, nearest: &mut Vec<f64>) {
        let Asks { place: p, up, chart, eye, reach, round, pictured, zoom, .. } = *asks;
        let planet = p.globe.radius;
        if self.world.as_ref().is_none_or(|w| !Arc::ptr_eq(w, p)) {
            self.world = Some(p.clone());
            self.begun_anew(scene);
        }
        self.spread.onto(chart);
        for (hand, at) in &mut self.hands {
            let Some(tile) = *at else {
                // (One let go while at work: its answer thrown away once it is there.)
                hand.take(|_| ());
                continue;
            };
            // (What would grow there asked of the card: it is gone on with once that is there.)
            if scene.trees.sprouts.asked(key(tile)) {
                self.by_card += usize::from(scene.trees.sprouts.take(key(tile), |cells| { goes_on(hand, pool, cells); cells.is_some() }) == Some(true));
                continue;
            }
            let mut told = None;
            match hand.take(|r| {
                // (Made for another world: not this one's. Laid on another chart, it is moved onto this one.)
                let of = r.of.as_ref().filter(|o| Arc::ptr_eq(&o.0, p) && o.3 == tile)?;
                if r.grows == Grows::Told {
                    told = r.woods.as_ref().map(|w| scene.sprout((&card.device, &card.queue), key(tile), w.told()));
                    return None;
                }
                let spot = self.spread.stands(tile, of.1, (r.middle, r.radius, r.top), planet);
                scene.trees.tile_put(&card.device, key(tile), &r.stood, spot.told());
                Some((There { spot, kinds: r.kinds, chances: r.chances, hides: r.hides, patches: std::mem::take(&mut r.patches) }, r.crests.take()))
            }) {
                At::Working => {}
                // (The land it reads is not on the card: made by the job.)
                At::Done(None) if told == Some(false) => goes_on(hand, pool, None),
                At::Done(None) if told == Some(true) => {}
                At::Done(Some((there, crests))) => {
                    *at = None;
                    self.crests.put(key(tile), crests.unwrap_or_default());
                    self.there.push(there);
                }
                At::Done(None) | At::Free => {
                    *at = None;
                    self.spread.forgets(tile);
                }
                At::Failed => {
                    *at = None;
                    self.spread.fell(tile);
                }
            }
        }
        self.spread.look(p, up, round, What::Trees);
        self.spread.only(p, chart, sight.alone.then_some(sight));
        // (A picture of one view: by the processor alone, the same each time.)
        self.ask(pool, asks, self.by_the_card && asks.haste != Haste::OneView && scene.sprouts_able());
        scene.sprouts_worked((&card.device, &card.queue), BY_THE_CARD[usize::from(asks.haste != Haste::Played)]);
        self.let_go(scene, kept(reach));
        for h in &mut self.there {
            if self.spread.sees(&mut h.spot, planet, (eye, reach)) {
                scene.trees.tile_moved(key(h.spot.tile), h.spot.told());
                scene.trees.tile_moved(key(h.spot.tile) | TRIMMED, h.spot.told());
            }
        }
        self.shown.clear();
        self.afar.clear();
        nearest.clear();
        let bound = self.trimmed_to(chart, planet, scene);
        self.see(eye, sight);
        for &(off, h) in &self.seen {
            let h = &self.there[h as usize];
            // (Kept to a patch: a tile all past it, none of it; one across its rim, as dots by a copy of it, its trees within alone.)
            let Some(across) = across(bound, h.spot.now(h.spot.middle), h.spot.radius) else { continue };
            let (k, chances) = if across { trimmed(&mut self.trimmed, h, bound, (&card.device, scene)) } else { (key(h.spot.tile), h.chances) };
            self.shown.push((k, chances.upto(off, zoom), chances.turns(off, h.spot.far(eye), zoom)));
            if off > pictured {
                continue;
            }
            // (By their pictures, the patches of it the eye sees.)
            let (p, before) = (&h.patches, self.afar.len());
            for k in p.nearest_first(&h.spot, eye) {
                let [x, y, z, round, top] = p.balls[k];
                if p.ends[k + 1] > p.ends[k] && sight.shows_under(h.spot.now([x, y, z]), round, top) {
                    stand_afar(&mut self.afar, (self.cleared.filter(|_| chart.at_gate), bound), p.trees[p.ends[k] as usize..p.ends[k + 1] as usize].iter().map(|s| h.stood(s)));
                }
            }
            if self.afar.len() == before {
                continue;
            }
            for which in (0..256).filter(|w| h.kinds[w / 64] >> (w % 64) & 1 == 1) {
                if nearest.len() <= which {
                    nearest.resize(which + 1, f64::INFINITY);
                }
                nearest[which] = nearest[which].min(off);
            }
        }
        scene.trees.tiles_show(&card.device, &card.queue, &self.shown);
        scene.trees.afar_stand(&card.device, &card.queue, &self.afar);
    }
    /// Which of its tiles the eye sees, the nearest first: the card then leaves out, before painting them, the trees hidden by nearer ones.
    fn see(&mut self, eye: [f64; 3], sight: &Sight) {
        let shows = |h: &There| h.spot.near && sight.shows_under(h.spot.now(h.spot.middle), h.spot.radius, h.spot.top);
        self.seen.clear();
        self.seen.extend(self.there.iter().enumerate().filter(|(_, h)| shows(h)).map(|(k, h)| (h.spot.off(eye), k as u32)));
        self.seen.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    }
    /// The tiles it lacks asked for, the nearest first: none before its trees are all grown. `by_the_card`: whether the card may work out what would grow there.
    fn ask(&mut self, pool: &Pool, asks: &Asks<'_>, by_the_card: bool) {
        let Asks { place: p, chart, own, tops, heights, haste, grown, .. } = *asks;
        let most = if !grown {
            0
        } else if haste != Haste::Played {
            self.hands.len()
        } else {
            AT_ONCE
        };
        let (mut busy, mut from) = (self.hands.iter().filter(|h| h.1.is_some()).count(), 0);
        while busy < most {
            let Some((k, t)) = self.spread.lacks(from) else { break };
            from = k + 1;
            let Some((hand, at)) = self.hands.iter_mut().find(|h| h.1.is_none()) else { break };
            if hand.ask(pool, Need::Ahead, |r| {
                // (Another world's woods are not this one's.)
                if r.of.as_ref().is_some_and(|o| !Arc::ptr_eq(&o.0, p)) {
                    r.woods = None;
                }
                r.of = Some((p.clone(), *chart, own.clone(), t));
                r.tops = tops.clone();
                r.heights = heights.clone();
                r.grows = if by_the_card { Grows::ByTheCard } else { Grows::Here };
            }) {
                *at = Some(t);
                self.spread.knows(t);
                busy += 1;
            }
        }
    }
    /// Tiles out of reach let go, till so many are kept (none: all, those in reach too), each with its copy trimmed to a patch.
    fn let_go(&mut self, scene: &mut Scene, most: usize) {
        while self.there.len() > most {
            let Some(old) = self.there.iter().position(|h| most == 0 || !self.spread.holds(h.spot.tile)) else { break };
            let tile = self.there.swap_remove(old).spot.tile;
            self.spread.forgets(tile);
            let gone = key(tile);
            scene.trees.tile_gone(gone);
            self.crests.gone(gone);
            if let Some(k) = self.trimmed.iter().position(|t| t.0 == gone | TRIMMED) {
                scene.trees.tile_gone(self.trimmed.swap_remove(k).0);
            }
        }
    }
    /// The patch its trees are kept to, on the chart now; the tiles trimmed to another let go.
    fn trimmed_to(&mut self, chart: &Chart, radius: f64, scene: &mut Scene) -> Option<([f64; 2], f64)> {
        let bound = self.kept.map(|(w, r)| (chart.flat(w, radius), r));
        if bound != self.trimmed_to {
            for (k, _) in self.trimmed.drain(..) {
                scene.trees.tile_gone(k);
            }
            self.trimmed_to = bound;
        }
        bound
    }
    /// What the ground and the thick woods of its tiles hide, told to the eye's sight before anything is drawn (`sight.rs`): of those near and
    /// in the view, for what the others hide is not seen either; moved onto the chart now first, the chart laid anew since the last beat.
    pub fn occlude(&mut self, sight: &mut Sight, chart: &Chart, radius: f64) {
        self.spread.onto(chart);
        for h in self.there.iter_mut().filter(|h| h.spot.near) {
            self.spread.moves(&mut h.spot, radius);
            if !sight.hides_from(h.spot.now(h.spot.middle), h.spot.radius) {
                continue;
            }
            for [x, z, half, high] in h.hides.iter().copied().filter(|p| !p[3].is_nan()) {
                sight.stands(moved_by(&h.spot.moved(), [x, z]), half, high);
            }
        }
    }
    /// The tiles whose trees may stand within `reach` of a place on the chart, each way; kept to a patch, as their dots are: none all past it,
    /// the copy of one across its rim.
    pub fn within(&self, at: [f64; 3], reach: f64, into: &mut Vec<u64>) {
        into.clear();
        for s in self.there.iter().map(|h| &h.spot).filter(|s| s.near && (0..3).step_by(2).all(|k| (s.now(s.middle)[k] - at[k]).abs() < reach + s.radius)) {
            match across(self.trimmed_to, s.now(s.middle), s.radius) {
                Some(false) => into.push(key(s.tile)),
                Some(true) => into.extend(self.trimmed.iter().map(|t| t.0).find(|k| *k == key(s.tile) | TRIMMED)),
                None => {}
            }
        }
    }
    /// Another world: what is being made is let go, and the hands' woods with it.
    fn begun_anew(&mut self, scene: &mut Scene) {
        for h in &mut self.hands {
            h.0.stop();
            h.1 = None;
        }
        self.let_go(scene, 0);
        scene.trees.sprouts.let_go();
        self.by_card = 0;
        self.spread.forgets_all();
    }
    /// How many are there: a number that changes as they come.
    pub fn there(&self) -> usize {
        self.there.len()
    }
    /// How many of the tiles waited for are there, how many are not.
    pub fn come(&self) -> (usize, usize) {
        let round = self.spread.awaited();
        let there = self.there.len().min(round);
        (there, round - there)
    }
    /// How many of the tiles within reach are still to come, waited for or not, as the log tells it; nothing where none is.
    pub fn later(&self) -> String {
        let n = self.spread.unknown() + self.hands.iter().filter(|h| h.1.is_some()).count();
        let seen = if self.waits() { ", some of them in the view" } else { "" };
        let card = if self.by_card > 0 { format!(", {} tiles of its far trees by the card", self.by_card) } else { String::new() };
        if n > 0 { format!("{card}, {n} tiles of its far trees still to come{seen}") } else { card }
    }
    /// Whether some of the tiles waited for are still to come.
    pub fn waits(&self) -> bool {
        self.hands.iter().any(|h| h.1.is_some()) || self.spread.lacks(0).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tiles leave out no tree the dots would draw: as far as each one's chance reaches, faded, it is among a tile's first.
    #[test]
    fn none_left_out() {
        let mut stood: Vec<Stood> = (0..4000).map(|k| Stood { place: [0.0, 0.0, 0.0, 0.6 + (k % 7) as f32 * 0.1], how: [0.0, 0.5, ((k * 7919) % 4000) as f32 / 4000.0, 0.0], how2: [0.0; 4], which: 0, bend: draw::trees::BEND }).collect();
        stood.sort_unstable_by(|a, b| a.how[2].total_cmp(&b.how[2]));
        let chances = Chances::of(&stood);
        for (off, zoom) in [(300.0, 1.0), (900.0, 1.0), (1500.0, 1.0), (3000.0, 0.8), (6500.0, 1.2), (40_000.0, 1.0)] {
            let upto = chances.upto(off, zoom) as usize;
            for (k, s) in stood.iter().enumerate() {
                // (As the dots have it: standsFor, then kept while its chance times that is under 2^FADES.)
                let n = (off * zoom / f64::from(s.place[3]) / 1000.0).powi(2).max(1.0);
                assert!(f64::from(s.how[2]) * n >= FADES.exp2() || k < upto, "{off} m: the {k}th left out ({upto} drawn)");
            }
            // (And far off, most are.)
            assert!(off < 5000.0 || upto < stood.len() / 8, "{off} m: {upto} drawn");
        }
    }

    /// A tile none of whose trees turns has none the dots would draw at two levels (`standsNow`, `upperOf` of made/dots.wgsl).
    #[test]
    fn none_turns_unsaid() {
        let stood: Vec<Stood> = (0..70).map(|k| Stood { place: [0.0, 0.0, 0.0, 0.5 + 0.02 * k as f32], how: [0.0; 4], how2: [0.0; 4], which: 0, bend: [0.0; 4] }).collect();
        let chances = Chances::of(&stood);
        let mut said = [0, 0];
        for k in 0..500 {
            let (near, zoom) = (20.0 * 1.015_f64.powi(k), 1.3);
            let far = near + 100.0;
            let turning = stood.iter().any(|s| (0..=20).any(|j| {
                let n = ((near + 5.0 * f64::from(j)) * zoom / f64::from(s.place[3]) / 1000.0).powi(2).max(1.0);
                let a = n.min(FADES.exp2());
                let m = n / (a - (a * a.log2() - (a - 1.0) / 2.0_f64.ln()) / FADES);
                m > 1.0 + 1e-9 && m < 64.0
            }));
            let told = chances.turns(near, far, zoom);
            assert!(told || !turning, "{near} m: one turns, unsaid");
            said[usize::from(told)] += 1;
        }
        assert!(said[0] > 50 && said[1] > 50, "{said:?}");
    }

    /// The dots fade a tree out over as many octaves as the tiles count on.
    #[test]
    fn fades_as_the_dots() {
        let text = include_str!("../../draw/shaders/made/dots.wgsl");
        let fades: f64 = text.split("const FADES_: f32 = ").nth(1).and_then(|t| t.split(';').next()).and_then(|t| t.parse().ok()).expect("FADES_ in made/dots.wgsl");
        assert!((fades - FADES).abs() < 1e-9, "{fades} in the dots, {FADES} here");
    }
}
