//! What lies among a world's trees in its view (its rocks are made by `quarry.rs`): each beat, the things lying near enough to be drawn by their corners listed from the processor's own tiles, by lots of a kind.
use base::jobs::{At as Hold, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use draw::strewn::{Lain, Lot};
use forms::things::{self, Ball};
use world::moment::{At, Chart};
use world::patch::trees::{Tile, What};
use world::strewn::Strewn;
use world::worlds::{Placed, Squares};

use std::sync::Arc;

use crate::card::Card;
use crate::sight::Sight;
use crate::specked::{Asks, Specked};

/// How many lying things there is room for from the first.
const MOST: usize = 8192;
/// How far the big things and the small ones are drawn at all, by their pictures, m (today's `things` of its detail, 3 km; `SMALL_REACH`).
const FAR: [f64; 2] = [3000.0, 250.0];
/// How far the big things and the small ones are looked for at the most, m.
const REACH: [f64; 2] = [420.0, 60.0];

pub struct Lying {
    big: Strewn,
    small: Strewn,
    /// The hands that make the big things' tiles and the small ones', the tile each is at, and a list's room to give it back: a beat makes none
    /// itself, unless all are asked now.
    strewers: [(Hand<Strewing>, Option<Tile>, Vec<world::strewn::Lying>); 2],
    quarry: crate::quarry::Quarry,
    balls: Vec<Ball>,
    /// Those listed this beat, before they are sorted by kind: kept from beat to beat.
    lists: Vec<(usize, Lain)>,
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
}

/// Where a tile's things are made, by a hand of the jobs': the world and the tile asked, the strewn things it makes them with, its own, and the list.
#[derive(Default)]
struct Strewing {
    of: Option<(Arc<Placed>, Tile)>,
    strewn: Option<Strewn>,
    lying: Vec<world::strewn::Lying>,
}
fn strewn(room: &mut Strewing, _: &Wanted<'_>) {
    let Some((p, t)) = &room.of else { return };
    room.strewn.get_or_insert_with(|| Strewn::new(p.mapped.map.size, t.what)).tile_into(p, *t, &mut room.lying);
}

impl Lying {
    pub fn new(p: &Placed, pool: &Pool) -> Lying {
        let size = p.mapped.map.size;
        Lying { big: Strewn::new(size, What::Big), small: Strewn::new(size, What::Small), strewers: [0, 1].map(|_| (Hand::new(Strewing::default(), strewn), None, Vec::new())), quarry: crate::quarry::Quarry::new(p, pool), balls: things::balls(), lists: Vec::with_capacity(MOST), lain: Vec::with_capacity(MOST), lots: Vec::with_capacity(things::MANY), far: [Specked::new(What::Big), Specked::new(What::Small)], shown: Vec::with_capacity(4096), cast: [0, 1].map(|_| (Vec::with_capacity(MOST), Vec::with_capacity(things::MANY))), turf: crate::turfed::Turfed::new(p), meadow: crate::meadowed::Meadowed::new(p, pool) }
    }
    /// Whether its rocks are still being made.
    pub fn waits(&self) -> bool {
        self.quarry.waits()
    }
    /// Whether what a beat brings is still to come: its kinds' pictures, the tiles of those far off.
    pub fn waits_far(&self) -> bool {
        self.quarry.unpainted() || self.far.iter().any(Specked::waits) || self.turf.waits() || self.meadow.waits()
    }
    /// Its rocks, once made, onto the card, with their grain and the tuft.
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        self.quarry.taken(card, scene);
    }

    /// A beat: `eye`, where it is on the chart; `focal`, a metre's pixels a metre away, `high`, how high the eye is over its ground, m, `window`,
    /// the picture's size; `sight`: whether the eye sees a ball of the chart; `all`: every tile near made now, none left for later.
    pub fn beat(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), (p, squares): (&Arc<Placed>, &Squares), (at, chart, eye): (&At, &Chart, [f64; 3]), (focal, high, window): (f64, f64, [f32; 2]), sight: &Sight, (all, phase, later, painted): (bool, f64, f64, bool)) {
        self.taken(card, scene);
        self.turf.beat((card, scene), (p, squares), (chart, eye, high), sight, all);
        self.meadow.beat((card, scene), (p, squares), (chart, eye, high), sight, ((phase, painted), all));
        self.quarry.sprigs.looks(&card.queue, scene, (phase, later), window);
        self.quarry.paint(card, scene, if all { things::MANY } else { 2 });
        // (Those far off: none from higher than any of its kind is drawn.)
        self.shown.clear();
        for (far, most) in self.far.iter_mut().zip(FAR) {
            let reach = if high < most { (most * most - high * high).sqrt() } else { 0.0 };
            far.beat((card, scene), pool, &Asks { place: p, up: at.up, chart, reach, all }, sight, &mut self.shown);
        }
        scene.far_things.show(&self.shown);
        // (No farther than the widest of each may still be its model.)
        let widest = |small: bool| (0..things::MANY).filter(|k| things::room(*k).is_none() == small).map(|k| self.far(k, things::sized(k).iter().sum(), focal)).fold(0.0, f64::max);
        let reach = [REACH[0].min(widest(false)), REACH[1].min(widest(true))];
        // (Over the ground, so much less of it round: none from higher than it reaches.)
        let round = |reach: f64| if high < reach { (reach * reach - high * high).sqrt() } else { 0.0 };
        let reach = reach.map(|r| round(r + 2.0));
        if all {
            for (strewn, reach) in [(&mut self.big, reach[0]), (&mut self.small, reach[1])] {
                if reach > 0.0 {
                    strewn.hold(p, at.up, reach, 99);
                } else {
                    strewn.away();
                }
            }
        } else {
            self.strew(pool, p, at.up, reach);
        }
        let mut lists = std::mem::take(&mut self.lists);
        lists.clear();
        for t in self.big.lying().chain(self.small.lying()).filter(|t| scene.things.has(t.kind)) {
            let ([x, z], lean) = t.on(p, chart);
            let ball = self.balls[t.kind];
            let middle = [x + ball.centre[0] * t.size, t.foot + ball.centre[1] * t.size, z + ball.centre[2] * t.size];
            let off = (0..3).map(|k| (middle[k] - eye[k]) * (middle[k] - eye[k])).sum::<f64>().sqrt();
            // (Out of the view, or behind hills and thick woods: left out.)
            if off > self.far(t.kind, t.size, focal) || !sight.shows(middle, ball.radius * t.size) {
                continue;
            }
            lists.push((t.kind, crate::specked::lain(t, [x, z], lean)));
        }
        lists.sort_unstable_by_key(|l| l.0);
        self.lain.clear();
        self.lots.clear();
        for (kind, l) in lists.iter().copied() {
            match self.lots.last_mut() {
                Some(lot) if lot.kind == kind => lot.count += 1,
                _ => self.lots.push(Lot { kind, first: self.lain.len() as u32, count: 1 }),
            }
            self.lain.push(l);
        }
        self.lists = lists;
        scene.things.lie(&card.device, &card.queue, &self.lain, &self.lots);
    }
    /// The nearest tile of big things and of small ones not there yet asked of the jobs, one of each at a time; those made taken. None asked where
    /// none reaches.
    fn strew(&mut self, pool: &Pool, p: &Arc<Placed>, up: [f64; 3], reach: [f64; 2]) {
        for (k, strewn) in [&mut self.big, &mut self.small].into_iter().enumerate() {
            let (hand, at, back) = &mut self.strewers[k];
            if at.is_some() {
                match hand.take(|r| r.of.as_ref().filter(|o| Arc::ptr_eq(&o.0, p)).map(|o| o.1).map(|t| (t, std::mem::take(&mut r.lying)))) {
                    Hold::Working => continue,
                    Hold::Done(Some((t, lying))) => *back = strewn.put(t, lying),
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
                    r.of = Some((p.clone(), t));
                    if r.lying.capacity() == 0 {
                        r.lying = std::mem::take(back);
                    }
                })
            {
                *at = Some(t);
            }
        }
    }
    /// Its big things near, and its rocks' shapes by form: what whoever walks may meet (`underfoot.rs`).
    pub fn big(&self) -> (impl Iterator<Item = &world::strewn::Lying>, &crate::quarry::Quarry) {
        (self.big.lying(), &self.quarry)
    }
    /// Those that throw a shadow into one of the sun's maps (`far`: the second), listed: what is big within `reach` m of a place of the chart, in the
    /// far one what is wide alone (today's `FAR_WIDE`), in the near one the ferns within 50 m too.
    pub fn cast(&mut self, scene: &Scene, p: &Placed, chart: &Chart, (at, reach): ([f64; 3], f64), far: bool) -> (&[Lain], &[Lot]) {
        let mut lists = std::mem::take(&mut self.lists);
        lists.clear();
        let within = |x: f64, z: f64, reach: f64| (x - at[0]) * (x - at[0]) + (z - at[2]) * (z - at[2]) < reach * reach;
        for t in self.big.lying().filter(|t| scene.things.has(t.kind) && (!far || 2.0 * self.balls[t.kind].radius * t.size > 0.9)) {
            let ([x, z], lean) = t.on(p, chart);
            if within(x, z, reach) {
                lists.push((t.kind, crate::specked::lain(t, [x, z], lean)));
            }
        }
        for t in self.small.lying().filter(|t| !far && things::name(t.kind) == "fern" && scene.things.has(t.kind)) {
            let ([x, z], lean) = t.on(p, chart);
            if within(x, z, reach.min(50.0)) {
                lists.push((t.kind, crate::specked::lain(t, [x, z], lean)));
            }
        }
        lists.sort_unstable_by_key(|l| l.0);
        let (lain, lots) = &mut self.cast[usize::from(far)];
        lain.clear();
        lots.clear();
        for (kind, l) in lists.iter().copied() {
            match lots.last_mut() {
                Some(lot) if lot.kind == kind => lot.count += 1,
                _ => lots.push(Lot { kind, first: lain.len() as u32, count: 1 }),
            }
            lain.push(l);
        }
        self.lists = lists;
        (lain, lots)
    }
    /// How far off a thing so big of its kind is still drawn as its model, m.
    fn far(&self, kind: usize, size: f64, focal: f64) -> f64 {
        // (What is thin is its model farther; what carpets the ground, or stands in closed beds, its picture sooner.)
        let to = match things::name(kind) {
            "tuft" | "white" | "spike" => 10.0,
            "berry" | "lichen" => 48.0,
            "reed" | "cattail" | "papyrus" | "pencils" => 36.0,
            _ => 22.0,
        };
        2.0 * self.balls[kind].radius * size * focal / to
    }
}
