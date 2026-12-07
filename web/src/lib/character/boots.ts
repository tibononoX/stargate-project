// All that is left of someone the vortex caught as a gate opened (the owner's request, 2026-12-07; docs/CHARACTER_PLAN.md):
// their boots, where they stood, smoking. `bootsOf` cuts them out of a model: their own corners, scorched, hollow at the top
// where the leg went in. They are there from the moment it has him, as he dissolves in it (`bodyLeft`), behind it until it draws
// back. The smoke is worked out from how long they have stood there, so that everyone sees the same;
// under the sea, bubbles; without air, none. The server keeps them BOOTS_STAY ms and tells who comes (`takeBoots`). Drawn by
// features/BootsLeft.tsx. Pure, but for which are here.
import { BOOTS_STAY, MOST_BOOTS, type Boots, type BootsMessage } from '@stargate/shared';
import type { Puff } from './effects.ts';
import type { V3 } from './rig/math.ts';
import { STRIDE, type Model } from './rig/model.ts';

/** A model's boots, a model themselves on the same joints; `mouths`: where the smoke comes out of each, and the joint that carries it. */
export type BootsModel = { model: Model; mouths: { node: number; at: V3 }[] };

/** How thick their leather is at the rim and how narrow they are at the bottom of the dark inside, of their width; how deep that is, m. */
const RIM = 0.84;
const INSIDE = 0.72;
const DEEP = 0.075;
/** What lies this near their top, m, is their lid, which the trousers hid. */
const LID = 0.016;
/** How much of their colour the fire left, at the sole and at the top; the inside's. */
const SCORCHED = [0.82, 0.42] as const;
const SOOT = 11;

const made = new WeakMap<Model, BootsModel | null>();
/** None for a model whose boots are no part of their own. */
export function bootsOf(model: Model): BootsModel | null {
  let boots = made.get(model);
  if (boots === undefined) made.set(model, (boots = cutOut(model)));
  return boots;
}

function cutOut(model: Model): BootsModel | null {
  const all = model.parts.filter((p) => p.name === 'boots').flatMap((p) => [...model.triangles.subarray(p.from, p.from + p.count)]);
  if (!all.length) return null;
  // (rig/model.ts `corners`: the place, from byte 12 the way out, from 16 the colour, from 20 the second one and its edge, 24 how dark its crease is, 25 its gloss, 28 its joints.)
  const from = new DataView(model.corners);
  const placeOf = (c: number): V3 => [0, 4, 8].map((o) => from.getFloat32(c * STRIDE + o, true)) as unknown as V3;
  const top = all.reduce((y, c) => Math.max(y, placeOf(c)[1]), 0);
  const corners: Uint8Array[] = [];
  const add = (c: number, change?: (v: DataView) => void) => {
    const one = new Uint8Array(model.corners.slice(c * STRIDE, (c + 1) * STRIDE));
    change?.(new DataView(one.buffer));
    return corners.push(one) - 1;
  };
  const order: number[] = [];
  const now = new Map<number, number>();
  const lids: [number, number, number][] = [];
  for (let i = 0; i < all.length; i += 3) {
    const three = [all[i]!, all[i + 1]!, all[i + 2]!] as [number, number, number];
    if (three.every((c) => placeOf(c)[1] > top - LID)) {
      lids.push(three);
      continue;
    }
    for (const c of three) {
      if (!now.has(c)) {
        const k = SCORCHED[0] + (SCORCHED[1] - SCORCHED[0]) * Math.min(1, Math.max(0, placeOf(c)[1] / top)) ** 2;
        now.set(c, add(c, (v) => [16, 17, 18, 20, 21, 22].forEach((o) => v.setUint8(o, Math.round(v.getUint8(o) * k)))));
      }
      order.push(now.get(c)!);
    }
  }
  const mouths = [1, -1].map((side) => {
    // The lid's outline: its edges with a triangle on one side only.
    const edges = new Map<string, [number, number] | null>();
    const named = (c: number) => placeOf(c).map((v) => Math.round(v * 5000)).join();
    for (const [a, b, c] of lids)
      for (const [p, q] of [[a, b], [b, c], [c, a]] as const) {
        if (placeOf(p)[0] * side <= 0) continue;
        const key = [named(p), named(q)].sort().join('|');
        edges.set(key, edges.has(key) ? null : [p, q]);
      }
    const rim = [...edges.values()].filter((e) => e !== null);
    const [x, z] = ([0, 2] as const).map((axis) => rim.reduce((sum, [p]) => sum + placeOf(p)[axis] / rim.length, 0)) as [number, number];
    /** A corner of the outline, so much of the way out from the middle, so far down; the dark inside's, or the rim's. */
    const moved = (c: number, k: number, down: number, dark: boolean) =>
      add(c, (v) => {
        const at = placeOf(c);
        [x + (at[0] - x) * k, at[1] - down, z + (at[2] - z) * k].forEach((n, o) => v.setFloat32(o * 4, n, true));
        [0, 127, 0].forEach((n, o) => v.setInt8(12 + o, n));
        for (const o of [16, 17, 18, 20, 21, 22]) v.setUint8(o, dark ? SOOT : Math.round(v.getUint8(o) * SCORCHED[1]));
        v.setUint8(24, dark ? 255 : 0);
        v.setUint8(25, 0);
      });
    for (const [p, q] of rim) {
      const ring = [[1, 0, false], [RIM, 0.002, false], [RIM, 0.002, true], [INSIDE, DEEP, true]].map(([k, down, dark]) => [moved(p, k as number, down as number, dark as boolean), moved(q, k as number, down as number, dark as boolean)] as const);
      for (const [a, b] of [[0, 1], [2, 3]] as const) order.push(ring[a]![0], ring[a]![1], ring[b]![1], ring[a]![0], ring[b]![1], ring[b]![0]);
      order.push(ring[3]![0], ring[3]![1], moved(p, 0, DEEP, true));
    }
    return { node: from.getUint8((rim[0]?.[0] ?? all[0]!) * STRIDE + 28), at: [x, top, z] as V3 };
  });
  const bytes = new Uint8Array(corners.length * STRIDE);
  corners.forEach((c, i) => bytes.set(c, i * STRIDE));
  const triangles = Uint32Array.from(order);
  const rounds = mouths.map(({ node, at }) => ({ node, at: [at[0], top / 2, at[2] + 0.07] as V3, r: 0.26 }));
  return { model: { ...model, name: `${model.name}'s boots`, corners: bytes.buffer, triangles, parts: [{ name: 'boots', from: 0, count: triangles.length }], rounds }, mouths };
}

