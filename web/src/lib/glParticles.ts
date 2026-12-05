// Where each particle of the land is and how much it shows at a moment, as app.css moves them (.scene-p-*,
// scene-fall, scene-rise, scene-smoke, scene-blow, the fireflies' ff-move-* and ff-blink-*), for the WebGL2 land
// (lib/glLand.ts), which draws them on the game clock's beat. Pure, tested.
import type { Particle } from './scene.ts';

export type ParticleState = { x: number; y: number; scale: number; opacity: number };

/** Keyframes: [offset 0-1, values...], in order. */
type Keys = [number, ...number[]][];

/** The values at `t` (0-1) between keyframes, each stretch eased by `ease`. */
function at(keys: Keys, t: number, ease: (u: number) => number = (u) => u): number[] {
  let i = 0;
  while (i < keys.length - 2 && t > keys[i + 1]![0]) i++;
  const a = keys[i]!;
  const b = keys[i + 1] ?? a;
  const span = b[0] - a[0];
  const u = span > 0 ? ease(Math.min(1, Math.max(0, (t - a[0]) / span))) : 1;
  return a.slice(1).map((v, k) => v + (b[k + 1]! - v) * u);
}

/** CSS's ease-in-out, cubic-bezier(0.42, 0, 0.58, 1): x(s) solved for s by bisection, then y(s). */
export function easeInOut(x: number): number {
  const bez = (s: number, p1: number, p2: number) => 3 * (1 - s) * (1 - s) * s * p1 + 3 * (1 - s) * s * s * p2 + s * s * s;
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 24; i++) {
    const mid = (lo + hi) / 2;
    if (bez(mid, 0.42, 0.58) < x) lo = mid;
    else hi = mid;
  }
  return bez((lo + hi) / 2, 0, 1);
}

// The fireflies' flights: x in their drift, y in px (ff-move-*), eased in and out between keyframes.
const FLIGHTS: Record<string, Keys> = {
  wander: [[0, 0, 0], [0.5, 1, -24], [1, 0, 0]],
  hover: [[0, 0, 0], [0.35, 0.5, -5], [0.7, 0.8, 3], [1, 0, 0]],
  climb: [[0, 0, 0], [0.3, 0.3, 10], [0.65, 0.7, -34], [1, 0, 0]],
  dart: [[0, 0, 0], [0.2, 1, -12], [0.45, -0.6, -22], [0.7, 0.4, -4], [1, 0, 0]],
};

// Their blinks: how much of the night's light (ff-blink-*), linear between keyframes.
const BLINKS: Record<string, Keys> = {
  pulse: [[0, 0], [0.3, 1], [0.5, 0.3], [0.7, 1], [1, 0]],
  flash: [[0, 0], [0.74, 0], [0.8, 1], [0.86, 0.85], [0.92, 0], [1, 0]],
  double: [[0, 0], [0.66, 0], [0.69, 1], [0.72, 0], [0.78, 0], [0.81, 1], [0.86, 0], [1, 0]],
  glow: [[0, 0.2], [0.5, 0.85], [1, 0.2]],
  burst: [[0, 0], [0.03, 1], [0.06, 0], [0.11, 1], [0.14, 0], [0.19, 1], [0.22, 0], [0.27, 1], [0.3, 0], [0.35, 1], [0.38, 0], [0.43, 1], [0.46, 0], [1, 0]],
  flicker: [[0, 0], [0.08, 1], [0.12, 0.2], [0.15, 1], [0.3, 0], [0.58, 0], [0.62, 0.8], [0.68, 0], [1, 0]],
};

/** How far into its cycle an animation is `t` s after the page started it, or null before it starts (CSS: no keyframes yet). */
const cycle = (t: number, duration: number, delay: number) => (t - delay < 0 ? null : ((t - delay) / duration) % 1);

/**
 * The particle `t` s after its animation was started, its box's top left at (x, y) as app.css places it; `fall`: how far
 * rain and snow fall (the screen's height and a little); `night` 0-1 (fireflies shine by it). Null: not drawn.
 */
