//! The suns as they truly are (docs/rust-plan/19-the-suns): each one's light as an eye has it, its face, its flares; what the card draws of them (`Told`,
//! draw/shaders/suns.wgsl); the eye's own white.
use base::sums::{acos, asin, atan2, exp, log, log10, pow, sin, sin_cos, smooth};
use rules::bodies::SystemBody;
use rules::collapsed::{collapsed, from_its_world};
use rules::dead::{Flash, beam, flash, looks_at, turns_in};
use rules::ephemeris::EARTH_PACE;
use rules::face::{Face, Flare, Flares, RAINS, Rained, SmallFlares, THROWN_SEEN, Thrown, both, color_of, face_of, flare_of};
use rules::heavens::{AU_M, Heavens, SkySystem, covered};
use rules::light::air::{SUN_WIDE, sun_left};
use rules::light::star_light::eye_share;
use rules::light::{SUN_CD, V3, each, lum};
use rules::sky::SUN_RADIUS_AU;
use rules::showers::{SHOWERS, Shower, showers_on};
use rules::spots::{SPOTS, Spot, spots_on};
use rules::oval::{Oval, oval_of};
use rules::stars::{Star, StellarKind};
use rules::system::StarSystem;
use rules::vec3::{add3, cross3, dot3, scale3};
use std::f64::consts::PI;

use super::eye::Room;
use super::given::{SUNS, Seen};
use super::hour::{Hour, in_sky};
use super::light::LandLight;
use super::looks::{DEAD, HOLE, HOLE_BARE, HOLE_DISC, Look, SHOWN_FROM, SHOWN_WIDE};
use super::regions::{ARCHES, FANS, REGIONS, Stands};
use super::{Eye, ORBIT_FROM, Sky, UP};

/// How much of the way to white the eye takes its suns' light: at 0 the land is as red as its sun, at 1 white under any (the owner's to set at step 6).
pub const WHITENS: f64 = 0.6;
/// The least of a colour its suns' light holds for the eye to make up for, a share of its strength: the coolest true star's blue. An ember's sun gives no blue at all, and an eye that made
/// up for that turned the little blue of a lamp, a screen or the dusk seventy times stronger: a cabin and a shade pure blue (ticket 190).
const LEAST: f64 = 0.25;
/// From so little light to so much, tens to the power, the Sun's from the Earth 1: a street's lamps to a lit room's.
const DARK: [f64; 2] = [-5.0, -3.0];
/// How much of its light a wholly hidden sun leaves its sky, a share of the day's: what the air outside the shadow sends in (the total eclipses of the Earth's
/// Moon: a thousandth of the day's to a ten-thousandth). As it was: a fiftieth, a gloomy day, in which no corona would be seen.
const LEFT: f64 = 1e-4;
/// Past so much of it hidden, its corona is told.
const CORONA_FROM: f64 = 0.9;
/// The dark glass (the plan's one liberty with a sun's face): a disc from so wide to so wide, its radius in radians, is drawn no brighter than these and its glare
/// near it is held under those, by day and as it is low: so its face is seen. In the eye's own units (some 9 is white; past 3 no spot is seen).
const GLASS: [f64; 2] = [0.35 * PI / 180.0, 0.75 * PI / 180.0];
const HELD: [f64; 2] = [1.4, 2.0];
const VEILED: f64 = 0.1;
/// Through that glass the sky's own glow round the disc too, past the first, by no more than the second in all: of a red sun whose red is taken for white it was as
/// white as the disc, and drowned it, its edge and its spots (worlds 5046 and 4605, 2026-12-25).
const GLOW: [f64; 2] = [0.2, 0.15];
/// While the sun is hidden the eye is open for its dusk, and what is still in the sun out there (a giant's crescent, its rings) would blaze: held past the first, by no
/// more than the second in all.
const LIT: [f64; 2] = [1.2, 2.0];
/// What is left of a sun's light through the air: by day; as it is low.
const LOW: [f64; 2] = [0.55, 0.15];
/// Where nothing is held: past what is white.
const FREE: f64 = 30.0;
/// How strong the rays in the eye are at the most, a share of the glare they are in; and from which radius of the disc to which, radians, they wash out.
const RAYS: f64 = 0.55;
const WASHED: [f64; 2] = [0.2 * PI / 180.0, PI / 180.0];
/// A flare that adds less, a share of its star's light, is none.
const UNSEEN: f64 = 1e-4;
/// From close: its ground's boiling, its pink edge and its arches come from a disc so wide to one so wide, its radius in radians; a cell of its ground lives so long, ms of life.
const CLOSE: [f64; 2] = [2.5 * PI / 180.0, 6.0 * PI / 180.0];
/// There the glass lets less through, so that all of its ground is seen; and its colour is its own again, the eye having nothing white by it: how much of each is left.
const CLOSE_HELD: f64 = 0.7;
const CLOSE_WHITE: f64 = 0.35;
/// What it lights there, the jumper and its cabin, is of the same fire: how much of the deepened colour its light has; from a disc so wide to one so wide, its radius in radians (the first no less than it is seen from its world), it is
/// held as the disc is, or all it fell on was one burnt white beside an orange star (the owner, 2026-12-25): past the first, by no more than the second in all, on a white face turned to it.
const CAST_DEEP: f64 = 0.8;
const CAST_FROM: [f64; 2] = [0.35 * PI / 180.0, 4.0 * PI / 180.0];
const CAST_HELD: [f64; 2] = [1.0, 1.4];
/// From close a star is seen in its own colour deepened, with all that stands on it, so that its ground, its edge, its loops and its gas are of one fire: by its warmth, K, crimson
/// orange on the coolest, gold on a sun as ours, white, then blue on the hot ones; between two of them as its logarithm.
const DEEP: [(f64, V3); 8] = [
    (2700.0, [1.0, 0.13, 0.015]),
    (3600.0, [1.0, 0.22, 0.027]),
    (4700.0, [1.0, 0.35, 0.05]),
    (5700.0, [1.0, 0.45, 0.09]),
    (6400.0, [1.0, 0.6, 0.24]),
    (7600.0, [1.0, 0.86, 0.7]),
    (10_500.0, [0.62, 0.8, 1.0]),
    (25_000.0, [0.33, 0.58, 1.0]),
];
/// Between which warmths one that boils burns, its dark places embers: under the second wholly. How bright it is held then, beside the rest.
const FIRE_UNDER: [f64; 2] = [7100.0, 5600.0];
const FIRE_HELD: f64 = 1.5;
const BOILS: f64 = 1.2e6;
/// The Sun's radius, km. How long the clock of a sun's life goes before it begins again, s: past that the card's numbers are too coarse for what is quickest.
const SUN_KM: f64 = 695_700.0;
const PACE_AGAIN: f64 = 21_600.0;
/// How high the greatest flare's loops stand in the end, in the star's radii.
const LOOPS: f64 = 0.36;
/// A black hole's radius, m, for each of the Sun's mass; from how many of them away its bending of the light is drawn (past them, by no more than a pixel or two), or once its
/// disc is so wide in the view, its radius in radians; its disc's streaks from so many to so many.
const HOLE_WIDE: f64 = 2953.0;
/// How much brighter the show's hole and its stream of gas are drawn out of the air, where the eye is held to the sun beside them: a liberty, for them alone.
const SHOWN_OUT: f64 = 6.0;
const BENDS_FROM: f64 = 4e6;
const DISC_FROM: f64 = 0.06;
const STREAKS_FROM: [f64; 2] = [4000.0, 1500.0];
/// What stands round a dead star, its beams, its ring, its field, is told from so many of its radii away to so many; from there an eye has a glass on for it as for a wide disc, if a
/// weaker one: a point as bright would drown it all. How bright it is shown, in the eye's own units; how bright a point is held then, as wide as so many radians.
const DEAD_FROM: [f64; 2] = [400_000.0, 150_000.0];
const DEAD_SHOWN: f64 = 0.8;
const DEAD_VEILED: f64 = 0.5;
/// The most its glare is made of from close, in the eye's own units: a halo some six degrees wide. Its light grows to the last and it is a point almost as long, so it was one grey fog.
const DEAD_GLARE: f64 = 1.5;
const DEAD_WIDE: f64 = 6e-4;
/// A place on a star's ground is told in so many parts of its radius.
const UNDER: f64 = 1_073_741_824.0;
/// How much brighter it is as a beam goes by; as a magnetar flashes: for all it lights from close, by the player's comfort.
const SWELLS: f64 = 0.6;
const FLASHES: f64 = 1.2;
/// A magnetar's beams beside a pulsar's: its field is what one sees of it.
const FAINTER: f64 = 0.3;
/// How long a face is kept, ms of the rules' clock: an hour of life.
const KEPT: f64 = 60_000.0;

