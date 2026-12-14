// The soundscape's buffers, each made by a job (docs/SOUND_PLAN.md, phase 6): the noises and drops every voice shares,
// the hailstones, a species' chorus, the ground's textures, the places' echoes, each thunder. Pure: the same job gives
// the same samples wherever it runs. They take 5 to 170 ms each: renderer.ts runs them in a worker (renderWorker.ts),
// off the page's thread, so nothing on the screen waits for a sound.
import { seededRandom } from '@stargate/shared/random';
import { convolve, convolverScale, echoOf, halved, type Echo } from './convolve.ts';
import { DRONE_LOOPS, renderChorus, renderDrone } from './creatures.ts';
import { renderTexture } from './groundTextures.ts';
import type { MadeEvent, Texture } from './ground.ts';
import type { Chorus, Drone } from './life.ts';
import { renderSong, wings, type SongSpec } from './vocal.ts';
import { drops, hailstones, impulseResponse, noise, outdoorImpulse, type HailSurface } from './textures.ts';
import { heavier, limitThunder, renderThunder, thunderEnvelope, thunderLoudness, type Bolt, type ThunderTuning } from './thunder.ts';
import { DROP_SECONDS, Field, dropField, even, type DropField } from './waterDrops.ts';
import { evented, farSurf, torrent, waterEvent } from './liquids.ts';
import { caveEvent, isCaveEvent } from './caves.ts';
import { SEA_RATE, seaLoop, type Water } from './undersea.ts';
import { FOLEY_RATE, renderStrip, type FoleyStrip } from './foleySounds.ts';
import { KEY_RATE, keyStrip } from '../keyboard/clicks.ts';
import { tunnelPart, type TunnelPart } from '../wormhole/sound.ts';
import { isTempestEvent, isTempestLoop, tempestEvent, tempestLoop, type TempestLoop } from './tempest.ts';
import { airLoop, plantLoop, woodEvent, type PlantKind, type PlantLayer } from './plants.ts';
import { synthMade, type Made } from './madeSound.ts';

/** The buffers every voice shares, made by code once per audio context (a few seconds each). */
export type BufferName = 'white' | 'pink' | 'brown' | 'patter' | 'ash' | 'hailHard' | 'hailSoft' | 'hailLeaves' | 'torrent' | 'surf' | 'air' | Water | DropField | TempestLoop;

const BUFFER_SALT: Record<BufferName, number> = { white: 1, pink: 2, brown: 3, patter: 4, ash: 7, hailHard: 9, hailSoft: 10, hailLeaves: 11, hailWater: 12, waterFine: 13, waterBig: 14, puddle: 15, dripLeaves: 16, dripGround: 17, dripWater: 18, dripShower: 19, torrent: 20, surf: 21, air: 22, seaReef: 23, seaKelp: 24, seaDeep: 25, hailPuddle: 26, roar: 27, lash: 28, growl: 29, shatter: 30 };
/** Hail's textures' rate (Hz): nothing in them above about 10 kHz; half the work and memory of 48 kHz. */
const HAIL_RATE = 24000;
/** Each surface's hailstones (textures.ts hailstones): its buffer, and how many fall on it a second in one layer. */
export const HAIL: Record<HailSurface, { buffer: BufferName; perSecond: number }> = {
  hard: { buffer: 'hailHard', perSecond: 280 },
  soft: { buffer: 'hailSoft', perSecond: 240 },
  leaves: { buffer: 'hailLeaves', perSecond: 90 },
};

