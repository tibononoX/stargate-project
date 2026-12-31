//! The free camera out in space, untied from the world it left: kept from the body it is by, turning with its land close by and still among the stars
//! farther off, gone where it points, as fast as the nearest ground lets it, its up the one it left with till it comes down to another ground. Told by
//! the bodies' own numbers on the system's map, never by the world one is over: another world's frame takes the eye and nothing of it changes. Pure:
//! `desk`'s `freed.rs` puts it over the world there.
use base::sums::{asin, atan2, cos, exp, length, sin, smooth};

use crate::ship::{V3, add, cross, dot};
use crate::space::{Body, CRUISE_TOP, Kind, frame_of, moon_sphere, within_reach};

/// Out past so large a share of its world's radius over the ground (some 130 km on an Earth), at least so high, m, it is untied: tied, its way bends
/// round with the ground. Tied to it again under so much of that.
const LEAVES: (f64, f64, f64) = (0.02, 20_000.0, 0.9);
/// A moon holds it within so many of its radii at least: a small one's own pull ends under its hills.
const BY_MOON: f64 = 8.0;
/// Coming down to a body, that body's up becomes the view's: not yet at so many of its radii over its ground, wholly from the first on. Going up again it
/// keeps the up it has: nothing rolls as one leaves.
const LEVEL_BY: [f64; 2] = [0.1, 1.5];
/// Within so many of a body's radii over its ground it is that body one goes about: gone aside there, the view goes round it; not at all from the second.
const ROUND: [f64; 2] = [1.0, 4.0];
/// Looked at and gone aside, it is gone round from farther off: wholly within so many of its radii, not at all from the second; it is looked at within so
/// much of its rim (sines); one goes aside by more than so large a share of the way, wholly by the second.
const ROUND_SEEN: [f64; 2] = [30.0, 60.0];
const SEEN: [f64; 2] = [0.1, 0.35];
const ASIDE: [f64; 2] = [0.3, 0.7];
/// Going up from it by more than the first (a sine) one leaves it, wholly by the second: straight on then.
const LEAVING: [f64; 2] = [0.1, 0.35];
/// It turns with the land of the world there within so many radii over it, not at all from the second: at rest close by, the land lies still.
const WITH_LAND: [f64; 2] = [0.5, 3.0];
/// So near straight up or down it may be turned (a sine).
const STEEPEST: f64 = 0.9998;
/// The view comes level in about so long, s, while it is moved.
const LEVELS: f64 = 0.25;
/// Its speed grows by no more than so much a second (e times as fast a second later), and from rest starts at so large a share of what is asked, at the
/// most at so large a share of the way left a second; it falls in about so long, s.
const GROWS: f64 = 1.0;
const FIRST: [f64; 2] = [0.3, 0.5];
const FALLS: f64 = 0.15;
/// With nothing ahead it goes no faster than if a body were so far off, m; it is ahead within the second of these off the middle, wholly within the
/// first (their cosines: 4 and 12 degrees).
const OPEN: f64 = 6e9;
const AHEAD: [f64; 2] = [0.99756, 0.97815];
/// Pointed at within so much of the middle (its sine, 2 degrees), a body too small to aim at is gone to straight: wholly from so many of its radii
/// off, by the view's own way within the first.
const POINTED: f64 = 0.0349;
const STRAIGHT: [f64; 2] = [20.0, 60.0];
/// A moon seen no farther from its planet than so much (a sine, 0.6 degrees) is not told from it: the planet is what one points at.
const APART: f64 = 0.0105;
/// A world whose own land is not under the eye yet (it is being made), only its ball far too plain from close, is kept off by this share of its
/// radius: it goes on down as that world takes it; a sun by the second.
const OFF: [f64; 2] = [0.25, 0.02];
/// At least as fast as from so high, m; at most so large a share of its way a second.
pub const LEAST: f64 = 20.0;
const MOST: f64 = 20.0;

