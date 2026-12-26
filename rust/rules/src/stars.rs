use base::stream::Stream;
use base::sums::{pow, power, precise, round};
use serde::{Deserialize, Serialize};

use crate::log_pick;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StellarKind {
    #[serde(rename = "main")]
    Main,
    #[serde(rename = "brown dwarf")]
    BrownDwarf,
    #[serde(rename = "white dwarf")]
    WhiteDwarf,
    #[serde(rename = "giant")]
    Giant,
    #[serde(rename = "supergiant")]
    Supergiant,
    #[serde(rename = "wolf-rayet")]
    WolfRayet,
    #[serde(rename = "neutron star")]
    NeutronStar,
    #[serde(rename = "pulsar")]
    Pulsar,
    #[serde(rename = "magnetar")]
    Magnetar,
    #[serde(rename = "black hole")]
    BlackHole,
}
/// Of the main sequence, O to M; brown dwarfs, L, T, Y; white dwarfs, D; the rest by their first letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SpectralClass {
    O,
    B,
    A,
    F,
    G,
    K,
    M,
    L,
    T,
    Y,
    D,
    Wr,
    Ns,
    Bh,
}
/// How a black hole's disc is seen from its planets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HoleView {
    Edge,
    Face,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StarLayout {
    #[serde(rename = "single")]
    Single,
    #[serde(rename = "close pair")]
    ClosePair,
    #[serde(rename = "wide pair")]
    WidePair,
    #[serde(rename = "triple")]
    Triple,
}
impl StarLayout {
    /// Two suns light its days.
    pub fn paired(self) -> bool {
        matches!(self, StarLayout::ClosePair | StarLayout::Triple)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Star {
    pub id: String,
    pub kind: StellarKind,
    pub spectral: SpectralClass,
    /// K; a quiet black hole's is 0.
    pub temperature: f64,
    /// The Sun's = 1, as its light and its radius.
    pub mass: f64,
    pub luminosity: f64,
    pub radius: f64,
    /// 10^9 years.
    pub age: f64,
    /// How often it storms, the Sun's = 1, and how often its storms are great ones.
    pub activity: f64,
    pub violence: f64,
    /// Its storms' cycle, real hours, and where in it it was at the epoch, 0 to 1.
    pub cycle_hours: f64,
    pub cycle_offset: f64,
    /// A black hole's: whether it has one.
    pub disc: Option<bool>,
    /// One turn, s.
    pub spin: Option<f64>,
    pub view: Option<HoleView>,
}

pub fn hole_view_of(id: &str) -> HoleView {
    let h = id.encode_utf16().fold(2_166_136_261u32, |h, c| (h ^ u32::from(c)).wrapping_mul(16_777_619));
    if h % 100 < 35 { HoleView::Face } else { HoleView::Edge }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stars {
    pub layout: StarLayout,
    /// The planet's first.
    pub stars: Vec<Star>,
    /// How many of them, from the first, light its days.
    pub lit: usize,
    /// A close pair's, or how far the other is, AU.
    pub separation: f64,
    pub light: StarLight,
    /// How often a gate's world is hostile round them.
    pub hostile: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct StarLight {
    pub temperature: f64,
    pub luminosity: f64,
}

const LIGHT_RANGE: (f64, f64) = (2000.0, 15000.0);
const MAIN_CLASSES: [(SpectralClass, f64, (f64, f64)); 7] = [
    (SpectralClass::O, 0.003, (30000.0, 45000.0)),
    (SpectralClass::B, 0.012, (10000.0, 30000.0)),
    (SpectralClass::A, 0.04, (7500.0, 10000.0)),
    (SpectralClass::F, 0.12, (6000.0, 7500.0)),
    (SpectralClass::G, 0.27, (5300.0, 6000.0)),
    (SpectralClass::K, 0.3, (3900.0, 5300.0)),
    (SpectralClass::M, 0.255, (2400.0, 3900.0)),
];

pub fn main_class(temperature: f64) -> SpectralClass {
    MAIN_CLASSES.iter().find(|(_, _, (lo, _))| temperature >= *lo).map_or(SpectralClass::M, |c| c.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MainSequence {
    pub mass: f64,
    pub luminosity: f64,
    pub radius: f64,
    pub spectral: SpectralClass,
}
/// Its mass, its light, its radius, by its temperature over the Sun's.
fn main_law(t: f64) -> (f64, f64, f64) {
    let mass = power(t, 1.0 / 0.505);
    let luminosity = if mass > 20.0 {
        (1.4 * power(mass, 3.5)).min(0.45 * EDDINGTON * mass)
    } else if mass > 0.43 {
        power(mass, 4.0)
    } else {
        0.23 * power(mass, 2.3)
    };
    (mass, luminosity, luminosity.sqrt() / (t * t))
}
/// As measured (Pecaut and Mamajek, 2013): K, mass, radius.
pub const RED_DWARFS: [(f64, f64, f64); 10] = [
    (2380.0, 0.079, 0.102),
    (2570.0, 0.085, 0.114),
    (2680.0, 0.09, 0.12),
    (2810.0, 0.102, 0.137),
    (3060.0, 0.162, 0.196),
    (3210.0, 0.23, 0.274),
    (3430.0, 0.37, 0.361),
    (3560.0, 0.44, 0.446),
    (3660.0, 0.5, 0.501),
    (3850.0, 0.57, 0.588),
];
/// Where the law takes over from what is measured, K.
const LAW_FROM: f64 = 4700.0;

pub fn main_sequence(temperature: f64) -> MainSequence {
    let t = temperature / 5778.0;
    let spectral = main_class(temperature);
    if temperature >= LAW_FROM {
        let (mass, luminosity, radius) = main_law(t);
        return MainSequence { mass, luminosity, radius, spectral };
    }
    let joins = main_law(LAW_FROM / 5778.0);
    let row = |k: usize| RED_DWARFS.get(k).copied().unwrap_or((LAW_FROM, joins.0, joins.2));
    let k = (0..=RED_DWARFS.len()).find(|k| temperature < row(*k).0).unwrap_or(1).max(1);
    let ((from, m0, r0), (to, m1, r1)) = (row(k - 1), row(k));
    let way = 0f64.max((temperature - from) / (to - from));
    let (mass, radius) = (m0 * power(m1 / m0, way), r0 * power(r1 / r0, way));
    MainSequence { mass, luminosity: radius * radius * power(t, 4.0), radius, spectral }
}

/// The light (the Sun's = 1) of one of so large a radius at so many K.
fn glow(radius: f64, temperature: f64) -> f64 {
    radius * radius * pow(temperature / 5778.0, 4.0)
}
fn radius_for(luminosity: f64, temperature: f64) -> f64 {
    luminosity.sqrt() * pow(5778.0 / temperature, 2.0)
}

/// The most light a Sun of mass can give before it blows apart.
pub const EDDINGTON: f64 = 3.2e4;
/// 10^9 years.
pub const UNIVERSE_AGE: f64 = 13.8;

/// How long one of so many Suns burns its hydrogen, 10^9 years.
pub fn main_lifetime(mass: f64) -> f64 {
    if mass <= 10.0 { 10.0 * pow(mass, -2.5) } else { 0.0316 * pow(mass / 10.0, -1.3) }
}
pub fn white_dwarf_radius(mass: f64) -> f64 {
    let x = 0.999f64.min(mass / 1.44);
    0.0112 * (pow(x, -2.0 / 3.0) - pow(x, 2.0 / 3.0)).sqrt()
}
/// The mass of the star a white dwarf was.
fn forebear(mass: f64) -> f64 {
    if mass < 0.717 {
        (mass - 0.489) / 0.08
    } else if mass < 0.857 {
        (mass - 0.184) / 0.187
    } else {
        (mass - 0.471) / 0.107
    }
}
fn cooling_age(luminosity: f64, mass: f64) -> f64 {
    8.8e-3 * pow(mass, 5.0 / 7.0) * pow(luminosity, -5.0 / 7.0)
}
fn white_dwarf_age(mass: f64, temperature: f64) -> f64 {
    main_lifetime(forebear(mass)) + cooling_age(glow(white_dwarf_radius(mass), temperature), mass)
}
/// Those a white dwarf so warm can have within the universe's age.
fn white_dwarf_masses(temperature: f64) -> (f64, f64) {
    let mut fits: Option<(f64, f64)> = None;
    let (mut best, mut youngest) = (0.6, white_dwarf_age(0.6, temperature));
    let mut m = 0.56;
    while m <= 1.2 {
        let age = white_dwarf_age(m, temperature);
        if age <= UNIVERSE_AGE - 0.3 {
            fits = Some((fits.map_or(m, |f| f.0), m));
        }
        if age < youngest {
            (best, youngest) = (m, age);
        }
        m += 0.005;
    }
    fits.unwrap_or((best, best))
}
/// Its mass and its age, held to what burns no hydrogen and is no planet.
fn brown_dwarf(temperature: f64, age: f64) -> (f64, f64) {
    let mass = 0.05 * pow((temperature / 1550.0) * pow(age, 0.32), 1.0 / 0.83);
    if (0.0124..=0.075).contains(&mass) {
        return (mass, age);
    }
    let held = 0.075f64.min(0.0124f64.max(mass));
    let aged = pow((1550.0 * pow(held / 0.05, 0.83)) / temperature, 1.0 / 0.32);
    (held, (UNIVERSE_AGE - 0.3).min(0.01f64.max(aged)))
}

/// How a star's age comes of its draw.
#[derive(Clone, Copy)]
enum Age {
    Drawn,
    Is(f64),
    Giant,
    Supergiant,
    WolfRayet,
    Magnetar,
}
/// How it lives: its age, how it storms, its cycle.
struct Life {
    age: f64,
    activity: f64,
    violence: f64,
    cycle_hours: f64,
    cycle_offset: f64,
}
fn life(random: &mut Stream, kind: StellarKind, spectral: SpectralClass, lifetime: f64, age: Age) -> Life {
    let draw = random.between(0.5, 10.0);
    let u = (draw - 0.5) / 9.5;
    let age = match age {
        Age::Drawn => (0.9 * lifetime).min(draw),
        Age::Is(age) => age,
        Age::Giant => (UNIVERSE_AGE - 0.2).min(lifetime * (1.005 + 0.12 * u)),
        Age::Supergiant => lifetime * (1.0 + 0.1 * u),
        Age::WolfRayet => 0.003 + 0.004 * u,
        Age::Magnetar => 1e-6 * pow(100.0, u),
    };
    let by_kind = match (kind, spectral) {
        (StellarKind::Main, SpectralClass::M) => 3.5,
        (StellarKind::Main, SpectralClass::K) => 1.5,
        (StellarKind::Main, SpectralClass::F) => 0.6,
        (StellarKind::Main, SpectralClass::A) => 0.35,
        (StellarKind::Main, SpectralClass::B) | (StellarKind::Giant, _) => 0.3,
        (StellarKind::Main, SpectralClass::O) | (StellarKind::Supergiant, _) => 0.5,
        (StellarKind::Main, _) => 1.0,
        (StellarKind::BrownDwarf | StellarKind::NeutronStar, _) => 2.0,
        (StellarKind::WhiteDwarf, _) => 0.05,
        (StellarKind::WolfRayet, _) => 4.0,
        (StellarKind::Pulsar, _) => 8.0,
        (StellarKind::Magnetar, _) => 15.0,
        (StellarKind::BlackHole, _) => 3.0,
    };
    Life {
        age: precise(age, 3),
        activity: precise(by_kind * 10f64.min(4.6 / age).sqrt() * log_pick(random, 0.35, 2.8), 3),
        violence: precise(random.between(0.5, 2.0), 3),
        cycle_hours: precise(log_pick(random, 30.0, 600.0), 4),
        cycle_offset: precise(random.share(), 3),
    }
}

pub fn main_star(id: String, temperature: f64, random: &mut Stream) -> Star {
    let ms = main_sequence(temperature);
    let l = life(random, StellarKind::Main, ms.spectral, main_lifetime(ms.mass), Age::Drawn);
    Star {
        id,
        kind: StellarKind::Main,
        spectral: ms.spectral,
        temperature: round(temperature),
        mass: ms.mass,
        luminosity: ms.luminosity,
        radius: ms.radius,
        age: l.age,
        activity: l.activity,
        violence: l.violence,
        cycle_hours: l.cycle_hours,
        cycle_offset: l.cycle_offset,
        disc: None,
        spin: None,
        view: None,
    }
}
fn pick_main(random: &mut Stream) -> f64 {
    let mut left = random.share() * MAIN_CLASSES.iter().fold(0.0, |sum, c| sum + c.1);
    for (_, w, (lo, hi)) in MAIN_CLASSES {
        left -= w;
        if left < 0.0 {
            return round(random.between(lo, hi) / 10.0) * 10.0;
        }
    }
    5800.0
}

/// A star as its kind's draws make it, before its age.
struct Drawn {
    spectral: SpectralClass,
    temperature: f64,
    mass: f64,
    radius: f64,
    /// None: by its size and its warmth.
    luminosity: Option<f64>,
    lifetime: f64,
    age: Age,
    disc: Option<bool>,
    spin: Option<f64>,
    view: Option<HoleView>,
}
impl Drawn {
    fn new(spectral: SpectralClass, temperature: f64, mass: f64, radius: f64, lifetime: f64, age: Age) -> Drawn {
        Drawn { spectral, temperature, mass, radius, luminosity: None, lifetime, age, disc: None, spin: None, view: None }
    }
}

fn draw_brown_dwarf(random: &mut Stream) -> Drawn {
    let r = random.share();
    let (spectral, (lo, hi)) = if r < 0.5 {
        (SpectralClass::L, (1300.0, 2400.0))
    } else if r < 0.85 {
        (SpectralClass::T, (600.0, 1300.0))
    } else {
        (SpectralClass::Y, (300.0, 600.0))
    };
    let temperature = random.between(lo, hi);
    let (mass, age) = brown_dwarf(temperature, 0.5 + 9.5 * random.share());
    Drawn::new(spectral, temperature, mass, random.between(0.08, 0.12), 100.0, Age::Is(age))
}
fn draw_white_dwarf(random: &mut Stream) -> Drawn {
    let temperature = log_pick(random, 4000.0, 30000.0);
    let (lo, hi) = white_dwarf_masses(temperature);
    let mass = lo + (hi - lo) * random.share();
    let age = (UNIVERSE_AGE - 0.3).min(white_dwarf_age(mass, temperature));
    Drawn::new(SpectralClass::D, temperature, mass, white_dwarf_radius(mass), 100.0, Age::Is(age))
}
fn draw_giant(random: &mut Stream) -> Drawn {
    let orange = random.share() < 0.7;
    let temperature = if orange { random.between(3900.0, 5000.0) } else { random.between(3500.0, 3900.0) };
    let mass = precise(random.between(0.9, 3.0), 3);
    let along = (5000.0 - temperature) / 1500.0;
    let radius = 8.0 * pow(7.5, along) * pow((20.0 * pow(10.0, along)) / (8.0 * pow(7.5, along)), random.share());
    Drawn::new(if orange { SpectralClass::K } else { SpectralClass::M }, temperature, mass, radius, main_lifetime(mass), Age::Giant)
}
fn draw_supergiant(random: &mut Stream) -> Drawn {
    let blue = random.share() < 0.4;
    let temperature = if blue { random.between(12000.0, 30000.0) } else { random.between(3500.0, 4500.0) };
    let spectral = if blue {
        SpectralClass::B
    } else if temperature < 3900.0 {
        SpectralClass::M
    } else {
        SpectralClass::K
    };
    let mass = precise(random.between(10.0, 30.0), 3);
    random.share();
    let luminosity = 4e4 * pow(mass / 10.0, 2.3);
    let d = Drawn::new(spectral, temperature, mass, radius_for(luminosity, temperature), main_lifetime(mass), Age::Supergiant);
    Drawn { luminosity: Some(luminosity), ..d }
}
fn draw_wolf_rayet(random: &mut Stream) -> Drawn {
    let temperature = random.between(40000.0, 100_000.0);
    let mass = random.between(10.0, 25.0);
    random.share();
    let luminosity = 1e5 * pow(mass / 10.0, 2.0);
    let d = Drawn::new(SpectralClass::Wr, temperature, mass, radius_for(luminosity, temperature), 0.007, Age::WolfRayet);
    Drawn { luminosity: Some(luminosity), ..d }
}
fn draw_neutron_star(random: &mut Stream, kind: StellarKind) -> Drawn {
    let hot = random.share();
    let mass = random.between(1.2, 2.1);
    let radius: f64 = 1.7e-5;
    let (temperature, luminosity, age) = if kind == StellarKind::Magnetar {
        random.share();
        let temperature = 1.2e6 * pow(2.5, hot);
        (temperature, glow(radius, temperature), Age::Magnetar)
    } else {
        let luminosity = log_pick(random, 0.0005, 0.005);
        (5778.0 * pow(luminosity / (radius * radius), 0.25), luminosity, Age::Drawn)
    };
    let spin = (kind != StellarKind::NeutronStar).then(|| {
        let s = random.share();
        precise(if kind == StellarKind::Pulsar { 0.0016 * pow(0.03 / 0.0016, s) } else { 2.0 + 10.0 * s }, 3)
    });
    Drawn { luminosity: Some(luminosity), spin, ..Drawn::new(SpectralClass::Ns, temperature, mass, radius, 100.0, age) }
}
fn draw_black_hole(random: &mut Stream, id: &str) -> Drawn {
    let mass = random.between(5.0, 30.0);
    let disc = random.share() < 0.6;
    let temperature = if disc { random.between(8000.0, 14000.0) } else { 0.0 };
    let luminosity = if disc { log_pick(random, 0.3, 20.0) } else { 0.0 };
    let d = Drawn::new(SpectralClass::Bh, temperature, mass, 4.24e-6 * mass, 100.0, Age::Drawn);
    Drawn { luminosity: Some(luminosity), disc: Some(disc), view: disc.then(|| hole_view_of(id)), ..d }
}

fn star_of_kind(id: String, kind: StellarKind, random: &mut Stream) -> Star {
    let d = match kind {
        StellarKind::Main => {
            let temperature = pick_main(random);
            return main_star(id, temperature, random);
        }
        StellarKind::BrownDwarf => draw_brown_dwarf(random),
        StellarKind::WhiteDwarf => draw_white_dwarf(random),
        StellarKind::Giant => draw_giant(random),
        StellarKind::Supergiant => draw_supergiant(random),
        StellarKind::WolfRayet => draw_wolf_rayet(random),
        StellarKind::NeutronStar | StellarKind::Pulsar | StellarKind::Magnetar => draw_neutron_star(random, kind),
        StellarKind::BlackHole => draw_black_hole(random, &id),
    };
    let luminosity = d.luminosity.unwrap_or_else(|| glow(d.radius, d.temperature));
    let l = life(random, kind, d.spectral, d.lifetime, d.age);
    Star {
        id,
        kind,
        spectral: d.spectral,
        temperature: round(d.temperature),
        mass: precise(d.mass, 3),
        luminosity: precise(luminosity, 4),
        radius: precise(d.radius, 4),
        age: l.age,
        activity: l.activity,
        violence: l.violence,
        cycle_hours: l.cycle_hours,
        cycle_offset: l.cycle_offset,
        disc: d.disc,
        spin: d.spin,
        view: d.view,
    }
}

fn hostile_odds(star: &Star) -> f64 {
    match star.kind {
        StellarKind::Main => match star.spectral {
            SpectralClass::O => 0.5,
            SpectralClass::B => 0.45,
            SpectralClass::A => 0.15,
            SpectralClass::M => 0.08,
            _ => 0.04,
        },
        StellarKind::BrownDwarf => 0.5,
        StellarKind::WhiteDwarf => 0.4,
        StellarKind::Giant => 0.3,
        StellarKind::Supergiant => 0.6,
        StellarKind::WolfRayet | StellarKind::NeutronStar => 0.8,
        StellarKind::Pulsar => 0.9,
        StellarKind::Magnetar => 0.95,
        StellarKind::BlackHole => 0.7,
    }
}

/// The nearest two suns of these radii can be without pouring into each other, AU.
pub fn detached(a: f64, b: f64) -> f64 {
    2.65 * (a + b) * 0.00465
}

const KINDS: [(StellarKind, f64); 9] = [
    (StellarKind::BlackHole, 0.012),
    (StellarKind::Magnetar, 0.003),
    (StellarKind::Pulsar, 0.009),
    (StellarKind::NeutronStar, 0.004),
    (StellarKind::WhiteDwarf, 0.03),
    (StellarKind::BrownDwarf, 0.025),
    (StellarKind::Giant, 0.035),
    (StellarKind::Supergiant, 0.006),
    (StellarKind::WolfRayet, 0.003),
];

fn companion(id: String, below: f64, random: &mut Stream) -> Star {
    let temperature = 2400f64.max(round((random.between(0.25, 1.0) * below) / 10.0) * 10.0);
    main_star(id, temperature, random)
}

pub fn seeded_stars(seed: u32) -> Stars {
    let mut stream = Stream::new(seed, 120);
    let r = &mut stream;
    let mut left = r.share();
    let odd = KINDS.iter().find(|(_, w)| {
        left -= w;
        left < 0.0
    });
    let kind = odd.map_or(StellarKind::Main, |k| k.0);
    let first = star_of_kind(format!("star-{seed}-a"), kind, r);
    let odds = hostile_odds(&first);
    let roll = r.share();
    let (b, warm) = (format!("star-{seed}-b"), first.temperature);
    if (kind == StellarKind::BlackHole && first.disc != Some(true)) || kind == StellarKind::NeutronStar {
        // (The dead one lights nothing: the planet goes round the other.)
        let temperature = pick_main(r);
        let host = main_star(b, temperature, r);
        let first = if crate::collapsed::collapsed(seed) { crate::collapsed::drawing_in(first, &host) } else { first };
        let hostile = 1f64.min(hostile_odds(&host) + 0.15);
        return lit_by(StarLayout::WidePair, vec![host, first], log_pick(r, 30.0, 400.0), hostile);
    }
    if kind != StellarKind::Main {
        if roll < 0.8 {
            return lit_by(StarLayout::Single, vec![first], 0.0, odds);
        }
        let second = companion(b, 5800.0, r);
        return lit_by(StarLayout::WidePair, vec![first, second], log_pick(r, 50.0, 600.0), odds);
    }
    if roll < 0.6 {
        return lit_by(StarLayout::Single, vec![first], 0.0, odds);
    }
    let second = companion(b, warm, r);
    let apart = detached(first.radius, second.radius);
    if roll < 0.75 {
        lit_by(StarLayout::ClosePair, vec![first, second], log_pick(r, 0.05, 0.5).max(apart), odds)
    } else if roll < 0.93 {
        lit_by(StarLayout::WidePair, vec![first, second], log_pick(r, 30.0, 800.0), odds)
    } else {
        let third = companion(format!("star-{seed}-c"), warm, r);
        lit_by(StarLayout::Triple, vec![first, second, third], log_pick(r, 0.05, 0.4).max(apart), odds)
    }
}

fn lit_by(layout: StarLayout, stars: Vec<Star>, separation: f64, hostile: f64) -> Stars {
    let (lit, light) = light_of(layout, &stars);
    Stars { layout, stars, lit, separation: precise(separation, 4), light, hostile }
}
fn light_of(layout: StarLayout, stars: &[Star]) -> (usize, StarLight) {
    let lit = if layout.paired() { 2 } else { 1 };
    let lighting = &stars[..lit.min(stars.len())];
    let luminosity = lighting.iter().fold(0.0, |sum, s| sum + s.luminosity);
    let mean = if luminosity > 0.0 { lighting.iter().fold(0.0, |sum, s| sum + s.temperature * s.luminosity) / luminosity } else { 15000.0 };
    let temperature = LIGHT_RANGE.1.min(LIGHT_RANGE.0.max(round(mean / 10.0) * 10.0));
    (lit, StarLight { temperature, luminosity: 1e-6f64.max(luminosity) })
}

/// A system's stars by hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StarChoice {
    pub layout: StarLayout,
    pub stars: Vec<OneStar>,
    pub separation: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OneStar {
    pub kind: StellarKind,
    pub temperature: Option<f64>,
    pub disc: Option<bool>,
    pub view: Option<HoleView>,
}

/// As many as its layout has, those not told of the main sequence; the rest of each by seed.
pub fn chosen_stars(choice: &StarChoice, seed: u32) -> Stars {
    let mut random = Stream::new(seed, 121);
    let count = match choice.layout {
        StarLayout::Single => 1,
        StarLayout::ClosePair | StarLayout::WidePair => 2,
        StarLayout::Triple => 3,
    };
    let one = |i: usize| {
        let c = choice.stars.get(i).copied().unwrap_or(OneStar { kind: StellarKind::Main, temperature: None, disc: None, view: None });
        let id = format!("star-{seed}-{}", ['a', 'b', 'c'][i]);
        if c.kind == StellarKind::Main {
            let temperature = c.temperature.unwrap_or_else(|| pick_main(&mut random));
            return main_star(id, temperature, &mut random);
        }
        let mut star = star_of_kind(id, c.kind, &mut random);
        if let Some(disc) = c.disc.filter(|d| c.kind == StellarKind::BlackHole && star.disc != Some(*d)) {
            (star.temperature, star.luminosity) = if disc { (11000.0, 2.0) } else { (0.0, 0.0) };
            (star.disc, star.view) = (Some(disc), disc.then(|| hole_view_of(&star.id)));
        }
        if star.disc == Some(true) && c.view.is_some() {
            star.view = c.view;
        }
        star
    };
    let stars: Vec<Star> = (0..count).map(one).collect();
    let asked = choice.separation.unwrap_or(match choice.layout {
        StarLayout::WidePair => 100.0,
        StarLayout::Single => 0.0,
        _ => 0.2,
    });
    let separation = if choice.layout.paired() { asked.max(precise(detached(stars[0].radius, stars[1].radius), 3)) } else { asked };
    let (lit, light) = light_of(choice.layout, &stars);
    let hostile = hostile_odds(&stars[0]);
    Stars { layout: choice.layout, stars, lit, separation, light, hostile }
}
