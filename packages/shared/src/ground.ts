// What lies on the ground and what becomes of it: the wet, the puddles and their ice, the snow, the hail, the floods.
// All of it from the heat and the water the ground trades with the sky and the air (the owner, 2026-12-06: hail should
// "melt gradually depending on surrounding factors (sun visible, energy received, pressure...), same for water getting
// frozen or liquid or evaporated"): the sunlight that gets through the air and the clouds, the sky's own warmth (a clear
// night lets the ground freeze, an overcast keeps it), the warmth the wind brings, the rain's. Where that comes to more
// than what keeps ice at its melting point, ice melts; to less, water freezes. Water dries into a dry, warm, moving or
// thin air, boils away where the air is too thin for its warmth, and soaks into the ground.
// Its hours are the planet's: eight to a spell of weather (weather.ts `spellMs`: a third of its day), so a hailstorm's
// stones are gone in the hours they take on Earth, minutes of the game's. From the seed and the server's time alone, as
// the weather is: every player sees the same ground. Pure.
import { normalizedGases, skyClock, type Environment, type Season } from './environment.js';
import { seasonalTemperature, seasonTurn } from './calendar.js';
import { vapourHeld } from './limits.js';
import { letsWaterStand, partsOf, rainRate, spellMs, stormPower, tearsWater, weatherRound, windSpeed, type Weather, type WeatherKind } from './weather.js';

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const smooth01 = (v: number) => {
  const x = clamp01(v);
  return x * x * (3 - 2 * x);
};
const step = (value: number, target: number, dt: number, tau: number) => target + (value - target) * Math.exp(-dt / tau);

/**
 * What lies on the ground, each 0 to 1:
 * - `wet` (0 dry, 1 soaked: darker, glossy) darkens within a minute or so of rain, and dries as the air takes it;
 * - `puddles` fill under steady rain, and from what melts; they soak away (at once in sand, never in a swamp) and dry;
 * - `ice`: how much of that water is frozen, from its shores in;
 * - `snow` as deep as has fallen and not melted (1: some 30 cm); `hail` too (1: a layer of stones);
 * - `flood` (rare, the owner's request): once the rain has filled the puddles, rain as heavy as a storm's goes on to
 *   flood the ground, slowly, over spells of it in a row (a short storm does not); it soaks away within a spell or so
 *   once the downpour eases; sand hardly floods, a swamp most easily;
 * - `blown`: a hurricane's gusts have blown the puddles away (the owner's rule, 2026-12-06), and none can fill until the
 *   wind has calmed down; then only as it rains again. (A flood is too deep to go, ice is fast.) `filled`: the puddles
 *   there would be without that wind.
 */
export type Ground = { wet: number; puddles: number; ice: number; snow: number; hail: number; flood: number; filled: number; blown: boolean };

export const BARE_GROUND: Ground = { wet: 0, puddles: 0, ice: 0, snow: 0, hail: 0, flood: 0, filled: 0, blown: false };

/** How much water each holds when full, mm: the soil's skin, a puddle, a snow cover, a layer of hail. */
const FULL = { wet: 4, puddles: 10, snow: 30, hail: 18 };
/** Hours of the planet's in a spell. */
const HOURS = 8;

type Falls = Pick<Weather, 'rain' | 'snow' | 'fog' | 'wind'>;
/** The moment as the ground meets it: the weather, and the sunlight on it (W/m², `sunlightOn`). */
export type GroundMoment = Falls & Pick<Weather, 'hail' | 'temperature' | 'power'> & Partial<Pick<Weather, 'cover' | 'lightning' | 'dust' | 'ash' | 'eclipse' | 'liquid'>> & { sunlight?: number };

/**
 * The sunlight on level ground, W/m²: the star's, by how high it stands (degrees), what its air's own depth, haze and
 * dust let through, the clouds (a whole overcast takes three quarters: Kasten and Czeplak), the fog and what blows or
 * falls in the air, an eclipse.
 */
