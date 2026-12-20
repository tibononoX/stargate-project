//! The vortex itself, its puffs, its body and its spray: what its program is told and its draw calls (today's `lib/glVortex.ts` `VortexBody`).
use super::super::WHEN;
use super::super::disc::{joined_at, melt_at};
use super::super::own::Own;
use super::super::plume::{CAP, PUFF_FLOATS, ROUGH, base_at, flux_at, place_boils, place_puffs, puffs_of, torn_at, turbulent_at, width_at};
use super::{BODY, Blend, By, Depth, Drawn, Mesh, Out, PUFF, Room, Sink, Step, TUFTS_OF_SPRAY, Target, least, most};
use crate::horizon::told::{HORIZON_RADIUS, Program};
use base::sums::length;

/// How deep its puffs' tufts are, of their radius, at the most frayed.
const TUFTS: f64 = 0.55;

/// The first `count` puffs put in order, the nearest to the eye first (from the gate's middle, m): today's `nearestFirst`, its distances kept in 32
/// bits, those as near as one another left as they were.
fn nearest_first(room: &mut Room, count: usize, [x, y, z]: [f64; 3]) {
    let (places, all, order) = (&mut room.places, &mut room.all, &mut room.order);
    all.clear();
    all.extend_from_slice(&places[..count * PUFF_FLOATS]);
    order.clear();
    order.extend(all.chunks_exact(PUFF_FLOATS).enumerate().map(|(i, p)| ((length([f64::from(p[0]) - x, f64::from(p[1]) - y, f64::from(p[2]) - z]) - f64::from(p[3])) as f32, i)));
    order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (to, (_, from)) in places.chunks_exact_mut(PUFF_FLOATS).zip(order.iter()) {
        to.copy_from_slice(&all[from * PUFF_FLOATS..(from + 1) * PUFF_FLOATS]);
    }
}

