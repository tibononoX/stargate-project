// What lights the characters and Earth's ramp, and where their shadows fall (docs/CHARACTER_PLAN.md phase 3).
import { describe, expect, it } from 'vitest';
import { people } from './people.ts';
import { characterLight, sunlightOf, type CharacterSun } from '../src/lib/character/light.ts';
import { groundMesh, shadowBox, type Caster } from '../src/lib/character/glShadow.ts';
import { groundOf, seen } from '../src/lib/character/ground.ts';
import { gateLights } from '../src/lib/gateLight.ts';
import { HORIZON_RADIUS, NO_GLOWS, centreOf, shineOf, shineOn } from '../src/lib/gateShine.ts';
import { pastIris } from '../src/lib/horizonGlow.ts';
import { PLATFORM, RING_METRES } from '../src/lib/mount.ts';
import { RAMP } from '../src/lib/sgcRamp.ts';

const sum = (c: readonly number[]) => c.reduce((a, b) => a + b, 0);
const blue: [number, number, number] = [0.5, 0.8, 1.4];

describe("the gate's lights on what stands in front of it", () => {
  it('are where the gate is: the event horizon in the ring, the lit chevrons round it, those under the floor left out', () => {
    expect(HORIZON_RADIUS).toBeCloseTo(2.6, 1);
    // On Earth the ring's lowest point is on the floor.
    expect(centreOf('sgc')).toBeCloseTo(RING_METRES / 2, 1);
    expect(centreOf('ramp') - centreOf('buried')).toBeCloseTo(PLATFORM.height, 6);
    const s = shineOf(gateLights(8, true, true), 'sgc', 1, blue)!;
    expect(s.chevrons).toHaveLength(7);
    for (const [x, y] of s.chevrons) {
      expect(y).toBeGreaterThan(RAMP.top);
      expect(Math.hypot(x, y - s.centre)).toBeGreaterThan(HORIZON_RADIUS);
      expect(Math.hypot(x, y - s.centre)).toBeLessThan(RING_METRES / 2);
    }
    expect(shineOf(gateLights(0, false, false), 'sgc', 1, blue)).toBeNull();
    expect(shineOf(undefined, 'sgc', 1, blue)).toBeNull();
    expect(shineOf(gateLights(3, false, false), 'ramp', 1, blue)!.horizon).toBeNull();
  });

  it('the event horizon lights him from behind him, less further off and to the side, as it flickers; none while it is dark', () => {
    const s = shineOf(gateLights(0, false, true), 'buried', 1, blue)!;
    const on = (x: number, z: number, level = 1) => shineOn(s, { x, y: 0, z }, level)[0];
    const near = on(0, 0.5);
    expect(near.from[2]).toBeLessThan(0);
    expect(near.color[2]).toBeGreaterThan(near.color[0]);
    expect(sum(near.color)).toBeGreaterThan(0.8 * sum(blue));
    let last = Infinity;
    for (const z of [0.5, 1, 2, 4, 8]) {
      expect(sum(on(0, z).color)).toBeLessThan(last);
      last = sum(on(0, z).color);
    }
    expect(last).toBeLessThan(0.12 * sum(blue));
    expect(sum(on(5, 0.5).color)).toBeLessThan(0.15 * sum(near.color));
    expect(on(2, 2).from[0]).toBeLessThan(0);
    expect(sum(on(0, 2, 0.5).color)).toBeCloseTo(0.5 * sum(on(0, 2).color), 6);
    expect(on(0, 2, 0)).toBe(NO_GLOWS[0]);
    expect(shineOn(null, { x: 0, y: 0, z: 1 }, 1)).toBe(NO_GLOWS);
  });

  it('the chevrons light him only close by, from where they are', () => {
    const s = shineOf(gateLights(5, false, false), 'buried', 1, blue)!;
    const [x] = s.chevrons.find((c) => c[0] < 0 && c[1] < 1)!;
    const by = shineOn(s, { x: x + 0.4, y: 0, z: 0.4 }, 1)[1];
    expect(by.color[0]).toBeGreaterThan(0.4);
    expect(by.color[0]).toBeGreaterThan(by.color[2] * 3);
    expect(by.from[0]).toBeLessThan(0);
    expect(sum(shineOn(s, { x: 0, y: 0, z: 7 }, 1)[1].color)).toBeLessThan(0.05);
  });

  it('an iris keeps the light in as it closes, and lets it out as it opens', () => {
    expect([0, 1500, 3000, 9000].map((ms) => pastIris(true, ms))).toEqual([1, 0.5, 0, 0]);
    expect([0, 1500, 3000].map((ms) => pastIris(false, ms))).toEqual([0, 0.5, 1]);
    expect(pastIris(false, Infinity)).toBe(1);
  });
});

