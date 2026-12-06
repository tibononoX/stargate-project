// The land as the graphics card draws it (lib/glLand.ts, lib/glParticles.ts): the paints and triangles it is
// built from, what moves and how, where the particles are.
import { describe, expect, it } from 'vitest';
import { MODE, cubicBezier, groupAt, motionAt, particlesBox, planLand, snap, swayNow, swayWeights } from '../src/lib/glLand.ts';
import { flatten } from '../src/lib/glPath.ts';
import { tuft } from '../src/lib/shapes.ts';
import { seededRandom } from '@stargate/shared';
import { easeInOut, particleAt } from '../src/lib/glParticles.ts';
import type { Particle, Shape } from '../src/lib/scene.ts';
import { trianglesArea } from '../src/lib/triangulate.ts';

const rect = (x: number, y: number, w: number, h: number) => `M${x},${y}L${x + w},${y}L${x + w},${y + h}L${x},${y + h}Z`;
/** The vertices (x, y) of one paint in a buffer of x, y, paint, sway. */
const of = (buffer: Float32Array, paint: number) => {
  const out: number[] = [];
  for (let k = 0; k < buffer.length; k += 4) if (buffer[k + 2] === paint) out.push(buffer[k]!, buffer[k + 1]!);
  return out;
};

describe('grass swaying in the wind', () => {
  it("bends each blade from its own foot: none there, most at its tip, as pliant as the shape", () => {
    const d = tuft(100, 200, 20, seededRandom(3, 1));
    const polys = flatten(d);
    const tris = polys.flatMap((p) => p.points);
    const weights = swayWeights(polys, tris, 1);
    const half = swayWeights(polys, tris, 0.5);
    polys.forEach((p) => {
      const ys = p.points.filter((_, i) => i % 2 === 1);
      const foot = Math.max(...ys);
      const top = Math.min(...ys);
      expect(foot - top).toBeGreaterThan(5);
    });
    expect(Math.min(...weights)).toBe(0);
    expect(Math.max(...weights)).toBeGreaterThan(10);
    weights.forEach((w, i) => expect(half[i]).toBeCloseTo(w / 2, 9));
  });

  it('puts the swaying blades in a group of their own, their bend in their vertices', () => {
    const grass = tuft(100, 200, 20, seededRandom(3, 1));
    const plan = planLand([{ shapes: [{ d: rect(0, 0, 50, 50), fill: 'r0sa' }, { d: grass, fill: 'f0', sway: 1 }] }], 1920, 1080, 1);
    const g = plan.paints[1]!.group;
    expect(plan.groups[g]!.sway).toBe(true);
    expect(plan.paints[0]!.group).toBe(0);
    const bends = Array.from({ length: plan.translucent.length / 4 }, (_, k) => plan.translucent[k * 4 + 3]!);
    expect(Math.max(...bends)).toBeGreaterThan(10);
    expect(Array.from({ length: plan.opaque.length / 4 }, (_, k) => plan.opaque[k * 4 + 3])).toEqual(Array(plan.opaque.length / 4).fill(0));
  });

  it("bends them with the wind's gusts, more in a gale, its way across the view; still in a light air", () => {
    const wind = (mean: number, across = 1) => ({ seed: 5, mean, intensity: 0.3, across });
    expect(swayNow(null, 1.8e12)).toBeNull();
    expect(swayNow(wind(0.6), 1.8e12, 1)).toBeNull();
    const breeze = swayNow(wind(6), 1.8e12, 1)!;
    const gale = swayNow(wind(20), 1.8e12, 1)!;
    expect(breeze.bend).toBeGreaterThan(0.02);
    expect(gale.bend).toBeGreaterThan(breeze.bend * 2);
    expect(gale.bend).toBeLessThan(0.46);
    expect(swayNow(wind(6), 1.8e12, 1.6)!.bend).toBeGreaterThan(breeze.bend);
    expect(swayNow(wind(6, -0.8), 1.8e12, 1)!.bend).toBeLessThan(0);
    // Its steps too small to show: a hundredth of a pixel's bend on a blade 25 px high, a sixtieth of the wave.
    for (let t = 0; t < 3000; t += 16) {
      const a = swayNow(wind(8), 1.8e12 + t)!;
      const b = swayNow(wind(8), 1.8e12 + t + 16)!;
      expect(Math.abs(a.bend - b.bend) * 25).toBeLessThan(0.5);
    }
  });
});

