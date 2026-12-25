use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{acos, asin, atan2, cos, pow, precise, round, sin};
use serde::{Deserialize, Serialize};

use crate::calendar::{Year, year_of};
use crate::color::{Hex, Rgb, rgb, to_hsl};
use crate::geology::moon_days;
use crate::moons::{HILL_SHARE, round_days, round_km};
use crate::system::giant_year;
use crate::environment::{Body, Day, Environment, GiantChoice, Made, OrNone, body_at, day_phase, days_at, west_is_right};
use crate::{log_at, whole};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GiantKind {
    Jovian,
    Saturnian,
    Ice,
    Neptunian,
}
pub const GIANT_KINDS: [GiantKind; 4] = [GiantKind::Jovian, GiantKind::Saturnian, GiantKind::Ice, GiantKind::Neptunian];

/// Its clouds' bands, its storm's (none: it has none of its own).
pub struct GiantColors {
    pub bands: &'static [Hex],
    pub spot: Option<Hex>,
}
pub const fn giant_colors(kind: GiantKind) -> GiantColors {
    const JOVIAN: [Hex; 7] = [Hex(0xe8d8bc), Hex(0xc99a6b), Hex(0xf1e6d0), Hex(0xb5764a), Hex(0xe3c9a0), Hex(0xa86a45), Hex(0xd8b88e)];
    const SATURNIAN: [Hex; 6] = [Hex(0xeadcb2), Hex(0xd9c48f), Hex(0xf0e4c0), Hex(0xcdb27a), Hex(0xe6d3a3), Hex(0xc9a96c)];
    const ICE: [Hex; 4] = [Hex(0xbfe6ea), Hex(0xb2dfe5), Hex(0xc9ecef), Hex(0xa9d8df)];
    const NEPTUNIAN: [Hex; 5] = [Hex(0x4a78d8), Hex(0x3a63c2), Hex(0x5b8ae6), Hex(0x2f54ad), Hex(0x4f80dc)];
    match kind {
        GiantKind::Jovian => GiantColors { bands: &JOVIAN, spot: Some(Hex(0xc0583a)) },
        GiantKind::Saturnian => GiantColors { bands: &SATURNIAN, spot: None },
        GiantKind::Ice => GiantColors { bands: &ICE, spot: None },
        GiantKind::Neptunian => GiantColors { bands: &NEPTUNIAN, spot: Some(Hex(0x1f3a80)) },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RingMaterial {
    Icy,
    Rocky,
    Metallic,
}
/// In sunlight, and its glint's (none: it has none).
pub const fn ring_colors(material: RingMaterial) -> (Hex, Option<Hex>) {
    match material {
        RingMaterial::Icy => (Hex(0xe4dccb), None),
        RingMaterial::Rocky => (Hex(0x8a7564), None),
        RingMaterial::Metallic => (Hex(0x9d978c), Some(Hex(0xf2ead8))),
    }
}

/// How often a planet is a giant's moon.
pub const GIANT_ODDS: f64 = 0.2;

/// How near its giant a moon goes round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GiantOrbit {
    #[serde(rename = "far")]
    Far,
    #[serde(rename = "close")]
    Close,
    #[serde(rename = "very close")]
    VeryClose,
}
/// Its radius in the sky as today's game has it, px of a full-size screen: a hand's size tells how near it is.
const fn orbit_sizes(orbit: GiantOrbit) -> (f64, f64) {
    match orbit {
        GiantOrbit::Far => (45.0, 120.0),
        GiantOrbit::Close => (120.0, 280.0),
        GiantOrbit::VeryClose => (280.0, 620.0),
    }
}
pub fn orbit_of_size(size: f64) -> GiantOrbit {
    if size >= 280.0 {
        GiantOrbit::VeryClose
    } else if size >= 120.0 {
        GiantOrbit::Close
    } else {
        GiantOrbit::Far
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GasGiant {
    pub kind: GiantKind,
    pub orbit: GiantOrbit,
    /// Its radius in the sky, px of a full-size screen: its real one, by how far its moon goes round it (`real_size`).
    pub size: f64,
    /// Where it hangs: degrees, and as a `Body`'s.
    pub altitude: f64,
    pub across: f64,
    /// Its bands' and its rings', on the screen, degrees.
    pub tilt: f64,
    pub bands: Vec<Band>,
    pub spot: Option<Spot>,
    /// None: its kind's.
    pub spot_color: Option<Hex>,
    pub rings: Option<Rings>,
    pub motion: GiantMotion,
}
/// From the top down, in its radius, -1 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Band {
    pub from: f64,
    pub color: Hex,
}
/// In its radius.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
/// One face of its moon always towards it: it sways so many degrees a day, `phase` of it at a day's start. Or it crosses the sky
/// at a declination (degrees), its moon once round it in so many days, `offset` of its path at the epoch.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum GiantMotion {
    Locked { sway: f64, phase: f64 },
    Free { orbit: f64, declination: f64, offset: f64 },
}
/// Where it is put, and no more.
pub const STILL: GiantMotion = GiantMotion::Locked { sway: 0.0, phase: 0.0 };

/// In the giant's radius; `open`: how round they look.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rings {
    pub inner: f64,
    pub outer: f64,
    pub open: f64,
    pub material: RingMaterial,
    pub ringlets: Vec<Ringlet>,
}
/// From and to: shares of the whole's width.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ringlet {
    pub from: f64,
    pub to: f64,
    pub opacity: f64,
    pub shade: f64,
}

