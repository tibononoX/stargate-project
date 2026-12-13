// What plays on a planet at a moment (docs/SOUND_PLAN.md): the beds (the continuous layers and their levels) and
// the hits (one-off sounds at exact moments of server time). Pure: the mixer (engine.ts) plays what these return.
// The hits are drawn per slot of time from the seed, as shared lightning.ts draws its flashes, so every player on a planet
// hears the same thunder after the same flash, and windows of time join with no gap and no double.
import { flashPace, flashesOf, rainRate, seasonNow, seededRandom, skyClock, squallsBetween, stormFlashes, weatherAt, windAt, type Environment, type Season, type Weather, type WeatherKind, type Wind } from '@stargate/shared';
import { activity, chorusPace, songOf, type Chorus, type Drone, type LifeMoment, type Song } from './life.ts';
import { auroraStrike, boomStrike, caveStrike, chimeStrike, eventsPerMinute, geyserStrike, iceStrike, seaIce, snowStrike, surfSalt, surfWave, textureLevel, tempestStrike, tickStrike, tremorStrike, waveOf, woodStrike, type GroundMoment, type Strike, type Texture } from './ground.ts';
import { auroraActivity, auroraOval } from '../aurora.ts';
import { GALE, PLANTS, inWind, type Plant } from './plants.ts';
import { ONSLAUGHT_LANDS, SLAM_LANDS, overGale, shaken, tempestLevel } from './tempest.ts';
import { airCutoff } from './thunder.ts';
import type { Bolt, ThunderTuning } from './thunder.ts';
import { SEA_DEPTH, WATER_SPEED, absorbOf, speedOfSound, type SoundWorld } from './world.ts';

/** The moment, as the soundscape hears it. */
export type Conditions = {
  /** The weather of the moment (shared weatherAt). */
  weather: Weather;
  /**
   * The lightning's strength as the scene takes it (tenths, PlanetScene's useLightning); under the sea and in a cave the
   * storm's above, heard there though not seen (its thunder through the water or the rock: thunderThrough); none in
   * the gate room.
   */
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
  /** And 1.5 s ago: the gust the trees downwind still hear. */
  windPast: number;
  /** The wind a quarter, a half and three quarters of a second on (m/s): a violent storm's, until the mixer's next (tempestVoices.ts). */
  course?: [number, number, number];
  /** How fast the wind is changing (m/s each second): at the gate now and half a second on, and as the front of a gust crosses, upwind of it and downwind. */
  change: { now: number; soon: number; upwind: number; downwind: number };
  /** The sun's height at the gate (°, shared skyClock), whether it is rising (morning; null on a locked world: its sun stands still). */
  sun: number;
  rising: boolean | null;
  /** The season (shared seasonNow; null on a world without seasons). */
  season: Season | null;
  /** The aurora over the gate, 0 to 1 (auroraAt): its strength, how near overhead, at night, under a clear sky. */
  aurora: number;
  /** How hushed the wildlife is by the gate, 0 to 1 (gate.ts hushOf: the mixer sets it from the gate's state). */
  hush: number;
  /** A storm the gate doesn't see, coming or going (shared weather before and after, or towering clouds), 0 to 1: far thunder. */
  farStorm: number;
  /** The rain's swing now, a factor on the weather's rain: showers come in bursts, a steady rain waves a little. */
  rainSwing: number;
  /**
   * In a 3D world, how much of what is on the ground is still heard where the ear is, over it (spatial/air.ts `aloft`: 1 standing on it, fading as
   * one rises): its life, its water and ground, its plants, what falls on it. The wind and the sky are there all the way up. None in the 2D game.
   */
  aloft?: number;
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
  // The scene sees no weather under the sea or in a cave (lib/realms.ts), nor in the gate room; a storm above is heard
  // under the sea and in a cave all the same, never under the SGC's mountain.
  const open = world.kind === 'open';
  const above = world.kind !== 'gateRoom';
  const ground = open ? (options.ground ?? { snow: 0, wet: 0, puddles: 0 }) : { snow: 0, wet: 0, puddles: 0 };
  const showery = weather.layers.convective * 1.4 + (weather.front === 'cold' ? 0.4 : 0);
  const clock = skyClock(env, world.seed, moment);
  const change = (later: number) => (windAt(env, world.seed, now + later + 400, weather).speed - windAt(env, world.seed, now + later - 400, weather).speed) / 0.8;
  return {
    weather,
    lightning: above ? Math.round(weather.lightning * 10) / 10 : 0,
    snowCover: ground.snow,
    wet: ground.wet,
    puddles: ground.puddles,
    speed: speedOfSound(env.atmosphere, weather.temperature),
    wind: windAt(env, world.seed, now, weather),
    windAhead: windAt(env, world.seed, now + 1500, weather).speed,
    windPast: windAt(env, world.seed, now - 1500, weather).speed,
    course: [windAt(env, world.seed, now + 250, weather).speed, windAt(env, world.seed, now + 500, weather).speed, windAt(env, world.seed, now + 750, weather).speed],
    change: { now: change(0), soon: change(500), upwind: change(700), downwind: change(-700) },
    sun: clock.sun.altitude,
    rising: env.day.locked !== undefined ? null : clock.phase < 0.5,
    season: seasonNow(env, world.seed, moment),
    aurora: auroraAt(world, env, moment, clock.sun.altitude, weather.cover),
    hush: 0,
    farStorm: above ? clamp01(options.farStorm ?? 0) : 0,
    rainSwing: rainSwingAt(world.seed, now, showery),
  };
}

/**
 * The aurora over the gate now (0 to 1), as the scene shows it (lib/aurora.ts, PlanetScene): the planet's space
 * weather's strength, its oval where the planet's field and size put it (a giant's moon's anywhere), heard only where
 * its curtains hang near or overhead (all of it under the oval, less the farther off: a quiet arc on the horizon
 * nothing), at night, under a clear sky.
 */
export function auroraAt(world: SoundWorld, env: Environment, moment: number, sun: number, cover: number): number {
  const of = world.auroraOf;
  if (!of) return 0;
  const activity = auroraActivity(of.system, world.seed, moment);
  const oval = auroraOval(activity, env.day.latitude, of.giant, of.system.planet);
  if (!oval || oval.near >= Math.sqrt(2 * oval.planet * oval.top)) return 0;
  const overhead = oval.near <= 0 ? 1 : 1 / (1 + (oval.near / 300) ** 2);
  return clamp01(activity * overhead * (1 - clamp01((sun + 12) / 6)) * (1 - clamp01(cover)));
}

// ------------------------------------------------------------------------------------------ beds

export type BedVoice = 'wind' | 'plants' | 'rain' | 'drip' | 'hail' | 'drift' | 'ash' | 'roomTone' | 'hum' | 'chorus' | 'bees' | 'bladders' | 'pipes' | 'texture' | 'wash' | 'tones' | 'sea' | 'steam' | 'falls' | 'breath' | 'tempest' | 'growl';

/** A continuous layer: its voice, its level (0 to about 1, before the air's say and the ambience's volume), its figures. */
/**
 * A bed: its voice, level and figures of the moment; a life's chorus or drone its species' own (life.ts), a ground's
 * texture or its pillars' tones its own (ground.ts), a plant in the wind its own (plants.ts), the same while it plays.
 */
export type Bed = { id: string; voice: BedVoice; level: number; params: Record<string, number>; chorus?: Chorus; drone?: Drone; texture?: Texture; tones?: { pitches: number[]; q: number }; plant?: Plant };

/** Under this a bed is not heard (about -50 dB): its voice is not built, or is taken down. */
export const AUDIBLE = 0.003;

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

export { GALE };

