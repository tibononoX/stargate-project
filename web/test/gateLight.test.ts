import { describe, expect, it } from 'vitest';
import { castBox, chevronBloom, gateEmitters, gateLightAt, gateLights, gateMatrix, gateVeil, horizonBloom, overVeil } from '../src/lib/gateLight.ts';
import { DEFAULT_GLOW_COLOR } from '../src/lib/horizonGlow.ts';
import { GROUND_LINE } from '../src/lib/mount.ts';

const gate = { cx: 960, top: 54, size: 650 };
const cut = 54 + 650 * 0.95;

describe('gateLightAt (the gate light that a puddle reflects)', () => {
  it('is nothing when the gate is dark', () => {
    expect(gateLightAt(gate, gateLights(0, false, false), cut, 1, 960, cut)).toEqual([0, 0, 0]);
  });

  it('is the wormhole light, full, at the foot of the gate, fading with distance, gone far away', () => {
    const lights = gateLights(0, false, true);
    const at = (x: number, y: number) => gateLightAt(gate, lights, cut, 1, x, y);
    const here = at(960, cut);
    expect(here).toEqual(DEFAULT_GLOW_COLOR);
    // In the surface's own colour, when it is given (measured from it).
    expect(gateLightAt(gate, lights, cut, 1, 960, cut, [0.2, 0.5, 1.1])).toEqual([0.2, 0.5, 1.1]);
    expect(at(960 + 200, cut)[2]).toBeLessThan(here[2]);
    expect(at(960 + 200, cut)[2]).toBeGreaterThan(0);
    expect(at(960 + 2000, cut)).toEqual([0, 0, 0]);
  });

  it('is dimmer by day (the exposure), and orange from the lit chevrons near the ground', () => {
    const night = gateLightAt(gate, gateLights(0, false, true), cut, 1, 960, cut);
    const day = gateLightAt(gate, gateLights(0, false, true), cut, 0.2, 960, cut);
    expect(day[2]).toBeCloseTo(night[2] * 0.2, 5);
    const chevrons = gateLightAt(gate, gateLights(7, true, false), cut, 1, 960 - 300, cut);
    expect(chevrons[0]).toBeGreaterThan(chevrons[2]);
    // Chevron 7 is below the ground line: lit, it lights nothing (at its foot, as with six lit).
    const under7 = 960 + ((525 - 400) / 800) * 650;
    const ground = gate.top + GROUND_LINE * gate.size;
    expect(gateLightAt(gate, gateLights(7, false, false), ground, 1, under7, ground)).toEqual(gateLightAt(gate, gateLights(6, false, false), ground, 1, under7, ground));
  });
});

describe('the air in front of the gate (gateVeil, gateMatrix)', () => {
  it('lays one veil over another as one: the fog over the low sun’s sky', () => {
    const fog = { color: { r: 200, g: 200, b: 200 }, amount: 0.5 };
    const sky = { color: { r: 255, g: 100, b: 0 }, amount: 0.1 };
    expect(overVeil(null, sky)).toEqual(sky);
    const both = overVeil(fog, sky);
    expect(both.amount).toBeCloseTo(0.55, 9);
    expect(both.color.r).toBeCloseTo((200 * 0.5 + 255 * 0.05) / 0.55, 6);
  });

  const fog = { color: { r: 200, g: 205, b: 210 }, mid: 0.7, near: 0.4 };

  it('veils the gate as much as the air between: none in clear air, more in thick fog, never all of it', () => {
    expect(gateVeil({ ...fog, mid: 0, near: 0 })).toBeNull();
    const thick = gateVeil(fog)!;
    expect(thick.color).toEqual(fog.color);
    expect(thick.amount).toBeCloseTo(0.47, 3);
    expect(gateVeil({ ...fog, mid: 0.2, near: 0.1 })!.amount).toBeLessThan(thick.amount);
    expect(gateVeil({ ...fog, mid: 1, near: 1 })!.amount).toBeLessThanOrEqual(0.85);
  });

  it("mixes the stone's light of the hour with the fog's colour, and the gate's lights less", () => {
    expect(gateMatrix(null, null)).toBeNull();
    expect(gateMatrix([0.5, 0.6, 0.7], null)).toBe('0.5 0 0 0 0 0 0.6 0 0 0 0 0 0.7 0 0 0 0 0 1 0');
    const veil = { color: { r: 255, g: 0, b: 102 }, amount: 0.5 };
    expect(gateMatrix([0.5, 0.6, 0.7], veil)).toBe('0.25 0 0 0 0.5 0 0.3 0 0 0 0 0 0.35 0 0.2 0 0 0 1 0');
    // A light shines through: half the veil hides it, half as much.
    expect(gateMatrix(null, veil, 0.5)).toBe('0.75 0 0 0 0.25 0 0.75 0 0 0 0 0 0.75 0 0.1 0 0 0 1 0');
  });
});

