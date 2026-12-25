//! What each body of the star system map looks like, as today's (lib/starMapLooks.ts; drawn by today's programs, `bodies.rs`): flat tones with
//! crisp edges, from what the body is and its seed. A star by its face, as the sky has it (`rules::face`; its colours are no longer today's); the gate's world by its land, seas, ice and clouds; the gas giant
//! it goes round with its sky's bands, storm and rings; a neighbour by its colour and its air; a moon by its ground; the Solar System's worlds as
//! they are known. One stand-in: the gate's world's land is the colours Play in 3D lays its land with (`rules::palette::land_cover`), where
//! today's takes the 2D game's palette.
use rules::bodies::{Role, SystemBodies, SystemBody};
use rules::color::{Hex, Rgb, rgb};
use rules::environment::Biome;
use rules::face::{HoleDisc, color_of, face_of};
use rules::giant::{GiantKind, giant_colors, ring_colors};
use rules::light::star_light::{SUN_SURFACE, eye_share, glow_color, surface};
use rules::light::{V3, lum, reflects, written};
use rules::moons::MoonSurface;
use rules::oval::Oval;
use rules::sky::BodyAir;
use rules::spots::spotted;
use rules::stars::{Star, StellarKind};

use super::painted::{C3, Random, on_screen};

fn c3(c: Rgb) -> C3 {
    [c.r / 255.0, c.g / 255.0, c.b / 255.0]
}
fn hex(n: u32) -> Rgb {
    Hex(n).rgb()
}
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    rgb(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t)
}
const WHITE: Rgb = rgb(255.0, 255.0, 255.0);
const BLACK: Rgb = rgb(0.0, 0.0, 0.0);
fn tone(c: Rgb, k: f64) -> Rgb {
    if k >= 0.0 { mix(c, WHITE, k) } else { mix(c, BLACK, -k) }
}
// ------------------------------------------------------------------------------------------ stars

/// A star's look: its face (`rules::face`, the one the sky reads) in the map's flat tones, as through a dark glass: its middle and its edge, the light
/// round it, how strong and how far (its radii past its edge); dark spots, pale cells, bands; a black hole's disc by heat, or none; its own number.
#[derive(Clone, Debug, PartialEq)]
pub struct StarLook {
    pub kind: StellarKind,
    pub core: C3,
    pub limb: C3,
    pub glow: C3,
    pub shine: f64,
    pub reach: f64,
    pub spots: f64,
    pub cells: f64,
    pub bands: f64,
    pub disc: Option<[C3; 3]>,
    pub oval: Option<Pressed>,
    pub seed: f64,
}
/// A fast hot star's oval: its waist's and its poles' colours beside its core's; its waist's radius, its own round one 1; how much wider than tall; how its warmth goes from
/// the one to the other (`Oval::power`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pressed {
    pub waist: C3,
    pub pole: C3,
    pub broad: f64,
    pub tall: f64,
    pub power: f64,
}
/// (Its waist's dark shown by less than its edge's is, a quarter of it: it is a white less blue, not a grey belt; but never brighter than its poles, whose blue is dimmer.)
fn pressed(own: f64, o: &Oval) -> Pressed {
    let core = on_screen(glow_color(own));
    let bright = |k: f64| lum(on_screen(glow_color(k)).map(reflects));
    let tone = |k: f64| {
        let dark = (surface(k) / surface(o.pole_k)).powf(0.5 * EDGED) * (bright(o.pole_k) / bright(k)).min(1.0);
        let light = on_screen(glow_color(k));
        [0, 1, 2].map(|c| written(reflects(light[c]) * dark) / core[c].max(1e-6))
    };
    Pressed { waist: tone(o.waist_k), pole: tone(o.pole_k), broad: o.waist, tall: o.waist / o.pole, power: o.power() }
}

/// Where on its disc a star's edge is read (the cosine µ of the angle its ground is seen at): some 3 % of its radius within it.
const RIM: f64 = 0.24;
/// The dimmest surface shown as bright as any star's, cd/m²: a lamp's that dazzles. Under it a star is an ember, a map's own: shown still, darker by
/// so much each time it gives ten times less, down to under a half.
const DAZZLES: f64 = 1e5;
const DIMS: (f64, f64) = (0.12, 0.45);
/// How much of its edge's darkening is shown (in tens to the power): all of it, a white star would be a grey ball, lit and not light.
const EDGED: f64 = 0.4;
/// The most cells across a face that are seen on it, and the faintest; how much stronger than their own they are drawn; how much cooler and darker
/// the star is between them, where its gas sinks: redder, never grey.
const CELLS: (f64, f64) = (20.0, 0.3);
const BETWEEN: (f64, f64, f64) = (1.4, 0.4, 0.2);

