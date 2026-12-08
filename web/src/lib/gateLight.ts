// The gate and its lights: its stone under the planet's light (features/gate/GateArt.tsx applies it as an
// SVG colour matrix), and what its lit chevrons and event horizon cast around it (features/PlanetScene.tsx).
import { around, union, type Box } from './bounds.ts';
import { DEFAULT_GLOW_COLOR, type Rgb01 } from './horizonGlow.ts';
import type { GateBox } from './mount.ts';
import { plumeLamp, type Vortex } from './vortex.ts';

/**
 * How much of each channel the stone keeps: the same light as the land around it, day and night (a golden
 * hour, a blue shade, an ochre Martian noon), no more of it (the owner's rule, 2026-12-08: no light that comes from nowhere).
 * Null only under a white light (no filter at all).
 */
export function gateShade(light: { r: number; g: number; b: number } | null): [number, number, number] | null {
  if (!light || (light.r > 254.5 && light.g > 254.5 && light.b > 254.5)) return null;
  const k = (v: number) => Math.round(Math.min(1, v / 255) * 1000) / 1000;
  return [k(light.r), k(light.g), k(light.b)];
}

/** The same as it is, for our own gate, the DHD and the characters. */
export const landLight = (light: { r: number; g: number; b: number } | null): [number, number, number] => (light ? [light.r / 255, light.g / 255, light.b / 255] : [1, 1, 1]);

/**
 * The air between the eye and the gate (fog, a dust storm, ash haze): its colour, and how much of the gate it
 * hides (0 to 1). The gate stands before the far hills, about where the middle fog lies, a little behind the
 * near ground.
 */
export type Veil = { color: { r: number; g: number; b: number }; amount: number };

export function gateVeil(fog: { color: { r: number; g: number; b: number }; mid: number; near: number }): Veil | null {
  const amount = Math.round(Math.min(0.85, fog.mid * 0.5 + fog.near * 0.3) * 1000) / 1000;
  return amount > 0.01 ? { color: fog.color, amount } : null;
}

/** One veil over another, as one. */
export function overVeil(over: Veil | null, under: Veil): Veil {
  if (!over) return under;
  const amount = over.amount + under.amount * (1 - over.amount);
  const mix = (k: 'r' | 'g' | 'b') => (over.color[k] * over.amount + under.color[k] * under.amount * (1 - over.amount)) / Math.max(1e-6, amount);
  return { color: { r: mix('r'), g: mix('g'), b: mix('b') }, amount };
}

/** The share of the veil that hides the gate's own lights (the event horizon, lit chevrons): they shine through. */
export const LIGHTS_THROUGH_VEIL = 0.55;

/**
 * The colour matrix (feColorMatrix values) of a part of the gate: its stone's light of the hour (`shade`, per
 * channel, or null for none) and the air in front of it (`veil`, times `share` for a part that shines through).
 * Null when it changes nothing.
 */
export function gateMatrix(shade: [number, number, number] | null, veil: Veil | null, share = 1): string | null {
  const t = gateTint(shade, veil, share);
  if (!t) return null;
  const { k, o } = t;
  return `${k[0]} 0 0 0 ${o[0]} 0 ${k[1]} 0 0 ${o[1]} 0 0 ${k[2]} 0 ${o[2]} 0 0 0 1 0`;
}

/**
 * The same as numbers, for the graphics card (lib/glGate.ts): each channel times `k`, plus `o`, the alpha kept
 * (feColorMatrix's diagonal and its last column). Null when it changes nothing.
 */
export function gateTint(shade: [number, number, number] | null, veil: Veil | null, share = 1): { k: [number, number, number]; o: [number, number, number] } | null {
  const v = veil ? veil.amount * share : 0;
  if (!shade && v <= 0.001) return null;
  const k = (i: number) => +(((shade ? shade[i]! : 1) * (1 - v)).toFixed(4));
  const c = veil ? [veil.color.r, veil.color.g, veil.color.b] : [0, 0, 0];
  const o = (i: number) => +(((c[i]! / 255) * v).toFixed(4));
  return { k: [k(0), k(1), k(2)], o: [o(0), o(1), o(2)] };
}

