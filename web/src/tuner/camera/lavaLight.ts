// What is molten round the eye, as lamps for everything that stands by it (lamps.ts lavaLit; the land works its own out where it is, firePaint.ts): a few patches of it
// looked for on a still lattice of the planet (fire.ts fireAt) as the eye moves, each easing in and out as they change, so that nothing jumps. The biomes plan's phase 9:
// molten rock lights what is round it. Pure but for what it keeps.
import { LAVA_CD, LAVA_REACH, MOST_LAVA, SUN_LUX } from './lamps.ts';
import type { V3 } from './light.ts';

/** How far apart it is looked for, m; how far from the eye; the eye moved so far, looked for again; how far apart two of the lamps stand at least. */
export const LOOKED = { every: 16, reach: 112, again: 8, apart: 36 } as const;
/** How long a lamp takes to come and to go, ms. */
const EASED = 900;
type Lamp = { x: number; y: number; z: number; wide: number; level: number; on: boolean };

/** Which of the lattice's molten places (`at`: how far inside the molten rock a place of the chart lies, m) are lamps round (x, z), the nearest first; how much of it each stands for, m². */
export function lampsRound(x: number, z: number, molten: (x: number, z: number) => number): { x: number; z: number; wide: number }[] {
  const { every, reach, apart } = LOOKED;
  const found: { x: number; z: number; far: number }[] = [];
  const n = Math.ceil(reach / every);
  const [i0, j0] = [Math.round(x / every), Math.round(z / every)];
  for (let i = i0 - n; i <= i0 + n; i++)
    for (let j = j0 - n; j <= j0 + n; j++) {
      const far = Math.hypot(i * every - x, j * every - z);
      if (far < reach && molten(i * every, j * every) > 0) found.push({ x: i * every, z: j * every, far });
    }
  found.sort((a, b) => a.far - b.far);
  const lamps: { x: number; z: number; wide: number }[] = [];
  for (const f of found) if (lamps.length < MOST_LAVA && lamps.every((l) => Math.hypot(l.x - f.x, l.z - f.z) >= apart)) lamps.push({ x: f.x, z: f.z, wide: 0 });
  // (Each place's light its nearest lamp's.)
  for (const f of found) {
    let near = lamps[0]!;
    for (const l of lamps) if (Math.hypot(l.x - f.x, l.z - f.z) < Math.hypot(near.x - f.x, near.z - f.z)) near = l;
    near.wide += every * every;
  }
  return lamps;
}

export class LavaLight {
  private lamps: Lamp[] = [];
  private at = { x: NaN, z: NaN };
  private now = 0;
  private looked = 0;

  /** The chart moved: its places found again at once (globe.ts recentre). */
  forget() {
    this.lamps = [];
    this.at = { x: NaN, z: NaN };
  }
  /** The lamps now, from the eye: lamps.ts GateBlock's `lava`. `any`: whether a live volcano is near at all; `ground`: the land's height at a place of the chart. */
  seen(eye: { x: number; y: number; z: number }, now: number, any: boolean, molten: (x: number, z: number) => number, ground: (x: number, z: number) => number): [number, number, number, number][] {
    const past = Math.min(100, now - this.now);
    this.now = now;
    if (!any && !this.lamps.length) return [];
    if (!(Math.hypot(eye.x - this.at.x, eye.z - this.at.z) < LOOKED.again) || now - this.looked > 2000) {
      this.looked = now;
      const first = !Number.isFinite(this.at.x);
      this.at = { x: eye.x, z: eye.z };
      const found = any ? lampsRound(eye.x, eye.z, molten) : [];
      for (const l of this.lamps) l.on = false;
      for (const f of found) {
        const was = this.lamps.find((l) => Math.hypot(l.x - f.x, l.z - f.z) < 1);
        if (was) Object.assign(was, { on: true, wide: f.wide, y: ground(f.x, f.z) + 0.6 });
        else this.lamps.push({ ...f, y: ground(f.x, f.z) + 0.6, level: first ? 1 : 0, on: true });
      }
    }
    for (const l of this.lamps) l.level = Math.min(1, Math.max(0, l.level + (l.on ? past : -past) / EASED));
    this.lamps = this.lamps.filter((l) => l.on || l.level > 0);
    return this.lamps
      .map((l) => [l.x - eye.x, l.y - eye.y, l.z - eye.z, l.wide * l.level] as [number, number, number, number])
      .filter(([x, y, z]) => Math.hypot(x, y, z) < LAVA_REACH + 60)
      .sort((a, b) => Math.hypot(a[0], a[1], a[2]) - Math.hypot(b[0], b[1], b[2]))
      .slice(0, MOST_LAVA);
  }
}
/** What the eye's meter takes of them, as the gate's (gateWorld.ts poolAt): their light on what faces them where the eye is, on half of the view, as a share of the Sun's, by colour. */
export function lavaPool(lamps: readonly (readonly [number, number, number, number])[]): V3 {
  let e = 0;
  for (const [x, y, z, wide] of lamps) {
    const d = Math.hypot(x, y, z);
    e += (wide / (d * d + wide / Math.PI + 1)) * Math.min(1, Math.max(0, 2 - d / (LAVA_REACH / 2)));
  }
  return [1, 0.36, 0.08].map((c) => (c * 0.5 * LAVA_CD * Math.min(Math.PI, e)) / SUN_LUX) as unknown as V3;
}