/// The colour of a star's own light, as a screen has it: of its marks, its name, what it lights.
pub fn light_of(star: &Star) -> C3 {
    on_screen(color_of(star))
}
/// The colour of all a system's stars' light together, as it is seen from too far to tell them apart: each by how bright it is to an eye; where none
/// gives any, its first one's.
pub fn light_of_all(stars: &[Star]) -> C3 {
    let all = stars.iter().fold([0.0; 3], |all: V3, s| {
        let (c, k) = (color_of(s), s.luminosity * eye_share(s.temperature));
        [all[0] + c[0] * k, all[1] + c[1] * k, all[2] + c[2] * k]
    });
    match stars.first() {
        Some(first) if all.iter().all(|v| *v <= 0.0) => light_of(first),
        _ => on_screen(all),
    }
}
fn ember(surface: f64) -> f64 {
    (1.0 + DIMS.0 * (surface * SUN_SURFACE / DAZZLES).max(1e-30).log10()).clamp(DIMS.1, 1.0)
}
/// A black hole's disc, by heat: blue-white within, white, then orange to its rim; cooler outwards as such a disc is (by its radius to the power -3/4), its
/// middle tone where the map's program lays it, a third of the way out; hardly darker as it is cooler (as it truly is, nothing but its middle would be seen).
fn disc_colours(d: &HoleDisc) -> [C3; 3] {
    let wide = (d.within / d.rim).max(1.0).powf(4.0 / 3.0);
    [d.within, d.within * (1.0 + 0.32 * (wide - 1.0)).powf(-0.75), d.rim].map(|t| {
        let shade = written((surface(t) / surface(d.within)).powf(0.05));
        on_screen(glow_color(t)).map(|v| v * shade)
    })
}

/// `oval`: its own, if it is one (`rules::oval::oval_of`).
pub fn star_look(star: &Star, oval: Option<Oval>, seed: u32, now: f64) -> StarLook {
    let face = face_of(star, seed, now);
    // (Its middle, and its edge as much darker and redder as its own light has it.)
    let shade = ember(face.surface);
    let cells = face.cells.filter(|c| c.across < CELLS.0 && c.bright > CELLS.1).map_or(0.0, |c| c.bright);
    let light = if cells > 0.0 { glow_color(star.temperature * (1.0 - BETWEEN.1 * cells)) } else { face.color };
    let shade = shade * (1.0 - BETWEEN.2 * cells);
    let core = on_screen(light).map(|v| v * shade);
    let edge = [0, 1, 2].map(|c| light[c] * RIM.powf(face.edge.powers[c]));
    let dark = edge.into_iter().fold(1e-9, f64::max) / light.into_iter().fold(1e-9, f64::max);
    let limb = on_screen(edge).map(|v| v * written(dark.powf(EDGED)) * shade);
    // (How far its light is drawn round it is the map's own: by its kind, and brighter for a hot one.)
    let (shine, reach) = match star.kind {
        StellarKind::BlackHole => (if face.disc.is_some() { 0.22 } else { 0.05 }, 5.0),
        StellarKind::NeutronStar | StellarKind::Pulsar | StellarKind::Magnetar => (0.62, 6.0),
        StellarKind::WhiteDwarf => (0.75, 4.5),
        StellarKind::BrownDwarf => (0.22, 1.6),
        StellarKind::Giant => (0.42, 1.15),
        StellarKind::Supergiant => (0.42, 1.0),
        StellarKind::WolfRayet => (0.75, 4.2),
        StellarKind::Main => (if star.temperature > 9000.0 { 0.66 } else { 0.52 }, if star.temperature < 3900.0 { 1.7 } else { 2.3 }),
    };
    let disc = face.disc.as_ref().map(disc_colours);
    // (A hole with none: the ring of what light passes it, the stars'.)
    let glow = if star.kind == StellarKind::BlackHole { disc.map_or([0.6, 0.68, 0.85], |d| d[1]) } else { on_screen(face.color).map(|v| v * ember(face.surface)) };
    StarLook {
        kind: star.kind,
        core,
        limb,
        glow,
        shine,
        reach,
        spots: face.spots.map_or(0.0, |s| spotted(&s)),
        cells: (BETWEEN.0 * cells).min(1.0),
        bands: face.bands,
        disc,
        oval: oval.map(|o| pressed(star.temperature, &o)),
        seed: face.own,
    }
}