/// Its shape, `k` times as wide, and where it is (today's `VortexBody.shape`).
pub(super) fn shape(t: &mut Program, own: &Own, centre: f64, k: f64) {
    let p = &own.shape;
    t.f64s("u_shape", &[k * p.head, k * p.neck, p.lumps, 1.0 / p.lump_size]);
    t.f64s("u_lean", &[own.lean[0], own.lean[1], p.length, own.seed]);
    t.f64s("u_centre", &[centre]);
}
/// What the body's program is told of the vortex `ms` into its opening, out so far (today's `VortexBody.draw`, before its draw calls): how much
/// spray it has.
fn body_told(t: &mut Program, own: &Own, centre: f64, (ms, reach): (f64, f64), white: f64) -> f64 {
    let p = &own.shape;
    let wide = width_at(ms, &p.widths());
    let rough = turbulent_at(ms);
    let flux = flux_at(ms, p.length);
    // (Its body a little inside its puffs.)
    shape(t, own, centre, 0.94 * wide);
    t.f64s("u_look", &[p.streaks + 0.12 * rough, p.blue, p.frayed]);
    t.f64s("u_deep", &[least(1.0, 0.3 + 1.9 * (p.lumps * wide * wide + 0.8 * ROUGH * rough)), p.detail, melt_at(ms), joined_at(ms)]);
    t.f64s("u_fine", &[p.sparkle, p.fineness]);
    t.f64s("u_white", &[white]);
    t.f64s("u_cap", &[CAP * p.head_long * wide]);
    t.f64s("u_uneven", &[0.6 * p.uneven, 3.0 * p.foam_run * flux]);
    t.f64s("u_foam", &[p.foam_depth, p.foam_size, p.foam_blue, p.foam_light]);
    t.f64s("u_steel", &[p.foam_steel, p.foam_top, p.foam_soft, p.foam_front]);
    t.f64s("u_back", &[rough]);
    let torn = p.spiky * torn_at(ms, p.spiky_when) * least(1.0, reach / 2.0);
    t.f64s("u_spikes", &[1.8 * torn, p.spiky_size, p.spiky_lean, p.spiky_down]);
    let crests = p.crests * least(1.0, reach / 2.5);
    t.f64s("u_sides", &[crests, p.crests_size, p.crests_lean, p.crests_torn]);
    // (Leaning forward, it is their tips that end there. At 1, nothing ends them before its tip.)
    t.f64s("u_sidesEnd", &[p.crests_end * (reach + 0.5) - 0.6 * crests * most(0.0, p.crests_lean) * least(1.0, 4.0 * (1.0 - p.crests_end))]);
    t.f64s("u_sharp", &[p.spiky_sharp]);
    t.f64s("u_spiked", &[(0.5 * (ms - WHEN.burst)) / 1000.0]);
    t.f64s("u_torn", &[if torn > 0.0 { p.spiky_torn * (1.0 - p.spiky_sharp) } else { 0.0 }]);
    t.f64s("u_spray", &[p.spray_thick, p.spray_fine]);
    // (Coming, its edges are hardly frayed; going back, all of them.)
    let spray = p.spray * least(1.0, reach / 2.5) * (0.5 + 0.7 * rough);
    t.f64s("u_shell", &[0.0, spray]);
    let foot = base_at(p, wide, reach, HORIZON_RADIUS);
    t.f64s("u_base", &[foot.r, foot.long, p.base_curve]);
    t.f64s("u_melts", &[0.6 * p.base_blend * least(1.0, foot.long) * foot.based]);
    t.f64s("u_reach", &[most(0.02, reach - 0.08)]);
    t.f64s("u_flux", &[3.0 * p.flow * flux]);
    t.f64s("u_merge", &[p.merge, p.patches]);
    t.f64s("u_tufts", &[TUFTS * p.frayed * (1.0 - 0.6 * rough), (1.7 * most(0.0, ms - WHEN.back)) / 1000.0]);
    spray
}
/// Its layers drawn once: its puffs, its body, and its spray where it has some.
fn layers(t: &mut Program, state: Drawn, (ms, spray, count): (f64, f64, usize), sink: Sink) {
    t.f64s("u_shell", &[0.0, spray]);
    t.f64s("u_puffs", &[1.0]);
    sink(Step::Draw(Drawn { mesh: Mesh::Puffs, count: PUFF[0] * PUFF[1] * 6, instances: count, ..state }, &t.table));
    t.f64s("u_puffs", &[0.0]);
    sink(Step::Draw(Drawn { mesh: Mesh::Body, count: BODY[0] * BODY[1] * 6, ..state }, &t.table));
    if spray > 0.0 {
        t.f64s("u_shell", &[ms / 1000.0, spray]);
        sink(Step::Draw(Drawn { mesh: Mesh::Tufts, count: TUFTS_OF_SPRAY * 6, ..state }, &t.table));
    }
}
/// The vortex itself into its picture (today's `VortexBody.draw`): its puffs placed and handed over, then its layers twice.
pub(super) fn body_drawn(room: &mut Room, own: &Own, v: &Out, (centre, white, eye): (f64, f64, [f64; 3]), size: [usize; 2], sink: Sink) {
    if room.puffs.as_ref().is_none_or(|p| p.0 != v.vortex.at) {
        room.puffs = Some((v.vortex.at, puffs_of(own.seed)));
    }
    let spray = body_told(&mut room.body, own, centre, (v.ms, v.reach), white);
    let mut count = room.puffs.as_ref().map_or(0, |p| place_puffs(&p.1, own, v.ms, v.reach, &mut room.places));
    count += place_boils(own, v.ms, v.reach, HORIZON_RADIUS, &mut room.places, count, true);
    // (The nearest first: they hide the others, which are then not worked out.)
    nearest_first(room, count, [eye[0], eye[1] - centre, eye[2]]);
    sink(Step::Places(&room.places[..count * PUFF_FLOATS]));
    let state =
        Drawn { by: By::Vortex, target: Target::Samples, size, mesh: Mesh::Body, count: 0, instances: 0, colour: false, depth: Depth::Nearest, blend: Blend::Off, coverage: true };
    // Which of its layers shows at each place, then the colours of that one alone.
    room.body.f64s("u_pass", &[0.0]);
    layers(&mut room.body, state, (v.ms, spray, count), sink);
    room.body.f64s("u_pass", &[1.0]);
    layers(&mut room.body, Drawn { colour: true, depth: Depth::Same, coverage: false, ..state }, (v.ms, spray, count), sink);
}
