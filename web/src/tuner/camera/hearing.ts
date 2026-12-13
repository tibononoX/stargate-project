// What the ear hears from in Play in 3D (the spatial sound engine, lib/spatial/; docs/SOUND_PLAN.md, "The spatial sound engine"): where the camera is
// and which way it looks, where the gate is (the chart's middle while it is the gate's own: globe.ts `origin`; far off, unheard), the land, and the air
// at that height over the sea, against the air at the gate (the gate's own path through its place already has that). Pure but for the planet's state.
import { LAG, surfaceTemperature, type Environment, type Figure, type WeatherKind } from '@stargate/shared';
import type { SurfaceKind } from '../../lib/character/cues.ts';
import type { Walker } from '../../lib/character/anim/body.ts';
import { sayCue } from '../../lib/character/cues.ts';
import type { Ground } from '../../lib/character/ground.ts';
import type { Mover } from '../../lib/character/moves.ts';
import { groundKind, gripKind } from '../../lib/character/surfaces.ts';
import { coverGround, season, southLater, type Cover } from './cover.ts';
import { planetPlace, type Place } from '../../lib/ambience/engine.ts';
import { landHeard, type Answer } from '../../lib/spatial/land.ts';
import { serverNow } from '../../lib/store.ts';
import { soundWorld, speedOfSound, type Land, type SoundWorld } from '../../lib/ambience/world.ts';
import { aloft, airAt, breezeAt } from '../../lib/spatial/air.ts';
import { towards, type At, type Heights } from '../../lib/spatial/paths.ts';
import { worldNear } from '../../lib/spatial/near.ts';
import type { Hearing } from '../../lib/spatial/scene.ts';
import { origin, planetMade } from './globe.ts';
import { CENTRE, DHD_AT } from './gateWorld.ts';
import { TREE, climates, grassyAt, heightAt, limits, woodedAt } from './land.ts';
import { BODY, ENV, SEED } from './planet.ts';
import { onRockAt, type RockHere } from './rockSolids.ts';

/** Where the gate is heard from when it is not on the chart: beyond any sound's way. */
const AWAY: At = { x: 1e7, y: 0, z: 0 };

let world: { env: Environment; sound: SoundWorld; speed: number } | null = null;
/** The gate's world to the ear (its ground, its air), made again when the planet's place for the gate is. */
export function soundOfWorld() {
  if (world?.env !== ENV) world = { env: ENV, sound: soundWorld(ENV, SEED, false), speed: speedOfSound(ENV.atmosphere, surfaceTemperature(ENV)) };
  return world;
}

/** The land as the ear's ways cross it: the chart's own heights. */
export const landHeights: Heights = (x, z) => heightAt(x, z);

/** How rough each cover is to the wind: its roughness length z0 (m), as wind engineering tables have them (ice, sand, short and tall grass, scrub, woods). */
const ROUGH: Record<Cover, number> = { ice: 0.001, desert: 0.005, steppe: 0.02, meadows: 0.03, tundra: 0.03, 'bare rock': 0.05, savanna: 0.1, taiga: 1, woods: 1, jungle: 1.5 };
/** How far round the ear the land is weighed for its shelter (m). */
const SHELTER = 250;

/**
 * The steady wind where the ear is (air.ts `breezeAt`), so high over the ground, on the land's cover there (its roughness), on a crest or in a
 * hollow (how far the ground there stands over the ground `SHELTER` m round it); and that cover.
 */
function windHere(x: number, z: number, over: number): { wind: number; cover: Cover | null; south: boolean } {
  const y = heightAt(x, z);
  woodedAt(x, z, y, climates.at(x, z, y));
  const cover = TREE.cover;
  let round = 0;
  for (let k = 0; k < 8; k++) round += heightAt(x + SHELTER * Math.cos((k * Math.PI) / 4), z + SHELTER * Math.sin((k * Math.PI) / 4)) / 8;
  return { wind: breezeAt(over, cover ? ROUGH[cover] : 0.03, y - round), cover, south: TREE.south };
}

/** How far from the ear the sea's shore is looked for (m), in how many ways, how often again (once the ear has moved so far, m). */
const SHORE = { reach: 800, ways: 16, steps: 14, again: 15 } as const;
let shore: { x: number; z: number; found: { x: number; z: number; far: number } | null } | null = null;
/**
 * The nearest shore of the sea round a place of the chart, within `SHORE.reach` m: where the land first goes under the sea's level along each way out
 * (none: no sea near, or none on the planet). Looked for again only as the ear moves on.
 */