// ------------------------------------------------------------------------------------------ worlds

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Ground,
    Bands,
    Haze,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Rings {
    pub inner: f64,
    pub outer: f64,
    pub colour: C3,
    /// From, to (shares of the whole's width), how opaque, its shade.
    pub ringlets: Vec<[f64; 4]>,
}
/// A world's look (today's `WorldLook`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldLook {
    pub mode: Mode,
    pub ground: C3,
    pub second: C3,
    pub patches: f64,
    pub grain: f64,
    pub sea: C3,
    pub seas: f64,
    pub cap: C3,
    pub caps: [f64; 2],
    pub cloud: C3,
    pub clouds: f64,
    pub craters: f64,
    pub air: C3,
    pub height: f64,
    pub lava: f64,
    /// From (the sine of the latitude), its colour.
    pub bands: Vec<(f64, C3)>,
    /// A giant's storm: the sine of its latitude, its half height and half width (radii); its colour.
    pub spot: Option<([f64; 3], C3)>,
    pub rings: Option<Rings>,
    pub seed: f64,
    /// Earth itself: its own land (draw's map `earth`), from the meridian its map body faces by, degrees east; None: another world.
    pub earth: Option<f64>,
}

fn air_of(a: BodyAir) -> (u32, f64) {
    match a {
        BodyAir::None => (0x000000, 0.0),
        BodyAir::Thin => (0xe0a47c, 0.022),
        BodyAir::Earthlike => (0x86b8ff, 0.045),
        BodyAir::Thick => (0xf4e6bc, 0.05),
        BodyAir::Hazy => (0xf0a85c, 0.075),
        BodyAir::Giant => (0xefdcb8, 0.02),
        BodyAir::IceGiant => (0xa4ecf4, 0.028),
    }
}

fn plain(mode: Mode, ground: C3, second: C3, air: BodyAir, seed: f64) -> WorldLook {
    let (a, height) = air_of(air);
    WorldLook {
        mode,
        ground,
        second,
        patches: 0.0,
        grain: 1.6,
        sea: c3(hex(0x1e4668)),
        seas: 0.0,
        cap: c3(hex(0xeef3f7)),
        caps: [1.0, 1.0],
        cloud: [0.97, 0.98, 1.0],
        clouds: 0.0,
        craters: 0.0,
        air: c3(hex(a)),
        height,
        lava: 0.0,
        bands: Vec::new(),
        spot: None,
        rings: None,
        seed,
        earth: None,
    }
}

/// A world's number, for its own patches (FNV over its id's UTF-16 units, as today's `seedOf`).
pub fn seed_of(id: &str) -> u32 {
    id.encode_utf16().fold(2_166_136_261u32, |h, c| (h ^ u32::from(c)).wrapping_mul(16_777_619)) % 997
}

fn rings_of(r: Option<&rules::giant::Rings>) -> Option<Rings> {
    let r = r?;
    // (Dust's faint rings a little denser than they are, to be seen at all.)
    let ringlets = r.ringlets.iter().take(8).map(|l| [l.from, l.to, if l.opacity > 0.02 { 0.28 + 0.72 * l.opacity } else { l.opacity }, l.shade]).collect();
    Some(Rings { inner: r.inner, outer: r.outer, colour: c3(ring_colors(r.material).0.rgb()), ringlets })
}

/// How much of each biome's world is sea (one with water).
fn seas_of(b: Biome) -> Option<f64> {
    Some(match b {
        Biome::Undersea => 0.93,
        Biome::Beach => 0.74,
        Biome::Jungle => 0.6,
        Biome::Swamp => 0.62,
        Biome::Forest => 0.58,
        Biome::Plains => 0.52,
        Biome::Taiga => 0.5,
        Biome::Heath => 0.6,
        Biome::Mediterranean => 0.56,
        Biome::Savanna => 0.42,
        Biome::Tundra => 0.45,
        Biome::Geothermal => 0.5,
        Biome::Lantern => 0.6,
        Biome::Frond => 0.55,
        Biome::Fungal => 0.5,
        Biome::Floaters => 0.5,
        Biome::Spires => 0.66,
        Biome::Crystal => 0.2,
        Biome::Volcanic => 0.22,
        Biome::Desert => 0.06,
        Biome::Saltflat => 0.1,
        Biome::Rocky => 0.04,
        Biome::Ice => 0.5,
        _ => return None,
    })
}

