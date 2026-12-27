//! What stands round one in a world driven by orders, and in what state, in few words: what the use key would do now, the seat one is in, the jumper's
//! ramp, door and engine, the gate. What an order changed is told of these (`Drives::states`); `here` tells them with how far each is.
use forms::jumper::cabin::bulkhead_at;
use forms::jumper::ramp::hinge;
use forms::jumper::told::into_ship;
use sim::aboard::{REACH, ShipPart, aboard_at, does_to};
use sim::dhd_use::{Book, Eye, Near, Size, Spot, What, dhd_hint, idle, part_on, way_at};
use sim::seated::{flies_from, pilot, places};
use sim::ship::{LONG, WIDE};
use sim::teltak::Part;

use super::by_gate::aside;
use super::things::{TELTAK, named_hull};
use crate::boarding::parked_of;
use crate::flown::Flown;

/// A thing by its name, and how it is.
pub type State = (String, String);

/// How far off what F does not reach is still told, m.
const SEEN: f64 = 12.0;

/// All that an order may have changed: what one does, what the use key would do, the jumper's parts, the gate.
pub fn states(f: &Flown) -> Vec<State> {
    let mut all = vec![("you".into(), doing(f))];
    all.extend(use_key(f).map(|(key, does, _)| (key, does)));
    all.extend(jumper(f).into_iter().map(|(name, is)| (name.to_string(), is)));
    all.extend(hull(f).into_iter().map(|(part, is)| (named_hull(part).to_string(), is)));
    all.extend(gate(f).map(|is| ("the gate".into(), is)));
    all.extend(book(f).map(|open| ("the address book".into(), if open { "open" } else { "shut" }.into())));
    all
}
/// Whether the address book is open; none: no gate here.
pub(super) fn book(f: &Flown) -> Option<bool> {
    f.gated.as_ref().map(|g| g.hand.book() != Book::Shut)
}
/// What is so now and was not, in one line: told after an order.
pub fn changed(was: &[State], now: &[State]) -> String {
    let new: Vec<String> = now.iter().filter(|s| !was.contains(s)).map(|(name, is)| format!("{name}: {is}")).collect();
    new.join("; ")
}

/// Where one is and what stands there, a line each.
pub fn told(f: &Flown, caught: bool) -> String {
    let mut out = format!("\n{}, {}", doing(f), if caught { "the mouse turns the view" } else { "the mouse free" });
    if let Some((key, does, off)) = use_key(f) {
        out += &format!("; {key}: {does}{}", off.map_or(String::new(), |m| format!(" ({m:.1} m)")));
    }
    let parts = jumper(f).iter().map(|(name, is)| format!("{} {is}", name.trim_start_matches("the "))).collect::<Vec<_>>().join(", ");
    if let Some(ship) = &f.ship {
        let b = &ship.flying.ship;
        let far = match (f.seated, off_ship(f)) {
            (true, _) => Some(format!("{}{:.1} m/s", ship.high.map_or(String::new(), |h| format!("{h:.1} m up, ")), ship.speed(f.over.radius()))),
            (_, Some((far, side))) if far > 0.0 => Some(format!("{far:.1} m {side}, {}", turned(right_of(f, [b.at[0], b.at[2]])))),
            _ => None,
        };
        let told: Vec<String> = far.into_iter().chain((!parts.is_empty()).then_some(parts)).collect();
        if !told.is_empty() {
            out += &format!("\nthe jumper: {}", told.join("; "));
        }
    }
    if let Some((_, _, stands)) = f.landed_here() {
        let (far, right) = aside(here(f), f.yaw(), [stands.at[0], stands.at[2]]);
        let parts: Vec<String> = hull(f).into_iter().map(|(p, is)| format!("{} {is}", if p == Part::Hatch { "hatch" } else { "hold door" })).collect();
        out += &format!("\n{TELTAK}: {far:.1} m, {}; {}", turned(right), parts.join(", "));
    }
    for (name, to) in super::by_gate::stands(f).into_iter().filter(|(name, _)| *name != "the jumper") {
        let (far, right) = aside(here(f), f.yaw(), [to[0], to[2]]);
        let is = gate(f).filter(|_| name == "the gate").map_or(String::new(), |is| format!("; {is}"));
        out += &format!("\n{name}: {far:.1} m, {}{is}", turned(right));
    }
    out
}

/// Where one is on the chart.
fn here(f: &Flown) -> [f64; 2] {
    f.over.under.chart.flat(f.at.up, f.over.radius())
}
fn right_of(f: &Flown, to: [f64; 2]) -> f64 {
    aside(here(f), f.yaw(), to).1
}
/// How far to turn to look at it, in words.
fn turned(right: f64) -> String {
    match right.round() {
        0.0 => "straight ahead".into(),
        r if r > 0.0 => format!("{r:.0}\u{b0} to the right"),
        r => format!("{:.0}\u{b0} to the left", -r),
    }
}

