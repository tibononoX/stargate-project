// The soundscape round the ear in a 3D world, each part from where it is (docs/sound-plan/08; the owner, 2026-12-13: "start transposing the 2D audio
// of biomes to the 3D game world, since it now has multiple biomes and day/night cycles", "make sure it's localized too"). What lives and grows on
// the land is heard from the land it lives and grows on: each biome round the ear (its cover, as the 2D sound world it is painted after) as much as
// it fills the land round, from its side; each of its singers' individuals living in its own patch of that biome, every call from there, as loud and
// as dull as it is far. Heard through a ring of sounds round the ear (`SIDES`, spatial/scene.ts emitters, world-fixed: turning the head turns them
// round it, as an ambisonic bed decoded to speakers is): a way between two of them is shared between both at equal power. Pure.
import { seededRandom } from '@stargate/shared';
import { SONGS, activity, songOf } from '../ambience/life.ts';
import { lifeBeds, lifeMoment, plantBeds, type Bed, type Conditions, type Hit } from '../ambience/score.ts';
import { airCutoff } from '../ambience/thunder.ts';
import type { SoundWorld } from '../ambience/world.ts';
import type { Heard } from './paths.ts';

/** How many sounds ring the ear. */
export const SIDES = 6;
/** How far from the ear they stand (m): near enough to come at once, far enough to be heard from a side. */
export const RING = 12;
/** How what goes out of them is heard: as it is at the ring (its own distance is in it already), no louder nearer. */
export const AROUND: Heard = { reference: RING, nearest: RING };
/** Off how many of the land's slopes each is heard (spatial/scene.ts: the gate's five): a call's echo off a cliff, cheaply. */
export const AROUND_ECHOES = 2;
/** The way to side `k`, radians in the chart's frame (x along its cosine, z along its sine). */
export const sideWay = (k: number) => (2 * Math.PI * k) / SIDES;

/** A way's share on each side, amplitudes (their squares sum to 1): the two sides it lies between, at equal power. */
export function onSides(way: number): number[] {
  const out = new Array<number>(SIDES).fill(0);
  const t = ((((way / (2 * Math.PI)) % 1) + 1) % 1) * SIDES;
  const k = Math.floor(t) % SIDES;
  const f = t - Math.floor(t);
  out[k] = Math.cos((f * Math.PI) / 2);
  out[(k + 1) % SIDES] = Math.sin((f * Math.PI) / 2);
  return out;
}

/**
 * Where the land round the ear is looked at for what covers it: so many ways out, at these distances (m), log-spaced: a uniform crowd of
 * singers gives as much from each (as many more each ring as each is fainter). How much each ring counts, for what is heard from far (`wide`: life's
 * choruses and drones, the farther rings past some 100 m lost to the air and the ground) and for what is heard only near (`near`: the plants in the wind).
 */
export const FIELD = { ways: 16, rings: [5, 14, 35, 80, 180], wide: [1, 1, 1, 0.8, 0.45], near: [1, 1, 0.55, 0.15, 0.03] } as const;

/** A biome heard round the ear: its sound world, and how much of each side's sound it is (power shares, `wide` and `near`). */
export type Round = { key: string; world: SoundWorld; wide: number[]; near: number[] };

/** What a place of the chart is covered with, to the ear: its sound world and its key (the same world, the same key), or none (the sea). */
export type CoverAt = (x: number, z: number) => { key: string; world: SoundWorld } | null;

