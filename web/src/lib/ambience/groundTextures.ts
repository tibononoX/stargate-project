// The water's and the ground's textures as sound (docs/SOUND_PLAN.md, phase 3; ground.ts Texture): many small events
// rendered by code once per planet into a loop the voice plays (groundVoices.ts), each event placed at random through
// it, wrapping round its end so it joins seamlessly, from its own place across the view. Pure, tested
// (test/ambienceGround.test.ts). Nothing recorded.
import { seededRandom } from '@stargate/shared/random';
import { loudestTenths } from './creatures.ts';
import type { Grain, Texture } from './ground.ts';
import { isLiquid, liquidField } from './liquids.ts';

/** The textures' rate (Hz): a crust's ticks and the shrimps' clicks reach about 10 kHz. */
export const TEXTURE_RATE = 24000;
/** A texture's highest peak in its loop (its level 1): as a chorus's. */
export const TEXTURE_PEAK = 2;

/** How long a texture's two loops last (s): never lining up. */
export const textureSeconds = (texture: Texture, layer: number) => texture.seconds * (layer === 0 ? 1 : 1.21);

/**
 * One loop of a texture (`layer` 0 or 1, `seconds` long), stereo, at `rate`: as loud while it sounds as every voice at
 * level 1 (its loudest tenths of a second about 0.2 RMS), its peaks at most TEXTURE_PEAK.
 */
export function renderTexture(texture: Texture, rate: number, seconds: number, layer: number): [Float32Array, Float32Array] {
  const length = Math.max(1, Math.round(rate * seconds));
  // The waters, bubble by bubble (liquids.ts); the rest, their grains.
  const [left, right] = isLiquid(texture.id) ? liquidField(texture.id, rate, seconds, texture.seed, layer) : [new Float32Array(length), new Float32Array(length)];
  const random = seededRandom(texture.seed, 70 + layer);
  for (const g of texture.grains) {
    // A regular one (a cave's drip point): one place, its drops evenly spaced through the loop (a whole number of
    // them, so it joins), each a little early or late.
    const count = g.regular ? Math.max(1, Math.round(g.rate * seconds)) : Math.round(g.rate * seconds);
    const fixed = g.regular ? (random() < 0.5 ? -1 : 1) * (0.2 + 0.7 * random()) : 0;
    const phase = random() * length;
    for (let k = 0; k < count; k++) {
      // Mostly to one side: each event its own place, the two sides as unlike as a wide field heard through two ears.
      const pan = g.regular ? fixed : (random() < 0.5 ? -1 : 1) * (0.7 + 0.3 * random());
      const level = g.level[0] + (g.level[1] - g.level[0]) * random();
      // The far side hears it a fraction of a millisecond later, as the far ear does.
      const late = Math.round(rate * (0.0002 + 0.0007 * Math.abs(pan) * random()));
      const at = g.regular ? Math.floor(phase + ((k + 0.1 * (random() - 0.5)) * length) / count) % length : Math.floor(random() * length);
      event(left, right, rate, at, g, level, [Math.sqrt((1 - pan) / 2), Math.sqrt((1 + pan) / 2)], random, pan > 0 ? [late, 0] : [0, late]);
    }
  }
  let peak = 0;
  for (let i = 0; i < length; i++) peak = Math.max(peak, Math.abs(left[i]!), Math.abs(right[i]!));
  const rms = loudestTenths(left, right, rate);
  const scale = rms > 0 ? Math.min(0.2 / rms, TEXTURE_PEAK / peak) : 0;
  for (let i = 0; i < length; i++) {
    left[i]! *= scale;
    right[i]! *= scale;
  }
  return [left, right];
}

/** One event written into the loop from sample `start` (wrapping round its end). */
function event(left: Float32Array, right: Float32Array, rate: number, start: number, g: Grain, level: number, [gl, gr]: [number, number], random: () => number, [dl, dr]: [number, number] = [0, 0]): void {
  const size = left.length;
  const write = (i: number, v: number) => {
    left[(start + i + dl) % size]! += v * gl;
    right[(start + i + dr) % size]! += v * gr;
  };
  const pick = ([lo, hi]: [number, number]) => lo + (hi - lo) * random();
  const f = pick(g.f);
  const tau = Math.max(1e-4, pick(g.decay));
  switch (g.kind) {
    case 'bubble': {
      // Minnaert's ring, rising as it goes, out of a millisecond's start.
      const n = Math.min(Math.round(rate * 5 * tau), Math.round(rate * 0.8));
      let phase = 0;
      for (let i = 0; i < n; i++) {
        const t = i / rate;
        phase += (2 * Math.PI * f * (1 + ((g.rise - 1) * i) / n)) / rate;
        write(i, level * Math.min(1, t / 0.001) * Math.exp(-t / tau) * Math.sin(phase));
      }
      return;
    }
    case 'burst':
      // A big bubble breaking: its ring and its splash at once.
      event(left, right, rate, start, { ...g, kind: 'bubble', f: [f, f], decay: [tau, tau] }, level, [gl, gr], random, [dl, dr]);
      event(left, right, rate, start, { ...g, kind: 'slap', f: [f * 4, f * 4], decay: [tau / 3, tau / 3], q: 1 }, 0.3 * level, [gl, gr], random, [dl, dr]);
      return;
    case 'slap': {
      // Noise through a resonance at f, f / q wide (its gain about one at its peak), struck and dying.
      const r = Math.exp((-Math.PI * (f / Math.max(0.3, g.q))) / rate);
      const a1 = 2 * r * Math.cos((2 * Math.PI * f) / rate);
      const a2 = -r * r;
      let y1 = 0;
      let y2 = 0;
      const n = Math.min(Math.round(rate * 5 * tau), Math.round(rate * 0.8));
      for (let i = 0; i < n; i++) {
        const t = i / rate;
        const y = (1 - r) * (random() * 2 - 1) + a1 * y1 + a2 * y2;
        y2 = y1;
        y1 = y;
        write(i, level * 4 * Math.min(1, t / 0.002) * Math.exp(-t / tau) * y);
      }
      return;
    }
    case 'click': {
      const ring = g.q / (Math.PI * f);
      const n = Math.min(Math.round(rate * 5 * ring), Math.round(rate * 0.05));
      for (let i = 0; i < n; i++) write(i, level * Math.exp(-i / (rate * ring)) * Math.sin((2 * Math.PI * f * i) / rate));
      return;
    }
    case 'tick': {
      // The shortest broadband click: a breath of noise, its lows taken (each sample less the last).
      const n = Math.max(2, Math.round(rate * tau));
      let last = 0;
      for (let i = 0; i < n; i++) {
        const x = random() * 2 - 1;
        write(i, level * (x - last));
        last = x;
      }
      return;
    }
  }
}
