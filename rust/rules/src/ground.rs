use std::f64::consts::PI;

use base::sums::{exp, pow, sin};
use serde::Serialize;

use crate::calendar::{season_turn, seasonal_temperature};
use crate::environment::{Biome, Environment, Gas, Season, normalized_gases, sky_clock};
use crate::limits::vapour_held;
use crate::weather::{Liquid, Parts, Round, Skies, Weather, WeatherKind, clamp01, lets_water_stand, parts_of, rain_rate, smooth01, spell_ms, tears_water, wind_speed};

/// What lies on the ground, from 0 to 1 each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Ground {
    /// Dark and glossy.
    pub wet: f64,
    pub puddles: f64,
    /// The share of their water that is frozen.
    pub ice: f64,
    /// 1: some 30 cm.
    pub snow: f64,
    pub hail: f64,
    pub flood: f64,
    /// The puddles there would be, had no wind blown them away.
    pub filled: f64,
    pub blown: bool,
}

/// What each holds when full, mm of water.
const FULL_WET: f64 = 4.0;
const FULL_PUDDLES: f64 = 10.0;
const FULL_SNOW: f64 = 30.0;
const FULL_HAIL: f64 = 18.0;
/// The planet's, in a spell.
const HOURS: f64 = 8.0;

/// On level ground, W/m²; `altitude`: its star's, degrees.
pub fn sunlight_on(env: &Environment, w: &Weather, altitude: f64) -> f64 {
    let up = sin((altitude * PI) / 180.0);
    if up <= 0.0 {
        return 0.0;
    }
    let air = &env.atmosphere;
    let depth = 0.3 * pow(90f64.min(air.pressure), 0.6) + 0.9 * air.dust + 0.7 * air.haze + 1.5 * w.dust + 1.5 * w.ash + 0.8 * w.fog;
    let through = 0.2 + 0.8 * exp(-depth / (up + 0.15));
    1250.0 * env.star.insolation * up * through * (1.0 - 0.75 * pow(clamp01(w.cover), 3.4)) * (1.0 - clamp01(w.eclipse))
}

const STEFAN: f64 = 5.67e-8;
const MELTING: f64 = 273.15;

/// What reaches each, W/m² (over 0 it melts, under it water freezes); how fast open water dries and ice wastes, mm an hour.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Heat {
    pub snow: f64,
    pub hail: f64,
    pub ice: f64,
    pub water: f64,
    pub dries: f64,
    pub wastes: f64,
}
/// `sunlight`: W/m² (`sunlight_on`).
pub fn ground_heat(env: &Environment, m: &Weather, sunlight: f64) -> Heat {
    let p = 0.003f64.max(env.atmosphere.pressure);
    let t = m.temperature - 8.0 * m.hail;
    let kelvin = 30f64.max(t + MELTING);
    let speed = wind_speed(m.wind, m.power);
    let moved = (5.0 + 3.8 * speed) * 4f64.min(pow(p, 0.8));
    let falls = clamp01(4.0 * (m.rain + m.snow));
    let cloud = m.cover.max(m.fog).max(falls);
    let sky = STEFAN * (clamp01(p / 0.3) * (0.7 + 0.27 * cloud) * pow(kelvin, 4.0) - pow(MELTING, 4.0));
    let rain = rain_rate(m.rain, m.snow, m.lightning, m.power) * (m.rain / 0.01f64.max(m.rain + m.snow));
    let rained = 0.35 * 0f64.max(t) * rain * (4186.0 / 3600.0);
    let warm = sky + (moved + 8.0) * t + rained;
    let holds = vapour_held(Gas::H2o, kelvin);
    let damp = clamp01((p * normalized_gases(&env.atmosphere).h2o) / holds).max(0.97 * falls).max(0.95 * m.fog);
    let taken = (moved * holds * (1.0 - damp)) / (0.00066 * p);
    let boils = if t > 0.0 { 4000.0 * smooth01((holds / p - 0.8) / 0.3) } else { 0.0 };
    Heat {
        snow: 0.2 * sunlight + warm,
        hail: 0.55 * sunlight + warm,
        ice: 0.65 * sunlight + warm,
        water: 0.9 * sunlight + warm,
        dries: (taken + 0.45 * sunlight + boils) * (3600.0 / 2.5e6),
        wastes: (taken + 0.05 * sunlight) * (3600.0 / 2.83e6),
    }
}