export function sunlightOn(env: Environment, w: Partial<Pick<Weather, 'cover' | 'fog' | 'dust' | 'ash' | 'eclipse'>>, altitude: number): number {
  const up = Math.sin((altitude * Math.PI) / 180);
  if (up <= 0) return 0;
  const air = env.atmosphere;
  const depth = 0.3 * Math.min(90, air.pressure) ** 0.6 + 0.9 * air.dust + 0.7 * air.haze + 1.5 * (w.dust ?? 0) + 1.5 * (w.ash ?? 0) + 0.8 * (w.fog ?? 0);
  const through = 0.2 + 0.8 * Math.exp(-depth / (up + 0.15));
  return 1250 * env.star.insolation * up * through * (1 - 0.75 * clamp01(w.cover ?? 0) ** 3.4) * (1 - clamp01(w.eclipse ?? 0));
}

const STEFAN = 5.67e-8;
const MELTING = 273.15;

/**
 * What the ground trades at a moment. The heat that reaches melting ice (W/m²: above 0 it melts, below 0 water
 * freezes) on the snow (which sends most of the sunlight back), on hail, on a puddle's ice and on its open water; how
 * fast open water dries and ice wastes into the air (mm an hour).
 */
export function groundHeat(env: Environment, m: GroundMoment): { snow: number; hail: number; ice: number; water: number; dries: number; wastes: number } {
  const p = Math.max(0.003, env.atmosphere.pressure);
  const sun = m.sunlight ?? 0;
  // (What hail falls through, and the stones themselves, chill the air they land in.)
  const t = m.temperature - 8 * m.hail;
  const kelvin = Math.max(30, t + MELTING);
  const speed = windSpeed(m.wind, m.power);
  // The air's warmth: what the wind brings, the more the denser it is; the soil's about the same.
  const moved = (5 + 3.8 * speed) * Math.min(4, p ** 0.8);
  // The sky's own warmth against what the ground gives off: little from a clear or a thin one, nearly as much from clouds.
  const cloud = Math.max(m.cover ?? 0, m.fog, clamp01(4 * (m.rain + m.snow)));
  const sky = STEFAN * (clamp01(p / 0.3) * (0.7 + 0.27 * cloud) * kelvin ** 4 - MELTING ** 4);
  // A warm rain's (a third of it: much runs off between the stones).
  const rain = rainRate({ rain: m.rain, snow: m.snow, lightning: m.lightning ?? 0, power: m.power }) * (m.rain / Math.max(0.01, m.rain + m.snow));
  const rained = 0.35 * Math.max(0, t) * rain * (4186 / 3600);
  const warm = sky + (moved + 8) * t + rained;
  // Drying: what the air could still take, as the wind carries it off (the psychrometric law: a thin air takes more),
  // and the sun's part; boiling, once the water's own vapour would lift the air.
  const holds = vapourHeld('h2o', kelvin);
  const damp = Math.max(clamp01((p * normalizedGases(env.atmosphere).h2o) / holds), 0.97 * clamp01(4 * (m.rain + m.snow)), 0.95 * m.fog);
  const taken = (moved * holds * (1 - damp)) / (0.00066 * p);
  const boils = t > 0 ? 4000 * smooth01((holds / p - 0.8) / 0.3) : 0;
  return {
    snow: 0.2 * sun + warm,
    hail: 0.55 * sun + warm,
    ice: 0.65 * sun + warm,
    water: 0.9 * sun + warm,
    dries: (taken + 0.45 * sun + boils) * (3600 / 2.5e6),
    wastes: (taken + 0.05 * sun) * (3600 / 2.83e6),
  };
}

/** What a watt a square metre melts in an hour, mm of water. */
const MELTS = 3600 / 334_000;

const sandy = (env: Environment) => env.biome === 'desert' || env.biome === 'beach' || env.biome === 'savanna';

