//! One ship heard alone, by the numbers in hand (docs/ascended-editor-plan/12-the-spaceship-editor.md, "Its sound"; the owner, 2026-12-28: "Include a sound editor in the
//! spaceship editor, to edit the sound of each ships too (with simple enough controls)"): the game's own hearing of its own, in an open place where nothing else sounds,
//! the ship played there by the game's own rules (`sound::craft::tried`). Nothing here sounds by a rule of its own.
use std::path::Path;
use std::time::Instant;

use base::jobs::Pool;
use desk::aloud::Aloud;
use sim::craft::Craft;
use sound::craft::Ship;
use sound::craft::tried::{State, Tried};
use sound::craft::voice::{CONTROLS, Voice};
use sound::layers::{Layer, Layers};
use sound::own::{Own, SHIPS};
use sound::score::Hearing;

use crate::sounds::look::Look;
use crate::sounds::recorded::Recorded;
use crate::sounds::there;
use crate::view::View;

/// Its rolls' own.
const SEED: u32 = 77;

/// A ship as the sound calls it.
pub fn voiced(of: Craft) -> Ship {
    match of {
        Craft::Jumper => Ship::Jumper,
        Craft::Teltak => Ship::Teltak,
    }
}
/// What is heard: which ship, doing what, from aboard it or from outside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plays {
    pub ship: Ship,
    pub state: State,
    pub aboard: bool,
}

