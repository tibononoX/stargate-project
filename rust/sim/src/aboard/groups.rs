//! What its player sets of a ship (docs/rust-plan/16-flying-better/08-engineering.md; the owner, 2026-12-28: "a dedicated screen to control individual groups of light in the jumper AND the
//! tel'tak"): how far each group of its lights is up, whether the night dims them off the ground, whether its power is held on or off. Which groups a ship has, its own file tells (
//! `craft::Spec::plan`), six at the most. All of it stays with the ship. Pure.
use super::lamps::{dim_flown, lamps_dim, panels_dim};

/// So many groups at the most; how much light each of a ship's gives, 1 all of it by day.
pub const GROUPS: usize = 6;
pub type Lit = [f64; GROUPS];
/// A level set takes so long from nothing to all, s; its power off, its lights go down so fast.
const COMES: f64 = 0.5;
const STEPS: f64 = 10.0;
/// How much of its bright white lights' light night vision takes, whole (the owner, 2026-12-29: "should automatically dim the cockpit's lights, only the bright, whiter ones").
const TAKEN: f64 = 0.9;

/// Its power as its player has it: as the ship holds itself up (`power.rs`), held on, off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Held {
    #[default]
    Auto,
    On,
    Off,
}
impl Held {
    pub const ALL: [Held; 3] = [Held::Auto, Held::On, Held::Off];
    pub fn number(self) -> usize {
        self as usize
    }
}
/// What the night off the ground does to a group: nothing; down till the land outside is seen by its own light; as low as leaves it to be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Night {
    Stays,
    Goes,
    Lowers,
}
impl Night {
    /// How dim it is by the light outside (lux on level ground), so far flown.
    pub fn dims(self, outside: f64, flown: f64) -> f64 {
        let parked = lamps_dim(outside, false);
        match self {
            Night::Stays => parked,
            Night::Goes => dim_flown(parked, lamps_dim(outside, true), flown),
            Night::Lowers => dim_flown(parked, panels_dim(outside), flown),
        }
    }
    /// How much of its level is left of it, beside a ship on the ground there.
    pub fn leaves(self, outside: f64, flown: f64) -> f64 {
        (self.dims(outside, flown) / Night::Stays.dims(outside, flown)).max(0.0).sqrt()
    }
}
/// What is set, as it is kept: its power, whether the night dims, how far up each group is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Set {
    pub power: Held,
    pub dims: bool,
    pub levels: Lit,
}
impl Set {
    /// As a ship is made.
    pub const FIRST: Set = Set { power: Held::Auto, dims: true, levels: [1.0; GROUPS] };
}
impl Default for Set {
    fn default() -> Set {
        Set::FIRST
    }
}
/// How much light a level lets through: as the eye tells it, half way up a quarter of it.
fn light(level: f64) -> f64 {
    level * level
}
/// What is set of a ship, and how far it is on its way there.
#[derive(Clone, Copy, Debug)]
pub struct Switches {
    pub set: Set,
    /// What a group put out is lit to again; how far each is now, and all of them by its power.
    was: Lit,
    now: Lit,
    up: f64,
    /// How far night vision has its white lights down, 0 to 1.
    whites: f64,
}
impl Default for Switches {
    fn default() -> Switches {
        Switches::from(Set::FIRST)
    }
}
impl From<Set> for Switches {
    fn from(set: Set) -> Switches {
        Switches { set, was: set.levels.map(|l| if l > 0.0 { l } else { 1.0 }), now: set.levels, up: if set.power == Held::Off { 0.0 } else { 1.0 }, whites: 0.0 }
    }
}
impl Switches {
    /// A beat on for its white lights, asked down so far by night vision.
    pub fn whites_to(&mut self, to: f64, dt: f64) {
        self.whites += (to - self.whites).clamp(-dt / COMES, dt / COMES);
    }
    /// How much of a white light's is taken now.
    pub fn taken(&self) -> f64 {
        TAKEN * self.whites
    }
    pub fn beat(&mut self, dt: f64) {
        let by = dt / COMES;
        for (now, to) in self.now.iter_mut().zip(self.set.levels) {
            *now += (to - *now).clamp(-by, by);
        }
        let to = if self.set.power == Held::Off { 0.0 } else { 1.0 };
        self.up += (to - self.up).clamp(-by, by);
    }
    /// A group set so far up, by tenths.
    pub fn level(&mut self, k: usize, to: f64) {
        let to = (to.clamp(0.0, 1.0) * STEPS).round() / STEPS;
        self.set.levels[k] = to;
        if to > 0.0 {
            self.was[k] = to;
        }
    }
    /// A group put out, or lit again as it was.
    pub fn turned(&mut self, k: usize) {
        self.set.levels[k] = if self.set.levels[k] > 0.0 { 0.0 } else { self.was[k] };
    }
    /// How far up each is now, its power with it: as its notches and its map show it.
    pub fn levels(&self) -> Lit {
        self.now.map(|l| l * self.up)
    }
    /// How much of its light each group lets through now; as it is set, at the end of its way.
    pub fn lit(&self) -> Lit {
        self.levels().map(light)
    }
    pub fn soon(&self) -> Lit {
        self.set.levels.map(|l| if self.set.power == Held::Off { 0.0 } else { light(l) })
    }
    /// Whether that group is asked for lit.
    pub fn asks(&self, k: usize) -> bool {
        self.soon()[k] > 0.0
    }
}
/// Two of them together.
pub fn times(a: Lit, b: Lit) -> Lit {
    core::array::from_fn(|k| a[k] * b[k])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(s: &mut Switches, t: f64) {
        (0..(t * 120.0).round() as usize).for_each(|_| s.beat(1.0 / 120.0));
    }
    /// As it is made all is lit; a level goes to where it is set, by tenths; put out, it is lit again as it was; its power off, all of it goes, and comes back as it was set.
    #[test]
    fn its_levels_go_to_where_they_are_set() {
        let mut s = Switches::from(Set::default());
        assert_eq!((s.lit(), s.soon()), ([1.0; GROUPS], [1.0; GROUPS]));
        s.level(1, 0.52);
        on(&mut s, 0.1);
        assert!(s.levels()[1] < 1.0 && s.levels()[1] > 0.5 && s.soon()[1] == 0.25, "on its way: {:?}", s.levels());
        on(&mut s, 1.0);
        assert!((s.levels()[1] - 0.5).abs() < 1e-9 && (s.lit()[1] - 0.25).abs() < 1e-9 && s.lit()[0] == 1.0);
        s.turned(1);
        assert!(!s.asks(1) && s.asks(0));
        on(&mut s, 1.0);
        assert_eq!(s.levels()[1], 0.0);
        s.turned(1);
        assert_eq!(s.set.levels[1], 0.5, "as it was");
        s.set.power = Held::Off;
        assert!((0..GROUPS).all(|k| !s.asks(k)));
        on(&mut s, 1.0);
        assert_eq!(s.lit(), [0.0; GROUPS]);
        s.set.power = Held::Auto;
        on(&mut s, 1.0);
        assert!((s.levels()[1] - 0.5).abs() < 1e-9 && s.levels()[0] == 1.0);
    }
    /// One kept with a group out has it lit to all again.
    #[test]
    fn one_kept_out_is_lit_again() {
        let mut s = Switches::from(Set { levels: [0.0; GROUPS], ..Set::default() });
        s.turned(3);
        assert_eq!(s.set.levels[3], 1.0);
    }
    /// Night vision lets the white lights down in half a second, nine tenths of them, and up again as it is off; what is set stays.
    #[test]
    fn night_vision_lets_white_lights_down() {
        let mut s = Switches::default();
        s.whites_to(1.0, 0.25);
        assert!((s.taken() - 0.5 * TAKEN).abs() < 1e-9);
        (0..4).for_each(|_| s.whites_to(1.0, 0.25));
        assert!((s.taken() - TAKEN).abs() < 1e-9 && s.set == Set::FIRST && s.lit() == [1.0; GROUPS]);
        (0..4).for_each(|_| s.whites_to(0.0, 0.25));
        assert_eq!(s.taken(), 0.0);
    }

    /// By day nothing is dimmed; by night on the ground all alike; off it, the cockpit's lamps are gone, its panels low, the rest as it was.
    #[test]
    fn the_night_dims_each_as_it_should() {
        for n in [Night::Stays, Night::Goes, Night::Lowers] {
            assert!((n.leaves(50_000.0, 1.0) - 1.0).abs() < 1e-9 && (n.leaves(0.01, 0.0) - 1.0).abs() < 1e-9, "{n:?}");
        }
        assert!(Night::Goes.leaves(0.001, 1.0) < 0.01 && Night::Stays.leaves(0.001, 1.0) == 1.0);
        assert!((0.1..0.3).contains(&Night::Lowers.leaves(0.001, 1.0)));
    }
}
