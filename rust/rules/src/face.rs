//! What a star looks like: its face, for all that draws one (the sky, the star map, a card), by what the star is and the moment; and its flares, by the
//! clock its storms keep (`SpaceWeather`), which the aurora reads. The science, its figures and where each comes from:
//! docs/render-tricks/09-what-a-sun-looks-like.md, 17.1 to 17.5 and 17.8; the design: docs/rust-plan/19-the-suns/02-the-design.md, 1, and 05-flares-and-ovals.md.
use base::stream::Stream;
use base::sums::{cbrt, exp, log, log10, mix, pow, sin, sin_cos, smooth};

use crate::ephemeris::EARTH_PACE;
use crate::light::star_light::{SUN_K, dwarf_color, eye_share, glow_color, surface};
use crate::light::{V3, each};
use crate::stars::{HoleView, Star, StarLayout, StellarKind, main_sequence};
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

/// A star's place in its system, as a number, by its id: how long it is, and its last letter.
pub(crate) fn by_id(star: &Star) -> u32 {
    let (count, last) = star.id.encode_utf16().fold((0, 0), |(n, _), c| (n + 1, u32::from(c)));
    count + last
}
/// A star's own number, where nothing else says how its face lies: the star map's own since it was today's.
fn own_number(star: &Star, seed: u32) -> f64 {
    (Stream::new(seed, 900 + by_id(star)).share() * 997.0).round()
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
/// The gas a storm throws off its star as it flares, on its way: the very cloud that brings the aurora when it comes (`Flares::crosses`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thrown {
    /// Where it left, as `Flare::at`; which way its arch lies there, radians from along the star's turning.
    pub at: [f64; 2],
    pub lies: f64,
    /// How far its top is over the star's ground, in the star's radii.
    pub out: f64,
    /// Its storm's strength.
    pub strength: f64,
}
/// The loops a storm's flare leaves standing on its star, down which its gas rains for hours of life once it cools.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rained {
    /// Where, and which way they lie: as `Thrown`, for they stand where its gas left.
    pub at: [f64; 2],
    pub lies: f64,
    /// How long since the flash, in hours of life: up to `RAINS`.
    pub hours: f64,
    pub strength: f64,
}
/// Which of a system's stars flares at its gate's world, and by what clock: the one whose wind its field feels most (`SpaceWeather::of`). Kept; asked each beat.
#[derive(Clone, Copy, Debug)]
pub struct Flares {
    weather: SpaceWeather,
    /// Its place in the system's list.
    pub star: usize,
    /// How far, AU.
    distance: f64,
    /// How wide its star, its radius in AU.
    radius: f64,
    /// The most a flare adds, the star's own light = 1.
    most: f64,
    surface: f64,
    seed: u32,
}
/// A second of life in the rules' clock's time, which runs its worlds so many times as fast (`EARTH_PACE`): what is told in life's hours and minutes below.
const LIFE: f64 = 1.0 / EARTH_PACE;
/// How many times as fast as in life what stands over a star is shown: its rains, a flare's loops, the gas a storm throws. An hour of its life goes by in a minute, so that one
/// sees it move (the owner, 2026-12-29). When a storm flares and when it comes are life's own.
pub const QUICKER: f64 = 60.0;
/// What a flare's wind takes to cross an AU, ms, the greatest's and the least's: one to three days of life from the Sun to the Earth.
const CROSSES: [f64; 2] = [24.0 * HOUR * LIFE, 72.0 * HOUR * LIFE];
/// Farther than this no wind of a star's brings a storm worth a flash, AU.
const FARTHEST: f64 = 40.0;
/// The most a flare adds, by the star's warmth, in tens to the power: some 25 times its own light to an eye at 3,000 K (Proxima, 2016: the 68 times told of it
/// were in blue-green light, where a red dwarf is darkest), a ten-thousandth on the Sun.
const ADDS: [(f64, f64); 2] = [(3000.0, 1.4), (SUN_K, -4.0)];
/// How many times ten less the least storm's adds than the greatest's.
const LESSER: f64 = 3.0;
/// The least storm's strength (`SpaceWeather`'s own); the greatest's is 1.
const LEAST: f64 = 0.35;
/// Under this share of its star's light a flare is told as none.
const FAINTEST: f64 = 1e-6;
/// The numbers of where a flare stands: a stream of its own.
const PLACE: u32 = 2031;
/// Where one made to order does.
const ORDERED_AT: [f64; 2] = [0.86, 0.15];
/// How long the loops a flare leaves stand and rain, hours of life (19 July 2012: the better part of a day, most of it in the first ten hours).
pub const RAINS: f64 = 10.0;
/// The Sun's radius, AU.
const SUN_RADIUS: f64 = 1.0 / 215.03;
/// A storm's gas is seen from so far over its star's ground to so far, in its radii: past that it is too thin.
const THROWN_FROM: f64 = 0.03;
pub const THROWN_SEEN: f64 = 12.0;
/// How high it stands by the time it has its speed, in radii; how much of its way at that speed it has been swelling for at the flash.
const LOOSE: f64 = 0.35;
const SWELLS: f64 = 0.9;
/// How far gas is, `x` the way it would have gone since the flash had it always had its speed: a soft start of that line.
fn gone(x: f64) -> f64 {
    if x > 20.0 * LOOSE { x } else { LOOSE * log(1.0 + exp(x / LOOSE)) }
}