/** The wind's loudness from its speed (m/s): a light air faint, a gale loud (the noise of air past things grows steeply with its speed). */
// (The owner, 2026-12-05: the rain and the wind were too loud, and the wind should be under the rain: a gale about
// 2 dB under the heaviest rain, and masked by it, openBeds.)
export const windLevel = (speed: number) => Math.min(0.16, 0.01 + 0.11 * clamp01(speed / GALE) ** 1.5 + 0.03 * clamp01((speed - GALE) / 10));
/** A violent world's downpours (shared `rainRate`, past an ordinary storm's 70 mm an hour) louder still: 4 dB at the very worst. */
export const downpour = (w: Pick<Weather, 'rain' | 'snow' | 'lightning' | 'power'>) => 1 + 0.58 * clamp01((rainRate(w) - 75) / 195) ** 1.1;

/**
 * How much of a thunderstorm a weather is, 0 to 1 (its lightning and what falls). A thunderstorm, on any world, sounds as the one the owner gave as the baseline (Star Citizen's,
 * 2026-12-07: "SC video is the baseline, violent storms should be much more scary"): its rain heavy, never under -22 dB, its thunder rolling at -14. A plain rain stays as it was.
 */
export const thunderstorm = (w: Pick<Weather, 'rain' | 'snow' | 'lightning'>) => clamp01(w.lightning / 0.5) * clamp01((w.rain + w.snow) / 0.35);
/** What a thunderstorm adds to its rain, its wind, what grows there, its hail (dB). */
const STORM_LIFT = { rain: 8.5, wind: 10, plants: 3, hail: 4 } as const;
const lifted = (dB: number) => 10 ** (dB / 20);
/** How much louder than a plain rain the storm is (dB): what the soundscape gives way by while the gate dials (gate.ts underStorm). */
export const stormLoud = (c: Conditions) => Math.max(7 * thunderstorm(c.weather), 11 * fury(c).wind);

/** The mean wind (m/s) a violent world's storm starts to be more than a gale at, past an ordinary world's strongest; all of it from the second. */
export const TEMPEST: readonly [number, number] = [27, 40];
/**
 * How far past an ordinary world's worst storm this one is, 0 to 1 (tempest.ts): its wind (its mean, m/s), its rain (from 80 mm
 * an hour to 270), its sky. All 0 on an ordinary world, whatever its weather.
 */
export function furyOf(w: Pick<Weather, 'rain' | 'snow' | 'lightning' | 'power'>, mean: number): { wind: number; rain: number; sky: number } {
  return {
    wind: clamp01((mean - TEMPEST[0]) / (TEMPEST[1] - TEMPEST[0])),
    rain: clamp01((rainRate(w) - 80) / 190),
    sky: clamp01(w.lightning) * clamp01((w.power - 1.5) / 3),
  };
}
const fury = (c: Conditions) => furyOf(c.weather, c.wind.mean);
/** How much of the wind is still heard under the rain (0 to 1, its strength): a heavy rain masks most of it. */
export const windUnderRain = (rain: number) => 1 - 0.55 * clamp01(rain);
/**
 * How loud a plant is in this wind (m/s; plants.ts inWind), as much as there is of it (a few trees are more than their
 * share: the nearest are heard most). A wood from a fresh breeze up is louder than the wind itself (the owner, 2026-12-06:
 * "trees can make a lot of noise under the wind, sometimes louder than the wind itself").
 */
export const plantLevel = ({ kind, amount }: Plant, speed: number) => PLANTS[kind].loud * clamp01(amount) ** 0.7 * inWind(kind, speed);
/** The rain on those same leaves hides much of their rustle: a gale's wood stays under the heaviest rain (the owner's rule for the wind). */
export const plantsUnderRain = (rain: number) => 1 - 0.4 * clamp01(rain);

/**
 * A thunder's long roll off the land and the cloud base, by how much the land closes round the gate (world.ts landOf,
 * 0 to 1; the owner, 2026-12-05: "can the land echo be determined by how enclosed the scene is supposed to look?"):
 * `level`, a factor on its loudness (an open sea or plain about 8 dB under a valley among cliffs); `length`, on how
 * long it rolls on (THUNDER_TUNING.echoDecay).
 */
export const landRoll = (enclosure: number) => ({ level: 0.4 + 0.9 * clamp01(enclosure), length: 0.75 + 0.5 * clamp01(enclosure) });

/**
 * What the wind does to the land's echoes of a thunder (the owner, 2026-12-05: "shouldn't wind affect the echo too?"):
 * its turbulence scatters them on their way out and back, more as it blows and gusts (the speed of the moment).
 * `level`, a factor on each range's echo; `roll`, on the long roll; `dull`, on the highs they keep (the small eddies
 * scatter the shorter waves most); `flutter`, how deep their loudness wanders, a share of it. (A wind along the way
 * speeds the sound out as much as it slows it back: their timing stays the speed of sound's.)
 */
export function landInWind(speed: number) {
  const windy = clamp01(speed / GALE);
  return { level: 1 - 0.6 * windy, roll: 1 - 0.4 * windy, dull: 1 - 0.5 * windy, flutter: 0.6 * windy };
}

/**
 * The leaves' drops, by how many fall (0 to 1): soft pats well under the rain that made them, a little over a quiet wood's
 * hush after it (the owner, 2026-12-06: "maybe is it too loud?").
 */
export const dripLevel = (rate: number) => 0.045 * rate ** 0.4;

/**
 * What the wind's change does to what falls (the owner, 2026-12-07: "hail during heavy wind storms sounds like it's coming in
 * waves because the wind keeps changing [...] not just the speed itself but the CHANGE of it"): the front of a gust catches up
 * with the rain ahead of it and gathers it, so it lands in a sheet as the wind rises, and thins out as the wind drops
 * behind it. In dB on its loudness: hardly any in a breeze, 4.5 up and 3 down in an ordinary gale, 7 and 6 in a violent one (`fury`).
 */
export function sheetOf(change: number, mean: number, fury: number): number {
  const share = change / Math.max(1, mean);
  const windy = clamp01((mean - 3) / 17);
  return windy * (share > 0 ? (4.5 + 2.5 * fury) * clamp01(share / 0.35) : -(3 + 3 * fury) * clamp01(-share / 0.25));
}

/** The rain's and the hail's sheets now and half a second on (dB), and how far to one side the sheet is (`lean`, -1 left to 1 right): it comes from upwind, crosses, goes on. */
function sheets(c: Conditions, fury: number): { sheet: number; next: number; lean: number } {
  const of = (change: number) => sheetOf(change, c.wind.mean, fury);
  return { sheet: of(c.change.now), next: of(c.change.soon), lean: Math.min(0.5, Math.max(-0.5, (of(c.change.upwind) - of(c.change.downwind)) / 14)) * -Math.cos(c.wind.direction) };
}

/**
 * The rain of a violent wind (the owner, 2026-12-07: "I can't hear it enough in violent storms, it should be constant but amplify in
 * waves like you did"): heard over it all the time, never thinning out in a lull or behind a gust, its sheets only adding to it.
 * `level`: a factor on its loudness (a thunderstorm's own lift, `storm`, thunder or not; a little more as it blows); `steady`: the least of its usual swing left.
 */
export function rainInFury(fury: number, speed: number, sheeting: { sheet: number; next: number; lean: number }, storm = 0) {
  const steady = Math.sqrt(clamp01(fury));
  const kept = (dB: number) => (dB < 0 ? dB * (1 - steady) : Math.min(dB, 7 - 1.5 * steady));
  return { level: lifted(STORM_LIFT.rain * Math.max(storm, steady) + steady * (0.3 * overGale(speed) - 2.5)), steady, sheeting: { ...sheeting, sheet: kept(sheeting.sheet), next: kept(sheeting.next) } };
}