describe('the glow of the gate lights in thick air', () => {
  const gate = { cx: 960, top: 54, size: 650 };
  const cut = gate.top + 0.9 * gate.size;
  const thin = { color: { r: 200, g: 200, b: 200 }, amount: 0.1 };
  const thick = { color: { r: 200, g: 200, b: 200 }, amount: 0.6 };
  const radius = (css: string) => Number(/circle (\d+)px/.exec(css)![1]);

  it('glows round the lit chevrons above the ground in their own shape, wider in thicker air, none in clear air', () => {
    const lit = gateLights(8, true, true);
    expect(chevronBloom(gate, lit, null, cut)).toBeNull();
    expect(chevronBloom(gate, gateLights(0, false, true), thick, cut)).toBeNull();
    const glow = chevronBloom(gate, lit, thick, cut)!;
    // The lock chevron and the six above the ground (7 and 8 are buried): one wedge each, of five corners.
    expect(glow.d.match(/M/g)).toHaveLength(7);
    expect(glow.d.match(/L/g)).toHaveLength(7 * 4);
    const thinGlow = chevronBloom(gate, lit, thin, cut)!;
    expect(glow.far).toBeGreaterThan(thinGlow.far);
    expect(glow.alpha).toBeGreaterThan(thinGlow.alpha);
    // The lock chevron's wedge (the top one) points down, at the ring's centre: its point is below its base.
    const lock = chevronBloom(gate, gateLights(0, true, false), thick, cut)!.d;
    const ys = [...lock.matchAll(/[ML]([\d.]+),([\d.]+)/g)].map((m) => Number(m[2]));
    expect(ys[3]).toBeGreaterThan(ys[0]!);
  });

  it('rings the event horizon faintly in its own colour, only when it is open', () => {
    expect(horizonBloom(gate, gateLights(0, false, false), thick, [0.4, 0.64, 1.1])).toBeNull();
    expect(horizonBloom(gate, gateLights(0, false, true), null, [0.4, 0.64, 1.1])).toBeNull();
    const ring = horizonBloom(gate, gateLights(0, false, true), thick, [0.4, 0.64, 1.1])!.background;
    expect(ring).toContain('rgba(93, 148, 255');
    expect(radius(ring)).toBeGreaterThan(radius(horizonBloom(gate, gateLights(0, false, true), thin, [0.4, 0.64, 1.1])!.background));
  });

  it('glows round the part of the surface that shows: its layer holds the ring, cut flat where the gate is buried', () => {
    const { background, box } = horizonBloom(gate, gateLights(0, false, true), thick, [0.4, 0.64, 1.1], cut)!;
    const [r, x, y] = background.match(/circle (\d+)px at (\d+)px (\d+)px/)!.slice(1).map(Number) as [number, number, number];
    expect(box.x).toBeLessThanOrEqual(x - r);
    expect(box.x + box.w).toBeGreaterThanOrEqual(x + r);
    expect(box.y).toBeLessThanOrEqual(y - r);
    // Flat at the base: nothing below the cut, all of the ring above it.
    expect(box.y + box.h).toBe(Math.round(cut));
    expect(y + r).toBeGreaterThan(cut);
    // Unburied (no cut), the whole ring.
    expect(horizonBloom(gate, gateLights(0, false, true), thick, [0.4, 0.64, 1.1])!.box.y + horizonBloom(gate, gateLights(0, false, true), thick, [0.4, 0.64, 1.1])!.box.h).toBeGreaterThanOrEqual(y + r);
  });
});

describe('gateEmitters (the gate lights cast on the ground)', () => {
  it('cast each light from a layer no bigger than its pools (the ellipses its mask draws)', () => {
    const emitters = gateEmitters(gate, gateLights(8, true, true), cut, 1);
    expect(emitters.length).toBe(2);
    for (const e of emitters) {
      const pools = [...e.mask.matchAll(/ellipse (\d+)px (\d+)px at (\d+)px (\d+)px/g)].map((m) => m.slice(1).map(Number) as [number, number, number, number]);
      expect(pools.length).toBeGreaterThan(0);
      let left = Infinity;
      let right = -Infinity;
      for (const [rx, ry, x, y] of pools) {
        expect(e.box.x).toBeLessThanOrEqual(x - rx);
        expect(e.box.x + e.box.w).toBeGreaterThanOrEqual(x + rx);
        expect(e.box.y).toBeLessThanOrEqual(y - ry);
        expect(e.box.y + e.box.h).toBeGreaterThanOrEqual(y + ry);
        left = Math.min(left, x - rx);
        right = Math.max(right, x + rx);
      }
      // And no bigger (a pixel's rounding each side).
      expect(e.box.w).toBeLessThanOrEqual(right - left + 4);
    }
  });

  it('all fall within the box the lit ground is drawn in, whatever is lit', () => {
    const all = castBox(gate, cut);
    for (const lights of [{ chevrons: [0, 1, 2, 3, 4, 5, 6, 7, 8], horizon: true }, { chevrons: [2], horizon: false }, { chevrons: [3], horizon: false }])
      for (const { box } of gateEmitters(gate, lights, cut, 1)) {
        expect(box.x).toBeGreaterThanOrEqual(all.x);
        expect(box.y).toBeGreaterThanOrEqual(all.y);
        expect(box.x + box.w).toBeLessThanOrEqual(all.x + all.w);
        expect(box.y + box.h).toBeLessThanOrEqual(all.y + all.h);
      }
  });
});