/// What one does.
fn doing(f: &Flown) -> String {
    let sitting = f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).map(|s| s.place);
    match (f.seated, f.walks) {
        _ if f.trip.going() => "in the wormhole, on the way to the other gate".into(),
        (true, _) => {
            let k = sitting.unwrap_or_else(pilot);
            format!("sat in {}{}", seat(k), if flies_from(k) { "" } else { ", from which the jumper is not flown" })
        }
        _ if sitting.is_some() => format!("sitting down in {}", seat(sitting.unwrap_or(0))),
        (_, true) => match room(f) {
            Some(room) => format!("on foot, aboard the jumper, {room}"),
            None => "on foot".into(),
        },
        _ => "flying freely (F6: on foot)".into(),
    }
}
/// A place to sit by a name of its own: the game's own hint says the same of two.
pub fn seat(k: usize) -> String {
    let all = places();
    let Some(p) = all.get(k) else { return "no seat".into() };
    let side = if p.hips[0] > 0.0 { "left" } else { "right" };
    match k {
        _ if k == pilot() => "the pilot's seat".into(),
        _ if flies_from(k) => "the co-pilot's seat".into(),
        0..4 => format!("the {side} rear seat"),
        _ => format!("the {side} bench, {}", ["at the back", "in the middle", "at the front"][(k - 4) % 3]),
    }
}
/// Which part of the jumper one stands in, on foot.
pub(super) fn room(f: &Flown) -> Option<&'static str> {
    let (b, feet) = (f.ship.as_ref()?.flying.ship, f.walking.feet()?);
    let p = parked_of(&b);
    if !aboard_at(&f.boarding.as_ref()?.now.floors, &p, feet) {
        return None;
    }
    let z = into_ship(&p, feet, false)[2];
    Some(if z > bulkhead_at() {
        "in its cockpit"
    } else if z > hinge()[1] {
        "in its cabin"
    } else {
        "on its ramp"
    })
}
/// How far one is from the jumper's hull, m, and on which side of it; none: no jumper here. 0: within it.
fn off_ship(f: &Flown) -> Option<(f64, &'static str)> {
    // (Far from the gate the chart is laid elsewhere: its place says nothing there.)
    let p = parked_of(&f.ship.as_ref().filter(|_| f.over.under.chart.at_gate)?.flying.ship);
    let [x, z] = here(f);
    let [u, _, w] = into_ship(&p, [x, f.at.y, z], false);
    let (out, along) = ((u.abs() - WIDE / 2.0).max(0.0), (w.abs() - LONG / 2.0).max(0.0));
    let side = match (along > 0.0, w > 0.0, u > 0.0) {
        (true, true, _) => "ahead of its nose",
        (true, false, _) => "behind it",
        (_, _, true) => "off its left side",
        _ => "off its right side",
    };
    Some((out.hypot(along), side))
}

/// Its ramp, its door, its engine, how it goes: each by its name.
fn jumper(f: &Flown) -> Vec<(&'static str, String)> {
    let (Some(ship), Some(boarding)) = (&f.ship, &f.boarding) else { return Vec::new() };
    let b = &ship.flying.ship;
    let [ramp, door] = boarding.goes();
    let mut all = vec![("the ramp", going(ramp, ["up", "going up", "going down", "down"])), ("the door", going(door, ["shut", "shutting", "opening", "open"])), ("the engine", if b.on { "on" } else { "off" }.into())];
    if b.on {
        all.push(("its mode", if b.flies { "flight" } else if ship.flying.orbits { "orbit" } else { "hover" }.into()));
        all.push(("it stands", if b.touching { "on the ground" } else { "in the air" }.into()));
    }
    all
}
/// The Tel'tak's hatch and its hold's door, where it stands.
fn hull(f: &Flown) -> Vec<(Part, String)> {
    let Some((_, doors, _)) = f.landed_here() else { return Vec::new() };
    [Part::Hatch, Part::Door].map(|p| (p, going(doors.goes(p), ["shut", "shutting", "opening", "open"]))).into()
}
/// What goes from 0 to 1: `at` one end, on its way back, on its way there, at the other.
fn going([at, to]: [f64; 2], names: [&str; 4]) -> String {
    // (At rest to the last hair: till then its ramp is a plate on its way, which one walks onto nowhere.)
    let k = match (at == to, to > 0.5) {
        (true, false) => 0,
        (false, false) => 1,
        (false, true) => 2,
        (true, true) => 3,
    };
    names[k].into()
}
/// The gate, where one's gate stands.
pub fn gate(f: &Flown) -> Option<String> {
    let d = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).filter(|_| f.over.under.chart.at_gate)?;
    let phase = d.machine.gate(d.here).map_or("idle".into(), |g| {
        let lit = if g.dialed.is_empty() && g.chevrons == 0 { String::new() } else { format!(", {} symbols, {} chevrons lit", g.dialed.len(), g.chevrons) };
        format!("{:?}{lit}", g.phase).to_lowercase()
    });
    Some(phase + &d.leads().map_or(String::new(), |l| format!(", to {}{}", super::dial::name(&d.machine, l.planet), if l.ready { ", ready to go through" } else { "" })))
}

