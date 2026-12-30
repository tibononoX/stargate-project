//! What a look is taken of (`look.rs`): a thing by the gate or of a ship, its middle, its front, its size; and a place so far from it, on a side of it.
use forms::dhd::place::to_world;
use sim::craft::ALL;

use super::by_gate::stands;
use super::look::Side;
use super::things::{Thing, middle, named_thing};
use crate::flown::Flown;

/// A thing on the chart: its middle; which way its front is; how large it is, m.
pub(super) struct Stands {
    pub at: [f64; 3],
    pub front: [f64; 2],
    pub size: f64,
}
pub(super) fn thing(f: &Flown, name: &str) -> Result<Stands, String> {
    let want = name.to_lowercase();
    let whole = stands(f).into_iter().find(|(n, _)| n.to_lowercase().ends_with(&want));
    let named = named_thing(f, name)?;
    let at = whole.map_or_else(|| middle(f, name), |(_, at)| Ok(at))?;
    Ok(match named {
        Thing::Part(craft, _) => {
            let b = f.vessel(craft).ok_or(format!("{} is not here", craft.spec().name))?.0.flying.ship;
            let t = crate::boarding::parked_of(&b).turn;
            Stands { at, front: [t[6], t[8]], size: if whole.is_some() { b.shape().size[2] } else { 1.5 } }
        }
        Thing::Gate => Stands { at, front: [0.0, 1.0], size: 8.0 },
        Thing::Dhd | Thing::Dial(_) => {
            let p = forms::dhd::told::place_at(0.0);
            let [a, b] = [to_world(&p, [0.0; 3]), to_world(&p, [0.0, 0.0, 1.0])];
            Stands { at, front: [b[0] - a[0], b[2] - a[2]], size: 1.5 }
        }
    })
}
impl Stands {
    /// So far from its middle, on that side of it (none: before it, to its left), so many degrees more round it.
    pub fn from(&self, far: f64, side: Option<Side>, round: f64) -> [f64; 2] {
        let [x, z] = self.front.map(|v| v / self.front[0].hypot(self.front[1]).max(1e-9));
        // (Facing south, its left is the east.)
        let (front, left) = ([x, z], [z, -x]);
        let by: f64 = match side {
            Some(Side::Front) => 0.0,
            None => 45.0,
            Some(Side::Left) => 90.0,
            Some(Side::Behind) => 180.0,
            Some(Side::Right) => 270.0,
        };
        let (s, c) = (by + round).to_radians().sin_cos();
        [0, 1].map(|k| self.at[[0, 2][k]] + far * (front[k] * c + left[k] * s))
    }
}
/// Whether a name is of what stands by the gate of its world, and one is far from it.
pub(super) fn by_gate(f: &Flown, name: &str) -> bool {
    let name = name.to_lowercase();
    let there = !f.over.under.chart.at_gate && f.over.place().mapped.facts.which.body == world::other_world::Body::Gate;
    there && (["gate", "dhd"].iter().any(|n| name.ends_with(n)) || ALL.iter().any(|c| name.contains(&c.spec().name.to_lowercase())))
}

/// Whether what stands between (a ship, by its name) is the one the thing looked at is of.
pub(super) fn of_one_ship(f: &Flown, between: &str, name: &str) -> bool {
    let ship_of = |n: &str| if let Ok(Thing::Part(craft, _)) = named_thing(f, n) { Some(craft) } else { None };
    ALL.iter().any(|c| c.spec().name == between) && ship_of(between) == ship_of(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_is_seen_from_its_own_sides() {
        // (Facing south, +z: its left is the east, +x.)
        let s = Stands { at: [10.0, 2.0, 5.0], front: [0.0, 2.0], size: 3.0 };
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
        assert!(near(s.from(4.0, Some(Side::Front), 0.0), [10.0, 9.0]) && near(s.from(4.0, Some(Side::Left), 0.0), [14.0, 5.0]));
        assert!(near(s.from(4.0, Some(Side::Behind), 0.0), [10.0, 1.0]) && near(s.from(4.0, Some(Side::Left), 90.0), [10.0, 1.0]));
        let some = s.from(4.0, None, 0.0);
        assert!(some[0] > 12.0 && some[1] > 7.0, "its left front: {some:?}");
    }
}
