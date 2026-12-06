// The ground and the weather on the graphics card (lib/glGround.ts, docs/GL_PLAN.md phase 2): the passes read the same
// numbers as the CSS and SVG twins: the light pools, the clips, the gradients, the tiles' motion, the rain rings.
import { describe, expect, it } from 'vitest';
import { gateEmitters, horizonBloom } from '../src/lib/gateLight.ts';
import { clipPolygons, easeOut, fallShift, fogVeil, paintGradient, passBox, poolsOf, rippleAt, segmentsOf, slantIn, snowFills, unionOf } from '../src/lib/glGround.ts';
import { FOG } from '../src/lib/weather.ts';

const gate = { cx: 960, top: 200, size: 600 };

describe('the ground and the weather on the graphics card', () => {
  it("reads the gate's light pools back from their CSS masks", () => {
    const [horizon, chevrons] = gateEmitters(gate, { chevrons: [2, 3, 8], horizon: true }, 650, 1);
    expect(poolsOf(horizon!.mask)).toEqual([{ x: 960, y: 650, rx: 510, ry: 180, peak: 1 }]);
    // Chevrons 3 and 4 sit low enough to light the ground: a pool each.
    expect(poolsOf(chevrons!.mask)).toHaveLength(2);
  });

  it('reads a clip as the CSS polygon or SVG path it is, in px or in % of the scene', () => {
    expect(clipPolygons('polygon(0% 50%, 100% 50%, 100% 100%, 0% 100%)', 200, 100)).toEqual([[0, 50, 200, 50, 200, 100, 0, 100]]);
    expect(clipPolygons('polygon(10px 20px, 30px 20px, 30px 40px)', 200, 100)).toEqual([[10, 20, 30, 20, 30, 40]]);
    expect(clipPolygons('M0,0L10,0L10,10Z', 200, 100)[0]!.slice(0, 6)).toEqual([0, 0, 10, 0, 10, 10]);
  });

  it("lays the bolt's path out as segments", () => {
    expect(segmentsOf('M0,0L10,20L15,40M10,20l5,5')).toEqual([0, 0, 10, 20, 10, 20, 15, 40, 10, 20, 15, 25]);
  });

  it('reads the fills as CSS lays them out: the fog by distance, a light pool round the event horizon', () => {
    const veil = fogVeil('rgb(200, 205, 210)', 0.5, 100, 300, 1080)!;
    const g = paintGradient(veil.paint, 1920, 1080)!;
    // Down the scene: transparent to 100 px, the fog from 300 px on.
    expect(g.linear!.map((v) => +v.toFixed(9) + 0)).toEqual([960, 0, 0, +(1 / 1080).toFixed(9)]);
    expect(g.stops.map((s) => +s.at.toFixed(4))).toEqual([+(100 / 1080).toFixed(4), +(300 / 1080).toFixed(4), 1]);
    expect(g.stops[0]!.color[3]).toBe(0);
    expect(fogVeil('rgb(0, 0, 0)', 0.005, 0, 10, 1080)).toBeNull();
    const glow = horizonBloom(gate, { chevrons: [], horizon: true }, { color: { r: 200, g: 200, b: 200 }, amount: 0.5 }, [0.5, 0.7, 1], 620)!;
    const radial = paintGradient({ radial: glow.circle }, 1920, 1080)!;
    expect(radial.radial).toEqual([glow.circle.x, glow.circle.y, glow.circle.r]);
    expect(radial.stops.map((s) => s.color[3])).toEqual([0, +(0.06 + 0.2 * 0.5).toFixed(3), 0]);
  });

  it('lays snow in patches first, then whole', () => {
    expect(snowFills('polygon(0% 0%, 100% 0%, 100% 100%)', 'rgb(240, 244, 250)', 0.01, 0, 'url("x")')).toEqual([]);
    const light = snowFills('polygon(0% 0%, 100% 0%, 100% 100%)', 'rgb(240, 244, 250)', 0.2, 0, 'url("x")');
    expect(light).toHaveLength(1);
    expect(light[0]!.tile).toEqual({ url: 'url("x")', size: [600, 300] });
    expect(snowFills('polygon(0% 0%, 100% 0%, 100% 100%)', 'rgb(240, 244, 250)', 0.8, 0, 'url("x")')).toHaveLength(2);
  });

  it('keeps each pass in the box it covers', () => {
    const clip = 'polygon(100px 500px, 300px 500px, 300px 700px)';
    expect(passBox({ kind: 'fill', paint: { color: '#fff' }, opacity: 1, clip }, 1920, 1080)).toEqual({ x: 99, y: 499, w: 202, h: 202 });
    expect(passBox({ kind: 'fill', paint: { color: '#fff' }, opacity: 0 }, 1920, 1080)).toBeNull();
    const fall = { kind: 'fall' as const, layer: { color: '#fff', opacity: 0.5, tile: FOG, size: [1600, 1080] as [number, number], duration: 140, move: [1600, 0] as [number, number], angle: 0 }, view: { width: 1280, height: 720 } };
    expect(passBox(fall, 1920, 1080)).toEqual({ x: 0, y: 0, w: 1280, h: 720 });
    expect(unionOf([{ x: 0, y: 0, w: 10, h: 10 }, null, { x: 5, y: 5, w: 10, h: 10 }])).toEqual({ x: 0, y: 0, w: 15, h: 15 });
  });

  it('moves the tiles and rings as app.css does: by half pixels, eased out', () => {
    const layer = { color: '#fff', opacity: 1, tile: FOG, size: [180, 360] as [number, number], duration: 0.5, move: [0, 360] as [number, number], angle: 0 };
    expect(fallShift(layer, 0)).toEqual([0, 0]);
    expect(fallShift(layer, 0.25)).toEqual([0, 180]);
    // A whole cycle: back where it started.
    expect(fallShift(layer, 0.5)).toEqual([0, 0]);
    const [, y] = fallShift(layer, 0.1234);
    expect((y * 2) % 1).toBe(0);
    expect(easeOut(0)).toBeCloseTo(0, 5);
    expect(easeOut(1)).toBeCloseTo(1, 5);
    expect(rippleAt(0, 0.5).scale).toBeCloseTo(0.15, 6);
    expect(rippleAt(0, 0.5).opacity).toBeCloseTo(0.5, 6);
    expect(rippleAt(0.98, 0.5).opacity).toBeCloseTo(0.6, 2);
    expect(rippleAt(1.3999, 0.5).scale).toBeCloseTo(1, 2);
  });
});

describe('the rain and the snow in the gusts', () => {
  it('slant more in a gust and less in a lull, as fast as the wind blows them; level drifts and still air untouched', () => {
    expect(slantIn(22, 1)).toBe(22);
    expect(slantIn(22)).toBe(22);
    expect(slantIn(0, 2)).toBe(0);
    expect(slantIn(22, 2)).toBeGreaterThan(35);
    expect(slantIn(22, 2)).toBeLessThan(45);
    expect(slantIn(22, 0.5)).toBeLessThan(12);
    expect(slantIn(55, 3)).toBeLessThan(90);
  });
});
