//! The address book as the screens show it (`ui::book`): the worlds of the gate's machine (`dialling.rs`), the one one is on first, each named
//! as where one is names it, its address in the glyph font's letters, and the one whose sequence is lit on the DHD.
use rules::glyphs::glyph_by_id;

use crate::dialled::Dialled;

/// The book of the gate's machine here.
pub fn book_of(d: &Dialled) -> ui::book::Book {
    let entry = |id: u32| {
        let p = d.machine.planet(id)?;
        let name = d.machine.seed_of(id).map_or_else(|| format!("Planet {id}"), |s| format!("World {s}"));
        Some((id, ui::book::Entry { name, address: p.address.clone(), poo: glyph_by_id(p.poo).map_or(' ', |g| g.letter) }))
    };
    let here = entry(d.here).map(|(_, e)| e).unwrap_or_default();
    let others: Vec<(u32, ui::book::Entry)> = (1..=crate::dialling::MOST as u32).filter(|id| *id != d.here).filter_map(entry).collect();
    let lit = others.iter().position(|(id, _)| Some(*id) == d.lit_planet());
    ui::book::Book { here, others: others.into_iter().map(|(_, e)| e).collect(), lit }
}

/// The planet of the book's `i`th other address (as `book_of` lists them).
pub fn picked(d: &Dialled, i: usize) -> Option<u32> {
    (1..=crate::dialling::MOST as u32).filter(|id| *id != d.here && d.machine.planet(*id).is_some()).nth(i)
}