/// Where ice begins on a world with water (the sine of the latitude), by its mean warmth: 1, none; -1, all over (today's `iceFrom`).
pub fn ice_from(celsius: f64) -> f64 {
    if celsius > 27.0 {
        return 1.0;
    }
    let from = 0.82 + (celsius - 10.0) * 0.0115 - (-5.0 - celsius).max(0.0) * 0.02;
    if from < 0.42 { -1.0 } else { from.min(0.985) }
}

/// A world frozen over: ice of two tones, a little of its ground's colour in it, its seas under it, fewer clouds.
fn frozen_over(look: WorldLook, ground: Rgb) -> WorldLook {
    WorldLook { ground: c3(mix(hex(0xebf1f6), ground, 0.1)), second: c3(mix(hex(0xbdd0df), ground, 0.14)), patches: 0.36, seas: 0.0, caps: [1.0, 1.0], clouds: look.clouds * 0.5, ..look }
}

/// The gate's world's land and hills, as Play in 3D lays them (the stand-in for today's 2D palette's).
fn land_of(env: &rules::environment::Environment, seed: u32) -> (Rgb, Rgb) {
    let l = rules::palette::land_cover(env, seed);
    (mix(l.grass, l.soil, 0.25), mix(l.forest, l.rock, 0.5))
}

/// The gate's world: its land's own colours, its seas, its ice by its warmth, its clouds by its air (today's `gateLook`).
pub fn gate_look(env: &rules::environment::Environment, seed: u32, now: f64) -> WorldLook {
    let season = rules::calendar::with_season(env, seed, now);
    let (land, hills) = land_of(&season, seed);
    let air = &env.atmosphere;
    let warmth = rules::environment::surface_temperature(env);
    let gases = rules::environment::normalized_gases(air);
    let airless = air.pressure < 0.003;
    let wet = !airless && gases.h2o > 0.0006 && air.pressure > 0.1;
    let mut random = Random::new(seed, 910);
    let vary = 0.85 + 0.3 * random.next();
    let kind = if airless {
        BodyAir::None
    } else if air.haze > 0.45 {
        BodyAir::Hazy
    } else if air.pressure < 0.1 {
        BodyAir::Thin
    } else if air.pressure > 8.0 {
        BodyAir::Thick
    } else {
        BodyAir::Earthlike
    };
    let own = f64::from(seed_of(&format!("gate{seed}")));
    if kind == BodyAir::Hazy || (kind == BodyAir::Thick && air.clouds > 0.85) {
        let c = if kind == BodyAir::Hazy { hex(0xd89a54) } else { hex(0xeadcb6) };
        return plain(Mode::Haze, c3(c), c3(tone(c, -0.08)), kind, own);
    }
    // (Every land is brighter from above than underfoot; its hills its second tone.)
    let frost = ice_from(warmth);
    let dry = if !wet && !airless && warmth < -20.0 { 0.93 } else { 1.0 };
    let caps = if wet { [(frost + 0.03 * (random.next() - 0.5)).clamp(0.0, 1.0), 0.0] } else { [dry, (dry + 0.02f64).min(1.0)] };
    let caps = if wet { [caps[0], (frost - 0.04 * random.next()).clamp(0.0, 1.0)] } else { caps };
    let look = WorldLook {
        patches: 0.4,
        grain: 1.9,
        sea: c3(mix(hex(0x1f4f7c), land, 0.08)),
        seas: if wet { (seas_of(env.biome).unwrap_or(if warmth > -5.0 && warmth < 60.0 { 0.45 } else { 0.1 }) * vary).clamp(0.0, 0.95) } else { 0.0 },
        cap: c3(if wet { hex(0xeef4f8) } else { hex(0xf0e6de) }),
        caps,
        clouds: if airless || !wet { 0.0 } else { (air.clouds * 0.62).clamp(0.0, 0.6) },
        craters: if airless { 1.0 } else if air.pressure < 0.02 { 0.5 } else { 0.0 },
        lava: if env.biome == Biome::Volcanic { 0.12 } else { 0.0 },
        ..plain(Mode::Ground, c3(tone(land, 0.1)), c3(mix(tone(hills, -0.06), land, 0.15)), kind, own)
    };
    if wet && frost < 0.0 { frozen_over(look, land) } else { look }
}