/// How strong a flare is, `t` in the time it stays over half its height: up as fast as it falls to half, then slower (Davenport and others, 2014, for the
/// fall); 0 once 12 of them have passed.
fn burst(t: f64) -> f64 {
    if t < 0.0 { smooth(-1.0, 0.0, t) } else { (0.69 * exp(-1.6 * t) + 0.31 * exp(-0.28 * t)) * (1.0 - smooth(7.0, 12.0, t)) }
}
/// How long a storm so strong keeps its flare over half its height, ms: some minutes of life.
fn lasts(strength: f64) -> f64 {
    (1.5 + 4.5 * strength) * MINUTE * LIFE
}
/// The most a flare adds on a star so warm, its own light = 1. (As its warmth goes, not its logarithm: from 3,000 K up.)
fn most_of(kelvin: f64) -> f64 {
    let ((cool, top), (warm, low)) = (ADDS[0], ADDS[1]);
    pow(10.0, mix(top, low, (kelvin.max(cool) - cool) / (warm - cool)))
}
/// How warm the patch of a storm's flare, K: 9,000, the greatest's 14,000.
fn burns_at(strength: f64) -> f64 {
    mix(9000.0, 14_000.0, smooth(LEAST, 1.0, strength))
}
/// How wide a patch, in the star's radii: as what it adds asks, by how bright the star's surface is and its own.
fn patch(light: f64, star: f64, burning: f64) -> f64 {
    (light * star / burning).sqrt().min(0.6)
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
        let most = most_of(star.temperature);
        let at = system.stars.iter().position(|s| s.id == star.id)?;
        Some(Flares { weather: SpaceWeather::of(system, seed), star: at, distance, radius: star.radius * SUN_RADIUS, most, surface: surface(star.temperature), seed })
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
        self.most * pow(10.0, -LESSER * (1.0 - strength) / (1.0 - LEAST))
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
        let kelvin = burns_at(strength);
        Some(Flare { at: self.stands(slot).0, wide: patch(light, self.surface, surface(kelvin)), light, color: glow_color(kelvin) })
    }
    /// Where a slot's flare stands, as `Flare::at`; which way its gas lies.
    fn stands(&self, slot: i64) -> ([f64; 2], f64) {
        let mut random = Stream::new(self.seed.wrapping_mul(2_654_435_761) ^ (slot as u32).wrapping_mul(40503), PLACE);
        // (On the side the planet sees, or its storm would go elsewhere; in the spots' belts.)
        let along = random.between(-0.6, 0.6);
        let north = random.between(0.1, 0.45) * if random.share() < 0.5 { -1.0 } else { 1.0 };
        ([along, north], random.between(-1.4, 1.4))
    }
    /// How far a storm's gas is over its star's ground so long after its flash, ms, in the star's radii: it swells, breaks loose at the flash, then goes at the
    /// speed its wind crosses at, so that it comes to the planet as the storm begins.
    pub fn gone(&self, strength: f64, after: f64) -> f64 {
        gone(after * self.distance / (self.crosses(strength) * self.radius))
    }
    /// The last gas its storms threw, while it can be seen: from its first swelling till it is `THROWN_SEEN` radii out.
    pub fn thrown(&self, now: f64) -> Option<Thrown> {
        // (A flash is so long before its storm begins, a storm at its height a slot after that at most: as in `at`.)
        let one = |strength: f64| self.crosses(strength) * self.radius / self.distance / QUICKER;
        let (soonest, latest) = (now - THROWN_SEEN * one(0.0) + self.crosses(1.0), now + SWELLS * one(0.0) + self.crosses(0.0));
        let mut last: Option<(f64, i64, f64)> = None;
        for slot in SpaceWeather::slot(soonest)..=SpaceWeather::slot(latest) + 1 {
            let Some(storm) = self.weather.from_its_star(slot) else { continue };
            let flash = self.flash(&storm);
            if last.is_none_or(|l| flash > l.0) && (THROWN_FROM..THROWN_SEEN).contains(&self.gone(storm.strength, (now - flash) * QUICKER)) {
                last = Some((flash, slot, storm.strength));
            }
        }
        let (flash, slot, strength) = last?;
        let (at, lies) = self.stands(slot);
        Some(Thrown { at, lies, out: self.gone(strength, (now - flash) * QUICKER), strength })
    }
    /// The loops its last storm's flare left, while they rain.
    pub fn rained(&self, now: f64) -> Option<Rained> {
        let hour = HOUR * LIFE / QUICKER;
        // (A storm begins as long after its flash as its wind takes: in one of these slots.)
        let (soonest, latest) = (now - RAINS * hour + self.crosses(1.0), now + self.crosses(0.0));
        let storms = (SpaceWeather::slot(soonest) - 1..=SpaceWeather::slot(latest) + 1).filter_map(|slot| Some((slot, self.weather.from_its_star(slot)?)));
        let since = |storm: &Storm| (now - self.flash(storm)) / hour;
        let (slot, storm) = storms.filter(|(_, s)| (0.0..RAINS).contains(&since(s))).min_by(|a, b| since(&a.1).total_cmp(&since(&b.1)))?;
        let (at, lies) = self.stands(slot);
        Some(Rained { at, lies, hours: since(&storm), strength: storm.strength })
    }
    /// Those of a flare made to order, the greatest storm's.
    pub fn rained_of(&self, minutes: f64) -> Option<Rained> {
        let hours = minutes * QUICKER / 60.0;
        (0.0..RAINS).contains(&hours).then_some(Rained { at: ORDERED_AT, lies: 1.3, hours, strength: 1.0 })
    }
    /// The gas of a flare made to order (`flare_of`), of the greatest storm's, so many minutes of life after it.
    pub fn thrown_of(&self, minutes: f64) -> Option<Thrown> {
        let out = self.gone(1.0, minutes * QUICKER * MINUTE * LIFE);
        (THROWN_FROM..THROWN_SEEN).contains(&out).then_some(Thrown { at: ORDERED_AT, lies: 1.3, out, strength: 1.0 })
    }
}

