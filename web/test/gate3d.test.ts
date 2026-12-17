// Our own gate (docs/GATE_PLAN.md): its signs, its shape, how it fits what stands round today's, its light.
import { GLYPHS, OWN_ORIGIN, ringOf, seededAddress } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { CharacterSun } from '../src/lib/character/light.ts';
import { HORIZON } from '../src/lib/eventHorizon.ts';
import { CHEVRON_CENTERS, GATE_CENTER } from '../src/lib/gateLight.ts';
import { FRAME_CUTS, PLATES, RING_CUTS, RING_PANELS } from '../src/lib/gate3d/carving.ts';
import { gateMeshes, lightOn, modelBox, slidOf, swungOf } from '../src/lib/gate3d/glGate3d.ts';
import { ARM, BAND, BLADES, COLLAR, COUNT, CUT, DEG, RADIUS, RAISED, RISE, RUNS, SCREWS, SHOULDER, SHUTTING, STEP, SYMBOLS, WEDGE, ZIGZAG, frameAt, mazeAt, rimAt, ringAt, slopeAt, swingFor } from '../src/lib/gate3d/layout.ts';
import { CHEVRON_SECTORS, Lamps, filledAt, gateLook, litSectors, skyLookOf } from '../src/lib/gate3d/look.ts';
import { CORNER, LINE, MOVES, PART, bladeEdges, SIGN, cutAngle, type Mesh } from '../src/lib/gate3d/mesh.ts';
import { SLAB, hides } from '../src/lib/gate3d/shade.ts';
import { SIGNS, SIZE, grown, originSign, ringSigns, signBox, signOf } from '../src/lib/gate3d/signs.ts';
import { IRIS, LOCK } from '../src/lib/gateMotion.ts';
import { centreOf } from '../src/lib/gateShine.ts';
import { GROUND_LINE, RING_METRES, VIEW, cutOf } from '../src/lib/mount.ts';
import { RAMP } from '../src/lib/sgcRamp.ts';
import { SHUTS, WHEN, type Passage } from '../src/lib/vortex.ts';
import { openEnds, turnedMesh, type View } from './openEnds.ts';

/** Metres a unit of today's drawing. */
const UNIT = RING_METRES / 756;

/** An edge's area, by the way it turns; whether it crosses itself. */
type P = readonly [number, number];
const turn = (r: readonly P[]) => r.reduce((sum, [x, y], i) => sum + x * r[(i + 1) % r.length]![1] - y * r[(i + 1) % r.length]![0], 0);
const side = (a: P, b: P, c: P) => Math.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
const crossed = (r: readonly P[]) =>
  r.some((a, i) => {
    const b = r[(i + 1) % r.length]!;
    return r.some((c, j) => {
      if (j < i + 2 || (i === 0 && j === r.length - 1)) return false;
      const d = r[(j + 1) % r.length]!;
      return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
    });
  });
/** The frame's end beside a chevron, at a height. */
const cutX = (y: number) => CUT[1][0] + ((CUT[0][0] - CUT[1][0]) * (y - CUT[1][1])) / (CUT[0][1] - CUT[1][1]);

