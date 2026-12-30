//! Which of the system's worlds are made, held and drawn beside the one whose frame the ship is in, by where the ship is (today's
//! `camera/systemWorlds.ts`): the worlds one may come down to, each by how near it is of where its own pull takes the ship; which is made ahead,
//! unseen; which has its scene on the card; whose frame takes the ship; how far along each is as it comes, a dot, a disc, a ball, then its
//! land. Pure: what holds them is the program's.
use core::f64::consts::PI;

use base::sums::{asin, length};

use crate::ship::V3;
use crate::space::{Body, Kind, Which, moon_sphere};

/// A planet's frame takes the ship within so many of its radii.
pub const TAKEN_AT: f64 = 240.0;
/// A planet is made ahead within so many of its radii, the ship heading for it; within so many whatever its way; given up past so many.
pub const PLANET: [f64; 3] = [3000.0, 1000.0, 4000.0];
/// A big moon within so many of its spheres, the ship heading for it, or within so many whatever its way; given up past so many.
pub const MOON: [f64; 3] = [3.0, 1.0, 4.0];
/// Out of a moon's frame: its planet made ahead past so much of the moon's sphere, the ship going out; kept till back within so much; taken by
/// it past so much.
pub const LEAVING: [f64; 3] = [0.6, 0.5, 1.1];
/// A world's land is drawn in its ball's stead once its relief is so many pixels wide; it is made from a share of that on.
pub const LAND_PX: f64 = 0.5;
pub const MADE_PX: f64 = 0.2;
/// How far a small world's land stands over and under its middle's round, m, before its map says.
pub const RELIEF: f64 = 8000.0;
/// A ball's baked ground's texels a face's side.
pub const BALL_TEXELS: f64 = 512.0;
/// The most worlds held beside one's own; the most of those with a scene on the card, as many as may be drawn beside one's own at once (the
/// owner, 2026-12-22: "we'll very rarely have more than 3 planets in the same sky"; today's two).
pub const HELD_MOST: usize = 4;
pub const SCENES_MOST: usize = 3;
/// A scene is made within so many times where its world's frame takes the ship, and let go of past twice that.
pub const SCENE_FROM: f64 = 2.0;