/** What a weather that lasts makes of a place's ground: how wet, how full its puddles, whether it floods; how much soaks away (mm an hour), how much of what melts it keeps. */
function groundUnder(env: Environment, seed: number, w: Falls) {
  const swamp = env.biome === 'swamp';
  const drain = sandy(env) ? 0.35 : swamp ? 1.3 : 1;
  const floods = (sandy(env) ? 0.3 : swamp ? 1.3 : 1) * Math.min(2, Math.max(0.7, stormPower(env, seed) ** 0.5));
  return {
    soaks: sandy(env) ? 2 : swamp ? 0.02 : 0.15,
    keeps: Math.min(1, drain),
    wet: clamp01(w.rain * 1.4 + w.fog * 0.25),
    puddles: clamp01(((w.rain - 0.3) / 0.5) * drain),
    flood: clamp01(((w.rain - 0.8) / 0.2) * floods),
  };
}

/** How much of the ground a layer so deep covers: what melts of it goes by it (so its last patches go slowly, but go). */
const covers = (depth: number) => 0.06 + 0.94 * Math.min(1, 1.8 * depth);

/** A layer (0 to 1 of `full` mm) some hours later: what fell on it, less what melted and what wasted into the air or blew away (`settles`, a share an hour). */
function layerAfter(lying: number, fallen: number, heat: number, wastes: number, settles: number, hours: number, full: number): { lying: number; melted: number } {
  const had = Math.min(1, lying + fallen / full);
  const melted = Math.min(had, (Math.max(0, heat) * MELTS * hours * covers(had)) / full);
  const wasted = Math.min(had - melted, ((wastes * covers(had)) / full + settles * had) * hours);
  return { lying: had - melted - wasted, melted };
}

/** The ground `dt` later (in spells: `spellMs`) in a moment's weather: wetting is quick, drying slow. */
export function groundAfter(g: Ground, env: Environment, seed: number, m: GroundMoment, dt: number): Ground {
  const hours = HOURS * dt;
  const goal = groundUnder(env, seed, m);
  // (A Titan's methane neither freezes nor dries fast there.)
  const heat = m.liquid === 'methane' ? { snow: 0, hail: 0, ice: 500, water: 500, dries: 0.15, wastes: 0 } : groundHeat(env, m);
  const rate = rainRate({ rain: m.rain, snow: m.snow, lightning: m.lightning ?? 0, power: m.power });
  // (Loose snow packs down and drifts off in the wind: in a frost a cover is thin again in a week or so.)
  const snow = layerAfter(g.snow, rate * (m.snow / Math.max(0.01, m.rain + m.snow)) * hours, heat.snow, heat.wastes, 0.01 + 0.05 * m.wind, hours, FULL.snow);
  const hail = layerAfter(g.hail, 20 * m.hail * m.power ** 0.4 * hours, heat.hail, heat.wastes, 0.004, hours, FULL.hail);
  const thawed = snow.melted * FULL.snow;
  const melted = hail.melted * FULL.hail;
  // The water in the puddles: what is open freezes or what is frozen melts, the thinner the sooner.
  const turns = heat.water - (heat.water - heat.ice) * g.ice;
  const ice = g.puddles + g.filled <= 0 ? smooth01(-m.temperature / 3) : clamp01(g.ice - (turns * MELTS * hours) / (FULL.puddles * Math.max(0.25, g.filled)));
  const blown = (tearsWater(m) && ice < 0.5) || (g.blown && !letsWaterStand(m));
  // Frozen ground takes no water.
  const soaks = goal.soaks * (1 - ice);
  const gone = ((heat.dries * (1 - ice) + heat.wastes * ice + soaks) * hours) / FULL.puddles;
  const water = (goal.keeps * (0.25 * thawed + 0.35 * melted)) / FULL.puddles;
  const fills = (puddles: number) => Math.max(0, Math.min(1, (goal.puddles > puddles ? step(puddles, goal.puddles, dt, 0.25) : Math.max(goal.puddles, puddles - gone)) + water));
  const filled = fills(g.filled);
  // (Soaked while much melts; the last of it wets little.)
  const wetGoal = Math.max(goal.wet, Math.min(0.9, 0.4 + snow.lying + hail.lying) * clamp01((thawed + melted) / Math.max(1e-6, hours) / 0.4));
  // Only once the rain has filled the puddles, and slowly; it drains faster than the puddles do.
  const floodGoal = goal.flood * clamp01((filled - 0.8) / 0.15);
  return {
    wet: wetGoal > g.wet ? step(g.wet, wetGoal, dt, 0.06) : Math.max(wetGoal, g.wet - ((heat.dries * (1 - ice) + heat.wastes * ice) * hours * (0.4 + g.wet)) / FULL.wet),
    puddles: blown ? 0 : fills(g.puddles),
    ice,
    snow: snow.lying,
    hail: hail.lying,
    flood: step(g.flood, floodGoal, dt, floodGoal > g.flood ? 2.5 : 0.8 * (1 + 12 * ice)),
    filled,
    blown,
  };
}

