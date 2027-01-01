//! Where one is, for the screens: the world, its hour, the coordinates or in space; for the star map, its planet's chart, its system's seed and
//! the body whose pull holds one, the scene's moment, the level that fits.
use sim::clock::day_hours;
use world::moment::{At, Chart};
use world::other_world::{Body, Which, lat_lon_on_planet};

use crate::flown::Flown;

pub mod standing;

/// What lays the gate's world's ground on its ball in the star map (`Placed::ground_frame`).
pub fn ground_frame(p: &world::worlds::Placed) -> [f64; 9] {
    p.ground_frame()
}

/// The free camera is in space from so high, m.
pub const FREE_IN_SPACE: f64 = 100_000.0;
/// The level of the star map that fits where one is (`ui::MapLevel::fitting`).
pub fn fits(f: &Flown) -> ui::MapLevel {
    let ship = f.ship.as_ref().map(|s| &s.flying);
    let stands = f.seated && ship.is_some_and(|s| s.ship.touching);
    // (Aboard, the jumper's own say; the free camera, by its height.)
    let space = if f.seated || f.walks { ship.is_some_and(|s| s.aloft.is_some() || s.far.is_some()) } else { f.high() > FREE_IN_SPACE };
    ui::MapLevel::fitting(f.on_the_land() || stands, space)
}

/// The hour where one is, 0 to 24.
pub fn hour(f: &Flown) -> f64 {
    let place = f.over.place();
    let east = |up: [f64; 3]| lat_lon_on_planet(place.mapped.facts.seed, up)[1].to_degrees();
    hour_at(f, east(place.globe.to_map(f.at.up)), east(place.gate.place.up))
}
/// The hour at the gate, and as far again as one is east of it, degrees.
fn hour_at(f: &Flown, here: f64, gate: f64) -> f64 {
    (f.over.light.hour.heavens.hour + (here - gate) / 15.0).rem_euclid(24.0)
}

/// Where one is, its world, its system, as the screens tell them; `on` the world last named in its system, and the body the rules call it.
/// The world one is on, its body as its system has it, what it is called: made once a world.
pub type Named = (Which, Option<String>, String);
pub fn here_of(here_is: &mut ui::Here, on: &mut Option<Named>, f: &Flown, (dev, size): (Option<&mut crate::watched::Watch>, [u32; 2])) {
    let place = f.over.place();
    let facts = &place.mapped.facts;
    let seed = facts.seed;
    let here = lat_lon_on_planet(seed, place.globe.to_map(f.at.up)).map(f64::to_degrees);
    let gate = lat_lon_on_planet(seed, place.gate.place.up).map(f64::to_degrees);
    let in_space = f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some());
    here_is.hour = Some(hour_at(f, here[1], gate[1]));
    // (On foot, of the feet: the eye goes up with the map.)
    let high = f.walking.feet().filter(|_| f.walks && !f.seated).map_or_else(|| f.high(), |p| (p[1] - f.over.under.high).max(0.0));
    here_is.on = (!in_space).then_some([here[0], here[1], high]);
    // (The gate stands on its own world alone: elsewhere that place is only where one comes down.)
    let gated = facts.which.body == Body::Gate;
    let chart = ui::Chart {
        radius: f.over.radius() / 1000.0,
        day: day_hours(facts.env.day.minutes),
        gravity: facts.body.mass / (facts.body.radius * facts.body.radius),
        gate: gated.then_some(gate),
        here: (!in_space).then_some(here),
        high,
        ground: gated.then(|| ground_frame(f.over.place())),
    };
    let which = facts.which;
    if on.as_ref().is_none_or(|on| on.0 != which) {
        *on = Some(named_of(place));
    }
    here_is.world = on.as_ref().map(|o| o.2.clone()).unwrap_or_default();
    let book = here_is.map.as_mut().and_then(|m| m.book.take());
    let gate_world = rules::names::gate_world(which.seed);
    here_is.map = Some(ui::Map { world: gate_world, seed: which.seed, on: on.as_ref().and_then(|o| o.1.clone()), body: crate::placed::body_of(which), called: here_is.world.clone(), now: f.now(), chart: Some(chart), book, seen: ground_seen(f, size), grounds: Vec::new(), stands: Default::default() });
    here_is.dev = dev.map(|w| w.lines(f, (here, gate)));
}

