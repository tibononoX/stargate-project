use std::f64::consts::PI;
use std::sync::Arc;

use base::stream::Stream;
use base::sums::{exp, pow, sin};

use super::{
    Front, Layers, Liquid, Odds, Weather, WeatherKind, WeatherKind::*, allowed, clamp01, climate_of, parts_of, smooth01, storm_power_under, swayed, system_ms, warmth_by_day,
};
use crate::calendar::{seasonal_temperature, tidal_heat, year_of};
use crate::environment::{Environment, normalized_gases, sun_clock};
use crate::giant::Eclipses;

const TAU: f64 = PI * 2.0;

/// What passes over goes in waves: their rounds in the slowest's, how great each is.
const WAVES: [(f64, f64); 4] = [(1.0, 1.0), (0.618, 0.62), (0.37, 0.38), (0.23, 0.22)];
/// What 20,000 draws of the waves' sum come to, at each 128th of them: it makes their sum even from 0 to 1. (Worked out once, by today's game: 80,000 sines.)
#[rustfmt::skip]
const KNOTS: [f64; 129] = [
    -2.20458697853304, -1.886869593884585, -1.7566847526792846, -1.6757357501816046, -1.6156397781621301, -1.5505918788585724, -1.4942040976063518, -1.4456997768685327,
    -1.3999724040251853, -1.3515815935383038, -1.298970924072652, -1.26147112046266, -1.2261405699648074, -1.193770726816607, -1.1608473636164085, -1.1303538964066224,
    -1.0966909011011732, -1.063925261691779, -1.0323537203385316, -1.0087790850629055, -0.9805872371909301, -0.9519036966241108, -0.9242038047560457, -0.9002227236690463,
    -0.8732925964864613, -0.848744876245024, -0.825804852625022, -0.8044865672221011, -0.7779718667105161, -0.7504847836263913, -0.7266681651853646, -0.698460031702979,
    -0.6759680880390985, -0.6538010901390798, -0.6268047732059085, -0.6061348966857713, -0.5859162453356606, -0.5625636973364131, -0.5395334309332338,
    -0.5155813190173351, -0.4938469347145312, -0.47388683482886884, -0.453338572848656, -0.43076508056429286, -0.40933128399916907, -0.38876926467045847,
    -0.3705851409576512, -0.3486229876492353, -0.3229945828939007, -0.3010169984752119, -0.2807738778719953, -0.26296226072599393, -0.24178890611234524,
    -0.22261999669337454, -0.20251965296914337, -0.1823986080929409, -0.1647648930459723, -0.14329894491527903, -0.12247804519423339, -0.10321238383282821,
    -0.08374090181008004, -0.061217450604793555, -0.037676305461591564, -0.020466973300222152, 0.0011535257606815619, 0.021362754485560603, 0.03928608167965612,
    0.060518600040916394, 0.07947145344762248, 0.09815385645356918, 0.11931576960651878, 0.13885276696760915, 0.15861800354980246, 0.17853437611415876,
    0.1960045030967646, 0.21582053066543783, 0.23766822535696136, 0.25852975534246947, 0.2801512545639226, 0.30078705215406165, 0.3193780434593787, 0.34054291566507344,
    0.36111400326743903, 0.3844372264424726, 0.4089957180545999, 0.4283756470416378, 0.44936080968818914, 0.473916521730398, 0.4970819817089624, 0.5173550038399733,
    0.5391042219397909, 0.560595705813133, 0.5817129499171432, 0.6042905594549838, 0.6261022380074367, 0.6508532890811669, 0.6760970039755407, 0.6996478355848127,
    0.7251362732834692, 0.7481227992424064, 0.7718283913744991, 0.7982349345104218, 0.8224350099759146, 0.8476394736585116, 0.8695939122927592, 0.8972548131955645,
    0.9212795236647257, 0.9470227083872022, 0.9745079262325081, 1.0010055642100526, 1.0308419777347309, 1.0584783305832253, 1.0877550331326822, 1.121345518580538,
    1.1516519405665167, 1.1871456461206868, 1.2247948852356942, 1.266779627864038, 1.2982822348322502, 1.3411355256930526, 1.3813797442576885, 1.4330847329173337,
    1.4792988984326805, 1.5299727331550563, 1.5929413627172093, 1.6701650374983805, 1.7538868458044672, 1.8877535979026674, 2.179635457644964,
];

