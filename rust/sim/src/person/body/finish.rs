//! His pose from his hold, what swings on him with it (today's `finish`).
use super::{Walker, follows as fl};
use crate::person::holds::Figure;
use crate::person::recorded::{Ease, Feet, Going, ease_from, eased_on, footed, going_from, jointed};
use crate::person::over::reaches::reached;
use crate::person::over::springs::dressed;
use base::sums::sqrt;
use crate::foot::{Mover, Solid};
use forms::person::math::{V3, add, add_k, chase, clamp, ease, least, length, most, scale, sub};
use forms::person::model::Model;
use forms::person::pose::{Clear, Hold, Posed, Spot, posed};
use forms::person::skeleton::{Sided, sided};

/// A foot this far from where it was going, m, has jumped.
const JUMPS: f64 = 0.25;
/// How fast a hand gives way to what is there.
const PUSHED: f64 = 26.0;
const ANKLES: [usize; 2] = [sided(Sided::Foot, 0), sided(Sided::Foot, 1)];

/// His feet where they hold, going over from another way of moving: the pose, each foot's hold, what is left of the ease.
fn held(w: &Walker, model: &Model, own: &Posed, mut eases: Option<Ease>, dt: f64, left: bool, under: &dyn Fn(f64, f64) -> f64) -> (Posed, [Option<crate::person::footing::Footing>; 2], Option<Ease>) {
    let size = model.size;
    let jumped = |p: &Posed| dt > 0.0 && w.goes.as_ref().is_some_and(|goes| (0..2).any(|side| length(sub(p.at[ANKLES[side]], add_k(w.pose.at[ANKLES[side]], goes.ankles[side], dt))) > JUMPS));
    let mut jumps = w.footings[0].is_none() && jumped(own);
    if !(dt > 0.0 && (left || eases.is_some() || w.footings[0].is_some() || jumps)) {
        return (*own, w.footings, eases);
    }
    let anew = || ease_from(&w.pose, w.goes.as_ref(), own, &Going { turns: None, hips: [w.last.vx * size, 0.0, w.last.vz * size], ankles: [[0.0; 3]; 2] }, dt);
    // (A foot suddenly needed elsewhere, as he lands or is stopped, goes there, rather than be there.)
    if jumps && !left {
        eases = Some(anew());
    }
    let top = |x: f64, z: f64, side: usize| {
        let f = &w.feet[side];
        if f.planted { (f.on.y + f.on.grade[0] * (x / size - f.on.x) + f.on.grade[1] * (z / size - f.on.z)) * size } else { under(x, z) }
    };
    let by = |side: usize| if w.feet[side].planted { [0.0; 3] } else { [w.last.vx * size, 0.0, w.last.vz * size] };
    // (A foot that stands is down at once.)
    let stands = [w.feet[0].planted, w.feet[1].planted];
    let step = |eases: Option<&Ease>, cut: bool| {
        let f = Feet {
            was: w.footings,
            shown: (&w.pose, w.goes.as_ref()),
            down: stands,
            goes: [by(0), by(1)],
            until: Some([if stands[0] { 0.0 } else { 0.05 }, if stands[1] { 0.0 } else { 0.05 }]),
            cut,
            top: &top,
            dt,
            carries: false,
            boots: false,
            still: w.manner.motion == Figure::Man && stands[0] && stands[1] && !w.moving && w.pace < 0.1,
            ups: None,
        };
        footed(model, own, eases, &f)
    };
    let mut f = step(eases.as_ref(), left || jumps);
    if !left && !jumps && jumped(&f.0) {
        jumps = true;
        f = step(eases.as_ref(), left || jumps);
    }
    // (Until each is where his gait has it.)
    let there = ANKLES.iter().all(|b| length(sub(f.0.at[*b], own.at[*b])) < 0.004);
    (f.0, if eases.is_none() && there { [None, None] } else { f.1.map(Some) }, eases)
}