/** The biomes round the ear at (x, z), each with its share of each side's sound (`FIELD`). */
export function roundEar(x: number, z: number, coverAt: CoverAt): Round[] {
  const found = new Map<string, Round>();
  let [wideAll, nearAll] = [0, 0];
  for (const [i, r] of FIELD.rings.entries()) {
    for (let w = 0; w < FIELD.ways; w++) {
      // (Each ring turned half a step from the last: no line of samples straight out.)
      const way = ((w + (i % 2) / 2) * 2 * Math.PI) / FIELD.ways;
      const [wide, near] = [FIELD.wide[i]!, FIELD.near[i]!];
      wideAll += wide;
      nearAll += near;
      const here = coverAt(x + r * Math.cos(way), z + r * Math.sin(way));
      if (!here) continue;
      let round = found.get(here.key);
      if (!round) found.set(here.key, (round = { key: here.key, world: here.world, wide: new Array<number>(SIDES).fill(0), near: new Array<number>(SIDES).fill(0) }));
      onSides(way).forEach((g, k) => {
        round.wide[k]! += wide * g * g;
        round.near[k]! += near * g * g;
      });
    }
  }
  for (const round of found.values())
    for (let k = 0; k < SIDES; k++) {
      round.wide[k]! /= wideAll;
      round.near[k]! /= nearAll;
    }
  return [...found.values()];
}

/** A bed or a hit heard round the ear: its sound, and its amplitude on each side. */
export type Placed<T> = { of: T; sides: number[] };

/** At most this many of the biomes' beds play round the ear: the quietest go first. */
export const MOST_BEDS = 10;

/**
 * The beds of the biomes round the ear (`roundEar`): each one's choruses and drones (score.ts lifeBeds) from wherever it is within some 200 m,
 * its plants in the wind (plantBeds) from where it is near; as loud as the 2D game has them where one stands in it, by how much of the land round it
 * fills (power), so high over the ground (`Conditions.aloft`).
 */
export function bedsRound(rounds: readonly Round[], c: Conditions): Placed<Bed>[] {
  const aloft = c.aloft ?? 1;
  const out: Placed<Bed>[] = [];
  for (const round of rounds) {
    if (round.world.air.level <= 0 || round.world.kind !== 'open') continue;
    const each = (beds: Bed[], shares: number[]) => {
      const sides = shares.map(Math.sqrt);
      for (const bed of beds) out.push({ of: { ...bed, id: `${round.key}:${bed.id}`, level: bed.level * aloft }, sides });
    };
    each(lifeBeds(round.world, c), round.wide);
    each(plantBeds(round.world, c), round.near);
  }
  const loud = (p: Placed<Bed>) => p.of.level * Math.hypot(...p.sides);
  return out
    .filter((p) => loud(p) > 0)
    .sort((a, b) => loud(b) - loud(a))
    .slice(0, MOST_BEDS);
}

/** The land is split into patches this wide (m), each with its own singers, where they stay. */
export const PATCH = 40;
/** Singers are heard from patches within this (m); a far singer's call (a howl) from as far as the 2D game has it, its way fixed on the land. */
export const REACH = 180;
/** How far round the 2D game's scene its singers' individuals are (m): each stands for so much land (life.ts, 12 to 120 m). */
const SCENE = 120;
/** A slot of life's hits (ms), as score.ts lifeHits: each individual sings at most one phrase in each. */
const SLOT = 5000;

/** How a call is heard from (x, z), from 15 m (its level's distance): the land between, the air (spatial/paths.ts `direct`); none: as far alone has it. */
export type HeardFrom = (x: number, z: number, far: number) => { gain: number; cutoff: number };

const mix = (...n: number[]) => n.reduce((h, v) => Math.imul(h ^ v, 0x2c1b3c6d) ^ (h >>> 15), 0x165667b1);

/**
 * Life's phrases due in [from, to) of server time round the ear (x, z), each from where its singer lives: every patch of the land within REACH
 * has its own of its biome's singers (as many as the 2D game's scene has over as much land), each at its own place in it, where it stays; each sings
 * as often as the 2D game's (life.ts activity, the gate's hush), drawn from the planet's, the patch's, the singer's and the slot's seed (every player
 * hears the same bird at the same second, from the same tree). A far singer (a howl, life.ts SONGS `far`) of the biome where the ear is, as far as
 * the 2D game has it, its way fixed on the land. As loud as it is near (its loudness at 15 m over its distance, `heard` the land between), its highs
 * as far through the air as it is, so high over the ground (`Conditions.aloft`).
 */
