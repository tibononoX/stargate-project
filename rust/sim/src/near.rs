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
/// A world is about to take the ship within so many times where its frame does.
pub const SOON: f64 = 1.25;
/// Of the world gone to, so many of its neighbours are made ahead too.
pub const NEIGHBOURS: usize = 2;
/// A ship's nose held on a body so long, s, is where it goes.
pub const NOSE_HELD: f64 = 1.0;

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
/// What a world is to where one goes: gone to; a neighbour of that one; a neighbour of one's own world; none of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    GoneTo,
    ByIt,
    ByMine,
    Other,
}
/// A world one may come down to, from where the ship is: how near (its radii from its middle), where its frame takes the ship (its radii; 0:
/// not from here), how near that is as a share of it, how straight the ship heads for it (a cosine), how many pixels its relief is; what it
/// is to where one goes; whether it is to be made ahead now, whether it may be given up, whether its frame takes the ship now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub b: Body,
    pub id: u32,
    pub near: f64,
    pub over: f64,
    pub share: f64,
    pub heading: f64,
    pub px: f64,
    pub part: Part,
    pub make: bool,
    pub done: bool,
    pub takes: bool,
}
impl Near {
    /// Whether its frame is about to take the ship.
    pub fn soon(&self) -> bool {
        self.over > 0.0 && self.near < SOON * self.over
    }
}
/// What says which worlds may be come down to: a planet with ground (its place among the planets); how big a moon is a world, m; within how
/// many of its radii a moon's frame takes the ship at least (a small moon's sphere of pull may lie under its own hills: Phobos' is some 3 km over
/// its ground); how many pixels a radian of the view is; the body gone to, by its place in the system's map; whether the
/// neighbours of one's own world are made ahead (one is out in space), whether they are kept (one is in a ship still).
pub struct May<'a> {
    pub land: &'a dyn Fn(u8) -> bool,
    pub big_as: f64,
    pub least: f64,
    pub per_radian: f64,
    pub target: Option<u32>,
    pub mine: [bool; 2],
}
/// Every world of the system one may come down to but one's own, the one the ship is deepest in first, into `near`. `at`, `ahead`: where the
/// ship is (m, from one's world's middle, in its land's frame), its way.
pub fn worlds_near(at: V3, ahead: V3, own: &Own, bodies: &[Body], may: &May, near: &mut Vec<Near>) {
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (out, outward) = (length(at), dot(at, ahead) > 0.0);
    // (Within the sphere of one's own world's pull, only what goes round within it takes the ship; out of a moon's, its planet, a little past.)
    let home = out < own.sphere * if own.moon.is_some() { LEAVING[2] } else { 1.0 };
    near.clear();
    let target = may.target.filter(|t| !bodies.iter().any(|b| b.key == Which::Home && b.id == Some(*t)));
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
        let aimed = Some(id) == target;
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
        let part = if aimed { Part::GoneTo } else { Part::Other };
        let (takes, over) = (inside && radii < over, if inside { over } else { 0.0 });
        let one = Near { b: *b, id, near: radii, over, share, heading, px, part, make, done, takes };
        // (Kept in order as they come, the nearest first: no memory asked for.)
        let after = near.iter().position(|n| n.share > one.share).unwrap_or(near.len());
        if near.len() < near.capacity() {
            near.insert(after, one);
        }
    }
    neighbours(target, own, bodies, may.mine, near);
}
/// The neighbours of the world gone to told among those near, or with none gone to, one's own world's: a planet's moons; of a moon, its planet and
/// the other moons; the largest as seen from it.
fn neighbours(target: Option<u32>, own: &Own, bodies: &[Body], [make, keep]: [bool; 2], near: &mut [Near]) {
    let Some(it) = bodies.iter().find(|b| if target.is_some() { b.id == target } else { b.key == Which::Home }) else { return };
    let hub = it.key.round().or(own.round.filter(|_| it.key == Which::Home)).unwrap_or(it.key);
    let large = |b: &Body| b.radius / length([0, 1, 2].map(|k| b.at[k] - it.at[k])).max(1.0);
    let is = |n: &Near| n.part == Part::Other && (n.b.key == hub || n.b.key.round() == Some(hub));
    for _ in 0..NEIGHBOURS {
        let Some(n) = near.iter_mut().filter(|n| is(n)).max_by(|a, b| large(&a.b).total_cmp(&large(&b.b))) else { return };
        if target.is_some() {
            (n.part, n.done) = (Part::ByIt, false);
        } else {
            (n.part, n.make, n.done) = (Part::ByMine, n.make || make, n.done && !keep);
        }
    }
}
/// Where a ship's nose has it go: the last body it was held on (`NOSE_HELD`), so that turning past one sends nowhere.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nose {
    pub to: Option<u32>,
    on: Option<(u32, f64)>,
}
impl Nose {
    /// The body it points at now, `dt` s after it was last told.
    pub fn points(&mut self, at: Option<u32>, dt: f64) {
        let held = self.on.filter(|on| Some(on.0) == at).map_or(0.0, |on| on.1 + dt);
        self.on = at.map(|id| (id, held));
        if held >= NOSE_HELD {
            self.to = at;
        }
    }
}
/// A world held, as the choice has it: its place in the system's map, whether it is whole, whether it has a scene; whether it
/// stays whatever is chosen (it is drawn beside one's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldAs {
    pub id: u32,
    pub whole: bool,
    pub scene: bool,
    pub stays: bool,
}
/// What to do this beat: the world to begin making, if any (one at a time); those that are to have a scene; those to let go of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    pub make: Option<u32>,
    pub scenes: Vec<u32>,
    pub leave: Vec<u32>,
}
/// `near`: `worlds_near`, the deepest in first; `held`: those held now. The one gone to before any other; then one about to take the ship; once the
/// first is ready, its neighbours; then the others, one's own world's neighbours the last.
pub fn worlds_wanted(near: &[Near], held: &[HeldAs], out: &mut Wanted) {
    let by = |id: u32| held.iter().find(|h| h.id == id);
    let place = |n: &Near| match n.part {
        Part::GoneTo => 0,
        _ if n.soon() => 1,
        Part::ByIt => 2,
        Part::Other => 3,
        Part::ByMine => 4,
    };
    let ranked = || (0..5).flat_map(|k| near.iter().filter(move |n| place(n) == k));
    let rank = |id: u32| ranked().position(|n| n.id == id).unwrap_or(usize::MAX);
    out.leave.clear();
    // (The one gone to waits for none: another half made is let go of for it, but one about to take the ship.)
    let first = near.iter().find(|n| n.part == Part::GoneTo);
    let anew = first.is_some_and(|n| by(n.id).is_none());
    let given_up = |h: &&HeldAs| !h.whole && near.iter().find(|n| n.id == h.id).is_none_or(|n| n.done || (anew && !n.soon()));
    out.leave.extend(held.iter().filter(|h| !h.stays).filter(given_up).map(|h| h.id));
    let making = held.iter().any(|h| !h.whole && !out.leave.contains(&h.id));
    // (A body gone to that has no ground is none of those near: nothing of it is waited for.)
    let ready = first.is_none_or(|n| by(n.id).is_some_and(|h| h.whole && h.scene));
    let made = |n: &&Near| (n.make || (ready && n.part == Part::ByIt)) && by(n.id).is_none();
    out.make = if making { None } else { ranked().find(made).map(|n| n.id) };
    // (Past the most held, the last of those ranked let go of first; none for one ranked after it, which would be made for it in turn.)
    loop {
        let kept = held.iter().filter(|h| !out.leave.contains(&h.id));
        if kept.clone().count() + usize::from(out.make.is_some()) <= HELD_MOST {
            break;
        }
        let last = kept.enumerate().filter(|(_, h)| !h.stays).max_by_key(|(i, h)| (rank(h.id), *i)).map(|(_, h)| h.id);
        match (last, out.make) {
            (Some(last), make) if make.is_none_or(|m| rank(m) < rank(last)) => out.leave.push(last),
            (_, Some(_)) => out.make = None,
            _ => break,
        }
    }
    out.scenes.clear();
    let whole = |n: &&Near| by(n.id).is_some_and(|h| h.whole && !out.leave.contains(&n.id));
    let comes = |n: &Near| n.part == Part::GoneTo || n.px > MADE_PX || n.share < SCENE_FROM * if by(n.id).is_some_and(|h| h.scene) { 2.0 } else { 1.0 };
    // (Its neighbours' after those of the worlds one is by, which are drawn sooner.)
    let scenes = ranked().filter(|n| comes(n)).chain(ranked().filter(|n| n.part == Part::ByIt && !comes(n)));
    out.scenes.extend(scenes.filter(whole).take(SCENES_MOST).map(|n| n.id));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(key: Which, id: u32, at: f64, radius: f64) -> Body {
        Body { key, id: Some(id), at: [at, 0.0, 0.0], radius, mass: 1.0, sphere: 0.0 }
    }
    fn one(id: u32, part: Part) -> Near {
        let b = body(Which::Moon(id as u8), id, 1e9, 1e6);
        Near { b, id, near: 30.0, over: 10.0, share: 3.0, heading: 1.0, px: 0.0, part, make: part == Part::GoneTo, done: false, takes: false }
    }
    fn held(id: u32, [whole, scene]: [bool; 2]) -> HeldAs {
        HeldAs { id, whole, scene, stays: false }
    }
    fn wanted(near: &[Near], held: &[HeldAs]) -> Wanted {
        let mut out = Wanted::default();
        worlds_wanted(near, held, &mut out);
        out
    }
    /// From one's own world: a planet far off with three moons, a giant with two, a planet alone; what each is to where one goes, with `target`.
    fn parts(target: Option<u32>, mine: [bool; 2]) -> Vec<(u32, Part, bool)> {
        let bodies = [
            body(Which::Home, 0, 0.0, 6e6),
            body(Which::Moon(0), 1, 4e8, 1e6),
            body(Which::Planet(1), 2, 1e12, 6e6),
            body(Which::PlanetMoon(1, 0), 3, 1.0001e12, 1e5),
            body(Which::PlanetMoon(1, 1), 4, 1.0002e12, 1e6),
            body(Which::PlanetMoon(1, 2), 5, 1.0004e12, 1e6),
            body(Which::Giant, 6, 3e12, 7e7),
            body(Which::GiantMoon(0), 7, 3.001e12, 1e6),
            body(Which::Planet(2), 8, 5e12, 6e6),
        ];
        let mut near = Vec::with_capacity(16);
        let may = May { land: &|_| true, big_as: 0.0, least: 6.0, per_radian: 1000.0, target, mine };
        worlds_near([0.0, 1e8, 0.0], [0.0, 1.0, 0.0], &Own { moon: None, round: None, sphere: 1e9 }, &bodies, &may, &mut near);
        let mut parts: Vec<_> = near.iter().filter(|n| n.part != Part::Other).map(|n| (n.id, n.part, n.make)).collect();
        parts.sort_by_key(|p| p.0);
        parts
    }

    /// One world is made at a time; the one gone to is not kept waiting by another half made, but by one about to take the ship.
    #[test]
    fn the_world_aimed_at_is_made_first() {
        let near = |to: u32| [1, 2].map(|id| Near { make: true, ..one(id, if id == to { Part::GoneTo } else { Part::Other }) });
        let half = [held(1, [false; 2])];
        let told = |near: &[Near]| (wanted(near, &half).make, wanted(near, &half).leave);
        assert_eq!(told(&near(0)), (None, vec![]));
        assert_eq!(told(&near(2)), (Some(2), vec![1]));
        assert_eq!(told(&near(1)), (None, vec![]));
        let mut soon = near(2);
        soon[0].near = 11.0;
        assert_eq!(told(&soon), (None, vec![]));
    }
    /// A planet's moons, of a moon its planet and the others, two at the most, the largest as seen from there; a giant's moons, it has no ground; with
    /// nothing gone to, one's own world's, made only when out in space.
    #[test]
    fn a_world_gone_to_has_its_neighbours() {
        use Part::{ByIt, ByMine, GoneTo};
        assert_eq!(parts(Some(2), [false; 2]), [(2, GoneTo, true), (4, ByIt, false), (5, ByIt, false)]);
        assert_eq!(parts(Some(4), [false; 2]), [(2, ByIt, false), (4, GoneTo, true), (5, ByIt, false)]);
        assert_eq!(parts(Some(6), [false; 2]), [(7, ByIt, false)]);
        assert_eq!(parts(Some(8), [false; 2]), [(8, GoneTo, true)]);
        assert_eq!(parts(None, [true; 2]), [(1, ByMine, true)]);
        assert_eq!(parts(Some(0), [false; 2]), [(1, ByMine, false)]);
    }
    /// They are made once the world gone to is ready, never before; at once where it has nothing to be made; and have scenes after the worlds one is by.
    #[test]
    fn its_neighbours_wait_for_it() {
        let near = [one(3, Part::Other), one(2, Part::ByIt), one(1, Part::GoneTo)];
        for state in [[false; 2], [true, false]] {
            assert_eq!(wanted(&near, &[held(1, state)]).make, None);
        }
        assert_eq!(wanted(&near, &[held(1, [true; 2])]).make, Some(2));
        assert_eq!(wanted(&near[..2], &[]).make, Some(2));
        let by = [Near { px: 1.0, ..near[0] }, Near { share: 30.0, ..near[1] }, near[2]];
        assert_eq!(wanted(&by, &[1, 2, 3].map(|id| held(id, [true; 2]))).scenes, [1, 3, 2]);
    }
    /// With as many held as may be, one is let go of only for one ranked before it, and never one drawn beside.
    #[test]
    fn none_is_let_go_of_for_one_ranked_after_it() {
        let others = [2, 3, 4, 5].map(|id| Near { make: true, ..one(id, Part::Other) });
        let four = [2, 3, 4, 5].map(|id| held(id, [true; 2]));
        let with = |n: Near| [&others[..], &[n]].concat();
        assert_eq!((wanted(&with(Near { make: true, ..one(6, Part::Other) }), &four).make, wanted(&with(one(1, Part::GoneTo)), &four).leave), (None, vec![5]));
        let stays = four.map(|h| HeldAs { stays: h.id > 3, ..h });
        let w = wanted(&with(one(1, Part::GoneTo)), &stays);
        assert_eq!((w.make, w.leave), (Some(1), vec![3]));
        let w = wanted(&with(one(1, Part::GoneTo)), &four.map(|h| HeldAs { stays: true, ..h }));
        assert_eq!((w.make, w.leave), (None, vec![]));
    }
    /// A nose that sweeps past bodies sends nowhere, and what it was held on is gone to still.
    #[test]
    fn a_nose_that_sweeps_past_sends_nowhere() {
        let mut nose = Nose::default();
        let mut on = |at: Option<u32>, s: f64| {
            (0..(s * 60.0) as usize).for_each(|_| nose.points(at, 1.0 / 60.0));
            nose.to
        };
        assert_eq!([on(Some(1), 0.8), on(None, 0.5), on(Some(1), 0.8), on(Some(1), 0.4)], [None, None, None, Some(1)]);
        assert_eq!([on(Some(2), 0.8), on(None, 3.0), on(Some(2), 1.2)], [Some(1), Some(1), Some(2)]);
    }
}
