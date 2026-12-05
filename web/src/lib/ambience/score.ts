// What plays on a planet at a moment (docs/SOUND_PLAN.md): the beds (the continuous layers and their levels) and
// the hits (one-off sounds at exact moments of server time). Pure: the mixer (engine.ts) plays what these return.
// The hits are drawn per slot of time from the seed, as lightningAt draws its flashes, so every player on a planet
// hears the same thunder after the same flash, and windows of time join with no gap and no double.
import { lightningAt, nextLightning, seededRandom, weatherAt, type Environment, type Weather, type WeatherKind } from '@stargate/shared';
import { speedOfSound, type SoundWorld } from './world.ts';

/** The moment, as the soundscape hears it. */
export type Conditions = {
  /** The weather of the moment (shared weatherAt). */
  weather: Weather;
  /** The lightning's strength as the scene takes it (tenths, PlanetScene's useLightning), 0 where none is seen. */
  lightning: number;
  /** The snow lying on the ground, 0 to 1 (shared groundWetness). */
  snowCover: number;
  /** The speed of sound in the air now (m/s). */
  speed: number;
  /** The wind's gusts now, 0 to 1 (seeded, smooth, by the real time: they blow in a frozen viewer too). */
  gust: number;
};

/** The wind's gusts: a few seeded slow waves (periods of 4 to 17 s), 0 to 1, the same for every player. */
export function gustAt(seed: number, now: number): number {
  const random = seededRandom(seed, 223);
  const t = now / 1000;
  const wave = (period: number) => Math.sin((2 * Math.PI * t) / period + 2 * Math.PI * random());
  return Math.min(1, Math.max(0, 0.5 + 0.28 * wave(4.3 + random()) + 0.15 * wave(8.9 + 2 * random()) + 0.1 * wave(16.7 + 3 * random())));
}

/**
 * The conditions: the weather at `moment` (the planet's time, or the viewer's frozen one), the gusts at `now` (the
 * real time). `weather`: a weather forced (the viewer's); `snowCover`: the lying snow, from groundWetness, which the
 * caller takes now and then (it replays the last spells' weather).
 */
export function conditionsAt(world: SoundWorld, env: Environment, now: number, moment = now, options: { weather?: WeatherKind; snowCover?: number } = {}): Conditions {
  const weather = weatherAt(env, world.seed, moment, options.weather);
  // The scene sees no weather under the sea or in a cave (lib/realms.ts), nor in the gate room.
  const open = world.kind === 'open';
  return {
    weather,
    lightning: open ? Math.round(weather.lightning * 10) / 10 : 0,
    snowCover: open ? (options.snowCover ?? 0) : 0,
    speed: speedOfSound(env.atmosphere, weather.temperature),
    gust: gustAt(world.seed, now),
  };
}

// ------------------------------------------------------------------------------------------ beds

export type BedVoice = 'wind' | 'rain' | 'hail' | 'drift' | 'ash' | 'roomTone' | 'hum';

/** A continuous layer: its voice, its level (0 to about 1, before the air's say and the ambience's volume), its figures. */
export type Bed = { id: string; voice: BedVoice; level: number; params: Record<string, number> };

/** Under this a bed is not heard (about -50 dB): its voice is not built, or is taken down. */
export const AUDIBLE = 0.003;

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/** The wind's speed as heard, 0 to 1: the weather's, swung by the gusts. */
export const windNow = (c: Conditions) => clamp01(c.weather.wind * (0.72 + 0.56 * c.gust));