/// A world, its body as its system has it, what it is called.
pub fn named_of(place: &world::worlds::Placed) -> Named {
    let facts = &place.mapped.facts;
    // (Named by its system, whatever its own land is seeded with.)
    let (which, seed) = (facts.which, facts.which.seed);
    let bodies = rules::bodies::system_bodies(&facts.system, &facts.home, which.seed);
    let id = match which.body {
        Body::Gate => Some(bodies.gate().id.clone()),
        Body::Planet(i) => facts.system.planets.get(usize::from(i)).map(|p| p.id.clone()),
        Body::Moon(m) => m.of(&bodies).map(|b| b.id.clone()),
    };
    let world = rules::names::gate_world(seed);
    let at = id.as_ref().and_then(|id| bodies.bodies.iter().position(|b| b.id == *id));
    let name = at.map_or_else(|| world.clone(), |i| rules::names::body(&bodies, &rules::names::star_of(seed), i, &world));
    (which, id, name)
}
/// The map's eye over the ground: a place of the chart on the window (px), if it is before it; the px a unit across is at a unit away.
fn on_window(e: &sim::rig::Eye, p: [f64; 3], (focal, [w, h]): (f64, [f64; 2])) -> Option<[f32; 2]> {
    let d: [f64; 3] = core::array::from_fn(|i| p[i] - e.at[i]);
    let [right, up, ahead] = axes(e);
    let z = dot3(d, ahead);
    (z > 0.1).then(|| [(w / 2.0 + focal * dot3(d, right) / z) as f32, (h / 2.0 - focal * dot3(d, up) / z) as f32])
}
/// A place far out of the map's view brought nearer along the way to it, still out of it: one thousands of km off would be behind an eye that does not look straight down, and is still to be
/// told at the view's edge, the way it lies. `feet`: how high one stands.
fn brought_near(e: &sim::rig::Eye, p: [f64; 3], feet: f64) -> [f64; 3] {
    let (x, z) = (p[0] - e.at[0], p[2] - e.at[2]);
    let k = OUT * (e.at[1] - feet).max(50.0) / x.hypot(z);
    if k >= 1.0 { p } else { [e.at[0] + x * k, feet, e.at[2] + z * k] }
}
/// So many times as far as the eye is high is out of the map's view on any side.
const OUT: f64 = 3.0;
/// Its right, its up and where it looks, on the chart.
fn axes(e: &sim::rig::Eye) -> [[f64; 3]; 3] {
    let [sy, cy, sp, cp] = [e.yaw.sin(), e.yaw.cos(), e.pitch.sin(), e.pitch.cos()];
    [[cy, 0.0, -sy], [-sy * sp, cp, -cy * sp], [-sy * cp, -sp, -cy * cp]]
}
/// The way looked along from the map's eye through a place of the window (px): from the planet's middle, m, and a unit way. None: not up at the map.
pub fn looked_along(f: &Flown, [x, y]: [f32; 2], size: [u32; 2]) -> Option<([f64; 3], [f64; 3])> {
    let (e, ..) = f.walking.map_eye?;
    let focal = f64::from(size[0]) / (2.0 * f64::from(f.wide()));
    let [right, up, ahead] = axes(&e);
    let (a, b) = ((f64::from(x) - f64::from(size[0]) / 2.0) / focal, (f64::from(size[1]) / 2.0 - f64::from(y)) / focal);
    let d: [f64; 3] = core::array::from_fn(|k| ahead[k] + a * right[k] + b * up[k]);
    let (chart, r) = (&f.over.under.chart, f.over.radius());
    let over = chart.way([e.at[0], e.at[2]], r);
    let frame = chart.frame(over);
    Some((over.map(|v| v * (r + e.at[1])), unit(core::array::from_fn(|c| (0..3).map(|k| frame[k][c] * d[k]).sum()))))
}

