//! A world's things far off, by the tile: each tile within their reach of the eye made on the jobs' threads (its things as they lie on the chart),
//! kept on the card, and drawn by their pictures while it is in view: today's kinds by today's program, the world's own (`draw::sown::AT` and on) and
//! its stones by theirs. The big ones and the small ones each have their tiles and their reach. A beat lists no thing: only tiles.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use draw::specks::Far;
use draw::strewn::Lain;
use world::moment::{Chart, moved_by};
use world::patch::trees::{Tile, What};
use world::strewn::{Lying, Strewn};
use world::worlds::Placed;

use crate::card::Card;
use crate::sight::Sight;

/// So many tiles asked of the jobs at a time; so many kept on the card at the most, before those out of reach are let go.
const AT_ONCE: usize = 6;
const KEPT: usize = 600;

/// A thing as the card is told it: its foot on the chart and its size; its turn, how light it is, its ground's slope along x and z; its kind, its
/// cover with its half of the planet and how snow lies there, its year's mean warmth and half its swing.
pub fn lain(t: &Lying, [x, z]: [f64; 2], lean: [f64; 2]) -> Lain {
    let place = (u32::from(t.cover) | u32::from(t.south) << 5 | u32::from(t.snow) << 6) as f32;
    Lain {
        place: [x as f32, t.foot as f32, z as f32, t.size as f32],
        how: [t.turn as f32, t.light as f32, lean[0] as f32, lean[1] as f32],
        own: [t.kind as f32, place, t.warm[0] as f32, t.warm[1] as f32],
    }
}

/// Where a tile is made, by a hand of the jobs': what it is asked (the world, the chart, how far its like are drawn, the tile), the lists it makes
/// it with, its own; then the tile's things on the chart, today's kinds, the world's own and its stones, and the ball they all lie in there. Kept from tile to
/// tile: asking takes no memory.
#[derive(Default)]
struct Room {
    of: Option<(Arc<Placed>, Chart, f32, Tile)>,
    strewn: Option<Strewn>,
    lying: Vec<Lying>,
    far: Vec<Far>,
    sown: Vec<Far>,
    stones: Vec<Far>,
    middle: [f64; 3],
    radius: f64,
    /// How high the highest of them reaches at the most, m over the gate's ground.
    top: f64,
}
struct There {
    /// The chart its things were laid on, and its move from it onto the chart now (`Chart::moved`; afield.rs): its middle is on the first.
    laid: Chart,
    moved: [f64; 4],
    tile: Tile,
    middle: [f64; 3],
    radius: f64,
    /// How high the highest of them reaches at the most, m over the gate's ground.
    top: f64,
}
/// The tiles of the big things, or of the small ones.
pub struct Specked {
    what: What,
    /// The world and the chart its tiles are on now: another world, and all are made again; another chart, and all are moved onto it.
    world: Option<Arc<Placed>>,
    chart: Option<Chart>,
    /// The hands that make tiles, and the tile each is at.
    hands: Vec<(Hand<Room>, Option<Tile>)>,
    there: Vec<There>,
    round: Vec<Tile>,
}
/// What a beat is told: the world; where the eye is over it (`up`); the chart; how far these things are drawn, m (none: nothing is); `all`: all of
/// them waited for, more asked at once.
pub struct Asks<'a> {
    pub place: &'a Arc<Placed>,
    pub up: [f64; 3],
    pub chart: &'a Chart,
    pub reach: f64,
    pub all: bool,
}
fn key(t: Tile) -> u64 {
    u64::from(t.what == What::Small) << 60 | (t.face as u64) << 48 | u64::from(t.i.cast_unsigned()) << 24 | u64::from(t.j.cast_unsigned())
}

/// A thing far off into its list: its world's own stones' (drawn by `stoneFar`: `things::stone_of`), its other own kinds' (by `sownFar`:
/// `draw::sown::ours`), or today's kinds' (by `specks`).
fn sorted(far: Far, (today, sown, stones): (&mut Vec<Far>, &mut Vec<Far>, &mut Vec<Far>)) {
    let kind = far.lain.own[0] as usize;
    if forms::things::stone_of(kind).is_some() {
        stones.push(far);
    } else if draw::sown::ours(kind) {
        sown.push(far);
    } else {
        today.push(far);
    }
}