fn evenly(x: f64) -> f64 {
    let last = KNOTS.len() - 1;
    if x <= KNOTS[0] {
        return 0.0;
    }
    if x >= KNOTS[last] {
        return 1.0;
    }
    let lo = KNOTS.partition_point(|k| *k <= x) - 1;
    let wide = KNOTS[lo + 1] - KNOTS[lo];
    (lo as f64 + (x - KNOTS[lo]) / if wide == 0.0 { 1.0 } else { wide }) / last as f64
}

/// One of a planet's signals, even from 0 to 1 over time.
#[derive(Clone, Copy, Debug)]
struct Waves {
    periods: [f64; 4],
    phases: [f64; 4],
}
impl Waves {
    fn of(seed: u32, salt: u32) -> Waves {
        let mut random = Stream::new(seed, salt);
        let periods = WAVES.map(|(period, _)| period * (0.85 + random.share() * 0.3));
        Waves { periods, phases: WAVES.map(|_| random.share() * TAU) }
    }
    /// `t`: in the slowest's rounds.
    fn at(&self, t: f64) -> f64 {
        evenly((0..4).fold(0.0, |sum, i| sum + WAVES[i].1 * sin((TAU * t) / self.periods[i] + self.phases[i])))
    }
}

/// Round an hour of the day.
fn hour_bell(hour: f64, mid: f64, width: f64) -> f64 {
    let d = ((hour - mid) % 24.0 + 36.0) % 24.0 - 12.0;
    exp(-(d * d) / (2.0 * width * width))
}
fn day_mean(f: impl Fn(f64) -> f64) -> f64 {
    (0..96).fold(0.0, |sum, i| sum + f(f64::from(i) / 4.0)) / 96.0
}
/// How a day goes at a planet's pace: nothing of it passes in under five real minutes. Each but the afternoon is 1 on average.
#[derive(Clone, Copy, Debug)]
struct Rhythm {
    /// How wide each is, hours.
    afternoon: f64,
    dawn: f64,
    evening: f64,
    /// The means of `afternoon`, `fog`, `mist`, `dust`, `flashes`.
    means: [f64; 5],
}
impl Rhythm {
    fn of(day_minutes: f64) -> Rhythm {
        let least = (5.0 / day_minutes) * 24.0;
        let mut r = Rhythm { afternoon: 2.5f64.max(least), dawn: 1.6f64.max(least), evening: 3f64.max(least), means: [1.0; 5] };
        r.means = [day_mean(|h| r.afternoon(h)), day_mean(|h| r.fog(h)), day_mean(|h| r.mist(h)), day_mean(|h| r.dust(h)), day_mean(|h| r.flashes(h))];
        r
    }
    fn afternoon(&self, h: f64) -> f64 {
        hour_bell(h, 15.0, self.afternoon)
    }
    fn dawn(&self, h: f64) -> f64 {
        hour_bell(h, 6.0, self.dawn)
    }
    fn fog(&self, h: f64) -> f64 {
        (1.0 + 2.2 * self.dawn(h) - 0.7 * self.afternoon(h)) / self.means[1]
    }
    fn mist(&self, h: f64) -> f64 {
        (1.0 + 1.5 * self.dawn(h)) / self.means[2]
    }
    fn dust(&self, h: f64) -> f64 {
        (0.5 + 1.5 * self.afternoon(h)) / self.means[3]
    }
    fn flashes(&self, h: f64) -> f64 {
        (0.35 + 1.3 * hour_bell(h, 17.0, self.evening)) / self.means[4]
    }
}

/// Fair weather's others, the first the one that names it, with their own streams' numbers.
const OVERLAYS: [(WeatherKind, u32); 4] = [(Ash, 67), (Dust, 66), (Fog, 65), (Mist, 68)];

/// What a planet's weather is worked out from, the same at every moment.
#[derive(Clone)]
pub struct Skies {
    env: Environment,
    seed: u32,
    /// `storm_power`.
    pub power: f64,
    heat: f64,
    methane: bool,
    eclipses: Option<Arc<Eclipses>>,
    rhythm: Rhythm,
    severity: Waves,
    overlays: [Waves; 4],
}
/// What it is drawn from for a while: its season's.
#[derive(Clone, Copy, Debug)]
struct Context {
    odds: Odds,
    /// °C.
    mean: f64,
    /// ms.
    base: f64,
    /// How severe each begins: few, scattered, cloudy, rain, storm.
    edges: [f64; 5],
    /// The share of the fair time each overlay takes.
    shares: [f64; 4],
    /// How readily a day's heat builds storms.
    instability: f64,
    methane: bool,
}
/// How severe a moment is, and what its sky comes to of that alone.
struct Course {
    e: f64,
    rising: f64,
    falling: f64,
    onset: f64,
    falls: f64,
}
/// How much there is of each overlay.
struct Amounts([f64; 4]);

