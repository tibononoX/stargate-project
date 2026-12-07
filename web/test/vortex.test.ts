// How the wormhole opens and closes (lib/vortex.ts): its moments against the server's and the sounds', one rise of light,
// each one's own look, whom the vortex catches, the iris in its way; and its shaders' sources (no WebGL in the tests).
import { TIMINGS, type GateState } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { FOAM_SHADER } from '../src/lib/eventHorizon.ts';
import { centreOf } from '../src/lib/gateShine.ts';
import { skin, vortexBox } from '../src/lib/glVortex.ts';
import { eyeOf } from '../src/lib/character/ground.ts';
import { FLICKER_MAX } from '../src/lib/horizonGlow.ts';
import { CLOSING, OPENING, SEA_LENGTH, VORTEX_DEFAULTS, VORTEX_GROUPS, VORTEX_SLIDERS, billowsAt, caught, clearOf, discAt, glowOf, inMedium, lastOf, over, ownOf, passageOf, radiusAt, reachAt } from '../src/lib/vortex.ts';

const gate = (phase: GateState['phase'], since = 5000, iris: GateState['iris'] = null) => ({ phase, since, iris });
const moments = (to: number, step = 10) => Array.from({ length: Math.floor(to / step) + 1 }, (_, i) => i * step);

describe('the moments', () => {
  it("are the server's: the vortex out when it says, back in as people may step through, dark as the gate resets", () => {
    expect(OPENING.burst).toBe(TIMINGS.open);
    expect(OPENING.flat).toBe(TIMINGS.open + TIMINGS.kawoosh);
    expect(CLOSING.gone).toBe(TIMINGS.close);
    for (const steps of [Object.values(OPENING), Object.values(CLOSING)]) expect([...steps].sort((a, b) => a - b)).toEqual(steps);
  });

  it('go on from the opening into the open gate, for whoever comes meanwhile too', () => {
    expect(passageOf(null)).toBeNull();
    expect(passageOf(gate('locked'))).toBeNull();
    expect(passageOf(gate('opening'))).toEqual({ kind: 'opening', at: 5000 });
    expect(passageOf(gate('open', 5000 + OPENING.flat))).toEqual({ kind: 'opening', at: 5000 });
    expect(passageOf(gate('closing'))).toEqual({ kind: 'closing', at: 5000 });
    expect(over('opening', Infinity)).toBe(false);
    expect([CLOSING.gone - 1, CLOSING.gone].map((ms) => over('closing', ms))).toEqual([false, true]);
  });
});

describe('the disc', () => {
  it('is the calm surface alone once open, whatever the moment after', () => {
    for (const ms of [OPENING.calm, 60_000, Infinity]) expect(discAt('opening', ms)).toMatchObject({ surface: true, foam: false, light: 1, pale: 0 });
    expect(discAt('closing', 0)).toMatchObject({ surface: true, foam: false, light: 1, pale: 0 });
  });

  it('shows nothing before its first flecks, all of it white as the vortex comes, nothing once closed', () => {
    expect(discAt('opening', OPENING.wisps).mask[0]).toBeLessThan(-2);
    for (const ms of [OPENING.white, OPENING.burst]) {
      const { mask, white, surface } = discAt('opening', ms);
      expect(mask[0]).toBeGreaterThan(2);
      expect(white[0]).toBeGreaterThan(1);
      expect(surface).toBe(false);
    }
    expect(discAt('closing', CLOSING.white)).toMatchObject({ surface: false });
    expect(discAt('closing', CLOSING.gone)).toMatchObject({ surface: false, light: 0 });
  });

  it('closes in without a step back, and tears without one', () => {
    let last = -Infinity;
    for (const ms of moments(OPENING.white)) {
      const [x] = discAt('opening', ms).mask;
      expect(x).toBeGreaterThanOrEqual(last);
      last = x;
    }
    last = Infinity;
    for (const ms of moments(CLOSING.gone)) {
      const [x] = discAt('closing', ms).mask;
      expect(x).toBeLessThanOrEqual(last);
      last = x;
    }
  });

  it('is one rise of light and one fall, never a flash: no more than a quarter of it in a frame or two', () => {
    for (const [kind, to] of [['opening', OPENING.calm], ['closing', CLOSING.gone]] as const) {
      const light = moments(to).map((ms) => discAt(kind, ms).light);
      const top = light.indexOf(Math.max(...light));
      expect(Math.max(...light)).toBeLessThanOrEqual(FLICKER_MAX);
      for (let i = 1; i < light.length; i++) {
        if (i <= top) expect(light[i]!).toBeGreaterThanOrEqual(light[i - 1]! - 1e-9);
        else expect(light[i]!).toBeLessThanOrEqual(light[i - 1]! + 1e-9);
        if (i >= 3) expect(Math.abs(light[i]! - light[i - 3]!)).toBeLessThan(FLICKER_MAX / 4);
      }
    }
    expect(discAt('opening', 0).light).toBe(0);
  });

  it("changes its light's colour in a few steps only (each draws the scene's page again)", () => {
    const blue = [0.4, 0.64, 1.1] as [number, number, number];
    for (const [kind, to] of [['opening', OPENING.calm], ['closing', CLOSING.gone]] as const) {
      const colours = moments(to).map((ms) => glowOf(discAt(kind, ms), blue).color.join());
      expect(new Set(colours).size).toBeLessThanOrEqual(6);
    }
    expect(glowOf(discAt('opening', OPENING.calm), blue)).toEqual({ color: blue, level: 1 });
  });
});

