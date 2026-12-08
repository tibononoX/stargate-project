// The light on our own gate (docs/GATE_PLAN.md): as much of it as today's gate's stone has (lib/gateLight.ts gateShade), from where the sun is,
// else from the open sky above; and which of its chevrons are lit. Pure.
import type { CharacterSun } from '../character/light.ts';
import { gateShade, type Veil } from '../gateLight.ts';
import { SHUTS, WHEN, type Passage } from '../vortex.ts';

type V3 = [number, number, number];

/** `from`: the way to the light (never from behind: its front then has the sky's); `relief`: how much light and dark sides differ; `shadow`: how dark what it casts on itself is: the light's doing alone (the owner's rule), dark under a clear sun, faint under clouds. */
export type GateLook = { light: V3; from: V3; relief: number; shadow: number; veil: [number, number, number, number]; /** A close pair's other sun: from where, and how much of the light is its, channel by channel. */ second?: Pick<GateLook, 'from' | 'relief' | 'shadow'> & { weight: V3 } };
/** What the scene tells it: the sun (null: none, a room), a close pair's two, how much of the light is the second's; how much its own lights show (the eye's adaptation). */
export type GateSky = { sun: CharacterSun | null; pair: { first: CharacterSun; second: CharacterSun; weight: V3 } | null; exposure: number };

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const unit = ([x, y, z]: V3): V3 => {
  const n = Math.hypot(x, y, z) || 1;
  return [x / n, y / n, z / n];
};
/** The open sky's light, and a room's (Earth's): from high up, as in the gate room. */
const SKY: V3 = unit([-0.2, 0.8, 0.6]);
const ROOM: V3 = unit([-0.2, 0.85, 0.6]);

export function gateLook(light: { r: number; g: number; b: number } | null, veil: Veil | null, sun: CharacterSun | null): GateLook {
  const k = gateShade(light) ?? [1, 1, 1];
  // How much of the sun reaches its front: none once it is nearly down, or behind the gate.
  const shows = sun ? Math.min(1, Math.max(0, sun.shows)) * smooth(-0.02, 0.12, sun.up) : 0;
  const front = sun ? shows * smooth(-0.15, 0.3, -sun.ahead) : 0;
  const open = sun ? SKY : ROOM;
  const to: V3 = sun ? unit([sun.across, Math.max(0.05, sun.up), Math.max(0.4, -sun.ahead)]) : open;
  const from = unit([0, 1, 2].map((i) => open[i]! + (to[i]! - open[i]!) * front) as V3);
  // The sun behind it: its front in its own shade, a little blue.
  const shade = shows - front;
  return {
    light: [k[0] * (1 - 0.2 * shade), k[1] * (1 - 0.18 * shade), k[2] * (1 - 0.14 * shade)],
    from,
    relief: sun ? 0.55 + 0.4 * front : 0.8,
    shadow: sun ? 0.24 + 0.47 * front : 0.55,
    veil: veil ? [veil.color.r / 255, veil.color.g / 255, veil.color.b / 255, veil.amount] : [0, 0, 0, 0],
  };
}

/** The light on it in a scene: a close pair's two suns each from where it is, in its own colour. */
export function skyLookOf(light: { r: number; g: number; b: number } | null, veil: Veil | null, sky: Pick<GateSky, 'sun' | 'pair'>): GateLook {
  if (!sky.pair) return gateLook(light, veil, sky.sun);
  const { weight } = sky.pair;
  const [a, b] = [gateLook(light, veil, sky.pair.first), gateLook(light, veil, sky.pair.second)];
  return { ...a, light: a.light.map((v, i) => v + (b.light[i]! - v) * weight[i]!) as V3, second: { from: b.from, relief: b.relief, shadow: b.shadow, weight } };
}

/** How long the water takes to hide what is behind it of the opening's inner side, ms. */
const FILLS = 400;

/** How much of the opening the wormhole fills at a moment, 0 to 1: from its first flecks on, until it tears. */
export function filledAt(passage: Passage | null, now: number): number {
  if (!passage) return 0;
  const ms = now - passage.at;
  return passage.kind === 'opening' ? smooth(WHEN.flecks, WHEN.flecks + FILLS, ms) : 1 - smooth(SHUTS.tear, SHUTS.torn, ms);
}

/** Each chevron's ninth of the frame, clockwise from the top, in the order they lock (lib/gateLight.ts CHEVRON_CENTERS). */
export const CHEVRON_SECTORS = [1, 2, 3, 6, 7, 8, 4, 5] as const;

/** The ninths whose chevron is lit: the first `count` of eight, and the top one. */
export function litSectors(count: number, lock: boolean): boolean[] {
  const lit = Array<boolean>(9).fill(false);
  for (const s of CHEVRON_SECTORS.slice(0, Math.max(0, count))) lit[s] = true;
  lit[0] = lock;
  return lit;
}

/** How long a lamp takes to come up and to go, ms. */
const PACE = { up: 110, down: 380 } as const;

/** The chevrons' lamps on their way to lit or dark, 0 to 1 each. */
export class Lamps {
  readonly levels: number[] = Array<number>(9).fill(0);
  private at = -1;

  /** Brings them on to `now` (ms); the first time, there at once. */
  step(lit: readonly boolean[], now: number): readonly number[] {
    const ms = this.at < 0 ? Infinity : Math.max(0, now - this.at);
    this.at = now;
    lit.forEach((on, i) => {
      const v = this.levels[i]!;
      this.levels[i] = on ? Math.min(1, v + ms / PACE.up) : Math.max(0, v - ms / PACE.down);
    });
    return this.levels;
  }
}
