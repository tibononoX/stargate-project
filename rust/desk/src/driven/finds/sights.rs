//! A world's sights sought (`finds`): by the list a ship tells of, each put on its true ground.
use world::map::ways::angle;
use world::tiles::sights::Kind;

use super::cells::{none, told};
use super::{Found, Looks, Sought};
use crate::hud_sights;

/// One of the sights a ship tells of, on its true ground.
pub(super) fn sight(l: &mut Looks, kinds: &[Kind], s: &Sought) -> Result<Found, String> {
    let mut all: Vec<_> = hud_sights::found(l.place).into_iter().filter(|p| kinds.contains(&p.kind)).collect();
    // (The nearest cave is the nearest there is, not of the few told of.)
    if s.nearest && kinds.contains(&Kind::Cave) {
        all.push(hud_sights::sought(l.place, l.from));
    }
    all.sort_by_key(|p| kinds.iter().position(|k| *k == p.kind));
    if s.nearest {
        all.sort_by(|a, b| angle(a.way, l.from).total_cmp(&angle(b.way, l.from)));
    } else if let Some(wide) = s.wide {
        let off = |p: &hud_sights::Place| (p.size * 1000.0 / wide).ln().abs();
        all.sort_by(|a, b| off(a).total_cmp(&off(b)));
    }
    let (mut left, mut many) = (s.nth, 0);
    for p in all {
        let Some(p) = hud_sights::trued(l.reads, l.place, p, l.still) else { continue };
        if !p.there {
            continue;
        }
        (left, many) = (left - 1, many + 1);
        if left > 0 {
            continue;
        }
        let wide = (1000.0 * p.size).clamp(200.0, 80_000.0);
        // (What stands up is seen from its side, what lies from higher over it.)
        let stands = matches!(p.kind, Kind::Peak | Kind::Volcano | Kind::Burning);
        let mut p = p;
        hud_sights::tells(&mut p);
        return Ok(Found {
            at: p.way,
            high: p.high,
            size: 0.0,
            stand: None,
            far: if stands { (0.8 * wide).min(25_000.0) } else { 0.8 * wide },
            up: if stands { 0.12 * wide } else { 0.35 * wide }.clamp(60.0, 12_000.0),
            back: (180.0, 0.0),
            says: format!("{}, {}, {}", p.what, p.fact.as_str(), told(l.place, p.way)),
        });
    }
    Err(none(s, many))
}
