//! What of a ship may be moved in its editor (docs/ascended-editor-plan/12-the-spaceship-editor.md, SE2): each figure it has of its own (`sim::craft::numbers::FIGURES`) by the part of the page it
//! is in, what it is called there, what it changes, its bar's ends and its step. A figure that changes nothing in the game has no bar (`NONE`).
use sim::craft::numbers::{FIGURES, Figure};

/// How a figure is told: by so many in the unit it is kept in, and that unit's name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told(pub f64, pub &'static str);
const SPEED: Told = Told(1.0, "m/s");
const TURN: Told = Told(1.0, "\u{b0}/s");
const TIME: Told = Told(1.0, "s");
const PUSH: Told = Told(1.0, "m/s\u{b2}");
const HIGH: Told = Told(1.0, "m");
const SHARE: Told = Told(100.0, "%");

/// One bar: which figure, its name, what it changes; its ends and its step, as it is told.
pub struct Bar {
    pub key: &'static str,
    pub name: &'static str,
    pub does: &'static str,
    pub told: Told,
    pub ends: [f64; 2],
    pub step: f64,
}
const fn bar(key: &'static str, name: &'static str, does: &'static str, told: Told, ends: [f64; 2], step: f64) -> Bar {
    Bar { key, name, does, told, ends, step }
}
/// A part of a page: its name, its bars.
pub type Part = (&'static str, &'static [Bar]);

/// The Flight page's.
pub const FLIGHT: [Part; 5] = [
    (
        "Hovering",
        &[
            bar("hover ahead", "Ahead", "How fast it goes ahead near the ground; faster higher up.", SPEED, [1.0, 100.0], 0.5),
            bar("hover back", "Back", "How fast it goes back.", SPEED, [0.5, 50.0], 0.1),
            bar("hover up", "Up", "How fast it rises.", SPEED, [0.5, 50.0], 0.1),
            bar("hover down", "Down", "How fast it comes down.", SPEED, [0.5, 50.0], 0.1),
            bar("hover aside", "Aside", "How fast it slides to a side.", SPEED, [0.5, 50.0], 0.1),
            bar("hover yaw", "Turns to a side", "How fast its nose goes left and right.", TURN, [2.0, 180.0], 1.0),
            bar("hover pitch", "Nose up, down", "How fast its nose goes up and down.", TURN, [2.0, 180.0], 1.0),
            bar("hover roll", "Rolls", "How fast it leans to a side.", TURN, [2.0, 240.0], 1.0),
            bar("keeps high at speed", "Faster every", "So many metres higher, it hovers faster by its speed near the ground once more.", HIGH, [5.0, 200.0], 1.0),
        ],
    ),
    (
        "Flying",
        &[
            bar("flying ahead", "Ahead", "Its full speed near the ground; faster higher up.", SPEED, [20.0, 3_000.0], 5.0),
            bar("least", "Least speed", "It never flies slower: at 0 it can stand still in the air.", SPEED, [0.0, 200.0], 1.0),
            bar("flying up", "Up", "How fast it rises beside where its nose takes it.", SPEED, [0.5, 100.0], 0.5),
            bar("flying down", "Down", "How fast it sinks beside where its nose takes it.", SPEED, [0.5, 100.0], 0.5),
            bar("flying aside", "Aside", "How fast it slides to a side.", SPEED, [0.5, 100.0], 0.5),
            bar("flying yaw", "Turns to a side", "How fast its nose goes left and right, before its speed takes some of it away.", TURN, [2.0, 240.0], 1.0),
            bar("flying pitch", "Nose up, down", "How fast its nose goes up and down, before its speed takes some of it away.", TURN, [2.0, 240.0], 1.0),
            bar("flying roll", "Rolls", "How fast it rolls, before its speed takes some of it away.", TURN, [2.0, 360.0], 1.0),
        ],
    ),
    (
        "How it speeds up",
        &[
            bar("speeds up from rest", "From rest", "How hard it speeds up from standing still, flying.", PUSH, [0.5, 200.0], 0.1),
            bar("speeds up as it goes", "Grows over", "The faster it goes the harder it speeds up: each so many m/s, by so much more. Short: soon harder.", TIME, [1.0, 60.0], 0.1),
            bar("speeds up at most", "At the most", "It never speeds up harder low down; higher up it does, as its speeds grow.", PUSH, [1.0, 300.0], 0.5),
            bar("slows at most", "Slows by", "How hard it slows at the most, its throttle let go. What keeps it off a thing is not held to it.", PUSH, [1.0, 300.0], 0.5),
            bar(
                "bears",
                "Its engines' most",
                "The hardest its engines push it any way, in times the Earth's pull. It also brakes by it for what it nears.",
                Told(1.0, "g"),
                [0.5, 40.0],
                0.1,
            ),
            bar("grows", "In space", "How long its drive takes to come to a speed there, the jumper's being 100 %.", SHARE, [20.0, 500.0], 5.0),
            bar("powers up", "Power up", "How long its power takes to come up.", TIME, [0.1, 15.0], 0.1),
        ],
    ),
    (
        "How it feels",
        &[
            bar("trails", "Trails its nose", "How late its path follows where its nose points: longer, it drifts wide in a turn.", TIME, [0.0, 3.0], 0.01),
            bar("turns answer", "Turns answer in", "How long it takes to come to a turn, and out of it: longer is heavier.", TIME, [0.05, 6.0], 0.05),
            bar("turns less by", "Turns less from", "The faster it flies the less it turns: at this speed half of what it loses is gone.", SPEED, [20.0, 3_000.0], 10.0),
            bar("turns left", "Turns at speed", "What is left of its turning at its fastest.", SHARE, [5.0, 100.0], 1.0),
            bar("flying answers", "Flying, answers in", "How long it takes to come to the speed asked: shorter pushes harder.", TIME, [0.1, 30.0], 0.1),
            bar("flying eases", "Flying, eases in", "How long its push takes to come and to go: longer is softer.", TIME, [0.05, 6.0], 0.05),
            bar("settles", "Settles in", "How early it eases off as it nears the speed asked: longer is softer.", TIME, [0.1, 12.0], 0.1),
            bar("hover answers", "Hover, answers in", "The same hovering: how long it takes to come to the speed asked.", TIME, [0.1, 12.0], 0.1),
            bar("hover eases", "Hover, eases in", "The same hovering: how long its push takes to come and to go.", TIME, [0.05, 6.0], 0.05),
            bar("grip", "Stops a drift in", "How long it takes to undo a slide it was not asked for.", TIME, [0.05, 6.0], 0.05),
            bar("shifts", "Changes mode", "How sharply its push may change as it goes from one mode to the other: low is soft.", Told(1.0, "m/s\u{b3}"), [0.5, 200.0], 0.5),
        ],
    ),
    (
        "Near the ground",
        &[
            bar("keeps high", "Keeps so high", "How high over the ground it hovers and keeps itself, and from where its speeds grow.", HIGH, [2.0, 60.0], 0.5),
            bar("mass", "Weighs", "How it sinks on its feet and what a knock does to it. Its speeds do not change.", Told(0.001, "t"), [1.0, 1_000.0], 0.5),
        ],
    ),
];
/// The From outside page's.
pub const OUTSIDE: [Part; 1] = [(
    "The camera",
    &[
        bar("outside far", "How far", "How far behind it the camera stands, the jumper's way being 100 %.", SHARE, [30.0, 800.0], 5.0),
        bar(
            "outside low",
            "Under the middle",
            "How far under the window's middle the ship is, the jumper's way being 100 %. Under 0, it is over the middle.",
            SHARE,
            [-200.0, 300.0],
            5.0,
        ),
        bar(
            "outside down",
            "Looks down",
            "How much farther down on it than on the jumper the camera looks. Under 0, farther up.",
            Told(180.0 / std::f64::consts::PI, "\u{b0}"),
            [-30.0, 40.0],
            0.5,
        ),
    ],
)];
/// Those that change nothing in the game yet: a ship does not fly backwards.
pub const NONE: [&str; 1] = ["flying back"];