describe('his shadow', () => {
  const noon: CharacterSun = { across: 0.2, up: 0.95, ahead: 0.2, shows: 1, size: 1 };
  const white = { r: 255, g: 255, b: 255 };
  const view = { width: 1920, height: 950 };
  const ground = groundOf({ gate: { cx: 960, top: 57, size: 650 }, footing: 'floor', view });

  it('is as dark as the sun shows: none under clouds, indoors or once the sun is down', () => {
    expect(sunlightOf(noon, white)!.strength).toBeGreaterThan(0.4);
    expect(sunlightOf({ ...noon, shows: 0.5 }, white)!.strength).toBeLessThan(0.25);
    expect(sunlightOf({ ...noon, shows: 0 }, white)).toBeNull();
    expect(sunlightOf({ ...noon, up: 0.02 }, white)).toBeNull();
    expect(sunlightOf({ ...noon, up: -0.4 }, white)).toBeNull();
    expect(sunlightOf(null, null)).toBeNull();
    // A wide sun's has softer edges; the shade under him is lighter where the sun makes a shadow.
    expect(sunlightOf({ ...noon, size: 4 }, white)!.spread).toBeCloseTo(4 * 0.0047, 6);
    expect(characterLight(white, null, noon, 6).under).toBeLessThan(characterLight(white, null, { ...noon, shows: 0 }, 6).under);
  });

  it('falls away from the sun, longer as it gets lower, within the view', () => {
    const him: Caster = { model: people.man, skin: new Float32Array(0), at: { x: 0, y: 0, z: 4 }, facing: 0 };
    const box = (sun: CharacterSun) => shadowBox([him], ground, sunlightOf(sun, white)!.from)!;
    const feet = seen(ground.eye, him.at);
    const right = box({ ...noon, across: -0.8, up: 0.5, ahead: 0 });
    const left = box({ ...noon, across: 0.8, up: 0.5, ahead: 0 });
    expect(right.x + right.w - feet.x).toBeGreaterThan(2 * (feet.x - right.x));
    expect(feet.x - left.x).toBeGreaterThan(2 * (left.x + left.w - feet.x));
    expect(box({ ...noon, across: -0.97, up: 0.2, ahead: 0 }).w).toBeGreaterThan(right.w);
    // The sun behind the gate: towards the viewer.
    const front = box({ ...noon, across: 0, up: 0.6, ahead: 0.8 });
    expect(front.y + front.h).toBeGreaterThan(feet.y + 100);
    for (const b of [right, left, front]) {
      expect(b.x).toBeGreaterThanOrEqual(0);
      expect(b.x + b.w).toBeLessThanOrEqual(view.width);
      expect(b.y + b.h).toBeLessThanOrEqual(view.height);
    }
    expect(shadowBox([{ ...him, at: { x: 60, y: 0, z: 9 } }], ground, [0, 1, 0])).toBeNull();
  });

  it('has the whole ground the screen shows to fall on', () => {
    const { corners, triangles } = groundMesh(ground);
    expect(corners.every(Number.isFinite)).toBe(true);
    expect(Math.max(...triangles)).toBeLessThan(corners.length / 4);
    let [x0, x1, y1] = [Infinity, -Infinity, -Infinity];
    for (let i = 0; i < corners.length; i += 4) {
      const p = seen(ground.eye, { x: corners[i]!, y: corners[i + 1]!, z: corners[i + 2]! });
      x0 = Math.min(x0, p.x);
      x1 = Math.max(x1, p.x);
      y1 = Math.max(y1, p.y);
    }
    expect(x0).toBeLessThan(0);
    expect(x1).toBeGreaterThan(view.width);
    expect(y1).toBeGreaterThan(view.height);
  });
});