function shoreNear(x: number, z: number): { x: number; z: number; far: number } | null {
  if (!Number.isFinite(limits.sea)) return null;
  if (shore && Math.hypot(x - shore.x, z - shore.z) < SHORE.again) return shore.found;
  let found: { x: number; z: number; far: number } | null = null;
  if (heightAt(x, z) < limits.sea) found = { x, z, far: 0 };
  else
    for (let w = 0; w < SHORE.ways; w++) {
      const [dx, dz] = [Math.cos((2 * Math.PI * w) / SHORE.ways), Math.sin((2 * Math.PI * w) / SHORE.ways)];
      for (let k = 0; k <= SHORE.steps; k++) {
        const r = 10 * (SHORE.reach / 10) ** (k / SHORE.steps);
        if (found && r >= found.far) break;
        if (heightAt(x + dx * r, z + dz * r) < limits.sea) {
          found = { x: x + dx * r, z: z + dz * r, far: r };
          break;
        }
      }
    }
  shore = { x, z, found };
  return found;
}

/** Where the DHD's keys are heard from: its panel, some 1.1 m over its foot. */
const PANEL = 1.1;
/** Where the character's steps and breath are heard from, over his feet (m): a little off the ground, which would hide them from the land's own bumps. */
const HEARD_OVER_FEET = 0.5;

/**
 * The ear at the camera's eye (x, y, z in the chart, `yaw` as the camera's): the land, the air there, the gate and its DHD where they are, the
 * player's character where he stands (`me`, the chart's, or none); and how high over the ground the ear is (`over`), how high over the sea (`sea`).
 */
export function hearingAt(eye: { x: number; y: number; z: number; yaw: number }, me: At | null = null): Hearing & { gate: At; dhd: At; me: At | null; over: number; sea: number; aloft: number; wind: number; cover: Cover | null; south: boolean; shore: { far: number; side: number } | null } {
  const { sound, speed } = soundOfWorld();
  const scale = Math.max(1, BODY.scaleHeight * 1000);
  const sea = eye.y - (planetMade()?.sea ?? 0);
  const here = airAt(ENV.atmosphere, sea, scale);
  const atGate = airAt(ENV.atmosphere, -(planetMade()?.sea ?? 0), scale);
  const over = eye.y - heightAt(eye.x, eye.z);
  const g = sound.ground;
  return {
    ear: { x: eye.x, y: eye.y, z: eye.z, yaw: eye.yaw },
    ground: landHeights,
    medium: { absorb: here.absorb, speed },
    // (The gate's own path has its place's air: the ear's here against that.)
    level: atGate.level > 0 ? here.level / atGate.level : 0,
    cutoff: here.cutoff,
    soft: Math.min(1, g.soft + 0.6 * g.leaves),
    gate: origin.atGate ? { x: 0, y: CENTRE, z: 0 } : AWAY,
    dhd: origin.atGate ? { x: DHD_AT.x, y: DHD_AT.y + PANEL, z: DHD_AT.z } : AWAY,
    me: me && { x: me.x, y: me.y + HEARD_OVER_FEET, z: me.z },
    over,
    sea,
    aloft: aloft(over),
    ...windHere(eye.x, eye.z, over),
    shore: ((s) => s && { far: Math.hypot(s.far, over), side: ((t) => t[0] / (Math.hypot(t[0], t[2]) || 1))(towards({ x: eye.x, y: eye.y, z: eye.z, yaw: eye.yaw }, { x: s.x, y: eye.y, z: s.z })) })(shoreNear(eye.x, eye.z)),
  };
}

/** The planet's 2D sound world for a cover's biome in its season's look (its life, its ground, its plants, what its ground does), kept by its look. */
const coverWorlds = new Map<string, SoundWorld>();
function coverWorld(cover: Cover, south: boolean): SoundWorld {
  const { biome, variant } = coverGround(cover, season.phase - 0.25 - LAG + (south ? southLater(ENV, SEED) : 0));
  const key = `${SEED} ${biome} ${variant ?? ''} ${ENV.atmosphere.pressure}`;
  let world = coverWorlds.get(key);
  if (!world) coverWorlds.set(key, (world = soundWorld({ ...ENV, biome, ...(variant ? { variant } : {}) }, SEED, false)));
  return world;
}
/** The sea's swell's period on this planet (s): one, its waves' pace. */
const SWELL = 9.5;

/** The way the steady wind blows (radians, as the weather's): one, all day. */
const BREEZE_WAY = 0.7;

/**
 * The planet's soundscape as Play in 3D hears it (lib/ambience/engine.ts `Place`): the game's own for the gate's world under the weather picked, but its
 * air the air where the ear is (none out in space), the land a thunder rolls off the land round the ear (`land`, the scene's answers: none, the
 * open, never the 2D game's ranges), what is on the ground as far as the ear is over it (`aloft`); and a steady wind (`windHere`: no weather moves
 * it, no gusts, only where the ear is), heard in what grows where the ear is (the land's cover there, as the 2D biome it is painted after has it).
 */
