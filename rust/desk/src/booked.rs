//! The address book as the screens show it (`ui::book`): the worlds of the gate's machine (`dialling.rs`), the one one is on first, each known
//! by its world's seed (kept over runs: its star), named as where one is names it, its address in the glyph font's letters, the route to it
//! (`rules::address::route_kind`), and the one whose sequence is lit on the DHD.
use rules::address::{RouteKind, route_kind};
use rules::glyphs::glyph_by_id;

use crate::dialled::Dialled;

/// The book of the gate's machine here.
pub fn book_of(d: &Dialled) -> ui::book::Book {
    let from = d.machine.planet(d.here);
    let entry = |id: u32| {
        let p = d.machine.planet(id)?;
        let seed = d.machine.seed_of(id)?;
        let route = match from.map(|f| route_kind(f, p)) {
            Some(RouteKind::OneWay) => ui::book::Route::OneWay,
            Some(RouteKind::Unreachable) => ui::book::Route::Unreachable,
            _ => ui::book::Route::TwoWay,
        };
        Some(ui::book::Entry { id: seed, name: format!("World {seed}"), address: p.address.clone(), poo: glyph_by_id(p.poo).map_or(' ', |g| g.letter), route })
    };
    let others = (1..=crate::dialling::MOST as u32).filter(|id| *id != d.here).filter_map(entry).collect();
    ui::book::Book { here: entry(d.here).unwrap_or_default(), others, lit: d.lit_planet().and_then(|p| d.machine.seed_of(p)) }
}

/// The planet of the book of this seed (as `book_of` knows each).
pub fn picked(d: &Dialled, seed: u32) -> Option<u32> {
    (1..=crate::dialling::MOST as u32).find(|id| *id != d.here && d.machine.seed_of(*id) == Some(seed))
}
