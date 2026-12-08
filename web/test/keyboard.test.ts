// The SGC's keyboard (docs/DHD_PLAN.md): its keys, its shape, how it is laid out in a window.
import { GLYPHS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { poseMatrix, posed } from '../src/lib/dhd/pose.ts';
import { loudest } from '../src/lib/ambience/foleySounds.ts';
import { KEY_RATE, KEY_SPAN, keyStrip, pressedByAnother, strokeOf } from '../src/lib/keyboard/clicks.ts';
import { BOARD_KEYS, boardOf, capOutline, type Board, type BoardKind, type Cap } from '../src/lib/keyboard/layout.ts';
import { BOARD_CORNER, PART, boardMesh, capSpot, caseOutline } from '../src/lib/keyboard/mesh.ts';
import { PRINTS, printOf } from '../src/lib/keyboard/prints.ts';
import { boardPanel, capButton } from '../src/lib/keyboard/view.ts';
import { dhdGlyphs } from '../src/lib/state.ts';

const EARTH = dhdGlyphs(GLYPHS, { poo: 1 });
const OTHER = dhdGlyphs(GLYPHS, { poo: 7 });
const KINDS: readonly BoardKind[] = ['full', 'main', 'pad'];
const WINDOWS = [[1440, 900], [1366, 768], [1280, 720], [1920, 1080], [2560, 1300], [1024, 600], [844, 390], [700, 900], [650, 1000], [390, 844], [390, 664], [375, 553], [320, 480]] as const;

const letters = (b: Board, row: number) => b.caps.filter((c) => c.does === 'glyph' && c.z === row).sort((p, q) => p.x - q.x).map((c) => c.glyph!.letter).join('');
/** What a key takes of the keyboard, in twentieths of a key each way. */
const cells = (c: Cap) => {
  const [x0, z0] = [Math.round(c.x * 20), Math.round(c.z * 20)];
  return Array.from({ length: Math.round(c.w * 20) * Math.round(c.d * 20) }, (_, i) => [x0 + (i % Math.round(c.w * 20)), z0 + Math.floor(i / Math.round(c.w * 20))] as const)
    .filter(([x, z]) => !(c.iso && x < x0 + 5 && z >= z0 + 20))
    .map((at) => at.join());
};

describe("the SGC's keyboard", () => {
  it("has the gate's symbols in the ring's order from Q, as on the owner's", () => {
    const ring = [...EARTH].sort((a, b) => a.ringSlot - b.ringSlot).map((g) => g.letter).join('');
    for (const kind of ['full', 'main'] as const) {
      const b = boardOf(kind, EARTH);
      expect([1, 2, 3, 4].map((row) => letters(b, row).length)).toEqual([12, 11, 10, 6]);
      expect([1, 2, 3, 4].map((row) => letters(b, row)).join('')).toBe(ring);
    }
    expect([0, 1, 2, 3, 4].map((row) => letters(boardOf('pad', EARTH), row)).join('')).toBe(ring);
    // Earth's own symbol is on Q.
    expect(ring[0]).toBe('A');
  });

  it("keeps Q spare on the other planets that dial as Earth does, everything else in its place", () => {
    const [earth, other] = [boardOf('full', EARTH), boardOf('full', OTHER)];
    expect(OTHER).toHaveLength(38);
    expect(other.caps).toHaveLength(earth.caps.length);
    const q = other.caps.find((c) => c.x === 1.5 && c.z === 1)!;
    expect([q.does, q.print]).toEqual([null, ['—']]);
    expect(letters(other, 2) + letters(other, 3) + letters(other, 4)).toBe(letters(earth, 2) + letters(earth, 3) + letters(earth, 4));
  });

  it.each(KINDS)('has keys that light in their order, none on another, each in a well (%s)', (kind) => {
    const b = boardOf(kind, EARTH);
    expect(b.keys).toHaveLength(BOARD_KEYS);
    b.keys.forEach((k, i) => expect(k.key).toBe(i));
    expect(b.keys.slice(-2).map((k) => k.does)).toEqual(['enter', 'iris']);
    // The red button is Enter alone.
    expect(b.caps.filter((c) => c.does === 'enter')).toHaveLength(1);
    const taken = b.caps.flatMap(cells);
    expect(new Set(taken).size).toBe(taken.length);
    for (const c of b.caps) expect(b.wells.some(([x, z, w, d]) => c.x >= x && c.z >= z && c.x + c.w <= x + w + 1e-9 && c.z + c.d <= z + d + 1e-9), `${c.print} ${c.x} ${c.z}`).toBe(true);
    // Room in the picture of what is printed on them, the lamps' labels with them.
    expect(b.caps.length + (b.lamps ? 3 : 0)).toBeLessThanOrEqual(PRINTS.across * PRINTS.down);
  });

  it("says IRIS on the iris's key to who may work it, a spare key's dash to the others", () => {
    const iris = boardOf('full', EARTH).keys.at(-1)!;
    expect(printOf(iris, true)).toEqual(['IRIS']);
    expect(printOf(iris, false)).toEqual(['—']);
  });

  it.each(KINDS)('can be drawn: whole triangles, corners in place, ways out of length one, a top for each key (%s)', (kind) => {
    const b = boardOf(kind, EARTH);
    const mesh = boardMesh(b, -0.3);
    const corners = mesh.corners.length / BOARD_CORNER;
    expect(corners).toBeLessThan(65_536);
    expect(mesh.triangles.length % 3).toBe(0);
    expect(mesh.triangles.reduce((m, t) => Math.max(m, t), 0)).toBeLessThan(corners);
    const topped = new Set<number>();
    for (let i = 0; i < corners; i++) {
      const c = mesh.corners.subarray(i * BOARD_CORNER, (i + 1) * BOARD_CORNER);
      if (!c.every(Number.isFinite)) throw new Error(`corner ${i}: ${[...c]}`);
      expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 4);
      if (c[6] === PART.top && c[7]! >= 0) topped.add(c[7]!);
    }
    expect(topped.size).toBe(BOARD_KEYS);
  });

  it("has Enter's own shape, a step in its left side", () => {
    const enter = boardOf('full', EARTH).keys.find((k) => k.does === 'enter')!;
    expect(capOutline(enter, { side: 0, back: 0, front: 0 })).toEqual([[13.5, 1], [15, 1], [15, 3], [13.75, 3], [13.75, 2], [13.5, 2]]);
  });
});

