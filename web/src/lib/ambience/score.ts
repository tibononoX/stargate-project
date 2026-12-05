// What plays on a planet at a moment (docs/SOUND_PLAN.md): the beds (the continuous layers and their levels) and
// the hits (one-off sounds at exact moments of server time). Pure: the mixer (engine.ts) plays what these return.
// The hits are drawn per slot of time from the seed, as lightningAt draws its flashes, so every player on a planet
// hears the same thunder after the same flash, and windows of time join with no gap and no double.
import { lightningAt, nextLightning, seededRandom, weatherAt, windAt, type Environment, type Weather, type WeatherKind, type Wind } from '@stargate/shared';
import { speedOfSound, type SoundWorld } from './world.ts';

/** The moment, as the soundscape hears it. */
export type Conditions = {
  /** The weather of the moment (shared weatherAt). */
  weather: Weather;
  /** The lightning's strength as the scene takes it (tenths, PlanetScene's useLightning), 0 where none is seen. */
  lightning: number;
  /** The ground (shared groundWetness): the snow lying on it, how wet it is, its puddles, 0 to 1. */
  snowCover: number;
  wet: number;
  puddles: number;
  /** The speed of sound in the air now (m/s). */
  speed: number;
  /** The wind at the gate (shared windAt: m/s, its gusts, its way), on the real clock (it blows in a frozen viewer too). */
  wind: Wind;
  /** The wind's speed 1.5 s on (m/s): the gust the trees upwind already hear. */
  windAhead: number;
  /** A storm the gate doesn't see, coming or going (shared weather before and after, or towering clouds), 0 to 1: far thunder. */
  farStorm: number;
  /** The rain's swing now, a factor on the weather's rain: showers come in bursts, a steady rain waves a little. */
  rainSwing: number;
};

/** The rain's swing: a smooth seeded wave over tens of seconds, wide in showers (`showery` 1), narrow in a steady rain. */
export function rainSwingAt(seed: number, now: number, showery: number): number {
  const random = seededRandom(seed, 229);
  const t = now / 1000;
  const wave = (period: number) => Math.sin((2 * Math.PI * t) / period + 2 * Math.PI * random());
  const n = 0.55 * wave(17 + 6 * random()) + 0.3 * wave(41 + 10 * random()) + 0.15 * wave(73 + 20 * random());
  return Math.min(1.9, Math.max(0.15, 1 + (0.12 + 0.5 * clamp01(showery)) * n));
}

export type ConditionOptions = {
  /** A weather forced (the viewer's kind), or one made by hand (the sound tuner's). */
  weather?: WeatherKind | Weather;
  /** The ground, from groundWetness (the caller takes it now and then: it replays the last spells' weather). */
  ground?: { snow: number; wet: number; puddles: number };
  farStorm?: number;
};

/** The conditions: the weather at `moment` (the planet's time, or the viewer's frozen one), the wind and swings at `now` (the real time). */
export function conditionsAt(world: SoundWorld, env: Environment, now: number, moment = now, options: ConditionOptions = {}): Conditions {
  const weather = typeof options.weather === 'object' ? options.weather : weatherAt(env, world.seed, moment, options.weather);
  // The scene sees no weather under the sea or in a cave (lib/realms.ts), nor in the gate room.
  const open = world.kind === 'open';
  const ground = open ? (options.ground ?? { snow: 0, wet: 0, puddles: 0 }) : { snow: 0, wet: 0, puddles: 0 };
  const showery = weather.layers.convective * 1.4 + (weather.front === 'cold' ? 0.4 : 0);
  return {
    weather,
    lightning: open ? Math.round(weather.lightning * 10) / 10 : 0,
    snowCover: ground.snow,
    wet: ground.wet,
    puddles: ground.puddles,
    speed: speedOfSound(env.atmosphere, weather.temperature),
    wind: windAt(env, world.seed, now, weather),
    windAhead: windAt(env, world.seed, now + 1500, weather).speed,
    farStorm: open ? clamp01(options.farStorm ?? 0) : 0,
    rainSwing: rainSwingAt(world.seed, now, showery),
  };
}

// ------------------------------------------------------------------------------------------ beds

export type BedVoice = 'wind' | 'rain' | 'drip' | 'hail' | 'drift' | 'ash' | 'roomTone' | 'hum';

