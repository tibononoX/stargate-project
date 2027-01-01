//! One put at once where one's work begins, with no walk: before the gate, or in a seat of a ship, its engine on. What no player does: its answer says so,
//! and who changed the walk, the ramp or the seats goes there on foot (docs/ascended-editor-plan/08).
use std::task::Poll;

use base::sums::length;
use sim::aboard::ShipPart;
use sim::craft::{ALL, Craft};
use sim::seated::flies_from;
use world::moment::At;

use super::round::seat;
use super::things::{BEFORE, Thing, pick};
use crate::flown::Flown;

/// The land by the gate, the jumper, its HUD waited for so many frames at the most.
const COMES: u32 = 3600;
const UP: u32 = 900;
/// How it is told.
const PUT: &str = "put there at once, as no player gets there";

/// A frame of it, so many after its first.
pub fn be(f: &mut Flown, what: &str, frames: u32) -> Poll<Result<String, String>> {
    if let Some(far) = what.trim().strip_prefix("the cave") {
        return Poll::Ready(in_the_cave(f, far.trim().parse().unwrap_or(0.0)));
    }
    match place(what) {
        Ok(to) => puts(f, to, frames),
        Err(e) => Poll::Ready(Err(e)),
    }
}
/// The same in a ship's pilot's seat, seen from outside if asked: the Ascended Editor's Spaceship editor, for the ship it moves to be flown.
pub fn sat_at_once(f: &mut Flown, (craft, outside): (Craft, bool), frames: u32) -> Poll<Result<String, String>> {
    let went = puts(f, Some((craft, sim::seated::pilot_of(craft))), frames);
    if matches!(went, Poll::Ready(Ok(_))) && outside && f.chased.is_none() {
        f.seen_from(f.outside_far.0);
    }
    went
}
/// Before the gate, or in that seat.
fn puts(f: &mut Flown, to: Option<(Craft, usize)>, frames: u32) -> Poll<Result<String, String>> {
    if f.loading().is_some() || f.trip.covers() {
        return Poll::Ready(Err("a world is being loaded, or one is in the wormhole: wait settled".into()));
    }
    // (By the gate first, where one wants to be; for a seat, only if there is no jumper yet: it is parked as the land there comes.)
    if frames == 0
        && to.is_none_or(|(craft, _)| f.vessel(craft).is_none())
        && let Err(e) = by_the_gate(f)
    {
        return Poll::Ready(Err(e));
    }
    let late = |what: &str| if frames > COMES { Poll::Ready(Err(format!("{what} never came"))) } else { Poll::Pending };
    if f.landing.is_some() {
        return late("the land by the gate");
    }
    if !f.walks {
        f.walk();
    }
    let Some((craft, k)) = to else { return Poll::Ready(Ok(PUT.into())) };
    let Some(id) = f.vessel(craft).filter(|v| v.1.is_some()).map(|v| v.0.id) else { return late(craft.spec().name) };
    // (Up from another ship's seat first: he would be left sitting there, with no head, and drawn so.)
    if f.ship.as_ref().is_some_and(|p| p.id != id) {
        up(f);
    }
    f.takes(id);
    if !f.seated || f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).is_none_or(|s| s.place != k) {
        crate::resume::sat_in(f, k);
        if let Some(p) = f.ship.as_mut().filter(|p| flies_from(craft, k) && !p.flying.ship.on) {
            p.flying.ship = p.flying.ship.running(true);
        }
        return Poll::Pending;
    }
    // (Its HUD comes up with its power, as one sits; its engine takes a little more.)
    let lit = f.ship.as_ref().is_some_and(|p| p.flying.ship.drive >= 1.0) && (f.chased.is_some() || f.hud_keys().is_some());
    if flies_from(craft, k) && !lit {
        return if frames > UP { Poll::Ready(Err("seated, and its engine never came up".into())) } else { Poll::Pending };
    }
    Poll::Ready(Ok(PUT.into()))
}
/// On foot in the nearest cave drawn, so far in, m, looking on along it; under 0, so far before it, on the land.
fn in_the_cave(f: &mut Flown, far: f64) -> Result<String, String> {
    let (chart, r) = (f.over.under.chart, f.over.radius());
    let [ex, ez] = chart.flat(f.at.up, r);
    let off = |at: [f64; 3]| length([at[0] - ex, at[2] - ez]);
    let (site, [right, back], at) = f.caved.laid_near(&chart, r).min_by(|a, b| off(a.2).total_cmp(&off(b.2))).ok_or("no cave is drawn near here: a `spot` by its mouth first")?;
    let line = site.cave.line();
    let on = |s: f64| {
        let [x, z] = line.place([s, 0.0]);
        [at[0] + right[0] * x + back[0] * z, at[2] + right[2] * x + back[2] * z]
    };
    let ([x, z], [a, b]) = (on(far), on(far + 2.0));
    let y = if far < 0.0 {
        f.made.squares().and_then(|s| f.over.under.bed(chart.way([x, z], r), s, f64::INFINITY)).ok_or("the land there is not made yet: `wait settled`")?
    } else {
        at[1] + site.cave.here([far, 0.0]).ok_or(format!("there is only rock so far in: it is {:.0} m long", line.long()))?.floor
    };
    let facing = (a - x).atan2(b - z);
    up(f);
    if !f.walks {
        f.walk();
    }
    // (How the land lies there as it is drawn, over its mouth's own floor: what its maker read must say the same.)
    let land = f.made.squares().and_then(|s| f.over.under.bed(chart.way([x, z], r), s, f64::INFINITY)).map_or(String::new(), |l| format!(", the land {:.2} m over its mouth's floor", l - at[1]));
    f.walking.stands_at([x, y, z], facing);
    let ([x, y, z], [wx, wy, wz]) = f.walking.stood_eye(None, facing);
    f.at = At { up: chart.way([x, z], r), y, yaw: (-wx).atan2(-wz), pitch: (-wy).clamp(-1.0, 1.0).asin(), roll: 0.0 };
    Ok(format!("{far:.0} m into a cave {:.0} m long, {:?}{land}, {PUT}", line.long(), site.cave.mouth()))
}
/// Which seat; none: before the gate.
fn place(what: &str) -> Result<Option<(Craft, usize)>, String> {
    let what = what.trim();
    let what = what.strip_prefix("in ").or(what.strip_prefix("before ")).unwrap_or(what);
    let seats = ALL.into_iter().flat_map(|c| (0..c.seats().len()).map(move |k| (seat(c, k), Thing::Part(c, ShipPart::Place(k)))));
    let all: Vec<(String, Thing)> = seats.chain([("the gate".into(), Thing::Gate)]).collect();
    Ok(match pick(&all, what)? {
        Thing::Part(craft, ShipPart::Place(k)) => Some((craft, k)),
        _ => None,
    })
}
/// Up from any seat, at once: whether one was sat.
pub(super) fn up(f: &mut Flown) -> bool {
    let sat = f.seated;
    if sat {
        (f.seated, f.chased) = (false, None);
        if let Some(b) = &mut f.boarding {
            b.sitting = None;
        }
    }
    sat
}
/// Over the ground before the gate, looking at it: stood there once that ground is read.
fn by_the_gate(f: &mut Flown) -> Result<(), String> {
    if f.over.place().mapped.facts.which.body != world::other_world::Body::Gate {
        return Err("no gate on this world: `world 3000` opens one that has".into());
    }
    up(f);
    if f.walks {
        f.walk();
    }
    f.put_by_gate(BEFORE, 0.0);
    let eyes = f.walking.eyes();
    (f.at.y, f.at.pitch, f.landing) = (eyes, 0.0, Some(eyes));
    f.over.follow(&mut f.at);
    Ok(())
}

impl Flown {
    /// He stands so far in the cave nearest to him, m, his flashlight on, turned from the way in, degrees: a list's `cave=45` (views.rs).
    pub(crate) fn in_a_cave(&mut self, far: f64, turned: [f64; 2]) -> Result<(), String> {
        in_the_cave(self, far)?;
        self.kit.put(sim::kit::Thing::Flashlight, true);
        let [yaw, pitch] = turned.map(f64::to_radians);
        (self.at.yaw, self.at.pitch) = (self.at.yaw + yaw, pitch);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_to_be_put_is_a_seat_or_the_gate() {
        let pilot = Ok(Some((Craft::Jumper, sim::seated::pilot_of(Craft::Jumper))));
        assert_eq!(place("in the Tel'tak's pilot's seat"), Ok(Some((Craft::Teltak, 0))));
        assert_eq!((place("in the pilot's seat"), place("the pilot's seat"), place("pilot")), (pilot.clone(), pilot.clone(), pilot));
        assert_eq!((place("the gate"), place("before the gate")), (Ok(None), Ok(None)));
        assert!(place("rear seat").is_err_and(|e| e.contains("several")) && place("the moon").is_err_and(|e| e.contains("the gate")));
    }
}