/// How near its giant a seed's world goes round; none: it goes round none, as most.
pub fn rolled_orbit(seed: u32) -> Option<GiantOrbit> {
    let mut random = Stream::new(seed, 72);
    (random.share() < GIANT_ODDS).then(|| roll_giant(random, None).orbit)
}

/// How far a giant's moon goes round it, km, and in how many days: as many as its seed says (`moon_days`), no more than its giant can hold it for so near its star, whose
/// round takes it `year` days; never within `NEAREST`. By Kepler's third law.
pub fn moon_round(giant: &GasGiant, seed: u32, year: f64) -> (f64, f64) {
    // (Its hold over so much of its Hill radius is so much of its year, whatever its mass: the two laws are one.)
    let held = year * (pow(HILL_SHARE, 3.0) / 3.0).sqrt();
    let (mass, radius) = bulk(giant.kind, &mut Stream::new(seed, 75));
    // (Both as `giant_atmosphere` tells them.)
    let (mass, radius) = (round3(mass) * JUPITER_EARTHS, round(round3(radius) * JUPITER_KM));
    let km = round_km(moon_days(seed, giant.orbit).min(0.98 * held), mass).max(NEAREST * radius);
    (km, round_days(km, mass))
}
/// As wide in its moon's sky as it is from there (the owner, 2026-12-25: "the planets drawn in the sky should be their real size based on orbits"): its radius over how far
/// its moon goes round it. One a hand gave a size: that, no nearer than `NEAREST`. (Rolled before, up to 80 degrees from its middle to its edge, and its moon
/// put where that is so: inside it, one time in sixty.)
fn real_size(mut giant: GasGiant, env: &Environment, seed: u32, by_hand: Option<f64>) -> GasGiant {
    let radius = round(round3(bulk(giant.kind, &mut Stream::new(seed, 75)).1) * JUPITER_KM);
    let real = || SKY_PX_PER_RADIAN * asin(radius / moon_round(&giant, seed, giant_year(env, seed)).0);
    giant.size = by_hand.map_or_else(real, |size| size.min(SKY_PX_PER_RADIAN * asin(1.0 / NEAREST)));
    giant
}

/// Where a seed's is hung, by how near it is.
fn hung(orbit: GiantOrbit) -> (f64, f64) {
    match orbit {
        GiantOrbit::VeryClose => (4.0, 22.0),
        GiantOrbit::Close => (10.0, 30.0),
        GiantOrbit::Far => (16.0, 38.0),
    }
}
fn roll_spot(random: &mut Stream) -> Spot {
    Spot { x: (random.share() - 0.5) * 0.8, y: 0.2 + random.share() * 0.3, w: 0.16 + random.share() * 0.12, h: 0.08 + random.share() * 0.05 }
}