/** A continuous layer: its voice, its level (0 to about 1, before the air's say and the ambience's volume), its figures. */
export type Bed = { id: string; voice: BedVoice; level: number; params: Record<string, number> };

/** Under this a bed is not heard (about -50 dB): its voice is not built, or is taken down. */
export const AUDIBLE = 0.003;

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/** A gale's mean wind (m/s): the wind's sound is measured against it. */
export const GALE = 22;

/** The wind's loudness from its speed (m/s): a light air faint, a gale loud (the noise of air past things grows steeply with its speed). */
export const windLevel = (speed: number) => Math.min(0.8, 0.03 + 0.6 * clamp01(speed / GALE) ** 1.5 + 0.1 * clamp01((speed - GALE) / 10));

/** The open air's beds: the wind, what falls, what drips, what the wind lifts. */
function openBeds(world: SoundWorld, c: Conditions): Bed[] {
  const w = c.weather;
  const { speed, mean, direction } = c.wind;
  const { ground, cover } = world;
  const beds: Bed[] = [
    {
      id: 'wind',
      voice: 'wind',
      level: windLevel(speed),
      params: {
        speed,
        ahead: c.windAhead,
        mean,
        // The side the gusts come from (the upwind side, -1 left to 1 right): the trees there hear them first.
        upwind: -Math.cos(direction),
        leaves: cover.leaves,
        needles: cover.needles,
        grass: cover.grass,
        open: cover.open,
        tone: cover.tone,
        edge1: cover.edges[0],
        edge2: cover.edges[1],
      },
    },
  ];
  const rain = clamp01(w.rain * c.rainSwing);
  if (rain > 0.005) {
    const methane = w.liquid === 'methane' ? 1 : 0;
    // The puddles the rain has made ring under it too.
    const water = Math.min(1, ground.water + 0.5 * c.puddles * (1 - ground.water));
    const scale = (1 - water) / (1 - ground.water || 1);
    beds.push({
      id: 'rain',
      voice: 'rain',
      level: 0.6 * rain ** 0.75 * (methane ? 0.8 : 1),
      params: {
        rain,
        gust: c.wind.gust,
        leaves: ground.leaves * scale,
        hard: ground.hard * scale,
        water,
        soft: ground.soft * scale,
        snow: c.snowCover,
        methane,
        sleet: w.rain > 0 ? clamp01(w.sleet / w.rain) : 0,
      },
    });
  }
  // Big drops from the leaves: under the rain, and after it while they are wet (and in a fog, a cloud forest's drip).
  const canopy = ground.leaves + 0.5 * cover.needles;
  const dripping = canopy * Math.max(rain > 0.005 ? 0.35 + 0.65 * rain : 0, 0.7 * c.wet * (rain > 0.005 ? 1 : 0.8), 0.35 * w.fog);
  if (dripping > 0.01) beds.push({ id: 'drip', voice: 'drip', level: 0.22 * dripping, params: { rate: dripping, wind: clamp01(speed / GALE) } });
  if (w.hail > 0.005) beds.push({ id: 'hail', voice: 'hail', level: 0.55 * w.hail ** 0.7, params: { hail: w.hail, leaves: ground.leaves, hard: ground.hard, water: ground.water, soft: ground.soft } });
  // What the wind lifts: sand and dust over a threshold of wind (about 5 m/s), or snow (falling or lying) in a strong one (about 10).
  const sand = world.grains === 'sand' ? w.dust * clamp01((speed - 5) / 10) : 0;
  const snow = Math.max(w.snow, c.snowCover, world.grains === 'snow' ? 0.6 : 0) * clamp01((speed - 10) / 9);
  const drift = Math.max(sand, snow);
  if (drift > 0.005) beds.push({ id: 'drift', voice: 'drift', level: 0.32 * drift ** 0.7, params: { snow: snow > sand ? 1 : 0, speed: clamp01(speed / GALE) } });
  if (w.ash > 0.01) beds.push({ id: 'ash', voice: 'ash', level: 0.16 * w.ash ** 0.8, params: { ash: w.ash } });
  return beds;
}

/** The SGC's gate room: the air handling's low rush, the mains' hum (60 Hz, the American grid) and a light's buzz. */
const GATE_ROOM: Bed[] = [
  { id: 'roomTone', voice: 'roomTone', level: 0.1, params: {} },
  { id: 'hum', voice: 'hum', level: 0.035, params: { mains: 60, buzz: 0.35 } },
];