/// A giant's bands from one colour: belts and zones of its own widths, an ice giant's faint (today's `bandsFrom`).
fn bands_from(colour: Rgb, ice: bool, random: &mut Random) -> Vec<(f64, C3)> {
    let count = if ice { 4 + (random.next() * 3.0) as usize } else { 8 + (random.next() * 5.0) as usize };
    let mut out = Vec::new();
    let warm = mix(colour, rgb(176.0, 108.0, 66.0), 0.35);
    let mut at = -1.0;
    let mut dark = random.next() < 0.5;
    for _ in 0..count {
        if at >= 1.0 {
            break;
        }
        let k = random.next();
        let c = if ice {
            tone(colour, if dark { -0.05 - 0.05 * k } else { 0.04 + 0.07 * k })
        } else if dark {
            mix(tone(colour, -0.08), warm, 0.35 + 0.5 * k)
        } else {
            tone(colour, 0.08 + 0.26 * k)
        };
        out.push((at, c3(c)));
        at += (2.0 / count as f64) * (0.45 + 1.1 * random.next());
        dark = if random.next() < 0.85 { !dark } else { dark };
    }
    out
}

/// A planet or a moon that is neither the gate's world nor a real one (today's `neighbourFace`).
fn neighbour_face(body: &SystemBody, seed: u32) -> Option<WorldLook> {
    let w = body.world()?;
    let own = seed_of(&body.id);
    let mut random = Random::new(seed, 920 + own);
    let base = |mode, ground, second| WorldLook { rings: rings_of(w.rings.as_ref()), ..plain(mode, ground, second, w.air, f64::from(own)) };
    if matches!(w.air, BodyAir::Giant | BodyAir::IceGiant) {
        let ice = w.air == BodyAir::IceGiant;
        let bands = bands_from(w.color, ice, &mut random);
        let storm = random.next() < if ice { 0.3 } else { 0.45 };
        let lat = if random.next() < 0.6 { -1.0 } else { 1.0 } * (0.2 + 0.3 * random.next());
        let spot = storm.then(|| ([lat, 0.05 + 0.05 * random.next(), 0.12 + 0.12 * random.next()], c3(if ice { tone(w.color, -0.3) } else { mix(w.color, rgb(186.0, 84.0, 54.0), 0.65) })));
        return Some(WorldLook { bands, spot, ..base(Mode::Bands, c3(w.color), c3(w.color)) });
    }
    if matches!(w.air, BodyAir::Thick | BodyAir::Hazy) {
        return Some(base(Mode::Haze, c3(w.color), c3(tone(w.color, -0.07))));
    }
    let hot = w.temperature > 900.0;
    let ground = if hot { mix(w.color, rgb(70.0, 54.0, 48.0), 0.6) } else { w.color };
    let moon = body.role == Role::Moon;
    let light = random.next() < 0.5;
    let cold = w.temperature < -30.0;
    let blue = w.air == BodyAir::Earthlike;
    let frost = ice_from(w.temperature);
    let surface = body.surface;
    let g = if blue { mix(hex(0xa08c6c), hex(0x7c8a5e), random.next()) } else { ground };
    let second = c3(tone(if blue { hex(0x8a7a62) } else { ground }, if light { 0.14 } else { -0.2 }));
    let patches = match surface {
        Some(MoonSurface::Sulphur) => 0.42,
        Some(MoonSurface::Ice) => 0.22 + 0.15 * random.next(),
        _ => 0.25 + 0.25 * random.next(),
    };
    let grain = if moon { 1.4 } else { 1.5 } + 0.9 * random.next();
    let seas = if blue { 0.3 + 0.45 * random.next() } else { 0.0 };
    let caps = if blue {
        [frost, frost - 0.02]
    } else if w.air == BodyAir::Thin && cold {
        let a = 0.9 + 0.05 * random.next();
        [a, 0.88 + 0.06 * random.next()]
    } else {
        [1.0, 1.0]
    };
    let clouds = if blue { 0.2 + 0.25 * random.next() } else { 0.0 };
    let look = WorldLook {
        patches,
        grain,
        sea: c3(hex(0x2a5c8c)),
        seas,
        cap: c3(if w.air == BodyAir::Thin { hex(0xf2e8e0) } else { hex(0xeef3f7) }),
        caps,
        clouds,
        craters: match (w.air, surface) {
            (BodyAir::None, Some(MoonSurface::Sulphur)) => 0.0,
            (BodyAir::None, Some(MoonSurface::Ice)) => 0.6,
            (BodyAir::None, _) => 1.0,
            (BodyAir::Thin, _) => 0.3,
            _ => 0.0,
        },
        lava: if hot {
            0.2
        } else if surface == Some(MoonSurface::Sulphur) {
            0.03
        } else {
            0.0
        },
        ..base(Mode::Ground, c3(g), second)
    };
    Some(if blue && frost < 0.0 { frozen_over(look, w.color) } else { look })
}