/// A line through points, x rising.
fn through(points: &[(f64, f64)], x: f64) -> f64 {
    if x <= points[0].0 {
        return points[0].1;
    }
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if x <= x1 {
            return if x1 - x0 < 1e-9 { y1 } else { y0 + ((y1 - y0) * (x - x0)) / (x1 - x0) };
        }
    }
    points[points.len() - 1].1
}

/// How often the weather is worked out, ms: between, it is drawn through four of these.
const EVERY: f64 = 30_000.0;

impl Skies {
    /// `gravity`: its world's, Earth's = 1.
    pub fn of(env: &Environment, seed: u32, gravity: f64) -> Skies {
        let x = normalized_gases(&env.atmosphere);
        Skies {
            seed,
            power: storm_power_under(env, seed, gravity),
            heat: tidal_heat(env, seed),
            methane: x.ch4 > 0.01,
            eclipses: Eclipses::of(env, seed).map(Arc::new),
            rhythm: Rhythm::of(env.day.minutes),
            severity: Waves::of(seed, 64),
            overlays: OVERLAYS.map(|(_, salt)| Waves::of(seed, salt)),
            // (Its year told, so that it is not worked out again at each moment.)
            env: Environment { year: Some(year_of(env, seed)), ..env.clone() },
        }
    }
    fn eclipse(&self, now: f64) -> f64 {
        self.eclipses.as_ref().map_or(0.0, |e| e.at(now))
    }
    /// How far a giant's shadow has cooled the air, 0 to 1: that of the last minutes.
    fn eclipse_chill(&self, now: f64) -> f64 {
        if self.eclipses.is_none() {
            return 0.0;
        }
        let (mut sum, mut weights) = (0.0, 0.0);
        for i in 0..16 {
            let i = f64::from(i);
            let w = (1.0 - exp(-(i + 0.5) / 2.0)) * exp(-i / 5.0);
            sum += w * self.eclipse(now - i * 15_000.0);
            weights += w;
        }
        sum / weights
    }
    /// How much a storm flashes against its mean, by the hour and the warmth (°C).
    pub fn lightning_drive(&self, hour: f64, temperature: f64) -> f64 {
        self.rhythm.flashes(hour) * (0.35 + 0.65 * smooth01(temperature / 22.0))
    }

    fn context(&self, now: f64) -> Context {
        let odds = climate_of(&self.env, Some(self.seed), Some(now), self.heat);
        let light = odds.of(Rain) + odds.of(Snow);
        let heavy = odds.of(Storm) + odds.of(Blizzard);
        let fair = 1e-6f64.max(1.0 - light - heavy);
        let mut before = 1.0;
        let shares = OVERLAYS.map(|(kind, _)| {
            let q = 0.95f64.min(odds.of(kind) / 1e-6f64.max(fair * before));
            before *= 1.0 - q;
            q
        });
        let spread = 1.0 / 1e-6f64.max(before);
        let mut sum = 0.0;
        let edges = [odds.of(Clear) * spread, odds.of(Few) * spread, odds.of(Scattered) * spread, odds.of(Cloudy) * spread, light].map(|wide| {
            sum = 1f64.min(sum + wide);
            sum
        });
        let mean = seasonal_temperature(&self.env, self.seed, Some(now));
        Context {
            odds,
            mean,
            base: system_ms(&self.env),
            edges,
            shares,
            instability: clamp01((mean - 8.0) / 18.0) * clamp01((light + heavy) * 3.0),
            methane: self.methane && mean < -150.0,
        }
    }

