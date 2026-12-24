//! A sound is a row, not code: its source, its level at a metre as in the world, how wide it is, the ways it comes by, what drives it. A new one is
//! a row here and, if it is made, its maker; the mixer is not touched.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Gate,
    Jumper,
    Steps,
    Screens,
    Wind,
    Water,
    Life,
    /// Kept for the weather's plan: rain, hail, thunder, snow. None yet.
    Weather,
}
/// Where it comes from: a recording (its path under the clips' folder, no `.mp3`), or made as it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Clip(&'static str),
    Made,
}
/// What reaches the ear and how: through the place's air (with its echoes, what hides it, its own loudness); through one's own body or the ship's
/// frame (no air needed, dull, from nowhere).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ways {
    pub air: f32,
    pub body: f32,
}
pub const AIR: Ways = Ways { air: 1.0, body: 0.0 };
pub const OWN: Ways = Ways { air: 1.0, body: 0.35 };
pub const HAND: Ways = Ways { air: 1.0, body: 0.15 };
/// Of the game, not of the world: menus.
pub const NONE: Ways = Ways { air: 0.0, body: 0.0 };
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub name: &'static str,
    pub family: Family,
    pub src: Src,
    /// dB SPL at a metre (the loudest of it); for what is wide, at a metre from its line or its edge.
    pub spl: f32,
    /// m: how far it is spread about its place (none: a point).
    pub width: f32,
    pub ways: Ways,
    /// Its share sent to the deep way too (the subwoofer, or felt).
    pub low: f32,
    /// How much of it the place sends back (1: all it would).
    pub echo: f32,
}
const fn clip(name: &'static str, family: Family, path: &'static str, spl: f32, width: f32, ways: Ways, low: f32) -> Row {
    Row { name, family, src: Src::Clip(path), spl, width, ways, low, echo: 1.0 }
}
const fn made(name: &'static str, family: Family, spl: f32, width: f32, ways: Ways, low: f32, echo: f32) -> Row {
    Row { name, family, src: Src::Made, spl, width, ways, low, echo }
}
use Family::*;
/// The gate's from today's clips, at its levels heard in the show: a chevron's lock a heavy machine's clunk, the kawoosh a blast.
pub const TABLE: &[Row] = &[
    clip("chevron", Gate, "stargate/chev_usual_1", 104.0, 3.0, AIR, 0.5),
    clip("chevron lock", Gate, "stargate/chev_usual_7", 106.0, 3.0, AIR, 0.6),
    clip("earth chevron", Gate, "stargate/chev_lock1", 106.0, 3.0, AIR, 0.6),
    clip("earth lock", Gate, "stargate/chev_usual_lock2", 106.0, 3.0, AIR, 0.6),
    clip("earth lock fail", Gate, "stargate/chev_usual_lock_fail", 104.0, 3.0, AIR, 0.5),
    clip("chevrons off", Gate, "stargate/chev_usual_end", 100.0, 3.0, AIR, 0.4),
    clip("kawoosh", Gate, "stargate/gateOpen", 122.0, 3.5, AIR, 0.9),
    clip("shut", Gate, "stargate/gateClose", 110.0, 3.0, AIR, 0.7),
    clip("wormhole", Gate, "stargate/wormholeLoop", 86.0, 3.0, AIR, 0.6),
    clip("ring", Gate, "stargate/ringRoll", 96.0, 3.0, AIR, 0.5),
    clip("ring back", Gate, "stargate/ringRollFail", 96.0, 3.0, AIR, 0.5),
    clip("iris open", Gate, "stargate/iris_open", 100.0, 3.0, AIR, 0.4),
    clip("iris shut", Gate, "stargate/iris_close", 100.0, 3.0, AIR, 0.4),
    clip("iris hit", Gate, "stargate/iris_hit", 108.0, 3.0, AIR, 0.6),
    clip("through", Gate, "stargate/teleport_1", 96.0, 0.0, Ways { air: 0.0, body: 1.0 }, 0.5),
    clip("death", Gate, "stargate/death", 104.0, 1.0, AIR, 0.5),
    clip("dhd key", Gate, "dhd/dhd_usual_1", 74.0, 0.0, HAND, 0.0),
    clip("dhd dome", Gate, "dhd/dhd_usual_dial", 84.0, 0.2, HAND, 0.2),
    clip("dhd fail", Gate, "dhd/dhd_usual_fail", 80.0, 0.2, HAND, 0.1),
    clip("dialling alarm", Gate, "alarms/sgc_alarm", 100.0, 0.0, AIR, 0.1),
    clip("offworld alarm", Gate, "alarms/sgc_offworld-alarm", 100.0, 0.0, AIR, 0.1),
    clip("chat", Screens, "ui/notif", 0.0, 0.0, NONE, 0.0),
    clip("auto dial", Screens, "ui/startAutoDial", 0.0, 0.0, NONE, 0.0),
    made("key", Screens, 62.0, 0.0, HAND, 0.0, 0.6),
    made("beep", Screens, 66.0, 0.0, HAND, 0.0, 0.6),
    made("step", Steps, 66.0, 0.0, OWN, 0.1, 1.0),
    made("landing", Steps, 78.0, 0.0, OWN, 0.6, 1.0),
    made("engine", Jumper, 104.0, 2.5, Ways { air: 1.0, body: 0.0 }, 0.8, 1.0),
    made("cabin", Jumper, 72.0, 1.5, Ways { air: 0.0, body: 1.0 }, 0.6, 0.0),
    made("mode", Jumper, 52.0, 1.5, Ways { air: 0.0, body: 1.0 }, 0.8, 0.0),
    made("ramp", Jumper, 84.0, 1.5, HAND, 0.4, 1.0),
    made("wind", Wind, 0.0, 1e9, AIR, 0.2, 0.0),
    made("leaves", Wind, 0.0, 1e9, AIR, 0.0, 0.0),
    made("sea", Water, 74.0, 1e9, AIR, 0.6, 0.0),
    made("surf", Water, 84.0, 1e9, AIR, 0.4, 0.3),
    made("river", Water, 70.0, 1e9, AIR, 0.1, 0.3),
    // (Propositions, not in the game: a place of a bank, `banks`.)
    made("bank", Water, 70.0, 4.0, AIR, 0.05, 0.4),
    made("lapping", Water, 58.0, 3.0, AIR, 0.0, 0.4),
    made("wash", Water, 86.0, 8.0, AIR, 0.3, 0.4),
    made("song", Life, 88.0, 0.0, AIR, 0.0, 1.0),
    made("call", Life, 112.0, 0.0, AIR, 0.2, 1.0),
    // (One of the night's callers, near: proposed, `nights`; of the loud kinds, a metre off.)
    made("an insect", Life, 80.0, 0.05, AIR, 0.0, 0.6),
    made("a frog", Life, 88.0, 0.1, AIR, 0.0, 1.0),
    made("chorus", Life, 74.0, 1e9, AIR, 0.0, 0.3),
    made("drone", Life, 66.0, 1e9, AIR, 0.2, 0.3),
];
/// A row by its name. (The names are the table's: a wrong one is caught by the tests.)
pub fn row(name: &str) -> Option<&'static Row> {
    TABLE.iter().find(|r| r.name == name)
}
/// The clips a row may play: its own, and its numbered fellows (`_1` to `_7`).
pub fn takes(path: &str) -> Option<(&str, u32)> {
    let (stem, n) = path.rsplit_once('_')?;
    n.parse::<u32>().ok().map(|n| (stem, n))
}