describe('the plan', () => {
  it('draws opaque fills front first, and the rest in order, each paint at its place in the drawing order', () => {
    const shapes: Shape[] = [
      { d: rect(0, 0, 100, 100), fill: 'r0sa' },
      { d: rect(10, 10, 50, 50), fill: 'r0sb', clip: rect(0, 0, 40, 40) },
      { d: rect(20, 20, 10, 10), fill: 'lava', className: 'scene-pulse' },
      { d: rect(30, 30, 10, 10), fill: 'r0fa', opacity: 0.5 },
      { d: rect(200, 200, 10, 10), stroke: 'r0k', width: 2 },
      { d: rect(0, 0, 50, 50), fill: 'r1sa' },
    ];
    const plan = planLand([{ shapes }], 1920, 1080, 1);
    expect(plan.paints.map((p) => p.mode)).toEqual([MODE.solid, MODE.solid, MODE.solid, MODE.solid, MODE.solid, MODE.solid]);
    // Opaque: the plain fills and the stroke, nearest (last drawn) first.
    const opaquePaints = [...new Set(Array.from({ length: plan.opaque.length / 4 }, (_, k) => plan.opaque[k * 4 + 2]))];
    expect(opaquePaints).toEqual([5, 4, 0]);
    // The rest: the clipped fill, the pulsing lava, the half-faded fill, in order.
    const rest = [...new Set(Array.from({ length: plan.translucent.length / 4 }, (_, k) => plan.translucent[k * 4 + 2]))];
    expect(rest).toEqual([1, 2, 3]);
    expect(trianglesArea(of(plan.opaque, 0))).toBeCloseTo(10000);
    expect(plan.paints[1]!.clip).toBe(0);
    expect(plan.clips).toHaveLength(1);
    // A clip's windings (a fan from its first point) and the quad that covers them.
    expect(plan.clips[0]).toEqual({ first: 0, count: 6, cover: 6 });
    // What moves or fades by itself is in a group of its own.
    expect(plan.groups[plan.paints[2]!.group]!.motion).toBe('pulse');
    expect(plan.paints[0]!.group).toBe(0);
    // The box: what is drawn, with room round it, inside the scene.
    expect(plan.box).toEqual({ x: 0, y: 0, w: 235, h: 235 });
  });

  it('gives fades, glows and textures their paints, sharing a tile between shapes', () => {
    const texture = { d: rect(0, 0, 2, 2), w: 8, h: 8, fill: 'r0fa' as const };
    const plan = planLand(
      [
        {
          shapes: [
            { d: rect(0, 0, 10, 10), texture },
            { d: rect(20, 0, 10, 10), texture },
            { d: rect(0, 20, 10, 10), fill: 'haze', fade: [20, 30] },
            { d: rect(40, 20, 20, 10), fill: 'lava', halo: true, night: true },
          ],
        },
      ],
      1920,
      1080,
      1,
    );
    expect(plan.tiles).toHaveLength(1);
    expect(plan.paints.map((p) => p.mode)).toEqual([MODE.tile, MODE.tile, MODE.fade, MODE.radial]);
    expect(plan.paints[2]!.params).toEqual([20, 30, 0, 0]);
    expect(plan.paints[3]!.params).toEqual([50, 25, 10, 5]);
    expect(plan.groups[plan.paints[3]!.group]).toMatchObject({ night: true });
  });

  it('puts a halo under each glowing run and the glow layer, from its own shapes', () => {
    const plan = planLand(
      [
        { shapes: [{ d: rect(0, 0, 10, 10), fill: 'r0sa' }, { d: rect(40, 0, 10, 10), fill: 'lantern', className: 'scene-lum scene-lum-3' }] },
        { shapes: [{ d: rect(0, 50, 10, 10), stroke: 'lava', width: 2 }], glow: true },
      ],
      1920,
      1080,
      1,
    );
    // r0sa; the lum run's two halos (outer, inner) then its shape; the glow layer's halo then its stroke.
    expect(plan.paints.map((p) => p.mode)).toEqual([MODE.solid, MODE.halo, MODE.halo, MODE.solid, MODE.halo, MODE.solid]);
    expect(plan.halos.map((h) => h.sigma)).toEqual([2.5, 1, 2]);
    // A glowing run's halos come from what it shows; a glow path's from its whole shape, none under the path.
    expect(plan.halos.map((h) => [h.whole, h.occlude])).toEqual([[false, false], [false, false], [true, true]]);
    // A halo's source: its run's triangles, painted as its run's.
    expect(Array.from({ length: plan.haloVertices.length / 3 }, (_, k) => plan.haloVertices[k * 3 + 2])).toEqual([...Array(6).fill(3), ...Array(plan.haloVertices.length / 3 - 6).fill(5)]);
    expect(plan.groups[plan.paints[1]!.group]).toMatchObject({ lum: 'scene-lum scene-lum-3' });
    expect(plan.groups[plan.paints[4]!.group]).toMatchObject({ glow: true });
  });

  it('masks a shape whose subpaths turn both ways (their overlap a hole, as SVG fills it)', () => {
    // Two squares overlapping, the second drawn the other way round: SVG leaves their overlap empty.
    const d = `${rect(0, 0, 20, 20)}M10,10L10,30L30,30L30,10Z`;
    const plan = planLand([{ shapes: [{ d, fill: 'r0sa' }, { d: rect(100, 0, 10, 10), fill: 'r0sb' }] }], 1920, 1080, 1);
    expect(plan.paints[0]!.mask).toBe(0);
    expect(plan.paints[1]!.mask).toBe(-1);
    // Masked, it is drawn with the rest, each square filled whole under it and a band along its outline (its edges
    // from the mask alone).
    const area = trianglesArea(of(plan.translucent, 0));
    expect(area).toBeGreaterThan(800);
    expect(area).toBeLessThan(800 + 8 * 20 * 2.5 * 2);
    expect(trianglesArea(of(plan.opaque, 1))).toBeCloseTo(100);
  });

  it("keeps the particles' canvas to where they go: embers near the ground leave the sky alone, snow falls through all", () => {
    const ember: Particle = { kind: 'ember', x: 900, y: 800, size: 3, duration: 8, delay: 0, drift: 20 };
    const box = particlesBox([ember, { ...ember, x: 300, y: 900 }], 1140, 1920, 1080, 1)!;
    // Up 320 px from where they stand, their glow round them; down to where they stand.
    expect(box.y).toBeGreaterThan(800 - 340);
    expect(box.y).toBeLessThan(800 - 320);
    expect(box.y + box.h).toBeLessThan(930);
    expect(box.x).toBeLessThan(300 - 20);
    const snow: Particle = { kind: 'snow', x: 500, y: -20, size: 3, duration: 8, delay: 0, drift: 40 };
    const fall = particlesBox([snow], 1140, 1920, 1080, 1)!;
    expect(fall).toMatchObject({ y: 0, h: 1080 });
    expect(particlesBox([], 1140, 1920, 1080, 1)).toBeNull();
  });

  it('snaps boxes to whole device pixels', () => {
    expect(snap({ x: 10.3, y: 0.2, w: 5, h: 5 }, 2, 1920, 1080)).toEqual({ x: 10, y: 0, w: 5.5, h: 5.5 });
    expect(snap({ x: -50, y: 1070, w: 100, h: 100 }, 1, 1920, 1080)).toEqual({ x: 0, y: 1070, w: 50, h: 10 });
    expect(snap({ x: 3000, y: 0, w: 10, h: 10 }, 1, 1920, 1080)).toBeNull();
  });
});