export function songsRound(x: number, z: number, from: number, to: number, c: Conditions, seed: number, coverAt: CoverAt, heard?: HeardFrom): Placed<Hit>[] {
  if (to <= from) return [];
  const m = lifeMoment(c);
  const aloft = c.aloft ?? 1;
  const hush = 1 - Math.min(1, Math.max(0, c.hush));
  const out: Placed<Hit>[] = [];
  const sing = (world: SoundWorld, k: number, place: number, at: { x: number; z: number } | { way: number; far: number }, salt: number) => {
    const singer = world.life.singers[k]!;
    const chance = (activity(singer, m) * singer.rate * hush) / (60_000 / SLOT);
    if (chance <= 0) return;
    const [dx, dz] = 'way' in at ? [Math.cos(at.way) * at.far, Math.sin(at.way) * at.far] : [at.x - x, at.z - z];
    const far = Math.max(1, Math.hypot(dx, dz));
    for (let slot = Math.floor(from / SLOT); slot * SLOT < to; slot++) {
      const random = seededRandom(mix(seed, place, singer.seed, salt, slot), 89);
      if (random() >= chance) continue;
      const song = songOf(singer, Math.floor(random() * singer.songs), random);
      const when = slot * SLOT + random() * Math.max(0, SLOT - song.length * 1000);
      if (when < from || when >= to) continue;
      const by = heard && !('way' in at) ? heard(at.x, at.z, far) : { gain: Math.min(1, 15 / far), cutoff: Math.min(16000, airCutoff((far / 1000) * world.air.absorb)) };
      const level = singer.level * by.gain * aloft;
      if (level <= 0) continue;
      const hit: Hit = { id: `life:${singer.id}:${place}:${salt}:${slot}`, at: when, voice: 'song', pan: 0, level, song, cutoff: by.cutoff, echo: 0.15 + 0.5 * Math.min(1, far / 150) };
      out.push({ of: hit, sides: onSides(Math.atan2(dz, dx)) });
    }
  };
  // Each patch round the ear and its own singers.
  const share = (PATCH * PATCH) / (Math.PI * SCENE * SCENE);
  const [i0, i1, j0, j1] = [Math.floor((x - REACH) / PATCH), Math.floor((x + REACH) / PATCH), Math.floor((z - REACH) / PATCH), Math.floor((z + REACH) / PATCH)];
  for (let i = i0; i <= i1; i++)
    for (let j = j0; j <= j1; j++) {
      const [cx, cz] = [(i + 0.5) * PATCH, (j + 0.5) * PATCH];
      if (Math.hypot(cx - x, cz - z) > REACH + PATCH) continue;
      const here = coverAt(cx, cz);
      if (!here || here.world.kind !== 'open' || here.world.air.level <= 0) continue;
      const place = mix(i, j);
      here.world.life.singers.forEach((singer, k) => {
        if (SONGS[singer.kind]?.far) return;
        singer.individuals.forEach((_, n) => {
          const lives = seededRandom(mix(seed, place, singer.seed, n), 97);
          if (lives() >= share) return;
          const at = { x: i * PATCH + lives() * PATCH, z: j * PATCH + lives() * PATCH };
          if (Math.hypot(at.x - x, at.z - z) <= REACH) sing(here.world, k, place, at, n);
        });
      });
    }
  // The far singers of where the ear is.
  const where = coverAt(x, z);
  if (where && where.world.kind === 'open' && where.world.air.level > 0)
    where.world.life.singers.forEach((singer, k) => {
      if (!SONGS[singer.kind]?.far) return;
      singer.individuals.forEach((who, n) => sing(where.world, k, -1, { way: seededRandom(mix(seed, singer.seed, n), 101)() * 2 * Math.PI, far: who.distance }, n));
    });
  return out.sort((a, b) => a.of.at - b.of.at);
}