/** The ring's stone in the gate's own light: a little of the event horizon's, thrown back by what is round it; the kawoosh's, out in front of it. */
const THROWN_BACK: Rgb01 = [0.05, 0.075, 0.13];
const BY_PLUME: Rgb01 = [0.5, 0.66, 1];
/**
 * The stone's filter with the gate's own light on it: `glow`, the event horizon's (lib/horizonGlow.ts glowNow), `ms`, the
 * server's time. The darker the hour, the more it shows; by day nothing of it does.
 */
export function stoneLit(stone: ReturnType<typeof gateTint>, vortex: Vortex | null, glow: number, ms: number): ReturnType<typeof gateTint> {
  if (!stone || glow <= 0) return stone;
  const plume = plumeLamp(vortex, ms - (vortex?.at ?? 0));
  const lamp = plume ? plume.power * Math.min(1, plume.z) : 0;
  const steps = (v: number) => Math.round(v * 40) / 40;
  const k = stone.k.map((c, i) => Math.min(1, c + (1 - c) * (steps(Math.min(1, glow)) * THROWN_BACK[i]! + 0.75 * steps(lamp) * BY_PLUME[i]!))) as [number, number, number];
  return { k, o: stone.o };
}

/**
 * Centres of the chevrons in the gate art (800 × 800), measured from the art: chevrons 1 to 8 in the order
 * they lock, then the lock chevron at the top. 7 and 8 are below the ground line on planets.
 */
export const CHEVRON_CENTERS: readonly (readonly [number, number])[] = [
  [631, 123], [756, 335], [712, 579], [88, 579], [44, 335], [169, 123], [525, 737], [276, 737], [400, 36],
];
/** The centre of the ring (and the event horizon) in the gate art. */
export const GATE_CENTER = [400, 398] as const;

export type GateLights = {
  /** Lit chevrons, as indexes into CHEVRON_CENTERS. */
  chevrons: number[];
  /** The event horizon is there (forming, open or closing: how bright it is, lib/horizonGlow.ts says). */
  horizon: boolean;
  /** The opening whose vortex shows in front of it (lib/vortex.ts). */
  vortex?: Vortex;
};

/** Which chevrons are lit: the first `count` of the eight, and the lock chevron. */
export function gateLights(count: number, lockLit: boolean, horizon: boolean, vortex: Vortex | null = null): GateLights {
  const chevrons = Array.from({ length: Math.max(0, Math.min(8, count)) }, (_, i) => i);
  if (lockLit) chevrons.push(8);
  return { chevrons, horizon, ...(vortex ? { vortex } : {}) };
}

export const CHEVRON_LIGHT = '255, 140, 45';

const at = (gate: GateBox, [x, y]: readonly [number, number]) => [gate.cx + ((x - 400) / 800) * gate.size, gate.top + (y / 800) * gate.size] as const;

/** A chevron's outline in the art's units, pointing at the gate's centre (+y): a wedge with a V's point. */
const CHEVRON_SHAPE: [number, number][] = [
  [-42, -28],
  [42, -28],
  [30, -6],
  [0, 30],
  [-30, -6],
];

/** The glow of the lit chevrons in thick air, for `chevronBloom`: their shapes (one path), and how soft and strong. */
export type ChevronGlow = { d: string; near: number; far: number; alpha: number; box: { x: number; y: number; width: number; height: number } };

/**
 * The glow of the lit chevrons in thick air (fog, a dust storm, ash haze): the air in front scatters their light
 * into a soft glow the shape of each chevron (the owner's request: not round), wider and brighter as it
 * thickens (`veil.amount`); none in clear air (the owner's choice). Buried chevrons (below `cut`) have none.
 * Drawn blurred (`near` and `far`: two blurs, px) and added (screen) over the gate.
 */
