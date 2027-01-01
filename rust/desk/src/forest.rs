//! A world's trees in its view: its pool grown (`pool.rs`); each beat, those standing near enough to be drawn by their corners, each at the level its size on
//! the screen asks for.
use std::f64::consts::TAU;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use base::jobs::{At as Hold, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use draw::suns;
use draw::trees::{LEVELS, RUNS, Run, Stood};
use world::moment::suns::{BESIDE_POINTS, Draws, FAR_POINTS, NEAR_POINTS, WIDE as WIDE_ONE};
use world::moment::{At, Chart};
use world::woods::{SHAPED, Woods};
use world::worlds::{Placed, Squares};

use crate::card::Card;
use crate::loading::Haste;
use crate::pool::Grown;
use crate::sight::Sight;

/// A tree's level goes by its size on the screen: these are a grown tree's own, some 10 m from its middle to its ends, seen so many pixels to a metre a
/// metre away: in full to so far, m, then its middle level, then its far one, each fading into the next over so much, the last into its pictures. (The middle
/// one was the last, to 60 m, till the owner, 2026-12-25: "Right now the impostor are very obvious since they show close": 300 points high there, its picture
/// 64; 120 now. By the Graphics setting, `Reach::models`: it cost up to a millisecond a frame, so Low keeps the 60 m. The card is told it: `shaped.wgsl`.)
const SEEN_AT: f64 = 900.0;
fn level_at(models: f64) -> [f64; LEVELS] {
    [18.0, (0.75 * models).min(70.0), models]
}
/// Where they are models no farther than this, the bushes and what lies among them are pictures sooner too (`Sown::sooner`).
const SOONER: f64 = 60.0;
const FADE_OVER: [f64; LEVELS] = [6.0, 12.0, 16.0];
/// How big a tree is seen at its own size: of so many m, no less and no more than these.
const SEEN_BIG: [f64; 3] = [10.0, 0.4, 1.1];
/// A tree's own size at the most: its model's times this.
const BIGGEST: f64 = 0.75 + 0.45;
/// A tree so far outside the sun's near map may still cast into it, m.
const ROUND: f64 = 8.0;
/// Past its last level a tree is drawn by its pictures, till it is a dot: from so far, over so much (today's `DOTS`).
const PICTURED: [f64; 2] = [400.0, 80.0];

/// A tree stood from outside the world's woods (the Ascended Editor's Nature Viewer): its slot on the card (`Scene::tree`), where it stands on the
/// gate's chart and its foot's height, m; its size, its turn; its model's ball in its own frame, whether it lies, and whether it has the south's
/// seasons (its look the second of the two it is told: `pool::dress`; as a world's tree's `south`).
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub slot: usize,
    pub at: [f64; 2],
    pub foot: f64,
    pub size: f64,
    pub turn: f64,
    pub centre: [f64; 3],
    pub radius: f64,
    pub lies: bool,
    pub south: bool,
}

pub struct Forest {
    /// Trees stood from outside, listed with the world's own, culled by the same sight, in the sun's near map; while near the gate (its chart's).
    shown: Vec<Shown>,
    /// What creeps at its gate (`creepers.rs`), stood as those are.
    crept: Option<Shown>,
    /// A clearing among the world's own trees, on the gate's chart: its middle and its reach, m.
    cleared: Option<([f64; 2], f64)>,
    /// Its trees alone this beat, nothing that lies among them (a world just gone over to: `tripping.rs`).
    pub(crate) trees_alone: bool,
    /// A patch the world's own trees and things are kept to, round a place of the planet (its unit way from the middle), on whatever chart the
    /// eye is on: its reach, m; none of them past it, nor their shadows; none at all with none (the Ascended Editor's Nature Viewer).
    kept: Option<([f64; 3], f64)>,
    /// A level all its near trees are drawn at (the Ascended Editor's Level): in full (0), their middle one (1) or their far one (2); none, by their size
    /// on the screen.
    level: Option<u8>,
    /// A number that changes as those stood from outside do: what stands in the sun's maps is drawn again then.
    shown_told: u64,
    /// Its last beat's parts, what each took.
    pub parts: Vec<(&'static &'static str, Instant, Duration)>,
    from: Instant,
    grown: Grown,
    woods: Woods,
    stood: Vec<Stood>,
    runs: Vec<Run>,
    /// Those listed this beat, before they are sorted by tree and level: kept from beat to beat, so that none asks for memory.
    lists: Vec<(usize, u8, Stood)>,
    /// How near the nearest of each of the pool stands among them, m; and those, the nearest first.
    nearest: Vec<f64>,
    wanted: Vec<usize>,
    /// Those farther still, by the tile: seen as dots.
    afield: crate::afield::Afield,
    /// Those in the sun's near map, when it is drawn again, by runs; the tiles in its far one.
    shaded: (Vec<(usize, Stood)>, Vec<Stood>, Vec<Run>, Vec<u64>),
    /// How many corners the trees in its near map had, as it was drawn last.
    crowd: u64,
    /// How many times tiles near have come, of trees or of what lies among them: a number that changes as they do.
    made: u64,
    /// The hand that makes the near tiles' trees, and the tile it is at: a beat makes none itself.
    tiler: (Hand<Tiling>, Option<world::patch::trees::Tile>),
    fallen: crate::fallen::Fallen<world::patch::trees::Tile>,
    /// What lies among them: its rocks, its stones.
    things: crate::lying::Lying,
    /// Its trees that lie, laid from end to end; how each near tile's trees grew bent.
    lain: crate::lain::Lain,
    bent: crate::bent::Bent,
    /// How high each of the pool reaches (`pool.rs` `tops`), as it was when so many were grown.
    tops: (usize, Arc<[f64]>, Arc<[f64]>),
}

/// Where a near tile's trees are made, by a hand of the jobs': the world and the tile asked, the woods it makes them with, its own, and the trees.
#[derive(Default)]
struct Tiling {
    of: Option<(Arc<Placed>, world::patch::trees::Tile, Chart)>,
    woods: Option<Woods>,
    trees: Vec<world::woods::Standing>,
    /// How they stand on that chart, and the tile's middle on it (`bent.rs`).
    stands: (crate::bent::Stands, [f64; 2]),
}
fn tiled(room: &mut Tiling, _: &Wanted<'_>) {
    let Some((p, t, chart)) = &room.of else { return };
    room.trees = room.woods.get_or_insert_default().tile(p, *t);
    room.stands = crate::bent::of_tile(p, chart, *t, &room.trees);
}