/// A star's light as an eye has it, where it warms as the Sun does: the Sun's 1. (A brown dwarf's is nearly all heat, a pulsar's far past violet: noon on their worlds
/// is a dusk, the eye open for it.)
fn light_of(star: &Star) -> V3 {
    let share = eye_share(star.temperature);
    color_of(star).map(|c| c * share)
}

/// How a sky's own star lights it: by colour, the Sun's from the Earth 1; its colour alone; how far the eye opens by day.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lit {
    pub star: V3,
    pub exposure: f64,
}
/// What a sky knows of its suns as they are, made once.
#[derive(Clone, Debug)]
pub(super) struct Suns {
    /// Its star's light, as an eye has it.
    pub lit: Lit,
    /// What each of its system's stars gives an eye where it warms as the Sun does, by its place in the system's map (`light_of`).
    lights: Vec<(usize, V3)>,
    /// The home system, whose clock times the flares for every body of it.
    home: StarSystem,
    seed: u32,
    /// The hole that stands in its world's sky beside its sun, the show's: its place in the map, how far it is there, m.
    shown: Option<(usize, f64)>,
    /// Its own star's radius, m, where that is a dead one's: the rules have no sun narrower than a fifth of a thousandth of a radian, a hundred times what it is.
    dead: Option<f64>,
}
impl Suns {
    /// `insolation`: what warms the world, a share of the Sun's on the Earth, of all that light its days together; `exposed`: how far an eye opens to
    /// a light of a colour, so strong; `else_`: its star's colour, where its map says nothing of it.
    pub fn of(system: &SkySystem, home: StarSystem, seed: u32, insolation: f64, else_: V3, exposed: impl Fn((V3, f64)) -> f64) -> Suns {
        let map = &system.map;
        let lights: Vec<(usize, V3)> = map.bodies.iter().enumerate().filter_map(|(k, b)| Some((k, light_of(b.star.as_ref()?)))).collect();
        // (A close pair warms it together: what is told is both's.)
        let stars = &map.system.stars;
        let both = &stars[..if map.system.layout.paired() { 2 } else { 1 }.min(stars.len())];
        let all: f64 = both.iter().map(|s| s.luminosity).sum();
        let shares = |id: &str| both.iter().find(|s| s.id == id).map_or(0.0, |s| if all > 0.0 { s.luminosity / all } else { 1.0 });
        let own = map.bodies[system.sun()].star.as_ref();
        let share = own.map_or(1.0, |s| shares(&s.id));
        let light = own.map_or(else_, light_of);
        let star = light.map(|c| c * insolation * if share > 0.0 { share } else { 1.0 });
        let day = both.iter().fold([0.0; 3], |sum: V3, s| add3(sum, light_of(s).map(|c| c * insolation * shares(&s.id))));
        let day = if lum(day) > 0.0 { day } else { star };
        let lit = Lit { star, exposure: exposed((day, 1.0)) };
        let hole = |b: &SystemBody| b.star.as_ref().is_some_and(|s| s.kind == StellarKind::BlackHole);
        let shown = map.bodies.iter().position(hole).filter(|_| collapsed(seed)).map(|k| (k, from_its_world(home.orbit.distance) * AU_M));
        let dead = own.filter(|s| matches!(s.kind, StellarKind::NeutronStar | StellarKind::Pulsar | StellarKind::Magnetar)).map(|s| s.radius * SUN_RADIUS_AU * AU_M);
        Suns { lit, lights, home, seed, shown, dead }
    }
}

/// A flare made to order, for a driven copy: how much it adds at its height, its star's light = 1; when that is, ms of the rules' clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ordered {
    pub adds: f64,
    pub at: f64,
}

/// A sun's face now. Kept from one moment to the next.
#[derive(Clone, Debug)]
pub struct SunFace {
    /// Its place in the system's map; when its face was made.
    body: usize,
    made: f64,
    pub face: Face,
    look: Look,
    /// Its radius, km; how restless its ground is.
    size: f64,
    stir: f64,
    /// Its tone from close beside its own colour (`DEEP`); how much of it burns.
    deep: V3,
    fire: f64,
    spots: [Spot; SPOTS],
    many: usize,
    great: Option<Flares>,
    small: Option<SmallFlares>,
    pub flare: Option<Flare>,
    /// The gas its last storm threw, while it is seen.
    pub thrown: Option<Thrown>,
    /// The loops its last flare left, down which gas rains.
    pub rained: Option<Rained>,
    /// The small rains no flare begins, so many of them.
    showers: ([Shower; SHOWERS], usize),
    /// The ways to its zero meridian, a quarter turn on and to its north, the sky's.
    axes: [V3; 3],
    /// The way from it to its world, the sky's too: the side of it that flares.
    to_world: V3,
    /// How much brighter it is by its flare, by colour.
    pub flares: V3,
    /// A dead star's: the way one of its beams goes now, the sky's; a magnetar's flash.
    beam: Option<V3>,
    flash: Option<Flash>,
}