/// The gas giant the gate's world goes round, as its sky shows it: the same bands, storm and rings (today's `giantFace`).
fn giant_face(body: &SystemBody, g: &rules::giant::GasGiant) -> WorldLook {
    let ice = matches!(g.kind, GiantKind::Ice | GiantKind::Neptunian);
    let colour = body.world().map_or_else(|| rules::giant::giant_color(g), |w| w.color);
    // (Its bands run from its top down: a sine of latitude runs the other way.)
    let mut bands: Vec<(f64, C3)> = g.bands.iter().enumerate().map(|(i, b)| (-g.bands.get(i + 1).map_or(1.0, |n| n.from).min(1.0), c3(b.color.rgb()))).collect();
    bands.reverse();
    let spot = g.spot.map(|s| ([-s.y, s.h, s.w], c3(g.spot_color.or(giant_colors(g.kind).spot).unwrap_or(Hex(0xc0583a)).rgb())));
    let rings = rings_of(body.world().and_then(|w| w.rings.as_ref()).or(g.rings.as_ref()));
    WorldLook { bands, spot, rings, ..plain(Mode::Bands, c3(colour), c3(colour), if ice { BodyAir::IceGiant } else { BodyAir::Giant }, f64::from(seed_of(&body.id))) }
}

/// The Solar System's worlds: what each is known for (today's `REAL`): its colour, second tone, patches, grain, craters; a giant's bands.
fn real_face(body: &SystemBody, seed: u32) -> Option<WorldLook> {
    let base = neighbour_face(body, seed)?;
    let ground = |n: Option<u32>| n.map_or(base.ground, |n| c3(hex(n)));
    let with = |colour: Option<u32>, tone2: u32, patches: f64, grain: f64, craters: f64| WorldLook { ground: ground(colour), second: c3(hex(tone2)), patches, grain, craters, spot: None, bands: Vec::new(), ..base.clone() };
    let banded = |list: &[(f64, u32)], spot: Option<([f64; 3], u32)>| WorldLook { mode: Mode::Bands, bands: list.iter().map(|(f, c)| (*f, c3(hex(*c)))).collect(), spot: spot.map(|(s, c)| (s, c3(hex(c)))), ..base.clone() };
    Some(match body.id.as_str() {
        "mercury" => with(None, 0x7d736b, 0.35, 2.4, 1.0),
        "venus" => WorldLook { mode: Mode::Haze, second: c3(hex(0xd9c08c)), spot: None, bands: Vec::new(), ..base.clone() },
        // (Its own land, from its picture: no patches, no seas of its own look.)
        "earth" => WorldLook {
            earth: Some(rules::ephemeris::EARTH_GATE_LONGITUDE),
            sea: c3(hex(0x24609c)),
            seas: 0.0,
            caps: [0.965, 1.0],
            clouds: 0.24,
            seed: 77.0,
            ..with(Some(0x6f8a4c), 0xcdb079, 0.0, base.grain, base.craters)
        },
        "mars" => WorldLook { caps: [0.965, 0.975], ..with(None, 0x8a4a2c, 0.36, 1.7, 0.35) },
        "jupiter" => banded(
            &[(-1.0, 0xa08c7c), (-0.82, 0xc9b59c), (-0.62, 0xb39474), (-0.5, 0xecdfc6), (-0.33, 0xa9704c), (-0.13, 0xf1e7d2), (0.1, 0xb57c50), (0.29, 0xecdcbe), (0.44, 0xc39c74), (0.56, 0xdfceae), (0.74, 0xb8a288), (0.88, 0x97887c)],
            Some(([-0.37, 0.085, 0.2], 0xc25a3a)),
        ),
        "saturn" => banded(&[(-1.0, 0xb6a26c), (-0.8, 0xd3bd84), (-0.55, 0xe0cb94), (-0.3, 0xd2ba80), (-0.12, 0xefdfb0), (0.14, 0xdcc68e), (0.36, 0xe6d39e), (0.58, 0xcfb980), (0.8, 0xbba876), (0.93, 0xa39a7c)], None),
        "uranus" => banded(&[(-1.0, 0xa9d6dc), (-0.4, 0xb4dde2), (0.2, 0xbde3e7), (0.7, 0xd0eef0)], None),
        "neptune" => banded(&[(-1.0, 0x4a74c0), (-0.6, 0x5684d0), (-0.25, 0x6593dc), (0.15, 0x5885d2), (0.5, 0x6a98de), (0.8, 0x4f7ac6)], Some(([-0.34, 0.06, 0.16], 0x35589c))),
        "pluto" => with(None, 0xefe2cc, 0.3, 1.1, 0.3),
        "moon" => WorldLook { seed: 412.0, ..with(None, 0x6f6c69, 0.3, 1.5, 1.0) },
        "io" => WorldLook { lava: 0.02, ..with(None, 0xc98a3c, 0.4, 2.4, 0.0) },
        "europa" => with(None, 0xb4936e, 0.2, 2.6, 0.0),
        "ganymede" => with(None, 0x786c60, 0.42, 1.8, 0.6),
        "callisto" => with(None, 0xa0968a, 0.12, 3.0, 1.0),
        "titan" => WorldLook { mode: Mode::Haze, second: c3(hex(0xc78838)), spot: None, bands: Vec::new(), ..base.clone() },
        "triton" => with(None, 0xb0a6a4, 0.4, 1.6, 0.1),
        "iapetus" => with(Some(0xe4ddd0), 0x4a3c32, 0.5, 0.7, 0.6),
        "charon" => with(None, 0x7c5c50, 0.12, 1.0, 0.7),
        "enceladus" => with(None, 0xd3dfe6, 0.2, 2.0, 0.2),
        _ => base,
    })
}

