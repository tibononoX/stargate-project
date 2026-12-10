// How the wormhole opens and closes (lib/vortex.ts): its moments against the server's and the sounds', one rise of light,
// each one's own look, whom the vortex catches, the iris in its way; and its shaders' sources (no WebGL in the tests).
import { TIMINGS, type GateState } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { FOAM_SHADER } from '../src/lib/eventHorizon.ts';
import { HORIZON_RADIUS, centreOf } from '../src/lib/gateShine.ts';
import { skin, vortexBox, nearestFirst } from '../src/lib/glVortex.ts';
import { eyeOf } from '../src/lib/character/ground.ts';
import { FLICKER_MAX } from '../src/lib/horizonGlow.ts';
import { BOILS, behindAt, bendAt, placeBoils, OPEN_AT, PHASES, PUFFS, PUFF_FLOATS, SHUTS, VORTEX_DEFAULTS, VORTEX_SLIDERS, WHEN, caught, clearAt, clearOf, discAt, discSmear, flecksAt, fluxAt, glowOf, hazeAt, inSea, joinedAt, lastOf, meltAt, moveMoments, ownOf, passageOf, placePuffs, pullAt, pulledAt, puffsOf, radiusAt, reachAt, sided, smearAt, stirAt, swellAt, turbulentAt, whirlAt, whitenAt, widthAt, type Phase } from '../src/lib/vortex.ts';

const gate = (phase: GateState['phase'], since = 5000, iris: GateState['iris'] = null) => ({ phase, since, iris });
const moments = (to: number, step = 10) => Array.from({ length: Math.floor(to / step) + 1 }, (_, i) => i * step);
/** Its size as it was first measured in the clip: the owner's saved one is theirs to choose. */
const WIDTHS = { widthBurst: 0.36, widthOut: 1, widthBack: 1, widthIn: 0.65 };
const own = ownOf(1, { ...VORTEX_DEFAULTS, ...WIDTHS, length: 1, neck: 1, headLong: 1 });

describe('the moments', () => {
  it("are the show's, and fit the server's: the vortex back in before people may step through, dark as the gate resets", () => {
    expect(OPEN_AT).toBe(TIMINGS.open + TIMINGS.kawoosh);
    // (The owner's to move, about when the server has it.)
    expect(Math.abs(WHEN.burst - TIMINGS.open)).toBeLessThanOrEqual(300);
    // The flecks come just before the sound, and have half a second and more to themselves.
    expect(WHEN.sound).toBe(TIMINGS.openSound);
    // (The pages have time to have it ready.)
    expect(WHEN.flecks).toBeGreaterThanOrEqual(150);
    expect(WHEN.flecks).toBeLessThan(WHEN.sound);
    expect(WHEN.flare - WHEN.flecks).toBeGreaterThan(500);
    expect(WHEN.flat).toBeLessThanOrEqual(OPEN_AT);
    expect(SHUTS.gone).toBe(TIMINGS.close);
    for (const times of [Object.values(WHEN), Object.values(SHUTS)]) expect([...times].sort((x, y) => x - y)).toEqual(times);
  });

  it('go on from the opening into the open gate, for whoever comes meanwhile too', () => {
    expect(passageOf(null)).toBeNull();
    expect(passageOf(gate('locked'))).toBeNull();
    expect(passageOf(gate('opening'))).toEqual({ kind: 'opening', at: 5000 });
    expect(passageOf(gate('open', 5000 + OPEN_AT))).toEqual({ kind: 'opening', at: 5000 });
    expect(passageOf(gate('closing'))).toEqual({ kind: 'closing', at: 5000 });
  });
});