/// How a body is drawn from where the eye is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Dot,
    Disc,
    Ball,
    Land,
}
/// How many pixels its relief is in view, or a texel of its ball if wider: `radius` its own, `off` its middle's from the eye, m.
pub fn detail_px(radius: f64, off: f64, per_radian: f64, relief: f64) -> f64 {
    (relief.max(((PI / 2.0) * radius) / BALL_TEXELS) / (off - radius).max(1.0)) * per_radian
}
pub fn stage_of(radius: f64, off: f64, per_radian: f64, relief: f64) -> Stage {
    if detail_px(radius, off, per_radian, relief) >= LAND_PX {
        return Stage::Land;
    }
    let wide = 2.0 * asin((radius / radius.max(off)).min(1.0)) * per_radian;
    if wide < 1.5 {
        Stage::Dot
    } else if wide < 12.0 {
        Stage::Disc
    } else {
        Stage::Ball
    }
}
/// One's own world: the moon it is (its place in the system's map), the planet that moon goes round, how far its pull holds, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    pub moon: Option<u32>,
    pub round: Option<Which>,
    pub sphere: f64,
}
/// A world one may come down to, from where the ship is: how near (its radii from its middle), where its frame takes the ship (its radii; 0:
/// not from here), how near that is as a share of it, how straight the ship heads for it (a cosine), how many pixels its relief is; whether it
/// is the jumper's target; whether it is to be made ahead now, whether it may be given up, whether its frame takes the ship now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub b: Body,
    pub id: u32,
    pub near: f64,
    pub over: f64,
    pub share: f64,
    pub heading: f64,
    pub px: f64,
    pub aimed: bool,
    pub make: bool,
    pub done: bool,
    pub takes: bool,
}
/// What says which worlds may be come down to: a planet with ground (its place among the planets); how big a moon is a world, m; within how
/// many of its radii a moon's frame takes the ship at least (a small moon's sphere of pull may lie under its own hills: Phobos' is some 3 km over
/// its ground); how many pixels a radian of the view is; the jumper's target, by its nav.
pub struct May<'a> {
    pub land: &'a dyn Fn(u8) -> bool,
    pub big_as: f64,
    pub least: f64,
    pub per_radian: f64,
    pub target: Option<u32>,
}
/// Every world of the system one may come down to but one's own, the one the ship is deepest in first, into `near`. `at`, `ahead`: where the
/// ship is (m, from one's world's middle, in its land's frame), its way.
pub fn worlds_near(at: V3, ahead: V3, own: &Own, bodies: &[Body], may: &May, near: &mut Vec<Near>) {
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (out, outward) = (length(at), dot(at, ahead) > 0.0);
    // (Within the sphere of one's own world's pull, only what goes round within it takes the ship; out of a moon's, its planet, a little past.)
    let home = out < own.sphere * if own.moon.is_some() { LEAVING[2] } else { 1.0 };
    near.clear();
    for b in bodies {
        let planet = matches!(b.key, Which::Planet(index) if (may.land)(index));
        let moon = b.key.kind() == Kind::Moon && b.id.is_some() && b.id != own.moon && b.radius >= may.big_as;
        let Some(id) = b.id.filter(|_| planet || moon) else { continue };
        let to = [b.at[0] - at[0], b.at[1] - at[1], b.at[2] - at[2]];
        let off = length(to);
        let (radii, heading) = (off / b.radius, dot(to, ahead) / off.max(1.0));
        let over = if moon { (moon_sphere(b, bodies) / b.radius).max(may.least) } else { TAKEN_AT };
        let share = radii / over;
        let inside = !home || length(b.at) <= own.sphere;
        let round = Some(b.key) == own.round;
        let px = detail_px(b.radius, off, may.per_radian, RELIEF);
        let aimed = Some(id) == may.target;
        let make = aimed
            || if moon {
                inside && ((share < MOON[0] && heading > 0.7) || share < MOON[1] || (heading > 0.7 && px > MADE_PX))
            } else if round && home {
                out > LEAVING[0] * own.sphere && outward
            } else {
                inside && radii < PLANET[0] && (heading > 0.7 || radii < PLANET[1])
            };
        let done = !aimed
            && if moon {
                share > MOON[2] && px < MADE_PX
            } else if round && home {
                out < LEAVING[1] * own.sphere
            } else {
                radii > PLANET[2]
            };
        let one = Near { b: *b, id, near: radii, over: if inside { over } else { 0.0 }, share, heading, px, aimed, make, done, takes: inside && radii < over };
        // (Kept in order as they come, the nearest first: no memory asked for.)
        let after = near.iter().position(|n| n.share > one.share).unwrap_or(near.len());
        if near.len() < near.capacity() {
            near.insert(after, one);
        }
    }
}
/// A world held, as the choice has it: its place in the system's map, whether it is whole, whether it has a scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldAs {
    pub id: u32,
    pub whole: bool,
    pub scene: bool,
}
/// What to do this beat: the world to begin making, if any (one at a time); those that are to have a scene; those to let go of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    pub make: Option<u32>,
    pub scenes: Vec<u32>,
    pub leave: Vec<u32>,
}
/// `near`: `worlds_near`, the deepest in first; `held`: those held now. The target before any other.
pub fn worlds_wanted(near: &[Near], held: &[HeldAs], out: &mut Wanted) {
    let by = |id: u32| held.iter().find(|h| h.id == id);
    let ranked = || near.iter().filter(|n| n.aimed).chain(near.iter().filter(|n| !n.aimed));
    let rank = |id: u32| ranked().position(|n| n.id == id).unwrap_or(usize::MAX);
    out.leave.clear();
    // (The one aimed at waits for none: another half made is let go of for it.)
    let first = near.iter().any(|n| n.aimed && by(n.id).is_none());
    out.leave.extend(held.iter().filter(|h| !h.whole && (first || near.iter().find(|n| n.id == h.id).is_none_or(|n| n.done))).map(|h| h.id));
    let making = held.iter().any(|h| !h.whole && !out.leave.contains(&h.id));
    out.make = if making { None } else { ranked().find(|n| n.make && by(n.id).is_none()).map(|n| n.id) };
    // (Past the most held, the farthest let go of first.)
    loop {
        let kept = held.iter().filter(|h| !out.leave.contains(&h.id));
        if kept.clone().count() + usize::from(out.make.is_some()) <= HELD_MOST {
            break;
        }
        // (The last of those ranked the farthest, as a steady sort leaves them.)
        let Some(last) = kept.enumerate().max_by_key(|(i, h)| (rank(h.id), *i)).map(|(_, h)| h.id) else { break };
        out.leave.push(last);
    }
    out.scenes.clear();
    let scenes = ranked()
        .filter(|n| by(n.id).is_some_and(|h| h.whole && !out.leave.contains(&n.id) && (n.aimed || n.share < SCENE_FROM * if h.scene { 2.0 } else { 1.0 } || n.px > MADE_PX)));
    out.scenes.extend(scenes.take(SCENES_MOST).map(|n| n.id));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One world is made at a time; the one aimed at is not kept waiting by another half made.
    #[test]
    fn the_world_aimed_at_is_made_first() {
        let b = |id: u32| Body { key: Which::Moon(id as u8), id: Some(id), at: [1e9, 0.0, 0.0], radius: 1e6, mass: 0.01, sphere: 1e8 };
        let near = |aimed: Option<u32>| {
            [1, 2].map(|id| Near { b: b(id), id, near: 9.0, over: 10.0, share: 0.9, heading: 1.0, px: 1.0, aimed: aimed == Some(id), make: true, done: false, takes: false })
        };
        let (held, mut out) = ([HeldAs { id: 1, whole: false, scene: false }], Wanted::default());
        worlds_wanted(&near(None), &held, &mut out);
        assert_eq!((out.make, out.leave.as_slice()), (None, &[][..]));
        worlds_wanted(&near(Some(2)), &held, &mut out);
        assert_eq!((out.make, out.leave.as_slice()), (Some(2), &[1][..]));
        worlds_wanted(&near(Some(1)), &held, &mut out);
        assert_eq!((out.make, out.leave.as_slice()), (None, &[][..]));
    }
}