export function chevronBloom(gate: GateBox, lights: GateLights, veil: Veil | null, cut: number): ChevronGlow | null {
  if (!veil || veil.amount < 0.03) return null;
  const s = gate.size;
  const v = veil.amount;
  const k = (s / 800) * (1 + 0.7 * v);
  const f = (n: number) => +n.toFixed(1);
  const shapes: string[] = [];
  for (const i of lights.chevrons) {
    const [cx, cy] = CHEVRON_CENTERS[i]!;
    const [x, y] = at(gate, [cx, cy]);
    if (y > cut) continue;
    // Turned so the shape's point faces the centre of the ring, as the chevron does.
    const phi = Math.atan2(-(GATE_CENTER[0] - cx), GATE_CENTER[1] - cy);
    const cos = Math.cos(phi);
    const sin = Math.sin(phi);
    shapes.push(`M${CHEVRON_SHAPE.map(([lx, ly]) => `${f(x + (lx * cos - ly * sin) * k)},${f(y + (lx * sin + ly * cos) * k)}`).join('L')}Z`);
  }
  if (!shapes.length) return null;
  const margin = 0.35 * s;
  return {
    d: shapes.join(''),
    // Spread wide and soft in the thickest air rather than bright (the owner's tuning).
    near: f((0.016 + 0.03 * v) * s),
    far: f((0.04 + 0.1 * v) * s),
    alpha: Math.min(0.65, 0.28 + 0.55 * v),
    box: { x: f(gate.cx - s / 2 - margin), y: f(gate.top - margin), width: f(s + 2 * margin), height: f(s + 2 * margin) },
  };
}

/**
 * The event horizon's glow in thick air: subtle (the owner's request), a soft ring just past its rim in its own
 * colour (`color`, the light at strength 1, as measured from it), wider and a little stronger as the air
 * thickens. None in clear air. Round the part of the surface that shows: flat at its base, `cut` (where the
 * platform or the ground hides the gate), with no glow below it (the owner's request).
 */
export function horizonBloom(
  gate: GateBox,
  lights: GateLights,
  veil: Veil | null,
  color: Rgb01,
  cut = Infinity,
): { background: string; box: Box; circle: { x: number; y: number; r: number; stops: { at: number; color: string }[] } } | null {
  if (!lights.horizon || !veil || veil.amount < 0.03) return null;
  const s = gate.size;
  const v = veil.amount;
  const [x, y] = at(gate, GATE_CENTER);
  const rim = 0.367 * s;
  const top = Math.max(color[0], color[1], color[2]) || 1;
  const c = color.map((ch) => Math.round((ch / top) * 255)).join(', ');
  const a = (0.06 + 0.2 * v).toFixed(3);
  const r = Math.round(rim * (1.12 + 0.3 * v));
  const cx = Math.round(x);
  const cy = Math.round(y);
  return {
    background: `radial-gradient(circle ${r}px at ${cx}px ${cy}px, rgba(${c}, 0) ${Math.round(rim * 0.7)}px, rgba(${c}, ${a}) ${Math.round(rim * 0.98)}px, rgba(${c}, 0) 100%)`,
    // The same, as numbers (the graphics card's: lib/glGround.ts), its stops as shares of the radius.
    circle: {
      x: cx,
      y: cy,
      r,
      stops: [
        { at: Math.round(rim * 0.7) / r, color: `rgba(${c}, 0)` },
        { at: Math.round(rim * 0.98) / r, color: `rgba(${c}, ${a})` },
        { at: 1, color: `rgba(${c}, 0)` },
      ],
    },
    // Where it shows (its circle, down to the base): the layer, no bigger, cuts it there.
    box: (({ x, y, w, h }) => ({ x, y, w, h: Math.max(0, Math.min(y + h, Math.round(cut)) - y) }))(around(cx, cy, r + 1)),
  };
}

export type Emitter = {
  /** The light's colour times its strength (1 = as bright, on a white surface, as the day's light at noon). */
  color: [number, number, number];
  /** Where it falls: CSS mask layers, alpha = how much arrives. */
  mask: string;
  /** The event horizon's light (it flickers with the surface), else the chevrons' (steady). */
  horizon: boolean;
  /** Where it falls (its pools' ellipses), px: the layer that casts it is no bigger. */
  box: Box;
};

/** The box of a `pool` (its ellipse, as drawn: rounded to whole pixels). */
const poolBox = (x: number, y: number, rx: number, ry: number) => around(Math.round(x), Math.round(y), Math.round(rx) + 1, Math.round(ry) + 1);

/**
 * A light on the ground falls off with the square of the distance; seen from the front, a circle on the
 * ground is a flattened ellipse. These stops follow 1 / (1 + (d/d0)²) and reach 0 at the edge.
 */
function pool(x: number, y: number, rx: number, ry: number, peak: number): string {
  const stop = (k: number, at: number) => `rgba(0, 0, 0, ${(peak * k).toFixed(3)}) ${at}%`;
  return `radial-gradient(ellipse ${Math.round(rx)}px ${Math.round(ry)}px at ${Math.round(x)}px ${Math.round(y)}px, ${stop(1, 0)}, ${stop(0.62, 12)}, ${stop(0.34, 28)}, ${stop(0.16, 48)}, ${stop(0.05, 72)}, transparent 100%)`;
}