/// The ground's view as the game drew it: where the gate is on the window (today's mapLevels.ts `onScreen`, px), the view moved off him, how high
/// he is over the sea. None: not up at the map.
fn ground_seen(f: &Flown, size: [u32; 2]) -> Option<ui::ground::Seen> {
    let (e, _, gate) = f.walking.map_eye?;
    let focal = f64::from(size[0]) / (2.0 * f64::from(f.wide()));
    let by = (focal, size.map(f64::from));
    let gated = f.over.place().mapped.facts.which.body == Body::Gate;
    let feet = f.walking.feet().map_or(f.at.y, |p| p[1]);
    let bright = |p: [f64; 3]| on_window(&e, brought_near(&e, p, feet), by);
    let gate = bright(gate).filter(|_| gated);
    let you = f.walking.feet().filter(|_| f.walks).and_then(|p| on_window(&e, p, by));
    let r = f.over.radius();
    let there = |n: &crate::placed::Near| {
        let [x, z] = f.over.under.chart.flat(n.way, r);
        // (One far off is still told, the way it lies: the one gone to is kept at the view's edge.)
        Some((n.id, bright([x, n.high + n.over, z])?))
    };
    let marks = f.placed.near.iter().filter_map(there).collect();
    let (ships, sights) = standing::seen(f, bright, |p| on_window(&e, p, by));
    Some(ui::ground::Seen { you, gate, marks, ships, sights, panned: f.walking.is_panned(), sea: f.over.under.sea().map(|s| feet - s) })
}

