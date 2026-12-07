// Our own gate (docs/GATE_PLAN.md): its signs, its shape, how it fits what stands round today's, its light.
import { GLYPHS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { CharacterSun } from '../src/lib/character/light.ts';
import { HORIZON } from '../src/lib/eventHorizon.ts';
import { CHEVRON_CENTERS, GATE_CENTER } from '../src/lib/gateLight.ts';
import { gateMeshes, modelBox, slidOf, swungOf } from '../src/lib/gate3d/glGate3d.ts';
import { ARM, BAND, BLADES, COUNT, CUT, DEG, RADIUS, RISE, RUNS, SCREWS, SHOULDER, SHUTTING, STEP, SYMBOLS, WEDGE, ZIGZAG, frameAt, swingFor } from '../src/lib/gate3d/layout.ts';
import { CHEVRON_SECTORS, Lamps, gateLook, litSectors } from '../src/lib/gate3d/look.ts';
import { CORNER, LINE, MOVES, PART, bladeEdges, SIGN, cutAngle, type Mesh } from '../src/lib/gate3d/mesh.ts';
import { LETTERS, SIGNS, piecesOf, signBox } from '../src/lib/gate3d/signs.ts';
import { IRIS, LOCK } from '../src/lib/gateMotion.ts';
import { RING_METRES, VIEW } from '../src/lib/mount.ts';

/** Metres a unit of today's drawing. */
const UNIT = RING_METRES / 756;

describe("the gate's signs", () => {
  it('are there for every glyph, on the ring in their slots', () => {
    for (const g of GLYPHS) expect(piecesOf(g.letter).length, g.label).toBeGreaterThan(0);
    expect(Object.keys(SIGNS)).toHaveLength(GLYPHS.length);
    expect(LETTERS).toHaveLength(SYMBOLS);
    for (const g of GLYPHS.filter((x) => x.label !== 'Abydos')) expect(LETTERS[g.ringSlot], g.label).toBe(g.letter);
  });

  it('keep within their panels: clear of the ridges, the lip and the rim', () => {
    for (const letter of LETTERS) {
      const box = signBox(letter);
      const k = Math.min(SIGN.most, SIGN.wide / box.w, SIGN.tall / box.h);
      const more = 2 * SIGN.edge * k;
      expect(box.h * k + more, letter).toBeLessThan(2 * Math.min(BAND.lip - SIGN.at, SIGN.at - BAND.rim));
      expect(box.w * k + more, letter).toBeLessThan((2 * Math.PI * BAND.rim) / SYMBOLS - 0.016);
    }
  });

  it('grow evenly for their edge, none turned inside out', () => {
    for (const letter of LETTERS) {
      const [thin, broad] = [piecesOf(letter, -SIGN.fine), piecesOf(letter, SIGN.edge)];
      thin.forEach((p, i) => {
        expect(broad[i]!.left).toHaveLength(p.left.length);
        for (const q of [...p.left, ...p.right, ...broad[i]!.left, ...broad[i]!.right]) expect(q.every(Number.isFinite), letter).toBe(true);
      });
    }
  });
});

describe("the gate's shape", () => {
  const { sector, ring } = gateMeshes();
  const corners = (m: Mesh) => Array.from({ length: m.corners.length / CORNER }, (_, i) => [...m.corners.subarray(i * CORNER, (i + 1) * CORNER)]);

  it('is whole: every triangle of its own corners, each with a way out', () => {
    for (const m of [sector, ring]) {
      const all = corners(m);
      expect(all.length).toBeLessThan(65_536);
      expect(m.triangles.length % 3).toBe(0);
      expect(Math.max(...m.triangles)).toBeLessThan(all.length);
      for (const c of all) {
        expect(c.every(Number.isFinite)).toBe(true);
        expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 3);
      }
      expect(m.lines.length).toBe(m.count * LINE);
      expect(m.lines.every(Number.isFinite)).toBe(true);
    }
  });

  it('leaves the opening clear, and stays within its layer', () => {
    for (const m of [sector, ring])
      for (const [x, y] of corners(m)) {
        const r = Math.hypot(x!, y!);
        expect(r).toBeGreaterThan(BAND.opening - 0.0005);
        expect(r).toBeLessThan(1.04);
      }
    for (const footing of ['ramp', 'buried', 'sgc', 'floor'] as const) {
      const box = modelBox(650, footing);
      expect(box.x).toBeLessThan(0.02 * 650);
      expect(box.x + box.w / 2).toBeCloseTo(325, 0);
    }
  });

  it("fits what stands round today's: as big from in front, the event horizon's edge behind its rim", () => {
    const seen = (RADIUS * VIEW.distance) / (VIEW.distance - RISE.edge * RADIUS);
    expect(Math.abs(seen / (377.86 * UNIT) - 1)).toBeLessThan(0.01);
    expect(HORIZON.r * UNIT).toBeGreaterThan(BAND.opening * RADIUS);
    expect(HORIZON.r * UNIT).toBeLessThan(BAND.rim * RADIUS);
  });

  it("has the pictures' proportions: shoulders outside the frame's edge, the wedge past them, the arms over the signs but not to the rim", () => {
    expect(Math.hypot(...SHOULDER.top)).toBeGreaterThan(BAND.outer + 0.015);
    // (Its tip stands out past the frame's edge, its near end lies over it.)
    expect(Math.hypot(...SHOULDER.tip)).toBeGreaterThan(BAND.outer + 0.005);
    expect(Math.hypot(...SHOULDER.low)).toBeLessThan(BAND.outer - 0.005);
    expect(WEDGE.top).toBeGreaterThan(SHOULDER.top[1]);
    // (Its rails are broad: a fifth of the wedge each, at its fold.)
    expect((WEDGE.outer[1][0] - WEDGE.lamp[1][0]) / WEDGE.outer[1][0]).toBeGreaterThan(0.2);
    // (What stands highest: the wedge, the shoulders, the V, the frame, its lip, the rim, the ring.)
    const heights = [RISE.wedge, RISE.fin, RISE.arm, RISE.edge, RISE.frame, RISE.lip, RISE.rim, RISE.ring];
    expect(heights).toEqual([...heights].sort((a, b) => b - a));
    expect(ARM.outer[1][1]).toBeLessThan(BAND.lip);
    expect(ARM.outer[1][1]).toBeGreaterThan(BAND.rim);
    // (The frame is cut clear of the arm, all the way.)
    for (const r of [BAND.lip + 0.001, 0.94, 0.98]) expect(r * Math.sin(cutAngle(r))).toBeGreaterThan(ARM.outer[1][0] + (r - ARM.outer[1][1]) * 0.553 + 0.015);
  });

  it("has the prop's patterns, whole all the way round", () => {
    // The slots' runs and their screws fill the rim.
    expect(RUNS.reduce((n, [slots, gaps]) => n + slots + gaps, 0)).toBe(COUNT.slots);
    // Its zigzag goes round once and meets the next ninth's, its triangles over its flats.
    const { corners: zig, round, triangles } = ZIGZAG;
    expect([zig[0]![0], zig.at(-1)![0]]).toEqual([0, round]);
    expect(zig[0]![1]).toBe(zig.at(-1)![1]);
    zig.slice(1).forEach(([t], i) => expect(t).toBeGreaterThan(zig[i]![0]));
    for (const t of triangles) {
      const i = zig.findIndex(([to]) => to > t);
      expect([zig[i - 1]![1], zig[i]![1]], `${t}`).toEqual([0, 0]);
    }
    // Between two chevrons, thirteen whole scales and twenty-five whole arches; the screws clear of the cut.
    const whole = (step: number, r: number) => 2 * Math.floor((20 - cutAngle(r) / DEG) / step - 0.5) + 1;
    expect(whole(STEP.scales, BAND.scales[1])).toBe(13);
    expect(whole(STEP.arches, BAND.leaves[1])).toBe(25);
    for (const a of [...SCREWS.after, ...SCREWS.before]) expect(a * DEG).toBeGreaterThan(cutAngle(SCREWS.at) + 0.01);
    expect(CUT[0][0]).toBeGreaterThan(CUT[1][0]);
  });

  it('falls away from its edge to its lip, and its lines lie on it', () => {
    for (let r: number = BAND.lip; r < BAND.outer; r += 0.001) expect(frameAt(r + 0.001)).toBeGreaterThan(frameAt(r));
    for (const m of [sector, ring])
      for (let i = 0; i < m.lines.length; i += LINE)
        for (const [x, y, z] of [[m.lines[i]!, m.lines[i + 1]!, m.lines[i + 4]!], [m.lines[i + 2]!, m.lines[i + 3]!, m.lines[i + 8]!]] as const) {
          const r = Math.hypot(x, y);
          expect(r).toBeGreaterThan(BAND.opening - 0.001);
          expect(r).toBeLessThan(WEDGE.top + 0.003);
          expect(z).toBeGreaterThanOrEqual(RISE.ring - 1e-6);
          expect(z).toBeLessThan(RISE.wedge + 0.001);
          // (Past the gate's edge only the wedge's and the shoulders', which lean back there.)
          if (r > BAND.outer + 0.012) expect(z).toBeLessThan(RISE.fin);
        }
  });

  it("has a lamp and slats in each chevron, and nothing behind the ring: no inner side between the rim and the water (the owner's rule)", () => {
    const parts = corners(sector).map((c) => c[9]! % 10);
    for (const part of [PART.lamp, PART.slat]) expect(parts).toContain(part);
    for (const m of [sector, ring])
      for (const c of corners(m)) {
        expect(c[2]).toBeGreaterThanOrEqual(RISE.ring - 1e-6);
        if (Math.hypot(c[0]!, c[1]!) < BAND.opening + 0.005) expect(c[2]).toBeCloseTo(RISE.rim, 6);
      }
  });
});

