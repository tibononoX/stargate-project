// More things the biomes grow and build (the owner's request of 2026-12-04: more variety in every biome, a variant
// of each, new biomes): mangroves on their stilt roots, hoodoos, ice blocks of a frozen sea's pressure ridges,
// the floaters' gas bladders, the spire builders' banded towers, geyser jets, flowers. Each is an SVG path
// standing at (x, y), drawn clockwise like the rest (shapes.ts), from the scene's random stream. Pure.
import { circle, ellipse, f, footBack } from './shapes.ts';
import { rootedAll } from './sway.ts';

/** A mangrove: a rounded crown on a short trunk, arching stilt roots down into the water. */
export function mangrove(x: number, y: number, h: number, random: () => number): { crown: string; roots: string } {
  const w = h * (0.55 + random() * 0.25);
  const trunkTop = y - h * 0.42;
  let roots = '';
  const count = 4 + Math.floor(random() * 3);
  for (let i = 0; i < count; i++) {
    const t = count === 1 ? 0.5 : i / (count - 1);
    const fx = x + (t - 0.5) * w * 1.3;
    roots += `M${f(x + (t - 0.5) * w * 0.25)},${f(trunkTop + h * 0.08)}Q${f(x + (t - 0.5) * w * 0.9)},${f(trunkTop - h * 0.05)} ${f(fx)},${f(y)}`;
  }
  const crown = `M${f(x - w)},${f(trunkTop)}A${f(w)},${f(h * 0.42)} 0 0,1 ${f(x + w)},${f(trunkTop)}Q${f(x)},${f(trunkTop + h * 0.12)} ${f(x - w)},${f(trunkTop)}Z`;
  return rootedAll('tree', x, y, h, { crown, roots });
}

/** A hoodoo: a pillar of soft rock left by the wind under a harder cap stone, a little waisted. */
export function hoodoo(x: number, y: number, h: number, random: () => number): string {
  const w = h * (0.12 + random() * 0.1);
  const waist = w * (0.6 + random() * 0.25);
  const cap = w * (1.15 + random() * 0.35);
  const top = y - h;
  return `M${f(x - w)},${f(y)}Q${f(x - waist)},${f(y - h * 0.5)} ${f(x - w * 0.8)},${f(top + h * 0.12)}L${f(x - cap)},${f(top + h * 0.1)}Q${f(x)},${f(top - h * 0.04)} ${f(x + cap)},${f(top + h * 0.1)}L${f(x + w * 0.8)},${f(top + h * 0.12)}Q${f(x + waist)},${f(y - h * 0.5)} ${f(x + w)},${f(y)}${footBack(x - w, y, x + w, y, w * 0.18)}Z`;
}

/** Ice blocks heaved up where the floes of a frozen sea press together. */
export function iceRidge(x: number, y: number, w: number, random: () => number): string {
  let d = '';
  const blocks = 3 + Math.floor(random() * 4);
  for (let i = 0; i < blocks; i++) {
    const bx = x + (i / blocks - 0.5) * w;
    const bw = (w / blocks) * (0.8 + random() * 0.6);
    const bh = bw * (0.4 + random() * 0.7);
    const tilt = (random() - 0.5) * bw * 0.5;
    d += `M${f(bx - bw / 2)},${f(y)}L${f(bx - bw / 2 + tilt)},${f(y - bh)}L${f(bx + bw / 2 + tilt * 0.6)},${f(y - bh * (0.7 + random() * 0.3))}L${f(bx + bw / 2)},${f(y)}${footBack(bx - bw / 2, y, bx + bw / 2, y, bw * 0.06)}Z`;
  }
  return d;
}

/**
 * A floater: a gas bladder lighter than the thick air it hangs in, a lit patch on its skin where the light falls,
 * tendrils trailing under it; tied to the ground by a long tether, or drifting free.
 */
export function floater(x: number, y: number, r: number, random: () => number, tether?: number): { body: string; light: string; lines: string; glow: string } {
  const ry = r * (1.05 + random() * 0.3);
  const body = ellipse(x, y, r, ry);
  const light = ellipse(x - r * 0.35, y - ry * 0.4, r * 0.32, ry * 0.22);
  let lines = '';
  for (let i = 0; i < 3; i++) {
    const tx = x + (i - 1) * r * 0.45;
    lines += `M${f(tx)},${f(y + ry * 0.9)}q${f((random() - 0.5) * r * 0.6)},${f(r * 0.8)} ${f((random() - 0.5) * r * 0.4)},${f(r * (1.3 + random()))}`;
  }
  if (tether) lines += `M${f(x)},${f(y + ry)}Q${f(x + (random() - 0.5) * r * 2)},${f(y + ry + tether * 0.5)} ${f(x + (random() - 0.5) * r)},${f(y + ry + tether)}`;
  const parts = { body, light, lines, glow: circle(x, y + ry * 0.15, r * 0.35) };
  return tether ? rootedAll('float', x, y + ry + tether, tether + 2 * ry, parts) : parts;
}

/** A spire builders' tower: a tall cone, a little bent, with bands where each season's shell was laid down; its tip lights up at night. */
export function bandedSpire(x: number, y: number, h: number, random: () => number): { body: string; bands: string; tip: string } {
  const w = h * (0.07 + random() * 0.05);
  const bend = (random() - 0.5) * h * 0.18;
  const top = y - h;
  const body = `M${f(x - w)},${f(y)}Q${f(x - w * 0.6 + bend * 0.4)},${f(y - h * 0.55)} ${f(x + bend)},${f(top)}Q${f(x + w * 0.6 + bend * 0.4)},${f(y - h * 0.55)} ${f(x + w)},${f(y)}${footBack(x - w, y, x + w, y, w * 0.18)}Z`;
  let bands = '';
  for (let t = 0.15 + random() * 0.1; t < 0.85; t += 0.12 + random() * 0.1) {
    const half = w * (1 - t) * 0.95;
    const cx = x + bend * t * t;
    bands += `M${f(cx - half)},${f(y - h * t)}q${f(half)},${f(h * 0.012)} ${f(half * 2)},0`;
  }
  return { body, bands, tip: circle(x + bend, top + h * 0.02, Math.max(1, w * 0.35)) };
}

/** A geyser's jet and the spray falling from it. */
export function geyserJet(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  for (let i = 0; i < 7; i++) {
    const t = i / 6;
    d += ellipse(x + (random() - 0.5) * h * 0.05 * t, y - h * t, h * (0.03 + 0.07 * t), h * (0.06 + 0.06 * t));
  }
  return d;
}

/** A clump of flowers on short stems: a few dots of colour. */
export function flowers(x: number, y: number, size: number, random: () => number): string {
  let d = '';
  const count = 2 + Math.floor(random() * 4);
  for (let i = 0; i < count; i++) d += circle(x + (random() - 0.5) * size * 3, y - size * (0.8 + random() * 1.6), size * (0.45 + random() * 0.35));
  return d;
}
