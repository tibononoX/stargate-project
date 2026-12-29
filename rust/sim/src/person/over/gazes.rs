//! Where he looks.
use super::plus;
use crate::person::body::follows as fl;
use crate::person::body::steps::Frame;
use base::sums::{atan2, sin};
use forms::person::math::{between, clamp, ease, hypot2, sub, turn_to};
use forms::person::pose::Hold;

/// So far he turns his head to a thing, and tips it, radians.
const TURNS: f64 = 1.1;
const TIPS: f64 = 0.6;
/// Where he looks, standing: at what he may use there (`Walker::heeds`), else now and then about him.
pub(super) fn gazes(f: &mut Frame<'_>, hold: Hold) -> Hold {
    let going = f.going;
    let (mut yaw, mut pitch) = (0.0, 0.0);
    if f.st.standing {
        let t = f.time * 0.23 + f64::from(f.w.random % 997) * 0.01;
        yaw = 0.5 * sin(t) * ease((sin(t * 2.7) + 0.35) * 1.2);
        pitch = 0.06 * sin(t * 1.7);
    }
    if let Some(p) = f.w.heeds {
        let to = sub(p, f.head);
        yaw = clamp(turn_to(f.m.facing, atan2(to[0], to[2])), -TURNS, TURNS);
        pitch = clamp(atan2(to[1], hypot2(to[0], to[2])), -TIPS, TIPS);
    }
    let heed = (1.0 - going * 0.45) * (1.0 - f.a.air * 0.7) * (1.0 - between(4.0, 6.0, f.s.pace) * 0.8) * (1.0 - f.follows[fl::SHIELD].v);
    let gaze = [f.follow(fl::LEFT, yaw * heed, 7.0), f.follow(fl::UP, pitch * heed, 7.0)];
    Hold { upper: plus(hold.upper, 0.0, gaze[0] * 0.16, 0.0), neck: plus(hold.neck, -gaze[1] * 0.4, gaze[0] * 0.34, 0.0), head: plus(hold.head, -gaze[1] * 0.6, gaze[0] * 0.5, -gaze[0] * 0.06), ..hold }
}