/** The falloff `pool` draws (alpha by distance, 0 at the centre, 1 at the ellipse's edge), as a number. */
const POOL_STOPS: [number, number][] = [[0, 1], [0.12, 0.62], [0.28, 0.34], [0.48, 0.16], [0.72, 0.05], [1, 0]];
function poolAt(x: number, y: number, cx: number, cy: number, rx: number, ry: number, peak: number): number {
  const d = Math.hypot((x - cx) / rx, (y - cy) / ry);
  if (d >= 1) return 0;
  for (let i = 1; i < POOL_STOPS.length; i++) {
    const [d1, a1] = POOL_STOPS[i]!;
    const [d0, a0] = POOL_STOPS[i - 1]!;
    if (d <= d1) return peak * (a0 + ((a1 - a0) * (d - d0)) / (d1 - d0));
  }
  return 0;
}

const scaled = (c: Rgb01, k: number): [number, number, number] => [c[0] * k, c[1] * k, c[2] * k];
const rgb01 = (css: string, k: number): [number, number, number] => css.split(',').map((c) => (Number(c) / 255) * k) as [number, number, number];

/**
 * The gate's light arriving at a point of the ground (0-1 per channel, as an emitter's colour times its pool
 * there): what `gateEmitters` paints, as a number, for what reflects it (the rain rings on a puddle).
 */
export function gateLightAt(gate: GateBox, lights: GateLights, cut: number, exposure: number, x: number, y: number, horizon: Rgb01 = DEFAULT_GLOW_COLOR): [number, number, number] {
  const s = gate.size;
  const out: [number, number, number] = [0, 0, 0];
  const add = (color: [number, number, number], k: number) => color.forEach((c, i) => (out[i] = out[i]! + c * k));
  if (lights.horizon) add(scaled(horizon, exposure), poolAt(x, y, gate.cx, cut, 0.85 * s, 0.3 * s, 1));
  let chevrons = 0;
  for (const i of lights.chevrons) {
    const [cx, cy] = at(gate, CHEVRON_CENTERS[i]!);
    if (cy > cut - 0.32 * s && cy <= cut) chevrons += poolAt(x, y, cx, cut, 0.22 * s, 0.075 * s, 1);
  }
  if (chevrons > 0) add(rgb01(CHEVRON_LIGHT, 0.9 * exposure), Math.min(1, chevrons));
  return out;
}

/**
 * The gate's lights as they reach the ground around its foot: the event horizon's blue-white over a wide
 * pool, the chevrons near the ground (3 and 4) in small orange pools; 7 and 8, below the ground line (in the
 * platform or the ground), light nothing (the owner's choice: they are not seen). High
 * chevrons and distant hills are too far to be lit noticeably. `exposure`: the eye's adaptation (the
 * same light shows far more at night than by day). `horizon`: the event horizon's light at strength 1, its
 * own colour as measured from it (lib/horizonGlow.ts); its flicker is applied by the page, on the layer.
 */
export function gateEmitters(gate: GateBox, lights: GateLights, cut: number, exposure: number, horizon: Rgb01 = DEFAULT_GLOW_COLOR): Emitter[] {
  const s = gate.size;
  const out: Emitter[] = [];
  if (lights.horizon) {
    out.push({ color: scaled(horizon, exposure), mask: pool(gate.cx, cut, 0.85 * s, 0.3 * s, 1), horizon: true, box: poolBox(gate.cx, cut, 0.85 * s, 0.3 * s) });
  }
  const low = lights.chevrons
    .map((i) => at(gate, CHEVRON_CENTERS[i]!))
    .filter(([, y]) => y > cut - 0.32 * s && y <= cut)
    .map(([x]) => x);
  if (low.length)
    out.push({
      color: rgb01(CHEVRON_LIGHT, 0.9 * exposure),
      mask: low.map((x) => pool(x, cut, 0.22 * s, 0.075 * s, 1)).join(', '),
      horizon: false,
      box: union(low.map((x) => poolBox(x, cut, 0.22 * s, 0.075 * s)))!,
    });
  return out;
}
