//! The free camera out in space, untied from the world it left: kept from the body it is by, still among the stars, turned any way, gone where it
//! points, as fast as the nearest ground lets it. Told by the bodies' own numbers on the system's map, never by the world one is over: another
//! world's frame takes the eye and nothing of it changes. Pure: `desk`'s `freed.rs` puts it over the world there.
use base::sums::{atan2, cos, exp, length, sin, smooth};

use crate::ship::{V3, add, cross, dot};
use crate::space::{Body, CRUISE_TOP, Kind, frame_of, moon_sphere, within_reach};

/// Out past so large a share of its world's radius over the ground (some 130 km on an Earth), at least so high, m, it is untied: tied, its way bends
/// round with the ground. Tied to it again under so much of that.
const LEAVES: (f64, f64, f64) = (0.02, 20_000.0, 0.9);
/// A moon holds it within so many of its radii at least: a small one's own pull ends under its hills.
const BY_MOON: f64 = 8.0;
/// By a body its up is the view's, wholly within so many of its radii over its ground, not at all from the second: in the open there is no level.
const LEVEL_BY: [f64; 2] = [1.5, 4.0];
/// The view comes level by it in about so long, s, while it is moved.
const LEVELS: f64 = 0.6;
/// Straight away from a ground it goes so many times faster than towards it or along it, and as fast off that ground on a slanting way, down to this
/// one (a sine, 20 degrees up): from so high over it, m, wholly from so high.
const AWAY: (f64, f64, [f64; 2]) = (3.0, 0.35, [5.0, 100.0]);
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
const LEAST: f64 = 20.0;
const MOST: f64 = 20.0;

/// The eye: from which body's middle it is kept (its place on the system's map), where from there, its right, up and back. All in the
/// system's ways, which turn with nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Freed {
    pub of: Option<u32>,
    pub p: V3,
    pub looks: [V3; 3],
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

/// How many times as fast as along it or down to it one goes, so high over a ground, m, one's way so far up from it (1 straight up): nothing is before
/// one there. Not by the ground, where one looks about.
pub fn climbs(high: f64, up: f64) -> f64 {
    let free = smooth(AWAY.2[0], AWAY.2[1], high) * smooth(0.0, AWAY.1 / 2.0, up);
    1.0 + (AWAY.0 / up.max(AWAY.1) - 1.0) * free
}

