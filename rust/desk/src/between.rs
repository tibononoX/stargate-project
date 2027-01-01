//! The plain things that stand near the ear and hide what is behind them, for the sound (docs/systems/the-lands-voices.md): the gate, its DHD, the
//! jumper, the boulders. Asked twice a second.
use base::glam::Vec3;
use sim::horizon::told::HORIZON_RADIUS;
use sound::hides::Thing;

use crate::flown::Flown;

/// m: farther, none is told; a boulder of less than so much of radius neither.
const NEAR: f64 = 30.0;
const GREAT: f64 = 0.7;
/// The DHD's half sizes, m, across, up and deep.
pub const DHD: Vec3 = Vec3::new(0.6, 0.55, 0.5);
/// A ship's half sizes, m, across, up and along.
pub fn hull_of(craft: sim::craft::Craft) -> Vec3 {
    Vec3::from(craft.shape().size.map(|v| 0.5 * v as f32))
}
/// The jumper's.
pub fn hull() -> Vec3 {
    hull_of(sim::craft::Craft::Jumper)
}

/// Each of them near an ear at a place of the chart, m east, up and north of it.
pub fn things(f: &Flown, ear: [f64; 3], each: &mut dyn FnMut(Thing)) {
    things_in(f, ear, NEAR, each);
}
/// The same, so near, m.
pub fn things_in(f: &Flown, ear: [f64; 3], within: f64, each: &mut dyn FnMut(Thing)) {
    // (The chart's x is east, its z south.)
    let way = |x: f64, y: f64, z: f64| Vec3::new(x as f32, y as f32, -z as f32);
    let from = |[x, y, z]: [f64; 3]| way(x - ear[0], y - ear[1], z - ear[2]);
    let near = |at: [f64; 3]| (at[0] - ear[0]).hypot(at[2] - ear[2]) < within;
    if let Some(g) = f.gated.as_ref().filter(|_| near([0.0; 3])) {
        // (Its wormhole or its iris fills its hole.)
        let filled = g.dialled.as_ref().is_some_and(|d| {
            let iris = d.machine.gate(d.here).and_then(|s| s.iris).is_some_and(|i| i.closed);
            iris || d.moves.and_then(|m| m.wormhole).is_some()
        });
        each(Thing::Hoop(from([0.0, g.horizon.centre(), 0.0]), Vec3::Z, forms::gate::layout::RADIUS as f32, if filled { 0.0 } else { HORIZON_RADIUS as f32 }));
        if let Some(high) = g.dhd_high {
            let d = forms::dhd::told::place_at(high);
            let (s, c) = d.turn.sin_cos();
            each(Thing::Box(from([d.x, d.y + f64::from(DHD.y), d.z]), [way(c, 0.0, -s), Vec3::Y, way(s, 0.0, c)], DHD));
        }
    }
    if let Some(p) = &f.ship {
        let b = &p.flying.ship;
        let r = sim::ship::matrix_of(b.q);
        if near(b.at) {
            each(Thing::Box(from(b.at), [way(r[0], r[1], r[2]), way(r[3], r[4], r[5]), way(r[6], r[7], r[8])], hull_of(b.craft)));
        }
    }
    let lying = f.forest.things();
    let place = f.over.place();
    let (big, _) = lying.big(place, &f.over.under.chart);
    for (t, ([x, z], _)) in big.filter(|(t, _)| forms::things::stone_of(t.kind).is_some()) {
        let Some(ball) = lying.ball(t.kind) else { continue };
        let radius = ball.radius * t.size;
        if radius > GREAT && near([x, 0.0, z]) {
            each(Thing::Ball(from([x, t.foot + ball.centre[1] * t.size, z]), radius as f32));
        }
    }
}