#[derive(Default)]
pub struct Heard {
    /// The sound's numbers as saved, and those in hand; what of those saved could not be laid, in words.
    pub saved: Own,
    pub own: Own,
    pub refused: Vec<String>,
    read: bool,
    /// A bar is held: what it gives is heard once it is let go of.
    pub held: bool,
    /// What is asked to be heard; none: nothing.
    pub plays: Option<Plays>,
    now_plays: Option<(Plays, Tried)>,
    aloud: Option<Aloud>,
    recorded: Recorded,
    beaten: Option<Instant>,
    now: f64,
}
impl Heard {
    /// Heard through no device: worked out as ever (a test).
    pub fn unplayed(clips: sound::clips::Clips) -> Heard {
        Heard { aloud: Some(Aloud::handing_back(clips.into(), true)), ..Heard::default() }
    }
    /// The files read, the first time they are asked for.
    pub fn begins(&mut self, root: &Path) {
        if !self.read {
            (self.saved, self.refused) = desk::saved::heard_on_disk(root);
            (self.own, self.read) = (self.saved, true);
        }
    }
    /// One of its bars moved.
    pub fn set(&mut self, ship: Ship, k: usize, to: f32) {
        self.own.set_ship(ship, k, to);
    }
    /// All of a ship's as this voice has them.
    pub fn set_all(&mut self, ship: Ship, to: Voice) {
        to.values().into_iter().enumerate().for_each(|(k, v)| self.own.set_ship(ship, k, v));
    }
    /// A ship's numbers in hand, written for the game to be built with: only what differs from the code's; nothing does: its file taken away.
    pub fn save(&mut self, root: &Path, ship: Ship) -> Result<(), String> {
        crate::saved::write_ship(root, &self.own, ship)?;
        let to = self.own.ship(ship);
        (self.saved, self.refused) = desk::saved::heard_on_disk(root);
        self.set_all(ship, to);
        Ok(())
    }
    /// Whether it is what is heard of all the editor.
    pub fn sounds(&self, shown: bool) -> bool {
        shown && self.plays.is_some()
    }
    /// A frame of the editor's: on while it is shown and something is asked to be heard, silent and at its beginning otherwise.
    pub fn frame(&mut self, shown: bool, world: &View, with: (&Pool, &Path)) {
        if !shown {
            self.plays = None;
        }
        if self.plays.is_none() && self.now_plays.is_none() {
            self.aloud.iter_mut().for_each(|a| a.hearing.silence(true));
            self.beaten = None;
            return;
        }
        self.begins(with.1);
        if self.aloud.is_none() {
            let Some(clips) = self.recorded.reads(world, with) else { return };
            self.aloud = Some(Aloud::handing_back(clips, world.quiet));
        }
        let dt = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        self.aloud.iter_mut().for_each(|a| a.set(&world.screened.ui.settings.sound));
        self.beat(dt);
    }
    /// The same for `dt` s, wherever it is played.
    pub fn beat(&mut self, dt: f64) {
        let Some(a) = &mut self.aloud else { return };
        self.now += dt;
        a.hearing.silence(false);
        a.hearing.layers = Layers::alone(Layer::Jumper);
        // (Another device: what lasts is begun again on it.)
        let anew = a.keep(self.now);
        let h = &mut a.hearing;
        place().run(h, self.now);
        if let Some((_, mut t)) = self.now_plays.take_if(|(p, _)| anew || Some(*p) != self.plays) {
            t.ends(h);
        }
        if !self.held && *h.own() != self.own {
            h.heard_by(&self.own);
            self.now_plays.iter_mut().for_each(|p| p.1.again());
        }
        let Some(p) = self.plays else { return };
        let (_, t) = self.now_plays.get_or_insert_with(|| (p, Tried::new(p.ship, p.state, p.aboard)));
        if !t.beat(h, SEED) {
            t.ends(h);
            (self.plays, self.now_plays) = (None, None);
        }
    }
    pub fn hearing(&self) -> Option<&Hearing> {
        self.aloud.as_ref().map(|a| &a.hearing)
    }
    pub fn aloud(&mut self) -> Option<&mut Aloud> {
        self.aloud.as_mut()
    }
}
/// Where it is heard: open grass by day, no wind, nothing living.
struct Quiet(Look);
fn place() -> Quiet {
    Quiet(Look { life: 0, wind: 0.0, ..Look::default() })
}
impl Quiet {
    fn run(&self, h: &mut Hearing, now: f64) {
        let wind = h.wind.speed;
        there::placed(&self.0, 1, wind, |p, _| h.beat(now, &p.listener, p.around, p.land, &p.moment, &p.spot));
    }
}
/// What a bar changes, for its "?", by its key.
pub fn does(k: usize) -> &'static str {
    match CONTROLS[k].key {
        "engine" => "Its drive, louder or softer, from inside and from outside.",
        "hum" => "What it hums as it hovers, and standing with its power up.",
        "depth" => "Its engine and its hum, deeper or higher.",
        "answer" => "How much it rises and swells as it is pushed.",
        "whistle" => "The whistle in its drive as it is pushed or eased.",
        "turbines" => "Their winding, as it powers up and down.",
        "throb" => "How it labours, heard when it is pushed hard.",
        "cabin" => "How closed its walls are to the engine outside them.",
        "passing" => "The air it tears as it goes by.",
        "faster" => "Its rip, as it goes by faster than sound.",
        "power" => "Its power up and down.",
        "pods" => "Its pods going out and in.",
        "doors" => "Its hatch or its ramp, its inner door.",
        "panel" => "What its panels answer when touched.",
        _ => "",
    }
}
/// Its bars by parts: those heard from both sides, from inside alone, from outside alone, and what is heard once.
pub const PARTS: [(&str, &[&str]); 4] = [
    ("Its engine", &["engine", "hum", "depth", "answer", "whistle", "throb", "turbines"]),
    ("From inside", &["cabin"]),
    ("From outside", &["passing", "faster"]),
    ("Heard once", &["power", "pods", "doors", "panel"]),
];
/// A bar's figure in words.
pub fn told(k: usize, v: f64) -> String {
    let c = &CONTROLS[k];
    match c.key {
        _ if c.unit == "dB" => format!("{v:+.1} dB").replace("+0.0", "0").replace("-0.0", "0"),
        _ if c.unit == "×" => format!("{v:.2} ×"),
        "cabin" => ["closed", "between", "open"][((v * 3.0) as usize).min(2)].into(),
        _ => format!("{:.0} %", 100.0 * v),
    }
}
