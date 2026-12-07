// The show's DHD (docs/DHD_PLAN.md): where its keys are, its shape, how it is seen, what is lit.
import { GLYPHS, type GateState } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { DhdLights } from '../src/lib/dhd/glDhd.ts';
import { GAP, HEAD, MAX_KEYS, OVAL, dhdKeys, keyOutline, onOval } from '../src/lib/dhd/layout.ts';
import { domeOf, panelLight, type DhdLook } from '../src/lib/dhd/look.ts';
import { ARM_END, DHD_CORNER, PART, headMesh, rimAt } from '../src/lib/dhd/mesh.ts';
import { solid } from '../src/lib/dhd/symbols.ts';
import { domeSpot, eyeAt, keySpots, panelOf, project, viewMatrix } from '../src/lib/dhd/view.ts';
import { dhdGlyphs } from '../src/lib/state.ts';

const CHULAK = dhdKeys(dhdGlyphs(GLYPHS, { poo: 7 }));
const ABYDOS = dhdKeys(dhdGlyphs(GLYPHS, { poo: 40 }));
const WINDOWS = [[1440, 900], [1366, 768], [1280, 720], [2560, 1440], [1024, 600], [844, 390], [650, 1000], [390, 844], [390, 664], [375, 553], [320, 568]] as const;

describe("the DHD's keys", () => {
  it('are two rings of nineteen, as on the real one, in the gate\'s order', () => {
    expect(CHULAK).toHaveLength(38);
    for (const ring of ['outer', 'inner'] as const) {
      const keys = CHULAK.filter((k) => k.ring === ring);
      expect(keys).toHaveLength(19);
      expect(keys.reduce((sum, k) => sum + 2 * k.half, 0)).toBeCloseTo(2 * Math.PI, 9);
      keys.slice(1).forEach((k, i) => {
        expect(k.glyph.ringSlot).toBe(keys[i]!.glyph.ringSlot + 1);
        expect(k.angle - keys[i]!.angle).toBeCloseTo(2 * k.half, 9);
      });
    }
    expect(CHULAK.some((k) => k.own)).toBe(false);
  });

  it("give a planet's own point of origin a key at the front of the outer ring", () => {
    expect(ABYDOS).toHaveLength(MAX_KEYS);
    const own = ABYDOS.filter((k) => k.own);
    expect(own).toHaveLength(1);
    expect(own[0]).toMatchObject({ ring: 'outer', angle: 0, glyph: { id: 40 } });
    const outer = ABYDOS.filter((k) => k.ring === 'outer');
    expect(outer).toHaveLength(20);
    // The others keep their order round it; none overlaps another.
    const angles = outer.map((k) => k.angle).sort((a, b) => a - b);
    angles.slice(1).forEach((a, i) => expect(a - angles[i]!).toBeCloseTo((2 * Math.PI) / 20, 9));
  });

  it('keep a gap between them', () => {
    const [a, b] = [keyOutline(CHULAK[0]!, GAP / 2), keyOutline(CHULAK[1]!, GAP / 2)];
    const nearest = Math.min(...a.flatMap((p) => b.map((q) => Math.hypot(p[0] - q[0], p[2] - q[2]))));
    expect(nearest).toBeGreaterThan(GAP * 0.95);
    expect(nearest).toBeLessThan(GAP * 1.05);
  });
});

describe("the DHD's shape, as on the owner's photograph of the prop", () => {
  it('is an oval dish the dial nearly fills from front to back, with room at its sides', () => {
    const dial = HEAD.outer.r1;
    const rim = rimAt(0);
    expect((OVAL.rim.across + rimAt(Math.PI / 2).across) / dial).toBeCloseTo(1.7, 1);
    expect((rim.z + rim.across) / dial).toBeCloseTo(1.39, 1);
    expect(-onOval(OVAL.dish, Math.PI)[1] / dial).toBeCloseTo(1.2, 2);
    expect(HEAD.inner.r1 / dial).toBeCloseTo(0.644, 2);
    expect(HEAD.dome / dial).toBeCloseTo(0.28, 2);
  });

  it('has a rim that goes on as two arms, thinner and thinner, clear of the dish, open between them', () => {
    const side = rimAt(Math.PI / 2);
    const end = rimAt(Math.PI - ARM_END);
    expect(end.across).toBeLessThan(side.across / 2);
    expect(end.y - end.up).toBeGreaterThan(0.06);
    expect(Math.abs(end.x) / HEAD.outer.r1).toBeCloseTo(0.77, 1);
    // The same on both sides.
    expect(rimAt(-1).x).toBeCloseTo(-rimAt(1).x, 9);
    expect(rimAt(-1).y).toBe(rimAt(1).y);
  });

  it('can be drawn: whole triangles, corners in place, ways out of length one, a top for each key', () => {
    const mesh = headMesh(ABYDOS);
    const corners = mesh.corners.length / DHD_CORNER;
    expect(corners).toBeLessThan(65_536);
    expect(mesh.triangles.length % 3).toBe(0);
    expect(Math.max(...mesh.triangles)).toBeLessThan(corners);
    const topped = new Set<number>();
    for (let i = 0; i < corners; i++) {
      const c = mesh.corners.subarray(i * DHD_CORNER, (i + 1) * DHD_CORNER);
      if (!c.every(Number.isFinite)) throw new Error(`corner ${i}: ${[...c]}`);
      expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 4);
      if (c[6] === PART.key) {
        topped.add(c[7]!);
        expect(c[4]!).toBeGreaterThan(0.9);
      }
    }
    expect(topped.size).toBe(MAX_KEYS);
  });
});