describe('what moves', () => {
  it('pulses and shimmers as app.css does', () => {
    expect(motionAt('pulse', 0).opacity).toBeCloseTo(1);
    expect(motionAt('pulse', 4).opacity).toBeCloseTo(0.55);
    expect(motionAt('pulse', 8).opacity).toBeCloseTo(1);
    expect(motionAt('shimmer', 0)).toEqual({ opacity: expect.closeTo(0.35), dx: expect.closeTo(-6) });
    expect(motionAt('shimmer', 5)).toEqual({ opacity: expect.closeTo(0.8), dx: expect.closeTo(6) });
    expect(motionAt(null, 3)).toEqual({ opacity: 1, dx: 0 });
  });

  it('fades each group by the night, the glow layer, a glowing step, its motion (none when asked for less)', () => {
    const none = { motion: null, night: false, lum: null, glow: false } as const;
    expect(groupAt(none, 3, 0.5, 1, false)).toEqual([1, 0]);
    expect(groupAt({ ...none, night: true }, 3, 0, 1, false)[0]).toBeCloseTo(0.2);
    expect(groupAt({ ...none, night: true, glow: true }, 3, 1, 1, false)[0]).toBeCloseTo(1);
    expect(groupAt({ ...none, lum: 'scene-lum scene-lum-0' }, 3, 0, 0.4, false)[0]).toBeCloseTo(0.4);
    expect(groupAt({ ...none, motion: 'pulse' }, 4, 0, 1, false)[0]).toBeCloseTo(0.55);
    expect(groupAt({ ...none, motion: 'pulse' }, 4, 0, 1, true)).toEqual([1, 0]);
  });

  it('eases as CSS does', () => {
    expect(easeInOut(0)).toBeCloseTo(0);
    expect(easeInOut(0.5)).toBeCloseTo(0.5);
    expect(easeInOut(1)).toBeCloseTo(1);
    expect(easeInOut(0.2)).toBeLessThan(0.2);
    expect(cubicBezier(0, 0, 0.58, 1, 0.5)).toBeGreaterThan(0.5);
    expect(cubicBezier(0, 0, 0.58, 1, 1)).toBeCloseTo(1);
  });

  it('moves the particles along their keyframes', () => {
    const ember: Particle = { kind: 'ember', x: 100, y: 500, size: 3, duration: 10, delay: 0, drift: 20 };
    expect(particleAt(ember, 0, 0, 1000)).toEqual({ x: 100, y: 500, scale: 1, opacity: 0 });
    expect(particleAt(ember, 1.5, 0, 1000)!.opacity).toBeCloseTo(1);
    expect(particleAt(ember, 5, 0, 1000)).toMatchObject({ x: 110, y: 340 });
    // A negative delay: already under way.
    expect(particleAt({ ...ember, delay: -5 }, 0, 0, 1000)).toMatchObject({ x: 110, y: 340 });
    // Before a positive delay, no keyframes yet: where it stands, shown whole.
    expect(particleAt({ ...ember, delay: 2 }, 1, 0, 1000)).toEqual({ x: 100, y: 500, scale: 1, opacity: 1 });
    const snow: Particle = { ...ember, kind: 'snow' };
    expect(particleAt(snow, 5, 0, 1000)).toMatchObject({ x: 110, y: 1000, opacity: 1 });
    const ash: Particle = { ...ember, kind: 'ash' };
    expect(particleAt(ash, 10 * 0.999, 0, 1000)!.scale).toBeCloseTo(3.5, 1);
  });

  it('shows fireflies only by night, as bright as it is dark', () => {
    const fly: Particle = { kind: 'firefly', x: 0, y: 0, size: 2.5, duration: 6, delay: 0, drift: 10, firefly: { color: '#cf6', blink: 'glow', move: 'wander', period: 2, phase: 0, halo: 8 } };
    expect(particleAt(fly, 1, 0, 1000)).toBeNull();
    expect(particleAt(fly, 1, 1, 1000)!.opacity).toBeCloseTo(0.85);
    expect(particleAt(fly, 1, 0.5, 1000)!.opacity).toBeCloseTo(0.425);
    expect(particleAt(fly, 3, 1, 1000)).toMatchObject({ x: expect.closeTo(10), y: expect.closeTo(-24) });
  });
});
