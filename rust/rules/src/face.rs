//! What a star looks like: its face, for all that draws one (the sky, the star map, a card), by what the star is and the moment; and its flares, by the
//! clock its storms keep (`SpaceWeather`), which the aurora reads. The science, its figures and where each comes from:
//! docs/render-tricks/09-what-a-sun-looks-like.md, 17.1 to 17.5; the design: docs/rust-plan/19-the-suns/02-the-design.md, 1.
use base::stream::Stream;
use base::sums::{exp, log, mix, pow, sin, smooth};

use crate::ephemeris::EARTH_PACE;
use crate::light::star_light::{SUN_K, dwarf_color, eye_share, glow_color, surface};
use crate::light::{V3, each};
use crate::stars::{HoleView, Star, StarLayout, StellarKind};
use crate::system::{SpaceWeather, StarSystem, Storm, star_winds};
use crate::{HOUR, MINUTE, TURN, clamp};

/// A star's face at a moment. Plain numbers, in the star's own radii and shares of its own light: nothing here hangs on who looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub kind: StellarKind,
    /// Its light (`color_of`).
    pub color: V3,
    /// How much light an eye gets of it, the same heat from the Sun giving 1.
    pub seen: f64,
    /// Its surface to an eye, the Sun's = 1 (`star_light::SUN_SURFACE`).
    pub surface: f64,
    pub edge: Edge,
    pub spots: Option<Spots>,
    pub cells: Option<Cells>,
    /// A brown dwarf's straight bands, along its turning: how strong, 0 to 1.
    pub bands: f64,
    pub corona: Option<Corona>,
    pub disc: Option<HoleDisc>,
    /// Its own number, 0 to 997: where its spots, its cells and its bands lie.
    pub own: f64,
}
/// How it darkens to its rim: a place of its disc whose ground is seen at an angle of cosine µ is as bright as its middle times µ to these powers
/// (red, green, blue); and over what share of its radius it fades to nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub powers: V3,
    pub soft: f64,
}
/// Its dark spots, in two belts: how much of its face they cover; how much light is left in their dark middle, by colour; the belts' sines of latitude,
/// from, to, the same on both sides of its equator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spots {
    pub cover: f64,
    pub left: V3,
    pub belts: [f64; 2],
}
/// Its boiling: how many cells across it, how much brighter their middles are than the whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cells {
    pub across: f64,
    pub bright: f64,
}
/// The faint light round it: how bright just off its edge, its disc's middle = 1; how far out it is seen, in radii; 0, long streamers along its equator,
/// to 1, all round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corona {
    pub bright: f64,
    pub reach: f64,
    pub round: f64,
}
/// A black hole's: its width in its planets' sky, the Sun's from Earth = 1; how it is seen; the warmth of its middle, where most of its light comes
/// from, and of its rim, K.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleDisc {
    pub size: f64,
    pub view: HoleView,
    pub within: f64,
    pub rim: f64,
}

/// The Sun's edge, by colour (Hestroffer and Magnan, 1998).
pub const SUN_EDGE: V3 = [0.397, 0.503, 0.652];
/// How much a star's edge darkens near the eye's best colour, by its warmth: the first number of the usual law, 1 - u (1 - µ) (17.3).
const DARKENS: [(f64, f64); 3] = [(3000.0, 0.75), (SUN_K, 0.6), (50_000.0, 0.17)];
/// As the Sun's surface air thins by e, a share of its radius.
const SUN_SOFT: f64 = 2e-4;
/// A Wolf-Rayet star's edge is lost in its own wind.
const WIND_SOFT: f64 = 0.3;
/// Cooler, a star boils up to its surface: it has spots, flares; over it, none. K.
const BOILS_UNDER: f64 = 6700.0;
/// The warmest that has a corona, K: A stars have none.
const CORONA_UNDER: f64 = 7500.0;
/// The most of a face spots are seen to cover (four K and M dwarfs watched by Kepler: 2 to 8.5 %).
pub const SPOTS_MOST: f64 = 0.085;
/// The Sun's cells across it: 1,000 km each.
const SUN_CELLS: f64 = 1400.0;
/// A hole's disc in the sky, as `sky::star_size` has it.
const DISC_SIZE: f64 = 1.6;
/// Its rim's warmth, K: past it the disc is dust, and dark.
const RIM: f64 = 1800.0;

