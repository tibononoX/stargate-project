//! What the ship points at, gone to by one key (docs/rust-plan/16-flying-better.md; the owner, 2027-01-01: "when pointing the ship to something and pressing that binding, it selects
//! it"): of the bodies, the gate, one's own marks and the places its glass tells of, the one nearest its nose. What is to be a target later is one more kind of thing among them.
use sim::space::Which as Key;
use sim::views::ways_in;

use super::{V3, between};
use crate::displays::go::Of;
use crate::flown::Flown;
use crate::hud_places::{NEAR, Pointed, hidden, told_within};
use crate::hud_space::beyond;

/// So far off its nose at the most, radians; a body's own ground under its nose counts as so far off, so that what stands on it is chosen before it.
const CONE: f64 = 0.15;
const GROUND: f64 = 0.04;
/// In a world's air, a body seen smaller than this, radians from its middle to its edge, is a star among the others.
const SMALL: f64 = 0.001;

fn off(a: V3, b: V3) -> V3 {
    core::array::from_fn(|k| a[k] - b[k])
}
/// The one a nose (a unit way) points at the nearest, of some things: where each is from it, m, and how big round.
fn pointed<T>(nose: V3, all: impl Iterator<Item = (T, V3, f64)>) -> Option<T> {
    let one = |(of, e, radius): (T, V3, f64)| {
        let far = base::sums::length(e).max(1e-9);
        let middle = between(e.map(|c| c / far), nose, 1.0);
        let seen = (radius / far).min(1.0).asin();
        let least = middle.min((middle - seen).max(0.0) + GROUND);
        ((middle - seen).max(0.0) < CONE).then_some((of, least))
    };
    all.filter_map(one).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
}

impl Flown {
    /// What the ship one flies points at, as its list names it; none, nothing there.
    fn ahead(&self) -> Option<Of> {
        let p = self.ship.as_ref().filter(|_| self.pilots())?;
        let (r, under, f) = (self.over.radius(), &self.over.under, &p.flying);
        // (Where it is from the planet's middle and its nose's way, not the eye's: seen from outside, that is behind it.)
        let (at, nose) = f.aloft.as_ref().map_or_else(
            || {
                let up = under.chart.way([f.ship.at[0], f.ship.at[2]], r);
                let (axes, n) = (under.chart.frame(up), ways_in(f.ship.q)[2]);
                (up.map(|c| c * (r + f.ship.at[1])), core::array::from_fn(|c| axes[0][c] * n[0] + axes[1][c] * n[1] + axes[2][c] * n[2]))
            },
            |a| (a.p, ways_in(a.q)[2]),
        );
        let (space, bodies) = (p.mode().out(), p.bodies());
        let low = (r - 1.0).min(base::sums::length(at) - 1.0);
        let seen = |q: V3| !beyond(at, q, low) && !hidden(bodies, at, q);
        let sky = bodies.iter().filter_map(|b| {
            let there = if b.key == Key::Home { space } else { (space || b.radius > SMALL * base::sums::length(off(b.at, at))) && seen(b.at) };
            b.id.filter(|_| there).map(|id| (Of::Body(id), off(b.at, at), b.radius))
        });
        let place = self.over.place();
        let gate = crate::hud_modes::has_gate(place).then(|| (Of::Gate, place.globe.from_map(place.gate.place.up).map(|v| v * r)));
        let marks = self.hud.displays.go.marks.iter().map(|m| (Of::Mark(m.id), m.at));
        let sights = self.hud.modes.places.list.iter().enumerate().filter(|(_, q)| q.there);
        let sights = sights.map(|(k, q)| (k, q, q.way.map(|v| v * (r + q.high)))).filter(|(_, q, to)| base::sums::length(off(*to, at)) < told_within(q));
        let land = gate.into_iter().chain(marks.filter(|m| base::sums::length(off(m.1, at)) < NEAR)).chain(sights.map(|(k, _, to)| (Of::Place(k), to)));
        pointed(nose, sky.chain(land.filter(|l| seen(l.1)).map(|(of, to)| (of, off(to, at), 0.0))))
    }
    /// Its glass told what its key would pick: marked a little more than the rest. Gone to already, it has a mark of its own.
    pub(in crate::placed) fn ahead_told(&mut self) {
        let go = &self.hud.displays.go;
        let to = if self.hud.up { self.ahead() } else { None }.filter(|of| go.picked != Some(*of)).and_then(|of| match of {
            Of::Gate => Some(Pointed::Gate),
            Of::Body(i) => Some(Pointed::Body(i)),
            Of::Place(k) => Some(Pointed::Place(k)),
            Of::Mark(id) => go.marks.iter().find(|m| m.id == id).map(|m| Pointed::Mark(m.at, m.name)),
            Of::Spot | Of::Type(_) => None,
        });
        self.hud.modes.places.points(to);
    }
    /// Its key pressed: that gone to; gone to already, no more. Nothing there, nothing changes.
    pub(in crate::placed) fn goes_ahead(&mut self) {
        if let Some(of) = self.ahead() {
            self.list_goes(Some(of).filter(|_| self.hud.displays.go.picked != Some(of)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is nearest its nose, none far off it; a body its nose is on, but what stands on that before it.
    #[test]
    fn what_the_nose_points_at_is_chosen() {
        let nose = [0.0, 0.0, 1.0];
        let at = |degrees: f64, far: f64| [far * degrees.to_radians().sin(), 0.0, far * degrees.to_radians().cos()];
        let of = |all: &[(u8, V3, f64)]| pointed(nose, all.iter().copied());
        assert_eq!(of(&[(1, at(6.0, 1e9), 1e6), (2, at(-3.0, 1e12), 1e6), (3, at(0.0, -1e9), 1e6)]), Some(2), "the nearest its nose, however far; none behind");
        assert_eq!(of(&[(1, at(20.0, 1e9), 1e6)]), None, "too far off its nose");
        // (A planet that fills the view, its nose on it well off its middle; a gate on it.)
        let planet = (1, at(35.0, 9e6), 6.4e6);
        assert_eq!(of(&[planet]), Some(1));
        assert_eq!(of(&[planet, (2, at(1.5, 4e6), 0.0)]), Some(2));
        assert_eq!(of(&[planet, (2, at(8.0, 4e6), 0.0)]), Some(1));
    }
}