/** The plants' beds: each as loud as the gust makes it wherever it is now (upwind, here, or gone by), under the rain, under the snow. */
export function plantBeds(world: SoundWorld, c: Conditions): Bed[] {
  const w = c.weather;
  const { speed, direction } = c.wind;
  const violent = fury(c);
  const harder = shaken(violent.wind, speed) * lifted(STORM_LIFT.plants * thunderstorm(w) * (1 - violent.wind));
  const beds: Bed[] = [];
  for (const plant of world.cover.plants) {
    // (Low plants under the snow: silent.)
    const level = plantLevel(plant, Math.max(speed, c.windAhead, c.windPast)) * plantsUnderRain(w.rain * c.rainSwing) * (1 - (PLANTS[plant.kind].low ? 0.95 : 0.35) * clamp01(c.snowCover)) * harder;
    if (level <= 0) continue;
    beds.push({
      id: plant.kind,
      voice: 'plants',
      level,
      // The side the gusts come from (the upwind side, -1 left to 1 right): the trees there hear them first.
      params: { speed, ahead: c.windAhead, past: c.windPast, upwind: -Math.cos(direction), wet: Math.max(c.wet, clamp01(2 * w.rain)) },
      plant,
    });
  }
  return beds;
}

/** The open air's beds: the wind, the plants in it, what falls, what drips, what the wind lifts. */
function openBeds(world: SoundWorld, c: Conditions): Bed[] {
  const w = c.weather;
  const { speed, direction } = c.wind;
  const { ground, cover } = world;
  const violent = fury(c);
  const storm = thunderstorm(w);
  const harder = shaken(violent.wind, speed) * lifted(STORM_LIFT.plants * storm * (1 - violent.wind));
  const sheeting = sheets(c, violent.wind);
  const beds: Bed[] = [
    {
      id: 'wind',
      voice: 'wind',
      // Under a heavy rain, most of it masked (the owner: "heavy rain can be quite loud, masking most of the wind").
      level: windLevel(speed) * windUnderRain(w.rain * c.rainSwing) * lifted(STORM_LIFT.wind * storm * (1 - violent.wind) - 3 * violent.wind),
      params: {
        speed,
        // How much the trees and the grass shelter the gate from it.
        open: cover.open,
        rough: cover.relief.rough,
        hollow: cover.relief.hollow,
        keen: cover.relief.keen,
        note1: cover.relief.notes[0],
        note2: cover.relief.notes[1],
        edge1: cover.edges[0],
        edge2: cover.edges[1],
      },
    },
  ];
  beds.push(...plantBeds(world, c));
  const pours = rainInFury(violent.wind, speed, sheeting, storm);
  const rain = clamp01(w.rain * Math.max(c.rainSwing, pours.steady));
  // A violent wind flings the hail: harder in each gust, held off in the lulls.
  const driven = Math.min(1.5, Math.max(0.6, c.wind.gust)) ** (0.4 * violent.wind);
  if (rain > 0.005) {
    const methane = w.liquid === 'methane' ? 1 : 0;
    // The puddles the rain has made take up to half the rest of the ground: a thin film, not open water.
    const puddle = 0.5 * c.puddles * (1 - ground.water);
    const scale = 1 - 0.5 * c.puddles;
    beds.push({
      id: 'rain',
      voice: 'rain',
      // Heavy rain about 65 dB SPL: about -34 dB of full scale in the game (gameLevel), well under thunder.
      level: 0.16 * rain ** 0.75 * (methane ? 0.8 : 1) * downpour(w) * pours.level,
      params: {
        rain,
        gust: c.wind.gust,
        leaves: ground.leaves * scale,
        hard: ground.hard * scale,
        water: ground.water,
        puddle,
        soft: ground.soft * scale,
        snow: c.snowCover,
        methane,
        sleet: w.rain > 0 ? clamp01(w.sleet / w.rain) : 0,
        deluge: methane ? 0 : Math.max(violent.rain, 0.6 * storm),
        heavy: Math.max(pours.steady, 0.8 * storm),
        ...pours.sheeting,
      },
    });
  }
  // A violent world's storm, past any ordinary gale (tempest.ts): the roar and the howl, the driven rain, the sky's growl.
  if (violent.wind > 0) beds.push({ id: 'tempest', voice: 'tempest', level: tempestLevel(violent.wind, speed), params: { speed, v1: c.course?.[0] ?? speed, v2: c.course?.[1] ?? speed, v3: c.course?.[2] ?? speed, wet: rain, ...pours.sheeting } });
  const growls = 0.14 * storm + 0.06 * violent.sky;
  if (growls > 0) beds.push({ id: 'growl', voice: 'growl', level: growls, params: {} });
  // Big drops from the leaves: under the rain, and after it while they are wet (and in a fog, a cloud forest's drip).
  const canopy = ground.leaves + 0.5 * cover.needles;
  // (A cloud forest drips always: the cloud it stands in condenses on its leaves.)
  const dripping = canopy * Math.max(rain > 0.005 ? 0.35 + 0.65 * rain : 0, 0.7 * c.wet * (rain > 0.005 ? 1 : 0.8), 0.35 * w.fog, world.variant === 'cloud' ? 0.35 : 0);
  if (dripping > 0.01) {
    // Fewer as they dry, not only fainter; into the water and the puddles under the trees, on the lower leaves, on the
    // litter and the soil; a gust shakes many loose at once.
    const pool = Math.min(0.6, ground.water + 0.35 * c.puddles);
    const under = (1 - pool) * (0.35 + 0.35 * ground.leaves);
    const shake = clamp01((c.wind.gust - 1.05) * 2.5) * clamp01((speed - 2) / 8);
    beds.push({ id: 'drip', voice: 'drip', level: dripLevel(dripping), params: { rate: dripping, shake, leaves: under, ground: 1 - pool - under, water: pool, fine: cover.needles / (ground.leaves + cover.needles || 1) } });
  }
  // Hail on what is there (the puddles too), snow lying muffling it.
  if (w.hail > 0.005) {
    const scale = 1 - 0.5 * c.puddles;
    beds.push({ id: 'hail', voice: 'hail', level: 0.21 * w.hail ** 0.7 * (1 + 1.3 * violent.sky) * lifted(STORM_LIFT.hail * storm * (1 - violent.sky)) * driven, params: { ...sheeting, hail: w.hail, fierce: violent.sky, leaves: ground.leaves * scale, hard: ground.hard * scale, water: ground.water, puddle: (1 - scale) * (1 - ground.water), soft: ground.soft * scale, snow: c.snowCover } });
  }
  // What the wind lifts: sand and dust over a threshold of wind (about 5 m/s), or snow (falling or lying) in a strong one (about 10).
  const sand = world.grains === 'sand' ? w.dust * clamp01((speed - 5) / 10) : 0;
  const snow = Math.max(w.snow, c.snowCover, world.grains === 'snow' ? 0.6 : 0) * clamp01((speed - 10) / 9);
  const drift = Math.max(sand, snow);
  if (drift > 0.005) beds.push({ id: 'drift', voice: 'drift', level: 0.14 * drift ** 0.7 * harder, params: { snow: snow > sand ? 1 : 0, speed: clamp01(speed / GALE) } });
  if (w.ash > 0.01) beds.push({ id: 'ash', voice: 'ash', level: 0.16 * w.ash ** 0.8, params: { ash: w.ash } });
  return beds;
}

/** The SGC's gate room: the air handling's low rush, the mains' hum (60 Hz, the American grid) and a light's buzz. */
const GATE_ROOM: Bed[] = [
  { id: 'roomTone', voice: 'roomTone', level: 0.1, params: {} },
  { id: 'hum', voice: 'hum', level: 0.035, params: { mains: 60, buzz: 0.35 } },
];

/** What of the sky's is heard all the way up (`Conditions.aloft`): the wind, a violent storm's roar, its growl. */
const OF_THE_SKY: ReadonlySet<BedVoice> = new Set(['wind', 'tempest', 'growl']);
/** The beds as heard so far over the ground: the sky's whole, the rest by `aloft`. */
const fromGround = (beds: Bed[], aloft = 1) => (aloft >= 1 ? beds : beds.map((b) => (OF_THE_SKY.has(b.voice) ? b : { ...b, level: b.level * aloft })).filter((b) => b.level > 0));