describe('the keyboard in a window', () => {
  it.each(WINDOWS)('is whole in one of %i × %i, its keys big enough, the gate still seen over it', (width, height) => {
    const panel = boardPanel(width, height);
    const b = boardOf(panel.kind, EARTH);
    expect(panel.height).toBeLessThanOrEqual(0.67 * height);
    for (const k of b.keys) {
      const s = capButton(panel.pose, b, k);
      expect(s.left).toBeGreaterThanOrEqual(0);
      expect(s.left + s.width).toBeLessThanOrEqual(width);
      expect(s.top).toBeGreaterThanOrEqual(0);
      expect(s.top + s.height).toBeLessThanOrEqual(panel.height);
      // A finger finds them on a phone; nowhere under WCAG's 24 px.
      expect(Math.min(s.width, s.height), `${k.print}`).toBeGreaterThan(width < 650 ? 34 : 27);
    }
    const outline = caseOutline(b).map((p) => posed(panel.pose, p));
    const [left, right] = [Math.min(...outline.map((p) => p[0])), Math.max(...outline.map((p) => p[0]))];
    expect(left).toBeGreaterThanOrEqual(0);
    expect(right).toBeLessThanOrEqual(width);
    // The address book on its left; over it on a phone held upright.
    expect(panel.book === null).toBe(width < 650);
    if (!panel.book) return;
    expect(panel.book.left).toBeGreaterThanOrEqual(0);
    expect(panel.book.width).toBeGreaterThanOrEqual(210);
    expect(panel.book.left + panel.book.width).toBeLessThan(left);
    // The planet's panel on its right, where there is room.
    if (!panel.side) return;
    expect(panel.side.width).toBeGreaterThanOrEqual(240);
    expect(panel.side.left).toBeGreaterThan(right);
    expect(panel.side.left + panel.side.width).toBeLessThan(width);
  });

  it("has the planet's panel beside it in a big window, and no room for it on a phone", () => {
    for (const [w, h] of [[1920, 950], [2560, 1300]] as const) expect(boardPanel(w, h).side, `${w}`).not.toBeNull();
    for (const [w, h] of [[390, 844], [844, 390]] as const) expect(boardPanel(w, h).side, `${w}`).toBeNull();
  });

  it('is the whole keyboard on a computer, its main block in a small window, its symbols alone in a narrow one and on a phone', () => {
    const kinds = (windows: readonly (readonly [number, number])[]) => windows.map(([w, h]) => boardPanel(w, h).kind);
    expect(kinds([[1440, 900], [1366, 768], [1920, 1080], [2560, 1300]])).toEqual(['full', 'full', 'full', 'full']);
    expect(kinds([[1024, 600], [844, 390]])).toEqual(['main', 'main']);
    expect(kinds([[700, 900], [390, 844], [320, 480]])).toEqual(['pad', 'pad', 'pad']);
    // In the middle of a wide one.
    expect(posed(boardPanel(2560, 1300).pose, [0, 0, 0])[0]).toBeCloseTo(1280, 3);
  });

  it("leaves the SGC's display of the address over the desk, smaller where it must be; on a phone it is gone", () => {
    for (const [w, h] of WINDOWS) {
      const { display, height } = boardPanel(w, h);
      if (w < 650) expect(display).toBe(0);
      else {
        expect(display).toBeGreaterThan(0.25);
        expect(display).toBeLessThanOrEqual(1);
        // (app.css .displayContainer: seven boxes of 59 px and 12 px round them, from 1.5 % down.)
        expect(0.015 * h + display * (7 * 59 + 12)).toBeLessThan(h - height);
      }
    }
    expect(boardPanel(1440, 900).display).toBe(1);
  });

  it('is drawn where its buttons are, the desk up to the top of its drawer', () => {
    const { pose, box, deskBack, kind } = boardPanel(1440, 900);
    const b = boardOf(kind, EARTH);
    const m = poseMatrix(pose, box);
    for (const p of [...capSpot(b, b.keys[0]!), ...capSpot(b, b.keys.at(-1)!)]) {
      const clip = [0, 1, 2, 3].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!);
      expect(box.x + ((clip[0]! / clip[3]! + 1) / 2) * box.w).toBeCloseTo(posed(pose, p)[0], 2);
      expect(box.y + ((1 - clip[1]! / clip[3]!) / 2) * box.h).toBeCloseTo(posed(pose, p)[1], 2);
    }
    expect(posed(pose, [0, 0, deskBack])[1]).toBeCloseTo(0, 3);
  });
});