/// A star's own number, where nothing else says how its face lies: the star map's own since it was today's.
fn own_number(star: &Star, seed: u32) -> f64 {
    let (count, last) = star.id.encode_utf16().fold((0, 0), |(n, _), c| (n + 1, u32::from(c)));
    (Stream::new(seed, 900 + count + last).share() * 997.0).round()
}
/// Where in its storms' cycle a star is: 0 quiet, 1 at its stormiest (`SpaceWeather::at`'s own).
fn stirred(star: &Star, now: f64) -> f64 {
    0.5 + 0.5 * sin(TURN * now / (star.cycle_hours * HOUR) + TURN * star.cycle_offset)
}
/// How high its air reaches beside its radius, the Sun's = 1: its warmth over its pull.
fn swollen(star: &Star) -> f64 {
    (star.temperature / SUN_K) * star.radius / star.mass.max(1e-3)
}
/// Between a list's rows, by the logarithm of the warmth; its ends held.
fn by_warmth<const N: usize>(rows: &[(f64, f64); N], kelvin: f64) -> f64 {
    let k = rows.iter().position(|(t, _)| kelvin < *t).unwrap_or(N - 1).clamp(1, N - 1);
    let ((from, a), (to, b)) = (rows[k - 1], rows[k]);
    mix(a, b, clamp(log(kelvin.max(1.0) / from) / log(to / from), 0.0, 1.0))
}
/// The power of µ that takes as much of a disc's whole light as a first number so large.
fn power_of(u: f64) -> f64 {
    2.0 / (1.0 - u / 3.0) - 2.0
}
fn edge_of(star: &Star) -> Edge {
    let k = power_of(by_warmth(&DARKENS, star.temperature)) / power_of(by_warmth(&DARKENS, SUN_K));
    let soft = if star.kind == StellarKind::WolfRayet { WIND_SOFT } else { SUN_SOFT * swollen(star) };
    Edge { powers: SUN_EDGE.map(|p| p * k), soft }
}
fn spots_of(star: &Star, now: f64) -> Option<Spots> {
    if star.kind != StellarKind::Main || star.temperature >= BOILS_UNDER {
        return None;
    }
    // (The Sun's, under half a hundredth at its stormiest; the cooler a star, the deeper it boils and the more it is spotted.)
    let cooler = 1.0 + 2.0 * smooth(5300.0, 3300.0, star.temperature);
    let cover = SPOTS_MOST.min(0.0045 * star.activity * cooler * (0.15 + 0.85 * stirred(star, now)));
    // (By 500 K on a cool red dwarf, 1,500 on a star as the Sun: Herbst and others, 2020.)
    let dark = star.temperature - mix(500.0, 1500.0, smooth(3300.0, 5800.0, star.temperature));
    let (own, spot) = (glow_color(star.temperature), glow_color(dark));
    let left = surface(dark) / surface(star.temperature);
    Some(Spots { cover, left: each(|c| (left * spot[c] / own[c].max(1e-9)).min(1.0)), belts: [0.1, 0.42 + 0.5 * (cover / SPOTS_MOST).sqrt()] })
}
fn cells_of(star: &Star) -> Option<Cells> {
    let boils = star.temperature < BOILS_UNDER;
    match star.kind {
        StellarKind::Main if boils => Some(Cells { across: SUN_CELLS / swollen(star), bright: 0.15 }),
        // (A few great ones on a swollen star: 27 % of its width each on π¹ Gruis; no more than a dozen on any, or none would be seen on a giant.)
        StellarKind::Giant => Some(Cells { across: few_cells(star), bright: 0.5 }),
        StellarKind::Supergiant => Some(Cells { across: few_cells(star), bright: if boils { 0.7 } else { 0.12 } }),
        _ => None,
    }
}
fn few_cells(star: &Star) -> f64 {
    clamp(SUN_CELLS / pow(swollen(star), 1.22), 3.7, 12.0)
}
fn corona_of(star: &Star, now: f64) -> Option<Corona> {
    (star.kind == StellarKind::Main && star.temperature < CORONA_UNDER).then(|| {
        let round = stirred(star, now);
        Corona { bright: 1e-6 * clamp(star.activity.sqrt() * (0.6 + 0.8 * round), 0.2, 8.0), reach: mix(20.0, 10.0, round), round }
    })
}

