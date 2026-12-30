//! What each ship's sounds are (docs/systems/the-jumper-heard.md): its recordings, how its engine follows what it does, where on it each thing is heard. Another ship: its line in
//! `Ship`, its `Own` here, its sounds written beside `made.txt`.

/// Which ship is heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ship {
    #[default]
    Jumper,
    Teltak,
}
/// A ship's own.
#[derive(Debug)]
pub(crate) struct Own {
    /// Its recordings are named so, then `/`.
    pub name: &'static str,
    /// How its pitch comes up from its stop; how low its drive is with its pods in; how much higher it is pushed hardest.
    pub spool: f32,
    pub pods_in: f32,
    pub throttle: f32,
    /// How much of its hum is left with its pods out; hovering, how much higher and louder it goes; how much louder pushed hardest.
    pub hum_out: f32,
    pub hovering: [f32; 2],
    pub pushed: f32,
    /// Its drive coasting, of what it is pushed hardest.
    pub coasts: f32,
    /// From outside, held against the air at its most speed, its drive works as if pushed so much: it never sinks as it goes faster.
    pub held: f32,
    /// How far its two sides are apart in their pitch and in their time: at none they are one but for their noise.
    pub apart: f32,
    /// How much its drive's pitch drifts as it goes, 0 to 1.
    pub drifts: f32,
    /// Inside, over so many Hz its walls keep it out, its way in shut and open; whether its hum is in its cabin itself, not behind them.
    pub walls: [f32; 2],
    pub hums_within: bool,
    /// How much of its hum is heard in it and from outside; of its drive.
    pub hums: [f32; 2],
    pub drives: [f32; 2],
    /// How loud its turbines wind.
    pub whine: f32,
    /// The whistle in its drive, dB over the rest of it: as it goes steadily, and as it is pushed or eased.
    pub whistles: [f32; 2],
    /// It labours so many times a second, so many more pushed hardest, so much then.
    pub labours: [f32; 3],
    /// m from its middle to each of its sides, where it is heard; what of it opens to let one in: to its left, over it, to its nose, and how far each way from there.
    pub sides: f64,
    pub way_in: ([f64; 3], f64),
    /// The same from who is aboard, and its other door.
    pub way_in_within: ([f64; 3], f64),
    /// s its power takes to come up; the most it goes near the ground, m/s: by which it is tried alone (`tried.rs`).
    pub powers_up: f64,
    pub most: f32,
    /// s its pods or wings take, its hatch, its inner door, its landing gear; none there: 0.
    pub moves: [f64; 4],
}
const JUMPER: Own = Own {
    name: "jumper",
    // (The web's `craft.ts`, after the show and the owner's words.)
    spool: 0.7,
    pods_in: 0.88,
    throttle: 0.06,
    hum_out: 0.5,
    hovering: [0.1, 0.4],
    pushed: 0.55,
    coasts: 0.18,
    held: 0.4,
    apart: 1.0,
    drifts: 0.0,
    walls: [1000.0, 6000.0],
    hums_within: false,
    hums: [1.0; 2],
    drives: [1.0; 2],
    whine: 1.0,
    whistles: [0.0; 2],
    labours: [17.0, 7.0, 0.16],
    sides: 1.9,
    way_in: ([0.0, 0.0, -3.5], 0.8),
    way_in_within: ([0.0, -0.1, -0.9], 0.45),
    powers_up: 1.5,
    most: 510.0,
    moves: [2.4, 3.0, 0.0, 0.0],
};
/// Heavy and slow: its engine's roar rather than notes, that swells as it is pushed and is there as it hovers; its deep hum in its cabin itself (docs/teltak-plan/sounds.md).
const TELTAK: Own = Own {
    name: "teltak",
    spool: 0.8,
    pods_in: 1.0,
    throttle: 0.14,
    hum_out: 0.85,
    hovering: [0.03, 0.25],
    pushed: 0.35,
    coasts: 0.45,
    held: 0.0,
    apart: 0.0,
    drifts: 1.0,
    walls: [420.0, 5000.0],
    hums_within: true,
    hums: [1.0, 0.5],
    drives: [0.7, 1.9],
    whine: 0.0,
    whistles: [2.0, 9.0],
    labours: [5.0, 3.0, 0.07],
    sides: 4.0,
    way_in: ([-3.0, 0.0, HATCH], 0.7),
    way_in_within: ([-0.6, -0.1, -0.8], 0.3),
    powers_up: 2.6,
    most: 408.0,
    moves: [4.7, 3.6, 1.1, 2.6],
};
/// How far to its nose from its middle its hatch is, m.
const HATCH: f64 = 2.9;
impl Ship {
    pub(crate) fn own(self) -> &'static Own {
        match self {
            Ship::Jumper => &JUMPER,
            Ship::Teltak => &TELTAK,
        }
    }
    /// A recording of its, by its name among them.
    pub fn recording(self, name: &str) -> String {
        format!("{}/{name}", self.own().name)
    }
}
