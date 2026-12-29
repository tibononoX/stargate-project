//! What its player may set in a ship, and where it is on the map of its inside, seen from above (docs/rust-plan/16-flying-better/08-engineering.md): its lights by groups (
//! `aboard::groups`), its hatch and its door, its headlight. Each ship's own file tells its own: the list, the map and what is kept read nothing else of it. In metres of the ship's own frame
//! (port, up, nose), heights over its floor.
use crate::airs::Airs;
use crate::aboard::groups::{GROUPS, Lit, Night};
use crate::ship::V3;

/// The sign of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Overhead,
    Side,
    Desk,
    Pod,
    Door,
    Ramp,
    Hatch,
}
/// What its light looks like, each HUD in a colour of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Plain,
    Warm,
    Cool,
    Red,
    Blue,
}
/// A lamp as it lights the map: where, how bright, how wide it is and how fast it falls off.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: V3,
    pub bright: f64,
    pub soft: f64,
    pub falls: f64,
}
/// A lamp as it is drawn there: its middle, half how wide it is; across, then along.
pub type Glow = [f64; 4];
/// A group of its lights.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub name: &'static str,
    pub says: &'static str,
    pub mark: Mark,
    pub night: Night,
    /// How much of its light is white, 0 to 1: what night vision takes of it (the shaders go by each light's own colour: `dimmed_`, draw/shaders/ship.wgsl; this is what the eye is metered by).
    pub white: f64,
    pub tint: Tint,
    pub lamps: &'static [Lamp],
    pub glows: &'static [Glow],
}
/// Its hatch, or its door: shut and open, its middle, half how wide it is (across, along).
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub name: &'static str,
    pub says: &'static str,
    pub mark: Mark,
    pub shut: (V3, [f64; 2]),
    pub open: (V3, [f64; 2]),
}
/// So many lamps light the map at the most.
pub const LAMPS: usize = 16;
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub groups: &'static [Group],
    /// Its hatch, then its door, as `craft::Rooms::doors`.
    pub doors: [Way; 2],
    /// How high its floor is; how high over it the map is cut open, under its ceilings; what of its model is farther out than so is none of its rooms.
    pub floor: f64,
    pub cut: f64,
    pub wide: f64,
    /// The wall between its rooms, along it, and half how wide its door is.
    pub wall: [f64; 2],
    /// Its headlight: where, half how wide; what is told of it.
    pub head: (V3, f64),
    pub head_says: &'static str,
    /// What of it the map shows: from port to starboard and from its tail on, its least corner (across, along) and its greatest.
    pub spans: [[f64; 2]; 2],
    /// Its rooms' air: its rooms as the wall between them parts them, the one fore of it first; its openings, its hatch, then its door, as `doors`; aft of so far along it one is out of it.
    pub airs: Airs,
    /// Where on the map each room's pressure is told: across, along.
    pub air_at: &'static [[f64; 2]],
    pub aft: f64,
    /// The groups its shaders have by names of their own: its cockpit's overhead and those aft of it, its side lamps' and its dashboard's.
    pub named: [usize; 4],
}
impl Plan {
    /// Which of its rooms a place so far along it is in, for one who is aboard; none: out of it, on its ramp.
    pub fn room_of(&self, along: f64) -> Option<usize> {
        (along >= self.aft).then_some(if along > self.wall[0] { 0 } else { 1 })
    }
    /// Those overhead ([cockpit, aft]) and its panels ([sides, dash]), of all its groups.
    pub fn told(&self, lit: &Lit) -> ([f64; 2], [f64; 2]) {
        let [a, b, c, d] = self.named.map(|k| lit[k]);
        ([a, b], [c, d])
    }
    /// All its groups by those four: one that has no name of its own as those aft.
    pub fn of(&self, (power, panels): ([f64; 2], [f64; 2])) -> Lit {
        let four = [power[0], power[1], panels[0], panels[1]];
        core::array::from_fn(|k| self.named.iter().position(|&n| n == k).map_or(power[1], |at| four[at]))
    }
    /// Each group as the light outside has it dimmed, so far flown.
    pub fn dimmed(&self, lit: Lit, outside: f64, flown: f64) -> Lit {
        self.by(lit, |n| n.dims(outside, flown))
    }
    /// How far up each group's light seems beside one parked there, of how far up it is.
    pub fn left(&self, levels: Lit, outside: f64, flown: f64) -> Lit {
        self.by(levels, |n| n.leaves(outside, flown))
    }
    /// Each with so much of what is white in it taken (`Switches::taken`).
    pub fn without(&self, mut lit: Lit, taken: f64) -> Lit {
        lit.iter_mut().zip(self.groups).for_each(|(l, g)| *l *= 1.0 - taken * g.white);
        lit
    }
    fn by(&self, mut of: Lit, f: impl Fn(Night) -> f64) -> Lit {
        of.iter_mut().zip(self.groups).for_each(|(l, g)| *l *= f(g.night));
        of
    }
    /// Whether any of its lamps overhead is to be brighter than it is.
    pub fn brightens(&self, now: &Lit, soon: &Lit) -> bool {
        (0..self.groups.len().min(GROUPS)).any(|k| self.groups[k].night != Night::Lowers && soon[k] > now[k])
    }
}
/// The same on either side.
pub const fn both([x, z, a, b]: Glow) -> [Glow; 2] {
    [[x, z, a, b], [-x, z, a, b]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::ALL;

    /// Every ship's is whole: its groups no more than there may be, each with lamps, all of them on the map and under its ceiling; its seats, its doors and its headlight on it.
    #[test]
    fn each_ship_has_its_plan() {
        for c in ALL {
            let (p, name) = (&c.spec().plan, c.spec().name);
            assert!(p.groups.iter().all(|g| (0.0..=1.0).contains(&g.white)) && p.groups.iter().any(|g| g.white > 0.0), "{name}: what is white of its lights");
            assert!(p.without([1.0; GROUPS], 0.0) == [1.0; GROUPS] && p.without([1.0; GROUPS], 0.9).iter().all(|l| *l > 0.09));
            assert!((1..=GROUPS).contains(&p.groups.len()) && p.groups.iter().map(|g| g.lamps.len()).sum::<usize>() <= LAMPS, "{name}: its groups");
            let on = |x: f64, z: f64| (p.spans[0][0]..p.spans[1][0]).contains(&x) && (p.spans[0][1]..p.spans[1][1]).contains(&z);
            for g in p.groups {
                assert!(!g.lamps.is_empty() && !g.glows.is_empty() && g.lamps.iter().all(|l| on(l.at[0], l.at[2])) && g.glows.iter().all(|q| on(q[0], q[1])), "{name}: {}", g.name);
            }
            assert!(p.doors.iter().all(|d| on(d.shut.0[0], d.shut.0[2]) && on(d.open.0[0], d.open.0[2])) && on(p.head.0[0], p.head.0[2]), "{name}: its doors, its headlight");
            assert!(c.seats().iter().all(|s| on(s.hips[0], s.hips[2])), "{name}: its seats");
            assert_eq!(p.told(&p.of(([0.4, 0.3], [0.2, 0.2]))), ([0.4, 0.3], [0.2, 0.2]), "{name}: those told by name");
            // (Each room's air told in that room.)
            assert!(p.air_at.iter().enumerate().all(|(k, q)| on(q[0], q[1]) && p.room_of(q[1]) == Some(k)), "{name}: its rooms' air");
            // (By day, on the ground, each group gives what it is set to.)
            assert_eq!(p.dimmed([1.0; GROUPS], 50_000.0, 1.0), [1.0; GROUPS], "{name}");
        }
    }
    /// The jumper's as its shaders had them before they were told by groups.
    #[test]
    fn the_jumpers_are_dimmed_as_they_were() {
        use crate::aboard::lamps::lamps_dimmed;
        let p = &crate::craft::Craft::Jumper.spec().plan;
        for (outside, flown) in [(50_000.0, 0.0), (300.0, 0.4), (0.01, 0.0), (0.01, 1.0)] {
            let now = p.told(&p.dimmed([0.9, 0.8, 0.7, 0.6, 0.0, 0.0], outside, flown));
            let was = lamps_dimmed([0.9, 0.8], Some([0.7, 0.6]), None, outside, flown);
            assert!([now.0, now.1].concat().iter().zip([was.0, was.1].concat()).all(|(a, b)| (a - b).abs() < 1e-12), "{now:?} {was:?}");
        }
    }
}