impl Bar {
    pub fn figure(&self) -> &'static Figure {
        FIGURES.iter().find(|f| f.key == self.key).unwrap_or(&FIGURES[0])
    }
    /// A figure as its ship keeps it, in words: one without an end is told as no limit.
    pub fn words(&self, v: f64) -> String {
        if !v.is_finite() {
            return if self.key == "speeds up as it goes" { "never" } else { "no limit" }.into();
        }
        let v = v * self.told.0;
        let places = if self.step < 0.1 {
            2
        } else if self.step.fract() != 0.0 && v.abs() < 100.0 {
            1
        } else {
            0
        };
        // (No "-0", nor a figure of its own shown rounder than it is.)
        let s = format!("{v:.places$}");
        let s = s.strip_suffix(".0").map_or(s.clone(), str::to_string);
        let s = if s.trim_start_matches('-').chars().all(|c| matches!(c, '0' | '.')) { s.trim_start_matches('-').to_string() } else { s };
        format!("{s}{}{}", if self.told.1.starts_with('\u{b0}') { "" } else { " " }, self.told.1)
    }
    /// Where a figure is on its bar, 0 to 1: finer at its low end, but for one that goes under 0; one without an end is at its far end.
    pub fn share(&self, v: f64) -> f64 {
        let [low, high] = self.ends;
        let t = if v.is_finite() { ((v * self.told.0 - low) / (high - low)).clamp(0.0, 1.0) } else { 1.0 };
        if low < 0.0 { t } else { t.sqrt() }
    }
    /// The figure at such a place of its bar, on its step; at its far end, one its ship has no end for has none again (`own`: the ship's own).
    pub fn at(&self, share: f64, own: f64) -> f64 {
        // (Pushed to its far end, a bar gives a little less than the whole of it: its last pixels are all of them its end.)
        let ([low, high], t) = (self.ends, if share > 0.985 { 1.0 } else { share.max(0.0) });
        if t >= 1.0 && !own.is_finite() {
            return own;
        }
        let t = if low < 0.0 { t } else { t * t };
        (((low + (high - low) * t) / self.step).round() * self.step).clamp(low, high) / self.told.0
    }
}