    fn course(&self, c: &Context, t: f64, hour: f64, full: bool) -> Course {
        let conv = 0.12 * c.instability * (self.rhythm.afternoon(hour) / self.rhythm.means[0] - 1.0);
        let severity = |t: f64| clamp01(self.severity.at(t) + conv);
        let e = severity(t);
        let [.., e4, e5] = c.edges;
        let de = if full { (severity(t + 0.012) - severity(t - 0.012)) / 0.024 } else { 0.0 };
        let onset = e4.min(e5 - 0.05);
        let falls = if e < onset {
            0.0
        } else if e < e5 {
            0.78 * smooth01((e - onset) / (e5 - onset))
        } else {
            0.78 + 0.22 * smooth01((e - e5) / 1e-6f64.max(0.5 * (1.0 - e5)))
        };
        Course { e, rising: clamp01(de / 2.5), falling: clamp01(-de / 2.5), onset, falls }
    }
    /// Each as much as its own dice say, none in the wet.
    fn amounts(&self, c: &Context, course: &Course, t: f64, hour: f64, chill: f64) -> Amounts {
        let nonwet = 1.0 - smooth01((course.e - course.onset + 0.07) / 0.07);
        let hours = [1.0, self.rhythm.dust(hour), self.rhythm.fog(hour) * (1.0 + 4.0 * chill), self.rhythm.mist(hour)];
        Amounts(std::array::from_fn(|k| {
            let q = c.shares[k];
            if q > 0.0 { smooth01((q * hours[k] - self.overlays[k].at(t * 1.7)) / 0.12) * nonwet } else { 0.0 }
        }))
    }

    /// `full`: its layers and its front too, its shadows' chill.
    fn sky_at(&self, now: f64, c: &Context, full: bool) -> Weather {
        let env = &self.env;
        let (phase, sun) = sun_clock(env, self.seed, now);
        let t = now / c.base;
        let course = self.course(c, t, phase * 24.0, full);
        let Course { e, rising, falling, onset, falls } = course;
        let [e1, e2, e3, e4, e5] = c.edges;
        let closing = [(0.0, 0.0), (e1, 0.1), (e2, 0.33), (e3, 0.62), (e4, 0.88), (e5, 1.0), (1.0, 1.0)];
        let sky_cover = through(&closing, e).max(0.97 * smooth01((e - onset + 0.06) / 0.07));
        let struck = if e < e5 { 0.0 } else { smooth01((e - e5) / 0.01f64.max(0.4 * (1.0 - e5))) };
        let sky_dark = if e < e3 {
            0.0
        } else if e < e4 {
            0.25 * ((e - e3) / 1e-6f64.max(e4 - e3))
        } else {
            0.25 + 0.65 * ((e - e4) / 1e-6f64.max(1.0 - e4))
        };
        let sky_wind = 0.12 + 0.25 * rising.max(falling) + 0.3 * falls + 0.35 * struck;
        let chill = if full { self.eclipse_chill(now) } else { 0.0 };
        let sunlit = 0.3 + 0.7 * smooth01((sun.altitude + 4.0) / 8.0);
        let by_day = warmth_by_day(env, c.mean, sun.altitude);
        let open = c.mean + (by_day - c.mean) * (1.0 - 0.45 * sky_cover * sky_cover) - 7.0 * chill * sunlit;
        let amounts = self.amounts(c, &course, t, phase * 24.0, chill);
        let Amounts([ash, dust, fog, mist]) = amounts;
        let temperature = open - falls * (0.1 + 0.16 * struck) * 0f64.max(open - 6.0);
        let white = if c.methane { 0.0 } else { smooth01((1.5 - temperature) / 3.0) };
        let (kind, can_fall) = self.named_sky(c, e, white, temperature, &amounts);
        let precip = if can_fall { falls } else { 0.0 };
        let flashes = struck * ((1.0 - white * 0.9) * self.lightning_drive(phase * 24.0, temperature));
        let lightning = clamp01(flashes);
        let layers = if full { self.layers(c, &course, flashes, &amounts, temperature, phase * 24.0) } else { Layers::default() };
        let stormy = clamp01(10.0 * (c.odds.of(Storm) + c.odds.of(Blizzard))) * smooth01(c.instability * 2.0);
        let anvil = if full { smooth01(1.6 * falling) * smooth01((e - e2) / 0.01f64.max(e3 - e2)) * stormy } else { 0.0 };
        let front = match () {
            _ if full && rising > 0.25 && e > e2 && e < e5 => Some(Front::Warm),
            _ if full && falling > 0.3 && e > e3 => Some(Front::Cold),
            _ => None,
        };
        let mixed = if white > 0.05 && white < 0.95 { 1.0 } else { 0.0 };
        Weather {
            kind,
            liquid: if c.methane { Liquid::Methane } else { Liquid::Water },
            cover: clamp01(sky_cover.max(0.55 * ash).max(0.35 * fog).max(0.2 * mist)),
            rain: clamp01(precip * (1.0 - white)),
            snow: clamp01(precip * white),
            fog: clamp01((0.12 * falls).max(0.9 * fog).max(0.75 * mist)),
            dust: clamp01(dust * (0.5 + 0.5 * dust)),
            ash: clamp01(ash * (0.4 + 0.6 * ash)),
            wind: clamp01((sky_wind * (1.0 - 0.6 * (fog + mist))).max((0.6 + 0.4 * dust) * dust)),
            dark: clamp01(sky_dark.max(0.35 * ash)),
            lightning,
            sleet: clamp01(precip * (1.0 - (2.0 * white - 1.0).abs()) * mixed),
            hail: clamp01((lightning * pow(self.power, 0.3) - 0.6) * 2.5) * smooth01((open - 8.0) / 3.0) * (1.0 - smooth01((open - 28.0) / 12.0)) * (1.0 - white),
            temperature,
            eclipse: if full { self.eclipse(now) } else { 0.0 },
            front,
            layers,
            anvil: clamp01(anvil),
            power: self.power,
        }
    }

