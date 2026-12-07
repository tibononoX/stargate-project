// Our own gate (docs/GATE_PLAN.md): its signs, its shape, how it fits what stands round today's, its light.
import { GLYPHS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { CharacterSun } from '../src/lib/character/light.ts';
import { HORIZON } from '../src/lib/eventHorizon.ts';
import { CHEVRON_CENTERS, GATE_CENTER } from '../src/lib/gateLight.ts';
import { gateMeshes, modelBox } from '../src/lib/gate3d/glGate3d.ts';
import { ARM, BAND, RADIUS, RISE, SHOULDER, SYMBOLS, WEDGE } from '../src/lib/gate3d/layout.ts';
import { CHEVRON_SECTORS, gateLook, litSectors } from '../src/lib/gate3d/look.ts';
import { CORNER, LINE, PART, SIGN, cutAngle, type Mesh } from '../src/lib/gate3d/mesh.ts';
import { LETTERS, SIGNS, piecesOf, signBox } from '../src/lib/gate3d/signs.ts';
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
      const [thin, broad] = [piecesOf(letter), piecesOf(letter, SIGN.edge)];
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
    expect(Math.hypot(...SHOULDER.tip)).toBeCloseTo(BAND.outer, 2);
    expect(WEDGE.top).toBeGreaterThan(SHOULDER.top[1]);
    expect(ARM.outer[1][1]).toBeLessThan(BAND.lip);
    expect(ARM.outer[1][1]).toBeGreaterThan(BAND.rim);
    // (The frame is cut clear of the arm, all the way.)
    for (const r of [BAND.lip + 0.001, 0.94, 0.98]) expect(r * Math.sin(cutAngle(r))).toBeGreaterThan(ARM.outer[1][0] + (r - ARM.outer[1][1]) * 0.53);
  });

  it('has a lamp and slats in each chevron, and the back of its opening apart (hidden once the gate is open)', () => {
    const parts = corners(sector).map((c) => c[9]);
    for (const part of [PART.lamp, PART.slat]) expect(parts).toContain(part);
    const behind = corners(sector).filter((c) => c[9] === PART.wall && c[10] === 1);
    expect(behind.length).toBeGreaterThan(0);
    for (const c of behind) expect(c[2]).toBeLessThanOrEqual(0);
    for (const c of corners(sector).filter((c) => !(c[9] === PART.wall && c[10] === 1))) expect(c[2]).toBeGreaterThanOrEqual(0);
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