/// The eye: from which body's middle it is kept (its place on the system's map), where from there, its right, up and back, and the way that is up for it,
/// round which it turns. All in the system's ways, which turn with nothing. And the ways of the land it was last over, its world's place on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Freed {
    pub of: Option<u32>,
    pub p: V3,
    pub looks: [V3; 3],
    pub up: V3,
    land: Option<(Option<u32>, [V3; 3])>,
}
/// How fast it goes, m/s: never all at once, however far off all is or whatever is asked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pace(f64);
impl Pace {
    /// A beat on, `way` m left to the nearest ground, `share` of it asked a second.
    pub fn to(&mut self, way: f64, share: f64, dt: f64) -> f64 {
        let share = share.min(MOST);
        let wants = (way * share).min(CRUISE_TOP);
        let first = way * (FIRST[0] * share).min(FIRST[1]);
        let grown = if self.0 == 0.0 { first } else { self.0 * exp(GROWS * dt) };
        self.0 = if wants < self.0 { wants.max(self.0 * exp(-dt / FALLS)) } else { wants.min(grown) };
        self.0 = self.0.min(0.9 * way / dt);
        self.0
    }
    pub fn rests(&mut self) {
        self.0 = 0.0;
    }
    pub fn now(&self) -> f64 {
        self.0
    }
}
/// What is asked of it in a beat: to its right, up and ahead, -1 to 1 each; turned left and down, radians; how large a share of what is left to
/// the nearest ground it goes a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Goes {
    pub go: V3,
    pub turn: [f64; 2],
    pub share: f64,
}
/// Where the bodies are from the world one is over, in its land's ways, and those ways in the system's.
#[derive(Clone, Copy)]
pub struct Skies<'a> {
    pub bodies: &'a [Body],
    pub axes: &'a [V3; 3],
}
impl Skies<'_> {
    fn to_stars(&self, v: V3) -> V3 {
        [0, 1, 2].map(|i| self.axes[0][i] * v[0] + self.axes[1][i] * v[1] + self.axes[2][i] * v[2])
    }
    fn to_land(&self, v: V3) -> V3 {
        self.axes.map(|a| dot(a, v))
    }
    fn of(&self, id: Option<u32>) -> V3 {
        self.bodies.iter().find(|b| b.id == id).map_or([0.0; 3], |b| b.at)
    }
    /// The body whose way through the sky it goes with there: a moon it is close by, else the one whose pull holds it.
    fn holds(&self, at: V3) -> Option<u32> {
        let near = |b: &&Body| b.key.kind() == Kind::Moon && far(b, at) < moon_sphere(b, self.bodies).max(BY_MOON * b.radius);
        let moon = self.bodies.iter().filter(near).min_by(|a, b| far(a, at).total_cmp(&far(b, at)));
        moon.or_else(|| frame_of(self.bodies, at)).and_then(|b| b.id)
    }
}
fn times3(v: V3, by: f64) -> V3 {
    v.map(|c| c * by)
}
fn unit3(v: V3) -> V3 {
    times3(v, 1.0 / length(v).max(1e-300))
}
fn far(b: &Body, at: V3) -> f64 {
    length(add(at, b.at, -1.0))
}
/// So near its middle it may come, m.
fn least(b: &Body) -> f64 {
    b.radius * (1.0 + OFF[usize::from(b.key.kind() == Kind::Sun)])
}
/// Turned about a way (a unit long), by so much, as the right hand has it.
fn about(v: V3, axis: V3, by: f64) -> V3 {
    let (s, c) = (sin(by), cos(by));
    let (side, along) = (cross(axis, v), dot(axis, v) * (1.0 - c));
    [0, 1, 2].map(|i| v[i] * c + side[i] * s + axis[i] * along)
}

/// Whether an eye so high over a world's ground is untied from it, `was` it before.
pub fn is_out(high: f64, radius: f64, was: bool) -> bool {
    high > (LEAVES.0 * radius).max(LEAVES.1) * if was { LEAVES.2 } else { 1.0 }
}

/// The nearest body by its own size, and how many of its radii over its ground.
fn nearest(bodies: &[Body], at: V3) -> Option<(&Body, f64)> {
    bodies.iter().map(|b| (b, (far(b, at) - b.radius) / b.radius)).min_by(|a, b| a.1.total_cmp(&b.1))
}
/// The turn that brings one way onto another (each a unit long): round what, by how much; `else_by` where they are straight against each other.
fn between(from: V3, to: V3, else_by: V3) -> (V3, f64) {
    let axis = cross(from, to);
    let s = length(axis);
    (if s > 1e-9 { times3(axis, 1.0 / s) } else { else_by }, atan2(s, dot(from, to)))
}

