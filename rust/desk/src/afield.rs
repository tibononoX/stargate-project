//! A world's trees far off, by the tile: each tile within the trees' reach of the eye made on the jobs' threads (its trees as they stand on the chart),
//! kept on the card, and drawn while it is in view: as dots, and, where it is near enough, by its trees' pictures. A beat lists no tree: only tiles.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use draw::trees::Stood;
use world::moment::Chart;
use world::patch::trees::Tile;
use world::woods::{Standing, Woods};
use world::worlds::Placed;

use crate::card::Card;

/// So many tiles asked of the jobs at a time; so many kept on the card at the most, before those out of reach are let go.
const AT_ONCE: usize = 12;
const KEPT: usize = 1600;

/// Which of the pool stand somewhere: a bit each.
type Kinds = [u64; 4];
/// Where a tile is made, by a hand of the jobs': what it is asked (the world, the chart, which kind each kind is drawn as, the tile), the woods it
/// makes it with, its own; then the tile's trees on the chart, and the ball they all stand in there. Kept from tile to tile: asking takes no memory.
#[derive(Default)]
struct Room {
    of: Option<(Arc<Placed>, Chart, Arc<[usize]>, Tile)>,
    woods: Option<Woods>,
    stood: Vec<Stood>,
    middle: [f64; 3],
    radius: f64,
    kinds: Kinds,
}
struct There {
    tile: Tile,
    middle: [f64; 3],
    radius: f64,
    kinds: Kinds,
}
pub struct Afield {
    /// The chart its tiles' trees are laid on: another, and all are made again.
    chart: Option<Chart>,
    /// The hands that make tiles, and the tile each is at.
    hands: Vec<(Hand<Room>, Option<Tile>)>,
    there: Vec<There>,
    round: Vec<Tile>,
    shown: Vec<u64>,
    /// Those of them near enough for their trees' pictures.
    near: Vec<u64>,
}
impl Default for Afield {
    fn default() -> Afield {
        let hands = (0..AT_ONCE * 6).map(|_| (Hand::new(Room::default(), tiled), None)).collect();
        Afield { chart: None, hands, there: Vec::with_capacity(KEPT + AT_ONCE * 6), round: Vec::with_capacity(2 * KEPT), shown: Vec::with_capacity(2 * KEPT), near: Vec::with_capacity(2 * KEPT) }
    }
}

/// What a beat is told: the world; where the eye is over it (`up`) and on the chart (`eye`); how far trees are drawn, and how far by their pictures, m;
/// which kind each kind's trees are drawn as; `all`: all of them waited for, more asked at once.
pub struct Asks<'a> {
    pub place: &'a Arc<Placed>,
    pub up: [f64; 3],
    pub chart: &'a Chart,
    pub eye: [f64; 3],
    pub reach: f64,
    pub pictured: f64,
    pub own: &'a Arc<[usize]>,
    pub all: bool,
}
fn key(t: Tile) -> u64 {
    (t.face as u64) << 48 | u64::from(t.i.cast_unsigned()) << 24 | u64::from(t.j.cast_unsigned())
}
/// A tree as the card is told it: its foot on the chart and its size; its turn, its light, its chance, how thick its wood is round it; its ground's way
/// up, then its half of the planet and its wood's cover (the first bit, then three); which of the pool it is drawn as.
pub fn stood(t: &Standing, [x, z]: [f64; 2], lean: [f64; 2], which: usize) -> Stood {
    let l = (lean[0] * lean[0] + 1.0 + lean[1] * lean[1]).sqrt();
    Stood {
        place: [x as f32, t.foot as f32, z as f32, t.size as f32],
        how: [t.turn as f32, t.light as f32, t.chance as f32, t.thick as f32],
        how2: [(-lean[0] / l) as f32, (1.0 / l) as f32, (-lean[1] / l) as f32, f32::from(u8::from(t.south)) + 2.0 * f32::from(t.grove)],
        which: which as u32,
    }
}

fn tiled(room: &mut Room, _: &Wanted<'_>) {
    let Some((p, chart, own, t)) = &room.of else { return };
    let woods = room.woods.get_or_insert_with(|| Woods::new(p.mapped.map.size));
    let trees = woods.tile(p, *t);
    room.stood.clear();
    for s in &trees {
        let Some(which) = own.get(s.tree / 7).copied().filter(|o| *o != usize::MAX).map(|o| o * 7 + s.tree % 7) else { continue };
        let (at, lean) = s.on(p, chart);
        room.stood.push(stood(s, at, lean, which));
    }
    // (The ball they stand in: round their middle, and as high again as a tall tree.)
    let (stood, n) = (&room.stood, room.stood.len().max(1) as f64);
    let middle: [f64; 3] = core::array::from_fn(|k| stood.iter().map(|s| f64::from(s.place[k])).sum::<f64>() / n);
    room.radius = stood.iter().map(|s| (0..3).map(|k| (f64::from(s.place[k]) - middle[k]).powi(2)).sum::<f64>().sqrt()).fold(0.0, f64::max) + 60.0;
    room.middle = middle;
    room.kinds = [0; 4];
    for s in stood {
        room.kinds[(s.which as usize / 64).min(3)] |= 1 << (s.which % 64);
    }
}

