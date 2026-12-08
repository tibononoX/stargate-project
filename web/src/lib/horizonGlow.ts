// The light the event horizon casts on the ground, measured from the surface itself: features/gate/EventHorizon.tsx
// draws the surface a second time, very small, reads it back without waiting (WebGL2), and takes its average
// colour. The colour of the light is that average's hue (the surface's own blue, whatever its look); its
// strength flickers as the surface's own light rises and falls (glints flaring on the crests, a click's ripple
// passing), made larger so the eye catches it on the ground. features/PlanetScene.tsx listens and lights the
// ground with it. The maths is pure (tested); the channel between the two is a plain module value.

export type Rgb01 = [number, number, number];

/** What the surface gives off now: `color`, the light's colour at strength 1; `level`, its strength now (0 when dark). */
export type HorizonGlow = { color: Rgb01; level: number };

/** The strongest channel of the light's colour at strength 1 (as bright, on a white surface, as 1.1 × noon). */
export const GLOW_PEAK = 1.1;
/** How much larger than the surface's own the flicker is on the ground, and its bounds. */
export const FLICKER_GAIN = 4;
export const FLICKER_MIN = 0.55;
export const FLICKER_MAX = 1.45;
/** Seconds over which the surface's mean light is taken (the flicker is measured against it). */
const MEAN_SECONDS = 1.5;

/** Before anything is measured: the light of the default look (measured from it). */
export const DEFAULT_GLOW_COLOR: Rgb01 = [0.4, 0.64, 1.1];

/**
 * The average colour (0-1) of a square RGBA image of the disc (premultiplied, transparent outside it), over the
 * disc's own area.
 */
export function discAverage(pixels: Uint8Array, size: number): Rgb01 {
  let r = 0;
  let g = 0;
  let b = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    r += pixels[i]!;
    g += pixels[i + 1]!;
    b += pixels[i + 2]!;
  }
  const area = (Math.PI / 4) * size * size * 255;
  return [r / area, g / area, b / area];
}

const luminance = (c: Rgb01) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];

/** A colour's hue at the light's strength: its strongest channel brought to GLOW_PEAK. */
export function lightColor(c: Rgb01): Rgb01 {
  const top = Math.max(c[0], c[1], c[2]);
  if (top <= 0) return DEFAULT_GLOW_COLOR;
  return c.map((v) => (v / top) * GLOW_PEAK) as Rgb01;
}

/** Follows the surface's measured light: a slow mean (its colour) and how far the light now is from it (the flicker). */
export class GlowMeter {
  private mean: Rgb01 | null = null;
  private level = 1;

  /** One measurement (the average colour of the surface at full strength), `dt` seconds after the last. */
  add(avg: Rgb01, dt: number): HorizonGlow {
    if (!this.mean) this.mean = [...avg];
    else {
      const k = 1 - Math.exp(-Math.max(0, dt) / MEAN_SECONDS);
      this.mean = this.mean.map((m, i) => m + (avg[i]! - m) * k) as Rgb01;
    }
    const mean = luminance(this.mean);
    this.level = mean > 0 ? Math.min(FLICKER_MAX, Math.max(FLICKER_MIN, 1 + FLICKER_GAIN * (luminance(avg) / mean - 1))) : 1;
    return this.glow();
  }

  glow(): HorizonGlow {
    return { color: this.mean ? lightColor(this.mean) : DEFAULT_GLOW_COLOR, level: this.level };
  }
}

// The channel: the event horizon on the page publishes, the landscape listens.
let current: HorizonGlow | null = null;
const listeners = new Set<(glow: HorizonGlow | null) => void>();

/** The gate's iris takes this long to close or open, ms (iris.css). */
const IRIS_MS = 3000;
let iris = { closed: false, at: -Infinity };
/** How much of the surface's light an iris lets out, `since` ms after it started closing, or opening. */
export function pastIris(closed: boolean, since: number): number {
  const t = Math.min(1, Math.max(0, since / IRIS_MS));
  const k = t * t * (3 - 2 * t);
  return closed ? 1 - k : k;
}
/** The gate's iris starts closing over the surface, or opening (`already`: it is so since before): its light goes, or comes back, with it. */
export function irisOver(closed: boolean, already = false) {
  if (closed === iris.closed) return;
  iris = { closed, at: already ? -Infinity : performance.now() };
  publishGlow(current);
  // (A surface held still says its light once: said again when the iris is there.)
  if (!already) setTimeout(() => publishGlow(current), IRIS_MS + 50);
}
const shown = (): HorizonGlow | null => (current && iris.at + IRIS_MS > performance.now() ? { ...current, level: current.level * pastIris(iris.closed, performance.now() - iris.at) } : current && iris.closed ? { ...current, level: 0 } : current);

/** How bright the surface is now, past its iris (0: dark; 1: calm). */
export const glowNow = () => shown()?.level ?? 0;
/** Its colour now. */
export const glowColor = (): Rgb01 => shown()?.color ?? DEFAULT_GLOW_COLOR;

let clock = 0;
/** The surface's own clock (s, at its look's speed): what throws its waves on the scene (lib/glSpill.ts) keeps in step with it. */
export const horizonClock = () => clock;
export function publishClock(seconds: number) {
  clock = seconds;
}

/** The surface's light now, or null when there is no open gate. */
export function publishGlow(glow: HorizonGlow | null) {
  current = glow;
  const now = shown();
  for (const listen of listeners) listen(now);
}

/** Listens to the surface's light (called at once with the current one); returns the unsubscribe. */
export function subscribeGlow(listen: (glow: HorizonGlow | null) => void): () => void {
  listeners.add(listen);
  listen(shown());
  return () => listeners.delete(listen);
}

/**
 * The other way: a lightning flash, from the landscape to the surface, which catches it as water does (read by
 * the surface every frame). `brightness` 0 to 1 (0: none); `side`: where the bolt is, from -1 (far left of the
 * gate) to 1 (far right).
 */
export type Flash = { brightness: number; side: number };
let flash: Flash = { brightness: 0, side: 0 };
export function publishFlash(f: Flash) {
  flash = f;
}
export function currentFlash(): Flash {
  return flash;
}
