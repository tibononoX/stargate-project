// What the ear hears from in Play in 3D (the spatial sound engine, lib/spatial/; docs/SOUND_PLAN.md, "The spatial sound engine"): where the camera is
// and which way it looks, where the gate is (the chart's middle while it is the gate's own: globe.ts `origin`; far off, unheard), the land, and the air
// at that height over the sea, against the air at the gate (the gate's own path through its place already has that). Pure but for the planet's state.
import { surfaceTemperature, type Environment, type WeatherKind } from '@stargate/shared';
import { planetPlace, type Place } from '../../lib/ambience/engine.ts';
import { landHeard, type Answer } from '../../lib/spatial/land.ts';
import { serverNow } from '../../lib/store.ts';
import { soundWorld, speedOfSound, type Land, type SoundWorld } from '../../lib/ambience/world.ts';
import { aloft, airAt } from '../../lib/spatial/air.ts';
import type { At, Heights } from '../../lib/spatial/paths.ts';
import type { Hearing } from '../../lib/spatial/scene.ts';
import { origin, planetMade } from './globe.ts';
import { CENTRE } from './gateWorld.ts';
import { heightAt } from './land.ts';
import { BODY, ENV, SEED } from './planet.ts';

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

/**
 * The ear at the free camera's eye (x, y, z in the chart, `yaw` as the camera's): the land, the air there, the gate where it is; and how high over
 * the ground it is (`over`), how high over the sea (`sea`).
 */
export function hearingAt(eye: { x: number; y: number; z: number; yaw: number }): Hearing & { gate: At; over: number; sea: number; aloft: number } {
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
    over,
    sea,
    aloft: aloft(over),
  };
}

/**
 * The planet's soundscape as Play in 3D hears it (lib/ambience/engine.ts `Place`): the game's own for the gate's world under the weather picked, but its
 * air the air where the ear is (none out in space), the land a thunder rolls off the land round the ear (`land`, the scene's answers: none, the
 * open, never the 2D game's ranges), and what is on the ground as far as the ear is over it (`aloft`).
 */
export function placeIn3d(key: string, weather: WeatherKind, ear: () => { over: number; sea: number; aloft: number } | null, land: () => readonly Answer[]): Place {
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
      return { world: { ...world, air: { level: air.level, cutoff: air.cutoff, absorb: air.absorb }, land: shared.land }, env, conditions: { ...conditions, aloft: e.aloft } };
    },
  };
}
