//! What lies among a world's trees in its view (its rocks are made by `quarry.rs`): each beat, the things lying near enough to be drawn by their corners listed from the processor's own tiles, by lots of a kind.
use base::jobs::{At as Hold, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use draw::strewn::{LOTS, Lain, Lot};
use forms::things::{self, Ball};
use world::moment::{At, Chart};
use world::patch::trees::{Tile, What};
use world::strewn::Strewn;
use world::worlds::{Placed, Squares};

use std::sync::Arc;

use crate::card::Card;
use crate::loading::Haste;
use crate::sight::Sight;
use crate::sown::{Left, Lies};
use crate::specked::{Asks, Specked};

/// How many lying things there is room for from the first.
const MOST: usize = 8192;
/// How far the big things and the small ones are drawn at all, by their pictures, m (today's `things` of its detail, 3 km; `SMALL_REACH`).
const FAR: [f64; 2] = [3000.0, 250.0];
/// How far the big things and the small ones are looked for at the most, m.
pub(crate) const REACH: [f64; 2] = [420.0, 60.0];

/// Where each of a tile's things lies on a chart and how its ground leans there (`world::strewn::Lying::on`), in the tile's order: made with the
/// tile, on the jobs' threads, for the chart it was asked on. Worked out each beat for each thing, for the view and again for the sun's maps, it took
/// some 7 ms of each frame (17,000 things held round the eye, the owner's flight, 2026-12-21).
type Onto = Vec<On>;
/// One of them: where it lies on the chart, how its ground leans, and what tells whether it is seen (its foot, its size, its kind), so that one left out
/// is never read whole: they were, each frame, out of three megabytes.
#[derive(Clone, Copy)]
struct On {
    at: [f64; 2],
    lean: [f64; 2],
    foot: f64,
    size: f64,
    kind: usize,
}
impl On {
    fn of(l: &world::strewn::Lying, p: &Placed, chart: &Chart) -> On {
        let (at, lean) = l.on(p, chart);
        On { at, lean, foot: l.foot, size: l.size, kind: l.kind }
    }
}
/// A kind this beat, worked out once for all of it: whether it is drawn, its ball at its size 1, how far off one of that size is still its model, m.
struct Now {
    draws: bool,
    centre: [f64; 3],
    radius: f64,
    far: f64,
}
/// Each held tile's places, and lists of them let go, for the next ones: as many as there are tiles kept, so that neither grows as tiles come and go.
struct Places {
    tiles: Vec<(Tile, Chart, Onto)>,
    spare: Vec<Onto>,
}
impl Default for Places {
    fn default() -> Places {
        Places { tiles: Vec::with_capacity(world::strewn::KEPT + 1), spare: Vec::with_capacity(world::strewn::KEPT + 1) }
    }
}
/// Its things, each where it lies on the chart: from what was made with its tile, or worked out here where that was made for another chart.
fn laid<'a>(placed: &'a Places, strewn: &'a Strewn, p: &'a Placed, chart: &'a Chart) -> impl Iterator<Item = (&'a world::strewn::Lying, ([f64; 2], [f64; 2]))> + 'a {
    laid_on(placed, strewn, p, chart).map(|(l, o)| (l, (o.at, o.lean)))
}
/// The same with what tells whether each is seen.
fn laid_on<'a>(placed: &'a Places, strewn: &'a Strewn, p: &'a Placed, chart: &'a Chart) -> impl Iterator<Item = (&'a world::strewn::Lying, On)> + 'a {
    strewn.tiles().flat_map(move |(t, lying)| {
        let onto = placed.tiles.iter().find(|e| e.0 == t && e.1 == *chart).map(|e| &e.2[..]).filter(|o| o.len() == lying.len());
        lying.iter().enumerate().map(move |(k, l)| (l, onto.map_or_else(|| On::of(l, p, chart), |o| o[k])))
    })
}
fn onto(lying: &[world::strewn::Lying], p: &Placed, chart: &Chart, into: &mut Onto) {
    into.clear();
    into.extend(lying.iter().map(|l| On::of(l, p, chart)));
}

/// A thing shown where it is asked (the Ascended Editor's): its kind, where it lies on the chart, its foot over the gate's ground, m, its size, its
/// model's times this, its turn, radians; which of its kind's models it is (a stone's shapes, a bush's plants), none: each the next one's; whether it
/// has the south's seasons, as the world's own there have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownThing {
    pub kind: usize,
    pub at: [f64; 2],
    pub foot: f64,
    pub size: f64,
    pub turn: f64,
    pub model: Option<usize>,
    pub south: bool,
    /// How light it is among its kind (0.82 to 1.16; 1 its own colour): which of its flowers' sorts it is goes by it.
    pub light: f64,
}
impl ShownThing {
    /// As the world's own are told the card: as if in a meadow, never cold, no snow on it.
    fn lain(&self) -> Lain {
        let south = if self.south { 32.0 } else { 0.0 };
        Lain { place: [self.at[0] as f32, self.foot as f32, self.at[1] as f32, self.size as f32], how: [self.turn as f32, self.light as f32, 0.0, 0.0], own: [self.kind as f32, 5.0 + south, 20.0, 5.0] }
    }
}