/// What a sun's light is, on what flies near it, beside what its own colour and its nearness would have it: its tone; how much it is held; how much its
/// glare is (`DEAD_GLARE`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    pub tone: V3,
    pub held: f64,
    pub point: f64,
}
impl Default for Cast {
    fn default() -> Cast {
        Cast { tone: [1.0; 3], held: 0.0, point: 0.0 }
    }
}
impl Cast {
    /// What its glare in the eye is made of.
    pub(super) fn glares(&self, light: V3) -> V3 {
        let its = each(|c| light[c] * self.tone[c]);
        its.map(|c| c * between(1.0, DEAD_GLARE / (DEAD_GLARE + lum(its)), self.point))
    }
    /// A light on a white face turned to it, for the eye, as it is shown.
    pub fn on(&self, light: V3) -> V3 {
        let its = each(|c| light[c] * self.tone[c]);
        let l = lum(its);
        if self.held <= 0.0 || l <= CAST_HELD[0] {
            return its;
        }
        let over = l - CAST_HELD[0];
        let most = CAST_HELD[0] + over / (1.0 + over / CAST_HELD[1]);
        its.map(|c| c * between(1.0, most / l, self.held))
    }
}

/// What turns a star's own colour into its tone from close, the most of either 1.
fn deepened(kelvin: f64, own: V3) -> V3 {
    let k = DEEP.iter().position(|(t, _)| kelvin < *t).unwrap_or(DEEP.len() - 1).max(1);
    let ((from, a), (to, b)) = (DEEP[k - 1], DEEP[k]);
    let at = (log(kelvin / from) / log(to / from)).clamp(0.0, 1.0);
    let most = own[0].max(own[1]).max(own[2]).max(1e-9);
    each(|c| between(a[c], b[c], at) * most / own[c].max(1e-3 * most))
}
impl SunFace {
    /// Toward its north and along its turning, square to the way to its world, the sky's.
    fn across(&self) -> [V3; 2] {
        let across = unit(add3(self.axes[2], scale3(self.to_world, -dot3(self.axes[2], self.to_world))));
        // (The sky's ways are the land's in a mirror.)
        [across, cross3(self.to_world, across)]
    }
    /// The way to where a flare is on the disc its world sees, along its turning and toward its north: on the ball, wherever the eye is.
    fn stands(&self, [x, y]: [f64; 2]) -> V3 {
        let [across, along] = self.across();
        add3(add3(scale3(along, x), scale3(across, y)), scale3(self.to_world, (1.0 - x * x - y * y).max(0.0).sqrt()))
    }
    /// How strong its beams are beside a pulsar's: a dead star with none has none.
    fn look_beams(&self) -> f64 {
        match (self.beam, self.face.kind) {
            (None, _) => 0.0,
            (_, StellarKind::Magnetar) => FAINTER,
            _ => 1.0,
        }
    }
    /// The way loops lie there, turned so far from along its turning.
    fn lying(&self, up: V3, lies: f64) -> V3 {
        let east = unit(cross3(self.across()[0], up));
        let (sin, cos) = sin_cos(lies);
        add3(scale3(east, cos), scale3(cross3(up, east), sin))
    }
    /// Its own ways, the sky's: to its zero meridian, a quarter turn on, to its north.
    pub fn axes(&self) -> [V3; 3] {
        self.axes
    }
    /// How fast what is on it lives, in real time (`SunTold::pace`): the Sun's cells of 1,000 km eight minutes, by the power two thirds of their width; its gas at 100 km a second.
    pub fn pace(&self, time: f64) -> [f32; 4] {
        let size = self.size.max(1.0);
        [(time / 1000.0).rem_euclid(PACE_AGAIN), 1.0 / (480.0 * pow(size / 1000.0, 2.0 / 3.0)), 100.0 / size, self.stir].map(|v| v as f32)
    }
    /// What stands over it, seen from close: a flare's loops, the small rains, the gas thrown off.
    fn throws(&self, s: &mut SunTold) {
        if let Some(x) = self.rained {
            let up = self.stands(x.at);
            // (They grow while they stand, new ones over the old: fast, then slower. Some twice as high as the Sun's own: a liberty, or they are seen from very close alone.)
            let high = LOOPS * (0.45 + 0.55 * x.strength) * (0.45 + 0.55 * (x.hours / RAINS).sqrt()) * smooth(-0.05, 0.25, x.hours);
            s.loops = four(up, high);
            s.rain = four(self.lying(up, x.lies), x.hours);
        }
        let [prime, on, north] = self.axes;
        for (to, x) in s.showers.iter_mut().zip(&self.showers.0[..self.showers.1]) {
            let up = add3(add3(scale3(prime, x.way[0]), scale3(on, x.way[1])), scale3(north, x.way[2]));
            *to = [four(up, x.high), four(self.lying(up, x.lies), x.hours), x.shape.map(|v| v as f32), x.made.map(|v| v as f32)];
        }
        if let Some(x) = self.thrown {
            let up = self.stands(x.at);
            s.thrown = four(up, x.out);
            s.gas = four(self.lying(up, x.lies), x.strength * smooth(1.0, 0.45, x.out / THROWN_SEEN));
        }
    }
}