/// How many near trees it has room for from the start, a model's level each (a thick wood's; 1 MB in all): their lists ask for no memory in a beat.
const NEAR: usize = 8192;
/// Past so many corners of trees round the eye, no other sun has a map of them: a jungle's took the card 10 ms.
const CROWDED: u64 = 12_000_000;
/// How far from its foot a tree's middle may be, m: half its length, one that lies.
const WIDE: f64 = 60.0;
/// How far off the earth a fallen tree tore up is listed, m: smaller than a thing's model is drawn past that.
const TORN_NEAR: f64 = 150.0;
/// From so high over all the land round, m, no tree near is made nor gone through: none is seen as a model from there, nor by the jumper's relief. (Till 2026-12-31 the tile under
/// the eye was made from any height, before the land itself: a job a beat, in space too.)
const UP: f64 = 2000.0;
impl Forest {
    /// Its near trees within `reach` m: all of them now (`whole`), or a tile more of the jobs; none where one is not `low` enough to see any (`UP`).
    fn near(&mut self, (whole, low): (bool, bool), pool: &Pool, (p, chart): (&Arc<Placed>, &Chart), up: [f64; 3], reach: f64) {
        if !whole {
            return self.tile(pool, (p, chart), up, (reach, low));
        }
        if low {
            self.woods.hold(p, up, reach, 9);
        }
        // (The one a played beat before asked of the jobs is held now, or is not wanted: waited for no more, or it was for ever.)
        self.tiler.1 = None;
    }
    /// The nearest tile of near trees not there yet asked of the jobs, one at a time, before what is ahead (far tiles, the land): what is near is
    /// seen at once (a tile was seen coming in whole, the owner, 2026-12-21); the one made taken.
    /// `low`: not from so high that none is seen (`UP`).
    fn tile(&mut self, pool: &Pool, (p, chart): (&Arc<Placed>, &Chart), up: [f64; 3], (reach, low): (f64, bool)) {
        let (hand, at) = &mut self.tiler;
        if let Some(asked) = *at {
            let taken = hand.take(|r| {
                let (t, c) = r.of.as_ref().filter(|o| Arc::ptr_eq(&o.0, p)).map(|o| (o.1, o.2))?;
                Some((t, c, std::mem::take(&mut r.trees), std::mem::take(&mut r.stands)))
            });
            match taken {
                Hold::Working => return,
                Hold::Done(Some((t, c, trees, (stands, middle)))) => {
                    self.woods.put(t, trees);
                    self.bent.put(t, c, middle, stands);
                }
                Hold::Failed if !self.fallen.again(asked) => self.woods.put(asked, Vec::new()),
                Hold::Done(None) | Hold::Free | Hold::Failed => {}
            }
            *at = None;
        }
        if low
            && let Some(t) = self.woods.wants(p, up, reach)
            && hand.ask(pool, Need::UnderTheFeet, |r| {
                // (Another world's woods are not this one's.)
                if r.of.as_ref().is_some_and(|o| !Arc::ptr_eq(&o.0, p)) {
                    r.woods = None;
                }
                r.of = Some((p.clone(), t, *chart));
            })
        {
            *at = Some(t);
        }
    }
    /// (The near tiles' time ends as it starts.) Its near trees that lie laid along the land, and each one's bend there: those of tiles made here, not by the jobs (all at once, while a picture
    /// waits), worked out now; those of tiles let go, forgotten.
    fn laid(&mut self, p: &Placed, chart: &Chart) {
        self.lap(&"the woods: near tiles");
        self.lain.lay(&mut self.woods, &self.grown, p, chart);
        for (t, trees) in self.woods.tiles() {
            if !self.bent.has(t) {
                let (stands, middle) = crate::bent::of_tile(p, chart, t, trees);
                self.bent.put(t, *chart, middle, stands);
            }
        }
        self.bent.keep(|t| self.woods.kept().any(|k| k == t));
    }
    pub fn new(p: &Placed, pool: &Pool) -> Forest {
        /// Room from the start for as many of its trees as a world has: a list that grows as one flies asks for memory in the midst of a frame.
        const KINDS: usize = 512;
        Forest { fallen: Default::default(), shown: Vec::new(), crept: None, trees_alone: false, cleared: None, kept: None, level: None, shown_told: 0, grown: Grown::new(p, pool), woods: Woods::default(), stood: Vec::with_capacity(NEAR), runs: Vec::with_capacity(KINDS), lists: Vec::with_capacity(NEAR), nearest: Vec::with_capacity(KINDS), wanted: Vec::with_capacity(KINDS), afield: Default::default(), shaded: Default::default(), crowd: 0, made: 0, tiler: (Hand::new(Tiling::default(), tiled), None), things: crate::lying::Lying::new(p, pool), lain: Default::default(), bent: Default::default(), tops: (usize::MAX, Arc::from([]), Arc::from([])), parts: Vec::with_capacity(64), from: Instant::now() }
    }
    /// The room for its trees' pictures handed on from the world left, and on to the next.
    pub fn room_from(&mut self, scene: &Scene, was: &mut Forest, left: &Scene) {
        let room = left.trees_room_left().or_else(|| was.grown.room_spare());
        self.grown.room_given(room.filter(|_| !scene.has_trees_room()));
    }
    /// Whether some of its trees are still being grown; those grown since, onto the card.
    pub fn waits(&self) -> bool {
        self.grown.waits() || self.things.waits()
    }
    /// What `waits` waits for, told: its trees', its rocks'.
    pub fn waits_for(&self) -> String {
        format!("{}, its rocks made {}", self.grown.waits_for(), !self.things.waits())
    }
    /// A number that changes as its trees come (their models, their tiles near and far) and what lies near: what stands in the sun's maps is drawn again then.
    pub fn stood(&self) -> u64 {
        self.grown.there() as u64 * 1_000_000 + self.made * 4096 + self.afield.there() as u64 + (self.shown_told << 40)
    }
    /// Whether the trees round the eye are too many for another sun's own map of them (`world::moment::suns`): so once past the most, till well under it.
    pub fn crowded(&self, was: bool) -> bool {
        self.crowd > if was { CROWDED / 5 * 4 } else { CROWDED }
    }
    /// Trees stood from outside, and a clearing round a spot among the world's own (on the gate's chart): drawn from the next beat.
    pub fn show(&mut self, shown: &[Shown], cleared: Option<([f64; 2], f64)>) {
        self.shown.clear();
        self.shown.extend_from_slice(shown);
        self.cleared = cleared;
        self.afield.cleared = cleared;
        self.shown_told += 1;
    }
    /// What creeps at its gate stood there, or none of it.
    pub(crate) fn creep(&mut self, crept: Option<Shown>) {
        if self.crept.map(|s| s.slot) != crept.map(|s| s.slot) {
            self.crept = crept;
            self.shown_told += 1;
        }
    }
    /// The world's own trees, and its things, each kept to a patch round a place of the planet (its unit way from the middle, its reach, m),
    /// or not: from the next beat.
    pub fn keep_within(&mut self, (trees, things): (Option<([f64; 3], f64)>, Option<([f64; 3], f64)>)) {
        if (self.kept, self.things.kept) != (trees, things) {
            (self.kept, self.afield.kept, self.things.kept) = (trees, trees, things);
            self.shown_told += 1;
        }
    }
    /// Which sorts of its things are left out (`Lying::leave_out`): the sun's maps drawn again without them.
    pub fn leave_out(&mut self, left: crate::sown::Left) {
        self.shown_told += u64::from(self.things.leave_out(left));
    }
    /// Its grass drawn, near and far, or none of it.
    pub fn grass_shown(&mut self, on: bool) {
        self.things.grass_shown(on);
    }
    /// Its grass made again from these forms.
    pub fn regrow(&mut self, p: &Placed, pool: &Pool, forms: crate::made::Forms) {
        self.things.regrow(p, pool, forms);
    }
    /// On another card, the last one lost: all of it begun anew, for each piece is put on the card once; what a viewer set of it, as it was.
    pub(crate) fn again(&mut self, p: &Placed, pool: &Pool) {
        let was = std::mem::replace(self, Forest::new(p, pool));
        self.shown_told = was.shown_told;
        self.show(&was.shown, was.cleared);
        self.keep_within((was.kept, was.things.kept));
        (self.level, self.trees_alone) = (was.level, was.trees_alone);
        self.things.as_were(was.things, p, pool);
    }
    /// All its near trees drawn at one level (0 in full, 1 their middle one, 2 their far one); or, with none, each by its size on the screen: from the next
    /// beat.
    pub fn drawn_at(&mut self, level: Option<u8>) {
        self.level = level;
    }