/// What a planet or a moon looks like (today's `worldLook`); none: a body with neither ground nor clouds the rules give.
pub fn world_look(map: &SystemBodies, body: &SystemBody, now: f64) -> Option<WorldLook> {
    if body.name.is_some() {
        return real_face(body, map.seed);
    }
    if body.gate {
        return Some(gate_look(&map.env, map.seed, now));
    }
    match &body.giant {
        Some(g) => Some(giant_face(body, g)),
        None => neighbour_face(body, map.seed),
    }
}

/// The colour a body's orbit and name are drawn in: its own, light enough to read on the dark (today's `markColor`).
pub fn mark_colour(map: &SystemBodies, body: &SystemBody) -> C3 {
    if let Some(s) = &body.star {
        return light_of(s).map(|v| v + (1.0 - v) * 0.15);
    }
    let c = if body.gate && body.name.is_none() {
        land_of(&map.env, map.seed).0
    } else {
        body.world().map(|w| w.color).or_else(|| body.giant.as_ref().map(rules::giant::giant_color)).unwrap_or(rgb(180.0, 180.0, 180.0))
    };
    let top = c.r.max(c.g).max(c.b).max(1.0);
    c3(tone(rgb(c.r * 225.0 / top, c.g * 225.0 / top, c.b * 225.0 / top), 0.12))
}