/// After its first draw: whether there is one.
fn roll_giant(mut stream: Stream, forced: Option<&GiantChoice>) -> GasGiant {
    let random = &mut stream;
    let rolled = GIANT_KINDS[whole(random, 4.0) as usize];
    let kind = forced.and_then(|f| f.kind).unwrap_or(rolled);
    let colors = giant_colors(kind);
    let count: u32 = match kind {
        GiantKind::Ice => 4,
        GiantKind::Neptunian => 7,
        _ => 11,
    };
    let mut bands = Vec::with_capacity(count as usize);
    let mut at = -1.0;
    while bands.len() < count as usize && at < 1.0 {
        bands.push(Band { from: at, color: colors.bands[whole(random, colors.bands.len() as f64) as usize] });
        at += (2.0 / f64::from(count)) * (0.5 + random.share());
    }
    let ringed = kind == GiantKind::Saturnian || (kind == GiantKind::Ice && random.share() < 0.6);
    let roll = random.share();
    let rolled = if roll < 0.5 {
        GiantOrbit::Far
    } else if roll < 0.8 {
        GiantOrbit::Close
    } else {
        GiantOrbit::VeryClose
    };
    let by_hand = forced.and_then(|f| f.size);
    let orbit = by_hand.map_or(rolled, orbit_of_size);
    let (lo, hi) = orbit_sizes(orbit);
    // (Drawn as today's, for the draws after it: `real_size` tells the real one.)
    let size = random.between(lo, hi);
    let (low, span) = hung(orbit);
    let altitude = low + random.share() * span;
    let across = (random.share() * 2.0 - 1.0) * 0.75;
    let tilt = (random.share() * 2.0 - 1.0) * if kind == GiantKind::Ice { 60.0 } else { 22.0 };
    let spot = colors.spot.is_some().then(|| roll_spot(random));
    let open = ringed.then(|| {
        if kind == GiantKind::Saturnian {
            random.share();
            0.18 + random.share() * 0.22
        } else {
            0.12 + random.share() * 0.3
        }
    });
    let motion = giant_motion(orbit, random);
    let rings = ring_system(kind, open, random);
    GasGiant { kind, orbit, size: by_hand.unwrap_or(size), altitude, across, tilt, bands, spot, spot_color: None, rings, motion }
}

/// What a hand chose over what the seed rolled.
fn chosen_parts(mut g: GasGiant, choice: &GiantChoice, seed: u32) -> GasGiant {
    g.tilt = choice.tilt.unwrap_or(g.tilt);
    if let Some(to) = choice.color {
        g.bands.iter_mut().for_each(|b| b.color = tinted(b.color, to));
    }
    match choice.storm {
        Some(false) => g.spot = None,
        Some(true) if g.spot.is_none() => g.spot = Some(roll_spot(&mut Stream::new(seed, 74))),
        _ => {}
    }
    if g.spot.is_some() && giant_colors(g.kind).spot.is_none() {
        let c = g.bands.get(g.bands.len() / 2).map_or(Hex(0x888888), |b| b.color).rgb();
        g.spot_color = Some(Hex::of(rgb(c.r * 0.65, c.g * 0.65, c.b * 0.65)));
    }
    match &choice.rings {
        Some(OrNone::No(_)) => g.rings = None,
        Some(OrNone::So(r)) => {
            let base = g.rings.take().or_else(|| ring_system(g.kind, Some(r.open.unwrap_or(0.25)), &mut Stream::new(seed, 73)));
            g.rings = base.map(|base| Rings {
                material: r.material.unwrap_or(base.material),
                open: r.open.unwrap_or(base.open),
                outer: r.width.map_or(base.outer, |w| round3(base.inner + w)),
                ..base
            });
        }
        None => {}
    }
    g
}

/// A band in another's hue and strength, as light as it was.
fn tinted(band: Hex, to: Hex) -> Hex {
    let l = to_hsl(band.rgb()).l;
    let (h, s) = (to_hsl(to.rgb()).h, to_hsl(to.rgb()).s);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Hex::of(rgb((r + m) * 255.0, (g + m) * 255.0, (b + m) * 255.0))
}

/// The one its sky shows: a hand's, or none, else its seed's.
pub fn planet_giant(seed: u32, env: &Environment) -> Option<GasGiant> {
    match env {
        e if e.world == Some(Made::Earth) => None,
        Environment { world: Some(Made::Chosen), giant: Some(choice), .. } => match choice {
            OrNone::No(_) => None,
            OrNone::So(choice) => {
                let mut random = Stream::new(seed, 72);
                random.share();
                let giant = chosen_parts(roll_giant(random, Some(choice)), choice, seed);
                Some(real_size(giant, env, seed, choice.size))
            }
        },
        _ => {
            let mut random = Stream::new(seed, 72);
            (random.share() < GIANT_ODDS).then(|| real_size(roll_giant(random, None), env, seed, None))
        }
    }
}