/// A red dwarf's daily flares: small ones, by chance alone, with no storm after them; the great ones are `Flares`. Of any star of a system, by its own id.
/// Made once a star, asked each beat. The rule, and what it was held to: docs/rust-plan/19-the-suns/05-flares-and-ovals.md.
#[derive(Clone, Debug)]
pub struct SmallFlares {
    /// The star's own stream, off which each slot's is taken.
    own: u32,
    /// How likely a slot is to have one.
    chance: f64,
    /// The star's light, in Suns; its surface, the Sun's = 1.
    luminosity: f64,
    surface: f64,
    /// The coolest patch's colour and surface, and the warmest's.
    burning: [(V3, f64); 2],
    /// The slot it was last asked in, and all that burn at some moment of it, from the first begun.
    slot: Option<i64>,
    alive: Vec<SmallFlare>,
}
/// One of them, whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmallFlare {
    /// When it is at its height, and how long it stays over half of it, ms.
    pub flash: f64,
    pub lasts: f64,
    /// How much light it adds at its height, the star's own = 1.
    pub adds: f64,
    /// Where on the disc, as `Flare::at`.
    at: [f64; 2],
    /// How warm it burns: 0 the coolest, 1 the warmest.
    warm: f64,
}
/// The warmest star that has them, K.
const DAILY_UNDER: f64 = 3900.0;
/// How many flares a day of life double the light of the most active, by the star's warmth, K: straight lines in its logarithm.
const DOUBLINGS: [(f64, f64); 5] = [(2900.0, 0.45), (3100.0, 0.065), (3200.0, 0.030), (3400.0, 0.028), (3850.0, 0.0055)];
/// How many more there are the smaller they are: as what they add to this power, under 1.
const STEEP: f64 = 1.2;
/// The least and the most of them that are drawn, by what they add: under the first none is seen; over the last they are the storms' own.
const SMALL: [f64; 2] = [0.02, 3.0];
/// The quietest star's share of the most active's flares.
const QUIETEST: f64 = 0.004;
/// A slot, which has one of them at the most: 5 minutes of life, ms.
const SLOT: f64 = 5.0 * MINUTE * LIFE;
/// How long one stays over half its height, minutes of life: at the most, before its own draw, which is between these two.
const LONGEST: f64 = 15.0;
const LONGER: [f64; 2] = [0.6, 1.6];
/// How many slots back one that still burns may have begun: it rises for once that time, and is over 12 of them after its height.
const LOOKED_BACK: i64 = (13.0 * LONGEST * LONGER[1] / 5.0) as i64 + 1;
/// How warm their patches, K.
const SMALL_BURN: [f64; 2] = [9000.0, 10_000.0];
/// The numbers of the small ones: a stream of their own.
const DAILY: u32 = 2032;