impl Freed {
    /// From an eye over the world there: where it is from its middle, its right, up and back, in its land's ways.
    pub fn new(at: V3, looks: [V3; 3], sky: &Skies) -> Freed {
        let of = sky.holds(at);
        Freed { of, p: sky.to_stars(add(at, sky.of(of), -1.0)), looks: looks.map(|v| sky.to_stars(v)) }
    }
    /// Where it is over the world there, from its middle, and its right, up and back, in its land's ways.
    pub fn eye(&self, sky: &Skies) -> (V3, [V3; 3]) {
        (add(sky.of(self.of), sky.to_land(self.p), 1.0), self.looks.map(|v| sky.to_land(v)))
    }
    /// A beat of it, `dt` s.
    pub fn step(&mut self, a: &Goes, sky: &Skies, dt: f64) {
        if a.go == [0.0; 3] && a.turn == [0.0; 2] {
            return;
        }
        let (mut at, _) = self.eye(sky);
        let near = sky.bodies.iter().map(|b| (b, (far(b, at) - b.radius) / b.radius)).min_by(|a, b| a.1.total_cmp(&b.1));
        let level = near.map_or(([0.0; 3], 0.0), |(b, n)| (sky.to_stars(unit3(add(at, b.at, -1.0))), 1.0 - smooth(LEVEL_BY[0], LEVEL_BY[1], n)));
        self.turned(a.turn, level, dt);
        let [right, up, mut back] = self.looks;
        if let Some(b) = pointed(sky.bodies, at, sky.to_land(times3(back, -1.0))).filter(|_| a.go[2] > 0.0) {
            let to = sky.to_stars(unit3(add(at, b.at, -1.0)));
            let by = smooth(STRAIGHT[0], STRAIGHT[1], far(b, at) / b.radius);
            back = unit3(add(times3(back, 1.0 - by), to, by));
        }
        let way = add(add(times3(right, a.go[0]), up, a.go[1]), back, -a.go[2]);
        let asked = length(way);
        if asked > 0.0 {
            let way = sky.to_land(times3(way, 1.0 / asked));
            at = add(at, way, speed(sky.bodies, at, way, a.share) * asked.min(1.0) * dt);
        }
        for b in sky.bodies {
            let (off, least) = (add(at, b.at, -1.0), least(b));
            if length(off) < least && b.at != [0.0; 3] {
                at = add(b.at, unit3(off), least);
            }
        }
        at = within_reach(sky.bodies, at);
        self.of = sky.holds(at);
        self.p = sky.to_stars(add(at, sky.of(self.of), -1.0));
    }
    /// Turned left and down, then a little nearer to level: round the way that is up there, so much of it as counts, as on the ground; round its own
    /// where it looks nearly along that, and in the open.
    fn turned(&mut self, [left, down]: [f64; 2], (level, counts): (V3, f64), dt: f64) {
        let [_, up, back] = self.looks;
        let along = dot(back, level).abs();
        let own = smooth(0.85, 0.97, along).max(1.0 - counts);
        let side = if dot(up, level) < 0.0 { -1.0 } else { 1.0 };
        let axis = unit3(add(times3(up, own), level, side * (1.0 - own)));
        let [right, up, back] = self.looks.map(|v| about(v, axis, left));
        let (up, back) = (about(up, right, -down), about(back, right, -down));
        // (Rolled about its own way ahead till its right lies level, the less the more it looks straight up or down.)
        let lies = cross(level, back);
        let roll = atan2(dot(lies, up), dot(lies, right)) * (1.0 - exp(-dt / LEVELS)) * length(lies) * counts;
        let back = unit3(back);
        let right = unit3(add(about(right, back, roll), back, -dot(about(right, back, roll), back)));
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
/// How fast it goes there, that way (a unit long), m/s: so large a share a second of what is left to the ground that lets it least; and of how far
/// off what is ahead is, or with nothing there, as in the open (`OPEN`): it never runs off into the dark.
pub fn speed(bodies: &[Body], at: V3, way: V3, share: f64) -> f64 {
    let lets = |b: &Body| {
        let to = add(b.at, at, -1.0);
        let (off, over) = (length(to), length(to) - if b.at == [0.0; 3] { b.radius } else { least(b) });
        over.max(LEAST) * climbs(over, -dot(to, way) / off.max(1.0))
    };
    let ahead = |b: &Body| {
        let to = add(b.at, at, -1.0);
        length(to) * smooth(AHEAD[1], AHEAD[0], dot(to, way) / length(to).max(1.0))
    };
    let open = bodies.iter().map(ahead).fold(OPEN, f64::max);
    (share.min(MOST) * bodies.iter().map(lets).fold(open, f64::min)).min(CRUISE_TOP)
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
            let (mut s, dt) = (0.0, 1.0 / 120.0);
            while far(&b, f.eye(&sky).0) > 1.4 * b.radius && s < 90.0 {
                f.step(&Goes { go: [0.0, 0.0, 1.0], share, ..Goes::default() }, &sky, dt);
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
            let mut f = Freed::new(from, looking(way), &sky);
            (0..(s * 120.0) as usize).for_each(|_| f.step(&Goes { go: [0.0, 0.0, 1.0], share, ..Goes::default() }, &sky, 1.0 / 120.0));
            f.eye(&sky).0
        };
        assert!(far(&b, goes(off(0.01), 2.5, 12.0)) < 30.0 * b.radius);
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
    /// Turned right round, up over the top and on, no way of it is stopped; by a body it comes level; and left alone, not a hair of it moves.
    #[test]
    fn it_turns_any_way_and_comes_level() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let mut f = Freed::new([0.0, 9.0 * R, 0.0], WAYS, &sky);
        let mut lowest: f64 = 1.0;
        for _ in 0..240 {
            f.step(&Goes { turn: [0.0, -core::f64::consts::TAU / 240.0], ..Goes::default() }, &sky, 1.0 / 120.0);
            lowest = lowest.min(dot(f.looks[2].map(|c| -c), [0.0, 0.0, -1.0]));
            let square = (0..3).all(|k| (length(f.looks[k]) - 1.0).abs() < 1e-9 && dot(f.looks[k], f.looks[(k + 1) % 3]).abs() < 1e-9);
            assert!(square, "{:?}", f.looks);
        }
        assert!(lowest < -0.9, "it looked behind it over the top: {lowest}");
        assert!((0..3).all(|k| length(add(f.looks[k], WAYS[k], -1.0)) < 1e-6), "all round and back: {:?}", f.looks);
        f.p = [0.0, 2.2 * R, 0.0];
        f.looks = [[0.8, 0.6, 0.0], [-0.6, 0.8, 0.0], [0.0, 0.0, 1.0]];
        for k in 0..600 {
            f.step(&Goes { turn: [0.002 * f64::from(k % 2 * 2 - 1), 0.0], ..Goes::default() }, &sky, 1.0 / 120.0);
        }
        assert!(f.looks[0][1].abs() < 1e-3, "level: {:?}", f.looks[0]);
        let was = f;
        f.step(&Goes::default(), &sky, 1.0 / 120.0);
        assert_eq!(f, was);
    }
    /// From the gate up into space in some fifteen seconds, a few with Shift, not much longer on a slanting way; by the ground no faster than along it.
    #[test]
    fn it_climbs_out_soon() {
        let out = |share: f64, up: f64| {
            let (mut high, mut s) = (1.7, 0.0);
            while !is_out(high, R, false) {
                high += share * high.max(LEAST) * climbs(high, up) * up / 120.0;
                s += 1.0 / 120.0;
            }
            s
        };
        let took = [(0.5, 1.0), (2.5, 1.0), (0.5, 0.35), (2.5, 0.17)].map(|(s, up)| out(s, up));
        println!("into space, s: straight up {:.1}, with Shift {:.1}; 20 degrees up {:.1}; 10 up with Shift {:.1}", took[0], took[1], took[2], took[3]);
        assert!(took[0] < 16.0 && took[1] < 4.0 && took[2] < 20.0 && took[3] < 10.0, "{took:?}");
        assert_eq!([climbs(4.0, 1.0), climbs(5000.0, 0.0), climbs(5000.0, -1.0)], [1.0; 3]);
    }
    #[test]
    fn it_is_untied_high_up_and_tied_again_low() {
        let out = |r: f64, high: f64, was: bool| is_out(high, r, was);
        assert_eq!([out(R, 0.019 * R, false), out(R, 0.021 * R, false), out(R, 0.019 * R, true), out(R, 0.017 * R, true)], [false, true, true, false]);
        assert_eq!([out(1.0e5, 19_000.0, false), out(1.0e5, 21_000.0, false)], [false, true], "over a small moon's hills");
    }
}