/// `open`: how round those rolled before look; none: none were, and at most faint ones are.
pub fn ring_system(kind: GiantKind, open: Option<f64>, random: &mut Stream) -> Option<Rings> {
    use RingMaterial::*;
    let faint = open.is_none();
    let broad = kind == GiantKind::Saturnian;
    let roll = random.share();
    if faint && (broad || kind == GiantKind::Ice || roll >= 0.35) {
        return None;
    }
    let odds: &[(RingMaterial, f64)] = if faint {
        &[(Rocky, 0.85), (Icy, 0.15)]
    } else if broad {
        &[(Icy, 0.7), (Rocky, 0.15), (Metallic, 0.15)]
    } else {
        &[(Icy, 0.4), (Rocky, 0.45), (Metallic, 0.15)]
    };
    let mut r = random.share();
    let picked = odds.iter().find(|(_, w)| {
        r -= w;
        r < 0.0
    });
    let material = picked.unwrap_or(&odds[0]).0;
    let inner = if broad { 1.15 + random.share() * 0.35 } else { 1.3 + random.share() * 0.8 };
    let (least, more) = if broad {
        (0.4, 1.0)
    } else if faint {
        (0.1, 0.4)
    } else {
        (0.08, 0.45)
    };
    let outer = inner + (least + random.share() * more);
    let count = if broad {
        3 + whole(random, 6.0)
    } else if faint {
        1 + whole(random, 2.0)
    } else {
        1 + whole(random, 4.0)
    };
    let mut parts = Vec::with_capacity(count as usize);
    for i in 0..count {
        let wide = random.share() < 0.25;
        let ring = 0.3 + random.share();
        let gap = if i == count - 1 {
            0.0
        } else if wide {
            0.4 + random.share() * 0.5
        } else if broad {
            random.share() * 0.12
        } else {
            0.3 + random.share() * 1.2
        };
        parts.push((ring, gap));
    }
    let total = parts.iter().fold(0.0, |sum, (ring, gap)| sum + ring + gap);
    let mut at = 0.0;
    let ringlets = parts.into_iter().map(|(ring, gap)| {
        let from = at / total;
        at += ring;
        let to = at / total;
        at += gap;
        let opacity = if faint {
            0.08 + random.share() * 0.14
        } else if material == Rocky {
            0.3 + random.share() * 0.4
        } else {
            0.45 + random.share() * 0.5
        };
        Ringlet { from: round3(from), to: round3(to), opacity: round3(opacity), shade: round3(0.8 + random.share() * 0.35) }
    });
    let ringlets = ringlets.collect();
    Some(Rings { inner: round3(inner), outer: round3(outer), open: open.unwrap_or_else(|| round3(0.1 + random.share() * 0.3)), material, ringlets })
}

fn round3(n: f64) -> f64 {
    round(n * 1000.0) / 1000.0
}

fn giant_motion(orbit: GiantOrbit, random: &mut Stream) -> GiantMotion {
    let odds = match orbit {
        GiantOrbit::VeryClose => 0.0,
        GiantOrbit::Close => 0.15,
        GiantOrbit::Far => 0.5,
    };
    let free = random.share() < odds;
    let sway = 2.0 * (0.01 + random.share() * 0.04) * (180.0 / PI);
    let phase = random.share();
    if !free {
        return GiantMotion::Locked { sway: round(sway * 100.0) / 100.0, phase: round(phase * 1000.0) / 1000.0 };
    }
    let orbit = round((4.0 + random.share() * 16.0) * 10.0) / 10.0;
    let declination = round((random.share() * 50.0 - 25.0) * 10.0) / 10.0;
    GiantMotion::Free { orbit, declination, offset: round(random.share() * 1000.0) / 1000.0 }
}

/// Where it stands at `now`, ms.
pub fn giant_now(giant: &GasGiant, day: &Day, now: f64) -> Body {
    match giant.motion {
        GiantMotion::Free { orbit, declination, offset } => body_at(free_hour(orbit, offset, day, now), declination, day.latitude),
        GiantMotion::Locked { sway, phase } => {
            let (mut altitude, mut across) = (giant.altitude, giant.across);
            if sway != 0.0 {
                let a = 2.0 * PI * (days_at(day, now) + phase);
                let aside = cos((giant.altitude * PI) / 180.0);
                altitude = giant.altitude + 0.35 * sway * cos(a);
                across = giant.across + ((sway * PI) / 180.0) * aside * sin(a);
            }
            let up = sin(altitude * crate::RAD);
            Body { altitude, across, ahead: 0f64.max(1.0 - pow(across, 2.0) - pow(up, 2.0)).sqrt() }
        }
    }
}