describe('the vortex', () => {
  it('bursts out, stays out, and is back in as the wormhole opens', () => {
    for (const ms of [0, OPENING.burst, OPENING.flat, Infinity]) expect(reachAt(ms)).toBe(0);
    expect(reachAt(OPENING.burst + 200)).toBeGreaterThan(0.4 * VORTEX_DEFAULTS.length);
    expect(reachAt(OPENING.back)).toBeCloseTo(VORTEX_DEFAULTS.length);
    let last = 0;
    for (const ms of moments(OPENING.flat)) {
      const reach = reachAt(ms);
      if (ms <= OPENING.back) expect(reach).toBeGreaterThanOrEqual(last);
      else expect(reach).toBeLessThanOrEqual(last);
      last = reach;
    }
    expect(billowsAt(OPENING.burst)).toBeGreaterThan(billowsAt(OPENING.back));
    expect(billowsAt(OPENING.flat)).toBeGreaterThan(billowsAt(OPENING.back));
  });

  it('is a round head on a narrower neck', () => {
    expect(radiusAt(0)).toBe(0);
    expect(radiusAt(1.8)).toBeCloseTo(VORTEX_DEFAULTS.head);
    expect(radiusAt(20)).toBeCloseTo(VORTEX_DEFAULTS.neck);
  });

  it('has its own look each time, the same for everyone who sees it', () => {
    const looks = Array.from({ length: 60 }, (_, i) => ownOf(1_796_651_000_000 + i * 7919));
    expect(ownOf(1_796_651_000_000)).toEqual(looks[0]);
    for (const key of ['twist', 'side', 'long', 'seed'] as const) expect(new Set(looks.map((l) => l[key])).size, key).toBe(looks.length);
    for (const key of Object.keys(VORTEX_DEFAULTS) as (keyof typeof VORTEX_DEFAULTS)[]) {
      if (key === 'lean' || key === 'flash') continue;
      const all = looks.map((l) => l.params[key]);
      expect(new Set(all).size, key).toBeGreaterThan(50);
      // Never far from what was tuned.
      for (const v of all) expect(Math.abs(v - VORTEX_DEFAULTS[key])).toBeLessThanOrEqual(0.45 * VORTEX_DEFAULTS[key] + 1e-9);
    }
    // To both sides, and up more than down.
    expect(looks.some((l) => l.lean.x > 0.1) && looks.some((l) => l.lean.x < -0.1)).toBe(true);
    for (const l of looks) expect(l.lean.y).toBeGreaterThan(-0.2);
    // Even two a moment apart.
    expect(ownOf(1000).seed).not.toBe(ownOf(1001).seed);
    expect(ownOf(-Infinity).seed).toBeGreaterThanOrEqual(0);
  });

  it('has a slider for each number, the defaults inside their ranges', () => {
    expect(VORTEX_SLIDERS.map((s) => s.key).sort()).toEqual(Object.keys(VORTEX_DEFAULTS).sort());
    for (const { key, min, max, group } of VORTEX_SLIDERS) {
      expect(VORTEX_GROUPS).toContain(group);
      expect(VORTEX_DEFAULTS[key], key).toBeGreaterThanOrEqual(min);
      expect(VORTEX_DEFAULTS[key], key).toBeLessThanOrEqual(max);
    }
  });

  it('fits its layer, however big it comes', () => {
    const view = { width: 4000, height: 4000 };
    const box = { cx: 2000, top: 1600, size: 650 };
    for (const footing of ['ramp', 'buried', 'sgc'] as const) {
      const eye = eyeOf(box, footing);
      const layer = vortexBox(eye, centreOf(footing), view, VORTEX_DEFAULTS);
      for (let i = 0; i < 40; i++) {
        const { lean, params: p } = ownOf(i * 104729);
        const z = p.length - 1.8;
        const k = eye.focal / (eye.distance - z);
        const at = (z / p.length) ** 1.4;
        const x = eye.cx + at * lean.x * k;
        const r = (p.head + 0.4 * p.lumps) * k;
        expect(x - r).toBeGreaterThan(layer.x);
        expect(x + r).toBeLessThan(layer.x + layer.w);
        expect(eye.horizon + (eye.eye - centreOf(footing) - at * lean.y) * k - r).toBeGreaterThan(layer.y);
      }
    }
    // (Only what of it is in the view.)
    expect(vortexBox(eyeOf({ cx: 195, top: 100, size: 390 }, 'buried'), centreOf('buried'), { width: 390, height: 800 }, VORTEX_DEFAULTS)).toMatchObject({ x: 0, w: 390 });
  });

  it('is a closed skin of few enough corners for the card', () => {
    const { corners, triangles } = skin();
    expect(corners.length / 2).toBeLessThan(65_536);
    expect(Math.max(...triangles)).toBe(corners.length / 2 - 1);
  });
});

