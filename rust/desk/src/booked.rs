//! The address book as the screens show it (`ui::book`): the worlds of the gate's machine (`dialling.rs`), the one one is on first, each known
//! by its world's seed (kept over runs: its star), by its name, its address in the glyph font's letters, the route to it
//! (`rules::address::route_kind`), whether its gate is gone and what the game says of it, and the one gone to, its sequence lit on the DHD.
use rules::address::{DialMode, PlanetInfo, RouteKind, route_kind};
use rules::glyphs::glyph_by_id;

use crate::dialled::Dialled;

/// The book of the gate's machine here. `tried`: with the gates to test on (the developer's panel).
pub fn book_of(d: &Dialled, tried: bool) -> ui::book::Book {
    let from = d.machine.planet(d.here);
    let entry = |id: u32| {
        let w = d.machine.world(id).filter(|w| id == d.here || tried || w.tried.is_none())?;
        let apart = w.tried.map(|t| if t.is_biome() { ui::book::Apart::Biomes } else { ui::book::Apart::Grounds });
        let p = PlanetInfo { id, address: w.address.clone(), poo: w.poo, dial_mode: DialMode::Dhd, has_iris: false, hidden: false, leads_nowhere: false };
        let route = match from.map(|f| route_kind(f, &p)) {
            Some(RouteKind::OneWay) => ui::book::Route::OneWay,
            Some(RouteKind::Unreachable) => ui::book::Route::Unreachable,
            _ => ui::book::Route::TwoWay,
        };
        let poo = glyph_by_id(w.poo).map_or(' ', |g| g.letter);
        Some(ui::book::Entry { id: w.seed, name: w.name.clone(), address: w.address.clone(), poo, route, gone: w.gone.map(String::from), about: w.about.map(String::from), apart })
    };
    let others = (1..=d.machine.count()).filter(|id| *id != d.here).filter_map(entry).collect();
    ui::book::Book { here: entry(d.here).unwrap_or_default(), others, lit: d.goes().and_then(|p| d.machine.seed_of(p)) }
}

/// The planet of the book of this seed (as `book_of` knows each).
pub fn picked(d: &Dialled, seed: u32) -> Option<u32> {
    (1..=d.machine.count()).find(|id| *id != d.here && d.machine.seed_of(*id) == Some(seed))
}