/// The planet's days until it is at the same place in the sky again; none: it hangs there.
pub fn giant_cycle(giant: &GasGiant) -> Option<f64> {
    match giant.motion {
        GiantMotion::Free { orbit, .. } => Some(1.0 / (1.0 - 1.0 / orbit)),
        GiantMotion::Locked { .. } => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GiantClouds {
    Ammonia,
    Water,
    /// None: its air's own blue.
    Clear,
}
impl GiantClouds {
    const fn albedo(self) -> f64 {
        match self {
            GiantClouds::Ammonia => 0.34,
            GiantClouds::Water => 0.75,
            GiantClouds::Clear => 0.12,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GiantAtmosphere {
    /// Jupiter's = 1.
    pub mass: f64,
    pub radius: f64,
    /// At its clouds' tops, m/s².
    pub gravity: f64,
    /// K.
    pub temperature: f64,
    pub clouds: GiantClouds,
    /// g/mol.
    pub molar: f64,
    /// km, and over its radius.
    pub scale_height: f64,
    pub height: f64,
    /// A share of its air.
    pub methane: f64,
    pub haze: GiantHaze,
    pub layer: Option<HazeLayer>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct GiantHaze {
    /// As light goes through.
    pub depth: f64,
    pub color: Rgb,
    /// Its grains: 0 coarse, 1 fine.
    pub fine: f64,
}
/// Over the rest: how high and how thick, in its scale heights, how dense against it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct HazeLayer {
    pub at: f64,
    pub width: f64,
    pub depth: f64,
}

/// Its mass from and to, the mass its warmth is told at, its methane, g/mol, its own warmth (K).
const fn kind_air(kind: GiantKind) -> ((f64, f64), f64, f64, f64, f64) {
    match kind {
        GiantKind::Jovian => ((0.4, 3.0), 1.0, 0.0021, 2.3, 99.0),
        GiantKind::Saturnian => ((0.15, 0.6), 0.3, 0.0045, 2.25, 77.0),
        GiantKind::Ice => ((0.035, 0.07), 0.046, 0.023, 2.64, 32.0),
        GiantKind::Neptunian => ((0.04, 0.09), 0.054, 0.019, 2.6, 53.0),
    }
}
/// km; m/s².
const JUPITER_KM: f64 = 71_492.0;
const JUPITER_G: f64 = 24.79;
/// Its mass, Earths; how near a giant a moon may be put by hand, its radii: outside the tides that would tear it apart, and any ring.
const JUPITER_EARTHS: f64 = 317.8;
const NEAREST: f64 = 3.0;
const R_GAS: f64 = 8.314;
/// What ultraviolet makes of methane.
const THOLIN: Rgb = rgb(222.0, 160.0, 96.0);

fn giant_radius(kind: GiantKind, mass: f64) -> f64 {
    match kind {
        GiantKind::Jovian => pow(mass, -0.04),
        GiantKind::Saturnian => 0.843 * pow(mass / 0.299, 0.17),
        _ => 0.35 * pow(mass / 0.05, 0.1),
    }
}

/// Its mass and its radius, Jupiter's = 1: the first draw of its stream (75).
fn bulk(kind: GiantKind, random: &mut Stream) -> (f64, f64) {
    let (lo, hi) = kind_air(kind).0;
    let mass = log_at(random.share(), lo, hi);
    (mass, giant_radius(kind, mass))
}

/// `temperature`: its sun's, K; `starlight`: what it gets, Earth's = 1.
pub fn giant_atmosphere(giant: &GasGiant, seed: u32, temperature: f64, starlight: f64) -> GiantAtmosphere {
    let sun = temperature;
    let mut random = Stream::new(seed, 75);
    let (_, told_at, methane, molar, heat) = kind_air(giant.kind);
    let (mass, radius) = bulk(giant.kind, &mut random);
    let metal = random.share();
    let heat = heat * pow(mass / told_at, 0.3) * (0.8 + 0.4 * random.share());
    let haze_roll = random.share();
    let fine = 0.25 + 0.5 * random.share();
    let [layer_roll, layer_at, layer_width, layer_depth] = std::array::from_fn(|_| random.share());
    let gravity = (JUPITER_G * mass) / (radius * radius);
    let light = 0f64.max(starlight);
    let lit = |albedo: f64| 278.3 * pow(light, 0.25) * pow(1.0 - albedo, 0.25);
    let irradiated = lit(GiantClouds::Ammonia.albedo());
    let clouds = if irradiated < 170.0 {
        GiantClouds::Ammonia
    } else if irradiated < 330.0 {
        GiantClouds::Water
    } else {
        GiantClouds::Clear
    };
    let temperature = pow(pow(lit(clouds.albedo()), 4.0) + pow(heat, 4.0), 0.25);
    let molar = molar + (metal - 0.5) * 0.1;
    let scale_height = (R_GAS * 0.9 * temperature) / ((molar / 1000.0) * gravity) / 1000.0;
    let methane = methane * (0.6 + 0.9 * metal);
    let uv = light * 8f64.min(0.08f64.max(pow(sun / 5778.0, 4.0)));
    let made = 0.28 * pow(uv, 0.35) * pow(methane / 0.0021, 0.15) * (0.6 + 0.8 * haze_roll) * if clouds == GiantClouds::Clear { 0.3 } else { 1.0 };
    let depth = 0.9f64.min(made);
    let brown = 1f64.min(depth / 0.6);
    let browned = |c: f64| round(255.0 + (c - 255.0) * brown);
    let layer = (layer_roll < 0.2 + 0.3 * 1f64.min(uv / 2.0)).then(|| HazeLayer {
        at: round3(3.2 + 1.2 * layer_at),
        width: round3(0.35 + 0.3 * layer_width),
        depth: round3(0.15 + 0.25 * layer_depth),
    });
    GiantAtmosphere {
        mass: round3(mass),
        radius: round3(radius),
        gravity: round(gravity * 100.0) / 100.0,
        temperature: round(temperature),
        clouds,
        molar: round3(molar),
        scale_height: round(scale_height * 10.0) / 10.0,
        height: precise(scale_height / (radius * JUPITER_KM), 3),
        methane: precise(methane, 3),
        haze: GiantHaze { depth: round3(depth), color: rgb(browned(THOLIN.r), browned(THOLIN.g), browned(THOLIN.b)), fine: round3(fine) },
        layer,
    }
}

/// Its bands' mean: the light it casts.
pub fn giant_color(giant: &GasGiant) -> Rgb {
    let (mut sum, mut total) = (rgb(0.0, 0.0, 0.0), 0.0);
    for (i, band) in giant.bands.iter().enumerate() {
        let to = 1f64.min(giant.bands.get(i + 1).map_or(1.0, |b| b.from));
        let w = 0f64.max(to - band.from);
        let c = band.color.rgb();
        sum = rgb(sum.r + c.r * w, sum.g + c.g * w, sum.b + c.b * w);
        total += w;
    }
    if total > 0.0 { rgb(sum.r / total, sum.g / total, sum.b / total) } else { rgb(200.0, 200.0, 200.0) }
}

/// To the view's right, up, ahead.
type Seen = [f64; 3];

/// From an hour angle (radians) and a declination (degrees).
fn direction(hour: f64, declination: f64, latitude: f64) -> Seen {
    let (decl, lat) = ((declination * PI) / 180.0, (latitude * PI) / 180.0);
    let up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(hour);
    let north = cos(lat) * sin(decl) - sin(lat) * cos(decl) * cos(hour);
    [cos(decl) * sin(hour) * west_is_right(latitude), up, if lat >= 0.0 { -north } else { north }]
}
fn sun_vector(day: &Day, year: &Year, now: f64) -> Seen {
    direction((day_phase(day, now) - 0.5) * 2.0 * PI, year.declination(now), day.latitude)
}
/// A free giant's, radians.
fn free_hour(orbit: f64, offset: f64, day: &Day, now: f64) -> f64 {
    let turns = days_at(day, now) * (1.0 - 1.0 / orbit) + offset;
    (turns - turns.floor()) * 2.0 * PI - PI
}
/// Where one that hangs there is drawn: no farther to the right than its height leaves room for.
fn hung_vector(at: &Body) -> Seen {
    let alt = (at.altitude * PI) / 180.0;
    let up = sin(alt);
    let right = (-cos(alt)).max(cos(alt).min(at.across));
    [right, up, 0f64.max(1.0 - right * right - up * up).sqrt()]
}
fn giant_vector(giant: &GasGiant, at: &Body, day: &Day, now: f64) -> Seen {
    match giant.motion {
        GiantMotion::Free { orbit, declination, offset } => direction(free_hour(orbit, offset, day, now), declination, day.latitude),
        GiantMotion::Locked { .. } => hung_vector(at),
    }
}

/// Its hour angle (radians) and its declination (degrees) in the gate's sky; `at`: where it stands at `now` (`giant_now`).
pub fn giant_place(giant: &GasGiant, at: &Body, day: &Day, now: f64) -> (f64, f64) {
    if let GiantMotion::Free { orbit, declination, offset } = giant.motion {
        return (free_hour(orbit, offset, day, now), declination);
    }
    let [right, up, ahead] = hung_vector(at);
    let lat = (day.latitude * PI) / 180.0;
    let west = right * west_is_right(day.latitude);
    let north = if lat >= 0.0 { -ahead } else { ahead };
    let hour = atan2(west, cos(lat) * up - sin(lat) * north);
    (hour, (asin((-1f64).max(1f64.min(sin(lat) * up + cos(lat) * north))) * 180.0) / PI)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct GiantPhase {
    /// The share of its disc.
    pub lit: f64,
    /// Its sun's way on the screen: radians, 0 to the right, y down.
    pub toward: f64,
}
pub fn giant_phase(giant: &GasGiant, at: &Body, env: &Environment, seed: u32, now: f64) -> GiantPhase {
    let s = sun_vector(&env.day, &year_of(env, seed), now);
    let g = giant_vector(giant, at, &env.day, now);
    let near = s[0] * g[0] + s[1] * g[1] + s[2] * g[2];
    GiantPhase { lit: (1.0 - near) / 2.0, toward: atan2(-(s[1] - g[1]), s[0] - g[0]) }
}

/// px a radian, at the middle of a full-size screen.
const SKY_PX_PER_RADIAN: f64 = 0.23 * 1920.0;

/// Radians.
pub fn giant_angular_radius(giant: &GasGiant) -> f64 {
    giant.size / SKY_PX_PER_RADIAN
}

/// The share of a disc that another hides, so far from its middle.
fn disc_covered(r: f64, by: f64, d: f64) -> f64 {
    if d >= r + by {
        return 0.0;
    }
    if d <= (by - r).abs() {
        return if by >= r { 1.0 } else { (by * by) / (r * r) };
    }
    let a = r * r * acos((d * d + r * r - by * by) / (2.0 * d * r));
    let b = by * by * acos((d * d + by * by - r * r) / (2.0 * d * by));
    let c = 0.5 * 0f64.max((-d + r + by) * (d + r - by) * (d - r + by) * (d + r + by)).sqrt();
    1f64.min((a + b - c) / (PI * r * r))
}

/// What hides the sun of a giant's moon, told once for many moments.
pub struct Eclipses {
    giant: GasGiant,
    year: Year,
    day: Day,
    /// Radians.
    sun: f64,
    by: f64,
}
impl Eclipses {
    /// None: it goes round no giant.
    pub fn of(env: &Environment, seed: u32) -> Option<Eclipses> {
        let giant = planet_giant(seed, env)?;
        let px = 90f64.min(5f64.max(16.0 * env.star.insolation.sqrt() * pow(5778.0 / env.star.temperature, 2.0)));
        Some(Eclipses { by: giant_angular_radius(&giant), giant, year: year_of(env, seed), day: env.day, sun: px / SKY_PX_PER_RADIAN })
    }
    /// The share of its sun that is hidden.
    pub fn at(&self, now: f64) -> f64 {
        let s = sun_vector(&self.day, &self.year, now);
        let g = giant_vector(&self.giant, &giant_now(&self.giant, &self.day, now), &self.day, now);
        let angle = acos((-1f64).max(1f64.min(s[0] * g[0] + s[1] * g[1] + s[2] * g[2])));
        disc_covered(self.sun, self.by, angle)
    }
}
pub fn giant_eclipse(env: &Environment, seed: u32, now: f64) -> f64 {
    Eclipses::of(env, seed).map_or(0.0, |e| e.at(now))
}