/** The beds playing now. Under the sea and in a cave: none yet (docs/SOUND_PLAN.md, phase 4). */
export function bedsOf(world: SoundWorld, c: Conditions): Bed[] {
  if (world.air.level <= 0) return [];
  if (world.kind === 'gateRoom') return GATE_ROOM;
  if (world.kind === 'open') return fromGround([...openBeds(world, c), ...lifeBeds(world, c), ...groundBeds(world, c)], c.aloft);
  // Under the sea and underground: no wind nor weather of their own (lib/realms.ts), their life, their water and ground.
  return [...lifeBeds(world, c), ...groundBeds(world, c)];
}

// ------------------------------------------------------------------------------------------ life

/**
 * The moment as life takes it (life.ts activity). In a giant's eclipse by day (Weather.eclipse) life does what it
 * does in a total eclipse on Earth: as at nightfall (the sun taken 45° lower in a full one), the birds going quiet and
 * roosting, the night's insects starting, all of it back with the light.
 */
export function lifeMoment(c: Conditions): LifeMoment {
  const w = c.weather;
  const dark = clamp01(w.eclipse);
  return { sun: c.sun - 45 * dark, rising: dark > 0.3 ? false : c.rising, season: c.season, temperature: w.temperature, rain: w.rain, snow: w.snow, fog: w.fog, wind: c.wind.speed, wet: c.wet };
}

/**
 * Life's beds (docs/SOUND_PLAN.md, phase 2): each chorus as loud as its species is active now (life.ts activity) and
 * the planet rich, at its pace for the warmth (chorusPace: Dolbear's law); an alien world's drones: the floaters'
 * bladders humming, the bees over a meadow by day, the wind through the spires' or the columns' holes and through the
 * fronds as it blows.
 */
export function lifeBeds(world: SoundWorld, c: Conditions): Bed[] {
  const life = world.life;
  if (life.choruses.length + life.drones.length === 0) return [];
  const m = lifeMoment(c);
  const beds: Bed[] = [];
  // (Hushed by the gate: gate.ts hushOf.)
  const rich = (0.5 + 0.5 * life.richness) * (1 - clamp01(c.hush));
  for (const chorus of life.choruses) {
    const level = chorus.level * activity(chorus, m) * rich;
    if (level > 0) beds.push({ id: chorus.id, voice: 'chorus', level, params: { pace: chorusPace(chorus.warmth, m.temperature) }, chorus });
  }
  const wind = c.wind.speed;
  for (const drone of life.drones) {
    const level =
      drone.kind === 'bees'
        ? 0.05 * activity({ class: 'insect', active: 'day' }, m) * rich
        : drone.kind === 'bladders'
          ? 0.06 * activity({ class: 'alien', active: 'always' }, m) * rich
          : drone.kind === 'pipes'
            ? 0.09 * clamp01((wind - 3) / 12) ** 1.5
            : 0.06 * (0.25 + 0.75 * clamp01((wind - 1) / 9));
    if (level > 0) beds.push({ id: drone.id, voice: drone.kind, level, params: { speed: wind }, drone });
  }
  return beds;
}

/** A slot of life's hits (ms): each individual sings at most one phrase in each. */
const LIFE_SLOT = 5000;

/**
 * Life's phrases due in [from, to) of server time: each singer's individuals, each slot of LIFE_SLOT drawn from its
 * own seeded random (the planet's, the singer's, the individual's, the slot's: every player hears the same bird at the
 * same second), as often as the species sings a minute times how active it is now; a song from its repertoire, sung
 * this time its own way; as loud as it is near (its loudness at 15 m over its distance), its highs as far through the
 * air as it is, more of it in the place's echo the farther.
 */
