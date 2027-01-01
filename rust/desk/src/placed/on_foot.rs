//! One's own places on foot (docs/rust-plan/31-the-maps/05-marks.md): one made by looking at it, and those the compass has beside where one goes, the gate among them:
//! the way back. Nothing of them in the view itself: "use the compass" (the owner, 2026-12-29).
use base::glam::Vec3;
use sim::places::store::Mark;
use sim::places::{Place, Spot, V3, between};
use sim::way::What;
use sound::hides::Thing;
use ui::going::Sign;
use ui::ground::{Beside, KEPT};

use super::destined::stands_at;
use super::looked::There;
use super::{lat_lon, way_at};
use crate::displays::point::Ray;
use crate::flown::Flown;
use crate::resume::named;

/// What was just marked by looking (none: nothing was there to mark) is told for so long, s.
pub const SAID: f64 = 8.0;
/// What stands so near, m, stops the look: a tree, a boulder, the gate, a ship. Farther, a tree is a few pixels wide and the land behind it is what is looked at.
const STANDS: f64 = 300.0;
const TREES: f64 = 50.0;
/// Between two places of the look where a tree is asked for, m; how near it a trunk is met; the least tree.
const STEP: f64 = 0.8;
const TRUNK: f64 = 0.5;
const TREE: f64 = 2.0;
/// Nearer the gate than this, m, it is seen: the compass has no need of it.
const BY_GATE: f64 = 25.0;

/// How far along a way (a unit, from the eye) a thing is met, its middle told from the eye; none: it is not, or the eye is in it.
fn met(t: &Thing, way: Vec3) -> Option<f32> {
    let far = match t {
        Thing::Ball(c, r) => {
            let along = c.dot(way);
            let left = r * r - (c.length_squared() - along * along);
            (left > 0.0).then(|| along - left.sqrt())?
        }
        Thing::Box(c, axes, half) => {
            let (mut comes, mut goes) = (f32::NEG_INFINITY, f32::INFINITY);
            for (axis, half) in axes.iter().zip(half.to_array()) {
                let (off, v) = (c.dot(*axis), way.dot(*axis));
                if v.abs() < 1e-6 {
                    if off.abs() > half {
                        return None;
                    }
                    continue;
                }
                let (a, b) = ((off - half) / v, (off + half) / v);
                (comes, goes) = (comes.max(a.min(b)), goes.min(a.max(b)));
            }
            (comes <= goes).then_some(comes)?
        }
        Thing::Hoop(c, faces, r, hole) => {
            let v = way.dot(*faces);
            let far = c.dot(*faces) / if v.abs() < 1e-6 { return None } else { v };
            let off = (way * far - *c).length();
            (off <= *r && off >= *hole).then_some(far)?
        }
    };
    (far > 0.0).then_some(far)
}