    /// The sun's maps to be drawn again this beat (`world::moment::suns`): the near one with the trees standing in it, each at its middle level;
    /// the far one with the tiles of trees in it.
    fn shade(&mut self, (card, scene): (&Card, &mut Scene), p: &Placed, chart: &Chart, draws: &[Option<Draws>; 4]) {
        let (card, points) = ((&card.device, &card.queue), ([NEAR_POINTS, FAR_POINTS], self.grown.treeless()));
        let (lists, stood, runs, tiles) = &mut self.shaded;
        let mut from = Instant::now();
        let mut lap = |parts: &mut Vec<_>, name: &'static &'static str| {
            parts.push((name, from, from.elapsed()));
            from = Instant::now();
        };
        let kept = self.kept.map(|(w, r)| (chart.flat(w, p.globe.radius), r));
        for (onto, d) in [(suns::NEAR, &draws[0]), (suns::BESIDE, &draws[2])].into_iter().filter_map(|(k, d)| Some((k, d.as_ref()?))) {
            lists.clear();
            for (tile, trees) in self.woods.tiles().filter(|_| d.shines) {
                let stands = self.bent.of(tile, chart, p.globe.radius);
                for (k, t) in trees.iter().enumerate() {
                    let Some((which, m)) = self.grown.model(t.tree) else { continue };
                    let ([x, z], lean) = crate::bent::at(stands, (k, t), p, chart);
                    if (x - d.at[0]).abs().max((z - d.at[2]).abs()) > d.reach + ROUND || clears(self.cleared, chart, [x, z]) || outside(kept, [x, z]) {
                        continue;
                    }
                    let lean = if m.lies { self.lain.lean(t, lean) } else { lean };
                    let bend = crate::bent::bend(stands, k, m.top * t.size * t.shape()[1], m.lies);
                    let place = [x as f32, t.foot as f32, z as f32, t.size as f32];
                    let how2 = [if m.lies { 1.0 } else { 0.0 }, if t.south { 1.0 } else { 0.0 }, lean[0] as f32, lean[1] as f32];
                    lists.push((which, Stood { place, how: [t.told() as f32, t.light as f32, 0.0, 1.0], how2, which: which as u32, bend }));
                    if let Some((young, at, big)) = crate::lain::nursed(&self.grown, t, [x, z], lean) {
                        lists.push((young, crate::bent::nursling(t, (young, at, big), 0.0, 1.0)));
                    }
                }
            }
            for s in self.shown.iter().chain(creeps(&self.crept, kept)).filter(|s| d.shines && chart.at_gate && (s.at[0] - d.at[0]).abs().max((s.at[1] - d.at[2]).abs()) <= d.reach + ROUND) {
                let how2 = [if s.lies { 1.0 } else { 0.0 }, if s.south { 1.0 } else { 0.0 }, 0.0, 0.0];
                lists.push((
                    s.slot,
                    Stood {
                        place: [s.at[0] as f32, s.foot as f32, s.at[1] as f32, s.size as f32],
                        how: [s.turn.rem_euclid(TAU) as f32, 1.0, 0.0, 1.0],
                        how2,
                        which: s.slot as u32,
                        bend: draw::trees::BEND,
                    },
                ));
            }
            lists.sort_unstable_by_key(|l| l.0);
            stood.clear();
            // (Made as large as they may be once, then kept: a beat asks for no memory.)
            if runs.capacity() < RUNS {
                runs.reserve(RUNS);
            }
            runs.clear();
            for (which, s) in lists.iter().copied() {
                match runs.last_mut() {
                    Some(r) if r.tree == which => r.count += 1,
                    _ => runs.push(Run { tree: which, level: 1, first: stood.len() as u32, count: 1 }),
                }
                stood.push(s);
            }
            lap(&mut self.parts, &"the shade: near trees listed");
            let lying = if d.shines { self.things.cast(scene, p, chart, (d.at, d.reach + ROUND), false) } else { (&[][..], &[][..]) };
            lap(&mut self.parts, &"the shade: near things listed");
            if onto == suns::NEAR {
                self.crowd = scene.trees_corners(runs);
                scene.trees_shade_near(card, points, &d.see, (stood, runs), lying);
            } else {
                scene.trees_shade_beside(card, BESIDE_POINTS, &d.see, (stood, runs), lying);
            }
            lap(&mut self.parts, &"the shade: near told the card");
            if d.shines {
                scene.casts(card, onto, &d.see);
            }
            scene.shade_sent(card.1);
            lap(&mut self.parts, &"the shade: casts");
        }
        for (which, d) in [(suns::FAR, &draws[1]), (suns::WIDE, &draws[WIDE_ONE])].into_iter().filter_map(|(k, d)| Some((k, d.as_ref()?))) {
            self.afield.within(d.at, if d.shines { d.reach } else { -1e9 }, tiles);
            let lying = if d.shines { self.things.cast(scene, p, chart, (d.at, d.reach), true) } else { (&[][..], &[][..]) };
            lap(&mut self.parts, &"the shade: far listed");
            scene.trees_shade_far(card, which, points, &d.see, tiles, lying);
            lap(&mut self.parts, &"the shade: far told the card");
        }
    }
    /// What the ground and the thick woods of its far tiles hide, told to the eye's sight before anything is listed (`sight.rs`).
    pub fn occlude(&mut self, sight: &mut Sight, chart: &Chart, radius: f64) {
        self.afield.occlude(sight, chart, radius);
    }
    /// What the land is told of the woods' crowns, when it has changed: once.
    pub fn crowns(&mut self) -> Option<world::moment::Crowns> {
        self.grown.canopy().told()
    }
    /// Its fields of flowers' colours now, from afar.
    pub fn fields(&self) -> &[[f32; 4]; 32] {
        self.things.fields()
    }
    /// Things shown where they are asked (`Lying::show_things`): the sun's maps drawn again with them.
    pub fn show_things(&mut self, shown: &[crate::lying::ShownThing]) {
        self.things.show_things(shown);
        self.shown_told += 1;
    }
    /// What lies among its trees: for whoever walks.
    /// Its things, to be told what is shown apart (`Lying::sow_shown`, `Lying::strew_shown`).
    pub fn things_mut(&mut self) -> &mut crate::lying::Lying {
        &mut self.things
    }
    pub fn things(&self) -> &crate::lying::Lying {
        &self.things
    }
    /// The trees standing near, by their tile (its woods' near tiles); which of its pool a tree is drawn as and its model once grown, and how thick its
    /// trunk is at its foot (its radius, m at its size 1): for the jumper's HUD.
    pub fn tiles(&self) -> impl Iterator<Item = (world::patch::trees::Tile, &[world::woods::Standing])> {
        self.woods.tiles()
    }
    /// Whether something glows by night here (`world::numbers::glows`).
    pub fn glows(&self) -> bool {
        self.grown.glows() || self.things.glows()
    }
    /// What glows round an eye, its light given (`crate::glowing`): the sun's height and the season's told.
    pub(crate) fn shining(&self, (p, chart): (&Placed, &Chart), (eye, sun, season): ([f64; 3], f64, f64), out: &mut crate::glowing::Glowing) {
        let [reach, _] = crate::glowing::Glowing::reach();
        for t in self.woods.tiles().flat_map(|(_, trees)| trees) {
            let Some(g) = self.grown.glow(t.tree) else { continue };
            let ([x, z], _) = t.on(p, chart);
            let off = ((x - eye[0]).powi(2) + (z - eye[2]).powi(2)).sqrt();
            let Some((_, m)) = self.grown.model(t.tree).filter(|_| off < reach) else { continue };
            let lit = crate::glowing::now(t.light, sun);
            let crown = 0.5 * (m.crown_size[0] + m.crown_size[2]) * t.size;
            let [leaves, foot] = crate::glowing::of_tree(g, crown, t.size).map(|c| c.map(|c| c * lit));
            // (A dead one has no leaf that does.)
            if !self.grown.dead(t.tree) {
                out.tree([x, t.foot + m.crown[1] * t.size, z], leaves, (off, crown));
            }
            out.tree([x, t.foot + 0.7, z], foot, (off, 0.8));
        }
        self.things.shining((p, chart), (eye, sun, season), out);
    }
    /// How high its woods stand, as far as its trees are there: for the jumper, low over them.
    pub fn crests(&self) -> &crate::crests::Crests {
        &self.afield.crests
    }
    pub fn model(&self, tree: usize) -> Option<(usize, &crate::pool::Model, f64)> {
        self.grown.model(tree).map(|(which, m)| (which, m, world::woods::trunk_of(self.grown.feet(), tree)))
    }
    /// The trunks of its trees standing within `reach` m of a place of the chart, for whoever walks (today's `glTrial.ts` `near`, its woods'
    /// part): each told `put` as a round post, where it stands, as thick as it is at its foot, and its foot's height; as its model is drawn,
    /// once it is grown; till then as today's has it (`trunk_of`). Today's numbers have an ancient tree's or a relic's half as thick as its model
    /// grows it, which one walked into (the owner, 2026-12-22: "some bigger trees have collision issues").
    pub fn trunks(&self, p: &Placed, chart: &Chart, at: [f64; 2], reach: f64, mut put: impl FnMut(f64, f64, f64, f64)) {
        for t in self.woods.standing() {
            let ([x, z], _) = t.on(p, chart);
            let off = (x - at[0]).hypot(z - at[1]);
            // (A bamboo's: each of its feet a post, where its culms come up, turned and sized as it stands.)
            if let Some((_, m)) = self.grown.model(t.tree).filter(|(_, m)| !m.feet.is_empty()) {
                for [fx, fz, r] in m.feet.iter().filter(|_| off <= reach + m.radius * SHAPED * t.size) {
                    let [fx, _, fz] = t.stood([*fx, 0.0, *fz]);
                    let (fx, fz) = (x + fx, z + fz);
                    if (fx - at[0]).hypot(fz - at[1]) <= reach {
                        put(fx, fz, r * t.shape()[2] * t.size, t.foot);
                    }
                }
            } else if off <= reach {
                put(x, z, self.trunk(t.tree) * t.shape()[2] * t.size, t.foot);
            }
        }
    }
    /// The tree standing nearest to a place of the chart, of those near within so many m of it and at least so high: where its foot is (x, its height, z) and
    /// how high it stands, as it is drawn: for the birds. None: its tile is not there yet, or its model not grown.
    pub fn stands_near(&self, p: &Placed, chart: &Chart, at: [f64; 2], (within, least): (f64, f64)) -> Option<Option<([f64; 3], f64)>> {
        use world::patch::trees::{CELL, tile_at};
        let way = p.globe.to_map(chart.way(at, p.globe.radius));
        let (tile, (_, i, j)) = (tile_at(p.lattice, way).0, p.lattice.cell(way));
        let (_, trees) = self.woods.tiles().find(|(t, _)| *t == tile)?;
        // (By its cells first, which are as wide as this or somewhat less: a tile has thousands of trees.)
        let (most, mut nearest, mut off, mut grows) = (within / (0.7 * CELL), None, within, false);
        for t in trees.iter().filter(|t| (t.cell[0] - i).abs() < most && (t.cell[1] - j).abs() < most) {
            let ([x, z], _) = t.on(p, chart);
            let far = (x - at[0]).hypot(z - at[1]);
            match self.grown.model(t.tree) {
                _ if far >= off => {}
                None => grows = true,
                Some((_, m)) if !m.lies && m.top * t.shape()[1] * t.size >= least => (nearest, off) = (Some(([x, t.foot, z], m.top * t.shape()[1] * t.size)), far),
                Some(_) => {}
            }
        }
        if nearest.is_none() && grows { None } else { Some(nearest) }
    }
    /// How thick a tree of the pool is at its foot, m in its model's size: its drawn model's trunk, else today's number.
    pub fn trunk(&self, tree: usize) -> f64 {
        self.grown.model(tree).map_or_else(|| world::woods::trunk_of(self.grown.feet(), tree), |(_, m)| m.foot)
    }
    /// Its tiles far off listed in one order, whichever came first (`Afield::in_order`).
    pub(crate) fn in_order(&mut self) {
        self.afield.in_order();
        self.things.in_order();
    }
    /// Its tiles far off let go, to be made again: by other rules (`Flown::look_from_high`).
    pub fn away(&mut self) {
        self.afield.away();
        self.things.away();
    }
    /// Whether tiles near are still to come, trees' or things'.
    pub fn waits_near(&self) -> bool {
        self.tiler.1.is_some() || self.things.waits_near()
    }
    /// Whether some of its far tiles are still to come.
    pub fn waits_afield(&self) -> bool {
        self.afield.waits() || self.things.waits_far()
    }
    /// How many tiles of its far trees come after, as the log tells it; nothing where none does.
    pub(crate) fn later(&self) -> String {
        match self.afield.later() {
            0 => String::new(),
            n => format!(", {n} tiles of its far trees still to come"),
        }
    }
    pub fn waits_grass(&self) -> bool {
        self.things.waits_grass()
    }
    /// How many of its trees and its tiles far off are made, and how many wait: a tree grown is as long as some fifteen tiles.
    pub fn come(&self) -> (usize, usize) {
        let ((grown, grows), (there, waits)) = (self.grown.come(), self.afield.come());
        (15 * grown + there, 15 * grows + waits)
    }
    pub fn layer(&self, which: usize) -> Option<u32> {
        self.grown.layer(which)
    }
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        self.things.taken(card, scene, None);
        self.grown.taken((&card.device, &card.queue), scene, None);
    }

    /// A beat: `eye`, where it is on the chart (x, its height, z); `focal`, a metre's pixels a metre away, `high`, how high the eye is over its ground, m, `above`, over the highest land as far round as trees are drawn (`Flown::above`), `trees`, how far trees are drawn, m (today's
    /// `detail.trees`, by the Graphics setting: `Reach::trees`, Low 3 km, Medium 5, High 6.5, Ultra 8; it was 6.5 at every quality till 2026-12-22); `phase`, its north's year from its spring's
    /// equinox, the south's `later` more; `haste`: a little more of it made a beat, as much as is ready, or every tile near now; `grass`: the grass's own chart and its step onto the
    /// chart now (world::moment `Under::grass`).
    pub fn beat(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), (p, squares): (&Arc<Placed>, &Squares), (at, (chart, grass), sight): (&At, (&Chart, (&Chart, [f64; 2])), &Sight), (focal, (high, above), (trees, models)): (f64, (f64, f64), (f64, f64)), (phase, later): (f64, f64), (haste, suns, painted): (Haste, &[Option<Draws>; 4], bool)) {
        self.parts.clear();
        self.from = Instant::now();
        let (all, zoom) = (haste != Haste::Played, SEEN_AT / focal.max(1.0));
        self.grown.taken((&card.device, &card.queue), scene, (!all).then_some(pool));
        self.grown.looks(&card.queue, scene, (phase, later), all);
        let to = &level_at(models);
        let most = (models + FADE_OVER[LEVELS - 1] / 2.0) * BIGGEST * SEEN_BIG[2] / zoom;
        // (By their pictures as far as these are drawn, or as trees are: the nearer of the two.)
        let reach = trees.min((PICTURED[0] + PICTURED[1]) * BIGGEST * SEEN_BIG[2] / zoom);
        self.lap(&"the woods: grown taken, their looks");
        let held = self.woods.held();
        let low = above < UP.max(most + WIDE);
        self.near((haste == Haste::Whole, low), pool, (p, chart), at.up, most + 2.0);
        self.made += (self.woods.held() != held) as u64;
        self.laid(p, chart);
        let [ex, ez] = chart.flat(at.up, p.globe.radius);
        let (eye, kept) = ([ex, at.y, ez], self.kept.map(|(w, r)| (chart.flat(w, p.globe.radius), r)));
        let mut lists = std::mem::take(&mut self.lists);
        lists.clear();
        self.things.torn.clear();
        for (tile, trees) in self.woods.tiles().filter(|_| low) {
            let stands = self.bent.of(tile, chart, p.globe.radius);
            for (k, t) in trees.iter().enumerate() {
                let ([x, z], slope) = crate::bent::at(stands, (k, t), p, chart);
                // (Too far for its model however wide it is: most of its tile are.)
                if (x - ex).powi(2) + (z - ez).powi(2) > (most + WIDE).powi(2) || clears(self.cleared, chart, [x, z]) || outside(kept, [x, z]) {
                    continue;
                }
                let Some((which, m)) = self.grown.model(t.tree) else { continue };
                let lean = if m.lies { self.lain.lean(t, slope) } else { slope };
                let bend = crate::bent::bend(stands, k, m.top * t.size * t.shape()[1], m.lies);
                // (The earth it tore up, near: a thing, listed and culled as they are.)
                if m.lies && self.things.torn.len() < crate::lain::TORN && (x - eye[0]).hypot(z - eye[2]) < TORN_NEAR {
                    self.things.torn.extend(crate::lain::torn(&self.grown, t, p, chart, [x, z], slope));
                }
                let [mx, my, mz] = t.stood(m.centre);
                let middle = [x + mx, t.foot + my, z + mz];
                let off = (0..3).map(|k| (middle[k] - eye[k]) * (middle[k] - eye[k])).sum::<f64>().sqrt();
                // (Out of the view, or behind hills and thick woods: left out.)
                if off > most || !sight.shows(middle, m.radius * SHAPED * t.size) {
                    continue;
                }
                let far = forced(to, self.level, seen_far(eye, ([x, t.foot, z], middle), (off, zoom / (t.size * sized(m.radius))), to[0]));
                let stood = |from: f64, to: f64| Stood {
                    place: [x as f32, t.foot as f32, z as f32, t.size as f32],
                    how: [t.told() as f32, t.light as f32, from as f32, to as f32],
                    how2: [if m.lies { 1.0 } else { 0.0 }, if t.south { 1.0 } else { 0.0 }, lean[0] as f32, lean[1] as f32],
                    which: which as u32,
                    bend,
                };
                levelled(&mut lists, which, (to, far), stood);
                // (Its young one, if it bears one, as far as a tree of a common size is a model: past that, under a pixel or two of its picture.)
                if let Some((young, at, big)) = crate::lain::nursed(&self.grown, t, [x, z], lean) {
                    let far = forced(to, self.level, (0..3).map(|k| (at[k] - eye[k]) * (at[k] - eye[k])).sum::<f64>().sqrt() * zoom);
                    levelled(&mut lists, young, (to, far), |from, to| crate::bent::nursling(t, (young, at, big), from, to));
                }
            }
        }
        // (Those stood from outside, near the gate: listed as the world's, culled by the same sight.)
        listed(self.shown.iter().chain(creeps(&self.crept, kept)), &mut lists, (chart, sight), eye, (zoom, to, self.level));
        // (The nearest first, of one model and of all: a leaf behind another tree's is then left out before it is cut out. 2.7 to 2.3 ms in a wet forest.)
        lists.sort_unstable_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| off_from(eye, &a.2.place).total_cmp(&off_from(eye, &b.2.place))));
        self.run(&lists);
        let stood = &self.stood;
        self.runs.sort_unstable_by(|a, b| off_from(eye, &stood[a.first as usize].place).total_cmp(&off_from(eye, &stood[b.first as usize].place)));
        self.lists = lists;
        scene.trees.stand(&card.device, &card.queue, &self.stood, &self.runs);
        self.lap(&"the woods: near trees listed");
        if self.trees_alone {
            return;
        }
        // (What lies among them, near enough for its model.)
        let (window, lay) = (scene.drawn_size().map(|v| v as f32), self.things.held());
        self.things.sooner(models <= SOONER);
        self.things.beat((card, scene, pool), (p, squares), (at, (chart, grass), eye), (focal, high, window), sight, (haste, phase, later, painted));
        self.made += (self.things.held() != lay) as u64;
        self.lap(&"the woods: what lies among them");
        self.parts.append(&mut self.things.parts);
        // (Those farther, by the tile: by their pictures as far as `reach`, as dots farther still, no farther than trees end.)
        if self.tops.0 != self.grown.there() {
            self.tops = (self.grown.there(), self.grown.tops(), self.grown.heights());
        }
        self.grown.dots(&card.queue, scene, window);
        self.lap(&"the woods: tops, dots");
        let (own, (_, tops, heights)) = (self.grown.own(), &self.tops);
        let asks = crate::afield::Asks { place: p, up: at.up, chart, eye, reach: trees, round: crate::spread::over_the_ground(trees, above), pictured: reach, own: &own, tops, heights, haste, grown: !self.grown.grows(), zoom };
        self.afield.beat((card, scene), pool, &asks, sight, &mut self.nearest);
        self.lap(&"the woods: afield");
        self.wants((card, scene, pool), (all, world::moment::gate_foot::north_at(p, at.up) < 0.5));
        self.grown.afar(&card.queue, scene, (zoom, trees, models), (phase, later));
        self.lap(&"the woods: pictures wanted, afar");
        self.shade((card, scene), p, chart, suns);
        self.lap(&"the woods: shade");
    }
    /// Their larger pictures for those standing nearest, as the half of the planet one is on (its south or not) has them: one more a beat; drawn by them once
    /// their orders go.
    fn wants(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), of: (bool, bool)) {
        self.wanted.clear();
        self.wanted.extend((0..self.nearest.len()).filter(|w| self.nearest[*w].is_finite()));
        let nearest = &self.nearest;
        self.wanted.sort_unstable_by(|a, b| nearest[*a].total_cmp(&nearest[*b]));
        self.grown.want((&card.device, &card.queue, pool), scene, &self.wanted, of);
    }
    /// The near trees listed, sorted, told as the card draws them: each, and the runs of one model.
    fn run(&mut self, lists: &[(usize, u8, Stood)]) {
        self.stood.clear();
        if self.runs.capacity() < RUNS {
            self.runs.reserve(RUNS);
        }
        self.runs.clear();
        for (which, level, s) in lists.iter().copied() {
            match self.runs.last_mut() {
                Some(r) if r.tree == which && r.level == level => r.count += 1,
                _ => self.runs.push(Run { tree: which, level, first: self.stood.len() as u32, count: 1 }),
            }
            self.stood.push(s);
        }
    }
    /// What needs none of the card's programs, made while they are compiled (`Flown::meanwhile`): its trees onto the card as they are grown, then its
    /// tiles far off and its things', as many at once as in a loading screen's beat; what the eye sees of them is not asked yet.
    pub fn meanwhile(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), p: &Arc<Placed>, (at, chart): (&At, &Chart), ((high, above), trees): ((f64, f64), f64)) {
        self.grown.taken((&card.device, &card.queue), scene, None);
        let (own, tops, heights) = (self.grown.own(), self.grown.tops(), self.grown.heights());
        let [x, z] = chart.flat(at.up, p.globe.radius);
        let asks = crate::afield::Asks {
            place: p,
            up: at.up,
            chart,
            eye: [x, at.y, z],
            reach: trees,
            round: crate::spread::over_the_ground(trees, above),
            pictured: 0.0,
            own: &own,
            tops: &tops,
            heights: &heights,
            haste: Haste::Hidden,
            grown: !self.grown.grows(),
            zoom: 1.0,
        };
        self.afield.beat((card, scene), pool, &asks, &Sight::default(), &mut self.nearest);
        self.things.meanwhile((card, scene, pool), p, (at, chart), high);
    }
    /// The part of its beat that ends now, timed from where the last ended.
    fn lap(&mut self, name: &'static &'static str) {
        self.parts.push((name, self.from, self.from.elapsed()));
        self.from = Instant::now();
    }
}

