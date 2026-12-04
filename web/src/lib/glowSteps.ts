// When glowing flora lights up (the owner's request): not all together, fading in with the dusk, but each plant
// switching on at a moment of its own as the light goes, fully, in a moment, and off again at dawn. Each plant
// is put in one of GLOW_STEPS steps by the seed (its own random stream: nothing else in the scene changes);
// app.css gives each step the darkness it lights up at (`.scene-lum-<n>`, `--on`).
import type { GlowSlot, LitSlot, Shape } from './scene.ts';

export const GLOW_STEPS = 8;

/** The class of a plant's glow: lit at its own step. */
export const glowStep = (random: () => number) => `scene-lum scene-lum-${Math.floor(random() * GLOW_STEPS)}`;

/**
 * The glows of many plants (one path each), shared out among the steps: one shape per step (one merged path
 * each, so they stay cheap to draw), in the given look.
 */
export function glowSteps(
  parts: string[],
  look: { fill?: LitSlot | GlowSlot; stroke?: LitSlot | GlowSlot; width?: number; opacity?: number },
  random: () => number,
): Shape[] {
  const steps: string[][] = Array.from({ length: GLOW_STEPS }, () => []);
  for (const d of parts) if (d) steps[Math.floor(random() * GLOW_STEPS)]!.push(d);
  return steps.flatMap((ds, n) => (ds.length ? [{ ...look, d: ds.join(''), className: `scene-lum scene-lum-${n}` }] : []));
}

/** Shapes of the same look and step merged into one path each, first ones first (fewer SVG layers). */
export function mergeLooks(shapes: Shape[]): Shape[] {
  const out = new Map<string, Shape>();
  for (const s of shapes) {
    if (!s.d) continue;
    const key = [s.className, s.fill, s.stroke, s.width, s.opacity].join('|');
    const had = out.get(key);
    if (had) had.d += s.d;
    else out.set(key, { ...s });
  }
  return [...out.values()];
}