fn tiled(room: &mut Room, _: &Wanted<'_>) {
    let Some((p, chart, reach, t)) = &room.of else { return };
    let strewn = room.strewn.get_or_insert_with(|| Strewn::new(p.mapped.map.size, t.what));
    let mut lying = std::mem::take(&mut room.lying);
    strewn.tile_into(p, *t, &mut lying);
    room.far.clear();
    room.sown.clear();
    room.stones.clear();
    for l in &lying {
        let (at, lean) = l.on(p, chart);
        sorted(Far { lain: lain(l, at, lean), more: [l.chance as f32, l.wooded as f32, *reach, 0.0] }, (&mut room.far, &mut room.sown, &mut room.stones));
    }
    room.lying = lying;
    // (The ball they lie in: round their middle, and as high again as the biggest.)
    let all = || room.far.iter().chain(&room.sown).chain(&room.stones);
    let n = (room.far.len() + room.sown.len() + room.stones.len()).max(1) as f64;
    let middle: [f64; 3] = core::array::from_fn(|k| all().map(|s| f64::from(s.lain.place[k])).sum::<f64>() / n);
    room.radius = all().map(|s| (0..3).map(|k| (f64::from(s.lain.place[k]) - middle[k]).powi(2)).sum::<f64>().sqrt()).fold(0.0, f64::max) + 8.0;
    room.top = all().map(|s| f64::from(s.lain.place[1])).fold(f64::NEG_INFINITY, f64::max) + 8.0;
    room.middle = middle;
}

