//! The free camera out in space, untied from the world it left: kept from a body, turning with its land close by and still among the stars farther off. Three
//! of them (`Camera`; the owner, 2026-12-31): one that goes exactly where it looks and is drawn to nothing; one that flies over a body as over its ground,
//! however high; one that goes round a body held in the middle (`round.rs`). As fast as a ship, and speeding up as one does (`pace.rs`). Told by the bodies' own
//! numbers on the system's map, never by the world one is over: another world's frame takes the eye and nothing of it changes. Pure: `desk`'s `freed.rs`
//! puts it over the world there.
use base::sums::{asin, atan2, cos, exp, length, sin, smooth};

use crate::drive::grows_in;
use crate::ship::{FLIGHT, V3, add, cross, dot};
use crate::space::{Body, Kind, frame_of, moon_sphere, within_reach};

mod pace;
mod round;
pub use pace::{Pace, Push, allows};
pub use round::Round;

/// Out past so large a share of its world's radius over the ground (some 130 km on an Earth), at least so high, m, it is untied: tied, its way bends
/// round with the ground. Tied to it again under so much of that.
const LEAVES: (f64, f64, f64) = (0.02, 20_000.0, 0.9);
/// A moon holds it within so many of its radii at least: a small one's own pull ends under its hills.
const BY_MOON: f64 = 8.0;
/// Coming down to a body, that body's up becomes the view's: not yet at so many of its radii over its ground, wholly from the first on. Going up again it
/// keeps the up it has: nothing rolls as one leaves.
const LEVEL_BY: [f64; 2] = [0.03, 0.3];
/// The same as it flies over that body as over its ground, whose up it then takes in about so long, s, begun low.
const LEVEL_OVER: [f64; 2] = [0.1, 1.5];
const TAKES: f64 = 0.3;
/// Going aside is level while the view's right is no farther from level than the first (its sine), and its own past the second.
const LEANS: [f64; 2] = [0.3, 0.7];
/// One is flown over so where it is pointed at from within so many of its radii: from farther, the one that is by.
const BY: f64 = 60.0;
/// It turns with the land of the world there within so many radii over it, not at all from the second: at rest close by, the land lies still.
const WITH_LAND: [f64; 2] = [0.5, 3.0];
/// So near straight up or down it may be turned (a sine).
const STEEPEST: f64 = 0.9998;
/// The view comes level in about so long, s, while it is moved.
const LEVELS: f64 = 0.25;
/// Pointed at within so much of the middle (its sine, 2 degrees), though too small to aim at.
const POINTED: f64 = 0.0349;
/// A moon seen no farther from its planet than so much (a sine, 0.6 degrees) is not told from it: the planet is what one points at.
const APART: f64 = 0.0105;
/// A world whose own land is not under the eye yet (it is being made), only its ball far too plain from close, is kept off by this share of its
/// radius: it goes on down as that world takes it; a sun by the second.
const OFF: [f64; 2] = [0.25, 0.02];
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
/// Which camera it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Camera {
    /// It goes where it looks.
    #[default]
    Fly,
    /// It flies over that body as over its ground.
    Over(u32),
    /// It goes round one.
    Round(Round),
}
impl Camera {
    /// The body it goes by.
    pub fn of(&self) -> Option<u32> {
        match self {
            Camera::Fly => None,
            Camera::Over(id) => Some(*id),
            Camera::Round(r) => Some(r.of),
        }
    }
    /// The next one, from there: by the body looked at (`way`, a unit long; none low over a ground, whose world it is then), else by the one that is by.
    pub fn next(&self, sky: &Skies, at: V3, way: Option<V3>) -> Camera {
        let own = || sky.bodies.iter().find(|b| b.at == [0.0; 3]);
        let by = |most: f64| match way {
            Some(way) => pointed(sky.bodies, at, way).filter(|b| far(b, at) < most * b.radius).or_else(|| sky.body(sky.holds(at))),
            None => own(),
        };
        match self {
            Camera::Fly => by(BY).and_then(|b| b.id).map_or(Camera::Fly, Camera::Over),
            Camera::Over(_) => by(f64::INFINITY).and_then(|b| Round::new(b, at)).map_or(Camera::Fly, Camera::Round),
            Camera::Round(_) => Camera::Fly,
        }
    }
}
/// What is asked of it in a beat: to its right, up and ahead, -1 to 1 each; turned left and down, radians; how many times as
/// fast as a ship.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Goes {
    pub go: V3,
    pub turn: [f64; 2],
    pub times: f64,
}
/// Where the bodies are from the world one is over, in its land's ways, and those ways in the system's.
#[derive(Clone, Copy)]
pub struct Skies<'a> {
    pub bodies: &'a [Body],
    pub axes: &'a [V3; 3],
}
impl Skies<'_> {
    pub fn to_stars(&self, v: V3) -> V3 {
        [0, 1, 2].map(|i| self.axes[0][i] * v[0] + self.axes[1][i] * v[1] + self.axes[2][i] * v[2])
    }
    pub fn to_land(&self, v: V3) -> V3 {
        self.axes.map(|a| dot(a, v))
    }
    fn body(&self, id: Option<u32>) -> Option<&Body> {
        self.bodies.iter().find(|b| b.id == id)
    }
    fn of(&self, id: Option<u32>) -> V3 {
        self.body(id).map_or([0.0; 3], |b| b.at)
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
/// How much of a body's up is the view's by how high over it one was and is (`LEVEL_BY`).
fn levels([all, none]: [f64; 2], b: &Body, was: V3, at: V3) -> [f64; 2] {
    [was, at].map(|v| 1.0 - smooth(all, none, (far(b, v) - b.radius) / b.radius))
}
/// How much nearer that brings it: come down alone.
fn nearer(from: f64, on: f64) -> f64 {
    match () {
        () if on >= 1.0 => 1.0,
        () if on > from => 1.0 - (1.0 - on) / (1.0 - from),
        () => 0.0,
    }
}
/// The way aside over a body, `out` the way out from it: level, so that its height is kept though one looks a little beside it; its own as the view leans.
fn aside(right: V3, out: V3) -> V3 {
    let off = dot(right, out);
    unit3(add(right, out, -off * (1.0 - smooth(LEANS[0], LEANS[1], off.abs()))))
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
        // (Low over a body its up is that ground's, as nearly as the view stands; leaning, or farther off, the view's own: looking at a body from out there
        // with the way out from it for an up, the mouse would only spin the view.)
        let low = nearest(sky.bodies, at).filter(|n| n.1 < LEVEL_BY[1]);
        let out = low.map_or(looks[1], |(b, _)| sky.to_stars(unit3(add(at, b.at, -1.0))));
        let up = add(out, looks[0], -dot(out, looks[0]));
        let up = if length(up) > 0.05 { unit3(up) } else { looks[1] };
        Freed { of, p: sky.to_stars(add(at, sky.of(of), -1.0)), looks, up, land: None }
    }
    /// Where it is over the world there, from its middle, and its right, up and back, in its land's ways.
    pub fn eye(&self, sky: &Skies) -> (V3, [V3; 3]) {
        (add(sky.of(self.of), sky.to_land(self.p), 1.0), self.looks.map(|v| sky.to_land(v)))
    }
    /// A beat of it, `dt` s, as fast as its pace has come to.
    pub fn step(&mut self, a: &Goes, sky: &Skies, (dt, pace): (f64, &mut Pace), camera: &mut Camera) {
        match camera {
            Camera::Fly => self.flies(a, sky, (dt, pace), None),
            Camera::Over(id) => self.flies(a, sky, (dt, pace), sky.body(Some(*id))),
            Camera::Round(r) => {
                pace.rests();
                self.goes_round(r, a, sky, dt);
            }
        }
    }
    /// Gone where it looks; `over`: over that body, as over its ground.
    fn flies(&mut self, a: &Goes, sky: &Skies, (dt, pace): (f64, &mut Pace), over: Option<&Body>) {
        self.with_land(sky, over.is_some());
        if over.is_none() && a.go == [0.0; 3] && a.turn == [0.0; 2] && pace.now() == 0.0 {
            return;
        }
        let (was, _) = self.eye(sky);
        _ = self.turned(a.turn);
        let [right, up, back] = self.looks;
        let right = over.map_or(right, |b| aside(right, sky.to_stars(unit3(add(was, b.at, -1.0)))));
        let way = add(add(times3(right, a.go[0]), up, a.go[1]), back, -a.go[2]);
        let much = length(way);
        let way = if much > 0.0 { times3(way, 1.0 / much) } else { pace.way() };
        let [most, left] = allows(sky.bodies, was, sky.to_land(way), None);
        let v = sky.to_land(pace.on(&Push { way, much, most, left, grows: grows_in(sky.bodies, was, &FLIGHT), times: a.times }, dt));
        let mut at = add(was, v, dt);
        if let Some(b) = over {
            // (Gone level, as high as before: a beat's way is straight.)
            let from = add(was, b.at, -1.0);
            at = add(b.at, unit3(add(at, b.at, -1.0)), length(from) + dot(unit3(from), v) * dt);
        }
        for b in sky.bodies {
            let (off, least) = (add(at, b.at, -1.0), least(b));
            if length(off) < least && b.at != [0.0; 3] {
                at = add(b.at, unit3(off), least);
            }
        }
        at = within_reach(sky.bodies, at);
        match over {
            Some(b) => self.over(sky, (was, at), b, (dt, pace)),
            None => self.nears_a_ground(sky, was, at),
        }
        self.levelled(dt);
        self.of = over.map_or_else(|| sky.holds(at), |b| b.id);
        self.p = sky.to_stars(add(at, sky.of(self.of), -1.0));
    }
    /// The land of the world there has turned since the last beat: it goes round with it, close by, or however high as it flies over it (`over`); else
    /// among the stars farther off it stays.
    fn with_land(&mut self, sky: &Skies, over: bool) {
        let Some(own) = sky.bodies.iter().find(|b| b.at == [0.0; 3]) else { return };
        let was = self.land.replace((own.id, *sky.axes));
        let Some((_, was)) = was.filter(|(id, was)| *id == own.id && self.of == own.id && was != sky.axes) else { return };
        let (mut round, mut same) = ([0.0; 3], -1.0);
        for (a, b) in was.iter().zip(sky.axes) {
            (round, same) = (add(round, cross(*a, *b), 0.5), same + dot(*a, *b));
        }
        let turned = length(round);
        let far = if over { 0.0 } else { smooth(WITH_LAND[0], WITH_LAND[1], (length(self.p) - own.radius) / own.radius) };
        let by = atan2(turned, same / 2.0) * (1.0 - far);
        if turned > 1e-15 && by > 0.0 {
            let axis = times3(round, 1.0 / turned);
            (self.p, self.up, self.looks) = (about(self.p, axis, by), about(self.up, axis, by), self.looks.map(|v| about(v, axis, by)));
        }
    }
    /// Gone from one place to another over a body: all of it turned with the way out from it, which it takes for its up as it comes down.
    fn over(&mut self, sky: &Skies, (was, at): (V3, V3), b: &Body, (dt, pace): (f64, &mut Pace)) {
        let [before, now] = [was, at].map(|v| sky.to_stars(unit3(add(v, b.at, -1.0))));
        let (axis, by) = between(before, now, self.looks[0]);
        let round = |v: V3| about(v, axis, by);
        (self.up, self.looks) = (round(self.up), self.looks.map(round));
        pace.turned(round);
        let [from, on] = levels(LEVEL_OVER, b, was, at);
        let share = if on >= 1.0 { 1.0 - exp(-dt / TAKES) } else { nearer(from, on) };
        self.leans_to(now, share);
    }
    /// Its up so much nearer to a way.
    fn leans_to(&mut self, up: V3, share: f64) {
        if share > 0.0 {
            let (axis, by) = between(self.up, up, self.looks[0]);
            self.up = unit3(about(self.up, axis, by * share));
        }
    }
    /// Gone from one place to another close over a body: its up goes round with the way out from it, and nears that as it comes down.
    fn nears_a_ground(&mut self, sky: &Skies, was: V3, at: V3) {
        let Some((b, _)) = nearest(sky.bodies, at) else { return };
        let [from, on] = levels(LEVEL_BY, b, was, at);
        if on <= 0.0 {
            return;
        }
        let [before, now] = [was, at].map(|v| sky.to_stars(unit3(add(v, b.at, -1.0))));
        let (axis, by) = between(before, now, self.looks[0]);
        self.up = about(self.up, axis, by * on);
        self.leans_to(now, nearer(from, on));
    }
    /// Turned left round its up, then down, as far as straight up or down; gives that turn.
    fn turned(&mut self, [left, down]: [f64; 2]) -> impl Fn(V3) -> V3 + use<> {
        let (axis, right) = (self.up, about(self.looks[0], self.up, left));
        let lies = asin(dot(self.looks[2], axis).clamp(-1.0, 1.0));
        let most = asin(STEEPEST);
        let down = (lies + down).clamp(lies.min(-most), lies.max(most)) - lies;
        let turn = move |v: V3| about(about(v, axis, left), right, -down);
        self.looks = self.looks.map(&turn);
        turn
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::Which;

    pub const R: f64 = 6.0e6;
    const AU: f64 = 1.5e11;
    fn body(key: Which, id: u32, at: V3, radius: f64, mass: f64, sphere: f64) -> Body {
        Body { key, id: Some(id), at, radius, mass, sphere }
    }
    /// A sun, two worlds and the first one's moon, from the first one's middle.
    pub fn system() -> Vec<Body> {
        vec![
            body(Which::Home, 1, [0.0; 3], R, 1.0, 1.5e9),
            body(Which::Sun, 0, [0.0, 0.0, AU], 7.0e8, 333_000.0, f64::INFINITY),
            body(Which::Moon(0), 2, [3.8e8, 0.0, 0.0], 1.7e6, 0.012, 0.0),
            body(Which::Planet(1), 3, [0.6 * AU, 0.0, 0.2 * AU], 3.0e6, 0.1, 1.0e9),
        ]
    }
    pub const WAYS: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    /// The land's ways in the system's, its world turned so far round its axis.
    fn turned(by: f64) -> [V3; 3] {
        WAYS.map(|v| about(v, [0.0, 1.0, 0.0], by))
    }
    pub fn looking(to: V3) -> [V3; 3] {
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
    /// So long of it in a camera, asked all along the same.
    fn goes(f: &mut Freed, sky: &Skies, camera: Camera, (go, times, s): (V3, f64, f64)) -> Pace {
        let (mut pace, mut camera) = (Pace::default(), camera);
        (0..(s * 120.0) as usize).for_each(|_| f.step(&Goes { go, times, ..Goes::default() }, sky, (1.0 / 120.0, &mut pace), &mut camera));
        pace
    }
    /// Straight at another world from its own, one key held: there in a minute or two as a ship is, sooner with Shift, slower as it nears, never into it; and
    /// no beat takes it past.
    #[test]
    fn it_goes_where_it_points() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let from = [0.0, 2.0 * R, 0.0];
        for (to, times) in [(3, 1.0), (3, 5.0), (2, 1.0), (3, 200.0), (0, 1.0)] {
            let b = *bodies.iter().find(|b| b.id == Some(to)).unwrap();
            let mut f = Freed::new(from, looking(add(b.at, from, -1.0)), &sky);
            let (mut s, dt, mut pace) = (0.0, 1.0 / 120.0, Pace::default());
            while far(&b, f.eye(&sky).0) > 1.4 * b.radius && s < 200.0 {
                f.step(&Goes { go: [0.0, 0.0, 1.0], times, ..Goes::default() }, &sky, (dt, &mut pace), &mut Camera::Fly);
                s += dt;
                assert!(far(&b, f.eye(&sky).0) > b.radius, "into it");
            }
            println!("to body {to}, {times} times a ship: {s:.1} s");
            assert!(s < if times > 1.0 { 45.0 } else { 120.0 } && f.of == Some(to), "{s} s, by {:?}", f.of);
        }
    }
    /// Flying, nothing draws it: a little off a world it goes by it, straight, and aside by one it goes straight on; the view turns by the hand alone.
    #[test]
    fn nothing_draws_it_as_it_flies() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let b = bodies[2];
        let from = add(b.at, [0.0, 0.0, 60.0 * b.radius], 1.0);
        let way = unit3([0.03, 0.0, -1.0]);
        for (go, way) in [([0.0, 0.0, 1.0], way), ([1.0, 0.0, 0.0], unit3(cross(way, [0.0, 1.0, 0.0])))] {
            let mut f = Freed::new(from, looking(unit3([0.03, 0.0, -1.0])), &sky);
            f.up = [0.0, 1.0, 0.0];
            let was = f.looks;
            goes(&mut f, &sky, Camera::Fly, (go, 1.0, 20.0));
            let went = add(f.eye(&sky).0, from, -1.0);
            assert!(length(went) > 5.0 * b.radius && length(cross(unit3(went), way)) < 1e-9, "{went:?}");
            assert!((0..3).all(|k| length(add(f.looks[k], was[k], -1.0)) < 1e-9), "{:?}", f.looks);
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
    /// A far body is pointed at from a little off it; and the camera after flying is over the one looked at from near, or by; then round it; then flying.
    #[test]
    fn the_next_camera_is_by_what_one_looks_at() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let from = [0.0, 2.0 * R, 0.0];
        let to = unit3(add(bodies[3].at, from, -1.0));
        let off = |by: f64| about(to, unit3(cross(to, [0.0, 1.0, 0.0])), by);
        assert_eq!([0.01, 0.06].map(|by| pointed(&bodies, from, off(by)).and_then(|b| b.id)), [Some(3), None]);
        let by_moon = add(bodies[2].at, [0.0, 0.0, 40.0 * bodies[2].radius], 1.0);
        let next = |c: Camera, at: V3, way: Option<V3>| c.next(&sky, at, way);
        assert_eq!(next(Camera::Fly, from, Some(to)), Camera::Over(1), "a world too far to be flown over");
        assert_eq!(next(Camera::Fly, by_moon, Some([0.0, 0.0, -1.0])), Camera::Over(2));
        assert_eq!(next(Camera::Over(2), from, Some(to)).of(), Some(3), "round what is looked at, however far");
        assert_eq!(next(Camera::Over(1), from, Some([0.0, 1.0, 0.0])).of(), Some(1), "round the one it is by");
        assert_eq!(next(Camera::Over(1), [0.0, R + 2.0, 0.0], None).of(), Some(1), "low down, its own world whatever is looked at");
        let Camera::Round(r) = next(Camera::Over(2), from, Some(to)) else { panic!() };
        assert_eq!(next(Camera::Round(r), from, None), Camera::Fly);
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
            f.step(&Goes { turn: [0.05 * s, 0.09 * c - 0.01], ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace), &mut Camera::Fly);
            let square = (0..3).all(|k| (length(f.looks[k]) - 1.0).abs() < 1e-9 && dot(f.looks[k], f.looks[(k + 1) % 3]).abs() < 1e-9);
            assert!(square && f.looks[0][1].abs() < 1e-6 && f.looks[1][1] > 0.0 && f.up == [0.0, 1.0, 0.0], "{:?}", f.looks);
        }
        let was = f;
        f.step(&Goes::default(), &sky, (1.0 / 120.0, &mut pace), &mut Camera::Fly);
        assert_eq!(f, was);
    }
    /// Put out there looking straight at a body, or flying over it so, it turns aside from it as the hand has it.
    #[test]
    fn looking_at_a_body_it_turns_as_the_hand_has_it() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        for (mut camera, far) in [(Camera::Fly, 6.0), (Camera::Over(1), 6.0), (Camera::Fly, 1.5)] {
            let mut f = Freed::new([0.0, 0.0, far * R], looking([0.0, 0.0, -1.0]), &sky);
            (0..20).for_each(|_| f.step(&Goes { turn: [0.01, 0.0], ..Goes::default() }, &sky, (1.0 / 120.0, &mut Pace::default()), &mut camera));
            assert!((f.looks[2][0].asin() - 0.2).abs() < 1e-6 && f.looks[0][1].abs() < 1e-9, "{:?}", f.looks);
        }
    }
    /// Going aside over a body keeps its height, though one looks some degrees beside it.
    #[test]
    fn going_aside_keeps_its_height() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        for off in [0.0, 0.02, 0.2] {
            let (mut f, mut pace) = (Freed::new([0.0, 0.0, 6.0 * R], looking(unit3([off, 0.0, -1.0])), &sky), Pace::default());
            for _ in 0..1200 {
                f.step(&Goes { go: [-1.0, 0.0, 0.0], times: 1.0, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace), &mut Camera::Over(1));
            }
            let (p, _) = f.eye(&sky);
            assert!((length(p) / R - 6.0).abs() < 1e-6 && p[0].atan2(p[2]).abs() > 0.05, "{off}: {} radii, {:?}", length(p) / R, p);
        }
    }
    /// Straight down at another ground whose up is another: what it looks at does not turn round on the view; down there its up is that ground's, and it is level.
    #[test]
    fn it_comes_down_with_the_ground_under_it() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let b = bodies[3];
        for (from, times) in [([0.3, 0.2, 0.9], 1.0), ([-0.5, 0.6, 0.4], 5.0)] {
            let from = add(b.at, unit3(from), 12.0 * b.radius);
            let (mut f, mut pace) = (Freed::new(from, looking(add(b.at, from, -1.0)), &sky), Pace::default());
            f.up = f.looks[1];
            let (was, mut most) = (f.looks[0], 0.0f64);
            for _ in 0..120 * 40 {
                f.step(&Goes { go: [0.0, 0.0, 1.0], times, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace), &mut Camera::Fly);
                most = most.max(1.0 - dot(f.looks[0], was));
            }
            assert!(most < 1e-3, "turned round by {most}");
            // (Its held-off height is over where the ground's up counts whole: put lower, as that world takes it.)
            f.p = times3(unit3(f.p), 1.02 * b.radius);
            f.nears_a_ground(&Skies { bodies: &[Body { at: [0.0; 3], key: Which::Home, ..b }], axes: &WAYS }, f.p, f.p);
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
            for _ in 0..120 * 20 {
                f.step(&Goes { go, times: 5.0, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace), &mut Camera::Fly);
                assert!(f.looks[0][1].abs() < 1e-6, "{:?}", f.looks);
            }
            assert!(length(f.p) > 5.0 * R || f.of != Some(1), "{:?}", f.p);
        }
    }
    /// Flown over as over its ground, from close by and from far: gone aside, over the top of it or level, it goes round it, as far off as before, the body where it
    /// was on the view; let go, it slows on the same way round.
    #[test]
    fn it_flies_over_a_body_as_over_its_ground() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let each = [1.1, 3.0, 20.0].into_iter().flat_map(|far| [(far, [1.0, 0.0, 0.0], -1.0), (far, [0.0, 1.0, 0.0], -1.0), (far, [0.0, 0.0, 1.0], 0.0)]);
        for (far, go, down) in each {
            let from = [0.0, 0.0, far * R];
            let (mut f, mut pace) = (Freed::new(from, looking(if down < 0.0 { [0.0, 0.0, -1.0] } else { [0.0, 1.0, 0.0] }), &sky), Pace::default());
            if down == 0.0 {
                (f.looks, f.up) = ([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]], [0.0, 0.0, 1.0]);
            }
            let mut went: f64 = 0.0;
            for k in 0..120 * 30 {
                let go = if k < 120 * 26 { go } else { [0.0; 3] };
                f.step(&Goes { go, times: 1.0, ..Goes::default() }, &sky, (1.0 / 120.0, &mut pace), &mut Camera::Over(1));
                let (at, off) = (unit3(f.p), length(f.p) / (far * R));
                went = went.max(length(add(f.p, from, -1.0)) / (far * R));
                let sees = dot(at, f.looks[2]);
                assert!((sees + down).abs() < 1e-3 && (off - 1.0).abs() < 1e-3, "from {far} radii, {go:?}: looks {sees}, {off} as far");
            }
            assert!(went > 0.6 && pace.now() == 0.0, "and it went: {went}");
        }
    }
    /// At rest close over a land that turns, that land lies still under it; far off, the stars do, but as it flies over it.
    #[test]
    fn it_turns_with_the_land_close_by() {
        let (bodies, mut pace) = (system(), Pace::default());
        let moved = |high: f64, pace: &mut Pace, mut camera: Camera| {
            let from = [0.3 * high, 0.2 * high, 0.9 * high];
            let mut f = Freed::new(from, looking([0.0, 0.0, -1.0]), &Skies { bodies: &bodies, axes: &WAYS });
            let was = f.eye(&Skies { bodies: &bodies, axes: &WAYS });
            (0..=100).for_each(|k| f.step(&Goes::default(), &Skies { bodies: &bodies, axes: &turned(0.003 * f64::from(k)) }, (1.0 / 120.0, pace), &mut camera));
            let now = f.eye(&Skies { bodies: &bodies, axes: &turned(0.3) });
            [length(add(now.0, was.0, -1.0)) / high, length(add(now.1[2], was.1[2], -1.0))]
        };
        let (near, far) = (moved(1.3 * R, &mut pace, Camera::Fly), moved(6.0 * R, &mut pace, Camera::Fly));
        assert!(near.iter().all(|m| *m < 1e-9) && far.iter().all(|m| *m > 0.2), "{near:?}, {far:?}");
        // (Flown over as over its ground, it lies still however high.)
        let over = moved(6.0 * R, &mut pace, Camera::Over(1));
        assert!(over[0] < 1e-9, "{over:?}");
    }
    #[test]
    fn it_is_untied_high_up_and_tied_again_low() {
        let out = |r: f64, high: f64, was: bool| is_out(high, r, was);
        assert_eq!([out(R, 0.019 * R, false), out(R, 0.021 * R, false), out(R, 0.019 * R, true), out(R, 0.017 * R, true)], [false, true, true, false]);
        assert_eq!([out(1.0e5, 19_000.0, false), out(1.0e5, 21_000.0, false)], [false, true], "over a small moon's hills");
    }
}
