//! Each world's living things as heard, by its biome (today's `life.ts`): which birds, beasts, insects, frogs and alien things, how many, when
//! they call. Its sounds: `calls`. Where they are: `beds` and `score`.
use base::stream::Stream;
use rules::environment::{Biome, Season, Variant};
use rules::system::Life as Lives;

use crate::calls::{Call, ChorusKind, SongKind, call_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Active {
    Dawn,
    Day,
    Heat,
    Dusk,
    Night,
    Always,
    Wind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Bird,
    Insect,
    Frog,
    Beast,
    Alien,
    Still,
}
/// A species that sings alone: its kind, when, its own pitch, phrases a minute at its most, how many of it within hearing (and how far, m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Singer {
    pub kind: SongKind,
    pub class: Class,
    pub active: Active,
    pub seed: u32,
    pub pitch: f32,
    pub rate: f32,
    pub many: u32,
    pub far: (f32, f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChorusOf {
    pub kind: ChorusKind,
    pub class: Class,
    pub active: Active,
    pub seed: u32,
    pub call: Call,
    pub many: u32,
    /// Its level against its fellows' (today's).
    pub level: f32,
    pub warmth: Warmth,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warmth {
    Dolbear,
    Some,
    None,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DroneOf {
    Bees(f32),
    /// Flies or midges, Hz.
    Flies(f32),
    /// The birds of a cover too far to be told apart, and when they sing.
    Flock(crate::flock::Kinds, Active),
    Bladders([f32; 5]),
    Pipes([f32; 5], f32),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Life {
    pub singers: Vec<Singer>,
    pub choruses: Vec<ChorusOf>,
    pub drones: Vec<DroneOf>,
    pub richness: f32,
}
/// Each kind of song: its pitch range (Hz, or pulses a second for the clickers), phrases a minute, whether it is heard from afar, its loudness (today's, 1 a far call).
pub fn song(kind: SongKind) -> ((f32, f32), (f32, f32), bool, f32) {
    use SongKind::*;
    match kind {
        Whistle => ((1700.0, 4000.0), (7.0, 11.0), false, 0.12),
        Trill => ((3000.0, 6500.0), (7.0, 11.0), false, 0.1),
        Warble => ((2400.0, 4800.0), (6.0, 10.0), false, 0.09),
        Chirps => ((3200.0, 5600.0), (8.0, 12.0), false, 0.08),
        Coo => ((380.0, 700.0), (2.0, 4.0), false, 0.08),
        Caw => ((480.0, 900.0), (1.0, 3.0), false, 0.14),
        Hoot => ((300.0, 560.0), (1.5, 3.0), false, 0.11),
        Churr => ((800.0, 1300.0), (1.0, 2.0), false, 0.07),
        Cry => ((700.0, 1100.0), (2.0, 5.0), false, 0.14),
        Pipe => ((2100.0, 3200.0), (3.0, 6.0), false, 0.09),
        Howl => ((330.0, 520.0), (0.5, 1.2), true, 1.0),
        Roar => ((110.0, 220.0), (0.4, 1.0), true, 1.2),
        Whoop => ((280.0, 420.0), (0.5, 1.2), true, 0.9),
        Bugle => ((700.0, 1400.0), (0.4, 1.0), true, 0.9),
        Bellow => ((55.0, 110.0), (0.3, 0.8), true, 1.1),
        Creak => ((14.0, 30.0), (2.0, 5.0), false, 0.08),
        Rattle => ((35.0, 70.0), (2.0, 4.0), false, 0.07),
        Clicks => ((5.0, 12.0), (3.0, 6.0), false, 0.08),
        Puff => ((500.0, 1100.0), (1.0, 3.0), false, 0.06),
        Sigh => ((350.0, 700.0), (1.0, 2.5), false, 0.07),
        Scrape => ((1800.0, 4200.0), (1.0, 3.0), false, 0.05),
        Grunt => ((20.0, 60.0), (2.0, 5.0), false, 0.09),
        Knock => ((6.0, 14.0), (2.0, 5.0), false, 0.07),
        Moan => ((30.0, 52.0), (0.4, 0.8), true, 4.8),
        Bat => ((6000.0, 9500.0), (0.7, 1.8), false, 0.035),
    }
}
fn chorus_figures(kind: ChorusKind) -> (Class, Active, f32, (f32, f32), Warmth) {
    use ChorusKind::*;
    match kind {
        Crickets => (Class::Insect, Active::Night, 0.07, (6.0, 12.0), Warmth::Dolbear),
        Katydids => (Class::Insect, Active::Night, 0.06, (4.0, 8.0), Warmth::Dolbear),
        Cicadas => (Class::Insect, Active::Heat, 0.08, (3.0, 6.0), Warmth::None),
        Grasshoppers => (Class::Insect, Active::Day, 0.05, (4.0, 8.0), Warmth::Some),
        Frogs => (Class::Frog, Active::Night, 0.08, (5.0, 10.0), Warmth::Some),
        Clicks => (Class::Alien, Active::Night, 0.12, (5.0, 10.0), Warmth::None),
        Ticks => (Class::Alien, Active::Day, 0.1, (6.0, 12.0), Warmth::None),
        Glass => (Class::Alien, Active::Night, 0.07, (5.0, 9.0), Warmth::Some),
    }
}
/// An Earth-like biome's life: birds (how many species), their songs, the night's, the insects', the frogs', the far beasts' chances, the bees'.
struct Earthly {
    birds: (f32, f32),
    songs: &'static [SongKind],
    night: &'static [(SongKind, f32)],
    insects: &'static [(ChorusKind, f32)],
    frogs: f32,
    beasts: &'static [(SongKind, f32)],
    bees: f32,
}
fn earthly(b: Biome) -> Option<Earthly> {
    use ChorusKind::{Cicadas as Ci, Crickets as Cr, Grasshoppers as Gr, Katydids as Ka};
    use SongKind::*;
    let e = |birds, songs, night, insects, frogs, beasts, bees| Some(Earthly { birds, songs, night, insects, frogs, beasts, bees });
    match b {
        Biome::Forest => e((3.0, 6.0), &[Whistle, Warble, Trill, Chirps, Coo, Caw], &[(Hoot, 0.7)], &[(Cr, 0.7), (Ci, 0.3), (Gr, 0.15)], 0.4, &[(Bugle, 0.3), (Howl, 0.15)], 0.3),
        Biome::Jungle => e(
            (4.0, 6.0),
            &[Whistle, Warble, Trill, Chirps, Caw, Coo, Whistle],
            &[(Hoot, 0.6), (Churr, 0.3)],
            &[(Cr, 0.9), (Ka, 0.7), (Ci, 0.9)],
            1.0,
            &[(Roar, 0.6), (Whoop, 0.3)],
            0.1,
        ),
        Biome::Plains => e((2.0, 4.0), &[Trill, Warble, Chirps, Whistle], &[(Churr, 0.3)], &[(Gr, 0.9), (Cr, 0.8)], 0.2, &[(Whoop, 0.15)], 0.3),
        Biome::Swamp => e((2.0, 4.0), &[Whistle, Caw, Trill, Chirps], &[(Hoot, 0.5)], &[(Cr, 0.8), (Ci, 0.5), (Ka, 0.4)], 1.0, &[(Bellow, 0.4)], 0.0),
        Biome::Beach => e((1.0, 3.0), &[Cry, Pipe, Cry], &[], &[(Cr, 0.3)], 0.0, &[], 0.0),
        Biome::Savanna => e(
            (3.0, 5.0),
            &[Whistle, Chirps, Warble, Coo, Caw],
            &[(Churr, 0.5), (Hoot, 0.3)],
            &[(Ci, 0.8), (Cr, 0.8), (Gr, 0.6)],
            0.6,
            &[(Roar, 0.7), (Whoop, 0.6), (Bellow, 0.25)],
            0.2,
        ),
        Biome::Taiga => e((2.0, 4.0), &[Whistle, Trill, Chirps, Caw], &[(Hoot, 0.8)], &[(Cr, 0.2)], 0.3, &[(Howl, 0.7), (Bugle, 0.4)], 0.1),
        Biome::Tundra => e((1.0, 3.0), &[Pipe, Trill, Whistle], &[(Hoot, 0.3)], &[], 0.3, &[(Howl, 0.4)], 0.0),
        Biome::Mediterranean => e((2.0, 4.0), &[Warble, Whistle, Chirps, Coo], &[(Hoot, 0.4), (Churr, 0.3)], &[(Ci, 1.0), (Cr, 0.9), (Gr, 0.5)], 0.1, &[], 0.8),
        Biome::Heath => e((2.0, 3.0), &[Trill, Chirps, Caw, Pipe], &[(Churr, 0.4)], &[(Gr, 0.6), (Cr, 0.4)], 0.2, &[], 0.6),
        Biome::Geothermal => e((1.0, 3.0), &[Chirps, Whistle, Caw], &[], &[(Cr, 0.5)], 0.3, &[], 0.2),
        _ => None,
    }
}
fn between(r: &mut Stream, (a, b): (f32, f32)) -> f32 {
    r.between(f64::from(a), f64::from(b)) as f32
}
/// A chord no Earth instrument tunes: `n` pitches from `base`, each a step of 1.12 to 1.42 over the last.
fn chord(r: &mut Stream, base: f32, n: usize) -> [f32; 5] {
    let mut out = [0.0; 5];
    let mut f = base;
    for o in out.iter_mut().take(n.min(5)) {
        *o = f.round();
        f *= between(r, (1.12, 1.42));
    }
    out
}
/// A kind of singer drawn: its own voice, its pace, how many of it.
pub(crate) fn singer_of(r: &mut Stream, kind: SongKind, class: Class, active: Active, many: Option<u32>, richness: f32) -> Singer {
    let (pitch, rate, far, _) = song(kind);
    let many = many.unwrap_or_else(|| 1 + (r.share() * 3.0) as u32);
    Singer {
        kind,
        class,
        active,
        seed: r.whole(),
        pitch: between(r, pitch).round(),
        rate: between(r, rate) * (0.6 + 0.4 * richness),
        many: if far { 2 } else { many + 1 },
        far: if far { (700.0, 3000.0) } else { (12.0, 120.0) },
    }
}
pub(crate) fn chorus_of(r: &mut Stream, kind: ChorusKind, richness: f32) -> ChorusOf {
    let (class, active, level, many, warmth) = chorus_figures(kind);
    let seed = r.whole();
    let call = call_of(kind, &mut Stream::new(seed, 7));
    ChorusOf { kind, class, active, seed, call, many: (between(r, many) * (0.5 + 0.5 * richness)).round() as u32, level, warmth }
}
/// How rich a world's life is, 0 to 1, by how habitable it is (the Earth's 1).
pub fn richness_of(habitability: f32) -> f32 {
    (0.3 + 0.7 * habitability / 0.8).clamp(0.0, 1.0)
}
/// Whether a biome's life is that of the land's covers; not so: a made one of its own, whatever covers its land has (nothing of an Earth's kind).
pub fn by_covers(b: Biome) -> bool {
    use Biome::*;
    !matches!(b, Undersea | Cavern | Icecave | Fungal | Frond | Lantern | Floaters | Spires)
}
/// A world's life as heard, by its biome alone: none where it has no complex life. (Where its land tells its covers: `covers::lot_of`.)
pub fn life_of(biome: Biome, variant: Option<Variant>, lives: Lives, habitability: f32, seed: u32) -> Life {
    if lives != Lives::Complex {
        return Life::default();
    }
    let richness = richness_of(habitability);
    let r = &mut Stream::new(seed, 401);
    let mut life = Life { richness, ..Life::default() };
    let singer = |r: &mut Stream, kind: SongKind, class: Class, active: Active, many: Option<u32>| singer_of(r, kind, class, active, many, richness);
    let chorus = |r: &mut Stream, kind: ChorusKind| chorus_of(r, kind, richness);
    let many = |r: &mut Stream, a: u32, n: u32| Some(a + (r.share() * f64::from(n)) as u32);
    match biome {
        Biome::Undersea => {
            for _ in 0..(2 + (r.share() * 2.0) as u32) {
                let k = if r.share() < 0.6 { SongKind::Grunt } else { SongKind::Knock };
                life.singers.push(singer(r, k, Class::Still, Active::Always, None));
            }
        }
        Biome::Cavern | Biome::Icecave => {}
        Biome::Fungal => {
            life.choruses.push(chorus(r, ChorusKind::Clicks));
            let m = many(r, 2, 3);
            life.singers.push(singer(r, SongKind::Puff, Class::Alien, Active::Always, m));
            if variant == Some(Variant::Lichen) {
                life.singers.push(singer(r, SongKind::Rattle, Class::Alien, Active::Day, None));
            } else {
                let (base, n) = (between(r, (90.0, 220.0)), 2 + (r.share() * 3.0) as usize);
                life.drones.push(DroneOf::Pipes(chord(r, base, n), 25.0));
            }
        }
        Biome::Frond => {
            r.share();
            life.choruses.push(chorus(r, ChorusKind::Ticks));
        }
        Biome::Lantern => {
            life.choruses.push(chorus(r, ChorusKind::Glass));
            if r.share() < 0.6 {
                life.choruses.push(chorus(r, ChorusKind::Glass));
            }
        }
        Biome::Floaters => {
            let n = 3 + (r.share() * 3.0) as usize;
            let mut p = [0.0; 5];
            for x in p.iter_mut().take(n.min(5)) {
                *x = between(r, (38.0, 110.0)).round();
            }
            life.drones.push(DroneOf::Bladders(p));
            let m = many(r, 2, 3);
            life.singers.push(singer(r, SongKind::Sigh, Class::Alien, Active::Always, m));
            let m = many(r, 2, 3);
            life.singers.push(singer(r, SongKind::Creak, Class::Alien, Active::Wind, m));
        }
        Biome::Spires => {
            let (base, n) = (between(r, (180.0, 420.0)), 3 + (r.share() * 3.0) as usize);
            life.drones.push(DroneOf::Pipes(chord(r, base, n), 35.0));
            life.singers.push(singer(r, SongKind::Clicks, Class::Alien, Active::Day, None));
            if r.share() < 0.8 {
                life.singers.push(singer(r, SongKind::Scrape, Class::Alien, Active::Day, None));
            }
        }
        b => earthly_life(b, variant, r, &mut life, richness, singer, chorus),
    }
    life
}
fn earthly_life(
    b: Biome,
    variant: Option<Variant>,
    r: &mut Stream,
    life: &mut Life,
    richness: f32,
    singer: impl Fn(&mut Stream, SongKind, Class, Active, Option<u32>) -> Singer,
    chorus: impl Fn(&mut Stream, ChorusKind) -> ChorusOf,
) {
    let Some(e) = earthly(b) else { return };
    let count = (between(r, (e.birds.0, e.birds.1 + 0.99)) * (0.6 + 0.4 * richness) - 0.4).round().max(1.0) as usize;
    for _ in 0..count {
        let k = e.songs[(r.share() * e.songs.len() as f64) as usize % e.songs.len()];
        life.singers.push(singer(r, k, Class::Bird, Active::Dawn, None));
    }
    for (k, odds) in e.night {
        if r.share() < f64::from(*odds) {
            life.singers.push(singer(r, *k, Class::Bird, if *k == SongKind::Churr { Active::Dusk } else { Active::Night }, None));
        }
    }
    for (k, odds) in e.insects {
        if r.share() < f64::from(*odds) {
            life.choruses.push(chorus(r, *k));
        }
    }
    let frogs = e.frogs + if variant == Some(Variant::Lakes) { 0.6 } else { 0.0 };
    if r.share() < f64::from(frogs) {
        life.choruses.push(chorus(r, ChorusKind::Frogs));
        if frogs >= 1.0 && r.share() < 0.5 {
            life.choruses.push(chorus(r, ChorusKind::Frogs));
        }
    }
    for (k, odds) in e.beasts {
        if r.share() < f64::from(*odds) {
            let when = match k {
                SongKind::Roar | SongKind::Howl | SongKind::Whoop => Active::Night,
                SongKind::Bugle => Active::Dawn,
                _ => Active::Dusk,
            };
            life.singers.push(singer(r, *k, Class::Beast, when, None));
        }
    }
    let bees = e.bees + if matches!(variant, Some(Variant::Flowers | Variant::Spring | Variant::Maquis)) { 0.6 } else { 0.0 };
    if r.share() < f64::from(bees) {
        life.drones.push(DroneOf::Bees(between(r, (180.0, 260.0)).round()));
    }
}

/// The moment, to life: the sun's height (°), whether it rises (none on a world locked to it), the season, the warmth (°C), the wind (m/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub sun: f32,
    pub rising: Option<bool>,
    pub season: Option<Season>,
    pub celsius: f32,
    pub wind: f32,
}
fn ramp(v: f32, lo: f32, hi: f32) -> f32 {
    ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
}
fn bell(v: f32, mid: f32, half: f32) -> f32 {
    (1.0 - ((v - mid) / half).powi(2)).max(0.0)
}
/// The time of day's part of an activity (0 to 1).
pub fn day_part(active: Active, sun: f32, rising: Option<bool>) -> f32 {
    let day = ramp(sun, -6.0, 6.0);
    let night = 1.0 - ramp(sun, -10.0, -2.0);
    match active {
        Active::Dawn => {
            let chorus = match rising {
                None => 0.0,
                Some(true) => bell(sun, 2.0, 9.0),
                Some(false) => 0.55 * bell(sun, 1.0, 7.0),
            };
            chorus.max(0.35 * day * (1.0 - 0.5 * ramp(sun, 40.0, 70.0))).clamp(0.0, 1.0)
        }
        Active::Day => ramp(sun, 0.0, 15.0),
        Active::Heat => ramp(sun, 12.0, 35.0),
        Active::Dusk => (night * 0.6).max(if rising == Some(false) { bell(sun, -4.0, 5.0) } else { 0.0 }).clamp(0.0, 1.0),
        Active::Night => night,
        Active::Always | Active::Wind => 1.0,
    }
}
fn season_part(class: Class, s: Option<Season>) -> f32 {
    let i = match s {
        Some(Season::Spring) => 0,
        Some(Season::Summer) => 1,
        Some(Season::Autumn) => 2,
        Some(Season::Winter) => 3,
        Some(Season::Wet) => 4,
        Some(Season::Dry) => 5,
        None => 6,
    };
    let row: [f32; 7] = match class {
        Class::Bird => [1.0, 0.7, 0.35, 0.12, 0.9, 0.5, 0.7],
        Class::Insect => [0.5, 1.0, 0.6, 0.0, 1.0, 0.6, 0.8],
        Class::Frog => [1.0, 0.7, 0.2, 0.0, 1.0, 0.15, 0.7],
        Class::Beast => [0.8, 0.7, 1.0, 0.6, 0.9, 0.8, 0.8],
        Class::Alien => [1.0, 1.0, 0.9, 0.7, 1.0, 0.9, 1.0],
        Class::Still => [1.0; 7],
    };
    row[i]
}
/// How active a creature is now (0 to 1): the time of day, the season, the warmth, the wind (no rain yet: the weather's).
pub fn activity(class: Class, active: Active, m: &Moment) -> f32 {
    if active == Active::Wind {
        return (m.wind / 12.0).clamp(0.0, 1.0) * season_part(Class::Alien, m.season);
    }
    let time = day_part(active, m.sun, m.rising);
    if class == Class::Still {
        return time;
    }
    let t = m.celsius;
    let warmth = match class {
        Class::Insect => ramp(t, 10.0, 15.0) * (1.0 - ramp(t, 42.0, 48.0)),
        Class::Frog => ramp(t, 6.0, 12.0),
        Class::Bird => ramp(t, -18.0, -2.0),
        Class::Beast => 1.0,
        _ => ramp(t, -10.0, 5.0),
    };
    let wind = match class {
        Class::Frog | Class::Beast => 1.0,
        Class::Insect => 1.0 - 0.85 * ramp(m.wind, 6.0, 14.0),
        _ => 1.0 - 0.85 * ramp(m.wind, 8.0, 18.0),
    };
    (time * season_part(class, m.season) * warmth * wind).clamp(0.0, 1.0)
}
/// How fast a chorus calls at a warmth against its pace at 20 °C: crickets by Dolbear's law, frogs a little, the rest not.
pub fn pace(w: Warmth, celsius: f32) -> f32 {
    match w {
        Warmth::Dolbear => ((7.0 * celsius - 30.0) / 110.0).clamp(0.35, 1.7),
        Warmth::Some => (1.0 + 0.03 * (celsius - 20.0)).clamp(0.7, 1.3),
        Warmth::None => 1.0,
    }
}