impl Freed {
    /// From an eye over the world there: where it is from its middle, its right, up and back, in its land's ways.
    pub fn new(at: V3, looks: [V3; 3], sky: &Skies) -> Freed {
        let of = sky.holds(at);
        let looks = looks.map(|v| sky.to_stars(v));
        // (Its up the nearest body's, as nearly as the view stands: leaning, the view's own.)
        let out = nearest(sky.bodies, at).map_or(looks[1], |(b, _)| sky.to_stars(unit3(add(at, b.at, -1.0))));
        let up = add(out, looks[0], -dot(out, looks[0]));
        let up = if length(up) > 0.05 { unit3(up) } else { looks[1] };
        Freed { of, p: sky.to_stars(add(at, sky.of(of), -1.0)), looks, up, land: None }
    }
    /// Where it is over the world there, from its middle, and its right, up and back, in its land's ways.
    pub fn eye(&self, sky: &Skies) -> (V3, [V3; 3]) {
        (add(sky.of(self.of), sky.to_land(self.p), 1.0), self.looks.map(|v| sky.to_land(v)))
    }
    /// A beat of it, `dt` s, as fast as its pace has come to.
    pub fn step(&mut self, a: &Goes, sky: &Skies, (dt, pace): (f64, &mut Pace)) {
        self.with_land(sky);
        if a.go == [0.0; 3] {
            pace.rests();
            if a.turn == [0.0; 2] {
                return;
            }
        }
        let (was, _) = self.eye(sky);
        let mut at = was;
        self.turned(a.turn);
        let [right, up, mut back] = self.looks;
        let to = pointed(sky.bodies, at, sky.to_land(times3(back, -1.0))).filter(|_| a.go[2] > 0.0);
        if let Some(b) = to {
            let to = sky.to_stars(unit3(add(at, b.at, -1.0)));
            let by = smooth(STRAIGHT[0], STRAIGHT[1], far(b, at) / b.radius);
            back = unit3(add(times3(back, 1.0 - by), to, by));
        }
        let way = add(add(times3(right, a.go[0]), up, a.go[1]), back, -a.go[2]);
        let asked = length(way);
        if asked > 0.0 {
            let way = sky.to_land(times3(way, 1.0 / asked));
            at = add(at, way, pace.to(left(sky.bodies, at, way), a.share, dt) * asked.min(1.0) * dt);
            for b in sky.bodies {
                let (off, least) = (add(at, b.at, -1.0), least(b));
                if length(off) < least && b.at != [0.0; 3] {
                    at = add(b.at, unit3(off), least);
                }
            }
            at = within_reach(sky.bodies, at);
            let aside = smooth(ASIDE[0], ASIDE[1], length([a.go[0], a.go[1], 0.0]) / asked);
            self.about_a_body(sky, (was, at), (way, aside), to.map(|b| b.id));
        }
        self.levelled(dt);
        self.of = sky.holds(at);
        self.p = sky.to_stars(add(at, sky.of(self.of), -1.0));
    }
    /// The land of the world there has turned since the last beat: it goes round with it, close by; among the stars farther off it stays.
    fn with_land(&mut self, sky: &Skies) {
        let Some(own) = sky.bodies.iter().find(|b| b.at == [0.0; 3]) else { return };
        let was = self.land.replace((own.id, *sky.axes));
        let Some((_, was)) = was.filter(|(id, was)| *id == own.id && self.of == own.id && was != sky.axes) else { return };
        let (mut round, mut same) = ([0.0; 3], -1.0);
        for (a, b) in was.iter().zip(sky.axes) {
            (round, same) = (add(round, cross(*a, *b), 0.5), same + dot(*a, *b));
        }
        let turned = length(round);
        let by = atan2(turned, same / 2.0) * (1.0 - smooth(WITH_LAND[0], WITH_LAND[1], (length(self.p) - own.radius) / own.radius));
        if turned > 1e-15 && by > 0.0 {
            let axis = times3(round, 1.0 / turned);
            (self.p, self.up, self.looks) = (about(self.p, axis, by), about(self.up, axis, by), self.looks.map(|v| about(v, axis, by)));
        }
    }
    /// Gone from one place to another (`way`, a unit long, so much of it aside) by a body: its up goes round with the way out from it; the view too as one
    /// goes round it, not as one goes at it, away from it or to another body (`to`). Coming down, its up nears that body's.
    fn about_a_body(&mut self, sky: &Skies, (was, at): (V3, V3), (way, aside): (V3, f64), to: Option<Option<u32>>) {
        let Some((b, high)) = nearest(sky.bodies, at) else { return };
        let [before, now] = [was, at].map(|v| unit3(add(v, b.at, -1.0)));
        let counts = 1.0 - smooth(ROUND[0], ROUND[1], high);
        let off = dot(sky.to_land(self.looks[2]), before).clamp(-1.0, 1.0);
        let off = if off > 0.0 { (1.0 - off * off).sqrt() - b.radius / length(add(was, b.at, -1.0)) } else { 1.0 };
        let seen = aside * (1.0 - smooth(SEEN[0], SEEN[1], off)) * (1.0 - smooth(ROUND_SEEN[0], ROUND_SEEN[1], high));
        if counts.max(seen) > 0.0 {
            let (axis, by) = between(sky.to_stars(before), sky.to_stars(now), self.looks[0]);
            // (The sine of how far under the level its rim lies: under that one goes into it.)
            let (rises, rim) = (dot(way, before), -(1.0 - (1.0 + high.max(0.0)).powi(-2)).sqrt());
            let round = if to.is_some_and(|id| id != b.id) { 0.0 } else { smooth(rim - 1e-6, rim / 2.0, rises) * (1.0 - smooth(LEAVING[0], LEAVING[1], rises)) };
            self.up = about(self.up, axis, by * counts.max(seen));
            self.looks = self.looks.map(|v| about(v, axis, by * (counts * round).max(seen)));
        }
        let level = |n: f64| 1.0 - smooth(LEVEL_BY[0], LEVEL_BY[1], n);
        let [from, on] = [level((far(b, was) - b.radius) / b.radius), level(high)];
        if on >= 1.0 || on > from {
            let (axis, by) = between(self.up, sky.to_stars(now), self.looks[0]);
            self.up = unit3(about(self.up, axis, if on >= 1.0 { by } else { by * (1.0 - (1.0 - on) / (1.0 - from)) }));
        }
    }
    /// Turned left round its up, then down, as far as straight up or down.
    fn turned(&mut self, [left, down]: [f64; 2]) {
        let [right, up, back] = self.looks.map(|v| about(v, self.up, left));
        let lies = asin(dot(back, self.up).clamp(-1.0, 1.0));
        let most = asin(STEEPEST);
        let down = (lies + down).clamp(lies.min(-most), lies.max(most)) - lies;
        self.looks = [right, about(up, right, -down), about(back, right, -down)];
    }
    /// Rolled about its own way ahead till its right lies level by its up; hardly, looking nearly straight up or down, where any right is level.
    fn levelled(&mut self, dt: f64) {
        let [right, up, back] = self.looks;
        let (back, lies) = (unit3(back), cross(self.up, back));
        let roll = atan2(dot(lies, up), dot(lies, right)) * (1.0 - exp(-dt * smooth(0.02, 0.3, length(lies)) / LEVELS));
        let right = about(right, back, roll);
        let right = unit3(add(right, back, -dot(right, back)));
        self.looks = [right, cross(back, right), back];
    }
}
/// The body looked at from there, that way (a unit long): the nearest whose disc the way meets, else the one least off it, if it is hardly off.
pub fn pointed<'a>(bodies: &'a [Body], at: V3, way: V3) -> Option<&'a Body> {
    let off = |b: &Body| {
        let to = add(b.at, at, -1.0);
        let far = length(to).max(1.0);
        // (The sine of how far off its middle, and of how large it is seen; behind, it is not.)
        (length(cross(to, way)) / far, b.radius / far, dot(to, way) > 0.0)
    };
    let met = bodies.iter().filter(|b| matches!(off(b), (o, large, true) if o < large)).min_by(|a, b| far(a, at).total_cmp(&far(b, at)));
    let by = |moons: bool| {
        let seen = bodies.iter().filter(|b| moons || b.key.kind() != Kind::Moon).map(|b| (b, off(b))).filter(|(_, (o, _, before))| *before && *o < POINTED);
        seen.min_by(|a, b| a.1.0.total_cmp(&b.1.0)).map(|b| b.0)
    };
    let sine = |a: &Body, b: &Body| length(cross(unit3(add(a.at, at, -1.0)), unit3(add(b.at, at, -1.0))));
    met.or_else(|| {
        let one = by(true)?;
        Some(by(false).filter(|b| sine(b, one) < APART).unwrap_or(one))
    })
}
/// How far it is, that way (a unit long), to what its speed is counted by, m: the ground that is nearest, whichever way that lies; and no more than to
/// what is ahead, or with nothing there, as in the open (`OPEN`): it never runs off into the dark.
pub fn left(bodies: &[Body], at: V3, way: V3) -> f64 {
    let over = |b: &Body| (far(b, at) - if b.at == [0.0; 3] { b.radius } else { least(b) }).max(LEAST);
    let ahead = |b: &Body| {
        let to = add(b.at, at, -1.0);
        length(to) * smooth(AHEAD[1], AHEAD[0], dot(to, way) / length(to).max(1.0))
    };
    let open = bodies.iter().map(ahead).fold(OPEN, f64::max);
    bodies.iter().map(over).fold(open, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::Which;

    const R: f64 = 6.0e6;
    const AU: f64 = 1.5e11;
    fn body(key: Which, id: u32, at: V3, radius: f64, mass: f64, sphere: f64) -> Body {
        Body { key, id: Some(id), at, radius, mass, sphere }
    }
    /// A sun, two worlds and the first one's moon, from the first one's middle.
    fn system() -> Vec<Body> {
        vec![
            body(Which::Home, 1, [0.0; 3], R, 1.0, 1.5e9),
            body(Which::Sun, 0, [0.0, 0.0, AU], 7.0e8, 333_000.0, f64::INFINITY),
            body(Which::Moon(0), 2, [3.8e8, 0.0, 0.0], 1.7e6, 0.012, 0.0),
            body(Which::Planet(1), 3, [0.6 * AU, 0.0, 0.2 * AU], 3.0e6, 0.1, 1.0e9),
        ]
    }
    const WAYS: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    /// The land's ways in the system's, its world turned so far round its axis.
    fn turned(by: f64) -> [V3; 3] {
        WAYS.map(|v| about(v, [0.0, 1.0, 0.0], by))
    }
    fn looking(to: V3) -> [V3; 3] {
        let back = unit3(to).map(|c| -c);
        let right = unit3(cross([0.0, 1.0, 0.0], back));
        [right, cross(back, right), back]
    }

    /// The world under it turns: it stays where it is among the stars; its moon goes on: it goes with the moon it is by.
    #[test]
    fn it_stays_among_the_stars_as_its_world_turns() {
        let (mut bodies, was, now) = (system(), turned(0.0), turned(1.0));
        let from = [0.0, 0.0, 5.0 * R];
        let f = Freed::new(from, WAYS, &Skies { bodies: &bodies, axes: &was });
        let sky = Skies { bodies: &bodies, axes: &now };
        let (at, looks) = f.eye(&sky);
        assert!(length(add(sky.to_stars(at), from, -1.0)) < 1e-3 && length(add(sky.to_stars(looks[2]), WAYS[2], -1.0)) < 1e-12, "{at:?}");
        assert!(length(add(at, from, -1.0)) > R, "the land has gone round under it");
        let by = Freed::new([3.8e8, 6.0e6, 0.0], WAYS, &Skies { bodies: &bodies, axes: &was });
        assert_eq!(by.of, Some(2));
        bodies[2].at = [0.0, 0.0, 3.8e8];
        assert_eq!(by.eye(&Skies { bodies: &bodies, axes: &was }).0, [0.0, 6.0e6, 3.8e8]);
    }
    /// Straight at another world from its own, one key held: there in under a minute, slower as it nears, never into it; and no beat takes it past.
    #[test]
    fn it_goes_where_it_points() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let from = [0.0, 2.0 * R, 0.0];
        for (to, share) in [(3, 0.5), (3, 2.5), (2, 0.5), (3, 1000.0), (0, 0.5)] {
            let b = *bodies.iter().find(|b| b.id == Some(to)).unwrap();
            let mut f = Freed::new(from, looking(add(b.at, from, -1.0)), &sky);
            let (mut s, dt, mut pace) = (0.0, 1.0 / 120.0, Pace::default());
            while far(&b, f.eye(&sky).0) > 1.4 * b.radius && s < 90.0 {
                f.step(&Goes { go: [0.0, 0.0, 1.0], share, ..Goes::default() }, &sky, (dt, &mut pace));
                s += dt;
                assert!(far(&b, f.eye(&sky).0) > b.radius, "into it");
            }
            println!("to body {to} at {share} a second: {s:.1} s");
            assert!(s < if share < 1.0 { 60.0 } else { 15.0 } && f.of == Some(to), "{s} s, by {:?}", f.of);
        }
    }
    /// Another world's frame takes it: told there, it is where it was and looks the same way.
    #[test]
    fn another_worlds_frame_changes_nothing() {
        let here = system();
        let (there, axes) = (here[3].at, turned(0.7));
        let sky = Skies { bodies: &here, axes: &WAYS };
        let f = Freed::new(add(there, [0.0, 2.0e7, 1.0e7], 1.0), looking([1.0, -0.3, 0.2]), &sky);
        // (The same bodies from the other world's middle, in its own land's ways.)
        let new = Skies { bodies: &[], axes: &axes };
        let moved: Vec<Body> =
            here.iter().map(|b| Body { at: new.to_land(add(b.at, there, -1.0)), key: if b.id == Some(3) { Which::Home } else { Which::Planet(7) }, ..*b }).collect();
        let next = Skies { bodies: &moved, axes: &axes };
        let (at, looks) = f.eye(&next);
        assert!(length(add(next.to_stars(at), [0.0, 2.0e7, 1.0e7], -1.0)) < 1e-3);
        assert!((0..3).all(|k| length(add(next.to_stars(looks[k]), f.looks[k], -1.0)) < 1e-12));
    }
    /// A little off a far body it is gone to all the same; and with nothing before it, it is no farther than the next world in a while.
    #[test]
    fn it_goes_to_what_is_pointed_at_and_never_runs_off() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let from = [0.0, 2.0 * R, 0.0];
        let b = bodies[3];
        let to = unit3(add(b.at, from, -1.0));
        let off = |by: f64| about(to, unit3(cross(to, [0.0, 1.0, 0.0])), by);
        assert_eq!([0.01, 0.06].map(|by| pointed(&bodies, from, off(by)).and_then(|b| b.id)), [Some(3), None]);
        let goes = |way: V3, share: f64, s: f64| {
            let (mut f, mut pace) = (Freed::new(from, looking(way), &sky), Pace::default());
            (0..(s * 120.0) as usize).for_each(|_| f.step(&Goes { go: [0.0, 0.0, 1.0], share, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace)));
            f.eye(&sky).0
        };
        assert!(far(&b, goes(off(0.01), 2.5, 16.0)) < 30.0 * b.radius);
        let out = [0.5, 2.5].map(|share| length(goes([0.0, 1.0, 0.0], share, 10.0)) / AU);
        assert!(out[0] < 0.2 && out[1] < 1.0, "{out:?} AU off after 10 s");
    }
    /// From afar a world and its moons are one dot: the world is pointed at; nearer, the moon, told from it.
    #[test]
    fn a_moon_far_off_is_not_told_from_its_world() {
        let bodies = system();
        let at_moon = |off: f64| {
            let at = [3.8e8, 0.0, off];
            pointed(&bodies, at, unit3(add(bodies[2].at, at, -1.0))).and_then(|b| b.id)
        };
        // (Its disc met it is pointed at all the same: the eye a little aside.)
        let aside = |off: f64| {
            let at = [3.8e8 + 0.001 * off, 0.0, off];
            pointed(&bodies, at, [0.0, 0.0, -1.0]).and_then(|b| b.id)
        };
        assert_eq!([at_moon(1.0e9), aside(5.0e9), aside(1.0e11)], [Some(2), Some(2), Some(1)]);
    }
    /// Turned about in the open however long, it never leans, and stops short of straight up; left alone, not a hair of it moves.
    #[test]
    fn it_never_leans_in_the_open() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let (mut f, mut pace) = (Freed::new([0.0, 9.0 * R, 0.0], WAYS, &sky), Pace::default());
        for k in 0..2000 {
            let (s, c) = (f64::from(k) * 0.07).sin_cos();
            f.step(&Goes { turn: [0.05 * s, 0.09 * c - 0.01], ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace));
            let square = (0..3).all(|k| (length(f.looks[k]) - 1.0).abs() < 1e-9 && dot(f.looks[k], f.looks[(k + 1) % 3]).abs() < 1e-9);
            assert!(square && f.looks[0][1].abs() < 1e-6 && f.looks[1][1] > 0.0 && f.up == [0.0, 1.0, 0.0], "{:?}", f.looks);
        }
        let was = f;
        f.step(&Goes::default(), &sky, (1.0 / 120.0, &mut pace));
        assert_eq!(f, was);
    }
    /// Straight down at another ground whose up is another: what it looks at does not turn round on the view; down there its up is that ground's, and it is level.
    #[test]
    fn it_comes_down_with_the_ground_under_it() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let b = bodies[3];
        for (from, share) in [([0.3, 0.2, 0.9], 0.5), ([-0.5, 0.6, 0.4], 2.5)] {
            let from = add(b.at, unit3(from), 12.0 * b.radius);
            let (mut f, mut pace) = (Freed::new(from, looking(add(b.at, from, -1.0)), &sky), Pace::default());
            f.up = f.looks[1];
            let (was, mut most) = (f.looks[0], 0.0f64);
            for _ in 0..120 * 30 {
                f.step(&Goes { go: [0.0, 0.0, 1.0], share, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace));
                most = most.max(1.0 - dot(f.looks[0], was));
            }
            assert!(most < 1e-3, "turned round by {most}");
            // (Its held-off height is over where the ground's up counts whole: put lower, as that world takes it.)
            f.p = times3(unit3(f.p), 1.05 * b.radius);
            f.about_a_body(&Skies { bodies: &[Body { at: [0.0; 3], key: Which::Home, ..b }], axes: &WAYS }, (f.p, f.p), ([0.0, 1.0, 0.0], 0.0), None);
            assert!(length(add(f.up, unit3(f.p), -1.0)) < 1e-9, "{:?}", f.up);
        }
    }
    /// Up from a ground, looking level and gone up or straight at what is above: its up is the one it left with, and nothing rolls.
    #[test]
    fn nothing_rolls_as_it_leaves() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        for go in [[0.0, 1.0, 0.0], [0.0, 0.9, 0.4]] {
            let (mut f, mut pace) = (Freed::new([0.0, 1.03 * R, 0.0], WAYS, &sky), Pace::default());
            for _ in 0..120 * 12 {
                f.step(&Goes { go, share: 0.5, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace));
                assert!(f.looks[0][1].abs() < 1e-6, "{:?}", f.looks);
            }
            assert!(length(f.p) > 5.0 * R || f.of != Some(1), "{:?}", f.p);
        }
    }
    /// Gone aside by a body one looks at: round it, still looking at it, as far from it as before; and level over a ground, along it, not off into the dark.
    #[test]
    fn it_goes_round_the_body_it_is_by() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        // (Close by and from far; aside, and up over the top of it.)
        for (far, go) in [1.8, 3.0, 8.0, 20.0].into_iter().flat_map(|far| [(far, [1.0, 0.0, 0.0]), (far, [0.0, 1.0, 0.0])]) {
            let from = [0.0, 0.0, far * R];
            let (mut f, mut pace) = (Freed::new(from, looking([0.0, 0.0, -1.0]), &sky), Pace::default());
            let mut went: f64 = 0.0;
            for _ in 0..120 * 12 {
                f.step(&Goes { go, share: 0.5, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace));
                let (at, off) = (unit3(f.p), length(f.p) / (far * R));
                went = went.max(length(add(f.p, from, -1.0)) / (far * R));
                assert!(dot(at, f.looks[2]) > 0.999 && (off - 1.0).abs() < 0.04, "from {far} radii, {go:?}: looks {}, {off} as far", dot(at, f.looks[2]));
            }
            assert!(went > 0.9, "and it went: {went}");
        }
        let (mut f, mut pace) = (Freed::new([0.0, 1.05 * R, 0.0], WAYS, &sky), Pace::default());
        for _ in 0..120 * 30 {
            f.step(&Goes { go: [0.0, 0.0, 1.0], share: 0.5, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace));
        }
        assert!((length(f.p) - 1.05 * R).abs() < 0.01 * R && f.p[1] < 0.9 * R && dot(f.looks[2], unit3(f.p)).abs() < 0.02, "{:?}", f.p);
    }
    /// At rest close over a land that turns, that land lies still under it; far off, the stars do.
    #[test]
    fn it_turns_with_the_land_close_by() {
        let (bodies, mut pace) = (system(), Pace::default());
        let moved = |high: f64, pace: &mut Pace| {
            let from = [0.3 * high, 0.2 * high, 0.9 * high];
            let mut f = Freed::new(from, looking([0.0, 0.0, -1.0]), &Skies { bodies: &bodies, axes: &WAYS });
            let was = f.eye(&Skies { bodies: &bodies, axes: &WAYS });
            (0..=100).for_each(|k| f.step(&Goes::default(), &Skies { bodies: &bodies, axes: &turned(0.003 * f64::from(k)) }, (1.0 / 120.0, pace)));
            let now = f.eye(&Skies { bodies: &bodies, axes: &turned(0.3) });
            [length(add(now.0, was.0, -1.0)) / high, length(add(now.1[2], was.1[2], -1.0))]
        };
        let (near, far) = (moved(1.3 * R, &mut pace), moved(6.0 * R, &mut pace));
        assert!(near.iter().all(|m| *m < 1e-9) && far.iter().all(|m| *m > 0.2), "{near:?}, {far:?}");
    }
    /// From the gate up into space in some twenty seconds, some ten with Shift, however far the wheel is turned; and a cliff's edge, or Shift pressed, never
    /// has it off at once.
    #[test]
    fn it_never_shoots_off() {
        let out = |share: f64| {
            let (mut high, mut s, mut pace) = (1.7, 0.0, Pace::default());
            while !is_out(high, R, false) {
                high += pace.to(f64::max(high, LEAST), share, 1.0 / 120.0) / 120.0;
                s += 1.0 / 120.0;
            }
            s
        };
        let took = [0.5, 2.5, 100.0].map(out);
        println!("into space, s: {:.1}, with Shift {:.1}, the wheel at its most {:.1}", took[0], took[1], took[2]);
        assert!((14.0..24.0).contains(&took[0]) && (7.0..14.0).contains(&took[1]) && took[2] > 6.0, "{took:?}");
        let mut pace = Pace::default();
        (0..600).for_each(|_| _ = pace.to(20.0, 0.5, 1.0 / 120.0));
        let was = pace.now();
        (0..12).for_each(|_| _ = pace.to(900.0, 0.5, 1.0 / 120.0));
        assert!(pace.now() < 1.2 * was, "over a cliff's edge: {was:.0} m/s, a tenth of a second on {:.0}", pace.now());
        (0..120).for_each(|_| _ = pace.to(20.0, 0.5, 1.0 / 120.0));
        assert!((pace.now() - 10.0).abs() < 0.1, "{}", pace.now());
    }
    #[test]
    fn it_is_untied_high_up_and_tied_again_low() {
        let out = |r: f64, high: f64, was: bool| is_out(high, r, was);
        assert_eq!([out(R, 0.019 * R, false), out(R, 0.021 * R, false), out(R, 0.019 * R, true), out(R, 0.017 * R, true)], [false, true, true, false]);
        assert_eq!([out(1.0e5, 19_000.0, false), out(1.0e5, 21_000.0, false)], [false, true], "over a small moon's hills");
    }
}