export function lifeHits(world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  const singers = world.life.singers;
  if (singers.length === 0) return [];
  const m = lifeMoment(c);
  const hits: Hit[] = [];
  singers.forEach((singer, k) => {
    const chance = (activity(singer, m) * singer.rate * (1 - clamp01(c.hush))) / (60_000 / LIFE_SLOT);
    if (chance <= 0) return;
    for (let slot = Math.floor(from / LIFE_SLOT); slot * LIFE_SLOT < to; slot++) {
      singer.individuals.forEach((who, i) => {
        const random = seededRandom(Math.imul(world.seed, 2971) ^ Math.imul(slot, 0x2c1b3c6d) ^ Math.imul(k * 16 + i + 1, 0x165667b1), 89);
        if (random() >= chance) return;
        const song = songOf(singer, Math.floor(random() * singer.songs), random);
        const at = slot * LIFE_SLOT + random() * Math.max(0, LIFE_SLOT - song.length * 1000);
        if (at < from || at >= to) return;
        const cutoff = Math.min(16000, airCutoff((who.distance / 1000) * world.air.absorb));
        hits.push({ id: `life:${singer.id}:${i}:${slot}`, at, voice: 'song', pan: who.pan, level: singer.level * Math.min(1, 15 / who.distance), song, cutoff, echo: 0.15 + 0.5 * clamp01(who.distance / 150) });
      });
    }
  });
  return hits;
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

/**
 * A thunder: where its bolt struck and what it is (thunder.ts renders it from its channel), when it is first heard
 * after its flash (the nearest piece of its channel over the speed of sound), how loud its peak is by its distance,
 * and how close a strike it is (`crack`: the mixer dips the rest under a close one).
 */
export type Thunder = {
  /** km, to where it struck */
  distance: number;
  /** s after the flash */
  delay: number;
  /** m/s: the air's speed of sound, its waves' */
  speed: number;
  /** Its peak, 0 to 1. */
  level: number;
  /** 0 (beyond 2 km, or a flash in the cloud) to 1 (overhead). */
  crack: number;
  bolt: Bolt;
  /** Heard through the sea, from where it struck it (inWater). */
  water?: true;
  /** The sound tuner's only: the same flash rendered with some figures changed, and at another rate (Hz). */
  tuning?: Partial<ThunderTuning>;
  rate?: number;
};

export type Hit =
  | { id: string; at: number; voice: 'thunder'; pan: number; thunder: Thunder }
  | { id: string; at: number; voice: 'clank' | 'door'; pan: number; level: number; pitch: number }
  /** A creature's phrase (life.ts songOf): how loud where it is, the highs its distance leaves, its share of the place's echo. */
  | { id: string; at: number; voice: 'song'; pan: number; level: number; song: Song; cutoff: number; echo: number }
  /** The water's or the ground's event (ground.ts): a wave, a geyser, a far boom, the ice, a shard, a tick, snow falling. */
  | { id: string; at: number; voice: 'strike'; pan: number; level: number; strike: Strike; cutoff: number; echo: number };

export { WATER_SPEED };

/**
 * A thunder as a gate under the sea hears a strike on it: through the water, at water's speed (the owner, 2026-12-06: "don't
 * forget sound travels faster underwater"). So 4.3 times sooner after its flash than through the air, and its whole
 * channel heard within that much less time: a short heavy thud, not a long roll. A flash in the cloud still comes
 * down through the air.
 */
export function inWater(world: SoundWorld, thunder: Thunder): Thunder {
  if (world.shelter.by !== 'water' || thunder.bolt.kind !== 'ground') return thunder;
  return { ...thunder, water: true, delay: (1000 * Math.hypot(thunder.distance, world.shelter.depth / 1000)) / WATER_SPEED };
}

/**
 * A thunder as it reaches a gate under cover (world.shelter; the owner, 2026-12-05: under the sea "you hear the
 * crack"): `level`, a factor on its loudness; `cutoff`, the highs that get through (Hz); `width`, how much of its
 * spread across the view is kept (0: from one place); `echo`, its send into the place's own echo (the water's, the
 * cave's). Null in the open air: as it is. Level 0 under the SGC's mountain: none.
 * - Under the sea: a sound from the air enters the water only within Snell's window, about 13° of straight down (the
 *   air's speed of sound over the water's; beyond it the surface turns it back), so only a strike within a few hundred
 *   metres or a flash in the cloud overhead comes in whole (`overhead`: the share of its channel high enough over the
 *   gate); the rest only as the rough surface and the lows' near field let in, a dull rumble about 20 dB down. Its
 *   crack never: half a kilohertz at most. Deeper, less (as the square root of the depth past a reef's 8 m: the abyss
 *   about 23 dB under), and from nowhere in particular (under water the ears can't place a sound: it comes 4.4 times
 *   faster). The water's own echo with it.
 * - In a cave with an opening over the gate (a shaft, a moulin): through the hole, about 13 dB down, its highs taken
 *   by the shaft and the turn into the hall (1.5 kHz), from the hole, and most of it the cave's own echo. Without one:
 *   through the rock and along the passages only the rumble (160 Hz), about 26 dB down, more of a strike near enough
 *   to shake the ground (within 1.5 km). A chamber, deeper in, less.
 */
export type Through = { level: number; cutoff: number; width: number; echo: number };

export function thunderThrough(world: SoundWorld, th: Thunder): Through | null {
  const shelter = world.shelter;
  if (shelter.by === 'sky') return null;
  if (shelter.by === 'mountain') return { level: 0, cutoff: 0, width: 0, echo: 0 };
  if (shelter.by === 'water') {
    const window = Math.tan(Math.asin(Math.min(1, th.speed / WATER_SPEED)));
    const overhead = clamp01(1 - th.bolt.distance / Math.max(0.01, th.bolt.cloud * window));
    const deep = Math.min(1, Math.sqrt(SEA_DEPTH.coral / shelter.depth));
    return { level: deep * (0.1 + 0.5 * overhead), cutoff: 180 + 320 * overhead, width: 0.15, echo: 0.5 };
  }
  const near = th.bolt.kind === 'ground' ? clamp01((1.5 - th.bolt.distance) / 1.5) : 0;
  const deeper = 1 - 0.35 * shelter.closeness;
  return shelter.opening
    ? { level: (0.22 + 0.1 * near) * deeper, cutoff: 1500, width: 0.35, echo: 0.9 }
    : { level: (0.05 + 0.15 * near) * deeper, cutoff: 160, width: 0.1, echo: 0.6 };
}

/** The farthest thunder heard (km): it carries about this far over the land, a rumble at the end. */
export const THUNDER_RANGE = 22;
/** How far back a flash can be and its thunder still to come (ms): the farthest over the slowest air. */
const THUNDER_LOOKBACK = 150_000;

/**
 * What an air does to a thunder (relative to Earth's): `absorb`, how fast it takes the highs over distance (more in
 * a thin air: absorption goes as the inverse of the pressure; much more in a thin carbon dioxide air, which absorbs
 * strongly at low pressure), and `pitch`, how high its waves are (a stroke's shock wave grows to a size that goes as
 * the inverse root of the pressure, its pitch as the speed of sound over that size: lower in a thin air, sharper in
 * a dense one).
 */
export type ThunderAir = { absorb: number; pitch: number };

export function thunderAir(atmosphere: Environment['atmosphere'], speed: number): ThunderAir {
  const p = Math.max(1e-4, atmosphere.pressure);
  return { absorb: absorbOf(atmosphere), pitch: Math.min(3, Math.max(0.35, (speed / 343) * Math.sqrt(p))) };
}

/** A thunder's loudness at its source's reference: 120 dB at 10 m (real ones: a pain at 10 m, a loud rumble at 10 km). */
export const THUNDER_SPL_10M = 120;

/**
 * How loud a thunder is where the gate is (dB SPL): 120 dB at 10 m, less 20 dB for each tenfold distance (spherical
 * spreading), less what the air takes on the way (its main energy, a hundred or two Hz: about half a dB a km in
 * Earth's air, more in a thin one). The owner's baselines (2026-12-05): 100 dB at 100 m, 80 at 1 km, 70 at 3, 60 at 10.
 */
export function thunderSpl(distanceKm: number, air: ThunderAir = { absorb: 1, pitch: 1 }): number {
  const m = Math.max(10, distanceKm * 1000);
  return THUNDER_SPL_10M - 20 * Math.log10(m / 10) - 0.5 * air.absorb * distanceKm;
}

/**
 * Real sound levels in the game: the range squeezed by half (a storm's real 40 dB from rain to a close strike would
 * leave the rain unheard or the thunder painful), 100 dB SPL at the thunder's full loudness. So heavy rain (about
 * 65 dB) sits where its bed plays, a thunder at 3 km a little over it, at 1 km well over it (and the rain dips under
 * each thunder: engine.ts dipCurve). Returns a factor on the full loudness.
 */
export const gameLevel = (spl: number) => Math.min(1, 10 ** ((0.5 * (spl - 100)) / 20));

/**
 * A thunder from its flash: `distance` (km) to where it struck, `pan` where in the view (-1 left to 1 right: its
 * bearing, up to 60° either side), `kind` a strike or a flash within the cloud, `air` what the planet's air does to it.
 * Its cloud's base (a storm cloud's: 1.2 to 3.2 km), its loudness's small spread (±1.5 dB) and its channel's every
 * turn come from its seed (the planet's with the flash's): the same for every player, never twice the same.
 */
export function thunderOf(seed: number, id: number, distance: number, speed: number, pan = 0, kind: Bolt['kind'] = 'ground', air: ThunderAir = { absorb: 1, pitch: 1 }, base = 1.2): Thunder {
  const own = (Math.imul(seed, 7919) ^ Math.imul(id, 0x9e3779b1)) >>> 0;
  const random = seededRandom(own, 74);
  const d = Math.max(0.15, distance);
  // The storm's cloud base (`base`, km: stormBase): a ground strike's channel climbs to it (a little above or below,
  // a cell's own); a flash within the cloud runs from it up through the cell: a third of them along the base itself
  // (under a low, heavy cell, a few hundred metres over the gate), the rest up to 6 km into it (owner, 2026-12-05).
  const [u, v] = [random(), random()];
  const cloud = kind === 'ground' ? base * (0.8 + 0.4 * u) : base + (u < 0.33 ? 0.3 * v : 0.5 + 5.5 * v ** 1.3);
  // Heard first from the nearest of it: the ground where it struck, or the cloud flash's nearest run, overhead.
  const first = kind === 'ground' ? d : Math.hypot(d, cloud);
  const spread = 3 * (random() - 0.5);
  // Its energy against a usual flash's, as the square of its peak current: lightning's peak currents spread
  // log-normally; here strong on the whole and the weak ones rare (the owner, 2026-12-05: "stronger on average,
  // smaller ones rarer"): its energy's median 1.65, a tenth under 0.7, a tenth over 7; about one ground flash in ten
  // a positive one, about three times stronger still.
  const gauss = Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random());
  const positive = kind === 'ground' && random() < 0.1;
  // A flash within the cloud carries weaker currents than a ground strike's return stroke.
  const energy = Math.min(30, Math.exp(0.5 + (gauss < 0 ? 0.7 : 1.2) * gauss) * (positive ? 3 : 1) * (kind === 'cloud' ? 0.4 : 1));
  // How much it rips close by: its channel's tortuousness, its own (some strikes tear, others boom); a flash within
  // the cloud less on the whole, though one low overhead cracks too.
  const rip = Math.min(4, Math.exp(0.8 * (Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random()))) * (kind === 'cloud' ? 0.6 : 1));
  // How crisp its hits and how distinct its peals, its own (the channel's kinks and lie): from smeared to crisp, from
  // one roar to separate claps, most in between.
  const crisp = random();
  const peals = random() ** 2;
  return {
    distance: d,
    delay: (first * 1000) / speed,
    speed,
    // The physics' loudness by its distance, squeezed into the game's range; and its own strength kept wider (four
    // fifths of its dB, outside the squeeze): flashes at one distance differ by 10 dB and more, as real ones do.
    level: Math.min(1, gameLevel(thunderSpl(first, air) + spread) * energy ** 0.4),
    crack: clamp01((2 - first) / 1.7),
    bolt: { seed: own, distance: d, bearing: (Math.max(-1, Math.min(1, pan)) * Math.PI) / 3, cloud, kind, absorb: air.absorb, pitch: air.pitch, energy, positive, rip, micro: 1 - 0.7 * crisp, beam: 1 + 2 * peals, along: 0.15 - 0.1 * peals },
  };
}

