//! The jumper heard as it is flown over there (docs/systems/the-jumper-heard.md): its power, its strain and the air on it, its pods, ramp and lamps, told each
//! frame, from inside it or from outside.
use forms::jumper::told::Parked;
use sim::craft::Craft;
use sim::felt::Mode;
use sound::craft::{Does, Ship};
use sound::events::{JumperNow, More};

use crate::flown::Flown;

/// Its engine stopped, the jumper's turbines are heard winding down so long, s.
const WINDS_DOWN: f64 = 2.2;
/// Moving about in hover, its hum is up all it goes at so many m/s; so much of that for being aloft at all (the web's `craft.ts`).
const HOVERS: f64 = 12.0;
const ALOFT: f64 = 0.4;
/// Heard to come down if it was off the ground so long, s, and touches it no faster than so many m/s: not at each bump.
const OFF: f64 = 1.5;
const GENTLY: f64 = 8.0;
/// Whose sounds a craft has.
fn heard_as(craft: Craft) -> Ship {
    match craft {
        Craft::Jumper => Ship::Jumper,
        Craft::Teltak => Ship::Teltak,
    }
}
impl super::Heard {
    /// None there, or another: nothing of the last one winds down in it.
    pub(super) fn no_ship(&mut self) {
        self.wound = (0.0, f64::INFINITY);
        self.down = (true, f64::INFINITY);
        self.jumper.gone(&mut self.aloud.hearing);
    }
    pub(super) fn ship_heard(&mut self, f: &Flown, s: f64) {
        let Some(p) = &f.ship else {
            self.aloud.hearing.shut_in(0.0);
            self.aloud.hearing.in_air(None);
            return self.no_ship();
        };
        let b = p.flying.ship;
        let ship = heard_as(b.craft);
        // (Another ship: as it is, nothing of the last one winds down in it.)
        if ship != self.jumper.ship() {
            self.wound = (if b.on { 1.0 } else { 0.0 }, s);
            self.down = (true, s);
        }
        // (Up as its power comes up, from where it still was; down by its own time.)
        let dt = (s - self.wound.1).clamp(0.0, 0.25);
        let up = if b.on { (self.wound.0 + dt / b.flight().power_up).min(1.0).max(b.drive) } else { (self.wound.0 - dt / WINDS_DOWN).max(0.0) };
        self.wound = (up, s);
        if b.touching {
            self.down = (self.down.0 || !b.flies && base::sums::length(b.v) < GENTLY, s);
        } else if s - self.down.1 > OFF {
            self.down.0 = false;
        }
        let feels = &p.feeling;
        // (Heard from inside with one's eyes in it, sat or on foot; seen from outside by who flies it, whole.)
        let followed = f.seated && f.chased.is_some();
        let aboard = !followed && (f.seated || f.walking.is_aboard());
        let turn = sim::ship::matrix_of(b.q);
        let along = |v: [f64; 3]| forms::jumper::told::out_of_ship(&Parked { at: [0.0; 3], turn }, v);
        let (ramp, lamps) = f.boarding.as_ref().map_or((sim::ship::Way::default(), [false; 4]), |b| b.sounds());
        let [slides, door] = f.boarding.as_ref().map_or([sim::ship::Way::default(); 2], |b| b.others_heard());
        // (The air of the room one is in, what rushes out of it, what is shut between one and the hatch.)
        let within = f.ear_aboard();
        self.aloud.hearing.in_air(within.as_ref().map(|w| crate::airs::told(&w.air)));
        // (In orbit mode what it goes by is no work of its engines'.)
        let works = if p.flying.orbits { 0.0 } else { (base::sums::length(b.v) / HOVERS).min(1.0) };
        let moves = if b.on && !b.flies && !b.touching { ALOFT + (1.0 - ALOFT) * works } else { 0.0 };
        self.jumper.more(More {
            left: along([1.0, 0.0, 0.0]),
            nose: along([0.0, 0.0, 1.0]),
            pods: Some(b.pods.at as f32),
            moves: moves as f32,
            open: ramp.at as f32,
            followed,
            goes: b.v,
            ship,
            behind: within.as_ref().map_or(0.0, |w| w.behind as f32),
        });
        // (Its strain as its power has come up.)
        let j = JumperNow { up: up as f32, aboard, at: b.at, strain: (feels.strain * b.drive.clamp(0.0, 1.0)) as f32, press: feels.now.pressed as f32 };
        self.jumper.set(&mut self.aloud.hearing, &j, 77);
        // (What is outside comes in by its hatch, as far as the way there is open.)
        self.aloud.hearing.shut_in(if aboard { 1.0 - 0.75 * within.as_ref().map_or(ramp.at, |w| w.open) as f32 } else { 0.0 });
        self.jumper.leaks(&mut self.aloud.hearing, within.and_then(|w| w.leaks), self.beats);
        self.jumper.does(
            &mut self.aloud.hearing,
            &j,
            Does { on: b.on, pods: b.pods.speed as f32, ramp: ramp.speed as f32, lamps, slide: slides.speed as f32, door: door.speed as f32, down: self.down.0 },
        );
        if core::mem::replace(&mut self.changes, feels.changes) != feels.changes && b.on && f.seated {
            let hz = match feels.mode {
                Mode::Hover => 58.0,
                Mode::Flight => 73.0,
                Mode::Space | Mode::Orbit => 49.0,
            };
            self.jumper.mode(&mut self.aloud.hearing, hz, feels.changes);
            self.jumper.screens(&mut self.aloud.hearing, &j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its hatch, what slides aside before it, its wings: each is heard as long as it goes.
    #[test]
    fn the_teltak_is_heard_as_long_as_it_moves() {
        use forms::teltak::moves::{HATCH, SLIDE, WINGS};
        let clips = sound::clips::Clips::default().made();
        for (name, [long, _]) in [("ramp", HATCH), ("slide", SLIDE), ("pods out", WINGS), ("pods in", WINGS)] {
            let k = clips.find(&format!("{} 0", heard_as(Craft::Teltak).recording(name))).expect(name);
            assert!((f64::from(clips.seconds(k)) - long).abs() < 0.05, "{name}: {} s, {long} to go", clips.seconds(k));
        }
    }
}
