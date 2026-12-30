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
    /// How much of it the air round it gives back at once, on every side (`echoes::Bloom`): what a big thing fills the open with.
    pub bloom: f32,
}
impl Row {
    /// A recording, heard as it was made.
    pub fn as_is(&self) -> bool {
        matches!(self.src, Src::Clip(_))
    }
}
const fn clip(name: &'static str, family: Family, path: &'static str, spl: f32, width: f32, ways: Ways, low: f32) -> Row {
    Row { name, family, src: Src::Clip(path), spl, width, ways, low, echo: 1.0, bloom: 0.0 }
}
const fn made(name: &'static str, family: Family, spl: f32, width: f32, ways: Ways, low: f32, echo: f32) -> Row {
    Row { name, family, src: Src::Made, spl, width, ways, low, echo, bloom: 0.0 }
}
use Family::*;
/// The gate's from today's recordings and nothing else, each as it is (the owner, 2026-12-25: "MUCH closer to the original recordings"): at its levels heard in the show, a
/// chevron's lock a heavy machine's clunk, the kawoosh a blast; as wide as it stands (a ring of 6.7 m).
pub const TABLE: &[Row] = &[
    clip("chevron", Gate, "stargate/chev_usual_1", 104.0, 7.0, AIR, 0.15),
    clip("chevron lock", Gate, "stargate/chev_usual_7", 106.0, 7.0, AIR, 0.15),
    clip("earth chevron", Gate, "stargate/chev_lock1", 106.0, 7.0, AIR, 0.15),
    clip("earth lock", Gate, "stargate/chev_usual_lock2", 106.0, 7.0, AIR, 0.15),
    clip("earth lock fail", Gate, "stargate/chev_usual_lock_fail", 104.0, 7.0, AIR, 0.15),
    clip("chevrons off", Gate, "stargate/chev_usual_end", 100.0, 7.0, AIR, 0.15),
    clip("kawoosh", Gate, "stargate/gateOpen", 123.0, 9.0, AIR, 0.2),
    clip("shut", Gate, "stargate/gateClose", 111.0, 9.0, AIR, 0.2),
    // (Its water open and calm: three of it, each from another moment of the one recording, `GateLoops`.)
    clip("wormhole", Gate, "stargate/wormholeLoop", 86.0, 0.0, AIR, 0.15),
    clip("ring", Gate, "stargate/ringRoll", 96.0, 8.0, AIR, 0.15),
    clip("ring back", Gate, "stargate/ringRollFail", 96.0, 8.0, AIR, 0.15),
    clip("iris open", Gate, "stargate/iris_open", 100.0, 7.0, AIR, 0.15),
    clip("iris shut", Gate, "stargate/iris_close", 100.0, 7.0, AIR, 0.15),
    clip("iris hit", Gate, "stargate/iris_hit", 108.0, 6.0, AIR, 0.15),
    // (Gone through: all round one, whole.)
    clip("through", Gate, "stargate/teleport_1", 94.0, 3.0, AIR, 0.1),
    clip("death", Gate, "stargate/death", 104.0, 1.0, AIR, 0.15),
    // (Its keys under one's hands: half a metre of them to each side.)
    clip("dhd key", Gate, "dhd/dhd_usual_1", 76.0, 1.0, AIR, 0.0),
    clip("dhd dome", Gate, "dhd/dhd_usual_dial", 84.0, 1.2, AIR, 0.1),
    clip("dhd fail", Gate, "dhd/dhd_usual_fail", 80.0, 1.2, AIR, 0.1),
    // (Behind its water: its calm sound round one, dulled, from two other moments of it; what is made there, each of its four sides, as loud as it is to who stands in it.)
    clip("horizon from behind", Gate, "stargate/wormholeLoop", 60.0, 0.0, Ways { air: 0.0, body: 0.2 }, 0.2),
    made("behind the water", Gate, 57.0, 0.0, Ways { air: 0.0, body: 0.2 }, 0.4, 0.0),
    clip("dialling alarm", Gate, "alarms/sgc_alarm", 100.0, 0.0, AIR, 0.1),
    clip("offworld alarm", Gate, "alarms/sgc_offworld-alarm", 100.0, 0.0, AIR, 0.1),
    clip("chat", Screens, "ui/notif", 0.0, 0.0, NONE, 0.0),
    clip("auto dial", Screens, "ui/startAutoDial", 0.0, 0.0, NONE, 0.0),
    // (The menus' and the map's: heard as they are, whatever the place.)
    made("menu", Screens, 0.0, 0.0, NONE, 0.0, 0.0),
    made("key", Screens, 62.0, 0.0, HAND, 0.0, 0.6),
    made("beep", Screens, 66.0, 0.0, HAND, 0.0, 0.6),
    made("step", Steps, 60.0, 0.0, OWN, 0.1, 1.0),
    // (A drop from a cave's roof: the ear is in there with it.)
    made("drop", Water, 50.0, 0.0, AIR, 0.0, 1.0),
    made("landing", Steps, 60.0, 0.0, OWN, 0.6, 1.0),
    // (Each of its two sides, from where it is: no width put on it; outside, the place sends it back as it does the rest; the cabin's, as loud as they are to who is in it.)
    made("engine", Jumper, 101.0, 0.0, AIR, 0.8, 1.0),
    made("cabin", Jumper, 70.0, 0.0, Ways { air: 0.0, body: 0.5 }, 0.6, 0.0),
    made("jumper's power", Jumper, 101.0, 0.0, AIR, 0.7, 1.0),
    made("jumper's pods", Jumper, 100.0, 0.0, AIR, 0.6, 1.0),
    made("jumper's lamps", Jumper, 66.0, 3.0, AIR, 0.3, 0.6),
    // (Faster than sound: the sky torn along some of its way; over a gate's opening.)
    made("breaks", Jumper, 136.0, 20.0, AIR, 1.0, 1.0),
    made("mode", Jumper, 52.0, 1.5, Ways { air: 0.0, body: 1.0 }, 0.8, 0.0),
    made("ramp", Jumper, 88.0, 0.0, AIR, 0.5, 1.0),
    // (The air of one of its rooms rushing by an opening, a hundredth of a kilogram a second.)
    made("rushing air", Jumper, 84.0, 1.0, Ways { air: 1.0, body: 0.3 }, 0.6, 0.5),
    made("wind", Wind, 0.0, 1e9, AIR, 0.2, 0.0),
    made("leaves", Wind, 0.0, 1e9, AIR, 0.0, 0.0),
    // (One that stands near: `score/trees.rs`.)
    made("a tree", Wind, 60.0, 5.0, AIR, 0.0, 0.3),
    made("sea", Water, 74.0, 1e9, AIR, 0.6, 0.0),
    made("surf", Water, 84.0, 1e9, AIR, 0.4, 0.3),
    made("river", Water, 70.0, 1e9, AIR, 0.1, 0.3),
    // (A place of a bank: `banks`.)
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
    // (The land's rare ones, `rare`: each at its loudest.)
    made("ice cracking", Wind, 108.0, 30.0, AIR, 0.5, 1.0),
    made("ice groaning", Wind, 104.0, 40.0, AIR, 0.7, 1.0),
    made("a stone ticking", Wind, 66.0, 0.2, AIR, 0.0, 1.0),
    made("a pebble rolling", Wind, 74.0, 0.2, AIR, 0.0, 1.0),
    made("a rockfall", Wind, 112.0, 25.0, AIR, 0.5, 1.0),
    made("clay falling", Wind, 80.0, 3.0, AIR, 0.0, 1.0),
    made("a branch falling", Wind, 94.0, 3.0, AIR, 0.15, 1.0),
    made("something falling through the leaves", Wind, 72.0, 0.2, AIR, 0.0, 1.0),
    made("a trunk splitting", Wind, 102.0, 1.0, AIR, 0.1, 1.0),
    made("a trunk groaning", Wind, 82.0, 1.5, AIR, 0.0, 1.0),
    made("snow off a bough", Wind, 72.0, 2.0, AIR, 0.0, 1.0),
    made("a crust ticking", Wind, 72.0, 0.2, AIR, 0.0, 1.0),
    made("a bubble breaking", Wind, 66.0, 0.2, AIR, 0.0, 1.0),
    made("something in the water", Wind, 84.0, 1.0, AIR, 0.05, 1.0),
    made("a dune booming", Wind, 112.0, 60.0, AIR, 0.8, 1.0),
    made("lava cracking", Wind, 78.0, 3.0, AIR, 0.0, 1.0),
    made("a vent bursting", Wind, 98.0, 6.0, AIR, 0.5, 1.0),
    made("a pod bursting", Wind, 72.0, 0.2, AIR, 0.0, 1.0),
    made("wings", Wind, 78.0, 0.6, AIR, 0.0, 1.0),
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