impl Specked {
    pub fn new(what: What) -> Specked {
        let hands = (0..AT_ONCE * 4).map(|_| (Hand::new(Room::default(), tiled as fn(&mut Room, &Wanted<'_>)), None)).collect();
        Specked { what, world: None, chart: None, hands, there: Vec::with_capacity(KEPT + AT_ONCE * 4), round: Vec::with_capacity(2 * KEPT) }
    }
    /// Its tiles let go at its next beat, to be made again.
    pub fn away(&mut self) {
        self.world = None;
    }
    /// A beat: the tiles within reach of the eye's place asked for, the nearest first; those made since, onto the card; those the eye sees (`sight`:
    /// in the view, not behind hills nor thick woods) added to those shown.
    pub fn beat(&mut self, (card, scene): (&Card, &mut Scene), pool: &Pool, asks: &Asks<'_>, sight: &Sight, shown: &mut Vec<u64>) {
        let Asks { place: p, up, chart, reach, all } = *asks;
        if self.world.as_ref().is_none_or(|w| !Arc::ptr_eq(w, p)) {
            self.world = Some(p.clone());
            // (Another world: what is being made is let go, and the hands' lists with it.)
            for h in &mut self.hands {
                h.0.stop();
                h.1 = None;
            }
            for t in self.there.drain(..) {
                scene.far_things.gone(key(t.tile));
                scene.sown_far.gone(key(t.tile));
                scene.stone_far.gone(key(t.tile));
            }
        }
        if self.chart != Some(*chart) {
            self.chart = Some(*chart);
            for t in &mut self.there {
                t.moved = chart.moved(&t.laid, [t.middle[0], t.middle[2]], p.globe.radius);
                scene.far_things.moved(&card.queue, key(t.tile), t.moved.map(|m| m as f32));
                scene.sown_far.moved(&card.queue, key(t.tile), t.moved.map(|m| m as f32));
                scene.stone_far.moved(&card.queue, key(t.tile), t.moved.map(|m| m as f32));
            }
        }
        for (hand, at) in &mut self.hands {
            let Some(tile) = *at else {
                // (One let go while at work: its answer thrown away once it is there.)
                hand.take(|_| ());
                continue;
            };
            match hand.take(|r| {
                // (Made for another world: not this one's. Laid on another chart, it is moved onto this one.)
                let of = r.of.as_ref().filter(|o| Arc::ptr_eq(&o.0, p) && o.3 == tile)?;
                let moved = chart.moved(&of.1, [r.middle[0], r.middle[2]], p.globe.radius);
                scene.far_things.put(&card.device, key(tile), &r.far, moved.map(|m| m as f32));
                scene.sown_far.put(&card.device, key(tile), &r.sown, moved.map(|m| m as f32));
                scene.stone_far.put(&card.device, key(tile), &r.stones, moved.map(|m| m as f32));
                Some((of.1, moved, r.middle, r.radius, r.top))
            }) {
                At::Working => {}
                At::Done(Some((laid, moved, middle, radius, top))) => {
                    *at = None;
                    self.there.push(There { laid, moved, tile, middle, radius, top });
                }
                At::Done(None) | At::Free | At::Failed => *at = None,
            }
        }
        self.round.clear();
        if reach > 0.0 {
            Strewn::round(p, up, reach, self.what, &mut self.round);
        }
        let most = if all { self.hands.len() } else { AT_ONCE };
        let mut busy = self.hands.iter().filter(|h| h.1.is_some()).count();
        for t in self.round.iter().copied() {
            if busy >= most {
                break;
            }
            if self.there.iter().any(|h| h.tile == t) || self.hands.iter().any(|h| h.1 == Some(t)) {
                continue;
            }
            let Some((hand, at)) = self.hands.iter_mut().find(|h| h.1.is_none()) else { break };
            if hand.ask(pool, Need::Ahead, |r| {
                // (Another world's lists are not this one's.)
                if r.of.as_ref().is_some_and(|o| !Arc::ptr_eq(&o.0, p)) {
                    r.strewn = None;
                }
                r.of = Some((p.clone(), *chart, reach as f32, t));
            }) {
                *at = Some(t);
                busy += 1;
            }
        }
        while self.there.len() > KEPT {
            let Some(old) = self.there.iter().position(|h| !self.round.contains(&h.tile)) else { break };
            let gone = key(self.there.swap_remove(old).tile);
            scene.far_things.gone(gone);
            scene.sown_far.gone(gone);
            scene.stone_far.gone(gone);
        }
        let now = |h: &There| {
            let [x, z] = moved_by(&h.moved, [h.middle[0], h.middle[2]]);
            [x, h.middle[1], z]
        };
        shown.extend(self.there.iter().filter(|h| self.round.contains(&h.tile) && sight.shows_under(now(h), h.radius, h.top)).map(|h| key(h.tile)));
    }
    /// Whether some of the tiles within reach are still to come.
    pub fn waits(&self) -> bool {
        self.hands.iter().any(|h| h.1.is_some()) || self.round.iter().any(|t| !self.there.iter().any(|h| h.tile == *t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world's own kinds, as its rules write them (its low cacti, its mushrooms, its small plants, what is left on its ground), are drawn far off by their program, its stones by
    /// theirs, never by today's (whose tables stop at kind 42).
    #[test]
    fn a_world_s_own_kinds_are_drawn_far_by_theirs() {
        assert_eq!((world::numbers::trees::LOW_AT, forms::things::MANY), (draw::sown::AT, draw::sown::AT));
        assert!(world::numbers::fungi::KINDS.iter().all(|k| draw::sown::ours(*k)) && (0..draw::sown::AT).filter(|k| draw::sown::ours(*k)).eq(draw::sown::TAKEN));
        assert!(world::numbers::bushes::KINDS.iter().chain(&world::numbers::herbs::KINDS).all(|k| draw::sown::ours(*k)));
        let (mut today, mut sown, mut stones) = (Vec::new(), Vec::new(), Vec::new());
        for kind in [0, 1, 12, 17, 32, 42, 43, 44, 46, 50, 55, 63] {
            let mut far = Far::default();
            far.lain.own[0] = kind as f32;
            sorted(far, (&mut today, &mut sown, &mut stones));
        }
        let kinds = |l: &[Far]| l.iter().map(|f| f.lain.own[0] as usize).collect::<Vec<_>>();
        assert_eq!((kinds(&today), kinds(&sown), kinds(&stones)), (Vec::new(), vec![0, 17, 32, 42, 43, 44, 46, 63], vec![1, 12, 50, 55]));
    }
}
