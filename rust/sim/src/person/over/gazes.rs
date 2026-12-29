//! Where he looks.
use super::plus;
use crate::person::body::follows as fl;
use crate::person::body::steps::Frame;
use base::sums::sin;
use forms::person::math::{between, ease};
use forms::person::pose::Hold;

/// Where he looks, standing: now and then about him.
pub(super) fn gazes(f: &mut Frame<'_>, hold: Hold) -> Hold {
    let going = f.going;
    let (mut yaw, mut pitch) = (0.0, 0.0);
    if f.st.standing {
        let t = f.time * 0.23 + f64::from(f.w.random % 997) * 0.01;
        yaw = 0.5 * sin(t) * ease((sin(t * 2.7) + 0.35) * 1.2);
        pitch = 0.06 * sin(t * 1.7);
    }
    let heed = (1.0 - going * 0.45) * (1.0 - f.a.air * 0.7) * (1.0 - between(4.0, 6.0, f.s.pace) * 0.8) * (1.0 - f.follows[fl::SHIELD].v);
    let gaze = [f.follow(fl::LEFT, yaw * heed, 7.0), f.follow(fl::UP, pitch * heed, 7.0)];
    Hold { upper: plus(hold.upper, 0.0, gaze[0] * 0.16, 0.0), neck: plus(hold.neck, -gaze[1] * 0.4, gaze[0] * 0.34, 0.0), head: plus(hold.head, -gaze[1] * 0.6, gaze[0] * 0.5, -gaze[0] * 0.06), ..hold }
}