/// How many a day of life add over once a star's own light, were there no end to how great they are: by its warmth, and by how often it storms.
fn doublings(star: &Star) -> f64 {
    let last = DOUBLINGS.len() - 1;
    let k = DOUBLINGS.iter().position(|(t, _)| star.temperature < *t).unwrap_or(last).clamp(1, last);
    let ((from, a), (to, b)) = (DOUBLINGS[k - 1], DOUBLINGS[k]);
    let most = exp(mix(log(a), log(b), clamp((star.temperature - from) / (to - from), 0.0, 1.0)));
    // (Old quiet stars flare hundreds of times less.)
    let active = 5.4 + 5.5 * clamp((star.temperature - 3100.0) / 750.0, 0.0, 1.0);
    most * clamp(pow(star.activity / active, 5.0), QUIETEST, 1.0)
}
/// How long one that adds so much stays over half its height on a star of so much light, in Suns, ms: before its own draw.
fn small_lasts(adds: f64, luminosity: f64) -> f64 {
    LONGEST.min(55.0 * cbrt(adds * luminosity)) * MINUTE * LIFE
}

impl SmallFlare {
    /// How much light it adds at `now`, ms, the star's own = 1.
    pub fn light(&self, now: f64) -> f64 {
        self.adds * burst((now - self.flash) / self.lasts)
    }
}
impl SmallFlares {
    /// None on a star that is no red dwarf.
    pub fn of(star: &Star, seed: u32) -> Option<SmallFlares> {
        if star.kind != StellarKind::Main || star.temperature > DAILY_UNDER {
            return None;
        }
        let a_day = doublings(star) * (pow(SMALL[0], -STEEP) - pow(SMALL[1], -STEEP));
        // (Mixed twice, or the stars of one system, and of worlds whose seeds are neighbours, would have each other's.)
        let own = Stream::new(Stream::new(seed, DAILY).whole() ^ by_id(star), DAILY).whole();
        Some(SmallFlares {
            own,
            // (Two in one slot are never drawn, one in six has one at the most: as likely as the law has them come, so none is lost.)
            chance: (a_day * SLOT / (24.0 * HOUR * LIFE)).min(1.0),
            luminosity: star.luminosity,
            surface: surface(star.temperature),
            burning: SMALL_BURN.map(|k| (glow_color(k), surface(k))),
            slot: None,
            // (Room for one a slot: nothing is asked of the memory later.)
            alive: Vec::with_capacity(LOOKED_BACK as usize + 1),
        })
    }
    /// What a moment's may begin in.
    pub fn slot(now: f64) -> i64 {
        (now / SLOT).floor() as i64
    }
    /// How bright a patch burns, the Sun's surface = 1. (Between its two ends by a straight line, as its colour: half a hundredth off at the most.)
    fn burns(&self, warm: f64) -> f64 {
        mix(self.burning[0].1, self.burning[1].1, warm)
    }
    /// The one that begins in a slot.
    #[inline]
    pub fn of_slot(&self, slot: i64) -> Option<SmallFlare> {
        let mut random = Stream::new(self.own ^ (slot as u32).wrapping_mul(40503), DAILY);
        (random.share() < self.chance).then(|| self.drawn(slot, random))
    }
    /// What it is, once its slot has one. (Apart: nearly every slot has none, and is told so in a few sums.)
    #[inline(never)]
    fn drawn(&self, slot: i64, mut random: Stream) -> SmallFlare {
        let [least, most] = SMALL.map(|a| pow(a, -STEEP));
        let adds = pow(least - random.share() * (least - most), -1.0 / STEEP);
        let lasts = small_lasts(adds, self.luminosity) * exp(random.between(log(LONGER[0]), log(LONGER[1])));
        let flash = (slot as f64 + random.share()) * SLOT + lasts;
        let warm = random.share();
        // (Anywhere on the disc, even over it, its patch whole within the edge.)
        let out = random.share().sqrt() * (1.0 - patch(adds, self.surface, self.burns(warm)));
        let (north, along) = sin_cos(random.share() * TURN);
        SmallFlare { flash, lasts, adds, at: [along * out, north * out], warm }
    }
    /// All of them that burn at `now`, ms, as one: their light together and its colour, the brightest one's place and width. The same whatever was asked
    /// before; those that burn are looked for again only as a slot ends.
    pub fn at(&mut self, now: f64) -> Option<Flare> {
        let slot = Self::slot(now);
        if self.slot != Some(slot) {
            self.alive.clear();
            let begins = slot as f64 * SLOT;
            for k in slot - LOOKED_BACK..=slot {
                if let Some(f) = self.of_slot(k).filter(|f| f.flash + 12.0 * f.lasts > begins) {
                    self.alive.push(f);
                }
            }
            self.slot = Some(slot);
        }
        let (mut light, mut warm, mut best) = (0.0, 0.0, None);
        for f in &self.alive {
            let adds = f.light(now);
            light += adds;
            warm += adds * f.warm;
            if adds > best.map_or(0.0, |b: (f64, &SmallFlare)| b.0) {
                best = Some((adds, f));
            }
        }
        let (adds, f) = best.filter(|_| light >= FAINTEST)?;
        let [cool, hot] = self.burning.map(|b| b.0);
        // (Each one's colour lies on one line between two as bright as 1: so does what they give together.)
        Some(Flare { at: f.at, wide: patch(adds, self.surface, self.burns(f.warm)), light, color: each(|c| mix(cool[c], hot[c], warm / light)) })
    }
}
/// A star's great flare and its small ones, as one: their light together, its colour theirs by how much each gives; the brighter one's place and width.
pub fn both(great: Option<Flare>, small: Option<Flare>) -> Option<Flare> {
    let (Some(a), Some(b)) = (great, small) else { return great.or(small) };
    let light = a.light + b.light;
    let brighter = if a.light >= b.light { a } else { b };
    Some(Flare { light, color: each(|c| (a.color[c] * a.light + b.color[c] * b.light) / light), ..brighter })
}
/// A flare made to order, for an order in a driven copy and for pictures: one that adds so much at its height, the star's own light = 1, so many minutes of
/// life after it (under 0, before it), in the middle of the disc's right half. It lasts as a small one does up to 3, as a storm's over it. None before it
/// begins, once it is over, and on a star that gives no light. (A face does not tell the star's whole light: a dwarf's as warm is taken.)
pub fn flare_of(face: &Face, adds: f64, minutes: f64) -> Option<Flare> {
    if !(face.surface > 0.0 && face.seen > 0.0) {
        return None;
    }
    // (`eye_share` read backwards.)
    let star = SUN_K * pow(face.surface / face.seen, 0.25);
    let (lasts, kelvin) = if adds <= SMALL[1] {
        (small_lasts(adds.max(0.0), main_sequence(star).luminosity), mix(SMALL_BURN[0], SMALL_BURN[1], 0.5))
    } else {
        // (`of_strength` read backwards.)
        let strength = clamp(1.0 + log10(adds / most_of(star)) * (1.0 - LEAST) / LESSER, LEAST, 1.0);
        (lasts(strength), burns_at(strength))
    };
    let light = adds * burst(minutes * MINUTE * LIFE / lasts);
    (light >= FAINTEST).then(|| Flare { at: ORDERED_AT, wide: patch(light, face.surface, surface(kelvin)), light, color: glow_color(kelvin) })
}
/// A star's light with its flare's in it: its colour, as bright as 1; how many times brighter it is.
pub fn with_flare(face: &Face, flare: Option<&Flare>) -> (V3, f64) {
    let Some(f) = flare else { return (face.color, 1.0) };
    let all = 1.0 + f.light;
    (each(|c| (face.color[c] + f.color[c] * f.light) / all), all)
}
