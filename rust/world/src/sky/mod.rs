//! A world's sky and its light: what is worked out once of it, and what it is at a moment from where an eye is.
mod bodies;
mod colors;
mod edge;
pub mod eye;
pub mod faces;
pub mod given;
mod ground;
mod halo;
mod hour;
pub mod light;
mod looks;
pub mod neighbours;
pub mod northern;
mod regions;
pub mod seasons;
pub mod shed;
pub mod shine;

pub use bodies::{Close, CloseMoon, Grounds, PLANET_SLOTS, PLANETS, SkyPlanet, Turn, ground_turn, horizon_dip, moon_face, turned, under};
pub use colors::{Colors, rock_of};
pub use faces::Told as SunsTold;
pub use hour::{BodyLight, Giant, Hour, LightOf, SUN_SIZE, Sun, SunOther, ViewedMoon};

use base::sums::{atan2, length, pow, sqrt};
use rules::calendar::{Year, year_of};
use rules::environment::{Environment, Made};
use rules::heavens::{PhaseLaw, Seat, SkySystem, law_of};
use rules::light::air::{AirLayers, air_layers, air_layers_everywhere, sun_left};
use rules::light::atmosphere::{EARTH_DAY, exposure_to, optics, star_color};
use rules::light::rim::Turns;
use rules::light::{SUN_CD, V3, each};
use rules::moons::MoonSurface;
use rules::system::SpaceWeather;
use std::f64::consts::PI;

use crate::other_world::{Body, NO_AIR, lat_lon_on_planet};
use crate::weather::AtEye;
use crate::worlds::Placed;
use colors::{ByPlace, colors_of, reflected};
use neighbours::{Drawn, Glow, Neighbour, glow_of, home_drawn, home_seen, neighbours_from};
use seasons::Tones;

/// A star of magnitude 0, a share of the Sun's light from Earth.
pub fn star_light() -> f64 {
    pow(10.0, -0.4 * 26.74)
}
/// The stars' light with the zodiacal and the Milky Way's on level ground: so many lux of the Sun's.
/// No haze over the land for now (the owner, 2026-12-22, of the veil that came over the sea from 2 km down: "remove it completely from the planet
/// for now, no haze until weather is being worked on"): from high up its land is seen through its air's gas alone, none of its haze, its dust, the
/// weather's fog and dust or the low mist (world/rules/fromHigh.wgsl `HAZE_ON_LAND_`, the same). The sky keeps its own.
pub const HAZE_ON_LAND: bool = false;
const STARLIGHT: f64 = 5e-4 / SUN_CD;
/// The sky's exposure, a share of the eye's by day.
const EXPOSED: f64 = 0.55;

/// An eye over a world. `up`: the way there from its middle, in the gate's land's frame, and the land's right, up and back there (`frame`); `y`: m over the
/// gate's ground; `high`: over the ground under it; `aloft`: how much of the planet's own drawing shows, none on foot.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub up: V3,
    pub frame: [V3; 3],
    pub y: f64,
    pub high: f64,
    pub aloft: Option<f64>,
}
pub const UP: V3 = [0.0, 1.0, 0.0];
/// Nearer the gate than that, m, the sky is the gate's.
const OWN_SKY_FROM: f64 = 5000.0;
/// From so high up, m, every body is where it is from the eye.
pub const ORBIT_FROM: f64 = 100_000.0;
impl Eye {
    /// At the gate, on foot.
    pub const GATE: Eye = Eye { up: UP, frame: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], y: 0.0, high: 0.0, aloft: None };
    /// Where its sky is told from.
    fn sky_from(&self, radius: f64) -> (V3, [V3; 3]) {
        let far = radius * atan2(length([self.up[0], self.up[2]]), self.up[1]) > OWN_SKY_FROM;
        if far { (self.up, self.frame) } else { (UP, Eye::GATE.frame) }
    }
}
/// The land's right, up and back over a place of a chart laid at the gate.
pub fn frame_at(way: V3) -> [V3; 3] {
    let d = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    Eye::GATE.frame.map(|v| {
        let k = (d(UP, v) + d(way, v)) / (1.0 + d(UP, way)).max(1e-9);
        let back = 2.0 * d(UP, v);
        each(|i| v[i] - (UP[i] + way[i]) * k + way[i] * back)
    })
}