describe('the gate moving', () => {
  const { sector, blade } = gateMeshes();
  const parts = Array.from({ length: sector.corners.length / CORNER }, (_, i) => sector.corners[i * CORNER + 9]!);

  it('slides the top chevron as today: its V in over the symbol, short of the rim, its wedge out a little', () => {
    expect(slidOf({ lockTop: 0, lockBottom: 0 }).every((v) => v === 0 || Object.is(v, -0))).toBe(true);
    const [arms, wedge] = slidOf({ lockTop: LOCK.top, lockBottom: LOCK.bottom });
    expect(arms * RADIUS).toBeCloseTo(-LOCK.bottom * UNIT, 6);
    expect(ARM.outer[1][1] + arms).toBeGreaterThan(BAND.rim);
    expect(wedge).toBeGreaterThan(0);
    expect(WEDGE.top + wedge).toBeLessThan(1.04);
    for (const moves of Object.values(MOVES)) expect(parts.some((p) => Math.floor(p / 10) === moves)).toBe(true);
    // (Its lamps go with what they are in.)
    for (const p of parts) {
      if (p % 10 === PART.slat) expect(Math.floor(p / 10)).toBe(MOVES.arms);
      if (p % 10 === PART.lamp) expect(Math.floor(p / 10)).toBe(MOVES.wedge);
    }
  });

  // Whether a blade covers a place, swung in so far.
  const covered = (x: number, y: number, swing: number) =>
    Array.from({ length: BLADES.count }, (_, i) => {
      const a = (i * 2 * Math.PI) / BLADES.count;
      const [u, v] = [x * Math.cos(a) - y * Math.sin(a), y * Math.cos(a) + x * Math.sin(a) - BLADES.pivot];
      const [p, q] = [u * Math.cos(swing) + v * Math.sin(swing), v * Math.cos(swing) - u * Math.sin(swing) + BLADES.pivot];
      const r = Math.hypot(p, q);
      const along = (-Math.atan2(p, q) / DEG + 360) % 360;
      if (along > BLADES.sweep) return false;
      const [near, far] = bladeEdges(along);
      return r > near && r < far;
    }).some(Boolean);

  it('shuts the iris without a gap, and hides it behind the ring when open', () => {
    expect(Math.abs(swungOf(0))).toBe(0);
    const shut = swungOf(IRIS.closed);
    for (let r = 0.0125; r <= BAND.opening; r += 0.0125)
      for (let a = 0; a < 2 * Math.PI; a += 0.01) expect(covered(r * Math.sin(a), r * Math.cos(a), shut), `${r.toFixed(3)} at ${(a / DEG).toFixed(1)}`).toBe(true);
    expect(BLADES.inner).toBeGreaterThan(BAND.opening + 0.005);
    expect(BLADES.outer).toBeLessThan(BAND.outer);
  });

  it('leaves a round hole on the way, as wide as in the clip of the show: a rush, a slow stretch, then shut', () => {
    for (const hole of [0.8, 0.45, 0.2, 0.05]) {
      const swing = swingFor(hole);
      for (let a = 0; a < 2 * Math.PI; a += 0.02) {
        const at = (r: number) => covered(r * Math.sin(a), r * Math.cos(a), swing);
        expect(at(hole * BAND.opening - 0.008), `${hole}`).toBe(false);
        // (Until it is nearly shut, its edge is the points', hooked: a little ragged.)
        expect(at(hole * BAND.opening + (hole > 0.3 ? 0.02 : 0.012)), `${hole}`).toBe(true);
      }
    }
    SHUTTING.slice(1).forEach(([t, open], i) => {
      expect(t).toBeGreaterThan(SHUTTING[i]![0]);
      expect(open).toBeLessThan(SHUTTING[i]![1]);
    });
    // (By the server's three seconds: at their half, a quarter open.)
    expect(swungOf(IRIS.closed * IRIS.ease(0.5))).toBeCloseTo(swingFor(0.262), 2);
    for (let k = 1; k <= 100; k++) expect(swungOf((IRIS.closed * k) / 100)).toBeGreaterThan(swungOf((IRIS.closed * (k - 1)) / 100));
  });

  it("keeps the iris between the event horizon and the ring's front", () => {
    for (let i = 0; i < blade.corners.length; i += CORNER) {
      expect(blade.corners[i + 2]!).toBeGreaterThan(0.005);
      expect(blade.corners[i + 2]!).toBeLessThan(RISE.ring - 0.005);
    }
  });

  it('brings a lamp up quickly and lets it go slowly, the first time at once', () => {
    const lamps = new Lamps();
    const on = litSectors(1, false);
    expect(lamps.step(on, 1000)[1]).toBe(1);
    const both = litSectors(2, false);
    expect(lamps.step(both, 1050)[2]).toBeGreaterThan(0.3);
    expect(lamps.step(both, 1200)[2]).toBe(1);
    const off = litSectors(0, false);
    expect(lamps.step(off, 1300)[1]).toBeGreaterThan(0.5);
    expect(lamps.step(off, 1700).every((v) => v === 0)).toBe(true);
  });
});

