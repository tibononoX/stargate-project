// The light on the experimental characters (docs/CHARACTER_PLAN.md): the hour's, as the gate's stone has it, from where
// the sun is; the air in front of them; the gate's own lights (lib/gateShine.ts); and the sun their shadows are cast by
// (lib/character/glShadow.ts). Pure.
import type { CharacterLight } from './glCharacter.ts';
import type { Caster, Sunlight } from './glShadow.ts';
import { gateShade, overVeil, type Veil } from '../gateLight.ts';
import { NO_GLOWS, type Glow } from '../gateShine.ts';

/** The sun over the land: where it is (as lib/glSky.ts has it: across, up, ahead of the view), how much of it shows, 0 to 1, and how big it looks (Earth's 1). */
export type CharacterSun = { across: number; up: number; ahead: number; shows: number; size: number };
/** The air in front of him: what hides the gate of it (as much less of it as he is nearer), and the low sun's sky shining off everything (`wash`). */
export type CharacterAir = { veil: Veil | null; wash: Veil | null };

type V3 = [number, number, number];
const unit = ([x, y, z]: V3): V3 => {
  const n = Math.hypot(x, y, z) || 1;
  return [x / n, y / n, z / n];
};

/**
 * His light, as the gate's stone has it (lib/gateLight.ts gateShade: the hour's, never quite black), from where the
 * sun is, else from the open sky above; indoors (`light` null: Earth's gate room), from over the viewer's shoulder.
 */
export function characterLight(light: { r: number; g: number; b: number } | null, air: CharacterAir | null, sun: CharacterSun | null, distance: number, glows: readonly [Glow, Glow] = NO_GLOWS): CharacterLight {
  const k = gateShade(light) ?? [1, 1, 1];
  const shows = sun ? Math.min(1, Math.max(0, sun.shows)) * Math.min(1, Math.max(0, sun.up * 8 + 0.4)) : 0;
  const open: V3 = sun ? [0, 1, 0.25] : [-0.45, 0.75, 0.5];
  const from = sun ? unit([open[0] + (sun.across * 1.6 - open[0]) * shows, open[1] + (Math.max(0.05, sun.up) * 1.6 - open[1]) * shows, open[2] + (-sun.ahead * 1.6 - open[2]) * shows]) : unit(open);
  // The shaded side: darker and bluer under a clear sun, hardly under an even sky.
  const dark = 0.76 - 0.14 * shows;
  // The air in front of him: less of it the nearer he is.
  const near = air?.veil ? { ...air.veil, amount: 1 - (1 - air.veil.amount) ** Math.max(0, distance / 12) } : null;
  const veil = air?.wash ? overVeil(near, air.wash) : near;
  return {
    light: [k[0], k[1], k[2]],
    shade: [k[0] * dark, k[1] * (dark + 0.015), k[2] * (dark + 0.06)],
    from,
    veil: veil && veil.amount > 0.002 ? { color: [veil.color.r / 255, veil.color.g / 255, veil.color.b / 255], amount: veil.amount } : null,
    glows,
    under: 1 - 0.35 * shadowOf(sun),
  };
}

/** How much of a shadow the sun makes, 0 to 1: none once it is nearly down. */
function shadowOf(sun: CharacterSun | null): number {
  if (!sun) return 0;
  const t = Math.min(1, Math.max(0, (sun.up - 0.03) / 0.2));
  return Math.min(1, Math.max(0, sun.shows)) * t * t * (3 - 2 * t);
}
/** As dark as the shaded side of him; in the open sky's blue, at its darkest in the land's own light. */
const SHADOW = 0.44;
export function sunlightOf(sun: CharacterSun | null, light: { r: number; g: number; b: number } | null): Sunlight | null {
  const strength = SHADOW * shadowOf(sun);
  if (!sun || strength < 0.01) return null;
  const k = (c: number, sky: number) => ((c ?? 255) / 255) * sky;
  // (Half the Sun's width in Earth's sky: 0.0047 radians.)
  return { from: unit([sun.across, sun.up, -sun.ahead]), strength, color: [k(light?.r ?? 255, 0.05), k(light?.g ?? 255, 0.07), k(light?.b ?? 255, 0.13)], spread: 0.0047 * Math.min(8, Math.max(0.3, sun.size)) };
}

/** Who casts a shadow now; `moved` goes up each time one of them is drawn anew. */
export type Casters = { all: Map<string, Caster>; moved: number };

export function cast(c: Casters, id: string, caster: Caster) {
  c.all.set(id, caster);
  c.moved++;
}
export function uncast(c: Casters, id: string) {
  if (c.all.delete(id)) c.moved++;
}

/** What of his light changes how he is drawn (the event horizon's flicker in steps the eye can see). */
export function lightKey(lit: CharacterLight, filled: boolean): string {
  return [filled ? 1 : 0, ...lit.light, ...lit.from, lit.under, lit.veil?.amount ?? 0, ...(lit.veil?.color ?? [])].map((v) => v.toFixed(3)).join() + lit.glows.map((g) => g.color.map((v) => Math.round(v * 80)).join() + g.from.map((v) => v.toFixed(2)).join()).join();
}