/// What lights a system's worlds: its star, or a close pair's two, each by its share, a little of its colour in its light (today's
/// starMapScene.ts `modelOf`): the body's place in the list and the light's colour, the strongest two.
pub fn lights(map: &SystemBodies) -> Vec<(usize, C3)> {
    let near: Vec<(usize, &Star)> = map.bodies.iter().enumerate().filter_map(|(i, b)| b.star.as_ref().filter(|s| s.luminosity > 0.0 && b.orbit.as_ref().is_none_or(|o| o.hours.is_finite())).map(|s| (i, s))).collect();
    let total = near.iter().map(|(_, s)| s.luminosity).sum::<f64>();
    let total = if total == 0.0 { 1.0 } else { total };
    let mut out: Vec<(usize, C3)> = near
        .iter()
        .map(|(i, s)| {
            let k = if near.len() > 1 { 0.2 + 0.95 * s.luminosity / total } else { 1.06 };
            (*i, light_of(s).map(|v| k * (0.62 + 0.38 * v)))
        })
        .collect();
    out.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
    out.truncate(2);
    if out.is_empty() {
        out.push((0, [0.5, 0.52, 0.58]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::oval::oval_of;

    const NOW: f64 = 1.765e12;

    /// One star, one face (docs/rust-plan/19-the-suns/02-the-design.md): the map has no colours of stars of its own.
    #[test]
    fn a_star_is_drawn_by_the_face_the_sky_has_of_it() {
        let (mut met, mut ovals) = (std::collections::HashSet::new(), 0);
        for seed in 0..1500u32 {
            let system = rules::system::star_system(&rules::environment::seeded_planet(seed), seed);
            for star in &system.stars {
                let oval = oval_of(&system, star, seed);
                let (look, face) = (star_look(star, oval, seed, NOW), face_of(star, seed, NOW));
                // (An oval's waist is cooler than its poles: redder, never brighter; they are no more than white.)
                if let Some(o) = look.oval {
                    let [waist, pole] = [o.waist, o.pole].map(|t| [0, 1, 2].map(|c| t[c] * look.core[c]));
                    assert!(o.tall > 1.009 && o.broad > 1.0 && pole.iter().all(|c| *c < 1.02), "seed {seed}: {look:?}");
                    assert!(lum(waist.map(reflects)) <= lum(pole.map(reflects)) + 1e-9 && waist[2] * pole[0] <= pole[2] * waist[0] + 1e-9, "seed {seed}: {look:?}");
                    ovals += 1;
                }
                assert_eq!((look.seed, look.bands, look.disc.is_some()), (face.own, face.bands, face.disc.is_some()));
                assert_eq!(look.spots > 0.0, face.spots.is_some());
                // (Its great cells are paler than what is between them, by the program's own sum: star.wgsl.)
                if look.cells > 0.3 {
                    let paler = 0.4 * look.cells * ((1.0 - look.core[0]) + (0.94 - look.core[1]) + (0.8 - look.core[2]).max(0.0)) / 3.0;
                    assert!(paler > 0.03, "seed {seed}: its cells are not seen, {paler}: {look:?}");
                }
                // (A hole's disc: blue-white within, bright cream and no grey, orange at its rim.)
                if let Some([hot, mid, cool]) = look.disc {
                    assert!(hot[2] > hot[0] && mid[0] > 0.8 && (0.4..0.9).contains(&(mid[2] / mid[0])), "seed {seed}: {look:?}");
                    assert!(cool[0] > 0.6 && cool[2] < 0.6 * cool[0], "seed {seed}: {look:?}");
                }
                if star.kind != StellarKind::BlackHole {
                    // (Its colour is its light's, whatever shade the map shows it in; between great cells, redder.)
                    let (top, most) = (look.core.into_iter().fold(0.0, f64::max), face.color.into_iter().fold(0.0, f64::max));
                    for c in 0..3 {
                        let off = look.core[c] / top - written(face.color[c] / most);
                        assert!(off.abs() < 1e-9 || (look.cells > 0.0 && off < 0.0 && c > 0), "seed {seed}: {look:?}");
                    }
                    // (Its edge darker, and the redder: a blue star's red there is as bright, to a hair.)
                    assert!(look.limb.iter().zip(look.core).all(|(l, c)| *l <= c + 0.01) && look.limb.iter().sum::<f64>() < look.core.iter().sum() && look.limb[2] * look.core[0] <= look.limb[0] * look.core[2] + 1e-9, "seed {seed}: {look:?}");
                }
                met.insert(star.kind);
            }
        }
        assert!(met.len() >= 9 && ovals > 0, "{met:?}, {ovals} ovals");
        // (Colours by heat are the painted galaxy's own, no system's star's.)
        let old = concat!("heat", "_colour(");
        for (file, text) in [("looks", include_str!("looks.rs")), ("laid", include_str!("laid.rs")), ("galaxy", include_str!("galaxy.rs")), ("system", include_str!("system.rs"))] {
            assert!(!text.contains(old) && !text.contains(concat!("star", "_color(")), "{file}.rs colours a star by itself");
        }
    }

    #[test]
    fn ice_and_seeds_as_today_s() {
        assert_eq!(ice_from(30.0), 1.0);
        assert!((ice_from(10.0) - 0.82).abs() < 1e-12);
        assert_eq!(ice_from(-40.0), -1.0);
        // (FNV over the id, as today's `seedOf`, by node.)
        assert_eq!([seed_of("gate42"), seed_of("earth"), seed_of("p3")], [591, 118, 907]);
    }

    #[test]
    fn every_body_of_many_systems_has_a_look() {
        for seed in [1u32, 42, 3000, 77_777, 123_456] {
            let env = rules::environment::seeded_planet(seed);
            let map = rules::bodies::system_bodies(&rules::system::star_system(&env, seed), &env, seed);
            for b in &map.bodies {
                match &b.star {
                    Some(s) => {
                        let l = star_look(s, oval_of(&map.system, s, seed), seed, NOW);
                        let fine = l.reach > 0.0 && [l.core, l.limb, l.glow].iter().flatten().all(|v| (0.0..=1.0).contains(v));
                        assert!(fine && (0.0..=1.0).contains(&l.spots), "{seed}: {l:?}");
                    }
                    None => assert!(world_look(&map, b, NOW).is_some(), "{seed}: {}", b.id),
                }
            }
            assert!(!lights(&map).is_empty());
        }
    }
}