describe("the gate's light", () => {
  it("lights its chevrons in the order they lock, where today's are", () => {
    CHEVRON_SECTORS.forEach((s, i) => {
      const [x, y] = CHEVRON_CENTERS[i]!;
      const angle = (Math.atan2(x - GATE_CENTER[0], GATE_CENTER[1] - y) * 180) / Math.PI;
      expect(Math.abs(((angle - s * 40 + 540) % 360) - 180), `chevron ${i + 1}`).toBeLessThan(2);
    });
    expect(litSectors(0, false).some(Boolean)).toBe(false);
    expect(litSectors(3, false)).toEqual([false, true, true, true, false, false, false, false, false]);
    expect(litSectors(6, true).filter(Boolean)).toHaveLength(7);
    expect(litSectors(8, true).every(Boolean)).toBe(true);
  });

  const noon = { r: 255, g: 255, b: 255 };
  const sun = (ahead: number, up = 0.6, shows = 1): CharacterSun => ({ across: 0.5, up, ahead, shows, size: 1 });

  it('comes from in front of it, from the side the sun is on', () => {
    for (const s of [null, sun(-0.6), sun(0.6), sun(0.9, 0.05), sun(-0.6, -0.5)]) {
      const { from } = gateLook(noon, null, s);
      expect(Math.hypot(...from)).toBeCloseTo(1, 6);
      expect(from[2]).toBeGreaterThan(0.2);
      expect(from[1]).toBeGreaterThan(0);
    }
    expect(gateLook(noon, null, sun(-0.6)).from[0]).toBeGreaterThan(0.3);
  });

  it("is as today's stone's, a little less with the sun behind it; its shadows sharpest in the sun", () => {
    expect(gateLook(noon, null, sun(-0.6)).light).toEqual([1, 1, 1]);
    expect(gateLook(noon, null, sun(0.8)).light[0]).toBeLessThan(0.9);
    expect(gateLook({ r: 10, g: 10, b: 20 }, null, null).light[0]).toBeLessThan(0.2);
    expect(gateLook(noon, null, sun(-0.6)).shadow).toBeGreaterThan(gateLook(noon, null, sun(-0.6, 0.6, 0)).shadow);
    expect(gateLook(noon, { color: { r: 255, g: 0, b: 0 }, amount: 0.4 }, null).veil).toEqual([1, 0, 0, 0.4]);
  });
});