export function particleAt(p: Particle, t: number, night: number, fall: number): ParticleState | null {
  if (p.kind === 'firefly') {
    if (night < 0.02) return null;
    const f = p.firefly;
    const move = cycle(t, p.duration, p.delay);
    const [dx, dy] = move === null || !f ? [0, 0] : at(FLIGHTS[f.move] ?? FLIGHTS.wander!, move, easeInOut);
    const blink = f ? cycle(t, f.period, f.phase) : null;
    const shine = blink === null || !f ? 1 : at(BLINKS[f.blink] ?? BLINKS.pulse!, blink)[0]! * night;
    return { x: p.x + dx! * p.drift, y: p.y + dy!, scale: 1, opacity: shine };
  }
  const u = cycle(t, p.duration, p.delay);
  if (u === null) return { x: p.x, y: p.y, scale: 1, opacity: 1 };
  switch (p.kind) {
    case 'snow':
    case 'rain':
      return { x: p.x + p.drift * u, y: p.y + fall * u, scale: 1, opacity: 1 };
    case 'ash':
      return { x: p.x + p.drift * u, y: p.y - 260 * u, scale: 0.6 + 2.9 * u, opacity: at([[0, 0], [0.2, 0.9], [1, 0]], u)[0]! };
    case 'dust':
      return { x: p.x + p.drift * u, y: p.y - 30 * u, scale: 1, opacity: at([[0, 0], [0.2, 1], [1, 0]], u)[0]! };
    case 'mote':
      // Marine snow sinking, a cave's dust turning in a beam: slowly down, coming and going.
      return { x: p.x + p.drift * u, y: p.y + 120 * u, scale: 1, opacity: at([[0, 0], [0.25, 1], [0.75, 1], [1, 0]], u)[0]! };
    default:
      // Embers and spores rise.
      return { x: p.x + p.drift * u, y: p.y - 320 * u, scale: 1, opacity: at([[0, 0], [0.15, 1], [1, 0]], u)[0]! };
  }
}

/**
 * Where a particle can be over its whole cycle (its box at rest, moved as far as its keyframes take it, grown by its
 * glow), as [x0, y0, x1, y1]: the particles' canvas is only as big as all of theirs, so the rest of the page is left
 * alone when they move (a canvas drawn again makes the browser compose again everything under it).
 */
export function particleReach(p: Particle, fall: number): [number, number, number, number] {
  const w = p.kind === 'rain' ? 1.2 : p.size;
  const h = p.size;
  const drift = Math.abs(p.drift);
  // Up and down from where it stands, by its keyframes (app.css); a firefly's flights reach 34 px up, 10 down.
  const [up, down] = p.kind === 'snow' || p.kind === 'rain' ? [0, fall] : p.kind === 'ash' ? [260, 0] : p.kind === 'dust' ? [30, 0] : p.kind === 'mote' ? [0, 120] : p.kind === 'firefly' ? [34, 10] : [320, 0];
  // Ash grows to 3.5 times its size about its centre; glows reach three of their deviations (and a firefly's spread).
  const grow = p.kind === 'ash' ? (Math.max(w, h) * 2.5) / 2 : 0;
  const shadow = PARTICLE_LOOK[p.kind].shadows[0];
  const glow = p.kind === 'firefly' ? 3 * (p.firefly?.halo ?? 8) * 0.5 + 1 : shadow ? (3 * shadow[0]) / 2 + shadow[1] : 0;
  const pad = grow + glow + 2;
  return [p.x - drift - pad, p.y - up - pad, p.x + w + drift + pad, p.y + h + down + pad];
}

/** How each kind is drawn: its colour (null: the slot's), its glows as box-shadows (blur and spread, px), its shape. */
export const PARTICLE_LOOK: Record<Particle['kind'], { color: string | null; slot?: string; shadows: [number, number][]; shape: 'disc' | 'drop' | 'puff' }> = {
  snow: { color: 'rgba(255, 255, 255, 0.9)', shadows: [], shape: 'disc' },
  rain: { color: 'rgba(200, 215, 235, 0.55)', shadows: [], shape: 'drop' },
  ember: { color: null, slot: '--ember', shadows: [[6, 0]], shape: 'disc' },
  ash: { color: 'rgba(90, 84, 80, 0.55)', shadows: [], shape: 'puff' },
  dust: { color: 'rgba(230, 200, 150, 0.45)', shadows: [], shape: 'disc' },
  mote: { color: null, slot: '--mote', shadows: [], shape: 'disc' },
  spore: { color: null, slot: '--spore', shadows: [[8, 0]], shape: 'disc' },
  firefly: { color: null, slot: '--firefly', shadows: [], shape: 'disc' },
};