impl Afield {
    /// A beat: the tiles within reach of the eye's place asked for, the nearest first; those made since, onto the card; those in view (`in_view`: a
    /// ball of the chart) shown. Those within `pictured` m of the eye are drawn by their trees' pictures too: `nearest`, how near the nearest tile
    /// that has each of the pool is.
    pub fn beat(&mut self, (card, scene): (&Card, &mut Scene), pool: &Pool, asks: &Asks<'_>, in_view: impl Fn([f64; 3], f64) -> bool, nearest: &mut Vec<f64>) {
        let Asks { place: p, up, chart, eye, reach, pictured, own, all } = *asks;
        if self.chart != Some(*chart) {
            self.chart = Some(*chart);
            // (Another chart may be another world's: what is being made is let go, and the hands' woods with it.)
            for h in &mut self.hands {
                h.0.stop();
                h.1 = None;
            }
            for t in self.there.drain(..) {
                scene.trees.tile_gone(key(t.tile));
            }
        }
        for (hand, at) in &mut self.hands {
            let Some(tile) = *at else {
                // (One let go while at work: its answer thrown away once it is there.)
                hand.take(|_| ());
                continue;
            };
            match hand.take(|r| {
                // (Made for another chart, or another world: not this one's.)
                let ours = r.of.as_ref().is_some_and(|o| Arc::ptr_eq(&o.0, p) && o.1 == *chart && o.3 == tile);
                if ours {
                    scene.trees.tile_put(&card.device, key(tile), &r.stood);
                }
                ours.then_some((r.middle, r.radius, r.kinds))
            }) {
                At::Working => {}
                At::Done(Some((middle, radius, kinds))) => {
                    *at = None;
                    self.there.push(There { tile, middle, radius, kinds });
                }
                At::Done(None) | At::Free | At::Failed => *at = None,
            }
        }
        Woods::round(p, up, reach, &mut self.round);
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
                // (Another world's woods are not this one's.)
                if r.of.as_ref().is_some_and(|o| !Arc::ptr_eq(&o.0, p)) {
                    r.woods = None;
                }
                r.of = Some((p.clone(), *chart, own.clone(), t));
            }) {
                *at = Some(t);
                busy += 1;
            }
        }
        while self.there.len() > KEPT {
            let Some(old) = self.there.iter().position(|h| !self.round.contains(&h.tile)) else { break };
            scene.trees.tile_gone(key(self.there.swap_remove(old).tile));
        }
        self.shown.clear();
        self.near.clear();
        nearest.clear();
        for h in self.there.iter().filter(|h| self.round.contains(&h.tile) && in_view(h.middle, h.radius)) {
            self.shown.push(key(h.tile));
            let off = ((0..3).map(|k| (h.middle[k] - eye[k]).powi(2)).sum::<f64>().sqrt() - h.radius).max(0.0);
            if off > pictured {
                continue;
            }
            self.near.push(key(h.tile));
            for which in (0..256).filter(|w| h.kinds[w / 64] >> (w % 64) & 1 == 1) {
                if nearest.len() <= which {
                    nearest.resize(which + 1, f64::INFINITY);
                }
                nearest[which] = nearest[which].min(off);
            }
        }
        scene.trees.tiles_show(&self.shown, &self.near);
    }
    /// The tiles whose trees may stand within `reach` of a place on the chart, each way.
    pub fn within(&self, at: [f64; 3], reach: f64, into: &mut Vec<u64>) {
        into.clear();
        into.extend(self.there.iter().filter(|h| (0..3).step_by(2).all(|k| (h.middle[k] - at[k]).abs() < reach + h.radius)).map(|h| key(h.tile)));
    }
    /// How many are there: a number that changes as they come.
    pub fn there(&self) -> usize {
        self.there.len()
    }
    /// Whether some of the tiles within reach are still to come.
    pub fn waits(&self) -> bool {
        self.hands.iter().any(|h| h.1.is_some()) || self.round.iter().any(|t| !self.there.iter().any(|h| h.tile == *t))
    }
}