/** The beds playing now. Under the sea and in a cave: none yet (docs/SOUND_PLAN.md, phase 4). */
export function bedsOf(world: SoundWorld, c: Conditions): Bed[] {
  if (world.air.level <= 0) return [];
  if (world.kind === 'gateRoom') return GATE_ROOM;
  if (world.kind === 'open') return openBeds(world, c);
  return [];
}

/**
 * What the air and the place do to everything: its loudness and the highs it lets through (the air's), the hush of
 * snow (falling and lying snow absorb: duller, a little quieter), the echo of the place.
 */
export function mixOf(world: SoundWorld, c: Conditions): { level: number; cutoff: number; hush: number } {
  const hush = world.kind === 'open' ? clamp01(Math.max(0.8 * c.weather.snow, c.snowCover)) : 0;
  return { level: world.air.level * (1 - 0.3 * hush), cutoff: Math.max(300, world.air.cutoff * (1 - 0.6 * hush)), hush };
}

// ------------------------------------------------------------------------------------------ hits

/** A thunder's figures, from its distance: the delay, the crack of a close one, its boom, the rumble's rolls, length and dullness. */
export type Thunder = {
  /** km */
  distance: number;
  /** s after the flash */
  delay: number;
  /** 0 to 1 */
  level: number;
  /** The crack's strength, 0 (beyond 2 km) to 1 (overhead): the tearing of the air along the channel. */
  crack: number;
  /** The boom's strength, 0 (beyond 6 km) to 1: the low thud of the nearest part of the channel. */
  boom: number;
  /** The rumble's length (s) and the highs it keeps (Hz). */
  duration: number;
  cutoff: number;
  /** Each roll of the rumble: when it starts (s), its peak (0 to 1), its rise and its decay (s). */
  rolls: { at: number; peak: number; rise: number; decay: number }[];
};

export type Hit =
  | { id: string; at: number; voice: 'thunder'; pan: number; thunder: Thunder }
  | { id: string; at: number; voice: 'clank' | 'door'; pan: number; level: number; pitch: number };

/** The farthest thunder heard (km): it carries about this far over the land, a rumble at the end. */
export const THUNDER_RANGE = 22;
/** How far back a flash can be and its thunder still to come (ms): the farthest over the slowest air. */
const THUNDER_LOOKBACK = 150_000;

/**
 * A thunder from its distance (km): its delay over the air's speed of sound, a tearing crack within about 2 km, a
 * boom within about 6, the rumble longer, softer and duller the farther it comes from (the highs die over distance;
 * the channel's far parts arrive later). `id`: its seed with the planet's, for its rolls.
 */
export function thunderOf(seed: number, id: number, distance: number, speed: number): Thunder {
  const random = seededRandom(Math.imul(seed, 7919) ^ Math.imul(id, 0x9e3779b1), 74);
  const d = Math.max(0.15, distance);
  const duration = Math.min(16, 2.5 + 0.6 * d + 2 * random());
  const count = 2 + Math.floor(random() * 3) + (d > 3 ? 1 : 0) + (d > 8 ? 1 : 0);
  const crack = clamp01((2 - d) / 1.7);
  const rolls = Array.from({ length: count }, (_, i) => ({
    at: i === 0 ? 0 : (0.08 + 0.6 * random()) * duration,
    peak: i === 0 ? 1 : 0.35 + 0.6 * random(),
    rise: crack > 0 && i === 0 ? 0.02 : 0.12 + 0.25 * random() + 0.03 * d,
    decay: 0.4 + 0.12 * d + 0.8 * random(),
  })).sort((a, b) => a.at - b.at);
  return {
    distance: d,
    delay: (d * 1000) / speed,
    level: Math.min(1, 1.3 / (0.45 + d / 2)),
    crack,
    boom: clamp01((6 - d) / 5),
    duration,
    cutoff: Math.round(90 + 1500 / (1 + d)),
    rolls,
  };
}