/// The colour of a star's light outside any air, the Sun's white, as bright as 1: by its warmth alone, but for the main sequence's, worked out from their
/// own spectra; white where it gives none.
pub fn color_of(star: &Star) -> V3 {
    match star.kind {
        _ if star.temperature <= 0.0 => [1.0; 3],
        StellarKind::Main => dwarf_color(star.temperature),
        _ => glow_color(star.temperature),
    }
}
/// A star's face at `now`, ms: what of it changes, its spots and its corona, goes by its storms' cycle, over days. Kept by who draws it often.
pub fn face_of(star: &Star, seed: u32, now: f64) -> Face {
    let t = star.temperature;
    let disc = (star.disc == Some(true)).then(|| HoleDisc { size: DISC_SIZE, view: star.view.unwrap_or(HoleView::Edge), within: t, rim: RIM });
    Face {
        kind: star.kind,
        color: color_of(star),
        seen: eye_share(t),
        surface: surface(t),
        edge: edge_of(star),
        spots: spots_of(star, now),
        cells: cells_of(star),
        bands: if star.kind == StellarKind::BrownDwarf { 1.0 } else { 0.0 },
        corona: corona_of(star, now),
        disc,
        own: own_number(star, seed),
    }
}

// ------------------------------------------------------------------------------------------ flares

/// A flare at a moment, as the gate's world sees it on its star.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flare {
    /// Where on the disc, in its radii: along its turning, towards its north.
    pub at: [f64; 2],
    /// How wide the patch that burns, in its radii.
    pub wide: f64,
    /// How much light it adds for an eye, the star's own = 1; its colour, as `Face::color`.
    pub light: f64,
    pub color: V3,
}
/// Which of a system's stars flares at its gate's world, and by what clock: the one whose wind its field feels most (`SpaceWeather::of`). Kept; asked each beat.
#[derive(Clone, Copy, Debug)]
pub struct Flares {
    weather: SpaceWeather,
    /// Its place in the system's list.
    pub star: usize,
    /// How far, AU.
    distance: f64,
    /// The most a flare adds, the star's own light = 1.
    most: f64,
    surface: f64,
    seed: u32,
}
/// A second of life in the rules' clock's time, which runs its worlds so many times as fast (`EARTH_PACE`): what is told in life's hours and minutes below.
const LIFE: f64 = 1.0 / EARTH_PACE;
/// What a flare's wind takes to cross an AU, ms, the greatest's and the least's: one to three days of life from the Sun to the Earth.
const CROSSES: [f64; 2] = [24.0 * HOUR * LIFE, 72.0 * HOUR * LIFE];
/// Farther than this no wind of a star's brings a storm worth a flash, AU.
const FARTHEST: f64 = 40.0;
/// The most a flare adds, by the star's warmth, in tens to the power: 68 times its own light (Proxima, 2016) at 3,000 K, under a ten-thousandth on the Sun.
const ADDS: [(f64, f64); 2] = [(3000.0, 1.83), (SUN_K, -4.0)];
/// How many times ten less the least storm's adds than the greatest's.
const LESSER: f64 = 3.0;
/// Under this share of its star's light a flare is told as none.
const FAINTEST: f64 = 1e-6;
/// The numbers of where a flare stands: a stream of its own.
const PLACE: u32 = 2031;

/// How strong a flare is, `t` in the time it stays over half its height: up as fast as it falls to half, then slower (Davenport and others, 2014, for the
/// fall); 0 once 12 of them have passed.
fn burst(t: f64) -> f64 {
    if t < 0.0 { smooth(-1.0, 0.0, t) } else { (0.69 * exp(-1.6 * t) + 0.31 * exp(-0.28 * t)) * (1.0 - smooth(7.0, 12.0, t)) }
}
/// How long a storm so strong keeps its flare over half its height, ms: some minutes of life.
fn lasts(strength: f64) -> f64 {
    (1.5 + 4.5 * strength) * MINUTE * LIFE
}