describe('the disc', () => {
  it('is the calm surface alone once open, whatever the moment after, and until it pales', () => {
    for (const ms of [WHEN.calm, 60_000, Infinity]) expect(discAt('opening', ms)).toMatchObject({ surface: true, foam: false, light: 1, pale: 0 });
    for (const ms of [0, SHUTS.pale]) expect(discAt('closing', ms)).toMatchObject({ surface: true, foam: false, light: 1, pale: 0 });
  });

  it('shows nothing before its first flecks, all of it white before the vortex comes, nothing once closed', () => {
    expect(discAt('opening', WHEN.flecks).mask[0]).toBeLessThan(-2);
    // (From then on it is the surface itself, all froth.)
    const last = discAt('opening', WHEN.white - 1);
    expect([last.mask[0] > 0.3, last.white[0] > 2, last.surface]).toEqual([true, true, false]);
    expect(discAt('opening', WHEN.white)).toMatchObject({ surface: true, foam: false });
    expect(discAt('opening', WHEN.white).froth[0]).toBeGreaterThan(1.2);
    expect(discAt('opening', WHEN.white).froth[1]).toBeGreaterThan(0.9);
    expect(discAt('closing', SHUTS.white)).toMatchObject({ surface: false });
    expect(discAt('closing', SHUTS.gone)).toMatchObject({ surface: false, light: 0 });
  });

  it('has its flecks close in from the ring to the middle, as fast as it is set to, evenly or not', () => {
    const at = (share: number, gather = 1, gatherRush = 1) => flecksAt(WHEN.flecks + share * (WHEN.flare - WHEN.flecks), { gather, gatherRush });
    expect([at(0), at(1), at(1, 0.02), at(5)]).toEqual([0, 1, 1, 1]);
    expect(at(0.5)).toBeCloseTo(0.5);
    expect(at(0.25, 0.5)).toBeCloseTo(0.5);
    expect(at(0.5, 1, 3)).toBeLessThan(at(0.5));
    expect(at(0.5, 1, 0.3)).toBeGreaterThan(at(0.5));
  });

  it('closes in without a step back, and tears without one', () => {
    const closingIn = moments(WHEN.white).map((ms) => discAt('opening', ms).mask[0]);
    const tearing = moments(SHUTS.gone).map((ms) => discAt('closing', ms).mask[0]);
    expect([...closingIn].sort((a, b) => a - b)).toEqual(closingIn);
    expect([...tearing].sort((a, b) => b - a)).toEqual(tearing);
  });

  it('fades from the rim to the middle as the vortex comes out of what is left of the white', () => {
    const froth = moments(WHEN.back).filter((ms) => ms >= WHEN.white).map((ms) => discAt('opening', ms).froth);
    for (const i of [1, 2] as const) expect([...froth.map((k) => k[i])].sort((a, b) => b - a)).toEqual(froth.map((k) => k[i]));
    for (const k of froth) expect(k[0]).toBeGreaterThan(1.2);
    expect(discAt('opening', WHEN.burst + 150).froth[1]).toBeLessThan(0.9);
    // (As white as the disc when it comes, itself once it is out, lost in the disc again as it goes back.)
    expect([WHEN.burst, WHEN.full + 50, WHEN.back].map((ms) => joinedAt(ms))).toEqual([1, 0, 0]);
    expect(joinedAt(WHEN.flat)).toBeGreaterThan(0.7);
  });

  it('thins out into the calm surface, the rim first, without a step back', () => {
    const after = moments(WHEN.calm).filter((ms) => ms >= WHEN.flat).map((ms) => discAt('opening', ms));
    for (const i of [0, 1] as const) {
      const k = after.map((look) => look.froth[i]);
      expect([...k].sort((a, b) => b - a)).toEqual(k);
    }
    for (const { froth } of after) expect(froth[1]).toBeLessThanOrEqual(froth[0]);
    expect(discAt('opening', WHEN.clear).froth).toEqual([0, 0, 0]);
    const swell = after.map((look) => look.swell);
    expect([...swell].sort((a, b) => b - a)).toEqual(swell);
    expect(swell.at(-1)).toBeCloseTo(0);
  });

  it('is one rise of light and one fall, never a flash: no more than a quarter of it in a frame or two', () => {
    for (const [kind, to] of [['opening', WHEN.calm], ['closing', SHUTS.gone]] as const) {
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
    for (const [kind, to] of [['opening', WHEN.calm], ['closing', SHUTS.gone]] as const) expect(new Set(moments(to).map((ms) => glowOf(discAt(kind, ms), blue).color.join())).size).toBeLessThanOrEqual(6);
    expect(glowOf(discAt('opening', WHEN.calm), blue)).toEqual({ color: blue, level: 1 });
  });
});


describe('the vortex', () => {
  it('dissolves as it goes back in, whole until then', () => {
    expect([WHEN.burst, WHEN.full, WHEN.back].map((ms) => meltAt(ms))).toEqual([0, 0, 0]);
    expect(meltAt(WHEN.flat)).toBe(1);
  });

  it('is stretched out of the disc: its fabric drawn to the middle as it comes, let go as it goes back, at rest after', () => {
    const at = (ms: number) => pullAt(ms, own.shape)[0];
    expect([0, WHEN.burst, WHEN.clear, WHEN.calm, Infinity].map((ms) => Math.abs(at(ms)))).toEqual([0, 0, 0, 0, 0]);
    const out = moments(WHEN.back - 10).map(at);
    expect([...out].sort((a, b) => a - b)).toEqual(out);
    expect(out.at(-1)).toBeGreaterThan(0.5);
    // However elastic, the cloth never folds over itself; stiff, it stays where it is.
    for (const fabric of [0, 0.2, 0.5, 1]) {
      const [far, falls] = pullAt(WHEN.back, { ...own.shape, fabric });
      expect(far * falls < 1 && falls >= 1).toBe(true);
      expect(far > 0).toBe(fabric > 0);
    }
    const back = moments(WHEN.flat - 10).filter((ms) => ms >= WHEN.back).map(at);
    expect([...back].sort((a, b) => b - a)).toEqual(back);
    // Never a jump.
    for (const ms of moments(WHEN.clear)) expect(Math.abs(at(ms + 10) - at(ms)), `${ms}`).toBeLessThan(0.04);
  });

  it('is sucked back in, its flux reversed, each puff its own way: never the way out run backwards', () => {
    const flux = moments(WHEN.flat).map((ms) => fluxAt(ms, own.shape));
    const turn = WHEN.back / 10;
    expect(flux.slice(0, turn)).toEqual(flux.slice(0, turn).sort((a, b) => a - b));
    expect(flux.slice(turn)).toEqual(flux.slice(turn).sort((a, b) => b - a));
    for (const ms of moments(WHEN.flat)) expect(Math.abs(fluxAt(ms + 10, own.shape) - fluxAt(ms, own.shape)), `${ms}`).toBeLessThan(0.08);
    expect([WHEN.full, WHEN.back + 400].map((ms) => turbulentAt(ms))).toEqual([0, 1]);
    // Where its puffs are on the way back, against the moment of the way out when its flux was the same: most of them elsewhere.
    const at = (ms: number) => {
      const into = new Float32Array(PUFFS * PUFF_FLOATS);
      const n = placePuffs(puffsOf(own), own, ms, 4, into);
      return new Map(Array.from({ length: n }, (_, i) => [into[i * PUFF_FLOATS + 6]!, [...into.slice(i * PUFF_FLOATS, i * PUFF_FLOATS + 2)] as [number, number]]));
    };
    // (As far along its way back, whatever the owner's timings.)
    const ms = moments(WHEN.flat).find((t) => t > WHEN.back && fluxAt(WHEN.back, own.shape) - fluxAt(t, own.shape) >= 0.86)!;
    const same = moments(WHEN.back).reduce((best, t) => (Math.abs(fluxAt(t, own.shape) - fluxAt(ms, own.shape)) < Math.abs(fluxAt(best, own.shape) - fluxAt(ms, own.shape)) ? t : best), 0);
    const [then, now] = [at(same), at(ms)];
    const kept = [...now].filter(([seed, [x, y]]) => then.has(seed) && Math.hypot(x - then.get(seed)![0], y - then.get(seed)![1]) < 0.25);
    expect(now.size).toBeGreaterThan(30);
    expect(kept.length / now.size).toBeLessThan(0.5);
    // Nothing jumps as it turns back.
    const [before, after] = [at(WHEN.back), at(WHEN.back + 10)];
    for (const [seed, [x, y]] of after) if (before.has(seed)) expect(Math.hypot(x - before.get(seed)![0], y - before.get(seed)![1])).toBeLessThan(0.08);
  });

  it('sends a wave over the surface as it sinks back in, out to the rim and back from it, dying away by itself', () => {
    for (const ms of [0, WHEN.back, WHEN.flat + 1000 * VORTEX_DEFAULTS.waveLasts, Infinity]) expect(swellAt(ms)).toEqual([0, 0]);
    const crest = moments(WHEN.calm - 60).filter((ms) => ms > WHEN.flat - 250 && ms < WHEN.flat + 3500).map((ms) => swellAt(ms)[0]);
    expect([...crest].sort((a, b) => a - b)).toEqual(crest);
    expect(swellAt(WHEN.flat)[1]).toBeGreaterThan(0.8);
    expect(crest.at(-1)).toBeGreaterThan(1.5);
  });

  it('stirs the disc behind it, its flecks back over it, only while it is out: nothing of it at rest', () => {
    for (const ms of [0, WHEN.white - 1, WHEN.flat, WHEN.calm, Infinity]) {
      const { stir, flecked } = stirAt(ms, VORTEX_DEFAULTS);
      expect([stir[1], stir[2], flecked], `${ms}`).toEqual([0, 0, 0]);
    }
    expect(stirAt(WHEN.full, { stirs: 1 }).stir[1]).toBeGreaterThan(0.6);
    // (The flecks from the all white on: the owner's request.)
    for (const ms of [WHEN.white, WHEN.burst, WHEN.full, WHEN.back]) expect(stirAt(ms, VORTEX_DEFAULTS).flecked).toBe(1);
    expect(stirAt(WHEN.full, { stirs: 0 }).stir.slice(0, 2)).toEqual([0, 0]);
    // Its flakes never churn back, nor jump.
    const churned = moments(WHEN.calm).map((ms) => stirAt(ms, { stirs: 1 }).stir[0]);
    churned.forEach((c, i) => i > 0 && (expect(c - churned[i - 1]!).toBeGreaterThanOrEqual(0), expect(c - churned[i - 1]!).toBeLessThan(0.06)));
  });

  it('closes as in the show: its light gathers in the middle, then its white bursts out of it and fills the disc whatever is set; then it tears from a whole disc to nothing', () => {
    for (const ms of [0, SHUTS.pale, SHUTS.white, Infinity]) expect(whitenAt(ms, VORTEX_DEFAULTS)).toMatchObject({ gather: [0, 0], pale: 0, crinkled: 0, uneven: 0 });
    for (const set of [{}, { shutBurst: 0.1 }, { shutBurst: 0.95, shutSpread: 3 }, { shutSoft: 0.8, shutUneven: 2.5 }]) {
      const p = { ...VORTEX_DEFAULTS, ...set };
      const at = moments(SHUTS.white - 10).filter((ms) => ms > SHUTS.pale).map((ms) => whitenAt(ms, p));
      for (const of of [(w: (typeof at)[0]) => w.gather[0], (w: (typeof at)[0]) => w.edge[0], (w: (typeof at)[0]) => w.pale, (w: (typeof at)[0]) => w.crinkled]) expect(at.map(of).sort((a, b) => a - b)).toEqual(at.map(of));
      // None of the white before it bursts; past the ring, its softness with it, as the disc is white.
      const burst = SHUTS.pale + p.shutBurst * (SHUTS.white - SHUTS.pale);
      expect(whitenAt(burst - 1, p).edge[0]).toBeLessThan(-1);
      const end = whitenAt(SHUTS.white - 0.01, p);
      expect(end.edge[0] - end.edge[1]).toBeGreaterThan(1.04);
      expect(end.uneven).toBeLessThan(0.01);
    }
    expect(discAt('closing', SHUTS.white)).toMatchObject({ surface: false, foam: true });
    expect(discAt('closing', SHUTS.white - 1)).toMatchObject({ surface: true, foam: false });
    for (const shutTorn of [0.02, 0.42, 1]) {
      const { mask } = discAt('closing', SHUTS.tear + 0.01, { ...VORTEX_DEFAULTS, shutTorn, shutEdge: 0.5 });
      expect(mask[0], `${shutTorn}`).toBeGreaterThan(0);
    }
    expect(discAt('closing', SHUTS.gone).light).toBe(0);
  });

  it('bursts out, stays out, and is back in before the wormhole opens', () => {
    for (const ms of [0, WHEN.burst, WHEN.flat, Infinity]) expect(reachAt(ms, own.shape)).toBe(0);
    expect(reachAt(WHEN.back, own.shape)).toBeCloseTo(own.shape.length);
    const out = moments(WHEN.back).map((ms) => reachAt(ms, own.shape));
    const back = moments(WHEN.flat).slice(WHEN.back / 10).map((ms) => reachAt(ms, own.shape));
    expect([...out].sort((a, b) => a - b)).toEqual(out);
    expect([...back].sort((a, b) => b - a)).toEqual(back);
  });

  it('grows on the screen, seen from the ramp, from less than half the disc to well past it, without a step back', () => {
    const shape = { length: 5.4, head: 2.25, neck: 1.7, ...WIDTHS };
    const seen = moments(WHEN.back)
      .filter((ms) => ms >= WHEN.burst + 50)
      .map((ms) => {
        const reach = reachAt(ms, shape);
        return Math.max(...moments(reach * 100).map((c) => (radiusAt(reach - c / 100, shape, widthAt(ms, shape)) * 12) / (12 - c / 100))) / HORIZON_RADIUS;
      });
    expect(seen[0]).toBeLessThan(0.45);
    expect(seen.at(-1)).toBeGreaterThan(1.2);
    for (const [i, wide] of seen.entries()) if (i > 0) expect(wide).toBeGreaterThan(seen[i - 1]! - 0.005);
  });

  it('is as long and as wide, moment by moment, as it is set to be', () => {
    const p = { ...VORTEX_DEFAULTS, length: 1.5, widthBurst: 0.2, widthOut: 1.3, widthBack: 0.8, widthIn: 0.1 };
    expect(ownOf(7, p).shape.length).toBeCloseTo(1.5 * ownOf(7, { ...p, length: 1 }).shape.length);
    expect(widthAt(WHEN.burst, p)).toBeCloseTo(0.2);
    expect(widthAt(WHEN.full, p)).toBeGreaterThan(1);
    expect(widthAt(WHEN.back, p)).toBeCloseTo(0.8, 1);
    expect(widthAt(WHEN.flat, p)).toBeCloseTo(0.1);
    // Never a jump from one to the next.
    const all = moments(WHEN.flat).map((ms) => widthAt(ms, p));
    for (const [i, wide] of all.entries()) if (i > 0) expect(Math.abs(wide - all[i - 1]!), `${i}`).toBeLessThan(0.05);
  });

  it('has deep water behind it from the moment the disc is all white, under that white, until it calms down', () => {
    const at = (ms: number, behindWater = 1) => behindAt(ms, own.shape, HORIZON_RADIUS, { ...VORTEX_DEFAULTS, behindWater, breaks: 2.7, deepShows: 0, deepBare: 0, deepCalms: -0.12, deepCalm: 0.9 });
    const water = (ms: number, much = 1) => at(ms, much).water;
    for (const ms of [0, WHEN.white - 1, WHEN.clear, WHEN.calm, Infinity]) expect(water(ms), `${ms}`).toBe(0);
    for (const ms of [WHEN.white, WHEN.burst, WHEN.full, WHEN.back]) expect(water(ms), `${ms}`).toBe(1);
    // It begins all white; none is left over it once the vortex is fully out.
    expect(at(WHEN.white).over).toEqual([0, 0]);
    expect(at(WHEN.full).over).toEqual([1, 0]);
    expect(pulledAt(WHEN.full, own.shape, { behindWater: 1 })[0]).toBe(0);
    expect(water(WHEN.full, 0)).toBe(0);
    const all = moments(WHEN.calm).filter((ms) => ms >= WHEN.white).map((ms) => water(ms));
    for (const [i, v] of all.entries()) if (i > 0) expect(Math.abs(v - all[i - 1]!), `${i}`).toBeLessThan(0.05);
  });

  it('draws the event horizon out with it in 3D, then lets it swing to rest, gently, never past the vortex itself', () => {
    const p = { ...VORTEX_DEFAULTS, bend: 1, bendCurve: 2, bendSpring: 1, spiral: 0, spiralLasts: 1.2 };
    const far = (ms: number, much = 1) => bendAt(ms, own.shape, HORIZON_RADIUS, { ...p, bend: much })[0];
    for (const ms of [0, WHEN.white, WHEN.burst, WHEN.clear, WHEN.calm, Infinity]) expect(Math.abs(far(ms)), `${ms}`).toBeLessThan(0.001);
    expect(far(WHEN.full)).toBeGreaterThan(0.5);
    expect(far(WHEN.full, 0)).toBe(0);
    // (Inward as it swings.)
    expect(Math.min(...moments(WHEN.calm).map((ms) => far(ms)))).toBeLessThan(-0.05);
    const all = moments(WHEN.calm).map((ms) => far(ms));
    for (const [i, v] of all.entries()) if (i > 0) expect(Math.abs(v - all[i - 1]!), `${i}`).toBeLessThan(0.08);
    for (const ms of moments(WHEN.flat)) expect(far(ms), `${ms}`).toBeLessThanOrEqual(reachAt(ms, own.shape));
  });

  it('whirls out through the back of the gate right after it is back in, as in the movie, and in again, unless told not to', () => {
    const far = (ms: number, spiral = 1) => whirlAt(ms, { spiral, spiralLasts: 1.2 })[0];
    for (const ms of [0, WHEN.full, WHEN.flat - 100, WHEN.flat + 1200, WHEN.calm, Infinity]) expect(far(ms), `${ms}`).toBe(0);
    expect(Math.max(...moments(WHEN.calm).map((ms) => far(ms)))).toBeGreaterThan(4);
    expect(far(WHEN.flat + 300, 0)).toBe(0);
    const all = moments(WHEN.calm).map((ms) => far(ms));
    for (const [i, v] of all.entries()) if (i > 0) expect(Math.abs(v - all[i - 1]!), `${i}`).toBeLessThan(0.5);
  });

  it('is never see-through from behind while the vortex is out or it is deep water, nor all white as it closes', () => {
    const p = { ...VORTEX_DEFAULTS, behindWater: 1 };
    for (const ms of moments(WHEN.flat)) expect(clearAt('opening', ms, p), `${ms}`).toBe(0);
    for (const ms of moments(WHEN.calm)) if (behindAt(ms, own.shape, HORIZON_RADIUS, p).water === 1) expect(clearAt('opening', ms, p), `${ms}`).toBe(0);
    expect(clearAt('opening', Infinity, p)).toBe(1);
    expect([clearAt('closing', 0, p), clearAt('closing', SHUTS.white, p)]).toEqual([1, 0]);
  });

  it('turns back without a jolt, however close its moments are: its pace never jumps', () => {
    const was = { ...WHEN };
    for (const full of [was.full, was.back - 260, was.back - 150, was.burst + 500]) {
      moveMoments({ ...was, full }, SHUTS);
      const at = (ms: number) => reachAt(ms, own.shape);
      const pace = moments(was.flat - 200 - was.burst - 60, 4).map((i) => (at(was.burst + 60 + i + 4) - at(was.burst + 60 + i)) / 0.004);
      for (const [i, v] of pace.entries()) if (i > 0) expect(Math.abs(v - pace[i - 1]!), `${full} ${i * 4}`).toBeLessThan(1);
      expect(Math.abs((at(was.back + 2) - at(was.back - 2)) / 0.004)).toBeLessThan(0.5);
    }
    moveMoments(was, SHUTS);
  });

  it('boils behind its head too: bubbles on its column, none popping up or past the ring, none when set to none', () => {
    const into = new Float32Array(BOILS * PUFF_FLOATS);
    const shape = ownOf(7, { ...VORTEX_DEFAULTS, bodyBulge: 1, bodyCover: 1 });
    const boils = (ms: number, own = shape) => placeBoils(own, ms, reachAt(ms, own.shape), HORIZON_RADIUS, into);
    expect(boils(WHEN.full + 200)).toBeGreaterThan(BOILS / 2);
    expect(boils(WHEN.full + 200, ownOf(7, { ...VORTEX_DEFAULTS, bodyBulge: 0 }))).toBe(0);
    for (const ms of moments(WHEN.flat + 100)) {
      const n = boils(ms);
      expect(n).toBeLessThanOrEqual(BOILS);
      // (One check of every float, not an expect each: those were most of the time.)
      expect(into.subarray(0, n * PUFF_FLOATS).every(Number.isFinite), `${ms}`).toBe(true);
    }
    expect(boils(WHEN.burst)).toBe(0);
    expect(boils(WHEN.flat)).toBe(0);
  });

  it('has its own spikiness, from none to what is set, the same for every player', () => {
    const p = { ...VORTEX_DEFAULTS, crests: 0.5, spiky: 0.8, spikyVaries: 1 };
    const all = Array.from({ length: 200 }, (_, i) => ownOf(1_765_000_000_000 + i * 60_013, p).shape);
    const shares = all.map((s) => s.spiky / 0.8);
    expect(Math.min(...shares)).toBeGreaterThanOrEqual(0);
    expect(Math.min(...shares)).toBeLessThan(0.1);
    expect(Math.max(...shares)).toBeLessThanOrEqual(1);
    expect(Math.max(...shares)).toBeGreaterThan(0.9);
    for (const s of all) expect(s.crests / 0.5).toBeCloseTo(s.spiky / 0.8);
    expect(ownOf(7, p).shape.spiky).toBe(ownOf(7, p).shape.spiky);
    expect(ownOf(7, { ...p, spikyVaries: 0 }).shape.spiky).toBe(0.8);
  });

  it('has its own look each time, the same for everyone who sees it', () => {
    const looks = Array.from({ length: 60 }, (_, i) => ownOf(1_796_651_000_000 + i * 7919));
    expect(ownOf(1_796_651_000_000)).toEqual(looks[0]);
    for (const key of ['side', 'long', 'seed', 'patch'] as const) expect(new Set(looks.map((l) => l[key])).size, key).toBeGreaterThan(50);
    for (const key of ['length', 'head', 'neck', 'lumpSize', 'blue'] as const) expect(new Set(looks.map((l) => l.shape[key])).size, key).toBe(looks.length);
    expect(looks.some((l) => l.lean.x > 0.1) && looks.some((l) => l.lean.x < -0.1)).toBe(true);
    for (const l of looks) expect(l.lean.y).toBeGreaterThan(-0.2);
    // Even two a moment apart.
    expect(ownOf(1000).seed).not.toBe(ownOf(1001).seed);
    expect(ownOf(-Infinity).seed).toBeGreaterThanOrEqual(0);
  });

  it('is tuned phase by phase, a few sliders each (the owner: too many at once were confusing), the defaults inside their ranges', () => {
    const phases: Phase[] = [...PHASES.opening, ...PHASES.closing];
    const all = phases.flatMap((phase) => [...VORTEX_SLIDERS[phase].looks, ...VORTEX_SLIDERS[phase].behaves]);
    // The old flakes and their fabric, only seen with "Deep water" at 0: no sliders any more (the owner's request, 2026-12-09).
    const old = ['whiteLeft', 'whole', 'behind', 'behindFlecks', 'behindDense', 'behindRim', 'behindFleckSize', 'behindBlend', 'fabric', 'stirs', 'behindTwinkle'];
    expect([...all.map((s) => s.key), ...old].sort()).toEqual(Object.keys(VORTEX_DEFAULTS).sort());
    for (const phase of phases) expect(VORTEX_SLIDERS[phase].looks.length + VORTEX_SLIDERS[phase].behaves.length, phase).toBeLessThanOrEqual(12);
    for (const { key, min, max } of all) expect(VORTEX_DEFAULTS[key] >= min && VORTEX_DEFAULTS[key] <= max, key).toBe(true);
  });

  it('is blurred the way it moves: growing as it comes, the other way as it goes, not as it stands, never at rest', () => {
    const by = (ms: number, motion = 1) => smearAt(ms, { ...own.shape, length: 5.2, ...WIDTHS }, motion).reduce((a, b) => a + b);
    expect(by(WHEN.burst + 100)).toBeGreaterThan(0.08);
    // (As it turns back: the owner may have set that close to "all out", it still widens a little then.)
    expect(Math.abs(by(WHEN.back))).toBeLessThan(0.05);
    expect(by(WHEN.flat - 150)).toBeLessThan(-0.05);
    for (const ms of moments(WHEN.calm)) expect(Math.abs(by(ms, 2)), `${ms}`).toBeLessThanOrEqual(0.7);
    expect(by(WHEN.burst + 100, 0)).toBe(0);
    expect(discSmear((WHEN.flare + WHEN.white) / 2, own.shape, 1)[0]).toBeGreaterThan(0.03);
    for (const ms of [0, WHEN.flecks - 10, WHEN.clear, WHEN.calm]) expect([...discSmear(ms, own.shape, 1).slice(0, 2).map((v) => Math.abs(v) < 0.02), ms < WHEN.clear || hazeAt(ms) === 0], `${ms}`).toEqual([true, true, true]);
  });

  it('forms as it is set to, all white by its moment whatever is set; the closing never changes', () => {
    for (const torn of [0, 0.9]) for (const lead of [0, 0.8]) for (const softEdge of [0.01, 0.6]) {
      const form = { ...VORTEX_DEFAULTS, torn, lead, softEdge, rush: 3 };
      const { mask } = discAt('opening', WHEN.white - 0.01, form);
      // (The least there is of it: the hole's middle off the disc's, on the side that comes last, its noise at its lowest.)
      expect(mask[0] - 0.18 * mask[2] - 2 * 0.5 * mask[3], JSON.stringify([torn, lead, softEdge])).toBeGreaterThan(softEdge - 0.02);
      const closingIn = moments(WHEN.white).map((ms) => discAt('opening', ms, form).mask[0]);
      expect([...closingIn].sort((a, b) => a - b)).toEqual(closingIn);
      for (const ms of moments(SHUTS.gone, 100)) expect(discAt('closing', ms, form)).toEqual(discAt('closing', ms));
    }
    expect(sided(0.4, 0.6)).toBeCloseTo(0.4);
    // However agitated the surface is set to be, all white as it starts and at rest once clear.
    for (const agitation of [0, 1.6]) for (const settle of [0.3, 5]) {
      const form = { ...VORTEX_DEFAULTS, agitation, settle, toRim: 1.2, behind: 0, whole: 0.9, fills: 4 };
      expect(discAt('opening', WHEN.white, form).froth).toEqual([1.3, expect.closeTo(1.04, 0), expect.any(Number)]);
      expect(discAt('opening', WHEN.clear, form).froth).toEqual([0, 0, 0]);
    }
    expect([sided(0.4, 0), sided(0.2, 0.9)].map((v) => +v.toFixed(2))).toEqual([1, 0.08]);
  });

  it('fits its layer, however big it comes', () => {
    const view = { width: 4000, height: 4000 };
    for (const footing of ['ramp', 'buried', 'sgc'] as const) {
      const eye = eyeOf({ cx: 2000, top: 1600, size: 650 }, footing);
      const layer = vortexBox(eye, centreOf(footing), view, VORTEX_DEFAULTS);
      for (let i = 0; i < 40; i++) {
        const { lean, shape: p } = ownOf(i * 104729);
        const z = p.length - 2;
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
    expect(triangles.reduce((a, b) => Math.max(a, b), 0)).toBe(corners.length / 2 - 1);
  });

  /** An opening's puffs at a moment, as they are drawn. */
  const drawn = (each: ReturnType<typeof ownOf>, ms: number) => {
    const into = new Float32Array(PUFFS * PUFF_FLOATS);
    const n = placePuffs(puffsOf(each), each, ms, reachAt(ms, each.shape), into);
    return Array.from({ length: n }, (_, i) => {
      const [x, y, z, radius, turn, phi, seed, fresh] = into.subarray(i * PUFF_FLOATS) as unknown as [number, number, number, number, number, number, number, number];
      return { x, y, z, radius, turn, phi, seed, fresh };
    });
  };

  it('goes forward as a flux: bubbles keep coming up all over its front, then are carried out to its side, never round it', () => {
    for (let i = 0; i < 12; i++) {
      const each = ownOf(i * 104729);
      for (const ms of moments(WHEN.back, 50).filter((t) => t > WHEN.burst + 50)) {
        const puffs = drawn(each, ms);
        expect(puffs.length, `${ms}`).toBeGreaterThan(25);
        // Some just coming out, some on their way out of sight.
        expect(puffs.some((q) => q.fresh > 0.85) && puffs.some((q) => q.fresh < 0.3), `${ms}`).toBe(true);
      }
      const [was, is] = [drawn(each, WHEN.burst + 300), drawn(each, WHEN.burst + 400)];
      const same = was.flatMap((a) => is.filter((b) => b.seed === a.seed).map((b) => [a, b] as const));
      expect(same.length).toBeGreaterThan(25);
      for (const [a, b] of same) expect(b.phi >= a.phi && b.turn === a.turn && b.fresh < a.fresh).toBe(true);
      // (A tenth of a second later, a good part of them are new.)
      expect(is.filter((b) => !was.some((a) => a.seed === b.seed)).length).toBeGreaterThan(3);
    }
    expect(drawn(own, WHEN.burst).length).toBe(0);
  });

  it('keeps its bubbles in its layer', () => {
    const view = { width: 4000, height: 4000 };
    const eye = eyeOf({ cx: 2000, top: 1600, size: 650 }, 'sgc');
    for (const tuned of [VORTEX_DEFAULTS, { ...VORTEX_DEFAULTS, size: 1.4, billows: 1 }]) {
      const layer = vortexBox(eye, centreOf('sgc'), view, tuned);
      for (let i = 0; i < 40; i++)
        for (const ms of [WHEN.burst + 300, WHEN.full + 50, WHEN.full + 300, WHEN.back])
          for (const q of drawn(ownOf(i * 104729, tuned), ms)) {
            const k = eye.focal / (eye.distance - q.z);
            const [x, y, r] = [eye.cx + q.x * k, eye.horizon + (eye.eye - centreOf('sgc') - q.y) * k, 1.12 * q.radius * k];
            expect(x - r > layer.x && x + r < layer.x + layer.w && y - r > layer.y, `${i} at ${ms}`).toBe(true);
          }
    }
  });
});

describe('whom it catches', () => {
  const ms = WHEN.back;
  const floor = { ramp: 1.02, buried: 0, sgc: 1.4 } as const;

  it('whoever stands before the gate, near enough, on any footing; not aside, nor behind it, nor where they begin', () => {
    for (const footing of ['ramp', 'buried', 'sgc'] as const) {
      const c = centreOf(footing);
      const y = floor[footing];
      // (Before it, and in the ring itself.)
      for (const [x, z] of [[0, 1], [0.9, 2], [0, -0.3]] as const) expect(caught({ x, y, z }, c, ms, own), footing).toBe(true);
      for (const [x, z] of [[0, -1.5], [3.2, 2], [0, 6.5]] as const) expect(caught({ x, y, z }, c, ms, own), footing).toBe(false);
    }
    // With the owner's own size: where the characters begin (features/CharacterLayer.tsx START, SGC_START), however it leans.
    for (let i = 0; i < 300; i++) {
      const each = ownOf(i * 104729);
      const there = [['ramp', -2.6, 4.4], ['buried', -2.6, 4.4], ['sgc', -2.75, 6]] as const;
      expect(moments(WHEN.flat, 50).some((t) => there.some(([footing, x, z]) => caught({ x, y: 0, z }, centreOf(footing), t, each)))).toBe(false);
    }
  });

  it('only while it is out there; under the sea it comes less far, and its bubbles rise after', () => {
    const him = { x: 0, y: 0, z: 3 };
    const c = centreOf('buried');
    expect(moments(WHEN.burst).some((t) => caught(him, c, t, own))).toBe(false);
    expect([WHEN.full, WHEN.flat].map((t) => caught(him, c, t, own))).toEqual([true, false]);
    expect([false, true].map((sea) => caught({ ...him, z: 3.9 }, c, ms, inSea(own, sea)))).toEqual([true, false]);
    expect(lastOf(false)).toBe(WHEN.flat);
    expect(lastOf(true)).toBeGreaterThan(WHEN.flat + 2000);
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
    expect(clearOf(clear, gate('open', 5000 + OPEN_AT, shut))).toBe(clear);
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

describe('the order its puffs are drawn in', () => {
  it('is the nearest to the eye first, each kept whole, what is past the count left alone', () => {
    const puff = (z: number, seed: number) => [0, 0, z, 0.5, 0, 0, seed, 1];
    const places = Float32Array.from([...puff(1, 1), ...puff(5, 2), ...puff(3, 3), ...puff(9, 4)]);
    nearestFirst(places, 3, [0, 0, 12]);
    expect([...places]).toEqual([...puff(5, 2), ...puff(3, 3), ...puff(1, 1), ...puff(9, 4)]);
    nearestFirst(places, 3, [0, 0, -12]);
    expect([...places]).toEqual([...puff(1, 1), ...puff(3, 3), ...puff(5, 2), ...puff(9, 4)]);
  });
});