/// The compass on foot: where the view looks, degrees from the north, the way of where one goes now and how far along the ground (today's mapLevels.ts
/// `lookAt`, `bearingOf`, `wayTowards`; the planet turns about the map's up).
pub fn compass_of(f: &Flown) -> Option<ui::ground::Compass> {
    let at = f.walking.drawn.filter(|_| f.walks && !f.seated)?;
    let place = f.over.place();
    let way = unit(place.globe.to_map(at.up));
    let bearing = |to: [f64; 3]| {
        let there = unit(place.globe.to_map(to));
        let along: [f64; 3] = core::array::from_fn(|i| there[i] - way[i] * dot3(way, there));
        bearing_of(way, along, [0.0, 1.0, 0.0])
    };
    let to = f.placed.going.at.map(|a| ui::ground::Pointed { bearing: bearing(a.at), far: a.far, rise: a.rise, sign: a.sign });
    Some(ui::ground::Compass { heading: heading(f, &at), to, beside: f.beside(bearing) })
}
/// The compass's way an eye there looks along the ground, degrees from the north, 90 the east.
pub fn heading(f: &Flown, at: &At) -> f64 {
    let place = f.over.place();
    heading_on(&f.over.under.chart, |v| place.globe.to_map(v), at)
}
/// So on a chart: an eye's yaw is told by the axes of the chart the land lies on now, not the gate's (ticket 200: laid anew a few times on the way, they
/// are turned from the gate's, and the compass was as far out).
fn heading_on(chart: &Chart, to_map: impl Fn([f64; 3]) -> [f64; 3], at: &At) -> f64 {
    let frame = chart.frame(at.up);
    let looks: [f64; 3] = core::array::from_fn(|i| -at.yaw.sin() * frame[0][i] - at.yaw.cos() * frame[2][i]);
    bearing_of(unit(to_map(at.up)), to_map(looks), [0.0, 1.0, 0.0])
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = length3(a);
    if l == 0.0 { a } else { a.map(|v| v / l) }
}
/// How far round from the north a direction goes along the ground at `way`, degrees, 0 to 360, 90 the east (mapLevels.ts `bearingOf`, `northAt`).
fn bearing_of(way: [f64; 3], dir: [f64; 3], axis: [f64; 3]) -> f64 {
    let k = dot3(way, axis);
    let n: [f64; 3] = core::array::from_fn(|i| axis[i] - way[i] * k);
    // (At a pole every way is south, or north: one picked.)
    let n = if length3(n) < 1e-9 { unit(cross3(way, [1.0, 0.0, 0.0])) } else { unit(n) };
    let e = cross3(n, way);
    (dot3(dir, e).atan2(dot3(dir, n)).to_degrees() + 360.0) % 360.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearings_as_today_s() {
        // (On the equator, under the planet's turning about y: the north up the axis, the east the way it turns.)
        let way = [1.0, 0.0, 0.0];
        let axis = [0.0, 1.0, 0.0];
        assert!((bearing_of(way, [0.0, 1.0, 0.0], axis) - 0.0).abs() < 1e-9);
        assert!((bearing_of(way, cross3([0.0, 1.0, 0.0], way), axis) - 90.0).abs() < 1e-9);
        assert!((bearing_of(way, [0.0, -1.0, 0.0], axis) - 180.0).abs() < 1e-9);
    }

    /// What is on the window under a place is looked along through it: a place of the chart there and back.
    #[test]
    fn the_window_and_the_way_through_it_agree() {
        let e = sim::rig::Eye { at: [10.0, 900.0, -40.0], yaw: 0.7, pitch: 1.1, roll: 0.0 };
        let (focal, size, p) = (800.0, [1920.0, 1080.0], [-300.0, 20.0, -420.0]);
        let [x, y] = on_window(&e, p, (focal, size)).expect("before it").map(f64::from);
        let [right, up, ahead] = axes(&e);
        let (a, b) = ((x - size[0] / 2.0) / focal, (size[1] / 2.0 - y) / focal);
        let d = unit(core::array::from_fn(|k| ahead[k] + a * right[k] + b * up[k]));
        let to = unit(core::array::from_fn(|k| p[k] - e.at[k]));
        assert!((dot3(d, to) - 1.0).abs() < 1e-9, "{d:?} {to:?}");
    }

    /// A ship on the other side of the world is told at the map's edge, the way it lies, wherever that is; one in view is where it is.
    #[test]
    fn what_is_far_off_lies_out_of_the_map_s_view_its_own_way() {
        let e = sim::rig::Eye { at: [0.0, 1000.0, 0.0], yaw: 0.0, pitch: 1.45, roll: 0.0 };
        let by = (800.0, [1600.0, 900.0]);
        use std::f64::consts::{FRAC_PI_6, PI, TAU};
        for a in (0..12).map(|k| f64::from(k) * FRAC_PI_6) {
            let p = [1.6e7 * a.sin(), 300.0, -1.6e7 * a.cos()];
            let [x, y] = on_window(&e, brought_near(&e, p, 100.0), by).expect("before the eye");
            let (x, y) = (f64::from(x) - 800.0, f64::from(y) - 450.0);
            assert!(x.abs() > 800.0 || y.abs() > 450.0, "at {a}: {x} {y} in the view");
            assert!(((x.atan2(-y) - a + PI).rem_euclid(TAU) - PI).abs() < 0.3, "at {a}: {x} {y}");
        }
        assert_eq!(brought_near(&e, [50.0, 120.0, 20.0], 100.0), [50.0, 120.0, 20.0]);
    }

    /// An eye goes round the world by far places, its chart laid anew at each: the compass tells the same way just before and just after.
    #[test]
    fn the_compass_holds_as_the_land_s_chart_is_laid_anew() {
        const R: f64 = 6.0e6;
        // (Its poles a quarter round from the gate.)
        let to_map = |v: [f64; 3]| [v[0], v[2], -v[1]];
        let (mut chart, mut laid) = (Chart::default(), 0);
        let mut at = At { up: [0.0, 1.0, 0.0], y: 100.0, yaw: 0.7, pitch: 0.0, roll: 0.0 };
        for (x, z) in [(0.6, 0.1), (0.5, 0.9), (-0.7, 0.8), (-0.4, -0.6), (0.3, -0.2), (0.6, 0.1)] {
            at.up = unit([x, 1.0, z]);
            let before = heading_on(&chart, to_map, &at);
            laid += usize::from(chart.follow(&mut at, R));
            let after = heading_on(&chart, to_map, &at);
            assert!((before - after + 540.0).rem_euclid(360.0) - 180.0 < 1e-6, "at {x}, {z}: {before} before, {after} after");
            assert!((after - before + 540.0).rem_euclid(360.0) - 180.0 < 1e-6, "at {x}, {z}: {before} before, {after} after");
        }
        assert_eq!(laid, 6);
    }
}