/** Him in the vortex: it rolls over him, and he dissolves in it, over this, ms from when it has him. */
const DISSOLVES = [130, 600] as const;
/** How much of him is left, 1 to 0. */
export const bodyLeft = (ms: number) => 1 - Math.min(1, Math.max(0, (ms - DISSOLVES[0]) / (DISSOLVES[1] - DISSOLVES[0])));

// ------------------------------------------------------------------------------------------ their smoke

/** They smoke from when the vortex is off them, ms after it had him, and this long, thick at first; a wisp out of each this often, s, which lasts this long at most. */
const SMOKES_FROM = 1300;
export const SMOKES = 75_000;
const EVERY = 0.13;
const LASTS = 3;
/** Air thinner than this (Earth's 1) holds no smoke, thicker than that is the sea. */
const NO_AIR = 0.02;
const SEA = 10;

/** What rises out of one pair `ms` after the vortex had him: out of each of `mouths` (m), in this light, in such air, blown by `wind` (m/s). */
export function smokeOf({ id }: Pick<Boots, 'id'>, mouths: readonly V3[], ms: number, light: readonly [number, number, number], air: number, wind: { x: number; z: number }): Puff[] {
  const t = (ms - SMOKES_FROM) / 1000;
  if (t < 0 || t > SMOKES / 1000 + LASTS || air < NO_AIR) return [];
  const sea = air > SEA;
  const out: Puff[] = [];
  mouths.forEach(([x, y, z], side) => {
    for (let i = Math.max(0, Math.ceil((t - LASTS) / EVERY)); i * EVERY <= t; i++) {
      const left = 1 - (i * EVERY * 1000) / SMOKES;
      if (left <= 0) break;
      const random = (n: number) => {
        const s = Math.sin((id % 997) * 12.9898 + side * 78.233 + i * 37.719 + n * 4.581) * 43758.5453;
        return s - Math.floor(s);
      };
      const age = t - i * EVERY;
      const lasts = LASTS * (0.6 + 0.4 * random(1));
      // (Fewer and fewer of them, thinner and thinner.)
      if (age >= lasts || random(0) > 0.35 + 0.65 * left * left) continue;
      const rise = sea ? 0.5 : 0.3 + 0.12 * random(2);
      const sway = 0.035 * Math.sin(age * 2.6 + random(3) * 6.3) * Math.min(1, age);
      // It leans with the wind as it leaves the boot's shelter.
      const blown = sea ? 0 : 0.035 * age * age;
      const grey = sea ? 0.95 : 0.34 + 0.26 * Math.min(1, age / 1.2) + 0.08 * random(4);
      out.push({
        x: x + (random(5) - 0.5) * 0.05 + sway + wind.x * blown,
        y: y - 0.02 + rise * age,
        z: z + (random(6) - 0.5) * 0.05 + wind.z * blown,
        vx: 0,
        vy: 0,
        vz: 0,
        r: sea ? 0.008 + 0.012 * random(7) : 0.026 + 0.018 * random(7),
        grows: sea ? 0 : 0.06,
        age,
        lasts,
        alpha: sea ? 0.7 : 0.1 + 0.3 * left * left,
        color: [Math.min(1, light[0] * grey), Math.min(1, light[1] * grey), Math.min(1, light[2] * grey)],
        falls: 0,
        slows: 0,
        seed: random(8),
      });
    }
  });
  return out;
}

// ------------------------------------------------------------------------------------------ which are here

let here: readonly Boots[] = [];
const listeners = new Set<() => void>();
function put(list: readonly Boots[]) {
  if (list.length === 0 && here.length === 0) return;
  here = list.slice(-MOST_BOOTS);
  for (const listen of listeners) listen();
}
/** Some left here. */
export const leaveBoots = (boots: readonly Boots[]) => put([...here.filter((b) => !boots.some((n) => n.id === b.id)), ...boots]);
/** The server's news of them (a late message from the planet just left is dropped). */
export function takeBoots(message: BootsMessage, planetId: number | null) {
  if (message.planetId === planetId) leaveBoots(message.boots);
}
/** Another planet: none. */
export const forgetBoots = () => put([]);
/** Those that have stood there long enough go. */
export function sweepBoots(now: number) {
  if (here.some((b) => now - b.since >= BOOTS_STAY)) put(here.filter((b) => now - b.since < BOOTS_STAY));
}
export const bootsHere = () => here;
export function onBoots(listen: () => void): () => void {
  listeners.add(listen);
  return () => listeners.delete(listen);
}