export type Job =
  /** One of the buffers every voice shares, for a context at `rate`. */
  | { kind: 'shared'; name: BufferName; rate: number }
  | { kind: 'chorus'; chorus: Chorus; rate: number; seconds: number; layer: number }
  | { kind: 'texture'; texture: Texture; rate: number; seconds: number; layer: number }
  /** A place's echo (score: world.space): a stereo impulse made from its length and brightness; `salt`, whose (the soundscape's, the gate's). */
  | { kind: 'echo'; rate: number; decay: number; brightness: number; seed: number; salt: number; predelay?: number }
  /** A creature's phrase (vocal.ts), at its own rate. */
  | { kind: 'song'; song: SongSpec }
  /** Bees over a meadow, a floater grove's bladders (creatures.ts). */
  | { kind: 'drone'; drone: Extract<Drone, { kind: 'bees' | 'bladders' }> }
  /** A plant's leaves in the wind (plants.ts): one of its two loops. */
  | { kind: 'plant'; plant: PlantKind; seed: number; layer: PlantLayer; rate: number }
  /** An event made whole: water's (a wave, a geyser, the gate's rush of bubbles under the sea: liquids.ts), birds taking off, wood (a trunk creaking: plants.ts), a cave's (a pebble falling: caves.ts). */
  | { kind: 'event'; event: MadeEvent; rate: number }
  /** A strip of takes of one of the characters' sounds (foleySounds.ts), at its own rate. */
  | { kind: 'foley'; strip: FoleyStrip }
  /** The SGC's keyboard: every take of its keys (keyboard/clicks.ts). */
  | { kind: 'keys' }
  /** A part of what the wormhole sounds like from inside (wormhole/sound.ts): its loops at their own rates, the rest at the context's. */
  | { kind: 'tunnel'; part: TunnelPart; rate: number }
  /** A thunder (thunder.ts), its peaks held `crest` dB over its blast, its spread narrowed to `width` (1 as it is), and its `roll` in the open air. */
  /** A made sound (madeSound.ts: tones and noise, its jumper's drive's), its noise from `seed`. */
  | { kind: 'made'; made: Made; rate: number; seed: number }
  | { kind: 'thunder'; bolt: Bolt; speed: number; rate: number; figures: ThunderTuning; crest: number; width: number; roll?: Roll };

/** A thunder's roll off the land and the cloud base: each octave dying at its own pace, the highs first (textures.ts outdoorImpulse). */
export type Roll = { decay: number; knee: number; seed: number; predelay: number; swell: number };

/** What a job makes: its channels at their rate; a thunder's loudness (its blast's RMS), its loudness over time (RMS every 0.1 s) and its roll (as a ConvolverNode would play it). */
export type Rendered = { channels: Float32Array[]; rate: number; loudness?: number; envelope?: Float32Array; roll?: Float32Array[] };

export function runJob(job: Job): Rendered {
  switch (job.kind) {
    case 'shared':
      return shared(job.name, job.rate);
    case 'chorus':
      return { channels: renderChorus(job.chorus, job.rate, job.seconds, job.layer), rate: job.rate };
    case 'texture':
      return { channels: renderTexture(job.texture, job.rate, job.seconds, job.layer), rate: job.rate };
    case 'echo':
      return { channels: impulseResponse(job.rate, job.decay, job.brightness, seededRandom(job.seed, job.salt), job.predelay), rate: job.rate };
    case 'song': {
      const { samples, rate, right } = renderSong(job.song);
      return { channels: right ? [samples, right] : [samples], rate };
    }
    case 'drone':
      return { channels: renderDrone(job.drone, job.drone.kind === 'bees' ? job.drone.pitch : job.drone.pitches[0]), rate: DRONE_LOOPS[job.drone.kind].rate };
    case 'plant':
      return { channels: plantLoop(job.plant, job.seed, job.layer, job.rate), rate: job.rate };
    case 'event':
      return { channels: eventOf(job.event, job.rate), rate: job.rate };
    case 'foley':
      return { channels: renderStrip(job.strip), rate: FOLEY_RATE };
    case 'keys':
      return { channels: [keyStrip()], rate: KEY_RATE };
    case 'tunnel':
      return tunnelPart(job.part, job.rate);
    case 'made':
      return { channels: [synthMade(job.made, job.rate, job.seed)], rate: job.rate };
    case 'thunder': {
      const channels = renderThunder(job.bolt, job.speed, job.rate, job.figures);
      heavier(channels, job.rate, job.bolt.fierce ?? 0);
      limitThunder(channels, job.rate, job.crest - 4 * (job.bolt.fierce ?? 0));
      if (job.width < 1) narrow(channels, job.width);
      return { channels, rate: job.rate, loudness: thunderLoudness(channels, job.rate), envelope: thunderEnvelope(channels, job.rate), ...(job.roll ? { roll: convolve(channels, rollOf(job.roll, job.rate)) } : {}) };
    }
  }
}