describe("the keyboard's clicks", () => {
  const strip = keyStrip();
  const span = Math.round(KEY_SPAN * KEY_RATE);
  const takes = (way: 'down' | 'up', big: boolean) => {
    const at = new Set(Array.from({ length: 40 }, (_, i) => strokeOf({ way, key: 1, big, pan: 0 }, () => i / 40).at));
    return [...at].map((t) => strip.subarray(Math.round(t * KEY_RATE), Math.round(t * KEY_RATE) + span));
  };

  it('go down with a clack and come up lighter, Enter heavier, no two takes the same, none running into the next', () => {
    const loud = (way: 'down' | 'up', big: boolean) => {
      const all = takes(way, big).map((x) => loudest(x, x, KEY_RATE));
      return all.reduce((a, b) => a + b, 0) / all.length;
    };
    expect([takes('down', false), takes('up', false), takes('down', true), takes('up', true)].map((t) => t.length)).toEqual([8, 8, 4, 4]);
    expect(strip.length).toBe(24 * span);
    expect(new Set(takes('down', false).map((x) => x[600])).size).toBe(8);
    expect(loud('up', false)).toBeLessThan(0.7 * loud('down', false));
    expect(loud('down', true)).toBeGreaterThan(loud('down', false));
    for (const x of [...takes('down', false), ...takes('up', true)]) expect(Math.max(...x.subarray(span - 400).map(Math.abs))).toBeLessThan(1e-3);
  });

  it("give each key a pitch of its own, on its side of the board", () => {
    const of = (key: number, pan = 0) => strokeOf({ way: 'down', key, big: false, pan }, () => 0.5);
    expect(of(4).pace).toBe(of(4).pace);
    expect(new Set(Array.from({ length: 41 }, (_, k) => of(k).pace)).size).toBeGreaterThan(38);
    for (let k = 0; k < 41; k++) expect(Math.abs(of(k).pace - 1)).toBeLessThanOrEqual(0.061);
    expect(of(1, -1).pan).toBeLessThan(0);
    expect(of(1, 1).pan).toBeGreaterThan(0);
  });

  it("are heard for someone else's press, not twice for one's own, nor for a whole address at once", () => {
    expect(pressedByAnother([2], [2, 7], [])).toBe(7);
    expect(pressedByAnother([2], [2, 7], [7])).toBeNull();
    expect(pressedByAnother([2], [2, 7], [5])).toBe(7);
    expect(pressedByAnother([], [1, 2, 3, 4, 5, 6, 7], [])).toBeNull();
    expect(pressedByAnother([1, 2], [], [])).toBeNull();
  });
});