/// The use key by its name, what it would do now, on foot, and how far off that is, m. None: not on foot.
pub fn use_key(f: &Flown) -> Option<(String, String, Option<f64>)> {
    if !f.walks || f.seated || f.trip.going() || f.boarding.as_ref().is_some_and(|b| b.sitting.is_some()) {
        return None;
    }
    let (does, off) = match looked(f) {
        None if f.landed_says().is_some() => (f.landed_says().unwrap_or_default().to_lowercase(), None),
        Some((part, off)) if off <= REACH => (acts(f, part), Some(off)),
        looked => match (dhd(f), looked) {
            (Some(does), _) => (does, None),
            (_, Some((part, off))) => (format!("nothing: {} is too far, {REACH:.0} m at the most", named(part)), Some(off)),
            _ => ("nothing in reach".into(), None),
        },
    };
    Some((ui::controls::key_name(&f.controls.own[0]), does, off))
}
/// What of the jumper is in the middle of the view, and how far off, m.
pub fn looked(f: &Flown) -> Option<(ShipPart, f64)> {
    let (eye, way) = f.looks();
    f.boarding.as_ref()?.looked(&f.ship.as_ref()?.flying.ship, eye, way, SEEN)
}
pub fn named(part: ShipPart) -> String {
    match part {
        ShipPart::Ramp => "the ramp".into(),
        ShipPart::Door => "the door".into(),
        ShipPart::Place(k) => seat(k),
    }
}
/// What the key does to a part of the jumper within reach.
fn acts(f: &Flown, part: ShipPart) -> String {
    let goes = f.boarding.as_ref().map_or([0.0; 2], |b| b.goes().map(|g| g[1]));
    match part {
        ShipPart::Place(k) => format!("sit in {}{}", seat(k), if flies_from(k) { "" } else { ", from which the jumper is not flown" }),
        part => does_to(part, goes).to_lowercase(),
    }
}
/// What of the DHD is in the middle of his view, one within its reach (none of it: none); none: he is not.
pub(super) fn aimed(f: &Flown) -> Option<Option<Spot>> {
    let g = f.gated.as_ref().filter(|_| f.over.under.chart.at_gate)?;
    let (dhd, high, [x, y, z]) = (g.dhd.as_ref()?, g.dhd_high?, f.walking.feet()?);
    let place = forms::dhd::told::place_at(high);
    let _reached = forms::dhd::place::at_dhd(&place, [x, y - high, z]).then_some(Near::Reach)?;
    // (As it is read: the middle of the view it is drawn from.)
    let at = f.eye_on_foot().unwrap_or(f.at);
    let [ex, ez] = f.over.under.chart.flat(at.up, f.over.radius());
    let eye = Eye { x: ex, y: at.y, z: ez, pitch: at.pitch, yaw: at.yaw, level: 0.5, roll: at.roll };
    Some(part_on([eye.x, eye.y, eye.z], way_at(&eye, 1.0, Size { w: 2.0, h: 2.0 }, 1.0, 1.0), &place, &dhd.keys))
}
/// What it does at the DHD, one within its reach.
fn dhd(f: &Flown) -> Option<String> {
    let aimed = aimed(f)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_seat_has_a_name_of_its_own() {
        let mut all: Vec<String> = (0..places().len()).map(seat).collect();
        assert!(all[pilot()] == "the pilot's seat" && all.iter().filter(|n| n.ends_with("rear seat")).count() == 2, "{all:?}");
        all.sort();
        all.dedup();
        assert_eq!(all.len(), places().len(), "{all:?}");
    }

    #[test]
    fn what_goes_is_told_by_where_it_goes() {
        let ramp = |at, to| going([at, to], ["up", "going up", "going down", "down"]);
        assert_eq!([ramp(0.0, 0.0), ramp(0.4, 1.0), ramp(1.0, 1.0), ramp(0.4, 0.0)], ["up", "going down", "down", "going up"]);
    }

    #[test]
    fn only_what_an_order_changed_is_told_after_it() {
        let s = |all: &[(&str, &str)]| all.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<State>>();
        let was = s(&[("you", "on foot"), ("the ramp", "up"), ("the door", "open")]);
        let now = s(&[("you", "on foot"), ("F", "raise the ramp"), ("the ramp", "going down"), ("the door", "open")]);
        assert_eq!(changed(&was, &now), "F: raise the ramp; the ramp: going down");
        assert_eq!(changed(&now, &now), "");
    }
}