/// What a place of a hand must move by to be clear of what stands round him (`blocks`; `m`, where he is): out of it on his side of it (today's
/// `clearOfWalls`). None: nothing near. (What is near is picked again at each place asked: no list is made.)
pub(super) fn clear_of_walls<'a>(blocks: &'a [Solid], m: &Mover) -> Option<impl Fn(V3) -> V3 + 'a> {
    let [mx, my, mz] = [m.x, m.y, m.z];
    let near = move |b: &&Solid| mx > b.x0 - 0.9 && mx < b.x1 + 0.9 && mz > b.z0 - 0.9 && mz < b.z1 + 0.9 && b.low.unwrap_or(-9.0) < my + 2.0 && !(if b.poly.is_some() { b.edge(mx, mz).within } else { mx > b.x0 && mx < b.x1 && mz > b.z0 && mz < b.z1 });
    if !blocks.iter().any(|b| near(&b)) {
        return None;
    }
    const OFF: f64 = 0.05;
    // (Gently in over its top, and no further than an arm gives.)
    let gently = |by: V3, way: V3, under: f64| add_k(by, way, ease(under / 0.12) * least(1.0, 0.3 / most(0.3, length(way))));
    Some(move |p: V3| {
        let mut by = [0.0; 3];
        for b in blocks.iter().filter(near) {
            let (x, z) = (p[0] + by[0], p[2] + by[2]);
            if b.poly.is_some() {
                // (A rock: out through its side nearest the hand, as far as its top there.)
                let e = b.edge(x, z);
                let under = b.top_near(x, z) + OFF - p[1];
                if (!e.within && (x - e.x).hypot(z - e.z) >= OFF) || under <= 0.0 {
                    continue;
                }
                by = gently(by, [e.x + e.nx * OFF - x, 0.0, e.z + e.nz * OFF - z], under);
                continue;
            }
            let under = b.top_of(z) + OFF - p[1];
            if x <= b.x0 - OFF || x >= b.x1 + OFF || z <= b.z0 - OFF || z >= b.z1 + OFF || under <= 0.0 || p[1] < b.low.unwrap_or(-9.0) - OFF {
                continue;
            }
            // (The side he is on: it doesn't change as his hand swings.)
            let (fx, fz) = (most(b.x0 - mx, mx - b.x1), most(b.z0 - mz, mz - b.z1));
            let way = if fx > fz { [(if mx < b.x0 { b.x0 - OFF } else { b.x1 + OFF }) - x, 0.0, 0.0] } else { [0.0, 0.0, (if mz < b.z0 { b.z0 - OFF } else { b.z1 + OFF }) - z] };
            by = gently(by, way, under);
        }
        by
    })
}

/// Today's `finish`; `w`: him with his steps made, his pose still the last one; `left`: he has just gone over from another way of moving;
/// `under`: the ground's height, m in the world; `clear`: what moves a hand clear of what stands round him (`clear_of_walls`).
#[allow(clippy::too_many_arguments)]
pub(super) fn finish(mut w: Walker, model: &Model, spot: Spot, hold: Hold, dt: f64, (quiet, left): (bool, bool), under: &dyn Fn(f64, f64) -> f64, clear: Option<Clear>) -> Walker {
    let was = w.pose.at[0];
    let slip: [f64; 3] = std::array::from_fn(|i| {
        w.follows[fl::SLIP[i]] = chase(w.follows[fl::SLIP[i]], 0.0, 13.0, dt);
        w.follows[fl::SLIP[i]].v
    });
    let mut pushed = w.pushed;
    let feet = [w.feet[0].at, w.feet[1].at];
    let had = w.pushed;
    let mut gently = |side: usize, push: V3| -> V3 {
        let p: [_; 3] = std::array::from_fn(|i| chase(had[side][i], push[i], PUSHED, dt));
        pushed[side] = p;
        [p[0].v, p[1].v, p[2].v]
    };
    let own = posed(model, Spot { x: spot.x + slip[0], y: spot.y + slip[1], z: spot.z + slip[2], ..spot }, &hold, &feet, clear, Some(&mut gently));
    let size = model.size;
    let eases = if left { Some(ease_from(&w.pose, w.goes.as_ref(), &own, &Going { turns: None, hips: [w.last.vx * size, 0.0, w.last.vz * size], ankles: [[0.0; 3]; 2] }, dt)) } else { eased_on(w.ease.as_ref(), dt) };
    let (mut pose, footings, eases) = held(&w, model, &own, eases, dt, left, under);
    // (The man standing, his legs as straight as he has them, wherever his feet came to rest: a millimetre is 7 degrees of a knee.)
    let stood = w.manner.motion == Figure::Man && !w.moving && w.pace < 0.1 && w.grounded && w.feet[0].planted && w.feet[1].planted;
    let spare = [0, 1].map(|side| {
        let (hip, ankle) = (pose.at[sided(Sided::UpperLeg, side)], pose.at[sided(Sided::Foot, side)]);
        let reach = length(model.offsets[sided(Sided::LowerLeg, side)]) + length(model.offsets[sided(Sided::Foot, side)]) - w.manner.bent * size;
        ankle[1] + sqrt(most(0.0, reach * reach - (hip[0] - ankle[0]) * (hip[0] - ankle[0]) - (hip[2] - ankle[2]) * (hip[2] - ankle[2]))) - hip[1]
    });
    w.follows[fl::TALLER] = chase(w.follows[fl::TALLER], if stood { clamp(least(spare[0], spare[1]), 0.0, 0.006) } else { 0.0 }, 12.0, dt);
    if w.follows[fl::TALLER].v > 1e-5 {
        pose = jointed(model, pose.turns, add(pose.at[0], [0.0, w.follows[fl::TALLER].v, 0.0]), Some([pose.at[ANKLES[0]], pose.at[ANKLES[1]]]));
    }
    let pose = w.reach.map_or(pose, |r| reached(model, &pose, &r));
    dressed(model, &pose, (&mut w.swings, &mut w.skin, &mut w.room), dt);
    Walker {
        at_rest: quiet && w.reach.is_none() && eases.is_none() && footings[0].is_none() && w.swings.calm,
        ease: eases,
        footings,
        goes: if dt > 0.0 { Some(going_from(&w.pose, &pose, dt)) } else { w.goes },
        hold,
        pushed,
        hips_v: if dt > 0.0 { scale(sub(pose.at[0], was), 1.0 / dt) } else { w.hips_v },
        pose,
        ..w
    }
}