/// What is worked out once of a world's sky, when its gate is placed.
pub struct Sky {
    pub system: SkySystem,
    /// Its own seed, its environment where its gate stands, its body's scale height, km, and its radius, m.
    pub seed: u32,
    pub env: Environment,
    body: rules::system::PlanetBody,
    pub radius: f64,
    latitude: f64,
    facing: f64,
    longitude: f64,
    /// Its air as one (today's); and with only the share of its haze that lies over all of it, the look from high up's (part 11, B2: the rest is laid
    /// by place on the card, `world/rules/fromHigh.wgsl`). `air_now`: the one the sky's light, its pictures and the eye's metering take.
    pub air: AirLayers,
    pub air_everywhere: AirLayers,
    /// Its air's own glow; the night's light on level ground.
    pub glow: Glow,
    pub night: V3,
    /// How much its air bends light near the horizon, Earth's 1.
    pub refract: f64,
    /// How far its air turns what is seen, from the ground out to space.
    pub(crate) turns: Turns,
    /// How far the eye opens by day.
    pub exposure: f64,
    /// The look from high up as the plan's part 11 has it, where it is not today's: the game's own since 2026-12-21 (the owner); off, today's
    /// (`--old-look`, and the tests against today's).
    pub from_high: bool,
    /// The far land coloured by where each pixel of it comes from, which map level or baked page (the owner, 2026-12-22: "have colored lods to
    /// differenciate"; the developer's panel, F4, or `--levels`; `farPages.wgsl` `levelsTinted`): told the card as `u_globe.w` raised by 8 more, from
    /// high up alone. The globe's own the same (`patch::Globe::tinted`).
    pub tinted: bool,
    /// Its star's light there, by colour, the Sun's from Earth 1, no flare in it (`Hour::star`). As an eye has it.
    pub star: V3,
    suns: faces::Suns,
    /// The weather where the eye is, told by whoever draws its clouds: they hide the stars and all else there themselves, the glare of its sun by this
    /// (`Hour::before`), and a low sun lights the land by them (`Hour::under`).
    pub weather: AtEye,
    /// How strong their rays in the eye and their flares are, the player's comfort: 1 as they are, 0 none.
    pub rays: f64,
    /// A flare made to order on its star, for a driven copy; never in the game.
    pub ordered: Option<faces::Ordered>,
    /// What it reflects on the whole.
    pub reflects: V3,
    /// The same by place of its map, and the map's way for a way of the land's.
    by_place: ByPlace,
    on_map: [f64; 9],
    pub neighbours: Vec<Neighbour>,
    /// The grounds the card keeps of its bodies, as the game tells them each frame.
    pub grounds: Grounds,
    /// Whether bodies under the horizon are left out (the owner's rule: nothing drawn that cannot be seen); today's drew them, the land over them, so
    /// what is held to today's figures is told without.
    pub culls: bool,
    home: Drawn,
    /// The same, a planet, its ground's light to tell.
    home_seen: Option<Neighbour>,
    /// Every moon's, by its ground (`MoonSurface`'s order).
    moons: [Drawn; 5],
    /// Its dust's, for a moon seen from high up.
    pub dust: Option<PhaseLaw>,
    /// Its stars' winds; whether it is a giant's moon, whose field guides them.
    winds: SpaceWeather,
    by_giant: bool,
    pub colors: Colors,
    pub tones: Tones,
    dry: bool,
}
const SURFACES: [MoonSurface; 5] = [MoonSurface::Rock, MoonSurface::Dark, MoonSurface::Ice, MoonSurface::Sulphur, MoonSurface::Haze];