/// What the card is told of the suns: `suns_` of draw/shaders/suns.wgsl, whose lines say what each is. All noughts: they are drawn as they were.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, base::bytemuck::Pod, base::bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Told {
    pub white: [f32; 4],
    pub held: [f32; 4],
    pub glow: [f32; 4],
    pub beside_to: [f32; 4],
    pub beside: [f32; 4],
    pub sun: [SunTold; SUNS + 1],
}
impl Told {
    /// The strongest other sun lighting what stands from its own side (`LandLight::beside`); whether its own picture of what stands is there. Out in
    /// space, where none of it is spread in a sky's light, by its whole light there (`out_there`: its way, its light).
    pub fn lit_beside(&mut self, l: &LandLight, pictured: bool, out_there: Option<[V3; 2]>) {
        let ([way, light], spread) = out_there.map_or((l.beside, 1.0), |b| (b, 0.0));
        (self.beside_to, self.beside) = (four(way, if l.soft && out_there.is_none() { -1.0 } else if pictured { 1.0 } else { 0.0 }), four(light, spread));
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, base::bytemuck::Pod, base::bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct SunTold {
    pub edge: [f32; 4],
    pub disc: [f32; 4],
    pub left: [f32; 4],
    pub corona: [f32; 4],
    pub north: [f32; 4],
    pub flare: [f32; 4],
    pub burns: [f32; 4],
    pub thrown: [f32; 4],
    pub gas: [f32; 4],
    pub loops: [f32; 4],
    pub rain: [f32; 4],
    pub showers: [[[f32; 4]; 4]; SHOWERS],
    pub seen: [f32; 4],
    pub prime: [f32; 4],
    pub shape: [f32; 4],
    pub low: [f32; 4],
    pub high: [f32; 4],
    pub close: [f32; 4],
    pub pace: [f32; 4],
    pub places: [[f32; 4]; REGIONS],
    pub bows: [[Stands; ARCHES]; REGIONS],
    pub flares: Stands,
    pub fans: [[Stands; FANS]; REGIONS],
    pub beam: [f32; 4],
    pub turns: [f32; 4],
    pub under: [i32; 4],
    pub askew: [i32; 4],
    pub rest: [f32; 4],
    pub askew_rest: [f32; 4],
    pub spots: [[f32; 4]; SPOTS],
}
impl SunTold {
    /// What a star has of its own, whatever the eye and the hour: its edge, its kind's shape and tones.
    fn own(face: &Face, look: &Look, [prime, _, north]: [V3; 3]) -> SunTold {
        let edge = four(face.edge.powers, face.edge.soft);
        let shape = [look.tall, look.wide, look.power, look.kind].map(|v| v as f32);
        SunTold { edge, north: four(north, 0.0), prime: four(prime, face.own), shape, low: four(look.low, look.fine), high: four(look.high, 0.0), ..SunTold::default() }
    }
    /// The point of its ground under an eye that sees it that way (`at`, the sky's), so high over it, its radii: as whole numbers and what they leave, so that what is
    /// painted on it stands still to the metre.
    pub fn lies_under(&mut self, [prime, _, north]: [V3; 3], at: V3, high: f64) {
        let on = cross3(north, prime);
        let [x, y, z] = [prime, on, north].map(|v| -dot3(v, at));
        let whole = |v: V3| {
            let near = v.map(|c| (c * UNDER).round());
            (near.map(|c| c as i32), [0, 1, 2].map(|c| v[c] - near[c] / UNDER))
        };
        // (`ASKEW_`, kinds.wgsl.)
        let (a, its) = whole([x, y, z]);
        let (b, askew) = whole([0.36 * x - 0.8 * y + 0.48 * z, 0.48 * x + 0.6 * y + 0.64 * z, -0.8 * x + 0.6 * z]);
        (self.under, self.askew) = ([a[0], a[1], a[2], (high as f32).to_bits().cast_signed()], [b[0], b[1], b[2], 1]);
        (self.rest, self.askew_rest) = (four(its, 0.0), four(askew, 0.0));
    }
    /// The same, seen that way with all its light and through no glass: what a disc is measured by.
    pub fn seen_whole(star: &Star, oval: Option<Oval>, (seed, now): (u32, f64), axes: [V3; 3], at: V3) -> SunTold {
        let face = face_of(star, seed, now);
        let look = Look::of(star, &face, oval, seed);
        SunTold { disc: four([look.of_round(dot3(axes[2], at)); 3], 0.0), ..SunTold::own(&face, &look, axes) }
    }
}
pub(super) fn four(v: V3, w: f64) -> [f32; 4] {
    [v[0] as f32, v[1] as f32, v[2] as f32, w as f32]
}
/// Between two amounts by their logarithms.
fn between(a: f64, b: f64, share: f64) -> f64 {
    exp(log(a.max(1e-30)) + (log(b.max(1e-30)) - log(a.max(1e-30))) * share)
}
/// How much of a flare the eye is told of, that makes a sun so many times brighter: a small one not at all, or it would close as the light rises and none
/// would ever be seen; a great one all but its last half, or the view would be white for minutes. What is seen of any is twice and a quarter at the most.
fn told_of(times: f64) -> f64 {
    (1.0 + (0.5 * (times - 1.0)).powi(2)).sqrt()
}

impl Sky {
    /// Its suns' faces now, and its star's light with its flare.
    pub(super) fn suns_now(&self, frame: &[V3; 3], out: &mut Hour) {
        (out.star, out.told, out.dark) = (self.star, 1.0, 1.0 - LEFT);
        let time = out.time;
        let bodies = core::iter::once(self.system.sun()).chain(out.heavens.suns.iter().map(|s| s.body)).take(SUNS + 1);
        let mut n = 0;
        for body in bodies {
            let b = &self.system.map.bodies[body];
            let Some(star) = &b.star else { continue };
            if out.faces.get(n).is_none_or(|f| f.body != body || (f.made - time).abs() > KEPT) {
                self.face_made(body, star, time, n, &mut out.faces);
            }
            let f = &mut out.faces[n];
            // (As the star map turns it, so that both show the same side.)
            // (Square to its axis: a star's zero meridian is told with no thought of its lean, and all that is painted on it was askew.)
            let axis = b.axis;
            let on = unit(cross3(axis, b.facing(time)));
            let mut axes = [cross3(on, axis), on, axis].map(|v| out.heavens.axes.map(|a| dot3(v, a)));
            let way = if n == 0 { out.heavens.sun } else { out.heavens.suns[n - 1].way };
            f.to_world = in_sky(frame, scale3(way, -1.0));
            if [HOLE_DISC, HOLE].contains(&f.look.kind) {
                // (A hole's disc lies as it is seen from its world, and is there for any eye.)
                let mut up = unit(add3(axes[2], scale3(way, -dot3(axes[2], way))));
                if f.look.kind == HOLE {
                    // (Its long side toward its sun, whose gas comes in along it.)
                    let across = unit(cross3(way, out.heavens.sun));
                    up = scale3(across, if dot3(across, up) < 0.0 { -1.0 } else { 1.0 });
                }
                axes[2] = add3(scale3(up, (1.0 - f.look.tall * f.look.tall).sqrt()), scale3(way, -f.look.tall));
                axes[0] = unit(cross3(up, way));
                axes[1] = cross3(axes[2], axes[0]);
            }
            f.axes = axes.map(|v| in_sky(frame, v));
            // (By life's clock, sixty times the worlds' own.)
            let life = time * EARTH_PACE;
            f.beam = turns_in(star).map(|s| in_sky(frame, out.heavens.axes.map(|a| dot3(beam(axis, life / (1000.0 * s)), a))));
            f.flash = flash(star, self.suns.seed, life);
            f.flare = both(f.great.as_ref().and_then(|g| g.at(time)), f.small.as_mut().and_then(|s| s.at(time)));
            f.thrown = f.great.as_ref().and_then(|g| g.thrown(time));
            f.rained = f.great.as_ref().and_then(|g| g.rained(time));
            f.showers.1 = showers_on(star, self.suns.seed, time, &mut f.showers.0);
            if let Some(o) = self.ordered.filter(|_| n == 0) {
                let after = (time - o.at) * EARTH_PACE / 60_000.0;
                f.flare = both(f.flare, flare_of(&f.face, o.adds, after));
                f.thrown = f.great.as_ref().filter(|_| o.adds > 0.0).and_then(|g| g.thrown_of(after)).or(f.thrown);
                f.rained = f.great.as_ref().filter(|_| o.adds > 0.0).and_then(|g| g.rained_of((time - o.at) / 60_000.0)).or(f.rained);
            }
            // (As much of them as the player's comfort has.)
            let much = self.rays.clamp(0.0, 1.0);
            f.flare = f.flare.map(|x| Flare { light: x.light * much, wide: x.wide * much.sqrt(), ..x }).filter(|x| x.light > UNSEEN);
            f.flares = f.flare.map_or([1.0; 3], |x| each(|c| 1.0 + x.light * x.color[c] / f.face.color[c].max(1e-3)));
            n += 1;
        }
        out.faces.truncate(n);
        if let Some(f) = out.faces.first() {
            out.star = each(|c| self.star[c] * f.flares[c]);
            // (By all the suns' light, theirs without their flares beside it: what the eye meters is of them all.)
            let (mut now, mut steady) = (lum(out.star), lum(self.star));
            for (k, s) in out.heavens.suns.iter().enumerate() {
                let (its, flares) = (self.beside(s.body, k, s.share, (&out.faces, out.star)), self.flares(&out.faces, k, s.body));
                now += lum(each(|c| its[c] * out.star[c]));
                steady += lum(each(|c| its[c] * out.star[c] / flares[c]));
            }
            let times = now / steady.max(1e-30);
            out.told = told_of(times) / times;
        }
    }
    fn face_made(&self, body: usize, star: &Star, time: f64, n: usize, into: &mut Vec<SunFace>) {
        let (face, mut spots) = (face_of(star, self.suns.seed, time), [Spot::default(); SPOTS]);
        let many = face.spots.map_or(0, |s| spots_on(&s, face.own, &mut spots));
        if let Some(was) = into.get_mut(n).filter(|f| f.body == body) {
            (was.made, was.face, was.spots, was.many) = (time, face, spots, many);
            return;
        }
        let home = &self.suns.home;
        let great = Flares::of(home, self.suns.seed).filter(|f| home.stars.get(f.star).is_some_and(|s| s.id == star.id));
        let small = SmallFlares::of(star, self.suns.seed);
        let look = Look::of(star, &face, oval_of(home, star, self.suns.seed), self.suns.seed);
        let burns = matches!(star.kind, StellarKind::Main | StellarKind::Giant | StellarKind::Supergiant);
        let fire = if burns { smooth(FIRE_UNDER[0], FIRE_UNDER[1], star.temperature) } else { 0.0 };
        let deep = if burns { deepened(star.temperature, face.color) } else { [1.0; 3] };
        let stir = if star.kind == StellarKind::Main { face.corona.map_or(0.0, |c| 0.25 + 0.75 * c.round) } else { 0.0 };
        into.truncate(n);
        into.push(SunFace { body, made: time, face, look, size: star.radius * SUN_KM, stir, deep, fire, spots, many, great, small, flare: None, thrown: None, rained: None, showers: ([Shower::default(); SHOWERS], 0), axes: [[0.0; 3]; 3], to_world: UP, flares: [1.0; 3], beam: None, flash: None });
    }
    /// Another sun's light beside the sun's, `share` what it warms beside it, `k` its place among them; the faces now, and the sun's light with its flare.
    pub(super) fn beside(&self, body: usize, k: usize, share: f64, (faces, star): (&[SunFace], V3)) -> V3 {
        let light = |body: usize| self.suns.lights.iter().find(|l| l.0 == body).map_or([0.0; 3], |l| l.1);
        let (own, of) = (light(body), light(self.system.sun()));
        let flares = self.flares(faces, k, body);
        each(|c| share * own[c] * flares[c] / of[c].max(1e-9) * self.star[c] / star[c].max(1e-30))
    }
    /// How much brighter another sun is by its flare.
    fn flares(&self, faces: &[SunFace], k: usize, body: usize) -> V3 {
        faces.get(k + 1).filter(|f| f.body == body).map_or([1.0; 3], |f| f.flares)
    }
    /// How much the air bends light on its way to an eye so high, m: by how thick it is there. (As its suns were, as on the ground: from orbit a disc stood its
    /// own width over its glare.)
    pub(super) fn bends(&self, y: f64) -> f64 {
        self.refract * exp(-y.max(0.0) / (self.air_now().gas * self.radius).max(1.0))
    }
    /// How high what is so high is seen, degrees, by an air that bends so much, as the sky's pass has it (Bennett's).
    fn lifted(there: f64, bends: f64) -> f64 {
        let lift = |e: f64| {
            let e = e.max(-1.0);
            let (s, c) = sin_cos((e + 7.31 / (e + 4.4)) * PI / 180.0);
            bends / 60.0 * c / s
        };
        (0..6).fold(there, |e, _| there + lift(e))
    }
    /// How much of the rim's own bend the eye has from so high, m: none on foot, all of it from where the air ends; none from so far that the rim is a thread
    /// (as `rim.wgsl` `rimTurn_` has it).
    fn rim_turns(&self, y: f64) -> f64 {
        let high = y.max(0.0) / self.radius;
        smooth(0.3, 1.0, high / self.air_now().top) * (1.0 - smooth(4.0, 12.0, high))
    }
    /// By how much a way that looks so high, radians, is turned down round the world, in through its rim and out again.
    pub fn bent_down(&self, up: f64, y: f64) -> f64 {
        let much = self.rim_turns(y);
        if much <= 0.0 || up >= 0.0 { 0.0 } else { much * self.turns.turn((1.0 + y / self.radius) * sin(up + PI / 2.0) - 1.0) }
    }
    /// How high what is so high looks from there, degrees: raised by the air round the eye, or by the rim it is seen through.
    fn lift(&self, there: f64, y: f64) -> f64 {
        let up = Self::lifted(there, self.bends(y));
        let most = self.rim_turns(y) * self.turns.turn(0.0);
        if most <= 0.0 || up >= 0.0 {
            return up;
        }
        let there = up * PI / 180.0;
        let (mut under, mut over) = (there, there + most);
        for _ in 0..40 {
            let mid = 0.5 * (under + over);
            if mid - self.bent_down(mid, y) < there { under = mid } else { over = mid }
        }
        over * 180.0 / PI
    }
    /// Where the world ends, seen from so high, m: how high its edge looks, and how high truly is what is seen just over it, radians.
    pub(super) fn edge(&self, y: f64) -> [f64; 2] {
        let looks = -acos(((1.0 + self.rim_turns(y) * self.turns.least) / (1.0 + y.max(0.0) / self.radius)).min(1.0));
        [looks, looks - self.bent_down(looks, y)]
    }
    /// How much of a sun's disc is seen over the world's edge from so high, m, its middle so high, radians: of all the light it sends when nothing hides it. Seen
    /// through the rim it is pressed flat, a lens many times as wide as high, as bright a place of it as ever: less of it by as much.
    pub fn seen_past_rim(&self, there: f64, radius: f64, y: f64) -> f64 {
        const PLACES: usize = 48;
        let [looks, truly] = self.edge(y);
        let whole = 1.0 - covered(radius, PI / 2.0 + truly, PI / 2.0 + there);
        if whole <= 0.0 || self.rim_turns(y) <= 0.0 {
            return whole;
        }
        let at = |t: f64| self.lift(t * 180.0 / PI, y) * PI / 180.0;
        let (low, high) = (at(there - radius).max(looks), at(there + radius));
        let step = (high - low) / PLACES as f64;
        let (mut looked, mut true_) = (0.0, 0.0);
        let mut was = low - self.bent_down(low, y);
        for k in 0..PLACES {
            let next = { let a = low + step * (k + 1) as f64; a - self.bent_down(a, y) };
            let off = 0.5 * (was + next) - there;
            let wide = (radius * radius - off * off).max(0.0).sqrt();
            (looked, true_) = (looked + wide * step, true_ + wide * (next - was));
            was = next;
        }
        if true_ <= 0.0 { whole } else { whole * (looked / true_).clamp(0.0, 1.0) }
    }
    /// Where a sun is seen from so high, raised by the air: where its glare is.
    pub(super) fn raised(&self, way: V3, y: f64) -> V3 {
        let flat = (way[0] * way[0] + way[2] * way[2]).sqrt();
        if (self.bends(y) < 1e-4 && self.rim_turns(y) <= 0.0) || flat < 1e-6 {
            return way;
        }
        let up = self.lift(asin(way[1].clamp(-1.0, 1.0)) * 180.0 / PI, y);
        let (s, c) = sin_cos(up * PI / 180.0);
        [way[0] / flat * c, s, way[2] / flat * c]
    }
    /// How high a sun's middle is seen, its sine: raised by the air, and half its radius over it, what is seen of it as it sets; whole over the edge.
    pub(super) fn seen_up(&self, sine: f64, radius: f64, high: f64) -> f64 {
        let there = (asin(sine.clamp(-1.0, 1.0)) + 0.5 * radius) * 180.0 / PI;
        let r = 1.0 + high;
        sin(self.lift(there, high * self.radius).min(90.0) * PI / 180.0).max(SUN_WIDE - (1.0 - 1.0 / (r * r)).sqrt())
    }
    /// How much of a sun's disc is over the planet's edge from so high, m, its middle's height a sine; once in orbit that is told by what hides it (`Hour::hides`).
    pub(super) fn over_edge(&self, sine: f64, radius: f64, y: f64) -> f64 {
        let r = 1.0 + y.max(0.0) / self.radius;
        let edge = -asin((1.0 - 1.0 / (r * r)).sqrt());
        let up = Self::lifted(asin(sine.clamp(-1.0, 1.0)) * 180.0 / PI, self.bends(y)) * PI / 180.0;
        let mut shows = ((up - edge) / (2.0 * radius.max(1e-5)) + 0.5).clamp(0.0, 1.0);
        let rim = self.rim_turns(y);
        if rim > 0.0 {
            shows += (self.seen_past_rim(asin(sine.clamp(-1.0, 1.0)), radius.max(1e-5), y) - shows) * rim;
        }
        shows + (1.0 - shows) * smooth(ORBIT_FROM, 2.0 * ORBIT_FROM, y)
    }
    /// How much of its flare the eye is told of where its star is so high: all told in the night, where little of the light is its star's.
    pub(super) fn told(&self, h: &Hour, sine: f64) -> f64 {
        1.0 + (h.told - 1.0) * smooth(-0.3, -0.05, sine)
    }

    /// What makes white what the suns light, for an eye used to them: `room`, one it is in, whose lamps it is used to instead. As their light is outside the
    /// air, so that all the worlds of a system agree and no dawn moves it; by night none, a lamp's light being all there is to see by.
    fn white(&self, h: &Hour, eye: &Eye, room: Option<Room>) -> V3 {
        let mut all = self.star.map(|c| c * h.sun.light);
        // (Not by a flare: no eye is used to one.)
        for (k, s) in h.suns.iter().enumerate() {
            let flares = h.faces.get(k + 1).map_or([1.0; 3], |f| f.flares);
            all = each(|c| all[c] + h.star[c] * s.light[c] / flares[c]);
        }
        let strong = lum(all);
        if strong <= 0.0 {
            return [1.0; 3];
        }
        let day = (1.0 - h.night).max(if eye.aloft.is_some() { smooth(20_000.0, 100_000.0, eye.y) } else { 0.0 });
        let lamps = room.map_or(0.0, |r| {
            let (own, sent) = (r.lux / SUN_CD, r.day * day * strong);
            r.share.clamp(0.0, 1.0) * own / (own + sent).max(1e-12)
        });
        // (Nor by a sun so dark that its noon is a night.)
        let much = WHITENS * day * (1.0 - lamps) * smooth(DARK[0], DARK[1], log10(strong));
        let to = all.map(|c| pow((c / strong).max(LEAST), -much));
        // (White or not, as bright as it was.)
        let bright = lum(each(|c| to[c] * all[c] / strong)).max(1e-9);
        to.map(|c| c / bright)
    }
    /// How wide its sun is, its radius in m.
    pub fn sun_across(&self, h: &Heavens) -> f64 {
        self.suns.dead.unwrap_or(h.sun_radius * h.sun_far)
    }
    /// How near its suns are to an eye so high: out of any air alone, as `give_faces` has it.
    fn clear(&self, y: f64) -> f64 {
        smooth(3.0, 12.0, y / (self.air_now().gas * self.radius).max(1.0))
    }
    /// What each sun's light is on what flies there (`Hour::cast`), as wide as each is seen now.
    pub(super) fn casts(&self, y: f64, out: &mut Hour) {
        let (clear, home) = (self.clear(y), out.heavens.sun_radius);
        let wide = core::iter::once(out.sun.radius).chain(out.suns.iter().map(|s| s.radius));
        for ((to, f), radius) in out.cast.iter_mut().zip(&out.faces).zip(wide) {
            let near = clear * smooth(CLOSE[0], CLOSE[1], radius);
            let from = CAST_FROM[0].max(1.2 * home);
            let point = if f.look.kind == DEAD { dead_shown(radius) } else { 0.0 };
            let held = smooth(log(from), log(CAST_FROM[1].max(6.0 * from)), log(radius.max(1e-9))).max(point);
            *to = Cast { tone: f.deep.map(|c| pow(c, CAST_DEEP * near)), held: clear * held, point: clear * point };
        }
    }
    /// A dead star's light from close, where the eye is now: it swells as a beam goes by, softly, and as a magnetar flashes. Not told of the eye, which would close for it.
    pub(super) fn swells(&self, out: &mut Hour) {
        let shown = dead_shown(out.sun.radius);
        let Some(f) = out.faces.first_mut().filter(|f| f.look.kind == DEAD && shown > 0.0) else { return };
        let to_eye = scale3(out.sun.at, -1.0);
        let more = f.beam.map_or(0.0, |b| SWELLS * looks_at(b, to_eye)) + f.flash.map_or(0.0, |x| FLASHES * x.now());
        let times = 1.0 + more * shown * self.rays.clamp(0.0, 1.0);
        f.flares = f.flares.map(|c| c * times);
        out.star = out.star.map(|c| c * times);
        // (Its own alone: the others' are told beside it.)
        out.suns.iter_mut().for_each(|s| s.light = s.light.map(|c| c / times));
    }
    /// How far the eye is from its sun's middle, m.
    fn out_from(&self, h: &Hour) -> f64 {
        h.heavens.sun_far / h.sun.light.max(1e-30).sqrt()
    }
    /// How wide another sun is from so far, m, its radius in radians: the one hole that is seen from its world as it is shown there, any other as it is.
    pub(super) fn wide_from(&self, body: usize, radius: f64, far: f64) -> f64 {
        match self.suns.shown.filter(|s| s.0 == body) {
            Some((_, home)) => atan2((SHOWN_WIDE.tan() * home / far.max(1.0)).min(SHOWN_FROM[1] / 8.0), 1.0),
            None => radius,
        }
    }
    /// The same told to the card (`SunTold::close`): how far it is beside its sun, for the stream between them; its disc's radius and how far it is, in its own.
    fn hole_shown(&self, h: &Hour, radius: f64, clear: f64) -> [f32; 4] {
        let Some((_, home)) = self.suns.shown else { return [0.0; 4] };
        let far = home * SHOWN_WIDE.tan() / radius.tan();
        [far / self.out_from(h).max(1.0), SHOWN_FROM[1], between(1.0, SHOWN_OUT, clear), SHOWN_FROM[1] / radius.tan()].map(|v| v as f32)
    }
    /// What a black hole is from near (`SunTold::close`): its disc's radius and how far it is, in its own.
    fn hole_near(&self, h: &Hour, body: usize, look: &Look) -> [f32; 4] {
        let Some(star) = &self.system.map.bodies[body].star else { return [0.0; 4] };
        let own = star.mass * HOLE_WIDE;
        let far = self.out_from(h) / own;
        let wide = h.heavens.sun_radius * h.heavens.sun_far / own;
        if far > if look.kind == HOLE_DISC { wide / DISC_FROM } else { BENDS_FROM } {
            return [0.0; 4];
        }
        [0.0, wide, smooth(STREAKS_FROM[0], STREAKS_FROM[1], far), far].map(|v| v as f32)
    }
    /// What stands round a dead star told to the card (`SunTold::beam`): `bright`, what turns a light shown so bright into its disc's.
    fn dead_told(&self, f: &SunFace, radius: f64, bright: f64, s: &mut SunTold) {
        let comfort = self.rays.clamp(0.0, 1.0);
        let strong = f.look_beams();
        // (A plain one has none: its caps lie by its poles.)
        s.beam = four(f.beam.unwrap_or(f.axes[2]), if strong > 0.0 { bright } else { 0.0 });
        let [since, flash] = f.flash.map_or([0.0; 2], |x| [x.since, x.strong * comfort]);
        s.turns = [1.0 / sin(radius), strong, since, flash].map(|v| v as f32);
    }
    /// What the card draws them by.
    pub fn give_faces(&self, h: &Hour, eye: &Eye, seen: &Seen, room: Option<Room>) -> Told {
        let mut t = Told::default();
        if h.faces.is_empty() {
            return t;
        }
        t.white = four(self.white(h, eye, room), 1.0);
        let (high, open) = ((eye.y / self.radius).max(0.0), self.exposure * seen.adapt);
        let up = dot3(eye.up, h.heavens.sun);
        let (mut widest, lit) = (0f64, between(FREE, LIT[0], smooth(CORONA_FROM, 1.0, h.eclipsed)));
        // (From close: out of any air, and once a sun is wide in the view.)
        let (mut nearest, clear) = (0f64, self.clear(eye.y));
        for (k, f) in h.faces.iter().enumerate() {
            let other = k.checked_sub(1).and_then(|k| h.suns.get(k));
            // (Its way; its radius; its light where the eye is; how much of it is hidden; how high it is.)
            let (at, radius, light, hidden, sine) = match other {
                Some(s) => (s.at, s.radius, each(|c| h.star[c] * s.light[c]), h.hides[k], s.at[1]),
                None => (h.sun.at, h.sun.radius, h.star.map(|c| c * h.sun.light), h.hides[0], up),
            };
            let (face, look, steady) = (&f.face, &f.look, each(|c| light[c] / f.flares[c]));
            // (As wide as it is drawn: the one hole seen from its world, far wider than what its light comes from.)
            let dead = if look.kind == DEAD { clear * dead_shown(radius) } else { 0.0 };
            let drawn = if dead > 0.0 { radius.max(DEAD_WIDE) } else { radius * look.wide };
            let left = sun_left(self.air_now(), high, self.seen_up(sine, radius, high));
            let (reaches, whole) = (lum(each(|c| left[c] * steady[c])), lum(steady).max(1e-30));
            // (Through the glass.)
            // (A hole's disc always, or its line is lost in its own glare.)
            let wide = if look.kind == HOLE_DISC { 1.0 } else { smooth(GLASS[0], GLASS[1], drawn).max(dead) };
            let near = clear * smooth(CLOSE[0], CLOSE[1], drawn);
            nearest = nearest.max(near);
            widest = widest.max(wide);
            let low = smooth(LOW[0], LOW[1], reaches / whole);
            let middle = open * reaches / (PI * drawn * drawn).max(1e-12);
            // (Among a hole's disc's own light it is held to what is round the eye, not to its mean: its middle, many times as bright, was one white.)
            let there = if look.kind == HOLE_DISC && k == 0 { look.bright_at(self.out_from(h) / (h.heavens.sun_radius * h.heavens.sun_far)) } else { 1.0 };
            let most = between(HELD[0], HELD[1], low) * between(1.0, CLOSE_HELD, near) / there;
            let glass = if wide > 0.0 && middle > most { between(1.0, most / middle, wide) } else { 1.0 };
            // (And less over the hole that is seen from its world, whose middle is black: it was grey.)
            let veiled = if look.kind == HOLE {
                0.04 * VEILED
            } else if dead > 0.0 {
                between(DEAD_VEILED, 0.05 * VEILED, near)
            } else { between(VEILED, if look.kind == HOLE_DISC { 0.02 } else { 0.05 } * VEILED, near) };
            t.held[k] = if wide > 0.0 { between(FREE, veiled, wide) as f32 } else { 0.0 };
            let s = &mut t.sun[k];
            *s = SunTold::own(face, look, f.axes);
            s.seen = four(if other.is_some() { self.raised(at, eye.y) } else { h.sun.glare }, 1.0 - hidden);
            let [prime, on, north] = f.axes;
            let whole = look.of_round(dot3(north, at));
            let fire = f.fire * near;
            let tone = f.deep.map(|v| between(1.0, FIRE_HELD, near) * pow(v, near));
            s.high[3] = fire as f32;
            let hole = [HOLE_DISC, HOLE_BARE].contains(&look.kind);
            s.close = if look.kind == HOLE {
                self.hole_shown(h, radius, clear)
            } else if hole && k == 0 {
                self.hole_near(h, f.body, look)
            } else {
                let arches = face.corona.map_or(0.0, |c| (6.0 + 8.0 * c.round).round());
                // (Begun again every three hours of play, no later: past that the card's numbers are too coarse for what moves by it to go smoothly.)
                [(h.time * EARTH_PACE / BOILS).rem_euclid(512.0), arches, near, 0.0].map(|v| v as f32)
            };
            s.pace = f.pace(h.time);
            s.disc = four(each(|c| glass * whole * tone[c] / f.flares[c]), if radius > 0.0 { f.many as f64 } else { 0.0 });
            s.left = four(face.spots.map_or([1.0; 3], |s| s.left), self.rays.clamp(0.0, 1.0) * RAYS * smooth(WASHED[1], WASHED[0], drawn));
            let mut pink = 0.0;
            if let Some(c) = face.corona.filter(|_| hidden > CORONA_FROM) {
                // (By degrees, or it would come at once round the last of the disc; not through the glass.)
                pink = smooth(CORONA_FROM, 0.98, hidden) / glass;
                s.corona = [(c.bright * pink) as f32, c.reach as f32, c.round as f32, face.own as f32];
            }
            s.north = four(north, pink);
            for (to, spot) in s.spots.iter_mut().zip(&f.spots[..f.many]) {
                let [x, y, z] = spot.way;
                *to = four(add3(add3(scale3(prime, x), scale3(on, y)), scale3(north, z)), spot.wide);
            }
            if near > 0.0 {
                s.settled();
                f.throws(s);
                // (A round one's alone: an oval is met by another sum, a dead one's ground is bent into view.)
                if ![DEAD, HOLE, HOLE_DISC, HOLE_BARE].contains(&look.kind) && look.tall <= 1.0 {
                    s.lies_under(f.axes, at, 1.0 / sin(radius) - 1.0);
                }
            }
            if look.kind == DEAD {
                self.dead_told(f, radius, dead * DEAD_SHOWN * PI / (open * reaches).max(1e-12), s);
            }
            if let Some(x) = f.flare {
                let way = f.stands(x.at);
                s.flare = four(way, x.wide);
                s.flared();
                // (All it adds, over its patch as it is seen from the side, beside the disc's mean.)
                let over = glass * x.light / (x.wide * x.wide * (-dot3(way, at)).max(0.2)).max(1e-12);
                s.burns = four(each(|c| over * x.color[c] / face.color[c].max(1e-3) / f.flares[c]), 1.0);
            }
        }
        t.white[..3].iter_mut().for_each(|c| *c = 1.0 + (*c - 1.0) * between(1.0, CLOSE_WHITE, nearest) as f32);
        t.glow = [between(FREE, GLOW[0], widest), GLOW[1], lit, LIT[1]].map(|v| v as f32);
        t
    }
}
/// How much of what stands round a dead star is shown, so wide a ball, its radius in radians: by how far it is, all of them being as wide.
fn dead_shown(radius: f64) -> f64 {
    smooth(DEAD_FROM[0], DEAD_FROM[1], 1.0 / sin(radius).max(1e-12))
}
fn unit(v: V3) -> V3 {
    let l = dot3(v, v).sqrt();
    if l > 1e-9 { v.map(|c| c / l) } else { [0.0, 1.0, 0.0] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small flare is all seen; of a great one no more than twice and a quarter; the brighter, never the less seen by much.
    #[test]
    fn the_eye_is_told_little_of_a_flare() {
        let seen = |times: f64| times / told_of(times);
        assert!((seen(1.0) - 1.0).abs() < 1e-12);
        assert!(seen(1.3) > 1.28 && seen(2.0) > 1.75, "{} {}", seen(1.3), seen(2.0));
        for k in 0..60 {
            let times = 1.0 + 0.5 * f64::from(k);
            assert!((1.0..2.3).contains(&seen(times)), "{times}: {}", seen(times));
        }
    }
}