describe('whom it catches', () => {
  const ms = OPENING.back;
  const own = { lean: { x: 0, y: 0 }, params: VORTEX_DEFAULTS };
  const floor = { ramp: 1.02, buried: 0, sgc: 1.4 } as const;

  it('whoever stands before the gate, near enough, on any footing; not aside, nor behind it, nor where they begin', () => {
    for (const footing of ['ramp', 'buried', 'sgc'] as const) {
      const c = centreOf(footing);
      const y = floor[footing];
      expect(caught({ x: 0, y, z: 1 }, c, ms, own), footing).toBe(true);
      expect(caught({ x: 0.9, y, z: 2 }, c, ms, own), footing).toBe(true);
      // In the ring as it forms.
      expect(caught({ x: 0, y, z: -0.3 }, c, ms, own), footing).toBe(true);
      expect(caught({ x: 0, y, z: -1.5 }, c, ms, own), footing).toBe(false);
      expect(caught({ x: 3, y, z: 2 }, c, ms, own), footing).toBe(false);
      expect(caught({ x: 0, y, z: VORTEX_DEFAULTS.length + 0.5 }, c, ms, own), footing).toBe(false);
    }
    // Where the characters begin (features/CharacterLayer.tsx START, SGC_START), however it leans.
    for (let i = 0; i < 300; i++) {
      const each = ownOf(i * 104729);
      for (const t of moments(OPENING.flat, 50)) {
        expect(caught({ x: -2.6, y: 0, z: 4.4 }, centreOf('ramp'), t, each)).toBe(false);
        expect(caught({ x: -2.6, y: 0, z: 4.4 }, centreOf('buried'), t, each)).toBe(false);
        expect(caught({ x: -2.75, y: 0, z: 6 }, centreOf('sgc'), t, each)).toBe(false);
      }
    }
  });

  it('only while it is out there', () => {
    const him = { x: 0, y: 0, z: 3 };
    const c = centreOf('buried');
    expect(moments(OPENING.burst).some((t) => caught(him, c, t, own))).toBe(false);
    expect(caught(him, c, OPENING.burst + 100, own)).toBe(false);
    expect(caught(him, c, OPENING.full, own)).toBe(true);
    expect(caught(him, c, OPENING.flat, own)).toBe(false);
    // Under the sea it comes less far.
    const sea = inMedium(VORTEX_DEFAULTS, { sea: true });
    expect(sea.length).toBeCloseTo(SEA_LENGTH * VORTEX_DEFAULTS.length);
    expect(caught({ ...him, z: 3.8 }, c, ms, own)).toBe(true);
    expect(caught({ ...him, z: 3.8 }, c, ms, { ...own, params: sea })).toBe(false);
    expect(lastOf({ sea: true })).toBeGreaterThan(lastOf({ sea: false }));
  });
});

describe('an iris in its way', () => {
  const shut = { closed: true, movingUntil: null };
  it('holds it back, shut, closing or still opening; one that closes on it cuts it off for good', () => {
    expect(clearOf(null, null)).toBeNull();
    expect(clearOf(null, gate('closing'))).toBeNull();
    expect(clearOf(null, gate('opening'))).toEqual({ at: 5000, clear: true });
    expect(clearOf(null, gate('opening', 5000, { closed: false, movingUntil: null }))!.clear).toBe(true);
    for (const iris of [shut, { closed: true, movingUntil: 6000 }, { closed: false, movingUntil: 6000 }]) expect(clearOf(null, gate('opening', 5000, iris))!.clear).toBe(false);
    // It opens while the vortex is out: nothing springs out of it.
    const was = clearOf(null, gate('opening', 5000, shut));
    expect(clearOf(was, gate('opening', 5000, { closed: false, movingUntil: null }))!.clear).toBe(false);
    // The next opening starts anew; the same one stays the same object (the scene is not drawn again).
    expect(clearOf(was, gate('opening', 90_000))!.clear).toBe(true);
    const clear = clearOf(null, gate('opening'));
    expect(clearOf(clear, gate('open', 5000 + OPENING.flat, shut))).toBe(clear);
  });
});

describe('its shaders', () => {
  it('declare what they are fed, and keep their octaves in a loop', () => {
    const fed = [...readFileSync(new URL('../src/lib/glHorizon.ts', import.meta.url), 'utf8').split('private drawFoam')[1]!.matchAll(/\bu\.(u_\w+)!/g)].map((m) => m[1]!);
    expect(fed.length).toBeGreaterThan(12);
    for (const u of fed) expect(FOAM_SHADER).toMatch(new RegExp(`uniform \\w+ ${u};`));
    const source = readFileSync(new URL('../src/lib/glVortex.ts', import.meta.url), 'utf8');
    for (const text of [FOAM_SHADER, source]) for (const [, bound] of text.matchAll(/for \(int \w+ = 0; \w+ < ([^;]+);/g)) expect(bound).toContain('u_zero');
  });
});
