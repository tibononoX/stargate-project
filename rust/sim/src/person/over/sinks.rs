//! No higher than his legs reach.
use crate::person::body::follows as fl;
use crate::person::body::steps::Frame;
use crate::person::feet::{BODY, LEG, REACHES, too_high, ways};
use base::sums::sin;
use forms::person::math::{ease, least, mix, most};
use forms::person::pose::Hold;

/// No higher than his legs reach: a foot on the ground stays on it.
pub(super) fn sinks(him: &mut Frame<'_>, hold: Hold) -> Hold {
    let going = him.going;
    let (m, manner) = (him.m, him.w.manner);
    let mut need: f64 = 0.0;
    if m.grounded {
        let way = ways(him.s.hips_face);
        for (i, f) in him.s.feet.iter().enumerate() {
            let s = if i == 1 { -1.0 } else { 1.0 };
            // (The hip of the side that tips down is lower.)
            let hip = [m.x + way.lx * (s * BODY.hip + hold.aside) + way.fx * hold.ahead, him.a.level + hold.up + sin(hold.hips[2]) * s * BODY.hip, m.z + way.lz * (s * BODY.hip + hold.aside) + way.fz * hold.ahead];
            // (One about to come down takes him down with it.)
            need = most(need, too_high(hip, [f.at.x, f.at.y, f.at.z], mix(LEG - BODY.ankle - manner.bent, REACHES, going)) * if f.planted { 1.0 } else { ease((f.u - 0.45) / 0.5) });
        }
    }
    let rate = if need > him.follows[fl::SINK].v { 34.0 } else if m.grounded { 10.0 } else { 16.0 };
    let sink = him.follow(fl::SINK, least(0.5, need), rate);
    Hold { up: hold.up - sink, ..hold }
}