const sidePan = (x: number) => Math.max(-0.85, Math.min(0.85, x));

/**
 * The storm's cloud base over the gate (km): the sky's low deck (world.cloudBase), lower the wetter the storm (the air
 * near saturation condenses low: under a downpour's cell about half of it, a few hundred metres on Earth), higher in
 * a dry one (desert storms' high bases, about twice it).
 */
export function stormBase(world: SoundWorld, c: Conditions): number {
  const wet = clamp01((c.weather.rain + c.weather.snow) * 1.3);
  return world.cloudBase * (1.8 - 1.35 * wet);
}

/**
 * Thunder: each flash the scene shows (shared stormFlashes, at the scene's strength and power), heard after its distance's delay.
 * Those in the middle of a cell's outbreak are compact (Bolt.compact): their rumbles run into one.
 */
function thunders(env: Environment, world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  const hits: Hit[] = [];
  const { sky } = fury(c);
  // (A violent one's lets go sooner: it strikes so often that its rolls would run into one, and no lull be left to fear the next.)
  const held = thunderstorm(c.weather) * 0.6 * (1 - sky);
  for (const flash of stormFlashes(world.seed, from - THUNDER_LOOKBACK, to, c.lightning, c.weather.power)) {
    if (flash.distance > THUNDER_RANGE) continue;
    const pan = sidePan((flash.x - 0.5) * 1.6);
    const thunder = inWater(world, fiercer(thunderOf(world.seed, flash.id, flash.distance, c.speed, pan, flash.ground ? 'ground' : 'cloud', thunderAir(env.atmosphere, c.speed), stormBase(world, c)), held, sky));
    const at = flash.at + thunder.delay * 1000;
    if (at >= from && at < to) hits.push({ id: `thunder:${flash.id}`, at, voice: 'thunder', pan, thunder: inOutbreak(thunder, flash) });
  }
  return hits;
}

/**
 * A thunderstorm's thunder over its rain (`held` 0 to 1, 0.6 an ordinary world's at its fullest, none a violent one's): louder, held and heard whole (thunder.ts heavier), less of it lost on
 * the way. A violent world's (`sky`: furyOf) deeper still, and a strike within a few kilometres as loud as there is room for.
 */
const fiercer = (thunder: Thunder, held: number, sky: number): Thunder =>
  held + sky > 0
    ? {
        ...thunder,
        level: Math.min(1, Math.max(thunder.level * (1 + 2.4 * Math.max(held, 0.6 * sky)), sky * clamp01(1.5 - thunder.distance / 3.5))),
        bolt: { ...thunder.bolt, fierce: held, absorb: (thunder.bolt.absorb ?? 1) * (1 - 0.6 * Math.max(held, sky)), energy: Math.min(30, (thunder.bolt.energy ?? 1) * (1 + 2 * sky)) },
      }
    : thunder;

/** A flash's thunder as its cell's outbreak has it: only its first and its last may spread far through the cloud. */
export const inOutbreak = (thunder: Thunder, { nth, of }: { nth: number; of: number }): Thunder => (nth > 0 && nth < of - 1 ? { ...thunder, bolt: { ...thunder.bolt, compact: true } } : thunder);

/**
 * Far thunder, from flashes the gate doesn't see: a storm coming or going beyond the horizon, towering clouds
 * elsewhere, a storm's flashes hidden in its cloud. A rumble now and then, or a far cell breaking out (as shared
 * flashesOf has them: about three flashes a minute at full), 9 to 22 km off, from the side the storm is (upwind, where
 * the weather comes from).
 */
function farThunders(env: Environment, world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  const strength = Math.max(c.farStorm, 0.6 * c.lightning);
  return flashesOf({ seed: world.seed, salt: 500, strength, direction: c.wind.direction, middle: 15.5, spread: 5.5, rate: 0.055 * flashPace(c.weather.power) }, from, to).map((flash) => {
    const pan = sidePan((flash.x - 0.5) * 1.7);
    const thunder = inWater(world, thunderOf(world.seed, -flash.id, Math.min(THUNDER_RANGE, Math.max(9, flash.distance)), c.speed, pan, flash.ground ? 'ground' : 'cloud', thunderAir(env.atmosphere, c.speed), world.cloudBase));
    return { id: `far:${flash.id}`, at: flash.at, voice: 'thunder', pan, thunder: inOutbreak(thunder, flash) };
  });
}

/** The thunders due in [from, to): hitsBetween's, for the mixer to make ahead of their moment. */
export function thundersBetween(env: Environment, world: SoundWorld, c: Conditions, from: number, to: number): Extract<Hit, { voice: 'thunder' }>[] {
  if (world.air.level <= 0 || world.kind === 'gateRoom') return [];
  return [...thunders(env, world, c, from, to), ...farThunders(env, world, c, from, to)].filter((h) => h.voice === 'thunder').sort((a, b) => a.at - b.at);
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
  // Thunder wherever the sky's storms reach (under the sea and in a cave through what covers the gate: thunderThrough).
  const hits = world.kind === 'gateRoom' ? baseSounds(world, from, to) : [...thundersBetween(env, world, c, from, to), ...lifeHits(world, c, from, to), ...groundHits(world, c, from, to), ...tempestHits(env, world, c, from, to)];
  // Under water a sound reaches both ears all but at once: it comes from nowhere in particular.
  if (world.kind === 'undersea') for (const hit of hits) if (hit.voice !== 'thunder') hit.pan *= 0.3;
  // (Over the ground, what happens on it fainter: thunder is the sky's.)
  if (c.aloft !== undefined && c.aloft < 1) for (const hit of hits) if (hit.voice !== 'thunder') hit.level *= c.aloft;
  return hits.sort((a, b) => a.at - b.at);
}

// ------------------------------------------------------------------------------------------ water and ground

/** The moment as the ground takes it (ground.ts). */
export function groundMoment(c: Conditions): GroundMoment {
  return { sun: c.sun, rising: c.rising, temperature: c.weather.temperature, wind: c.wind.speed, snowCover: c.snowCover, rain: c.weather.rain, wet: c.wet, aurora: c.aurora };
}

/**
 * The sea on the shore in this mean wind (m/s; a sea doesn't rise and fall with each gust). `size`: 0.5 in a calm, 1 from a strong breeze;
 * `loud`: what a storm adds to it (the owner, 2026-12-07: "on a beach front like this, crashing waves should be very loud"), 5 dB in a
 * gale, 18 in a violent world's hurricane; `heavy`, 0 to 1: how far past a gale's its waves are, deeper, longer, one on top of the other.
 */
/** How far the surf breaks from the 2D game's ear on a beach (m): its waves' level is given there. */
const SHORE = 40;
/** How much of the surf reaches an ear so far from its shore (m, none given: the 2D game's beach): its spreading, as a line of breakers'. */
export const shoreNear = (far: number | undefined) => (far === undefined ? 1 : Math.sqrt(SHORE / Math.max(SHORE, far)));

export function seasOf(mean: number): { size: number; loud: number; heavy: number } {
  const heavy = clamp01((mean - 20) / 18);
  return { size: 0.5 + 0.5 * clamp01((mean - 2) / 13), loud: 10 ** ((5 * clamp01((mean - 9) / 11) + 13 * heavy) / 20), heavy };
}

