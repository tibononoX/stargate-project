//! What one does and what the world waits for, in few words, in every build: for the developer's panel and for who drives the game (`driven::round`): what the use key would do now, the gate,
//! what is not in yet round the eye.
use sim::aboard::{REACH, ShipPart};
use sim::craft::Craft;
use sim::dhd_use::{Spot, What, dhd_hint, idle};
use sim::seated::flies_from;

use crate::commands::dial;
use crate::commands::named::{seat, whose};
use crate::flown::Flown;

/// How far off what F does not reach is still told, m.
const SEEN: f64 = 12.0;

/// The gate, where one's gate stands.
pub fn gate(f: &Flown) -> Option<String> {
    let d = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).filter(|_| f.over.under.chart.at_gate)?;
    let phase = d.machine.gate(d.here).map_or("idle".into(), |g| {
        let lit = if g.dialed.is_empty() && g.chevrons == 0 { String::new() } else { format!(", {} symbols, {} chevrons lit", g.dialed.len(), g.chevrons) };
        format!("{:?}{lit}", g.phase).to_lowercase()
    });
    Some(phase + &d.leads().map_or(String::new(), |l| format!(", to {}{}", dial::name(&d.machine, l.planet), if l.ready { ", ready to go through" } else { "" })))
}

/// The use key by its name, what it would do now, on foot, and how far off that is, m. None: not on foot.
pub fn use_key(f: &Flown) -> Option<(String, String, Option<f64>)> {
    if !f.walks || f.seated || f.trip.going() || f.boarding.as_ref().is_some_and(|b| b.sitting.is_some()) {
        return None;
    }
    let (does, off) = match looked(f) {
        Some((part, off)) if off <= REACH => (acts(f, part), Some(off)),
        looked => match (dhd(f), looked) {
            (Some(does), _) => (does, None),
            (_, Some((part, off))) => (format!("nothing: {} is too far, {REACH:.0} m at the most", named(f.craft(), part)), Some(off)),
            _ => ("nothing in reach".into(), None),
        },
    };
    Some((ui::controls::key_name(&f.controls.own[0], &Default::default()), does, off))
}
/// What of the ship at hand is in the middle of the view, and how far off, m.
pub fn looked(f: &Flown) -> Option<(ShipPart, f64)> {
    f.boarding.as_ref()?.looked(f.looks_in()?, SEEN).map(|m| (m.what, m.off))
}
pub fn named(craft: Craft, part: ShipPart) -> String {
    let door = |k: usize| whose(craft) + craft.rooms().map_or(["ramp", "door"][k], |r| r.doors[k].name);
    match part {
        ShipPart::Ramp => door(0),
        ShipPart::Door => door(1),
        ShipPart::Place(k) => seat(craft, k),
        ShipPart::Hood | ShipPart::Starter => whose(craft) + craft.rooms().and_then(|r| r.start).map_or("hood", |s| if part == ShipPart::Hood { s.hood.name } else { s.name }),
    }
}
/// What the key does to a part of the ship at hand within reach.
fn acts(f: &Flown, part: ShipPart) -> String {
    match part {
        ShipPart::Place(k) => format!("sit in {}{}", seat(f.craft(), k), not_flown(f.craft(), k)),
        part => f.boarding.as_ref().map_or("", |b| b.says(part)).to_lowercase(),
    }
}
/// What it does at the DHD, one within its reach.
fn dhd(f: &Flown) -> Option<String> {
    let aimed = f.dhd_aimed()?;
    let g = f.gated.as_ref()?;
    let dhd = g.dhd.as_ref()?;
    let free = g.dialled.as_ref().is_none_or(|d| idle(d.machine.gate(d.here).as_ref()));
    Some(match dhd_hint(!f.walking.behind(), free, aimed).what {
        What::UseDhd => "use the DHD".into(),
        What::AddressBook => "open the address book".into(),
        What::RedButton => "press the DHD's dome".into(),
        What::Symbol => match aimed {
            Some(Spot::Key(k)) => format!("press the DHD's {}", dhd.keys.get(k).map_or("key".into(), |k| k.glyph.letter.to_string())),
            _ => "press a DHD's key".into(),
        },
        What::Mouse => "nothing pressed; held, the mouse free over the DHD".into(),
    })
}
pub(crate) fn not_flown(craft: Craft, k: usize) -> String {
    if flies_from(craft, k) { String::new() } else { format!(", from which {} is not flown", craft.spec().name) }
}

/// What a world waits for round the eye, its loading screen first; none: all of it is in.
pub fn waits(f: &Flown) -> Option<String> {
    if let Some(l) = f.loading() {
        return Some(loads(&l));
    }
    if f.trip.going() {
        return Some("the trip through the gate".into());
    }
    if f.remade.waits() {
        return Some("this world, made again from what was saved".into());
    }
    let mut all: Vec<&str> = f.waited().iter().filter(|w| w.0).map(|w| w.1).collect();
    if f.ships_wait() && !all.contains(&"its ships") {
        all.push("its ships");
    }
    if f.clouded.waits() {
        all.push("its clouds");
    }
    // (After an hour jumped to: a night was pictured nearly black, 2026-12-31.)
    if f.over.light.eye_settles() {
        all.push("its eye, to the light");
    }
    (!all.is_empty()).then(|| all.join("; "))
}
/// A loading screen's step.
pub fn loads(l: &crate::loading::Loading) -> String {
    format!("its loading screen: {}, {:.0} %", crate::loading::STEPS.get(l.step).copied().unwrap_or("ready"), 100.0 * l.within)
}