function eventOf(event: MadeEvent, rate: number): [Float32Array, Float32Array] {
  if (event.of === 'wave' || event.of === 'geyser' || event.of === 'rush') return waterEvent(event, rate);
  if (event.of === 'wings') return evented(...wings(event.seed, rate), rate);
  if (isTempestEvent(event)) return evented(...tempestEvent(event, rate), rate);
  return evented(...(isCaveEvent(event) ? caveEvent(event, rate) : woodEvent(event, rate)), rate);
}

/** The last place's roll, ready to convolve (every thunder there has it). */
let lastRoll: { key: string; echo: Echo } | null = null;

function rollOf(roll: Roll, rate: number): Echo {
  const key = JSON.stringify([roll, rate]);
  if (lastRoll?.key === key) return lastRoll.echo;
  // Made at 48 kHz, as a context plays it, then at the thunder's own rate: nothing of a thunder is above half of it.
  const FULL = 48000;
  const sides = outdoorImpulse(FULL, roll.decay, roll.knee, seededRandom(roll.seed, 227), roll.predelay, roll.swell);
  const scale = convolverScale(sides, FULL) * (FULL / rate);
  const half = 2 * rate === FULL;
  if (!half && rate !== FULL) throw new Error(`a thunder at ${FULL} or ${FULL / 2} Hz`);
  const [left, right] = sides.map((side) => (half ? halved(side) : side).map((v) => v * scale)) as [Float32Array, Float32Array];
  const echo = echoOf([left, right]);
  lastRoll = { key, echo };
  return echo;
}

function shared(name: BufferName, rate: number): Rendered {
  const random = seededRandom(0x5a17, BUFFER_SALT[name]);
  const surface = (Object.keys(HAIL) as HailSurface[]).find((k) => HAIL[k].buffer === name);
  if (surface) return { channels: hailstones(surface, HAIL_RATE, 5, HAIL[surface].perSecond, random), rate: HAIL_RATE };
  if (name === 'white' || name === 'pink' || name === 'brown') return { channels: [noise(name, Math.round(rate * 4), random)], rate };
  if (name === 'air') return { channels: airLoop(rate, random), rate };
  if (isTempestLoop(name)) return tempestLoop(name, rate, random);
  if (name === 'seaReef' || name === 'seaKelp' || name === 'seaDeep') {
    const [left, right] = seaLoop(name, random);
    return { channels: even({ left, right }, 14), rate: SEA_RATE };
  }
  if (name === 'torrent') {
    const field = new Field(rate, 6, random);
    torrent(field, 6);
    return { channels: even(field, 14), rate };
  }
  if (name === 'surf') {
    // (Far off, all of it low: a third of the rate does.)
    const field = new Field(16000, 34, random);
    farSurf(field, 34);
    return { channels: even(field, 16), rate: 16000 };
  }
  // (At the context's own rate: played as they are, where a browser resampling a dozen loops costs more than the rain.)
  if (name in DROP_SECONDS) return { channels: dropField(name as DropField, rate, random), rate };
  return { channels: [drops(name as 'patter' | 'ash', rate, 4, name === 'patter' ? 260 : 30, random)], rate };
}

/**
 * A stereo sound's spread narrowed, in place: `width` 1 as it is, 0 the same in both ears (each side keeps its own
 * share, the rest the other's).
 */
export function narrow([left, right]: [Float32Array, Float32Array], width: number): void {
  const own = (1 + width) / 2;
  const other = (1 - width) / 2;
  for (let i = 0; i < left.length; i++) {
    const l = left[i]!;
    const r = right[i]!;
    left[i] = own * l + other * r;
    right[i] = own * r + other * l;
  }
}