/**
 * The water's and the ground's beds (docs/SOUND_PLAN.md, phase 3): each texture as loud as it is now (ground.ts
 * textureLevel: lapping in the wind, not frozen; marsh gas in the warmth; a salt crust at dawn and dusk), a lava
 * lake's steam where the rain falls on it; the surf's far wash, more in the wind; a rocky world's pillars sounding in it.
 */
export function groundBeds(world: SoundWorld, c: Conditions): Bed[] {
  if (world.features.length === 0) return [];
  const m = groundMoment(c);
  const beds: Bed[] = [];
  const harder = shaken(fury(c).wind, m.wind);
  for (const f of world.features) {
    if (f.kind === 'texture') {
      const level = f.level * textureLevel(f.texture.id, m) * (f.rain ? clamp01(2 * m.rain) : 1) * (f.melts ? clamp01((m.temperature + 6) / 7) : 1);
      if (level > 0) beds.push({ id: f.texture.id, voice: 'texture', level, params: { rain: c.weather.rain, wet: f.wet ?? 0.2 }, texture: f.texture });
    } else if (f.kind === 'sea') {
      // The water's drone and swell, the rain on the surface above a dull drumming in the shallows (none in the deep: hushed, its
      // creature heard over it).
      beds.push({ id: 'sea', voice: 'sea', level: f.depth > 100 ? 0.032 : 0.07, params: { depth: f.depth, period: f.period, rain: f.depth > 100 ? 0 : c.weather.rain * (f.depth > 12 ? 0.5 : 1) } });
    } else if (f.kind === 'steam') {
      beds.push({ id: 'steam', voice: 'steam', level: f.level, params: {} });
    } else if (f.kind === 'falls') {
      beds.push({ id: 'falls', voice: 'falls', level: 0.08 * (f.fed ? 0.5 + 0.5 * clamp01((m.temperature + 15) / 17) : clamp01((m.temperature + 9) / 11)), params: {} });
    } else if (f.kind === 'draught') {
      // (The pressure outside drives it, a wind there a little more.)
      beds.push({ id: 'draught', voice: 'breath', level: 0.04 + 0.02 * clamp01((m.wind - 2) / 12), params: { wind: 1, rain: 0 }, tones: { pitches: f.pitches, q: 4 } });
    } else if (f.kind === 'breath') {
      // The air moaning in the cave's mouth as the wind blows outside, the rain outside muffled through it.
      const level = 0.06 * Math.max(clamp01((m.wind - 2) / 12) ** 1.2, 0.3 * clamp01(c.weather.rain * 2)) * harder;
      if (level > 0) beds.push({ id: 'breath', voice: 'breath', level, params: { wind: clamp01((m.wind - 2) / 12), rain: c.weather.rain }, tones: { pitches: f.pitches, q: 4 } });
    } else if (f.kind === 'surf') {
      const seas = seasOf(c.wind.mean);
      const level = 0.05 * seas.size * (1 - seaIce(m.temperature)) * seas.loud * shoreNear(f.far);
      if (level > 0) beds.push({ id: 'wash', voice: 'wash', level, params: { period: f.period, heavy: seas.heavy } });
    } else if (f.kind === 'tones') {
      const level = 0.07 * clamp01((m.wind - 4) / 12) ** 1.5;
      if (level > 0) beds.push({ id: 'pillars', voice: 'tones', level, params: {}, tones: { pitches: f.pitches, q: f.q } });
    }
  }
  return beds;
}

/**
 * The water's and the ground's events due in [from, to) of server time, each drawn from its own seeded random (the
 * same for every player): a wave each swell's period (bigger in the wind); each geyser once in its interval; a far
 * volcano's boom most of its intervals; the ice's, a crystal plain's and the snow's events as often a minute as they
 * are now (ground.ts eventsPerMinute), in slots of 5 s. As loud as each is near, its highs as far through the air.
 */
export function groundHits(world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  if (world.features.length === 0) return [];
  const m = groundMoment(c);
  const hits: Hit[] = [];
  const air = (metres: number) => Math.min(16000, airCutoff((metres / 1000) * world.air.absorb));
  const slots = (length: number, salt: number, each: (slot: number, random: () => number) => void) => {
    for (let slot = Math.floor(from / length); slot * length < to; slot++) each(slot, seededRandom(Math.imul(world.seed, 3371) ^ Math.imul(slot, 0x2c1b3c6d) ^ Math.imul(salt, 0x165667b1), 97));
  };
  const push = (id: string, at: number, strike: Strike, level: number, pan: number, metres: number, echo: number) => {
    if (at >= from && at < to) hits.push({ id, at, voice: 'strike', pan, level, strike, cutoff: air(metres), echo });
  };
  world.features.forEach((f, k) => {
    const salt = surfSalt(k);
    switch (f.kind) {
      case 'surf': {
        // (None breaks once the sea has frozen over.)
        const seas = seasOf(c.wind.mean);
        const size = seas.size * (1 - seaIce(m.temperature));
        if (size <= 0.02) break;
        const length = f.period * 1000;
        for (let slot = Math.floor(from / length); slot * length < to; slot++) {
          const w = surfWave(world.seed, salt, f.period, slot);
          const s = size * w.size;
          const [near, far, side] = [shoreNear(f.far), f.far ?? SHORE, f.side];
          const pan = (p: number) => (side === undefined ? p : Math.max(-1, Math.min(1, side + 0.25 * p)));
          push(`wave:${slot}`, w.at, waveOf(s + seas.heavy, f.cliffs, w.take, w.pace), 0.12 * s * seas.loud * near, pan(w.pan), far, f.cliffs ? 0.5 : 0.2);
          // A heavy sea never lets up: between two of them, another farther along the shore.
          if (seas.heavy > 0.25) push(`wave:${slot}:far`, w.at + length * (0.42 + 0.16 * (w.size - 0.85) * 3.3), waveOf(s + seas.heavy, f.cliffs, 1 + (w.take % 5), 2 - w.pace), 0.065 * s * seas.loud * near, pan(w.pan > 0 ? -0.85 : 0.85), far + 50, 0.4);
        }
        break;
      }
      case 'geysers':
        f.geysers.forEach((geyser, i) => {
          const length = geyser.interval * 60_000;
          slots(length, salt + i + 1, (slot, r) => {
            const strike = geyserStrike(r);
            push(`geyser:${i}:${slot}`, slot * length + r() * Math.max(0, length - strike.length * 1000), strike, 0.16 * Math.min(1, 100 / geyser.distance), geyser.pan, geyser.distance, 0.3);
          });
        });
        break;
      case 'eruptions': {
        const length = f.interval * 60_000;
        slots(length, salt, (slot, r) => {
          if (r() > 0.75) return;
          const km = f.distance[0] + (f.distance[1] - f.distance[0]) * r();
          push(`boom:${slot}`, (slot + 0.8 * r()) * length, boomStrike(km, r), 0.3 * Math.min(1, 6 / km), -0.8 + 1.6 * r(), km * 1000, 0.5);
        });
        break;
      }
      case 'tremors': {
        const length = 60_000;
        slots(length, salt, (slot, r) => {
          if (r() > f.perHour / 60) return;
          push(`tremor:${slot}`, (slot + 0.8 * r()) * length, tremorStrike(r), 0.2, -0.5 + r(), 300, 0.4);
        });
        break;
      }
      case 'drops':
        f.points.forEach((point, i) =>
          slots(point.period * 1000, salt + i + 1, (slot, r) => push(`drop:${i}:${slot}`, (slot + 0.5 + 0.12 * (r() - 0.5)) * point.period * 1000, caveStrike('drop', r, point.seed), DROP_LEVEL * (0.8 + 0.2 * r()) * textureLevel('drips', m), point.pan, 15, 1)),
        );
        break;
      case 'cave':
        f.events.forEach((kind, i) => {
          const chance = eventsPerMinute(kind, m) / 12;
          slots(5000, salt + i + 1, (slot, r) => {
            if (r() >= chance) return;
            const at = (slot + 0.9 * r()) * 5000;
            const metres = 6 + 50 * r() ** 2;
            push(`${kind}:${slot}`, at, caveStrike(kind, r), CAVE_LEVEL[kind] * Math.min(1, 12 / metres), -0.8 + 1.6 * r(), metres, 0.9);
          });
        });
        break;
      case 'kelp':
      case 'crystalDrips':
      case 'ice':
      case 'shards':
      case 'glass':
      case 'snowfall':
      case 'aurora':
      case 'wood': {
        const kinds =
          f.kind === 'wood' ? f.events :
          f.kind === 'ice' ? (f.sea ? (['iceBoom', 'creak', 'ping'] as const) : (['crack', 'groan'] as const))
          : f.kind === 'shards' || f.kind === 'crystalDrips' ? (['chime'] as const)
          : f.kind === 'glass' ? (['tick'] as const)
          : f.kind === 'kelp' ? (['creak'] as const)
          : f.kind === 'aurora' ? (['crackle', 'clap'] as const)
          : (['snow'] as const);
        // A cave's ice is quieter than a glacier's in the open (`rate`); a crystal cave's crystals ring as its drips
        // fall on them (two a minute), the kelp creaks with the swell (one and a half), whatever the wind.
        const rate = f.kind === 'ice' ? (f.rate ?? 1) : 1;
        kinds.forEach((kind, j) => {
          const expected = (f.kind === 'crystalDrips' ? f.perMinute : f.kind === 'kelp' ? 1.5 : eventsPerMinute(kind, m) * rate) / 12;
          if (expected <= 0) return;
          slots(5000, salt + j + 1, (slot, r) => {
            const count = Math.floor(expected) + (r() < expected - Math.floor(expected) ? 1 : 0);
            for (let n = 0; n < count; n++) {
              const strike = kind === 'chime' ? chimeStrike(r) : kind === 'tick' ? tickStrike(r) : kind === 'snow' ? snowStrike(r) : kind === 'crackle' || kind === 'clap' ? auroraStrike(kind, r) : kind === 'timber' || kind === 'branch' || kind === 'deadFrond' || kind === 'litter' ? woodStrike(kind, world.seed, Math.cos(c.wind.direction) < 0 ? -1 : 1, r) : iceStrike(kind, r);
              const near = f.kind === 'wood' || kind === 'tick' || kind === 'snow' || kind === 'chime' || kind === 'crackle' || kind === 'clap';
              const metres = near ? 8 + 60 * r() : 30 + 370 * r();
              const level = STRIKE_LEVEL[kind] * Math.min(1, (near ? 10 : 40) / metres);
              push(`${kind}:${slot}:${n}`, (slot + r() * 0.9) * 5000, strike, level, -0.9 + 1.8 * r(), metres, 0.25 + 0.3 * clamp01(metres / 300));
            }
          });
        });
        break;
      }
      default:
        break;
    }
  });
  return hits;
}