    /// Its name, and whether what it names can fall.
    fn named_sky(&self, c: &Context, e: f64, white: f64, temperature: f64, Amounts(amounts): &Amounts) -> (WeatherKind, bool) {
        let [e1, e2, e3, e4, e5] = c.edges;
        let sky = match () {
            _ if e >= e5 => [Storm, Blizzard][usize::from(white > 0.5)],
            _ if e >= e4 => [Rain, Snow][usize::from(white > 0.5)],
            _ if e >= e3 => Cloudy,
            _ if e >= e2 => Scattered,
            _ if e >= e1 => Few,
            _ => Clear,
        };
        let can = |kind: WeatherKind| allowed(kind, &self.env, temperature, self.heat);
        let kind = can(sky);
        let can_fall = kind != Cloudy || sky == Cloudy;
        if !matches!(kind, Clear | Few | Scattered | Cloudy) {
            return (kind, can_fall);
        }
        let top = OVERLAYS.iter().zip(amounts).find(|(_, amount)| **amount > 0.5).map(|((top, _), _)| *top);
        (top.filter(|top| can(*top) == *top).unwrap_or(kind), can_fall)
    }

    fn layers(&self, c: &Context, course: &Course, lightning: f64, Amounts([_, _, fog, _]): &Amounts, temperature: f64, hour: f64) -> Layers {
        let Course { e, rising, falling, onset, .. } = *course;
        let [e1, e2, e3, e4, _] = c.edges;
        let veil = 0.35 * smooth01((e - e2) / 0.01f64.max(e4 - e2)) * (1.0 - smooth01((e - e4) / 0.1));
        let deck = smooth01((e - e3) / 0.01f64.max(e4 - e3)).max(smooth01((e - onset + 0.06) / 0.07));
        let heaped = c.instability * self.rhythm.afternoon(hour) * (0.3 + 0.7 * smooth01((e - e1 + 0.1) / 0.2)) * (1.0 - smooth01((e - e4) / 0.05));
        let behind = 0.5 * falling * smooth01((e - e3 + 0.06) / 0.12) * smooth01((temperature + 4.0) / 12.0);
        Layers {
            high: clamp01(0.08 * smooth01((e - e1 * 0.5) / 0.05) + 0.85 * rising * exp(-pow(e - e3, 2.0) / 0.06) + veil),
            mid: clamp01(0.85 * smooth01((e - e2) / 0.01f64.max(e4 - e2)) + 0.1 * rising),
            low: clamp01(deck + 0.4 * fog),
            convective: clamp01(heaped + lightning + behind),
        }
    }

    /// One asked for, at a middling strength.
    pub fn shown(&self, kind: WeatherKind, now: f64) -> Weather {
        let temperature = seasonal_temperature(&self.env, self.seed, Some(now));
        let p = parts_of(kind, 0.6);
        let heaped = if p.cover > 0.2 && p.cover < 0.6 { 0.4 } else { 0.0 };
        Weather {
            kind,
            liquid: if self.methane && temperature < -150.0 { Liquid::Methane } else { Liquid::Water },
            cover: p.cover,
            rain: p.rain,
            snow: p.snow,
            fog: p.fog,
            dust: p.dust,
            ash: p.ash,
            wind: p.wind,
            dark: p.dark,
            lightning: p.lightning,
            sleet: 0.0,
            hail: 0.0,
            temperature,
            eclipse: 0.0,
            front: None,
            layers: Layers {
                high: clamp01(0.1 + p.cover * 0.3),
                mid: clamp01((p.cover - 0.3) * 1.2),
                low: clamp01((p.cover - 0.6) * 2.5),
                convective: clamp01(p.lightning + heaped),
            },
            anvil: 0.0,
            power: self.power,
        }
    }