/// How high the flat sheet of clouds stands, m over the sea on an Earth: a stand-in till they have a thickness (docs/systems/clouds-from-high-up.md).
pub const SHEET: f64 = 6000.0;
/// A world's system as its own sky has it, and from where: its gate's latitude, how its view is turned, its longitude (nought where the gate's own days are told).
pub fn seated(p: &Placed) -> Option<(SkySystem, [f64; 3])> {
    let (facts, place, env) = (&p.mapped.facts, &p.gate.place, &p.gate.env);
    let gated = facts.which.body == Body::Gate;
    // (From its gate, its system as its gate's world makes it where it stands; from another, as its seed does.)
    let map = facts.bodies_of(if gated { env } else { &facts.home });
    let home_bodies = facts.bodies_of(&facts.home);
    let moon = if let Body::Moon(id) = facts.which.body { Some(id.of(&home_bodies)?) } else { None };
    let seat = match facts.which.body {
        Body::Gate => Seat::Gate,
        Body::Planet(k) => Seat::Planet(usize::from(k)),
        Body::Moon(_) => Seat::Moon(&moon?.id),
    };
    let longitude = if gated { 0.0 } else { lat_lon_on_planet(facts.seed, place.up)[1] };
    Some((SkySystem::of(map, seat)?, [place.latitude, place.facing, longitude]))
}
impl Sky {
    /// None: its system cannot say where it is. A tenth of a second's work: aside.
    pub fn new(p: &Placed) -> Option<Sky> {
        let (facts, env) = (&p.mapped.facts, &p.gate.env);
        let gated = facts.which.body == Body::Gate;
        let seed = facts.which.seed;
        // (From its gate, its system as its gate's world makes it where it stands; from another, as its seed does.)
        let map = facts.bodies_of(if gated { env } else { &facts.home });
        let home_bodies = facts.bodies_of(&facts.home);
        // (Its calendar at its orbit's pace, Kepler's: the gate's world's by its system's bodies, another's as its own year tells.)
        let year = year_of(env, facts.seed);
        let year = Year { round: if gated { map.round_of(map.gate()) } else { year.round }, ..year };
        let moon = if let Body::Moon(id) = facts.which.body { Some(id.of(&home_bodies)?) } else { None };
        let index = match facts.which.body {
            Body::Gate => home_bodies.system.planets.iter().position(|p| p.gate).unwrap_or(0),
            Body::Planet(k) => usize::from(k),
            Body::Moon(id) => usize::from(id.planet),
        };
        let surface = moon.map(|m| m.surface.unwrap_or(MoonSurface::Rock));
        // (Another world's own: no giant of its gate's.)
        let mut around = map.system.clone();
        if !gated {
            around.giant = None;
        }
        let neighbours = neighbours_from(&home_bodies, moon.is_none().then_some(index));
        let home_seen = home_seen(&home_bodies, index, surface);
        let radius = facts.body.radius_km * 1000.0;
        let air = air_layers(env, facts.body.scale_height * 1000.0, radius);
        // (What its suns are seen through is what its sky is drawn by, `air_now`: by the land's own haze, a noon's glare was a quarter weaker.)
        let everywhere = air_layers_everywhere(env, facts.body.scale_height * 1000.0, radius);
        let (colors, hue) = (colors_of(env, facts.seed), star_color(env.star.temperature));
        let glow = Glow { at: air.glow, ..glow_of(env, &air) };
        let mut earthly = env.clone();
        if env.atmosphere.pressure <= 0.0 {
            earthly.atmosphere = EARTH_DAY;
        }
        let (system, [latitude, facing, longitude]) = seated(p)?;
        let (reflects, by_place) = reflected(&p.mapped.map, env, &colors, air);
        let suns = faces::Suns::of(&system, home_bodies.system.clone(), seed, env.star.insolation, hue, |light| exposure_to(&earthly.atmosphere, light) * EXPOSED);
        let refract = sqrt((optics(&env.atmosphere).rayleigh[1] / 0.097) * env.atmosphere.pressure).min(2.5);
        Some(Sky {
            system,
            rays: 1.0,
            ordered: None,
            weather: AtEye::CLEAR,
            seed: facts.seed,
            radius,
            latitude,
            facing,
            longitude,
            night: night_light(&air, &glow),
            refract,
            turns: Turns::of(&everywhere, refract),
            exposure: suns.lit.exposure,
            from_high: true,
            tinted: false,
            star: suns.lit.star,
            suns,
            reflects,
            by_place,
            on_map: shine::map_turn(&p.gate.place),
            home: home_drawn(home_seen.as_ref(), surface),
            home_seen,
            neighbours,
            grounds: Grounds::default(),
            culls: true,
            moons: SURFACES.map(|s| Drawn::moon(rules::heavens::albedo_of(s), law_of(s))),
            dust: surface.map(law_of),
            winds: SpaceWeather::of(&around, seed),
            by_giant: around.giant.is_some(),
            // (Its covers' plants made from what grows on them: its grass, made once more here, some milliseconds.)
            tones: Tones::new(env, facts.seed, p.mapped.grass().as_ref()),
            dry: p.mapped.map.kit.no_water > 0.5,
            env: Environment { year: Some(year), ..env.clone() },
            body: facts.body.clone(),
            air_everywhere: everywhere,
            air,
            glow,
            colors,
        })
    }
    /// The grounds the card keeps, told each frame: its planets and the world itself lit by what theirs reflect on the mean once baked (today's
    /// world.ts neighboursNow and homeDrawn), by their estimate again once let go of; its moons' drawn by it (`SkyPlanet::mean`).
    pub fn tell_grounds(&mut self, g: Grounds) {
        if g.means != self.grounds.means {
            let mean = |body: Option<usize>| g.means.iter().find(|m| m.0 == body).map(|m| m.1);
            for n in &mut self.neighbours {
                n.grounded(self.system.body_of(n.index).and_then(|b| mean(Some(b))));
            }
            if let Some(h) = &mut self.home_seen {
                h.grounded(mean(None));
                self.home = h.drawn.clone();
            }
        }
        self.grounds = g;
    }
    /// The grounds told to the sky left, as this one's at once, one going over to this world from that: told the next frame alone, the balls of all the
    /// others were bare in the first one. The world left is one of its bodies now, this one no more.
    pub fn grounds_from(&mut self, left: &Sky) {
        let (was, me) = (left.system.me, self.system.me);
        let now = |body: Option<usize>| match body {
            None => Some(was),
            Some(b) if b == me => None,
            other => other,
        };
        let g = &left.grounds;
        self.tell_grounds(Grounds {
            kept: g.kept.iter().map(|&(body, frame)| (now(body), frame)).collect(),
            fine: g.fine.map(|(body, frame, top)| (now(body), frame, top)),
            means: g.means.iter().map(|&(body, mean)| (now(body), mean)).collect(),
        });
    }
    /// The look from high up, or today's: its air, and the balls of its planets in it (`Neighbour::seen_through`).
    pub fn look_from_high(&mut self, on: bool) {
        if self.from_high != on {
            self.from_high = on;
            self.turns = Turns::of(self.air_now(), self.refract);
        }
        let hazy = self.hazy();
        self.neighbours.iter_mut().chain(&mut self.home_seen).for_each(|n| n.seen_through(hazy));
        if let Some(h) = &self.home_seen {
            self.home = h.drawn.clone();
        }
    }
    /// Its air as the sky is drawn by: from high up, only the share of its haze that lies over all of it.
    pub fn air_now(&self) -> &AirLayers {
        if self.from_high { &self.air_everywhere } else { &self.air }
    }
    /// Whether its land is seen through haze: its air's haze and dust, the weather's fog and dust near the ground. Today's look always; from high up
    /// as `HAZE_ON_LAND` has it.
    pub fn hazy(&self) -> bool {
        !self.from_high || HAZE_ON_LAND
    }
    /// Nothing is drawn for Earth's own system: its planets are no worlds of ours.
    fn earth(&self) -> bool {
        self.env.world == Some(Made::Earth)
    }
    fn moon_drawn(&self, surface: MoonSurface) -> &Drawn {
        &self.moons[surface as usize]
    }
    /// Without any air: its land is drawn by programs of their own.
    pub fn airless(&self) -> bool {
        !self.airy()
    }
    fn airy(&self) -> bool {
        self.env.atmosphere.pressure > NO_AIR
    }
}
/// Its glow's, through the air under it, and the stars'.
fn night_light(air: &AirLayers, glow: &Glow) -> V3 {
    let up = 2.0 * PI * sqrt(PI) * glow.at[1];
    let (through, star) = (sun_left(air, 0.0, 1.0), star_color(5000.0));
    each(|i| glow.light[i] * up * through[i] + STARLIGHT * star[i])
}