/// What a watt a square metre melts in an hour, mm.
const MELTS: f64 = 3600.0 / 334_000.0;

/// What a weather that lasts makes of a ground: mm an hour that soak away, the share of what melts that it keeps.
struct Goal {
    soaks: f64,
    keeps: f64,
    wet: f64,
    puddles: f64,
    flood: f64,
}
fn ground_under(env: &Environment, power: f64, rain: f64, fog: f64) -> Goal {
    let (drain, floods, soaks) = match env.biome {
        Biome::Desert | Biome::Beach | Biome::Savanna => (0.35, 0.3, 2.0),
        Biome::Swamp => (1.3, 1.3, 0.02),
        _ => (1.0, 1.0, 0.15),
    };
    let floods = floods * 2f64.min(0.7f64.max(pow(power, 0.5)));
    Goal { soaks, keeps: 1f64.min(drain), wet: clamp01(rain * 1.4 + fog * 0.25), puddles: clamp01(((rain - 0.3) / 0.5) * drain), flood: clamp01(((rain - 0.8) / 0.2) * floods) }
}

fn step(value: f64, target: f64, dt: f64, tau: f64) -> f64 {
    target + (value - target) * exp(-dt / tau)
}

/// A layer of snow or hail some hours later, and what of it melted.
struct Layer {
    lying: f64,
    melted: f64,
}
/// `settles`: the share of it that blows away in an hour; `full`: mm.
fn layer_after(had: f64, heat: f64, wastes: f64, settles: f64, hours: f64, full: f64) -> Layer {
    let covers = 0.06 + 0.94 * 1f64.min(1.8 * had);
    let melted = had.min((0f64.max(heat) * MELTS * hours * covers) / full);
    let wasted = (had - melted).min(((wastes * covers) / full + settles * had) * hours);
    Layer { lying: had - melted - wasted, melted }
}

/// The ground `dt` spells later, in a moment's weather and sunlight (W/m²); `power`: its world's (`storm_power`).
pub fn ground_after(g: &Ground, env: &Environment, power: f64, m: &Weather, sunlight: f64, dt: f64) -> Ground {
    let hours = HOURS * dt;
    let goal = ground_under(env, power, m.rain, m.fog);
    let heat = match m.liquid {
        Liquid::Methane => Heat { snow: 0.0, hail: 0.0, ice: 500.0, water: 500.0, dries: 0.15, wastes: 0.0 },
        Liquid::Water => ground_heat(env, m, sunlight),
    };
    let rate = rain_rate(m.rain, m.snow, m.lightning, m.power);
    let snowed = rate * (m.snow / 0.01f64.max(m.rain + m.snow)) * hours;
    let hailed = 20.0 * m.hail * pow(m.power, 0.4) * hours;
    let snow = layer_after(1f64.min(g.snow + snowed / FULL_SNOW), heat.snow, heat.wastes, 0.01 + 0.05 * m.wind, hours, FULL_SNOW);
    let hail = layer_after(1f64.min(g.hail + hailed / FULL_HAIL), heat.hail, heat.wastes, 0.004, hours, FULL_HAIL);
    let (thawed, melted) = (snow.melted * FULL_SNOW, hail.melted * FULL_HAIL);
    let turns = heat.water - (heat.water - heat.ice) * g.ice;
    let ice = if g.puddles + g.filled <= 0.0 { smooth01(-m.temperature / 3.0) } else { clamp01(g.ice - (turns * MELTS * hours) / (FULL_PUDDLES * 0.25f64.max(g.filled))) };
    let blown = (tears_water(m.wind, m.power) && ice < 0.5) || (g.blown && !lets_water_stand(m.wind, m.power));
    let dries = heat.dries * (1.0 - ice) + heat.wastes * ice;
    let gone = ((dries + goal.soaks * (1.0 - ice)) * hours) / FULL_PUDDLES;
    let water = (goal.keeps * (0.25 * thawed + 0.35 * melted)) / FULL_PUDDLES;
    let fills = |puddles: f64| {
        let next = if goal.puddles > puddles { step(puddles, goal.puddles, dt, 0.25) } else { goal.puddles.max(puddles - gone) };
        0f64.max(1f64.min(next + water))
    };
    let filled = fills(g.filled);
    let wet_goal = goal.wet.max(0.9f64.min(0.4 + snow.lying + hail.lying) * clamp01((thawed + melted) / 1e-6f64.max(hours) / 0.4));
    let flood_goal = goal.flood * clamp01((filled - 0.8) / 0.15);
    Ground {
        wet: if wet_goal > g.wet { step(g.wet, wet_goal, dt, 0.06) } else { wet_goal.max(g.wet - (dries * hours * (0.4 + g.wet)) / FULL_WET) },
        puddles: if blown { 0.0 } else { fills(g.puddles) },
        ice,
        snow: snow.lying,
        hail: hail.lying,
        flood: step(g.flood, flood_goal, dt, if flood_goal > g.flood { 2.5 } else { 0.8 * (1.0 + 12.0 * ice) }),
        filled,
        blown,
    }
}

