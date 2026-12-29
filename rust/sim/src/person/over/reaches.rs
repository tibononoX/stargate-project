//! His hand put out to a thing he uses (`sim::used`), over whatever he does, standing or going: last of all on his bones, before what swings on him. A finger on what is small, the flat of
//! his hand on the rest; what his arm lacks to it his back gives, by a little.
use forms::person::math::{NO_TURN, RAD, V3, about, add, add_k, clamp, cross, dot, least, length, sub, times, turn, unit};
use forms::person::model::Model;
use forms::person::pose::{Grip, Posed, put_out};
use forms::person::skeleton::{BONES, Sided, bone, parent, sided};

use crate::used::{Hand, Touch};

/// So far he leans to it, at the most, radians; how high his shoulders are over where he bends, m; so much of his arm's length is straight enough.
const LEANS: f64 = 12.0 * RAD;
const BENDS: f64 = 0.45;
const STRAIGHT: f64 = 0.96;
/// From his first finger's knuckle to its tip, m; from the middle of his hand to its palm.
const FINGER: f64 = 0.088;
const PALM: f64 = 0.022;

/// A touch, and how much of the way to it his hand is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub touch: Touch,
    pub share: f64,
}
/// Where his knuckles are then, the way his fingers go, the way his palm faces; how closed they are, radians, and how far his first is out of them.
fn laid(t: &Touch, shoulder: V3, size: f64) -> ([V3; 3], [f64; 2]) {
    // (What of a way is square to another.)
    let square = |v: V3, to: V3| unit(add_k(v, to, -dot(v, to)));
    match t.hand {
        Hand::Finger => {
            let way = unit(sub(t.at, shoulder));
            ([add_k(t.at, way, -FINGER * size), way, square([0.0, -1.0, 0.0], way)], [78.0 * RAD, 1.0])
        }
        // (Its fingers up; on what is low, more along his arm.)
        Hand::Flat => {
            let along = add(unit(sub(t.at, shoulder)), [0.0, 1.0, 0.0]);
            ([add_k(t.at, t.way, -PALM * size), square(along, t.way), t.way], [9.0 * RAD, 0.0])
        }
    }
}
/// How much farther than his arm it is, m (under nought: within it).
fn lacks(model: &Model, pose: &Posed, t: &Touch) -> f64 {
    let [arm, fore, hand, fingers] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand, Sided::Fingers].map(|b| sided(b, t.side));
    let [at, way, _] = laid(t, pose.at[arm], model.size).0;
    let long = |b: usize| length(model.offsets[b]);
    length(sub(add_k(at, way, -long(fingers)), pose.at[arm])) - STRAIGHT * (long(fore) + long(hand))
}
/// Whether he can touch it from where he is, leaning if he must.
pub fn within(model: &Model, pose: &Posed, t: &Touch) -> bool {
    lacks(model, pose, t) < BENDS * LEANS * model.size
}
/// How much of his lean a bone takes: his back bone by bone, his arms with it, his head less, or he would look at his feet; none of his hips and legs.
fn bends(b: usize) -> f64 {
    match b {
        bone::HIPS => 0.0,
        bone::SPINE => 0.4,
        bone::CHEST => 0.75,
        bone::UPPER_CHEST => 1.0,
        bone::NECK => 0.6,
        bone::HEAD => 0.3,
        b => parent(b).map_or(0.0, bends),
    }
}
/// Him leaning that way, by so much.
fn leaning(pose: &Posed, to: V3, by: f64) -> Posed {
    let axis = unit(cross([0.0, 1.0, 0.0], [to[0], 0.0, to[2]]));
    let bent = |b: usize| if bends(b) > 0.0 { about(axis, by * bends(b)) } else { NO_TURN };
    let mut him = *pose;
    for b in 1..BONES {
        let Some(p) = parent(b) else { continue };
        him.at[b] = add(him.at[p], turn(bent(p), sub(pose.at[b], pose.at[p])));
        him.turns[b] = times(bent(b), pose.turns[b]);
    }
    him
}
/// Him with his hand put out so.
pub fn reached(model: &Model, pose: &Posed, r: &Reach) -> Posed {
    if r.share <= 0.0 {
        return *pose;
    }
    let (t, arm) = (&r.touch, sided(Sided::UpperArm, r.touch.side));
    let lean = clamp(lacks(model, pose, t) / (BENDS * model.size), 0.0, LEANS) * r.share;
    let him = if lean > 0.0 { leaning(pose, sub(t.at, pose.at[arm]), lean) } else { *pose };
    let ([at, fingers, palm], how) = laid(t, him.at[arm], model.size);
    let s = if t.side == 1 { -1.0 } else { 1.0 };
    let elbow = turn(him.turns[bone::UPPER_CHEST], [0.55 * s, -1.0, -0.35]);
    put_out(model, &him, t.side, &Grip { at, fingers, palm, elbow, share: least(1.0, r.share) }, (how[0], how[1]))
}