impl Flares {
    /// None where the star that stirs its field does not flare to an eye.
    pub fn of(system: &StarSystem, seed: u32) -> Option<Flares> {
        let winds = star_winds(system);
        let star = winds[0].star;
        let far = system.layout == StarLayout::WidePair && star.id != system.star.id;
        let distance = if far { system.separation } else { system.orbit.distance };
        if star.kind != StellarKind::Main || star.temperature >= BOILS_UNDER || distance > FARTHEST {
            return None;
        }
        // (As its warmth goes, not its logarithm: from 3,000 K up.)
        let ((cool, top), (warm, low)) = (ADDS[0], ADDS[1]);
        let most = pow(10.0, mix(top, low, (star.temperature.max(cool) - cool) / (warm - cool)));
        let at = system.stars.iter().position(|s| s.id == star.id)?;
        Some(Flares { weather: SpaceWeather::of(system, seed), star: at, distance, most, surface: surface(star.temperature), seed })
    }
    /// What its wind takes to reach the gate's world, ms: the stronger, the sooner.
    fn crosses(&self, strength: f64) -> f64 {
        self.distance * mix(CROSSES[1], CROSSES[0], clamp(strength, 0.0, 1.0))
    }
    /// When the flash of a storm was, ms: its wind crosses, then the storm begins.
    pub fn flash(&self, storm: &Storm) -> f64 {
        storm.begins() - self.crosses(storm.strength)
    }
    /// How much light the flare of a storm so strong adds at its flash, the star's own = 1.
    pub fn of_strength(&self, strength: f64) -> f64 {
        self.most * pow(10.0, -LESSER * (1.0 - strength) / 0.65)
    }
    /// The brightest of its flares at `now`, ms: each the flash of a storm that comes later, the very one the aurora will read. (Two at once: once in some
    /// hundreds, and the lesser is not told.)
    pub fn at(&self, now: f64) -> Option<Flare> {
        // (A storm is at its height in the slot that draws it, a slot after it begins at most.)
        let (soonest, latest) = (now - 12.0 * lasts(1.0) + self.crosses(1.0), now + lasts(1.0) + self.crosses(0.0));
        let mut best: Option<(f64, i64, f64)> = None;
        for slot in SpaceWeather::slot(soonest)..=SpaceWeather::slot(latest) + 1 {
            let Some(storm) = self.weather.from_its_star(slot) else { continue };
            let light = self.of_strength(storm.strength) * burst((now - self.flash(&storm)) / lasts(storm.strength));
            if light > best.map_or(FAINTEST, |b| b.0) {
                best = Some((light, slot, storm.strength));
            }
        }
        let (light, slot, strength) = best?;
        let mut random = Stream::new(self.seed.wrapping_mul(2_654_435_761) ^ (slot as u32).wrapping_mul(40503), PLACE);
        // (On the side the planet sees, or its storm would go elsewhere; in the spots' belts.)
        let along = random.between(-0.6, 0.6);
        let north = random.between(0.1, 0.45) * if random.share() < 0.5 { -1.0 } else { 1.0 };
        // (A patch of 9,000 K, the greatest's 14,000: as wide as what it adds asks.)
        let kelvin = mix(9000.0, 14_000.0, smooth(0.35, 1.0, strength));
        let wide = (light * self.surface / surface(kelvin)).sqrt().min(0.6);
        Some(Flare { at: [along, north], wide, light, color: glow_color(kelvin) })
    }
}
/// A star's light with its flare's in it: its colour, as bright as 1; how many times brighter it is.
pub fn with_flare(face: &Face, flare: Option<&Flare>) -> (V3, f64) {
    let Some(f) = flare else { return (face.color, 1.0) };
    let all = 1.0 + f.light;
    (each(|c| (face.color[c] + f.color[c] * f.light) / all), all)
}