    /// The half minute a moment is in.
    pub fn half_minute(now: f64) -> f64 {
        (now / EVERY).floor()
    }
    /// The weather worked out at the `k`th half minute.
    pub fn worked_out(&self, k: f64) -> Weather {
        self.sky_at(k * EVERY, &self.context(k * EVERY), true)
    }
    /// At `now`, ms.
    pub fn at(&self, now: f64) -> Weather {
        let k = Skies::half_minute(now);
        self.between(&[-1.0, 0.0, 1.0, 2.0].map(|i| self.worked_out(k + i)), now)
    }
    /// The same, those worked out known, from the half minute before: for who asks at each frame and keeps them.
    pub fn between(&self, round: &[Weather; 4], now: f64) -> Weather {
        let u = now / EVERY - Skies::half_minute(now);
        let weights =
            [pow(1.0 - u, 3.0) / 6.0, (3.0 * pow(u, 3.0) - 6.0 * pow(u, 2.0) + 4.0) / 6.0, (-3.0 * pow(u, 3.0) + 3.0 * pow(u, 2.0) + 3.0 * u + 1.0) / 6.0, pow(u, 3.0) / 6.0];
        let mixed = |of: fn(&Weather) -> f64| round.iter().zip(weights).fold(0.0, |sum, (w, weight)| sum + weight * of(w));
        let nearest = round[if u < 0.5 { 1 } else { 2 }];
        let gust = swayed(now, self.seed);
        let rain = mixed(|w| w.rain) * gust;
        let snow = mixed(|w| w.snow) * gust;
        Weather {
            kind: named(nearest.kind, rain, snow),
            cover: mixed(|w| w.cover),
            rain,
            snow,
            fog: mixed(|w| w.fog),
            dust: mixed(|w| w.dust),
            ash: mixed(|w| w.ash),
            wind: mixed(|w| w.wind),
            dark: mixed(|w| w.dark),
            lightning: mixed(|w| w.lightning),
            sleet: mixed(|w| w.sleet),
            hail: mixed(|w| w.hail),
            temperature: mixed(|w| w.temperature),
            eclipse: self.eclipse(now),
            layers: Layers { high: mixed(|w| w.layers.high), mid: mixed(|w| w.layers.mid), low: mixed(|w| w.layers.low), convective: mixed(|w| w.layers.convective) },
            anvil: mixed(|w| w.anvil),
            ..nearest
        }
    }
    /// For what follows its course a few days round a moment.
    pub fn round(&self, now: f64) -> Round {
        Round { context: self.context(now), skies: self.clone() }
    }
}

/// The weather round a moment, without its clouds' layers, its fronts, its eclipse.
pub struct Round {
    skies: Skies,
    context: Context,
}
impl Round {
    pub fn at(&self, t: f64) -> Weather {
        let w = self.skies.sky_at(t, &self.context, false);
        Weather { rain: 0.9 * w.rain, snow: 0.9 * w.snow, eclipse: self.skies.eclipse(t), ..w }
    }
}

/// By what falls: none falls unnamed, none is named that does not fall.
fn named(kind: WeatherKind, rain: f64, snow: f64) -> WeatherKind {
    let wet = matches!(kind, Rain | Snow | Storm | Blizzard);
    match rain + snow {
        all if all < 0.03 => [kind, Cloudy][usize::from(wet)],
        all if !wet && all > 0.08 => [Rain, Snow][usize::from(snow > rain)],
        _ => kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knots_are_the_waves_sums() {
        let mut random = Stream::new(1, 63);
        let mut sums: Vec<f64> = (0..20_000).map(|_| WAVES.iter().fold(0.0, |sum, (_, great)| sum + great * sin(random.share() * TAU))).collect();
        sums.sort_by(f64::total_cmp);
        for (i, knot) in KNOTS.iter().enumerate() {
            let k = base::sums::round((i as f64 / 128.0) * 19_999.0) as usize;
            assert!((sums[k] - knot).abs() < 1e-14, "{i}: {} and {knot}", sums[k]);
        }
    }
}