export function placeIn3d(key: string, weather: WeatherKind, ear: () => { over: number; sea: number; aloft: number; wind: number; cover: Cover | null; south: boolean; shore: { far: number; side: number } | null } | null, land: () => readonly Answer[]): Place {
  const base = planetPlace({ key, now: serverNow, env: ENV, seed: SEED, weather });
  let shared: { answers: readonly Answer[]; land: Land } | null = null;
  return {
    ...base,
    at(now) {
      const { world, env, conditions } = base.at(now);
      const e = ear();
      // (Not heard from anywhere yet: the gate's own air, and no land answering, never the 2D game's ranges.)
      if (!e) return { world: { ...world, land: { echoes: [], enclosure: 0 } }, env, conditions };
      const scale = Math.max(1, BODY.scaleHeight * 1000);
      const answers = land();
      if (shared?.answers !== answers) shared = { answers, land: landHeard(answers) };
      const air = airAt(env.atmosphere, e.sea, scale);
      // What lives, grows and lies where the ear is: the 2D sound world of the biome its cover is painted after, in its season's look; its water the
      // land's own (the sea's shore near, as far as it is), what the whole planet does the gate's world's (lib/spatial/near.ts).
      const near = e.cover ? worldNear(world, coverWorld(e.cover, e.south), e.shore, SWELL) : world;
      const s = e.wind;
      const steady = { wind: { mean: s, speed: s, gust: 0, direction: BREEZE_WAY }, windAhead: s, windPast: s, course: [s, s, s] as [number, number, number], change: { now: 0, soon: 0, upwind: 0, downwind: 0 } };
      return {
        world: { ...near, air: { level: air.level, cutoff: air.cutoff, absorb: air.absorb }, land: shared.land },
        env,
        conditions: { ...conditions, ...steady, aloft: e.aloft },
      };
    },
  };
}

let told = 0;
/** How wet a cover's ground is underfoot, its litter and soil (0 to 1): the jungle's always damp. */
const DAMP: Partial<Record<string, number>> = { jungle: 0.55, taiga: 0.15, tundra: 0.25 };
/**
 * How far up the legs a cover's grass comes where it grows thickest (`CharacterCue.brush`, 1 to the knees): Play in 3D's blades stand some 0.1 to 0.45 m
 * (turf.ts), mid-shin; the steppe's shorter and sparser.
 */
const TALL: Partial<Record<string, number>> = { meadows: 0.6, savanna: 0.6, steppe: 0.35 };

/**
 * What is under a foot at a place of the chart (m), as Play in 3D draws its land there (the owner, 2026-12-11: footsteps "more realistic"): its
 * cover (cover.ts, the land up close's own, by its climate and the choosing field; land.ts `woodedAt` reads it as the trees do) and the 2D game's
 * ground for it (each cover is painted after one of its biomes, its season's look: `coverGround`; surfaces.ts `groundKind`); bare rock where the
 * slope is too steep for soil; water to the ankles under the sea's level. No weather's water nor snow on it in Play in 3D yet.
 */
export function underFoot(x: number, z: number): { kind: SurfaceKind; wet: number; brush: number } {
  const y = heightAt(x, z);
  if (y < limits.sea) return { kind: 'puddle', wet: 1, brush: 0 };
  const climate = climates.at(x, z, y);
  woodedAt(x, z, y, climate);
  if (TREE.steep) return { kind: 'rock', wet: 0, brush: 0 };
  if (!TREE.cover) return { kind: groundKind(ENV.biome, soundOfWorld().sound.variant), wet: 0, brush: 0 };
  const { biome, variant } = coverGround(TREE.cover, season.phase - 0.25 - LAG + (TREE.south ? southLater(ENV, SEED) : 0));
  const kind = groundKind(biome, variant);
  // (The grass against his legs, where it grows: under the woods' trees, little.)
  const brush = kind === 'grass' ? (TALL[TREE.cover] ?? 0) * grassyAt(y, climate) * (1 - TREE.wooded) : 0;
  return { kind, wet: DAMP[TREE.cover] ?? 0, brush };
}

/**
 * What the player's character did since the last beat (anim/body.ts `Walker.did`: a foot coming down, a landing, a breath), told as the 2D game
 * tells it (lib/character/cues.ts; features/CharacterLayer.tsx `tellCues`), where it was on the chart (`off`: the walker's frame's shift from
 * it), on the ground under it there (`underFoot`), or on a rock lying there (`rocks`: those round him, rockSolids.ts).
 */
export function tellSteps(w: Walker, m: Mover, ground: Ground, figure: Figure, off: { x: number; z: number }, rocks: readonly RockHere[] = []) {
  if (!w.did.length) return;
  for (const { at, ...d } of w.did) {
    const [x, y, z] = at;
    const [cx, cz] = [x - off.x, z - off.z];
    // (What the hands hold: the DHD's stone; what the feet and the rest are on: the ground under him.)
    const on = d.kind === 'grab' || d.kind === 'release' || d.kind === 'bump' ? { kind: gripKind(ground), wet: 0, brush: 0 } : onRockAt(rocks, cx, cz, heightAt(cx, cz)) ? { kind: 'rock' as const, wet: 0, brush: 0 } : underFoot(cx, cz);
    sayCue({ ...d, who: '', figure, x: cx, y, z: cz, behind: cz < 0, surface: on.kind, wet: on.wet, vx: m.vx, vz: m.vz, n: ++told, ...(on.brush > 0 ? { brush: on.brush } : {}) });
  }
}