describe("the gate's signs", () => {
  const laid = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklm'.split('').map((letter) => ({ letter, pieces: signOf(letter), box: signBox(letter) }));

  it('are there for every glyph, on the ring in their slots', () => {
    const drawn = GLYPHS.filter((g) => g.id !== OWN_ORIGIN);
    for (const g of drawn) expect(signOf(g.letter).length, g.label).toBeGreaterThan(0);
    expect(Object.keys(SIGNS)).toHaveLength(drawn.length);
    const gate = seededAddress(4242);
    for (const at of [{ address: 'bZEjKc', poo: 1 }, { address: 'IBWOkT', poo: 7 }, gate]) {
      const ring = ringSigns(at);
      expect(ring).toHaveLength(SYMBOLS);
      ringOf(at).forEach((id, slot) => expect(ring[slot], `${at.address} ${slot}`).toEqual(id === OWN_ORIGIN ? originSign(at.address) : signOf(GLYPHS[id - 1]!.letter)));
    }
  });

  it("are as big as one another (the owner's request), within their panels: clear of the ridges, the lip and the rim", () => {
    for (const { letter, box } of laid) {
      const small = SIGNS[letter]!.small ?? 1;
      const size = Math.hypot(box.w, box.h) / small;
      expect(size, letter).toBeLessThan(SIZE.across + 0.5);
      // (One that lies across the ring is held to its height.)
      expect(size > SIZE.across - 0.5 || box.h > SIZE.tall - 0.5, `${letter} ${size.toFixed(1)}`).toBe(true);
      const more = 2 * SIGN.edge * SIGN.unit;
      expect(box.h * SIGN.unit + more, letter).toBeLessThan(2 * Math.min(BAND.lip - SIGN.at, SIGN.at - BAND.rim) - 0.006);
      expect(box.w * SIGN.unit + more, letter).toBeLessThan((2 * Math.PI * BAND.rim) / SYMBOLS - 0.016);
    }
  });

  it('are cut clean: no edge crosses itself or turns inside out, narrower or with its dark edge', () => {
    for (const { letter, pieces } of laid)
      for (const e of pieces.flat())
        for (const by of [-SIGN.fine, 0, SIGN.bevel, SIGN.edge]) {
          const { at } = grown(e, by);
          expect(at).toHaveLength(e.at.length);
          expect(at.flat().every(Number.isFinite), letter).toBe(true);
          expect(Math.sign(turn(at)), letter).toBe(Math.sign(turn(e.at)));
          expect(crossed(at), `${letter}, ${by}`).toBe(false);
        }
  });

  it("a gate's own is cut as clean, and within its panel", () => {
    for (let i = 0; i < 400; i++) {
      const { address } = seededAddress(i * 7919 + 3);
      const pieces = originSign(address);
      const at = pieces.flat().flatMap((e) => e.at);
      const [w, h] = [0, 1].map((k) => Math.max(...at.map((p) => p[k]!)) - Math.min(...at.map((p) => p[k]!))) as [number, number];
      expect(Math.hypot(w, h), address).toBeLessThan(SIZE.across + 0.5);
      expect(h, address).toBeLessThan(SIZE.tall + 0.5);
      for (const e of pieces.flat())
        for (const by of [-SIGN.fine, 0, SIGN.bevel, SIGN.edge]) {
          const cut = grown(e, by);
          expect(Math.sign(turn(cut.at)), `${address}, ${by}`).toBe(Math.sign(turn(e.at)));
          expect(crossed(cut.at), `${address}, ${by}`).toBe(false);
        }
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

  it("stands a little higher than today's (the owner's request): its opening as wide at its foot as Earth's deck; today's where it was", () => {
    const over = centreOf('sgc', RAISED) - centreOf('sgc');
    expect(over).toBeCloseTo(0.195, 3);
    const foot = Math.sqrt((BAND.opening * RADIUS) ** 2 - (centreOf('sgc', RAISED) - RAMP.top) ** 2);
    expect(Math.abs(foot - RAMP.half)).toBeLessThan(0.05);
    const gate = { cx: 400, top: 0, size: 800 };
    expect(cutOf(gate)).toBeCloseTo(GROUND_LINE * 800, 9);
    expect(cutOf({ ...gate, raised: RAISED }) - cutOf(gate)).toBeCloseTo(22, 9);
  });

  it("has the pictures' proportions: shoulders outside the frame's edge, the wedge past them, the arms over the signs but not to the rim", () => {
    const out = ([x, y]: readonly [number, number, number]) => Math.hypot(x, y);
    expect(out(SHOULDER.top)).toBeGreaterThan(BAND.outer + 0.015);
    // (Its tip stands out past the frame's edge, its near end lies over it.)
    expect(out(SHOULDER.tip)).toBeGreaterThan(BAND.outer + 0.005);
    expect(out(SHOULDER.low)).toBeLessThan(BAND.outer);
    expect(WEDGE.outer[0][1]).toBeGreaterThan(SHOULDER.top[1]);
    // (Its rails are broad: a fifth of the wedge each, at its fold.)
    expect((WEDGE.outer[1][0] - WEDGE.lamp[1][0]) / WEDGE.outer[1][0]).toBeGreaterThan(0.2);
    // (A shallow cone, five times as thick at its edge as at the opening; what stands highest: the wedge, its edge, the maze, its lip, the rim, the ring.)
    expect(RISE.edge / rimAt(BAND.opening)).toBeGreaterThan(4.5);
    const heights = [RISE.wedge, RISE.edge, mazeAt(1), RISE.lip, rimAt(BAND.tiles[0]), ringAt(BAND.rim), rimAt(BAND.opening)];
    expect(heights).toEqual([...heights].sort((a, b) => b - a));
    // (The scales lean about a third of a right angle.)
    const lean = Math.atan2(slopeAt(BAND.scales[1]) - slopeAt(BAND.scales[0]), BAND.scales[1] - BAND.scales[0]) / DEG;
    expect(Math.abs(lean - 34)).toBeLessThan(3);
    expect(ARM.outer[1][1]).toBeLessThan(BAND.lip);
    expect(ARM.outer[1][1]).toBeGreaterThan(BAND.rim);
    // (The frame is cut clear of the arm, all the way.)
    for (const r of [BAND.lip + 0.001, 0.94, 0.98]) expect(r * Math.sin(cutAngle(r))).toBeGreaterThan(ARM.outer[1][0] + (r - ARM.outer[1][1]) * 0.553 + 0.015);
  });

  it("has its symbols hardly sunk in the frame (the owner's remark): 2 to 3 cm under its lip, the rim and the V clear over them", () => {
    const under = (high: number, r: number) => (high - ringAt(r)) * RADIUS;
    expect(under(RISE.lip, BAND.lip)).toBeGreaterThan(0.02);
    expect(under(RISE.lip, BAND.lip)).toBeLessThan(0.03);
    expect(under(rimAt(BAND.tiles[0]), BAND.rim)).toBeGreaterThan(0.025);
    expect(under(rimAt(BAND.tiles[0]), BAND.rim)).toBeLessThan(0.04);
    const [, y, z] = ARM.outer[1];
    expect(z - 0.003).toBeGreaterThan(ringAt(y) + RISE.symbol);
    // (The maze lies under the frame's face and the V, not far.)
    for (const r of [0.93, 0.96, 0.98]) expect(Math.abs(frameAt(r) - mazeAt(r) - 0.0085)).toBeLessThan(0.004);
  });

  it("is carved as the replica is: the ring's cuts never straight across it, the maze of plates cut clean", () => {
    expect(SYMBOLS % RING_PANELS).toBe(0);
    for (const [u0, u1] of RING_CUTS) {
      // (How far it leans from straight across, as it crosses the ring.)
      const across = Math.abs(u1 - u0) * ((2 * Math.PI) / SYMBOLS) * 0.869;
      expect(Math.atan2(across, BAND.lip - BAND.rim) / DEG).toBeGreaterThan(20);
    }
    for (const list of [PLATES.left, PLATES.right])
      for (const [level, ...xy] of list as readonly (readonly number[])[]) {
        expect([1, 2]).toContain(level);
        const edge = { hole: false, at: Array.from({ length: xy.length / 2 }, (_, i): [number, number] => [xy[2 * i]! / 10000, xy[2 * i + 1]! / 10000]) };
        for (const by of [0, -0.0003, 0.0002]) {
          const { at } = grown(edge, by);
          expect(Math.sign(turn(at))).toBe(Math.sign(turn(edge.at)));
          expect(crossed(at), `${xy}, ${by}`).toBe(false);
        }
        // (Between the V and the frame, or hidden under them.)
        for (const [x, y] of edge.at) {
          expect(Math.abs(x)).toBeLessThan(cutX(y) + 0.003);
          expect(y).toBeGreaterThan(CUT[1][1] - 0.001);
        }
      }
  });

  it("has no line that ends in the middle of the stone (the owner's rule)", () => {
    const front: View = (x, y, z) => [x, y, z];
    const ninths = Array.from({ length: 9 }, (_, i) => turnedMesh(sector, i));
    expect(openEnds(sector, [ring, ...ninths], front, [ring, ...ninths.slice(1)])).toEqual([]);
    expect(openEnds(ring, [ring, ...ninths], front, ninths)).toEqual([]);
    // (It does see one: a cut that stops short of the lip.)
    const short = { ...ring, lines: new Float32Array([0.05, 0.84, 0.03, 0.87, ringAt(0.84), -0.00045, 0.46, 0.1, ringAt(0.87)]), count: 1 };
    expect(openEnds(short, [ring, ...ninths], front).length).toBeGreaterThan(0);
  });

  it("never has many cuts at the same place (the owner's rule): no three within 8 cm on the ring, a screw never cut through", () => {
    const [reach, step] = [0.024, (2 * Math.PI) / SYMBOLS];
    const at = (r: number, u: number): P => [r * Math.sin(u * step), r * Math.cos(u * step)];
    const cuts = [-RING_PANELS, 0, RING_PANELS].flatMap((t) => RING_CUTS.map(([u0, u1]) => [at(BAND.rim, u0 + t), at(BAND.lip, u1 + t)] as const));
    const within = ([px, py]: P, [[x0, y0], [x1, y1]]: readonly [P, P]) => {
      const [dx, dy, long] = [x1 - x0, y1 - y0, Math.hypot(x1 - x0, y1 - y0)];
      const along = ((px - x0) * dx + (py - y0) * dy) / long;
      const half = Math.sqrt(Math.max(0, reach ** 2 - (px - x0) ** 2 - (py - y0) ** 2 + along ** 2));
      return Math.max(0, Math.min(long, along + half) - Math.max(0, along - half));
    };
    for (let u = 0; u < RING_PANELS; u += 0.1) for (const r of [0.83, 0.85, 0.87, 0.89, 0.908]) expect(cuts.reduce((sum, c) => sum + within(at(r, u), c), 0) / (2 * reach), `${u}, ${r}`).toBeLessThan(2.1);
    const screws = [...SCREWS.after, ...SCREWS.before.map((a) => -a)];
    for (const [a0, a1] of FRAME_CUTS.edge) for (const a of screws) expect(Math.abs((a0 + a1) / 2 - a)).toBeGreaterThan(1);
  });

  it("has the maze round its edge between a chevron's rails, as high as its glass, and its wedge leaning as its V does (the owner's requests)", () => {
    expect(COLLAR.floor + 2 * COLLAR.tall).toBeCloseTo(WEDGE.lamp[0][1], 2);
    const lean = ([[, y0, z0], [, y1, z1]]: readonly [readonly [number, number, number], readonly [number, number, number]]) => Math.atan2(z0 - z1, y0 - y1) / DEG;
    expect(Math.abs(lean([WEDGE.outer[1], WEDGE.outer[2]]) - lean(ARM.ridge))).toBeLessThan(2);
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
          expect(r).toBeLessThan(Math.hypot(WEDGE.outer[0][0], WEDGE.outer[0][1]) + 0.001);
          expect(z).toBeGreaterThanOrEqual(RISE.inside - 1e-6);
          expect(z).toBeLessThan(RISE.wedge + 0.001);
        }
  });

  it("has a lamp and slats in each chevron; its opening's inner side is a thin band, the water in its middle, all else in front of it (no dark ring there: the owner's rule)", () => {
    const parts = corners(sector).map((c) => c[7]! % 10);
    for (const part of [PART.lamp, PART.slat]) expect(parts).toContain(part);
    expect(RISE.inside * RADIUS).toBeLessThan(0.05);
    for (const m of [sector, ring])
      for (const c of corners(m)) {
        const inside = c[7] === PART.wall && c[8] === 1;
        if (inside) {
          expect(Math.abs(c[2]!)).toBeLessThanOrEqual(RISE.inside + 1e-6);
          expect(Math.hypot(c[0]!, c[1]!)).toBeLessThan(BAND.opening + 0.002);
        } else expect(c[2]).toBeGreaterThanOrEqual(RISE.inside - 1e-6);
      }
  });

  it("fills with the wormhole as it opens, and empties as it closes: from then on what is behind the water is hidden", () => {
    const at = (ms: number, kind: Passage['kind'] = 'opening') => filledAt({ kind, at: 0 } as Passage, ms);
    expect(filledAt(null, 0)).toBe(0);
    expect([at(WHEN.flecks), at(WHEN.white), at(WHEN.white + 60_000)]).toEqual([0, 1, 1]);
    expect([at(SHUTS.tear, 'closing'), at(SHUTS.torn, 'closing')]).toEqual([1, 0]);
  });
});

describe('the gate moving', () => {
  const { sector, blade } = gateMeshes();
  const parts = Array.from({ length: sector.corners.length / CORNER }, (_, i) => sector.corners[i * CORNER + 7]!);

  it('slides the top chevron as today: its V in over the symbol, short of the rim, its wedge out a little', () => {
    expect(slidOf({ lockTop: 0, lockBottom: 0 }).every((v) => v === 0 || Object.is(v, -0))).toBe(true);
    const [arms, wedge] = slidOf({ lockTop: LOCK.top, lockBottom: LOCK.bottom });
    expect(arms * RADIUS).toBeCloseTo(-LOCK.bottom * UNIT, 6);
    expect(ARM.outer[1][1] + arms).toBeGreaterThan(BAND.rim);
    expect(wedge).toBeGreaterThan(0);
    expect(Math.hypot(WEDGE.outer[0][0], WEDGE.outer[0][1] + wedge)).toBeLessThan(1.04);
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

  it("keeps the iris between the event horizon and the rim's front", () => {
    for (let i = 0; i < blade.corners.length; i += CORNER) {
      expect(blade.corners[i + 2]!).toBeGreaterThan(0.001);
      expect(blade.corners[i + 2]!).toBeLessThan(RISE.inside - 0.002);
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

  it('seen from anywhere (the model viewer), never falls level with the stone: the shadows on it would run off', () => {
    for (let a = 0; a < 360; a += 5)
      for (const way of [1, -1] as const) {
        const { from, much } = lightOn([0.67 * Math.sin(a * DEG), 0.74, 0.67 * Math.cos(a * DEG)], way);
        expect(Math.hypot(...from)).toBeCloseTo(1, 6);
        expect(from[2]).toBeGreaterThan(0.4);
        expect(much).toBeGreaterThanOrEqual(0.7);
        expect(much).toBeLessThanOrEqual(1);
      }
    expect(lightOn([0, 0.6, 0.8], 1).much).toBe(1);
    expect(lightOn([0, 0.6, 0.8], -1).much).toBeCloseTo(0.7, 6);
  });

  it("is as today's stone's, a little less with the sun behind it; its shadows sharpest in the sun", () => {
    expect(gateLook(noon, null, sun(-0.6)).light).toEqual([1, 1, 1]);
    expect(gateLook(noon, null, sun(0.8)).light[0]).toBeLessThan(0.9);
    // (A dark world's land and the gate on it: the same light.)
    gateLook({ r: 10, g: 10, b: 20 }, null, null).light.forEach((k, i) => expect(k).toBeCloseTo([10, 10, 20][i]! / 255, 6));
    expect(gateLook(noon, null, sun(-0.6)).shadow).toBeGreaterThan(gateLook(noon, null, sun(-0.6, 0.6, 0)).shadow);
    expect(gateLook(noon, { color: { r: 255, g: 0, b: 0 }, amount: 0.4 }, null).veil).toEqual([1, 0, 0, 0.4]);
  });

  it("is a close pair's two suns', each from where it is, by its share", () => {
    const [left, right] = [{ ...sun(-0.6), across: -0.7 }, { ...sun(-0.6), across: 0.7 }];
    const look = skyLookOf(noon, null, { sun: left, pair: { first: left, second: right, weight: [0.2, 0.3, 0.4] } });
    expect(look.from[0]).toBeLessThan(0);
    expect(look.second!.from[0]).toBeGreaterThan(0);
    expect(look.second!.weight).toEqual([0.2, 0.3, 0.4]);
    expect(skyLookOf(noon, null, { sun: left, pair: null }).second).toBeUndefined();
  });
});

describe("the gate's shadow", () => {
  const centre = centreOf('buried', RAISED);
  const behind = (up: number): [number, number, number] => [0, Math.sin(up), -Math.cos(up)];

  it('falls towards the viewer with the sun behind it: a ring on the ground, whole while the opening is filled', () => {
    const way = behind(0.6);
    // (Where the light through the gate's middle, then through its top, comes down.)
    const down = (y: number): [number, number, number] => [0, 0, y / Math.tan(0.6)];
    expect(hides(down(centre), way, centre, false)).toBe(false);
    expect(hides(down(centre), way, centre, true)).toBe(true);
    const stone = (SLAB.inner + SLAB.outer) / 2;
    expect(hides(down(centre + stone), way, centre, false)).toBe(true);
    expect(hides(down(centre + SLAB.outer + 0.5), way, centre, true)).toBe(false);
  });

  it('is never on the side the sun is on', () => {
    for (const x of [-3, 0, 3]) expect(hides([x, 0, -4], behind(0.6), centre, true)).toBe(false);
  });
});