/** The open air's beds: the wind, what falls, what the wind lifts. */
function openBeds(world: SoundWorld, c: Conditions): Bed[] {
  const w = c.weather;
  const speed = windNow(c);
  const { ground, cover } = world;
  const beds: Bed[] = [
    // A little moving air always (a far wind), more as it blows.
    { id: 'wind', voice: 'wind', level: 0.045 + 0.6 * speed ** 1.3, params: { speed, leaves: cover.leaves, needles: cover.needles, grass: cover.grass, open: cover.open, tone: cover.tone, whistle: cover.whistle } },
  ];
  if (w.rain > 0.005) {
    const methane = w.liquid === 'methane' ? 1 : 0;
    beds.push({
      id: 'rain',
      voice: 'rain',
      level: 0.6 * w.rain ** 0.75 * (methane ? 0.8 : 1),
      params: { rain: w.rain, leaves: ground.leaves, hard: ground.hard, water: ground.water, soft: ground.soft, snow: c.snowCover, methane, sleet: w.rain > 0 ? clamp01(w.sleet / w.rain) : 0 },
    });
  }
  if (w.hail > 0.005) beds.push({ id: 'hail', voice: 'hail', level: 0.55 * w.hail ** 0.7, params: { hail: w.hail, leaves: ground.leaves, hard: ground.hard, water: ground.water, soft: ground.soft } });
  // What the wind lifts: sand and dust over a threshold of wind, or snow (falling or lying) in a strong one.
  const sand = world.grains === 'sand' ? w.dust * clamp01((speed - 0.22) / 0.5) : 0;
  const snow = Math.max(w.snow, c.snowCover, world.grains === 'snow' ? 0.6 : 0) * clamp01((speed - 0.45) / 0.4);
  const drift = Math.max(sand, snow);
  if (drift > 0.005) beds.push({ id: 'drift', voice: 'drift', level: 0.32 * drift ** 0.7, params: { snow: snow > sand ? 1 : 0, speed } });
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

/** A thunder's figures, from its distance: the delay, the crack of a close one, the rumble's rolls, length and dullness. */
export type Thunder = {
  /** km */
  distance: number;
  /** s after the flash */
  delay: number;
  /** 0 to 1 */
  level: number;
  /** The crack's strength, 0 (far) to 1 (overhead). */
  crack: number;
  /** The rumble's length (s) and the highs it keeps (Hz). */
  duration: number;
  cutoff: number;
  /** Each roll of the rumble: when it starts (s), its peak (0 to 1), its rise and its decay (s). */
  rolls: { at: number; peak: number; rise: number; decay: number }[];
};

export type Hit =
  | { id: string; at: number; voice: 'thunder'; pan: number; thunder: Thunder }
  | { id: string; at: number; voice: 'clank' | 'door'; pan: number; level: number; pitch: number };

/** The farthest thunder heard (km): about the distance it carries over the land. */
export const THUNDER_RANGE = 10;
/** How far back a flash can be and its thunder still to come (ms): the farthest over the slowest air. */
const THUNDER_LOOKBACK = 70_000;

/**
 * A flash's thunder, by its seed: its distance (flashes fall evenly over the land, so most are far: the distance's
 * square is even), then its delay over the air's speed of sound, a crack within about 1.6 km, a rumble longer and
 * duller the farther it comes from.
 */
export function thunderOf(seed: number, flash: number, speed: number): Thunder {
  const random = seededRandom(Math.imul(seed, 7919) ^ Math.imul(flash, 0x85ebca6b), 73);
  const distance = 0.3 + (THUNDER_RANGE - 0.3) * Math.sqrt(random());
  const duration = 2.5 + 0.55 * distance + 2 * random();
  const count = 2 + Math.floor(random() * 3) + (distance > 4 ? 1 : 0);
  const rolls = Array.from({ length: count }, (_, i) => ({
    at: i === 0 ? 0 : (0.08 + 0.6 * random()) * duration,
    peak: i === 0 ? 1 : 0.35 + 0.6 * random(),
    rise: distance < 1.6 && i === 0 ? 0.02 : 0.12 + 0.3 * random(),
    decay: 0.4 + 0.12 * distance + 0.8 * random(),
  })).sort((a, b) => a.at - b.at);
  return {
    distance,
    delay: (distance * 1000) / speed,
    level: Math.min(1, 1.1 / (0.55 + distance / 1.6)),
    crack: clamp01((1.6 - distance) / 1.3),
    duration,
    cutoff: Math.round(90 + 1300 / (1 + distance / 1.2)),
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

/** Thunder: each flash the scene shows (shared nextLightning, at the scene's strength), heard after its delay. */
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
    const thunder = thunderOf(world.seed, flash.id, c.speed);
    const at = start + thunder.delay * 1000;
    if (at >= from && at < to) hits.push({ id: `thunder:${flash.id}`, at, voice: 'thunder', pan: Math.max(-0.85, Math.min(0.85, (flash.x - 0.5) * 1.6)), thunder });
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
  const hits = world.kind === 'open' ? thunders(env, world, c, from, to) : world.kind === 'gateRoom' ? baseSounds(world, from, to) : [];
  return hits.sort((a, b) => a.at - b.at);
}