pub struct Lying {
    /// The patch the world's things are kept to, as its trees are (`Forest::keep_within`): none past it; with no reach, none at all.
    pub kept: Option<([f64; 3], f64)>,
    /// Which sorts of the world's own are left out (`leave_out`).
    left: Left,
    big: Strewn,
    small: Strewn,
    /// The hands that make the big things' tiles and the small ones', the tile each is at, and a list's room to give it back: a beat makes none
    /// itself, unless all are asked now.
    strewers: [(Hand<Strewing>, Option<Tile>, Vec<world::strewn::Lying>); 2],
    /// The tiles of each whose job fell once.
    fallen: [crate::fallen::Fallen<Tile>; 2],
    quarry: crate::quarry::Quarry,
    /// Each kind's ball, once they are made.
    balls: Vec<Ball>,
    /// Those listed this beat, before they are sorted by kind: kept from beat to beat.
    lists: Vec<(usize, Lain)>,
    /// The order those near are told in: each one's model and how far off it is, then its place in `lists` (sorted themselves they were most of the time).
    order: Vec<(u64, u32)>,
    /// Its kinds this beat (`now`).
    kinds: Vec<Now>,
    lain: Vec<Lain>,
    lots: Vec<Lot>,
    /// Those far off, the big ones and the small ones, by the tile; the tiles shown this beat.
    far: [Specked; 2],
    shown: Vec<u64>,
    /// Those that throw a shadow into each of the sun's maps, as they were listed last.
    cast: [(Vec<Lain>, Vec<Lot>); 2],
    /// The grass near.
    turf: crate::turfed::Turfed,
    meadow: crate::meadowed::Meadowed,
    /// The big things' tiles' places and the small ones'.
    placed: [Places; 2],
    /// The soil against the rocks near, as the land's pixels see it.
    pub(crate) lips: crate::lips::Lips,
    /// Kinds to be shown apart, once on the card (`Sown::show`); the things shown where they are asked.
    sow: Option<Vec<crate::sown::Own>>,
    strew_shown: Option<Vec<crate::stones::Stone>>,
    shown_things: Vec<ShownThing>,
    /// The earth torn up at the feet of the trees that lie near, told anew each beat by whoever lists them (`crate::lain::torn`).
    pub torn: Vec<Lain>,
    /// Its beat's parts, timed (`Forest::parts`).
    pub parts: Vec<(&'static &'static str, web_time::Instant, std::time::Duration)>,
}

/// Where a tile's things are made, by a hand of the jobs': the world and the tile asked, the strewn things it makes them with, its own, and the list.
#[derive(Default)]
struct Strewing {
    of: Option<(Arc<Placed>, Chart, Tile)>,
    strewn: Option<Strewn>,
    lying: Vec<world::strewn::Lying>,
    onto: Onto,
}
fn strewn(room: &mut Strewing, _: &Wanted<'_>) {
    let Some((p, chart, t)) = &room.of else { return };
    room.strewn.get_or_insert_with(|| Strewn::making(t.what)).tile_into(p, *t, &mut room.lying);
    onto(&room.lying, p, chart, &mut room.onto);
}

/// One lying as it is told to the model it is drawn by: what that adds to its kind added.
fn told_by((model, adds): (usize, f32), l: Lain) -> (usize, Lain) {
    (model, Lain { own: [l.own[0] + adds, l.own[1], l.own[2], l.own[3]], ..l })
}
/// Those listed, those of one model beside one another, told apart from their models: each, and where those of a model begin and how many they are.
fn lotted(lists: impl Iterator<Item = (usize, Lain)>, lain: &mut Vec<Lain>, lots: &mut Vec<Lot>) {
    lain.clear();
    lots.clear();
    for (kind, l) in lists {
        match lots.last_mut() {
            Some(lot) if lot.kind == kind => lot.count += 1,
            _ => lots.push(Lot { kind, first: lain.len() as u32, count: 1 }),
        }
        lain.push(l);
    }
}