describe('the dialling panel', () => {
  it.each(WINDOWS)('shows the whole dial in a window of %i × %i', (width, height) => {
    const panel = panelOf(width, height);
    expect(panel.height).toBeLessThanOrEqual(Math.max(height * 0.73, 300));
    for (const s of [...keySpots(panel.view, CHULAK), domeSpot(panel.view)]) {
      expect(s.left).toBeGreaterThanOrEqual(0);
      expect(s.left + s.width).toBeLessThanOrEqual(width);
      expect(s.top).toBeGreaterThanOrEqual(0);
      expect(s.top + s.height).toBeLessThanOrEqual(panel.height);
    }
    // The drawing reaches down to the panel's foot at most, and over it by the arms.
    expect(panel.box.y + panel.box.h).toBeLessThanOrEqual(panel.height);
    expect(panel.over).toBeGreaterThanOrEqual(0);
  });

  it('has keys a finger finds on a phone', () => {
    for (const s of keySpots(panelOf(390, 844).view, ABYDOS)) expect(Math.min(s.width, s.height)).toBeGreaterThan(36);
  });

  it('draws a place where its button is', () => {
    const { view, box } = panelOf(1440, 900);
    const m = viewMatrix(view, box);
    for (const p of [[0, 0.1, 0], [0.3, 0.05, -0.2], [-0.6, 0.02, 0.3]] as const) {
      const clip = [0, 1, 2, 3].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!);
      const [x, y] = project(view, p);
      expect(box.x + ((clip[0]! / clip[3]! + 1) / 2) * box.w).toBeCloseTo(x, 2);
      expect(box.y + ((1 - clip[1]! / clip[3]!) / 2) * box.h).toBeCloseTo(y, 2);
      expect(Math.abs(clip[2]! / clip[3]!)).toBeLessThan(1);
      const eye = eyeAt(view);
      expect(clip[3]!).toBeLessThanOrEqual(Math.hypot(p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]) + 1e-6);
    }
  });
});

describe("the DHD's symbols", () => {
  const of = (rows: string[]) => Uint8ClampedArray.from(rows.join(''), (c) => (c === '#' ? 255 : 0));
  const shown = (ink: Uint8ClampedArray, size: number) => Array.from({ length: size }, (_, y) => Array.from(ink.subarray(y * size, (y + 1) * size), (v) => (v > 127 ? '#' : '.')).join(''));

  it('are solid where the font draws an outline, their holes left open', () => {
    // A ring drawn by its two lines: filled between them, not inside the inner one.
    const ring = of(['...........', '.#########.', '.#.......#.', '.#.#####.#.', '.#.#...#.#.', '.#.#...#.#.', '.#.#...#.#.', '.#.#####.#.', '.#.......#.', '.#########.', '...........']);
    solid(ring, 11);
    expect(shown(ring, 11)).toEqual(['...........', '.#########.', '.#########.', '.#########.', '.###...###.', '.###...###.', '.###...###.', '.#########.', '.#########.', '.#########.', '...........']);
  });

  it('stay as they are with nothing hollow in them', () => {
    const dot = of(['.....', '.##..', '.##..', '...#.', '.....']);
    solid(dot, 5);
    expect(shown(dot, 5)).toEqual(['.....', '.##..', '.##..', '...#.', '.....']);
  });
});

describe('what the DHD lights', () => {
  const gate = (phase: string) => ({ phase }) as unknown as GateState;

  it('the dome: low once the address is locked, lit from its press until the gate has closed', () => {
    expect(domeOf(null)).toBe('dark');
    for (const p of ['idle', 'dialing', 'encoding', 'locking', 'failed', 'failing', 'resetting']) expect(domeOf(gate(p)), p).toBe('dark');
    for (const p of ['sealing', 'locked']) expect(domeOf(gate(p)), p).toBe('armed');
    for (const p of ['opening', 'open', 'closing']) expect(domeOf(gate(p)), p).toBe('lit');
  });

  it('can be read on the darkest night, the open gate shining on it more then', () => {
    const night = panelLight({ r: 10, g: 10, b: 20 }, true);
    expect(Math.min(...night.light)).toBeGreaterThan(0.6);
    expect(night.horizon[2]).toBeGreaterThan(panelLight({ r: 255, g: 255, b: 255 }, true).horizon[2]);
    expect(panelLight(null, false).horizon).toEqual([0, 0, 0]);
  });

  const look = (over: Partial<DhdLook> = {}): DhdLook => ({ keys: CHULAK.map(() => 'idle' as const), dome: 'dark', domeNext: false, down: null, over: null, light: panelLight(null, false), ...over });
  const pressed = look({ keys: CHULAK.map((_, i) => (i === 3 ? 'active' : 'idle')) });

  it("a key someone presses goes down, comes back and stays lit; then nothing moves and nothing is drawn", () => {
    const l = new DhdLights();
    l.step(look(), 0);
    expect(l.step(look(), 16)).toBe(false);
    expect(l.step(pressed, 32)).toBe(true);
    for (let t = 48; t < 160; t += 16) l.step(pressed, t);
    expect(l.keys[4 * 3 + 2]).toBe(1);
    for (let t = 160; t < 600; t += 16) l.step(pressed, t);
    expect([...l.keys.subarray(12, 16)]).toEqual([1, 0, 0, 0]);
    expect(l.step(pressed, 616)).toBe(false);
  });

  it('one who comes while a gate is dialled sees its keys lit at once, none going down', () => {
    const l = new DhdLights();
    l.step(pressed, 1000);
    expect([...l.keys.subarray(12, 16)]).toEqual([1, 0, 0, 0]);
    expect(l.step(pressed, 1016)).toBe(false);
  });
});