/** The rumble's loudness through its length, `rate` points a second (0 to 1, its end faded): for setValueCurveAtTime. */
export function thunderEnvelope(thunder: Thunder, rate = 100): Float32Array {
  const n = Math.max(2, Math.ceil(thunder.duration * rate));
  const curve = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const t = i / rate;
    let v = 0;
    for (const roll of thunder.rolls) {
      const dt = t - roll.at;
      if (dt < 0) continue;
      v += roll.peak * (dt < roll.rise ? dt / roll.rise : Math.exp(-(dt - roll.rise) / roll.decay));
    }
    curve[i] = v;
  }
  const peak = curve.reduce((m, v) => Math.max(m, v), 0) || 1;
  const fade = Math.min(n, Math.round(0.4 * rate));
  for (let i = 0; i < n; i++) curve[i] = (curve[i]! / peak) * Math.min(1, (n - 1 - i) / fade);
  return curve;
}

const sidePan = (x: number) => Math.max(-0.85, Math.min(0.85, x));

/** Thunder: each flash the scene shows (shared nextLightning, at the scene's strength), heard after its distance's delay. */
function thunders(env: Environment, world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  if (c.lightning <= 0) return [];
  const hits: Hit[] = [];
  let t = from - THUNDER_LOOKBACK;
  while (t < to) {
    const start = nextLightning(env, world.seed, t, c.lightning);
    if (start === null) {
      // None in the next 30 s.
      t += 29_000;
      continue;
    }
    if (start >= to) break;
    t = start;
    const flash = lightningAt(env, world.seed, start + 1, c.lightning);
    if (flash.distance > THUNDER_RANGE) continue;
    const thunder = thunderOf(world.seed, flash.id, flash.distance, c.speed);
    const at = start + thunder.delay * 1000;
    if (at >= from && at < to) hits.push({ id: `thunder:${flash.id}`, at, voice: 'thunder', pan: sidePan((flash.x - 0.5) * 1.6), thunder });
  }
  return hits;
}

/**
 * Far thunder, from flashes the gate doesn't see: a storm coming or going beyond the horizon, towering clouds
 * elsewhere, a storm's flashes hidden in its cloud. A rumble now and then (a slot of 6 s, up to one in three), 9 to
 * 22 km off, from the side the storm is (upwind, where the weather comes from).
 */
function farThunders(world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  const storm = Math.max(c.farStorm, 0.6 * c.lightning);
  if (storm <= 0) return [];
  const SLOT = 6000;
  const hits: Hit[] = [];
  const side = -Math.cos(c.wind.direction);
  for (let slot = Math.floor(from / SLOT); slot * SLOT < to; slot++) {
    const random = seededRandom(Math.imul(world.seed, 3301) ^ Math.imul(slot, 0x2c1b3c6d), 83);
    if (random() > 0.33 * storm) continue;
    const at = (slot + random()) * SLOT;
    if (at < from || at >= to) continue;
    const distance = 9 + 13 * random();
    hits.push({ id: `far:${slot}`, at, voice: 'thunder', pan: sidePan(0.7 * side + 0.5 * (random() - 0.5)), thunder: thunderOf(world.seed, -slot, distance, c.speed) });
  }
  return hits;
}

/** The base beyond the gate room, rare and far: a heavy door closing, a clank of metal (a slot of 12 s, 1 chance in 9). */
function baseSounds(world: SoundWorld, from: number, to: number): Hit[] {
  const SLOT = 12_000;
  const hits: Hit[] = [];
  for (let slot = Math.floor(from / SLOT); slot * SLOT < to; slot++) {
    const random = seededRandom(Math.imul(world.seed, 1013) ^ Math.imul(slot, 0x27d4eb2d), 79);
    if (random() > 0.11) continue;
    const at = (slot + random()) * SLOT;
    if (at < from || at >= to) continue;
    const door = random() < 0.5;
    hits.push({ id: `base:${slot}`, at, voice: door ? 'door' : 'clank', pan: -0.8 + 1.6 * random(), level: 0.12 + 0.2 * random(), pitch: door ? 1 : 160 + 260 * random() });
  }
  return hits;
}

/** The hits due in [from, to) of server time (ms), in order. */
export function hitsBetween(env: Environment, world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  if (world.air.level <= 0 || to <= from) return [];
  const hits = world.kind === 'open' ? [...thunders(env, world, c, from, to), ...farThunders(world, c, from, to)] : world.kind === 'gateRoom' ? baseSounds(world, from, to) : [];
  return hits.sort((a, b) => a.at - b.at);
}
