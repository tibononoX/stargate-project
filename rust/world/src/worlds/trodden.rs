//! The ground a gate would stand on, judged as it is drawn; the way it is turned there, to the best of what lies round it.
use std::collections::HashSet;
use std::sync::Arc;

use base::sums;

use super::ground::Ground;
use super::hollows::{Hollow, hollows};
use super::mapped::{Gate, Mapped};
use super::placed::Placed;
use super::scenes::Put;
use super::view::{Land, Panorama, ROUND, Rays, WIDE, score};
use crate::map::crew::Crew;
use crate::map::lava::off_fires;
use crate::map::own::{FLAT, OWN};
use crate::map::place::{Finest, Placed as Place, Places, placed_environment};
use crate::map::ways::V3;
use crate::other_world::Body;
use crate::patch::trees::tile_at;
use crate::patch::{Globe, turned};
use crate::tiles::{Lists, TileKey};
use crate::tiles::finest::Underfoot;
use crate::tiles::sights::{Sight, sights};

const UP: V3 = [0.0, 1.0, 0.0];
/// So many ways round it.
const WAYS: usize = 16;
/// The level of its map the land far from a gate is read by to turn it: cells of 6.5 km on the Earth, a square of 400 km: few are made.
const FAR_BY: u32 = 2;
/// So many ways out are tried round it, by the land read once as it would lie facing one of them; the best few, so many of them apart, are then read as they would each lie,
/// by so many rays.
const TURNS: usize = 72;
const FEW: usize = 6;
const FEWER: Rays = Rays { over: WIDE, many: 24 };
/// Before a sight chosen already: no more than so many of those ways aside of it, and what is seen from them.
const ASIDE_BY: usize = 6;
const ASIDE: Rays = Rays { over: 160.0, many: 22 };
const BETWEEN: usize = 5;
/// What the sun on what is seen is worth, looking straight away from its equator (`view::PARTS`' measure).
const SUNLIT: f64 = 0.3;
/// A wood is opened far out where that shows as much as this.
const OPENS: f64 = 2.5;