/// Steps a spell; how many spells back it begins, bare.
const STEPS: f64 = 24.0;
const BACK: f64 = 10.0;

/// The ground at the end of a step: who follows it keeps it, for the next time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    step: f64,
    ground: Ground,
}

/// The ground at `now` (ms), from what lay at a step before it, or from a bare one some three of its days ago; and what lies at the last step.
pub fn ground_since(env: &Environment, seed: u32, skies: &Skies, kept: Option<Lying>, now: f64) -> (Ground, Lying) {
    let span = spell_ms(env) / STEPS;
    let last = (now / span).floor();
    let first = last - BACK * STEPS;
    let from = kept.filter(|l| l.step <= last && l.step > first).unwrap_or(Lying { step: first, ground: Ground::default() });
    let round: Round = skies.round(now);
    let after = |g: &Ground, t: f64, dt: f64| {
        let w = round.at(t);
        ground_after(g, env, skies.power, &w, sunlight_on(env, &w, sky_clock(env, seed, t).sun.altitude), dt)
    };
    let mut lying = from;
    while lying.step < last {
        lying = Lying { step: lying.step + 1.0, ground: after(&lying.ground, (lying.step + 0.5) * span, 1.0 / STEPS) };
    }
    let rest = now / span - last;
    let g = if rest > 0.0 { after(&lying.ground, (last + rest / 2.0) * span, rest / STEPS) } else { lying.ground };
    (wintered(&g, env, seed, now), lying)
}
/// A cold winter lies white under whatever falls; a long one's last patches in its spring.
fn wintered(g: &Ground, env: &Environment, seed: u32, now: f64) -> Ground {
    let mean = seasonal_temperature(env, seed, Some(now));
    let turn = season_turn(env, seed, now);
    let lies = |season: Option<Season>| match season {
        Some(Season::Winter) => 0.65 * clamp01((2.0 - mean) / 6.0),
        Some(Season::Spring) if matches!(env.biome, Biome::Taiga | Biome::Tundra) && mean < 10.0 => 0.22,
        _ => 0.0,
    };
    let lying = (1.0 - turn.share) * lies(turn.from) + turn.share * lies(turn.to);
    let open = |v: f64| clamp01(v * (1.0 - lying));
    Ground { wet: clamp01(g.wet), puddles: open(g.puddles), snow: clamp01(g.snow.max(lying)), flood: open(g.flood), filled: open(g.filled), ..*g }
}

/// The ground at `now`, ms, all of it followed anew (240 steps): who asks again keeps a `Lying`. `forced`: that of a weather to be shown, as it begins.
pub fn ground_wetness(env: &Environment, seed: u32, now: f64, forced: Option<WeatherKind>) -> Ground {
    let skies = Skies::of(env, seed, crate::system::planet_body(env, seed).gravity);
    let Some(kind) = forced else { return ground_since(env, seed, &skies, None, now).0 };
    let Parts { rain, fog, snow, .. } = parts_of(kind, 0.6);
    let Goal { wet, puddles, .. } = ground_under(env, skies.power, rain, fog);
    let ice = smooth01(-seasonal_temperature(env, seed, Some(now)) / 3.0);
    Ground { wet, puddles, filled: puddles, snow: clamp01(snow * 1.2), ice, ..Ground::default() }
}