/** What else a violent storm does, at its worst: how many a minute, how loud, between what distances (m). */
const TEMPEST_HITS = { crash: { perMinute: 2.6, level: 1.6, metres: [18, 110] }, debris: { perMinute: 15, level: 1.1, metres: [5, 40] }, pelt: { perMinute: 2.4, level: 0.9, metres: [9, 12] } } as const;

/**
 * A violent storm's blows due in [from, to) (tempest.ts), the same for every player: each squall heard coming, then landing as
 * the wind strikes (shared `squallsBetween`: the trees are thrown over and the rain flung then); the gate straining under the biggest; trees coming down where there are tall ones; stones and broken wood flying
 * past the way the wind blows, some of it into the gate. More of it all as a gust blows.
 */
export function tempestHits(env: Environment, world: SoundWorld, c: Conditions, from: number, to: number): Hit[] {
  const { wind } = fury(c);
  if (world.kind !== 'open' || wind <= 0) return [];
  const hits: Hit[] = [];
  const { mean } = c.wind;
  const speedAt = (t: number) => windAt(env, world.seed, t, c.weather).speed;
  const way = Math.cos(c.wind.direction) < 0 ? -1 : 1;
  const push = (id: string, at: number, strike: Strike, level: number, pan: number, metres: number, echo: number) => {
    if (at >= from && at < to) hits.push({ id, at, voice: 'strike', pan, level, strike, cutoff: Math.min(16000, airCutoff((metres / 1000) * world.air.absorb)), echo });
  };
  const squalls = squallsBetween(world.seed, from - 24_000, to + 8000);
  for (const q of squalls) {
    // (None is heard landing in the middle of a great one.)
    if (squalls.some((g) => g.great && g !== q && q.at > g.at && q.at < g.at + g.rise + g.hold + 1.5 * g.decay)) continue;
    const random = seededRandom(Math.imul(world.seed, 4177) ^ Math.imul(q.id, 0x27d4eb2d), 131);
    const kind = q.great ? 'onslaught' : 'slam';
    const strike = tempestStrike(kind, random, 'stone', way);
    // (It lands half way up the wind's rise.)
    push(`${kind}:${q.id}`, q.at + 0.5 * q.rise - (1000 * (q.great ? ONSLAUGHT_LANDS : SLAM_LANDS)) / (strike.pace ?? 1), strike, 1.5 * Math.sqrt(wind) * Math.min(1.4, q.size), 0, 10, 0.3);
    if (q.great || (q.size > 0.85 && random() < 0.6)) push(`strain:${q.id}`, q.at + q.rise + 250 * random(), tempestStrike('strain', random), 0.75 * wind * q.size, 0.2 - 0.4 * random(), 10, 0.5);
  }
  const woods = world.features.some((f) => f.kind === 'wood' && f.events.includes('timber'));
  (Object.keys(TEMPEST_HITS) as (keyof typeof TEMPEST_HITS)[]).forEach((kind, k) => {
    if (kind === 'crash' && !woods) return;
    const { perMinute, level, metres: [near, far] } = TEMPEST_HITS[kind];
    const LENGTH = 2000;
    for (let slot = Math.floor(from / LENGTH); slot * LENGTH < to; slot++) {
      const random = seededRandom(Math.imul(world.seed, 5309) ^ Math.imul(slot, 0x2c1b3c6d) ^ Math.imul(k + 1, 0x165667b1), 137);
      const at = (slot + random()) * LENGTH;
      // (Hardly anything flies in a lull, most of it in the gusts.)
      if (random() >= (perMinute / (60_000 / LENGTH)) * wind * Math.min(3, (speedAt(at) / mean) ** 2.5)) continue;
      const metres = near + (far - near) * random() ** 1.5;
      const strike = tempestStrike(kind, random, random() < (woods ? 0.7 : 0.2) ? 'wood' : 'stone', way);
      push(`${kind}:${slot}`, at, strike, level * (near / metres) ** 0.6 * (0.6 + 0.4 * random()), kind === 'crash' ? -0.8 + 1.6 * random() : 0, metres, kind === 'debris' ? 0.2 : 0.5);
    }
  });
  return hits;
}

/** How loud each kind of the ground's events is near (the game's scale, at its nearest). */
/** A lone cave drop, as loud as the drips' own; a cave's other events. */
const DROP_LEVEL = 0.08;
const CAVE_LEVEL = { stone: 0.05, spall: 0.07, sizzle: 0.04, frost: 0.025 } as const;
const STRIKE_LEVEL = { crack: 0.12, groan: 0.06, iceBoom: 0.1, creak: 0.04, ping: 0.06, chime: 0.025, tick: 0.02, snow: 0.05, crackle: 0.03, clap: 0.025, timber: 0.07, branch: 0.07, deadFrond: 0.06, litter: 0.05 } as const;