/// The finest level's land, and its world as if its gate stood where one is tried: the relief every gate has round it, laid on that place's own spurs, gullies and
/// crests.
pub(super) struct Trodden<'a> {
    crew: Crew<'a>,
    under: Underfoot<'a>,
    world: Placed,
    ground: Ground,
    around: Vec<TileKey>,
}
/// A gate turned its best way: its place, what it is worth so, the glade before it, m, and which squares of the land its view was read by.
struct Turned {
    place: Place,
    worth: f64,
    glade: f64,
    asked: HashSet<TileKey>,
}
impl<'a> Trodden<'a> {
    /// Its world, its gate where its seed draws it, its finest squares made meanwhile with it.
    /// `turns`: it is turned to the best of what lies round it there (`turned`).
    pub fn drawn(mapped: &'a Arc<Mapped>, places: &Places<'_>, turns: bool, crew: Crew<'a>) -> Placed {
        let (m, under) = (&**mapped, Underfoot::new(&mapped.plan, &mapped.map, &mapped.planes, mapped.facts.ranges));
        let world = Placed::standing(mapped.clone(), m.stated(places, UP, 0.0));
        let mut t = Trodden { crew, under, world, ground: Ground::new(m.map.size), around: Vec::new() };
        let (cold, seed) = (|d: V3| off_fires(&m.map.fires, d, m.map.radius_km * 1000.0), m.facts.seed);
        let turns = turns && m.facts.ranges && m.facts.which.body == Body::Gate;
        let held = if turns { t.held(places, seed, &cold) } else { None };
        let (place, glade) = if let Some(place) = held {
            (place, 0.0)
        } else if turns {
            // (One land for all that is looked at: its squares made once.)
            let mut land = Land::new(m.map.size, Some(FAR_BY), crew);
            let puts = t.chosen(&mut land, places, seed, &cold);
            // (The first of equals; there is one at the least.)
            let all: Vec<Turned> = puts.iter().map(|put| t.turned(&mut land, put)).collect();
            let Some(best) = all.into_iter().reduce(|a, b| if b.worth > a.worth { b } else { a }) else { return t.world };
            // (Its world has them drawn: made once.)
            for (key, tile) in land.into_these(best.asked) {
                t.under.keep(key, &tile);
            }
            (best.place, best.glade)
        } else {
            (places.draw(seed, cold, Some(&mut t)), 0.0)
        };
        let mut world = t.world;
        world.stands(Gate { env: placed_environment(&m.facts.env, &place), place, glade });
        world.first = t.under.into_tiles();
        world
    }
    /// The gate there facing so, its world laid round it.
    pub(super) fn faces(&mut self, up: V3, facing: f64) {
        let p = &mut self.world;
        p.globe = Globe::new(&p.mapped.map, turned(up, facing), 0.0, p.mapped.carved());
        self.ground.moved();
    }
    /// Its world's land, the finest squares made already with it near a gate, by coarser ones past that.
    pub(super) fn finest_near(&self, land: &mut Land<'a>) {
        for (key, tile) in self.under.tiles() {
            land.keep(*key, tile);
        }
        land.coarsely(false);
    }
    /// What stands out on its world.
    pub(super) fn sights(&self) -> Vec<Sight> {
        let (p, m) = (&self.world, &*self.world.mapped);
        let dry = m.map.kit.no_water > 0.5;
        sights(&m.plan, &m.map, &m.planes, &|at| Some(p.high(p.globe.from_map(at))).filter(|h| dry || *h >= 0.0))
    }
    /// The valleys and the drops of the squares of its land these places are in, those that show the most first.
    pub(super) fn hollows(&mut self, land: &mut Land<'a>, ways: &[V3]) -> Vec<Hollow> {
        let radius_km = self.world.mapped.map.radius_km;
        let mut keys: Vec<TileKey> = Vec::with_capacity(ways.len());
        for key in ways.iter().map(|d| self.under.square(*d)) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        let made = land.squares(&self.world, &keys);
        let mut all: Vec<Hollow> = Vec::new();
        for (key, tile) in keys.into_iter().zip(&made) {
            all.extend(hollows(key, tile, radius_km));
            self.under.keep(key, tile);
        }
        all.sort_by(|a, b| b.shows.total_cmp(&a.shows));
        all
    }
    pub(super) fn world(&self) -> &Placed {
        &self.world
    }
    /// Which way a gate that stands there is turned, radians, and how steep its own ground is then, degrees: the way out of it that shows the most (`view`), its ground
    /// level there still; else as it was drawn. The small land round a gate turns with it, so that each way is looked at as it would lie: all of them by the land as
    /// it lies for one, then the best few each by its own. Then how long the glade before it is, m, if a wood stands there: a long one where it shows something, else the least it has.
    fn turned(&mut self, land: &mut Land<'a>, put: &Put) -> Turned {
        let (up, facing, flat, before, [long, least]) = (put.place.up, put.place.facing, put.place.flat, put.before, put.glade);
        self.finest_near(land);
        land.afresh();
        let mut there = self.sights();
        there.extend(put.peak);
        self.faces(up, facing);
        let p = &self.world;
        // (Looking away from its equator, what is seen has the sun on it: more so the farther from it.)
        let worth = |facing: f64, s: f64| put.kind + s + SUNLIT * sums::sin_cos(facing).1 * up[1].abs();
        let step = 2.0 * core::f64::consts::PI / TURNS as f64;
        let Some(round) = Panorama::new(p, land, &there, if before { ASIDE } else { ROUND }) else {
            return Turned { place: put.place.clone(), worth: f64::MIN, glade: 0.0, asked: land.asked() };
        };
        let mut ways: Vec<(usize, f64)> = (0..TURNS)
            .filter(|k| !before || *k <= ASIDE_BY || *k >= TURNS - ASIDE_BY)
            .map(|k| (k, worth(facing - k as f64 * step, score(&round.view(k as f64 * step, long).parts))))
            .collect();
        ways.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut few: Vec<usize> = Vec::with_capacity(FEW);
        for (k, _) in ways {
            let far = |j: &usize| (k + TURNS - j) % TURNS >= BETWEEN && (j + TURNS - k) % TURNS >= BETWEEN;
            if few.len() < FEW && few.iter().all(far) {
                few.push(k);
            }
        }
        // (As its seed drew it, too: none is turned to worse.)
        if !before && !few.contains(&0) {
            few.push(0);
        }
        let mut told: Vec<(f64, f64, f64)> = Vec::with_capacity(few.len());
        for k in few {
            let facing = facing - k as f64 * step;
            self.faces(up, facing);
            land.moved();
            if let Some(ahead) = Panorama::new(&self.world, land, &there, FEWER) {
                let shows = score(&ahead.view(0.0, long).parts);
                let glade = if !ahead.opens(0.0, long) {
                    0.0
                } else if before || shows >= OPENS {
                    long
                } else {
                    least
                };
                told.push((worth(facing, shows), facing, glade));
            }
        }
        told.sort_by(|a, b| b.0.total_cmp(&a.0));
        let asked = land.asked();
        for (worth, way, glade) in &told {
            match self.drawn_at(up, *way) {
                Some(steep) if steep <= FLAT || steep <= flat => return Turned { place: Place { facing: *way, flat: steep, ..put.place.clone() }, worth: *worth, glade: *glade, asked },
                _ => {}
            }
        }
        let own = told.iter().find(|t| t.1 == facing);
        Turned { place: Place { facing, flat, ..put.place.clone() }, worth: own.map_or(f64::MIN, |t| t.0), glade: own.map_or(0.0, |t| t.2), asked }
    }
}
impl Finest for Trodden<'_> {
    fn made(&self) -> usize {
        self.under.made()
    }
    fn has(&self, d: V3) -> bool {
        self.under.has(d)
    }
    fn tilt_at(&mut self, d: V3) -> Option<f64> {
        self.under.tilt_at(d)
    }
    fn leans(&self, d: V3) -> Option<f64> {
        self.under.leans(d)
    }
    fn drawn_at(&mut self, d: V3, facing: f64) -> Option<f64> {
        let (p, under) = (&mut self.world, &mut self.under);
        if !p.mapped.facts.ranges {
            return None;
        }
        p.globe = Globe::new(&p.mapped.map, turned(d, facing), 0.0, p.mapped.carved());
        p.lattice.reads(tile_at(p.lattice, d).0, &mut self.around);
        // (Those not made yet, all at once.)
        let left: Vec<TileKey> = self.around.iter().copied().filter(|k| under.kept(*k).is_none()).collect();
        let made = self.crew.few(left.len(), |k| Some(p.mapped.square(left[k], &mut Lists::default())));
        for (key, tile) in left.into_iter().zip(made) {
            tile.into_iter().for_each(|t| under.take(key, t));
        }
        self.ground.moved();
        // (All its rings are on its own tile's ground: a tile is read some way past its edges.)
        if !self.ground.hold(p, UP, |k| under.kept(k)) {
            return None;
        }
        let (middle, radius) = (self.ground.bed(p, UP), p.globe.radius);
        let all = OWN.iter().flat_map(|r| (0..WAYS).map(move |k| (*r, k)));
        let most = all.fold(0.0f64, |most, (r, k)| {
            let (s, c) = sums::sin_cos((k as f64 / WAYS as f64) * 2.0 * core::f64::consts::PI);
            most.max((self.ground.bed(p, [c * r / radius, 1.0, s * r / radius]) - middle).abs() / r)
        });
        Some(sums::atan(most).to_degrees())
    }
}