impl Flown {
    /// The key that marks what one looks at, pressed on foot; and how long the last one made so has been told.
    pub(super) fn marks_looked_at(&mut self) {
        if let Some(said) = &mut self.placed.said {
            said.1 += self.when.since;
        }
        self.placed.said.take_if(|s| s.1 >= SAID);
        let asked = core::mem::take(&mut self.controls.marks);
        if !asked || !self.walks || self.seated || self.walking.is_aboard() || self.trip.covers() || self.crossing.within || self.walking.map_eye.is_some() {
            return;
        }
        let place = &self.over.under.place;
        let body = crate::whereabouts::named_of(place).2;
        // (In a cave what is looked at is its walls, which are on no map: where he stands is marked, as far under the land as he is.)
        if let Some(feet) = self.walking.feet().filter(|_| self.walking.hollows.within()) {
            let [lat, lon] = lat_lon(place, stands_at(self));
            if let Some(world) = Place::world(&named(place.mapped.facts.which)) {
                let id = self.placed.make(world.on(lat, lon, feet[1] - self.over.under.high), ("cave", &body));
                self.placed.said = Some((Some(id), 0.0));
            }
            return;
        }
        let Some((ray, stops)) = self.look() else { return };
        let place = place.clone();
        self.placed.marks_at.push_back((place, There::Look(ray, stops), body));
    }
    /// The way he looks, from his own head on (seen from behind, nothing at his back is met); how far along it something stands.
    fn look(&self) -> Option<(Ray, Option<f64>)> {
        let at = self.walking.drawn?;
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let way = [-at.yaw.sin() * at.pitch.cos(), -at.pitch.sin(), -at.yaw.cos() * at.pitch.cos()];
        let on_chart = |a: &world::moment::At| {
            let [x, z] = chart.flat(a.up, r);
            [x, a.y, z]
        };
        let (eye, own) = (on_chart(&at), on_chart(&self.at));
        let skips = (0..3).map(|k| (own[k] - eye[k]) * way[k]).sum::<f64>().max(0.0);
        let from: V3 = core::array::from_fn(|k| eye[k] + way[k] * skips);
        let mut stops = f64::INFINITY;
        let ahead = Vec3::new(way[0] as f32, way[1] as f32, -way[2] as f32);
        crate::between::things_in(self, from, STANDS, &mut |t| stops = met(&t, ahead).map_or(stops, |far| stops.min(f64::from(far))));
        let mut far = STEP;
        while far < stops.min(TREES) {
            let [x, y, z] = core::array::from_fn(|k| from[k] + way[k] * far);
            if let Some(Some((foot, high))) = self.forest().stands_near(self.over.place(), chart, [x, z], (TRUNK, TREE))
                && y > foot[1] - 0.5
                && y < foot[1] + high
            {
                stops = far;
            }
            far += STEP;
        }
        let frame = chart.frame(chart.way([from[0], from[2]], r));
        let up = chart.way([from[0], from[2]], r);
        let ray = (up.map(|v| v * (r + from[1])), core::array::from_fn(|c| (0..3).map(|k| frame[k][c] * way[k]).sum()));
        Some((ray, stops.is_finite().then_some(stops)))
    }
    /// What the compass has beside where one goes: the gate, the mark just made, then the nearest of those one chose. `bearing`: of a way from the planet's middle.
    pub(crate) fn beside(&self, bearing: impl Fn(V3) -> f64) -> [Option<Beside>; KEPT] {
        let mut kept = [None; KEPT];
        let (place, r, here) = (self.over.place(), self.over.radius(), stands_at(self));
        let to = self.placed.marks.to.as_ref().map(|to| to.what);
        let gone_to = self.placed.going.at.map(|a| a.sign);
        let far = between([0.0, 1.0, 0.0], here, r);
        if self.gated.is_some() && self.placed.body.is_empty() && far > BY_GATE && gone_to != Some(Sign::Gate) {
            kept[0] = Some(Beside { id: None, bearing: bearing([0.0, 1.0, 0.0]), far, sign: Sign::Gate });
        }
        let which = place.mapped.facts.which;
        let marks = &self.placed.marks;
        let just = self.placed.said.and_then(|s| s.0);
        let told = |m: &Mark| {
            let Some(Spot::On { lat, lon, .. }) = m.place.spot.filter(|_| to != Some(What::Mark(m.id))) else { return None };
            let way = way_at(place, [lat, lon]);
            Some(Beside { id: Some(m.id), bearing: bearing(way), far: between(way, here, r), sign: Sign::Mark(m.icon) })
        };
        // (The one just made has its own place: however far it is, and however many are nearer.)
        kept[1] = just.and_then(|id| marks.get(id)).and_then(told);
        for m in marks.shown_on(sim::places::Key::Gate(which.seed), &self.placed.body).filter(|m| just != Some(m.id)) {
            if let Some(one) = told(m) {
                put_in(&mut kept[2..], one);
            }
        }
        kept
    }
}
/// One more among the nearest, in their order; the farthest falls out where there is no room.
fn put_in(kept: &mut [Option<Beside>], one: Beside) {
    let mut one = Some(one);
    for k in kept {
        if one.is_some_and(|o| k.is_none_or(|k| o.far < k.far)) {
            core::mem::swap(k, &mut one);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of more marks than the compass has room for, the nearest are kept, in their order.
    #[test]
    fn the_nearest_marks_are_kept() {
        let mut kept = [None; 3];
        for far in [50.0, 10.0, 40.0, 20.0, 30.0, 60.0] {
            put_in(&mut kept, Beside { id: None, bearing: 0.0, far, sign: Sign::Gate });
        }
        assert_eq!(kept.map(|k| k.map(|k| k.far)), [Some(10.0), Some(20.0), Some(30.0)]);
    }
    /// A look stops at what stands in its way, goes through the gate's ring where nothing fills it, and is not stopped by what it is in.
    #[test]
    fn a_look_stops_at_what_stands_in_its_way() {
        let ahead = Vec3::Z;
        let hull = |z: f32| Thing::Box(Vec3::new(0.0, 0.0, z), [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(2.0, 1.0, 4.0));
        let gate = |x: f32, hole: f32| Thing::Hoop(Vec3::new(x, 0.0, 20.0), Vec3::Z, 3.4, hole);
        assert_eq!(met(&hull(10.0), ahead), Some(6.0));
        assert_eq!([met(&hull(1.0), ahead), met(&hull(-10.0), ahead), met(&hull(10.0), Vec3::X)], [None; 3], "in it, behind, aside");
        assert_eq!([met(&gate(0.0, 2.6), ahead), met(&gate(3.0, 2.6), ahead), met(&gate(0.0, 0.0), ahead)], [None, Some(20.0), Some(20.0)]);
        assert_eq!(met(&Thing::Ball(Vec3::new(0.0, 0.0, 9.0), 2.0), ahead), Some(7.0));
        assert_eq!(met(&Thing::Ball(Vec3::new(3.0, 0.0, 9.0), 2.0), ahead), None);
    }
}
