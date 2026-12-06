// The gate on the graphics card (lib/glGate.ts, features/gate/gateRaster.tsx): its pure parts. How it looks against
// the browser's drawing is measured in the browser (src/tuner/gateCompare.tsx sweepGate).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { turnedBox } from '../src/features/gate/gateRaster.tsx';
import { gateMatrix, gateShade, gateTint, LIGHTS_THROUGH_VEIL } from '../src/lib/gateLight.ts';
import { turnAbout, unionBox } from '../src/lib/glGate.ts';
import { madeWith } from '../src/features/useGlCanvas.ts';

const apply = (m: number[], x: number, y: number) => [m[0]! * x + m[2]! * y + m[4]!, m[1]! * x + m[3]! * y + m[5]!];

describe("the gate's filters as numbers", () => {
  it('are the colour matrices the browser applied (gateMatrix), channel by channel', () => {
    const veil = { color: { r: 150, g: 160, b: 170 }, amount: 0.4 };
    for (const [shade, v, share] of [
      [gateShade({ r: 70, g: 80, b: 120 }), null, 1],
      [null, veil, 1],
      [gateShade({ r: 200, g: 190, b: 180 }), veil, 1],
      [null, veil, LIGHTS_THROUGH_VEIL],
    ] as const) {
      const t = gateTint(shade, v, share)!;
      const m = gateMatrix(shade, v, share)!.split(' ').map(Number);
      expect([m[0], m[6], m[12]]).toEqual(t.k);
      expect([m[4], m[9], m[14]]).toEqual(t.o);
      // Nothing else in the matrix: no channel mixed into another, the alpha kept.
      expect([m[1], m[2], m[3], m[5], m[7], m[8], m[10], m[11], m[13], m[15], m[16], m[17], m[18], m[19]]).toEqual([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
    }
  });

  it('are none when they change nothing (no light of the hour, clear air)', () => {
    expect(gateTint(null, null)).toBeNull();
    expect(gateMatrix(null, null)).toBeNull();
  });
});

describe('a part turned on the way', () => {
  it('turns clockwise on the screen about its point, as CSS rotate()', () => {
    const m = turnAbout(90, 400, 400);
    // The top of the ring goes to its right.
    const [x, y] = apply(m, 400, 100);
    expect(x).toBeCloseTo(700);
    expect(y).toBeCloseTo(400);
    // Its point stays.
    const [cx, cy] = apply(m, 400, 400);
    expect(cx).toBeCloseTo(400);
    expect(cy).toBeCloseTo(400);
  });

  it('keeps all of a box turned inside the box round its corners', () => {
    const box = { x: 100, y: 50, w: 200, h: 80 };
    const turned = turnedBox(box, [150, 90], -60);
    const m = turnAbout(-60, 150, 90);
    for (const [x, y] of [
      [100, 50],
      [300, 50],
      [100, 130],
      [300, 130],
    ] as const) {
      const [px, py] = apply(m, x, y);
      expect(px).toBeGreaterThanOrEqual(turned.x - 1e-9);
      expect(py).toBeGreaterThanOrEqual(turned.y - 1e-9);
      expect(px).toBeLessThanOrEqual(turned.x + turned.w + 1e-9);
      expect(py).toBeLessThanOrEqual(turned.y + turned.h + 1e-9);
    }
    expect(turnedBox(box, [0, 0], 0)).toEqual(box);
  });

  it('lays the layers over the union of the parts, empty boxes aside', () => {
    expect(
      unionBox([
        { x: 10, y: 20, w: 30, h: 40 },
        { x: -5, y: 50, w: 10, h: 100 },
        { x: 999, y: 999, w: 0, h: 0 },
      ]),
    ).toEqual({ x: -5, y: 20, w: 45, h: 130 });
    expect(unionBox([])).toEqual({ x: 0, y: 0, w: 0, h: 0 });
  });
});

describe('the one canvas', () => {
  const src = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), 'utf8');

  it('lays the gate between the scene behind it and what stands in front of it, as their CSS z-indexes', () => {
    // The compositor orders layers by the nearest `data-gl-z` (lib/glCompositor.ts), the scene's being 0.
    expect(src('lib/glCompositor.ts')).toMatch(/closest\('\[data-gl-z\]'\)/);
    expect(src('features/gate/GateArt.tsx')).toContain(`data-gl-z={card ? '2' : undefined}`);
    expect(src('features/PlanetScene.tsx')).toMatch(/planet-scene-front[^\n]*data-gl-z=\{oneCanvas \? 3 : undefined\}/);
  });

  it('makes no layer on a lost context (they are made again on the new canvas)', () => {
    expect(src('features/useGlCanvas.ts')).toContain('if (compositor.lost) return;');
    expect(src('features/gate/useGlGate.ts')).toContain('compositor.lost');
  });

  it('sets each layer up as it is made, so also when it is made again on a new canvas after a lost context', () => {
    const made: string[] = [];
    const create = madeWith(
      (t) => (t ? { dispose() {}, name: 'layer' } : null),
      (r) => made.push(r.name),
    );
    expect(create(null as never)).toBeNull();
    expect(made).toEqual([]);
    create({} as never);
    create({} as never);
    expect(made).toEqual(['layer', 'layer']);
    // The layers whose size or content an effect sets only as it changes (it would not run again for a new renderer).
    for (const f of ['GlDecks', 'GlAurora', 'GlScene', 'GlLand', 'GlSky', 'GlGiant', 'GlBeam']) expect(src(`features/${f}.tsx`), f).toMatch(/useGlCanvas\(\s*holder,\s*madeWith\(/);
  });
});
