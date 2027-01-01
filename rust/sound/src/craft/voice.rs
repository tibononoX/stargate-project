//! What of a ship's sounds is set by hand, in the Ascended Editor's Spaceship editor: fourteen figures by ship, as the code has them and as saved over them (`own::SHIPS`).
//! At the code's own figures a ship sounds as its `ships::Own` alone has it, to the last bit: each figure is laid over that by how far it is from the code's.
use super::Shot;
use super::ships::Ship;

/// Its figures, each in its `Control`'s unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub engine: f32,
    pub hum: f32,
    pub depth: f32,
    pub answer: f32,
    pub whistle: f32,
    pub turbines: f32,
    pub throb: f32,
    pub cabin: f32,
    pub passing: f32,
    pub faster: f32,
    pub power: f32,
    pub pods: f32,
    pub doors: f32,
    pub panel: f32,
}
/// One of them as it is set: its name in a file, its name on the page, how far it goes, by what steps, in what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Control {
    pub key: &'static str,
    pub name: &'static str,
    pub ends: [f64; 2],
    pub step: f64,
    pub unit: &'static str,
}
const fn level(key: &'static str, name: &'static str) -> Control {
    Control { key, name, ends: [-12.0, 6.0], step: 0.5, unit: "dB" }
}
const fn times(key: &'static str, name: &'static str) -> Control {
    Control { key, name, ends: [0.0, 2.0], step: 0.05, unit: "×" }
}
/// In the order of `Voice::values`, the page's.
pub const CONTROLS: [Control; 14] = [
    level("engine", "Engine"),
    level("hum", "Hum"),
    Control { key: "depth", name: "Depth", ends: [0.75, 1.3], step: 0.01, unit: "×" },
    times("answer", "Answer to the throttle"),
    Control { key: "whistle", name: "Whistle", ends: [0.0, 14.0], step: 0.5, unit: "dB" },
    // (Far under the recording of its power coming up: at twice the jumper's nothing of it is heard yet.)
    Control { key: "turbines", name: "Turbines, starting", ends: [0.0, 12.0], step: 0.25, unit: "×" },
    // (At twice the code's the Tel'tak's is still hardly heard.)
    Control { key: "throb", name: "Throb", ends: [0.0, 6.0], step: 0.05, unit: "×" },
    Control { key: "cabin", name: "Cabin", ends: [0.0, 1.0], step: 0.01, unit: "" },
    level("passing", "Passing by"),
    level("faster", "Faster than sound"),
    level("power", "Power"),
    level("pods", "Pods"),
    level("doors", "Doors"),
    level("panel", "Panel"),
];
const PODS: usize = 11;
/// So many times as many Hz are let through its walls from closed to open.
const OPENS: f32 = 32.0;
impl Voice {
    pub fn values(&self) -> [f32; 14] {
        let v = self;
        [v.engine, v.hum, v.depth, v.answer, v.whistle, v.turbines, v.throb, v.cabin, v.passing, v.faster, v.power, v.pods, v.doors, v.panel]
    }
    /// One of them, by its place among `CONTROLS`, kept within its ends.
    pub fn set(&mut self, k: usize, v: f32) {
        let Some(c) = CONTROLS.get(k).filter(|_| v.is_finite()) else { return };
        let v = v.clamp(c.ends[0] as f32, c.ends[1] as f32);
        let to = match k {
            0 => &mut self.engine,
            1 => &mut self.hum,
            2 => &mut self.depth,
            3 => &mut self.answer,
            4 => &mut self.whistle,
            5 => &mut self.turbines,
            6 => &mut self.throb,
            7 => &mut self.cabin,
            8 => &mut self.passing,
            9 => &mut self.faster,
            10 => &mut self.power,
            11 => &mut self.pods,
            12 => &mut self.doors,
            _ => &mut self.panel,
        };
        *to = v;
    }
    /// How much louder what is heard of it once is, dB.
    pub(crate) fn once(&self, shot: Shot) -> f32 {
        match shot {
            Shot::PowersUp | Shot::PowersDown | Shot::Settles => self.power,
            Shot::PodsOut | Shot::PodsIn => self.pods,
            Shot::Ramp | Shot::RampStops | Shot::Slide | Shot::Door => self.doors,
            Shot::LampsAft | Shot::LampsFore | Shot::LampsSide | Shot::LampsDash | Shot::Keys | Shot::Screen => self.panel,
        }
    }
    /// What its engine is made with over its ship's own.
    pub(crate) fn over(&self, ship: Ship) -> Over {
        let (code, own) = (ship.voice(), ship.own());
        // (The same figure is the same sound: one over itself is one, to the last bit.)
        let of = |v: f32, code: f32| if code > 0.0 { v / code } else { 1.0 };
        Over {
            engine: gain(self.engine),
            hum: gain(self.hum),
            depth: self.depth / code.depth,
            answer: of(self.answer, code.answer),
            whistles: if code.whistle > 0.0 { own.whistles.map(|w| w * (self.whistle / code.whistle)) } else { [0.2 * self.whistle, self.whistle] },
            whine: self.turbines,
            throb: of(self.throb, code.throb),
            walls: OPENS.powf(self.cabin - code.cabin),
        }
    }
}
/// How much louder, of dB: none is one, exactly.
pub(crate) fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}
/// What an engine's own is multiplied by; its whistles are themselves, dB, and its turbines' loudness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Over {
    pub engine: f32,
    pub hum: f32,
    pub depth: f32,
    pub answer: f32,
    pub whistles: [f32; 2],
    pub whine: f32,
    pub throb: f32,
    pub walls: f32,
}
impl Ship {
    pub const ALL: [Ship; 2] = [Ship::Jumper, Ship::Teltak];
    /// Its name in a file's.
    pub fn key(self) -> &'static str {
        self.own().name
    }
    /// Its figures as the code has them.
    pub fn voice(self) -> Voice {
        let base = Voice {
            engine: 0.0,
            hum: 0.0,
            depth: 1.0,
            answer: 1.0,
            whistle: self.own().whistles[1],
            turbines: self.own().whine,
            throb: 1.0,
            cabin: 0.4,
            passing: 0.0,
            faster: 0.0,
            power: 0.0,
            pods: 0.0,
            doors: 0.0,
            panel: 0.0,
        };
        match self {
            Ship::Jumper => base,
            // (Beside the jumper's: pushed hardest 0.35 louder to its 0.55; it labours 0.07 to its 0.16; its walls keep out what is over 420 Hz, not 1000.)
            Ship::Teltak => Voice { answer: 0.64, throb: 0.44, cabin: 0.15, ..base },
        }
    }
    /// Whether it has what a figure is of: the Tel'tak has no pods.
    pub fn has(self, k: usize) -> bool {
        k < CONTROLS.len()
    }
    /// What a figure is called on this ship: the Tel'tak's pods are its wings.
    pub fn called(self, k: usize) -> &'static str {
        if self == Ship::Teltak && k == PODS { "Wings" } else { CONTROLS.get(k).map_or("", |c| c.name) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By its place each figure is set and read, and no other with it; within its ends, whatever is asked.
    #[test]
    fn each_figure_is_its_own_control() {
        for ship in Ship::ALL {
            let code = ship.voice();
            for (k, c) in CONTROLS.iter().enumerate() {
                assert!((c.ends[0]..=c.ends[1]).contains(&f64::from(code.values()[k])), "{ship:?}, {}", c.key);
                for end in c.ends {
                    let mut v = code;
                    v.set(k, end as f32);
                    let others = (0..CONTROLS.len()).filter(|o| *o != k).all(|o| v.values()[o] == code.values()[o]);
                    assert!(v.values()[k] == end as f32 && others, "{ship:?}, {}", c.key);
                }
                let mut v = code;
                v.set(k, 1e9);
                assert_eq!(v.values()[k], c.ends[1] as f32);
                v.set(k, f32::NAN);
                assert_eq!(v.values()[k], c.ends[1] as f32);
            }
        }
    }
    /// What is heard of it once goes by its own bar and by no other: its power, its pods, its doors, its panel.
    #[test]
    fn what_is_heard_once_goes_by_its_own_bar() {
        for (key, shots) in [
            ("power", &[Shot::PowersUp, Shot::PowersDown, Shot::Settles][..]),
            ("pods", &[Shot::PodsOut, Shot::PodsIn]),
            ("doors", &[Shot::Ramp, Shot::RampStops, Shot::Slide, Shot::Door]),
            ("panel", &[Shot::LampsAft, Shot::Keys, Shot::Screen]),
        ] {
            for (k, c) in CONTROLS.iter().enumerate() {
                let mut v = Ship::Jumper.voice();
                v.set(k, c.ends[0] as f32);
                let want = if c.key == key { -12.0 } else { 0.0 };
                assert!(shots.iter().all(|s| v.once(*s) == want), "{key} by {}", c.key);
            }
        }
    }
    /// At the code's own figures nothing is changed, to the last bit.
    #[test]
    fn at_the_codes_figures_a_ship_is_as_it_was() {
        for ship in Ship::ALL {
            let o = ship.voice().over(ship);
            assert_eq!([o.engine, o.hum, o.depth, o.answer, o.throb, o.walls], [1.0; 6], "{ship:?}");
            assert_eq!((o.whistles, o.whine), (ship.own().whistles, ship.own().whine), "{ship:?}");
        }
    }
}