impl Lying {
    pub fn new(p: &Placed, pool: &Pool) -> Lying {
        Lying { fallen: Default::default(), kept: None, left: [false; 6], big: Strewn::new(What::Big), small: Strewn::new(What::Small), strewers: [0, 1].map(|_| (Hand::new(Strewing::default(), strewn), None, Vec::new())), quarry: crate::quarry::Quarry::new(p, pool), balls: vec![Ball::NONE; things::MANY], lists: Vec::with_capacity(MOST), order: Vec::with_capacity(MOST), kinds: Vec::new(), lain: Vec::with_capacity(MOST), lots: Vec::with_capacity(LOTS), far: [Specked::new(What::Big), Specked::new(What::Small)], shown: Vec::with_capacity(4096), cast: [0, 1].map(|_| (Vec::with_capacity(MOST), Vec::with_capacity(LOTS))), turf: crate::turfed::Turfed::new(p), meadow: crate::meadowed::Meadowed::new(p, pool), placed: Default::default(), lips: Default::default(), sow: None, strew_shown: None, shown_things: Vec::new(), torn: Vec::with_capacity(crate::lain::TORN), parts: Vec::new() }
    }
    /// Its grass drawn, near and far, or none of it (the Ascended Editor's Nature Viewer).
    pub fn grass_shown(&mut self, on: bool) {
        (self.turf.off, self.meadow.off) = (!on, !on);
    }
    /// Which sorts of the world's own things are left out, near, far and in the sun's maps (the Ascended Editor's Nature Viewer), from the next beat.
    /// Gives whether that changes any.
    pub fn leave_out(&mut self, left: Left) -> bool {
        let changed = self.left != left;
        if changed {
            self.left = left;
            self.quarry.sown.leave_out(left);
        }
        changed
    }
    /// Whether its plants are pictures sooner, at the lowest quality: from the next beat.
    pub fn sooner(&mut self, soon: bool) {
        self.quarry.sown.sooner(soon);
    }
    /// Whether a kind of the world's own is drawn: what draws it is on the card, and its sort is not left out.
    fn draws(&self, scene: &Scene, kind: usize) -> bool {
        let sort = || if things::stone_of(kind).is_some() { Lies::Stones } else { self.quarry.sown.lies(kind).unwrap_or(Lies::Wood) };
        self.has(scene, kind) && !self.shown_kinds().contains(&kind) && (self.left == [false; 6] || !self.left[sort() as usize])
    }
    /// Its grass made again from these forms (`Meadowed::regrow`).
    pub fn regrow(&mut self, p: &Placed, pool: &Pool, forms: crate::made::Forms) {
        self.meadow.regrow(p, pool, forms);
        self.lips = Default::default();
    }
    /// Begun anew on another card (`Forest::again`): what a viewer set of it, and its grass's forms, as they `were`.
    pub(crate) fn as_were(&mut self, were: Lying, p: &Placed, pool: &Pool) {
        self.leave_out(were.left);
        (self.turf.off, self.meadow.off) = (were.turf.off, were.meadow.off);
        (self.sow, self.strew_shown, self.shown_things) = (were.sow, were.strew_shown, were.shown_things);
        if let Some(forms) = were.meadow.forms() {
            self.meadow.regrow(p, pool, forms);
        }
    }
    /// Whether its rocks are still being made.
    pub fn waits(&self) -> bool {
        self.quarry.waits()
    }
    /// Its things' tiles far off listed in one order (`Afield::in_order`).
    pub(crate) fn in_order(&mut self) {
        self.far.iter_mut().for_each(Specked::in_order);
    }
    /// Its things' tiles far off let go, to be made again.
    pub fn away(&mut self) {
        self.far.iter_mut().for_each(Specked::away);
    }
    /// What of it is there near: how many of its kinds' balls, its big things' tiles and its small ones'. Another, and what throws a shadow is not the same.
    pub(crate) fn held(&self) -> (usize, [(usize, Option<Tile>); 2]) {
        (self.balls.iter().filter(|b| b.radius > 0.0).count(), [self.big.held(), self.small.held()])
    }
    /// Whether tiles near are still to come.
    pub fn waits_near(&self) -> bool {
        self.strewers.iter().any(|s| s.1.is_some())
    }
    /// Whether what a beat brings is still to come: its kinds' pictures, the tiles of those far off.
    pub fn waits_far(&self) -> bool {
        self.quarry.unpainted() || self.far.iter().any(Specked::waits)
    }
    pub fn waits_grass(&self) -> bool {
        self.turf.waits() || self.meadow.waits()
    }
    /// Its rocks, once made, onto the card, with their grain; each kind's ball. `played`: a frame is to be kept, all of it put there on the pool's threads.
    pub fn taken(&mut self, card: &Card, scene: &mut Scene, played: Option<&Pool>) {
        let waited = self.quarry.waits();
        self.quarry.taken(card, scene, played);
        let sow = if self.quarry.waits() { None } else { self.sow.take() };
        if let Some(kinds) = &sow {
            let made = crate::sown::made(kinds);
            self.quarry.sown.show((&card.device, &card.queue), scene, kinds.clone(), &made);
            self.quarry.stones.show((&card.device, &card.queue), scene, Vec::new(), Vec::new());
        }
        let stones = if self.quarry.waits() { None } else { self.strew_shown.take() };
        if let Some(kinds) = &stones {
            let made = crate::stones::made(kinds);
            self.quarry.stones.show((&card.device, &card.queue), scene, kinds.clone(), made);
            self.quarry.sown.show((&card.device, &card.queue), scene, Vec::new(), &[]);
        }
        if (waited && !self.quarry.waits()) || sow.is_some() || stones.is_some() {
            self.quarry.sown.balls_into(&mut self.balls);
            self.quarry.stones.balls_into(&mut self.balls);
        }
    }
    /// Kinds shown apart, past the world's own (low cacti, mushrooms: `sown::Own`), any form whatever the world (the Ascended Editor's): made and put on
    /// the card with the next beat, as kinds `sown::SHOWN` on (`shown_kinds`), five at the most.
    pub fn sow_shown<K: Into<crate::sown::Own>>(&mut self, kinds: Vec<K>) {
        self.sow = Some(kinds.into_iter().map(Into::into).collect());
    }
    /// Stones shown apart in their place (the Ascended Editor's), any rock and any way it came (`Stone::of`): with the next beat, as kinds `sown::SHOWN`
    /// on, five at the most. Of those shown of a kind (`show_things`), the first is its first form, the next its next.
    pub fn strew_shown(&mut self, kinds: Vec<crate::stones::Stone>) {
        self.strew_shown = Some(kinds);
    }
    /// The things' kinds those shown apart are, once on the card.
    pub fn shown_kinds(&self) -> core::ops::Range<usize> {
        let (sown, stones) = (self.quarry.sown.shown_kinds(), self.quarry.stones.shown_kinds());
        if stones.is_empty() { sown } else { stones }
    }
    /// Things shown where they are asked, listed with the world's own each beat, culled as they are; those shown before let go. One of the world's own
    /// kinds may be asked, the first of them, though its sort is left out.
    pub fn show_things(&mut self, shown: &[ShownThing]) {
        self.quarry.sown.ask(shown.iter().map(|s| s.kind).find(|k| *k < crate::sown::SHOWN));
        self.shown_things.clear();
        self.shown_things.extend_from_slice(shown);
    }
    /// Those shown where asked and the earth fallen trees tore up, as the world's own are listed: each a lain thing, with its chance (a stone's form, a
    /// bush's plant by it; a raw mound is its kind's first).
    fn shown_lain(&self) -> impl Iterator<Item = (usize, f64, [f64; 3], Lain)> + '_ {
        let torn = self.torn.iter().filter(|_| !self.left[Lies::Wood as usize]);
        let torn = torn.map(|l| (l.own[0] as usize, 0.0, [l.place[0], l.place[1], l.place[2]].map(f64::from), *l));
        self.shown_things.iter().enumerate().map(|(i, s)| {
            let nth = s.model.unwrap_or_else(|| self.shown_things[..i].iter().filter(|o| o.kind == s.kind).count());
            let forms = self.quarry.stones.forms(s.kind).max(self.quarry.sown.stands(s.kind)).max(1);
            (s.kind, ((nth % forms) as f64 + 0.5) / forms as f64, [s.at[0], s.foot, s.at[1]], s.lain())
        }).chain(torn)
    }

    /// A beat: `eye`, where it is on the chart; `focal`, a metre's pixels a metre away, `high`, how high the eye is over its ground, m, `window`,
    /// the picture's size; `sight`: whether the eye sees a ball of the chart; `haste`: a little more of it made a beat, as much as is ready, or every tile near now; `grass`: the
    /// grass's own chart and its step onto the chart now.
    pub fn beat(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), (p, squares): (&Arc<Placed>, &Squares), (at, (chart, grass), eye): (&At, (&Chart, (&Chart, [f64; 2])), [f64; 3]), (focal, high, window): (f64, f64, [f32; 2]), sight: &Sight, (haste, phase, later, painted): (Haste, f64, f64, bool)) {
        self.parts.clear();
        let (all, whole) = (haste != Haste::Played, haste == Haste::Whole);
        let mut from = web_time::Instant::now();
        let mut lap = |parts: &mut Vec<_>, name: &'static &'static str| {
            parts.push((name, from, from.elapsed()));
            from = web_time::Instant::now();
        };
        self.taken(card, scene, (!all).then_some(pool));
        lap(&mut self.parts, &"what lies: stones, plants given");
        self.turf.beat((card, scene), (p, squares), (grass, eye, high), sight, haste);
        lap(&mut self.parts, &"what lies: the grass near");
        self.meadow.beat((card, scene, pool), p, (grass, eye, high), sight, ((phase, painted), haste));
        lap(&mut self.parts, &"what lies: the meadow");
        self.quarry.windowed(card, scene, window);
        self.quarry.sown.looks(&card.queue, scene, || p.fielded(), (phase, later));
        self.quarry.sown.blows(&card.queue, scene, world::bend::lee_on(p, chart, at.up));
        self.quarry.paint(card, scene, pool, if all { crate::quarry::LAYERS } else { 2 });
        lap(&mut self.parts, &"what lies: stones, plants");
        // (Those far off: none from higher than any of its kind is drawn.)
        self.far_tiles((card, scene, pool), p, (at, chart, eye), high, (sight, haste));
        if self.kept.is_some_and(|(_, r)| r <= 0.0) {
            self.shown.clear();
        }
        // (All its sorts left out, none of a kind shown alone is far off either.)
        scene.sown_far.show(&card.device, &card.queue, if self.left == [true; 6] { &[] } else { &self.shown });
        scene.stone_far.show(&card.device, &card.queue, if self.left[Lies::Stones as usize] { &[] } else { &self.shown });
        lap(&mut self.parts, &"what lies: far off");
        // (No farther than the widest of each may still be its model: the world's own low cacti among the big ones.)
        let reach = {
            let own = &self.quarry.sown;
            let kinds = own.kinds().map(|k| (k, own.small(k), own.sized(k)));
            let stones = &self.quarry.stones;
            let widest = |small: bool| {
                let stones = stones.kinds().map(|k| self.far(k, stones.widest(k, small), focal));
                kinds.clone().filter(|k| k.1 == small).map(|(k, _, sized)| self.far(k, sized.iter().sum(), focal)).chain(stones).fold(0.0, f64::max)
            };
            [REACH[0].min(widest(false)), REACH[1].min(widest(true))]
        };
        // (Over the ground, so much less of it round: none from higher than it reaches.)
        let round = |reach: f64| if high < reach { (reach * reach - high * high).sqrt() } else { 0.0 };
        let reach = reach.map(|r| round(r + 2.0));
        if whole {
            for (strewn, reach) in [(&mut self.big, reach[0]), (&mut self.small, reach[1])] {
                if reach > 0.0 {
                    strewn.hold(p, at.up, reach, 99);
                } else {
                    strewn.away();
                }
            }
            // (Those a played beat before asked of the jobs waited for no more: `Forest::beat`.)
            self.strewers.iter_mut().for_each(|s| s.1 = None);
        } else {
            self.strew(pool, p, (at.up, chart), reach);
        }
        self.place(p, chart);
        self.lipped(card, scene, p, (chart, eye, high));
        lap(&mut self.parts, &"what lies: tiles near");
        self.near_listed(scene, (p, chart, eye), focal, sight);
        lap(&mut self.parts, &"what lies: near listed");
        scene.things.lie(&card.device, &card.queue, &self.lain, &self.lots);
        lap(&mut self.parts, &"what lies: near told the card");
    }
    /// Its kinds as they are this beat.
    fn now(&mut self, scene: &Scene, focal: f64) {
        let mut kinds = std::mem::take(&mut self.kinds);
        kinds.clear();
        kinds.extend(self.balls.iter().enumerate().map(|(k, b)| Now { draws: self.draws(scene, k), centre: b.centre, radius: b.radius, far: self.far(k, 1.0, focal) }));
        self.kinds = kinds;
    }
    /// Those near that the eye sees, by lots, and the lots, the nearest first.
    fn near_listed(&mut self, scene: &Scene, (p, chart, eye): (&Placed, &Chart, [f64; 3]), focal: f64, sight: &Sight) {
        self.now(scene, focal);
        let mut lists = std::mem::take(&mut self.lists);
        lists.clear();
        let laid = laid_on(&self.placed[0], &self.big, p, chart).chain(laid_on(&self.placed[1], &self.small, p, chart));
        let kept = self.kept.map(|(w, r)| (chart.flat(w, p.globe.radius), r));
        for (t, on) in laid {
            let Some(now) = self.kinds.get(on.kind).filter(|n| n.draws) else { continue };
            let ([x, z], size, far) = (on.at, on.size, now.far * on.size);
            let middle = [x + now.centre[0] * size, on.foot + now.centre[1] * size, z + now.centre[2] * size];
            let off = (0..3).map(|k| (middle[k] - eye[k]) * (middle[k] - eye[k])).sum::<f64>();
            // (Out of the view, or behind hills and thick woods: left out.)
            if off > far * far || !sight.shows(middle, now.radius * size) || crate::forest::outside(kept, on.at) {
                continue;
            }
            let px = 2.0 * now.radius * size * focal / off.sqrt().max(0.01);
            self.listed((on.kind, t.chance), px, crate::specked::lain(t, on.at, on.lean), &mut lists);
        }
        for (kind, chance, [x, foot, z], l) in self.shown_lain().filter(|s| self.has(scene, s.0)) {
            let Some(ball) = self.balls.get(kind) else { continue };
            let size = f64::from(l.place[3]);
            let middle = [x + ball.centre[0] * size, foot + ball.centre[1] * size, z + ball.centre[2] * size];
            let off = (0..3).map(|k| (middle[k] - eye[k]) * (middle[k] - eye[k])).sum::<f64>().sqrt();
            if off <= self.far(kind, size, focal) && sight.shows(middle, ball.radius * size) {
                self.listed((kind, chance), 2.0 * ball.radius * size * focal / off.max(0.01), l, &mut lists);
            }
        }
        // (The nearest first, of one model and of all, as the trees are: a leaf behind another's is left out before it is cut out. What is not under 0
        // is in the order of its bits.)
        let off = |l: &Lain| crate::forest::off_from(eye, &l.place);
        self.order.clear();
        self.order.extend(lists.iter().enumerate().map(|(k, (model, l))| ((*model as u64) << 32 | u64::from(off(l).to_bits()), k as u32)));
        self.order.sort_unstable();
        lotted(self.order.iter().map(|o| lists[o.1 as usize]), &mut self.lain, &mut self.lots);
        let lain = &self.lain;
        self.lots.sort_unstable_by(|a, b| off(&lain[a.first as usize]).total_cmp(&off(&lain[b.first as usize])));
        self.lists = lists;
    }
    /// The lips of soil round the rocks near, told to the card when they change: none from high up, nor where its stones are left out, nor on bare rock
    /// and lava, which have no soil.
    fn lipped(&mut self, card: &Card, scene: &Scene, p: &Placed, (chart, eye, high): (&Chart, [f64; 3], f64)) {
        let (at, of) = ([eye[0], eye[2]], [&self.big, &self.small]);
        let on = high < crate::lips::HIGH && !self.left[Lies::Stones as usize];
        let tiles = || of.into_iter().flat_map(|s| s.tiles().map(|t| t.0));
        let kept = self.kept.map(|(w, r)| (chart.flat(w, p.globe.radius), r));
        let (placed, stones) = (&self.placed, &self.quarry.stones);
        let told = self.lips.beat(on.then_some((tiles, chart, at)), |out, reach| {
            for (t, ([x, z], lean)) in laid(&placed[0], of[0], p, chart).chain(laid(&placed[1], of[1], p, chart)) {
                if (x - at[0]).abs().max((z - at[1]).abs()) > reach || crate::forest::outside(kept, [x, z]) || !crate::lips::soil(t.cover) {
                    continue;
                }
                let Some((foot, lies)) = stones.footing(t.kind, t.chance) else { continue };
                crate::lips::laid(foot, lies, ([x, z], t.size, t.turn, lean)).for_each(|l| out(l.on(t.cover)));
            }
        });
        if let Some(block) = told {
            scene.lips_told(&card.queue, block);
        }
    }
    /// Whether what draws a kind is on the card.
    fn has(&self, scene: &Scene, kind: usize) -> bool {
        scene.things.has(self.shaded(kind, 0.0, false).0)
    }
    /// The model one throws its shadow by into a sun's map, and what it adds to its kind as it is told: its kind's own, a stone's form's, a bush's plant's.
    fn shaded(&self, kind: usize, chance: f64, far: bool) -> (usize, f32) {
        let stone = self.quarry.stones.shaded(kind, chance, far).map(|m| (m, 0.0));
        stone.or_else(|| self.quarry.sown.shaded(kind, chance)).unwrap_or((kind, 0.0))
    }
    /// One seen so many pixels across into the lists, by its model: a stone by its form's, a bush by its plant's at its level, by both while one gives way
    /// to the other.
    fn listed(&self, (kind, chance): (usize, f64), px: f64, l: Lain, lists: &mut Vec<(usize, Lain)>) {
        match self.quarry.stones.drawn(kind, chance, px).or_else(|| self.quarry.sown.drawn(kind, chance, px)) {
            None => lists.push((kind, l)),
            Some(by) => lists.extend(by.into_iter().flatten().map(|by| told_by(by, l))),
        }
    }
    /// Its things' tiles far off, made and asked for; those the eye sees listed.
    fn far_tiles(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), p: &Arc<Placed>, (at, chart, eye): (&At, &Chart, [f64; 3]), high: f64, (sight, haste): (&Sight, Haste)) {
        self.shown.clear();
        for (far, most) in self.far.iter_mut().zip(FAR) {
            let round = crate::spread::over_the_ground(most, high);
            far.beat((card, scene), pool, &Asks { place: p, up: at.up, chart, eye, reach: most, round, haste }, sight, &mut self.shown);
        }
    }
    /// What needs none of the card's programs, made while they are compiled (`Flown::meanwhile`).
    pub fn meanwhile(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), p: &Arc<Placed>, (at, chart): (&At, &Chart), high: f64) {
        self.taken(card, scene, None);
        let [x, z] = chart.flat(at.up, p.globe.radius);
        self.far_tiles((card, scene, pool), p, (at, chart, [x, at.y, z]), high, (&Sight::default(), Haste::Hidden));
    }
    /// Each near tile's places on the chart, where none was made with it for this chart; those of tiles no longer near let go.
    fn place(&mut self, p: &Placed, chart: &Chart) {
        for (placed, strewn) in self.placed.iter_mut().zip([&self.big, &self.small]) {
            let Places { tiles, spare } = placed;
            let mut k = 0;
            while k < tiles.len() {
                if strewn.tiles().any(|(t, _)| t == tiles[k].0) && tiles[k].1 == *chart {
                    k += 1;
                } else {
                    spare.push(tiles.swap_remove(k).2);
                }
            }
            for (t, lying) in strewn.tiles() {
                if !tiles.iter().any(|e| e.0 == t) {
                    let mut into = spare.pop().unwrap_or_default();
                    onto(lying, p, chart, &mut into);
                    tiles.push((t, *chart, into));
                }
            }
        }
    }
    /// The nearest tile of big things and of small ones not there yet asked of the jobs, one of each at a time; those made taken. None asked where
    /// none reaches.
    fn strew(&mut self, pool: &Pool, p: &Arc<Placed>, (up, chart): ([f64; 3], &Chart), reach: [f64; 2]) {
        for (k, strewn) in [&mut self.big, &mut self.small].into_iter().enumerate() {
            let (hand, at, back) = &mut self.strewers[k];
            let placed = &mut self.placed[k];
            if let Some(asked) = *at {
                match hand.take(|r| r.of.as_ref().filter(|o| Arc::ptr_eq(&o.0, p)).map(|o| (o.1, o.2)).map(|(c, t)| (c, t, std::mem::take(&mut r.lying), std::mem::take(&mut r.onto)))) {
                    Hold::Working => continue,
                    Hold::Done(Some((c, t, lying, onto))) => {
                        *back = strewn.put(t, lying);
                        // (Its places kept with it, where none are kept for it yet.)
                        if placed.tiles.iter().any(|e| e.0 == t) {
                            placed.spare.push(onto);
                        } else {
                            placed.tiles.push((t, c, onto));
                        }
                    }
                    // (Left bare: no more asked for, nor waited for.)
                    Hold::Failed if !self.fallen[k].again(asked) => *back = strewn.put(asked, std::mem::take(back)),
                    Hold::Done(None) | Hold::Free | Hold::Failed => {}
                }
                *at = None;
            }
            if reach[k] <= 0.0 {
                strewn.away();
                continue;
            }
            if let Some(t) = strewn.wants(p, up, reach[k])
                && hand.ask(pool, Need::UnderTheFeet, |r| {
                    // (Another world's things are not this one's.)
                    if r.of.as_ref().is_some_and(|o| !Arc::ptr_eq(&o.0, p)) {
                        r.strewn = None;
                    }
                    r.of = Some((p.clone(), *chart, t));
                    if r.lying.capacity() == 0 {
                        r.lying = std::mem::take(back);
                    }
                    if r.onto.capacity() == 0 {
                        r.onto = placed.spare.pop().unwrap_or_default();
                    }
                })
            {
                *at = Some(t);
            }
        }
    }
    /// Whether something of what lies here glows by night, and what of it does round an eye (`Forest::shining`).
    pub(crate) fn glows(&self) -> bool {
        self.quarry.sown.glows()
    }
    pub(crate) fn shining(&self, (p, chart): (&Placed, &Chart), (eye, sun, season): ([f64; 3], f64, f64), out: &mut crate::glowing::Glowing) {
        let [_, reach] = crate::glowing::Glowing::reach();
        if !self.glows() {
            return;
        }
        for (t, ([x, z], _)) in laid(&self.placed[0], &self.big, p, chart).chain(laid(&self.placed[1], &self.small, p, chart)) {
            let (dx, dz) = (x - eye[0], z - eye[2]);
            if dx * dx + dz * dz > reach * reach {
                continue;
            }
            let (Some(light), Some(ball)) = (self.quarry.sown.shines(t, season), self.balls.get(t.kind)) else { continue };
            // (As wide as it is seen from over it, half of it leaves.)
            let (wide, lit) = (ball.radius * t.size, crate::glowing::now(t.light, sun) * if t.field { crate::glowing::FIELDED } else { 1.0 });
            out.small([x, t.foot + ball.centre[1].max(0.0) * t.size, z], light.map(|c| c * lit * 0.5 * core::f64::consts::PI * wide * wide), ((dx * dx + dz * dz).sqrt(), wide));
        }
    }
    /// Its big things near, by their tile, as they are held: for the jumper's HUD.
    pub fn big_tiles(&self) -> impl Iterator<Item = (Tile, &[world::strewn::Lying])> {
        self.big.tiles()
    }
    /// How big a kind of its own is, m (its least, how much more at its most): none of a kind it has not, nor of a stone.
    pub fn sized(&self, kind: usize) -> [f64; 2] {
        self.quarry.sown.sized(kind)
    }
    /// A kind's ball at its size 1 (where its middle is over its foot, how far it reaches): for the jumper's HUD.
    pub fn ball(&self, kind: usize) -> Option<&Ball> {
        self.balls.get(kind)
    }
    /// Its fields of flowers' colours now, from afar (`Sown::fields`).
    pub fn fields(&self) -> &[[f32; 4]; 32] {
        &self.quarry.sown.fields
    }
    /// Its world's own stones.
    pub(crate) fn stones(&self) -> &crate::stones::Stones {
        &self.quarry.stones
    }
    /// Its big things near and its bigger small stones (`stones::FELT`), each where it lies on the chart, and what they are made of: what whoever walks
    /// may meet (`underfoot.rs`).
    pub fn big<'a>(&'a self, p: &'a Placed, chart: &'a Chart) -> (impl Iterator<Item = (&'a world::strewn::Lying, ([f64; 2], [f64; 2]))>, &'a crate::quarry::Quarry) {
        let small = laid(&self.placed[1], &self.small, p, chart).filter(|(t, _)| t.size > crate::stones::FELT && things::stone_of(t.kind).is_some());
        (laid(&self.placed[0], &self.big, p, chart).chain(small), &self.quarry)
    }
    /// Those that throw a shadow into one of the sun's maps (`far`: the second), listed: what is big within `reach` m of a place of the chart, in the
    /// far one what is wide alone (today's `FAR_WIDE`), in the near one the ferns, the reeds and the bigger small stones within 50 m too.
    pub fn cast(&mut self, scene: &Scene, p: &Placed, chart: &Chart, (at, reach): ([f64; 3], f64), far: bool) -> (&[Lain], &[Lot]) {
        self.now(scene, 1.0);
        let mut lists = std::mem::take(&mut self.lists);
        lists.clear();
        let kept = self.kept.map(|(w, r)| (chart.flat(w, p.globe.radius), r));
        let near = |x: f64, z: f64, reach: f64| (x - at[0]) * (x - at[0]) + (z - at[2]) * (z - at[2]) < reach * reach;
        let within = |x: f64, z: f64, reach: f64| near(x, z, reach) && !crate::forest::outside(kept, [x, z]);
        let by = |kind: usize, chance: f64, l: Lain| told_by(self.shaded(kind, chance, far), l);
        let small = |t: &world::strewn::Lying| self.quarry.sown.casts(t.kind) || (t.size > crate::stones::FELT && things::stone_of(t.kind).is_some());
        for (t, on) in laid_on(&self.placed[0], &self.big, p, chart) {
            let wide = self.kinds.get(on.kind).is_some_and(|n| n.draws && (!far || 2.0 * n.radius * on.size > 0.9));
            if wide && within(on.at[0], on.at[1], reach) {
                lists.push(by(on.kind, t.chance, crate::specked::lain(t, on.at, on.lean)));
            }
        }
        for (t, on) in laid_on(&self.placed[1], &self.small, p, chart).filter(|_| !far) {
            if within(on.at[0], on.at[1], reach.min(50.0)) && small(t) && self.draws(scene, on.kind) {
                lists.push(by(on.kind, t.chance, crate::specked::lain(t, on.at, on.lean)));
            }
        }
        // (Those shown where asked, into the near map, whatever the world's own are kept to.)
        let shown = self.shown_lain().filter(|s| !far && self.has(scene, s.0) && near(s.2[0], s.2[2], reach));
        lists.extend(shown.map(|(kind, chance, _, l)| by(kind, chance, l)));
        lists.sort_unstable_by_key(|l| l.0);
        let (lain, lots) = &mut self.cast[usize::from(far)];
        lotted(lists.iter().copied(), lain, lots);
        self.lists = lists;
        (lain, lots)
    }
    /// How far off a thing so big of its kind is still drawn as its model, m.
    fn far(&self, kind: usize, size: f64, focal: f64) -> f64 {
        // (What is thin is its model farther; what carpets the ground, or stands in closed beds, its picture sooner.)
        2.0 * self.balls.get(kind).map_or(0.0, |b| b.radius) * size * focal / self.quarry.sown.reach(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sun's maps are drawn again as what lies near comes, by this number (`Forest::stood`): bushes that came after the trees had no shadow (2026-12-30).
    #[test]
    fn what_comes_near_is_told() {
        let mut small = Strewn::new(What::Small);
        let none = small.held();
        let _ = small.put(Tile { face: 0, i: 3, j: 4, what: What::Small }, Vec::new());
        assert!(none != small.held());
        assert!(include_str!("lying.rs").contains("[self.big.held(), self.small.held()]"));
        assert!(include_str!("forest.rs").contains("self.made += (self.things.held() != lay) as u64;"));
    }

    /// One shown where it is asked keeps the seasons of the half of the planet it is said to stand in, as a world's own.
    #[test]
    fn one_shown_keeps_its_half_s_seasons() {
        let shown = |south: bool| ShownThing { kind: 38, at: [3.0, 4.0], foot: 1.0, size: 2.0, turn: 0.5, model: None, south, light: 1.0 }.lain();
        assert_eq!([false, true].map(|s| (shown(s).own[1] as u32 >> 5) & 1), [0, 1]);
        assert!([false, true].iter().all(|s| shown(*s).own[1] as u32 & 31 == 5 && shown(*s).place == [3.0, 1.0, 4.0, 2.0]), "its cover, its place");
    }
}