/** The ground followed step by step: `STEPS` a spell, from bare ground `BACK` spells ago where none was worked out since. */
const STEPS = 24;
const BACK = 10;
type Kept = { k: number; ground: Ground };
const KEPT = new WeakMap<Environment, Map<number, Kept[]>>();

/**
 * The ground now, from the weather since some three of the planet's days ago, followed step by step (so a short
 * hailstorm is never missed or counted twice: it was looked for at a few moments of the past, and blinked). Kept, so that
 * a page only follows what is new. `forced`: the editor's preview of a weather (soaked under rain, white under snow),
 * as it begins: its wind has blown nothing away yet, no flood (that takes spells of downpour).
 */
export function groundWetness(env: Environment, seed: number, now: number, forced?: WeatherKind): Ground {
  if (forced) {
    const parts = partsOf(forced, 0.6);
    const { wet, puddles } = groundUnder(env, seed, parts);
    return { ...BARE_GROUND, wet, puddles, filled: puddles, snow: clamp01(parts.snow * 1.2), ice: smooth01(-seasonalTemperature(env, seed, now) / 3) };
  }
  const span = spellMs(env) / STEPS;
  const last = Math.floor(now / span);
  const bySeed = KEPT.get(env) ?? new Map<number, Kept[]>();
  KEPT.set(env, bySeed);
  const kept = bySeed.get(seed) ?? [];
  // The latest one not after now (the viewer and the sound may ask for different moments in turn).
  const from = kept.filter((s) => s.k <= last && s.k > last - BACK * STEPS).sort((a, b) => b.k - a.k)[0] ?? { k: last - BACK * STEPS, ground: BARE_GROUND };
  const weather = weatherRound(env, seed, now);
  const moment = (t: number): GroundMoment => {
    const w = weather(t);
    return { ...w, sunlight: sunlightOn(env, w, skyClock(env, seed, t).sun.altitude) };
  };
  let g = from.ground;
  for (let k = from.k; k < last; k++) g = groundAfter(g, env, seed, moment((k + 0.5) * span), 1 / STEPS);
  bySeed.set(seed, [{ k: last, ground: g }, ...kept.filter((s) => s.k !== last && s !== from)].slice(0, 3));
  const rest = now / span - last;
  if (rest > 0) g = groundAfter(g, env, seed, moment((last + rest / 2) * span), rest / STEPS);
  // A cold winter lies white under whatever falls (only where it freezes: a jungle's winter is only cooler); a
  // spring thaw leaves its last patches where the winters are long.
  const mean = seasonalTemperature(env, seed, now);
  const turn = seasonTurn(env, seed, now);
  const lies = (season: Season | null) => (season === 'winter' ? 0.65 * clamp01((2 - mean) / 6) : season === 'spring' && (env.biome === 'taiga' || env.biome === 'tundra') && mean < 10 ? 0.22 : 0);
  const lying = (1 - turn.share) * lies(turn.from) + turn.share * lies(turn.to);
  const open = (v: number) => clamp01(v * (1 - lying));
  return { ...g, wet: clamp01(g.wet), puddles: open(g.puddles), snow: clamp01(Math.max(g.snow, lying)), flood: open(g.flood), filled: open(g.filled) };
}