/// Those stood from outside (the Ascended Editor's), near the gate: listed as the world's, culled by the same sight; past their far level they
/// stay at it, having no pictures.
fn listed<'a>(shown: impl Iterator<Item = &'a Shown>, lists: &mut Vec<(usize, u8, Stood)>, (chart, sight): (&Chart, &Sight), eye: [f64; 3], (zoom, to, level): (f64, &[f64; LEVELS], Option<u8>)) {
    for s in shown.filter(|_| chart.at_gate) {
        let (c, sn) = (s.turn.cos(), s.turn.sin());
        let middle = [s.at[0] + (s.centre[0] * c - s.centre[2] * sn) * s.size, s.foot + s.centre[1] * s.size, s.at[1] + (s.centre[0] * sn + s.centre[2] * c) * s.size];
        let off = (0..3).map(|k| (middle[k] - eye[k]) * (middle[k] - eye[k])).sum::<f64>().sqrt();
        if !sight.shows(middle, s.radius * s.size) {
            continue;
        }
        // (They have no pictures: past their far level they stay at it.)
        let by = zoom / (s.size * sized(s.radius));
        let far = seen_far(eye, ([s.at[0], s.foot, s.at[1]], middle), (off, by), to[0]).min(to[LEVELS - 1] - FADE_OVER[LEVELS - 1]);
        let far = forced(to, level, far);
        let how2 = [if s.lies { 1.0 } else { 0.0 }, if s.south { 1.0 } else { 0.0 }, 0.0, 0.0];
        let stood = |from: f64, to: f64| Stood {
            place: [s.at[0] as f32, s.foot as f32, s.at[1] as f32, s.size as f32],
            how: [s.turn.rem_euclid(TAU) as f32, 1.0, from as f32, to as f32],
            how2,
            which: s.slot as u32,
            bend: draw::trees::BEND,
        };
        levelled(lists, s.slot, (to, far), stood);
    }
}
/// How big a tree is seen at its own size, of a ball so wide: against a common one.
fn sized(radius: f64) -> f64 {
    (radius / SEEN_BIG[0]).clamp(SEEN_BIG[1], SEEN_BIG[2])
}
/// How far a tree is seen, in its own sizes (`by` a metre): from its middle, `off` m; but near, where it is still in full (to `full`), from the nearest of it from its
/// foot to its middle. (A giant's middle is 20 m up: at its foot one saw two levels of it through each other, its lianas see-through, 2026-12-25.)
fn seen_far(eye: [f64; 3], (foot, middle): ([f64; 3], [f64; 3]), (off, by): (f64, f64), full: f64) -> f64 {
    let along: [f64; 3] = std::array::from_fn(|k| middle[k] - foot[k]);
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| a[k] * b[k]).sum::<f64>();
    let from: [f64; 3] = std::array::from_fn(|k| eye[k] - foot[k]);
    let up = (dot(from, along) / dot(along, along).max(1e-9)).clamp(0.0, 1.0);
    let near: [f64; 3] = std::array::from_fn(|k| from[k] - up * along[k]);
    let (near, whole) = (dot(near, near).sqrt() * by, full + FADE_OVER[0] / 2.0);
    if near < whole { near } else { (off * by).max(whole) }
}
/// How far a tree is taken to be, in its own sizes: as it is, or where a level told is all of it (`Forest::drawn_at`), each going on to `to`.
fn forced(to: &[f64; LEVELS], level: Option<u8>, far: f64) -> f64 {
    // (Half way through it, from where the one before it has wholly given way to where it begins to.)
    level.map_or(far, |k| {
        let k = usize::from(k).min(LEVELS - 1);
        let from = if k > 0 { to[k - 1] + FADE_OVER[k - 1] / 2.0 } else { 0.0 };
        (from + to[k] - FADE_OVER[k] / 2.0) / 2.0
    })
}
/// A standing tree listed at one level, or two through a fade (the one going and the one coming take the other's pixels): `far`, how far it is
/// in its own sizes, each level going on `to` there.
fn levelled(lists: &mut Vec<(usize, u8, Stood)>, which: usize, (to, far): (&[f64; LEVELS], f64), stood: impl Fn(f64, f64) -> Stood) {
    let fades = |k: usize| ((far - (to[k] - FADE_OVER[k] / 2.0)) / FADE_OVER[k]).clamp(0.0, 1.0);
    // (How far the one before it has given way to it: wholly, before the first.)
    let mut came = 1.0;
    for level in 0..LEVELS {
        let goes = fades(level);
        if came > 0.0 && goes < 1.0 {
            lists.push((which, level as u8, if came < 1.0 { stood(0.0, came) } else { stood(goes, 1.0) }));
        }
        came = goes;
    }
}
/// How far what stands at `place` is from the eye, m, squared: by which what is drawn is sorted.
pub fn off_from(eye: [f64; 3], place: &[f32; 4]) -> f32 {
    (0..3).map(|k| place[k] - eye[k] as f32).map(|d| d * d).sum()
}
/// What creeps at the gate, where that stands in the patch the world's trees are kept to: it is one of what grows there.
fn creeps(crept: &Option<Shown>, kept: Option<([f64; 2], f64)>) -> impl Iterator<Item = &Shown> {
    crept.iter().filter(move |s| !outside(kept, s.at))
}
/// Whether a world's tree there is left out, past the patch they are kept to (its middle on the chart now, its reach, m).
pub(crate) fn outside(kept: Option<([f64; 2], f64)>, [x, z]: [f64; 2]) -> bool {
    kept.is_some_and(|(c, r)| (x - c[0]).hypot(z - c[1]) > r)
}
/// Whether a world's tree there is left out, in a clearing: only on the gate's chart, whose the clearing's place is.
fn clears(cleared: Option<([f64; 2], f64)>, chart: &Chart, [x, z]: [f64; 2]) -> bool {
    cleared.is_some_and(|(c, r)| chart.at_gate && (x - c[0]).hypot(z - c[1]) < r)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree's pictures begin on the card where its last level ends here.
    #[test]
    fn a_tree_s_pictures_begin_where_its_models_end() {
        let text = include_str!("../../draw/shaders/shaped.wgsl");
        assert!(text.contains(&format!("const PICTURED_OVER_: f32 = {:.1};", FADE_OVER[LEVELS - 1])) && text.contains("(seen - models) / PICTURED_OVER_ + 0.5"));
        // (Each level whole for a while before the next comes, at every quality.)
        for models in [60.0, 100.0, 150.0] {
            let to = level_at(models);
            assert_eq!(to[LEVELS - 1], models);
            assert!((1..LEVELS).all(|k| to[k - 1] + FADE_OVER[k - 1] / 2.0 < to[k] - FADE_OVER[k] / 2.0), "{to:?}");
        }
    }
    /// A tree is shaped by the card as it is met: its looks' shapes the shader's, none more than told; its turn told is its turn, its look in it.
    #[test]
    fn a_tree_is_shaped_as_the_card_shapes_it() {
        use world::woods::{SHAPED, SHAPES};
        let text = include_str!("../../draw/shaders/shaped.wgsl");
        let one = |v: f64| if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") };
        let all: Vec<String> = SHAPES.iter().map(|[a, b]| format!("vec2f({}, {})", one(*a), one(*b))).collect();
        assert!(text.contains(&all.join(", ")), "{all:?}");
        assert!(SHAPES.iter().flatten().all(|v| (0.89..=SHAPED).contains(v)) && SHAPES[0] == [1.0; 2]);
        let mut seen = std::collections::BTreeSet::new();
        for (i, j, tree) in (0..8).flat_map(|i| (0..8).flat_map(move |j| [2, 6].map(|t| (i, j, t)))) {
            let look = world::woods::look_of([f64::from(i), f64::from(j)]);
            let turn = (f64::from(look & 3) + 0.5) * TAU / 4.0;
            let t = world::woods::Standing { place: 0, face: 0, cell: [f64::from(i) + 0.5, f64::from(j) + 0.5], foot: 0.0, size: 1.0, tree, south: false, climb: [0.0; 2], turn, light: 1.0, chance: 0.5, thick: 0.0, grove: 0, cold: 0, snow: 0 };
            let told = (t.told() as f32 / std::f32::consts::TAU) as i32;
            assert_eq!(told, if tree == 6 { 0 } else { look as i32 });
            assert!(((t.told() as f32).cos() - turn.cos() as f32).abs() < 2e-5);
            // (Mirrored as the shader has it; its foot under it, its top as much taller as told.)
            let [x, y, z] = t.shape();
            assert!((x < 0.0) == ((told ^ (told >> 2)) & 1 == 1) && x.abs() == z && t.stood([0.0, 2.0, 0.0]) == [0.0, 2.0 * y, 0.0]);
            seen.insert(told);
        }
        assert_eq!(seen.len(), 16);
    }

    /// At a giant's foot it is in full, though its middle is far over him; each step away is seen farther, with no leap back; far off it is seen by its middle.
    #[test]
    fn a_giant_is_in_full_at_its_foot() {
        let tall = |x: f64| {
            let (foot, middle) = ([0.0; 3], [0.0, 24.0, 0.0]);
            seen_far([x, 1.7, 0.0], (foot, middle), (x.hypot(22.3), 1.3), level_at(150.0)[0])
        };
        assert!(tall(2.0) < 3.0 && tall(8.0) < 15.0, "{} {}", tall(2.0), tall(8.0));
        assert!((1..900).all(|k| tall(f64::from(k) * 0.1) >= tall(f64::from(k - 1) * 0.1)));
        assert!((tall(60.0) - 1.3 * 60f64.hypot(22.3)).abs() < 1e-9);
    }
    /// A level told is all of a tree however far it is; none told, by how far it is (in full near, its middle level farther, then its far one, by its
    /// pictures past that), two of them as one gives way to the next, the one going and the one coming the other's pixels.
    #[test]
    fn a_level_told_is_all_of_a_tree() {
        let to = &level_at(150.0);
        let at = |level: Option<u8>, far: f64| {
            let mut lists = Vec::new();
            levelled(&mut lists, 0, (to, forced(to, level, far)), |from, to| Stood { place: [0.0; 4], how: [0.0, 0.0, from as f32, to as f32], how2: [0.0; 4], which: 0, bend: draw::trees::BEND });
            lists.iter().map(|l| (l.1, l.2.how[2], l.2.how[3])).collect::<Vec<(u8, f32, f32)>>()
        };
        for far in [0.0, 19.0, 40.0, 58.0, 300.0] {
            for level in 0..LEVELS as u8 {
                assert_eq!(at(Some(level), far), [(level, 0.0, 1.0)], "level {level}, {far} sizes off");
            }
        }
        let whole = |level: u8| vec![(level, 0.0, 1.0)];
        assert_eq!([0.0, 40.0, 110.0, 300.0].map(|far| at(None, far)), [whole(0), whole(1), whole(2), vec![]]);
        for k in 0..LEVELS {
            let two = at(None, to[k]);
            assert_eq!(two[0], (k as u8, 0.5, 1.0));
            assert_eq!(two.get(1), (k + 1 < LEVELS).then_some(&(k as u8 + 1, 0.0, 0.5)));
        }
    }
}
