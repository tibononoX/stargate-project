//! The ground a gate would stand on, judged as it is drawn.
use std::sync::Arc;

use base::sums;

use super::ground::Ground;
use super::mapped::{Gate, Mapped};
use super::placed::Placed;
use crate::map::lava::off_fires;
use crate::map::own::OWN;
use crate::map::place::{Finest, Places, placed_environment};
use crate::map::ways::V3;
use crate::patch::trees::tile_at;
use crate::patch::{Globe, turned};
use crate::tiles::TileKey;
use crate::tiles::finest::Underfoot;

const UP: V3 = [0.0, 1.0, 0.0];
/// So many ways round it.
const WAYS: usize = 16;

/// The finest level's land, and its world as if its gate stood where one is tried: the relief every gate has round it, laid on that place's own spurs, gullies and
/// crests.
pub(super) struct Trodden<'a> {
    under: Underfoot<'a>,
    world: Placed,
    ground: Ground,
    around: Vec<TileKey>,
}
impl Trodden<'_> {
    /// Its world, its gate where its seed draws it, its finest squares made meanwhile with it.
    pub fn drawn(mapped: &Arc<Mapped>, places: &Places<'_>) -> Placed {
        let (m, under) = (&**mapped, Underfoot::new(&mapped.plan, &mapped.map, &mapped.planes, mapped.facts.ranges));
        let world = Placed::standing(mapped.clone(), m.stated(places, UP, 0.0));
        let mut t = Trodden { under, world, ground: Ground::new(m.map.size), around: Vec::new() };
        let place = places.draw(m.facts.seed, |d| off_fires(&m.map.fires, d, m.map.radius_km * 1000.0), Some(&mut t));
        let mut world = t.world;
        world.stands(Gate { env: placed_environment(&m.facts.env, &place), place });
        world.first = t.under.into_tiles();
        world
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
    fn drawn_at(&mut self, d: V3, facing: f64) -> Option<f64> {
        let (p, under) = (&mut self.world, &mut self.under);
        if !p.mapped.facts.ranges {
            return None;
        }
        p.globe = Globe::new(&p.mapped.map, turned(d, facing), 0.0, p.mapped.carved());
        p.lattice.reads(tile_at(p.lattice, d).0, &mut self.around);
        for key in &self.around {
            under.tile(*key);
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
