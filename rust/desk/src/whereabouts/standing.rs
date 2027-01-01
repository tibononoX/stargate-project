//! What stands on the worlds, as the star map is told it (docs/rust-plan/31-the-maps/03-one-zoom.md): every ship there is, where it is, here or left on another world; the sights of the world one
//! is on, those a ship's glass tells (`hud_places.rs`: one list, found once a world). Gathered only while a map is open.
use std::sync::Arc;

use sim::craft::ShipId;
use world::other_world::{Which, lat_lon_on_planet};
use world::tiles::sights::Kind;

use crate::fleet::is_parked;
use crate::flown::Flown;
use crate::hud_sights::Place;
use crate::piloting::Piloting;
use crate::placed::{body_of, lat_lon};

/// A sight is told on the ground's map from so near, m.
const NEAR: f64 = 60_000.0;

/// What one is called: its craft, and where it is from where that is not the system it is in.
fn called(id: ShipId, seed: u32) -> String {
    let name = id.craft.spec().name;
    let name = name.strip_prefix("the ").unwrap_or(name);
    let mut out: String = name.chars().take(1).flat_map(char::to_uppercase).chain(name.chars().skip(1)).collect();
    if id.home != seed {
        out += &format!(" from {}", rules::names::gate_world(id.home));
    }
    out
}
fn ship(which: Which, id: ShipId, at: Option<[f64; 2]>, [stands, moved]: [bool; 2]) -> ui::map::stands::Ship {
    ui::map::stands::Ship { id, name: called(id, which.seed), seed: which.seed, body: body_of(which), at, stands, moved }
}
/// Those on the world one is on: not the one he sits in, which is where he is, nor one in space.
fn here(f: &Flown) -> impl Iterator<Item = &Piloting> {
    f.vessels().map(|v| v.0).skip(usize::from(f.seated && f.ship.is_some())).filter(|p| p.flying.aloft.is_none())
}
fn ships_here(f: &Flown) -> Vec<ui::map::stands::Ship> {
    let place = f.over.place();
    let which = place.mapped.facts.which;
    let r = f.over.radius();
    let one = |p: &Piloting| {
        let at = p.flying.ship.at;
        ship(which, p.id, Some(lat_lon(place, p.chart.way([at[0], at[2]], r))), [p.flying.ship.touching, !is_parked(which, p.id, &p.chart, at)])
    };
    here(f).map(one).collect()
}
/// Those left on other worlds: where on them, for those whose ground the card keeps.
fn ships_away<'a>(f: &'a Flown, kept: &'a [ui::Kept]) -> impl Iterator<Item = ui::map::stands::Ship> + 'a {
    f.fleet.away().map(move |(which, l)| {
        let of = kept.iter().find(|k| crate::afar::which_of(k.want) == Some(*which));
        let at = of.map(|k| lat_lon_on_planet(k.lies.1, k.on_map(l.up)).map(f64::to_degrees));
        ship(*which, l.id, at, [l.stands, !is_parked(*which, l.id, &l.chart, l.at)])
    })
}

/// The sights of the world one is on that are told of, in the order of the ship's own list.
fn told(f: &Flown) -> impl Iterator<Item = &Place> {
    f.hud.modes.places.list.iter().filter(|p| p.there)
}
/// Them as the map has them, made again only as the list changes.
#[derive(Default)]
pub struct Sights {
    of: Option<(Which, u32)>,
    list: Arc<Vec<ui::map::sights::Sight>>,
}
impl Sights {
    /// All that stands on the worlds, for the map: those left on other worlds after those here.
    pub fn stands(&mut self, f: &Flown, kept: &[ui::Kept]) -> ui::Stands {
        let mut ships = ships_here(f);
        ships.extend(ships_away(f, kept));
        ui::Stands { ships, sights: self.told(f) }
    }
    fn told(&mut self, f: &Flown) -> Arc<Vec<ui::map::sights::Sight>> {
        let place = f.over.place();
        let now = Some((place.mapped.facts.which, f.hud.modes.places.told));
        if self.of != now {
            let one = |p: &Place| ui::map::sights::Sight { kind: kind(p.kind), what: p.what, fact: p.fact.as_str().into(), at: lat_lon(place, p.way) };
            (self.of, self.list) = (now, Arc::new(told(f).map(one).collect()));
        }
        self.list.clone()
    }
}
pub(crate) fn kind(k: Kind) -> ui::map::sights::Kind {
    use ui::map::sights::Kind as To;
    match k {
        Kind::Burning => To::Burning,
        Kind::Volcano => To::Volcano,
        Kind::Caldera => To::Caldera,
        Kind::Crater => To::Crater,
        Kind::Basin => To::Basin,
        Kind::Canyon => To::Canyon,
        Kind::Peak => To::Peak,
        Kind::Glacier => To::Glacier,
        Kind::Delta => To::Delta,
        Kind::Fjord => To::Fjord,
        Kind::Lake => To::Lake,
        Kind::SaltLake => To::SaltLake,
        Kind::FrozenLake => To::FrozenLake,
        Kind::SaltFlat => To::SaltFlat,
        Kind::Springs => To::Springs,
        Kind::Cave => To::Cave,
    }
}

/// Where the ships and the sights near are on the window of the ground's map, by their places in what the map is told of them (`on`: a place of the chart on the window; `bright`: the same, one
/// far off still told, the way it lies).
pub type On = Vec<(usize, [f32; 2])>;
pub(super) fn seen(f: &Flown, bright: impl Fn([f64; 3]) -> Option<[f32; 2]>, on: impl Fn([f64; 3]) -> Option<[f32; 2]>) -> (On, On) {
    let (chart, r) = (&f.over.under.chart, f.over.radius());
    let ships = here(f).enumerate().filter_map(|(k, p)| {
        let at = p.flying.ship.at;
        let [x, z] = chart.flat(p.chart.way([at[0], at[2]], r), r);
        Some((k, bright([x, at[1], z])?))
    });
    let sights = told(f).enumerate().filter_map(|(k, p)| {
        let near = base::sums::length([0, 1, 2].map(|c| p.way[c] - f.at.up[c])) * r < NEAR;
        let [x, z] = chart.flat(p.way, r);
        Some((k, on([x, p.high, z]).filter(|_| near)?))
    });
    (ships.collect(), sights.collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    use sim::craft::Craft;

    #[test]
    fn a_ship_is_called_by_its_craft_and_where_it_is_from() {
        assert_eq!([called(ShipId::own(3000, Craft::Jumper), 3000), called(ShipId::own(3000, Craft::Teltak), 3000)], ["Jumper", "Tel'tak"]);
        assert_eq!(called(ShipId::own(42, Craft::Jumper), 3000), format!("Jumper from {}", rules::names::gate_world(42)));
    }
}
