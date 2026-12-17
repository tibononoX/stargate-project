// The show's DHD (docs/DHD_PLAN.md): where its keys are, its shape, how it is seen, what is lit.
import { GLYPHS, deriveEnvironment, glyphByLetter, originKey, originPath, seededAddress, type Biome, type GateState } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { DhdLights } from '../src/lib/dhd/glDhd.ts';
import { DIAL_LIP, GAP, HEAD, KEY_HEIGHT, KEY_PRESS, MAX_KEYS, OVAL, dhdKeys, keyOutline, onOval } from '../src/lib/dhd/layout.ts';
import { domeOf, lookOf, panelLight, type DhdLook } from '../src/lib/dhd/look.ts';
import { ARM_END, DHD_CORNER, DIAL_FOOT, LEAN, PART, STANDS, dhdMesh, feetAt, rimAt, upright } from '../src/lib/dhd/mesh.ts';
import { inkBox, solid, symbolOf } from '../src/lib/dhd/symbols.ts';
import { eyeOfPose, poseMatrix, posed } from '../src/lib/dhd/pose.ts';
import { atDhd, dhdBlock, dhdClear, dhdCover, dhdPlace, standingPose, toHead, toWorld } from '../src/lib/dhd/place.ts';
import { besideGrid, domeSpot, gridKey, keySpots, panelOf, panelPose, project } from '../src/lib/dhd/view.ts';
import { eyeOf, groundOf, onScreen, seen } from '../src/lib/character/ground.ts';
import { moved, standing, STILL } from '../src/lib/character/moves.ts';
import { landLight } from '../src/lib/gateLight.ts';
import { buildMount } from '../src/lib/mount.ts';
import { dhdGlyphs } from '../src/lib/state.ts';

const CHULAK = dhdKeys(dhdGlyphs(GLYPHS, { poo: 7 }));
const ABYDOS = dhdKeys(dhdGlyphs(GLYPHS, { poo: 40 }));
const WINDOWS = [[1440, 900], [1366, 768], [1280, 720], [2560, 1440], [1024, 600], [844, 390], [650, 1000], [390, 844], [390, 664], [375, 553], [320, 568]] as const;

describe("the DHD's keys", () => {
  it('are two rings of nineteen, where they are on the prop', () => {
    expect(CHULAK).toHaveLength(38);
    expect(new Set(CHULAK.map((k) => k.glyph.id)).size).toBe(38);
    for (const ring of ['outer', 'inner'] as const) {
      const keys = CHULAK.filter((k) => k.ring === ring);
      expect(keys).toHaveLength(19);
      expect(keys.reduce((sum, k) => sum + 2 * k.half, 0)).toBeCloseTo(2 * Math.PI, 9);
      keys.slice(1).forEach((k, i) => expect(k.angle - keys[i]!.angle).toBeCloseTo(2 * k.half, 9));
    }
    // Those the drawing names, by its numbers: the outer ring's go round from 5, at the front, down to 1, then from 19 to 6; the inner one's from 24.
    const names = CHULAK.map((k) => k.glyph.label);
    const numbered = (n: number) => names[n < 20 ? (5 - n + 19) % 19 : 19 + ((24 - n + 19) % 19)];
    expect([14, 34, 7, 5, 23, 26, 2, 11].map(numbered)).toEqual(['Libra', 'Auriga', 'Pisces', 'Bootes', 'Cancer', 'Equuleus', 'Centaurus', 'Hydra']);
    expect(numbered(19)).toBe('Aquila');
    expect(CHULAK.some((k) => k.own)).toBe(false);
  });

  it("give a planet's own point of origin the place it has on the prop, the outer ring making room", () => {
    expect(ABYDOS).toHaveLength(MAX_KEYS);
    const outer = ABYDOS.filter((k) => k.ring === 'outer');
    expect(outer).toHaveLength(20);
    expect(outer.filter((k) => k.own)).toHaveLength(1);
    expect(outer[5]).toMatchObject({ own: true, glyph: { id: 40 } });
    // The others keep their order round it; none overlaps another.
    expect(ABYDOS.filter((k) => !k.own).map((k) => k.glyph.id)).toEqual(CHULAK.map((k) => k.glyph.id));
    outer.slice(1).forEach((k, i) => expect(k.angle - outer[i]!.angle).toBeCloseTo((2 * Math.PI) / 20, 9));
  });

  it("put a gate's own anywhere among the others, by its address, Earth's where the prop has it; drawn, not a letter", () => {
    const places = new Set<string>();
    for (let i = 0; i < 120; i++) {
      const gate = seededAddress(i * 7919 + 3);
      const keys = dhdKeys(dhdGlyphs(GLYPHS, gate));
      expect(keys).toHaveLength(MAX_KEYS);
      expect(keys.filter((k) => !k.own).map((k) => k.glyph.id)).toEqual(CHULAK.map((k) => k.glyph.id));
      const at = keys.findIndex((k) => k.own);
      const ring = keys.filter((k) => k.ring === keys[at]!.ring);
      expect(ring).toHaveLength(20);
      expect({ ring: keys[at]!.ring, before: ring.findIndex((k) => k.own) }).toEqual(originKey(gate));
      expect(symbolOf(keys[at]!)).toEqual({ path: originPath(gate.address) });
      places.add(`${keys[at]!.ring} ${ring.findIndex((k) => k.own)}`);
    }
    expect(places.size).toBeGreaterThan(30);
    expect(dhdKeys(dhdGlyphs(GLYPHS, { address: 'bZEjKc', poo: 1 }))[5]).toMatchObject({ own: true, ring: 'outer' });
  });

  it('keep a gap between them', () => {
    const [a, b] = [keyOutline(CHULAK[0]!, GAP / 2), keyOutline(CHULAK[1]!, GAP / 2)];
    const nearest = Math.min(...a.flatMap((p) => b.map((q) => Math.hypot(p[0] - q[0], p[2] - q[2]))));
    expect(nearest).toBeGreaterThan(GAP * 0.95);
    expect(nearest).toBeLessThan(GAP * 1.05);
  });

  it('hardly go down when pressed, and stay clear of the dial even at its outer edge', () => {
    expect(KEY_PRESS).toBeGreaterThan(0);
    expect(KEY_PRESS).toBeLessThan((KEY_HEIGHT - DIAL_LIP) / 2);
  });
});

describe('the address book, on the left of the open DHD', () => {
  it('is clear of the dial, or of the grid, in every window but a phone held upright, which has it over the DHD', () => {
    for (const [w, h] of WINDOWS) {
      const name = `${w}x${h}`;
      const panel = panelOf(w, h);
      const grid = besideGrid(w, h);
      expect(panel.book === null, name).toBe(w < 650);
      expect(grid === null, name).toBe(w < 650);
      if (!panel.book || !grid) continue;
      const dial = Math.min(...keySpots(panel.view, CHULAK).map((s) => s.left));
      for (const [book, from] of [[panel.book, dial], [grid.book, grid.from ?? (w - 11 * (gridKey(h) + 8)) / 2]] as const) {
        expect(book.left, name).toBeGreaterThanOrEqual(0);
        expect(book.width, name).toBeGreaterThanOrEqual(210);
        expect(book.left + book.width, name).toBeLessThan(from);
      }
      // All of the dial still in the window; on a computer's, the DHD in the middle and the whole of it clear.
      expect(Math.max(...keySpots(panel.view, CHULAK).map((s) => s.left + s.width)), name).toBeLessThan(w);
      if (w >= 1024) expect(panel.book.left + panel.book.width, name).toBeLessThan(panel.box.x);
      if (w >= 1024) expect(panel.view.cx, name).toBe(w / 2);
    }
  });
});

describe("the planet's panel, on the right of the open DHD", () => {
  it('is in the window, clear of the dial or of the grid, and there only where it has room', () => {
    for (const [w, h] of WINDOWS) {
      const name = `${w}x${h}`;
      const panel = panelOf(w, h);
      const grid = besideGrid(w, h);
      for (const [side, to] of [[panel.side, panel.box.x + panel.box.w - 2], [grid?.side ?? null, (w + 11 * (gridKey(h) + 8)) / 2]] as const) {
        if (w < 1024) expect(side, name).toBeNull();
        if (!side) continue;
        expect(side.width, name).toBeGreaterThanOrEqual(240);
        expect(side.left, name).toBeGreaterThanOrEqual(to);
        expect(side.left + side.width, name).toBeLessThan(w);
      }
      if (w >= 1280) expect(panel.side, name).not.toBeNull();
    }
  });
});

describe("Earth's grid", () => {
  it("has the live app's buttons, smaller in a low window so that its drawer keeps to two fifths of it, the red button whole", () => {
    const drawer = (h: number) => 102 + 4 * (gridKey(h) + 8);
    for (const h of [940, 1080, 1440]) expect(gridKey(h), String(h)).toBe(60);
    for (const h of [740, 768, 800, 900]) expect(drawer(h), String(h)).toBeLessThanOrEqual(0.4 * h);
    // Never too small to click.
    for (const h of [390, 600, 700]) expect(gridKey(h), String(h)).toBe(40);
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
    // Level with the rim, seen from its side (the owner's request, after a picture of the show).
    expect(Math.abs(end.y + end.up - (side.y + side.up))).toBeLessThan(0.015);
    // Clear of the dish, wider than it and reaching further back (the bare casting).
    const dish = onOval(OVAL.dish, Math.PI)[1];
    expect(end.z).toBeLessThan(dish - 0.02);
    for (const turn of [2.35, 2.5, Math.PI - ARM_END]) {
      const arm = rimAt(turn);
      const [far, way] = [Math.hypot(arm.x, arm.z), Math.atan2(arm.x / OVAL.dish.across, -arm.z / OVAL.dish.back)];
      expect(far - arm.across - Math.hypot(OVAL.dish.across * Math.sin(way), OVAL.dish.back * Math.cos(way)), `${turn}`).toBeGreaterThan(0.03);
    }
    expect(Math.abs(end.x) / HEAD.outer.r1).toBeCloseTo(0.77, 1);
    // The same on both sides.
    expect(rimAt(-1).x).toBeCloseTo(-rimAt(1).x, 9);
    expect(rimAt(-1).y).toBe(rimAt(1).y);
  });

  it('can be drawn: whole triangles, corners in place, ways out of length one, a top for each key', () => {
    const mesh = dhdMesh(ABYDOS);
    const corners = mesh.corners.length / DHD_CORNER;
    expect(corners).toBeLessThan(65_536);
    expect(mesh.triangles.length % 3).toBe(0);
    expect(Math.max(...mesh.triangles)).toBeLessThan(corners);
    const topped = new Set<number>();
    for (let i = 0; i < corners; i++) {
      const c = mesh.corners.subarray(i * DHD_CORNER, (i + 1) * DHD_CORNER);
      if (!c.every(Number.isFinite)) throw new Error(`corner ${i}: ${[...c]}`);
      // (The ground's say how far out its shade is.)
      if (c[6] !== PART.floor) expect(Math.hypot(c[3]!, c[4]!, c[5]!)).toBeCloseTo(1, 4);
      if (c[6] === PART.key) {
        topped.add(c[7]!);
        expect(c[4]!).toBeGreaterThan(0.9);
      }
    }
    expect(topped.size).toBe(MAX_KEYS);
    // The dial alone, as the panel shows it: its keys, the collar and the dome, all of them and nothing else.
    const dial = new Set<number>([PART.dial, PART.key, PART.bevel, PART.collar, PART.dome, PART.band]);
    mesh.triangles.forEach((corner, i) => {
      if (dial.has(mesh.corners[corner * DHD_CORNER + 6]!) !== (i >= mesh.dial[0] && i < mesh.dial[1])) throw new Error(`triangle corner ${i}`);
    });
  });

  it('stands on six legs, their feet on the ground, nothing of its base through the dish', () => {
    const { corners } = dhdMesh(CHULAK);
    const legs = new Map<number, number>();
    const up = upright([0, 1, 0]);
    for (let i = 0; i < corners.length; i += DHD_CORNER) {
      const [x, y, z] = [corners[i]!, corners[i + 1]!, corners[i + 2]!];
      const part = corners[i + 6]!;
      if (part !== PART.leg && part !== PART.core) continue;
      expect(y).toBeLessThan(0);
      const tall = x * up[0] + y * up[1] + z * up[2];
      expect(tall).toBeGreaterThan(-STANDS - 1e-5);
      if (part === PART.leg) legs.set(corners[i + 7]!, Math.min(legs.get(corners[i + 7]!) ?? 0, tall));
    }
    expect(legs.size).toBe(6);
    for (const foot of legs.values()) expect(foot).toBeCloseTo(-STANDS, 5);
    // Straight up, as the head leans towards whoever stands at it.
    expect(Math.atan2(-up[2], up[1])).toBeCloseTo(LEAN, 9);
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
    // The drawing reaches down to the panel's foot at most.
    expect(panel.box.y + panel.box.h).toBeLessThanOrEqual(panel.height);
    expect(panel.over).toBeGreaterThanOrEqual(0);
  });

  it("has the dial fill the drawer on a computer, its keys big, all of it drawn (the owner's request, 2026-12-08)", () => {
    for (const [w, h] of [[2560, 1310], [1920, 950], [1440, 900], [1366, 768], [1280, 720]] as const) {
      const { view, box, height, over } = panelOf(w, h);
      expect(box.h).toBeGreaterThan(height - 24);
      expect(over).toBe(0);
      const foot = project(view, [0, DIAL_FOOT.y, DIAL_FOOT.r]);
      expect(foot[1]).toBeLessThanOrEqual(height);
      expect(foot[1]).toBeGreaterThan(height - 12);
      const outer = keySpots(view, CHULAK).slice(0, 19);
      expect(Math.max(...outer.map((s) => s.width))).toBeGreaterThan(70);
    }
  });

  it('has keys a finger finds on a phone', () => {
    for (const s of keySpots(panelOf(390, 844).view, ABYDOS)) expect(Math.min(s.width, s.height)).toBeGreaterThan(36);
  });

  it('draws a place where its button is', () => {
    const { view, box } = panelOf(1440, 900);
    const pose = panelPose(view);
    const m = poseMatrix(pose, box);
    for (const p of [[0, 0.1, 0], [0.3, 0.05, -0.2], [-0.6, 0.02, 0.3]] as const) {
      const clip = [0, 1, 2, 3].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!);
      const [x, y] = project(view, p);
      expect(posed(pose, p)[0]).toBeCloseTo(x, 4);
      expect(posed(pose, p)[1]).toBeCloseTo(y, 4);
      expect(box.x + ((clip[0]! / clip[3]! + 1) / 2) * box.w).toBeCloseTo(x, 2);
      expect(box.y + ((1 - clip[1]! / clip[3]!) / 2) * box.h).toBeCloseTo(y, 2);
      expect(Math.abs(clip[2]! / clip[3]!)).toBeLessThan(1);
      const eye = eyeOfPose(pose);
      expect(clip[3]!).toBeLessThanOrEqual(Math.hypot(p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]) + 1e-6);
    }
  });
});

describe("the DHD's symbols", () => {
  const of = (rows: string[]) => Uint8ClampedArray.from(rows.join(''), (c) => (c === '#' ? 255 : 0));
  const shown = (ink: Uint8ClampedArray, size: number) => Array.from({ length: size }, (_, y) => Array.from(ink.subarray(y * size, (y + 1) * size), (v) => (v > 127 ? '#' : '.')).join(''));

  it('are measured by their ink, however they are turned', () => {
    const data = new Uint8ClampedArray(4 * 8 * 8);
    for (const [x, y] of [[2, 1], [5, 3]] as const) data[4 * (8 * y + x) + 3] = 255;
    expect(inkBox(data, 8)).toEqual({ x: 4, y: 2.5, w: 4, h: 3 });
    expect(inkBox(new Uint8ClampedArray(4 * 8 * 8), 8)).toEqual({ x: 4, y: 4, w: 0, h: 0 });
  });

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
  it('show what is dialled and, an address picked, its next symbol, then the dome once it has locked', () => {
    const sequence = 'IBWOkTA';
    const of = (dialed: string, phase: GateState['phase'] = 'dialing') => lookOf(CHULAK, { ...gate(phase), direction: 'outbound', dialed: [...dialed].map((l) => glyphByLetter(l)!.id), queued: [], auto: false, peer: null } as GateState, null, sequence);
    const lit = (look: ReturnType<typeof of>, as: string) => CHULAK.filter((_, i) => look.keys[i] === as).map((k) => k.glyph.letter).sort().join('');
    expect([lit(of('', 'idle'), 'next'), lit(of('', 'idle'), 'active')]).toEqual(['I', '']);
    expect([lit(of('IBW'), 'next'), lit(of('IBW'), 'active')]).toEqual(['O', 'BIW']);
    expect(of('IBW').domeNext).toBe(false);
    expect([of('IBWOkT', 'locked').dome, of('IBWOkT', 'locked').domeNext]).toEqual(['armed', true]);
    expect(lookOf(CHULAK, { ...gate('locked'), direction: 'outbound', dialed: [], queued: [], auto: false, peer: null } as unknown as GateState, null, '').domeNext).toBe(false);
    expect(lookOf([], null, null, '')).toEqual({ keys: [], dome: 'dark', domeNext: false });
  });

  it("is lit as the gate's stone is, from where the light falls on the one standing, the open gate shining on it more by night", () => {
    const night = panelLight({ r: 10, g: 10, b: 20 }, true);
    landLight({ r: 10, g: 10, b: 20 }).forEach((k, i) => expect(night.light[i]).toBeCloseTo(k, 2));
    expect(panelLight(null, false).light).toEqual([1, 1, 1]);
    const standing = { ...night, from: [0, 0.6, -0.8] as [number, number, number] };
    expect(panelLight(null, false, standing).from).toEqual([0, 0.6, -0.8]);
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

describe('the DHD standing by the gate', () => {
  const desktop = { gate: { cx: 720, top: 54, size: 650 }, view: { width: 1440, height: 900 } };
  const phone = { gate: { cx: 195, top: 42, size: 390 }, view: { width: 390, height: 844 } };
  const at = ({ gate, view }: typeof desktop, footing: 'ramp' | 'buried' = 'ramp') => {
    const eye = eyeOf(gate, footing);
    const place = dhdPlace(eye, () => 0);
    return { eye, view, place, pose: standingPose(eye, place) };
  };

  it.each([['a computer', desktop], ['a phone', phone]] as const)('is all on the screen of %s, to the left of the way to the gate', (_, screen) => {
    for (const footing of ['ramp', 'buried'] as const) {
      const { eye, place } = at(screen, footing);
      const { x0, x1, shape } = dhdClear(eye, place);
      expect(x0).toBeGreaterThan(0);
      expect(x1).toBeLessThan(screen.gate.cx - 20);
      expect(shape.y + shape.h).toBeLessThan(screen.view.height);
      expect(onScreen(groundOf({ ...screen, footing }), { x: place.x, y: 0, z: place.z + 1.2 })).toBe(true);
    }
  });

  it('is seen where the ground it stands on is', () => {
    const { eye, place, pose } = at(desktop);
    for (const p of [[0, 0, 0], [0.6, 0.02, 0.1], feetAt(0), feetAt(2)] as const) {
      const [x, y, z] = toWorld(place, p);
      const there = seen(eye, { x, y, z });
      expect(posed(pose, p)[0]).toBeCloseTo(there.x, 3);
      expect(posed(pose, p)[1]).toBeCloseTo(there.y, 3);
    }
    expect(toWorld(place, feetAt(1))[1]).toBeCloseTo(0, 6);
    // Ways go over and back.
    const way = toHead(place, [0.3, 0.8, -0.2]);
    const [a, b] = [toWorld(place, way), toWorld(place, [0, 0, 0])];
    expect([a[0] - b[0], a[1] - b[1], a[2] - b[2]].map((v) => Math.round(v * 1e6) / 1e6)).toEqual([0.3, 0.8, -0.2]);
  });

  // (From behind its feet to their front: what grows nearer is too low to rise before them.)
  it('keeps the ground round it clear, and the rest of the land as it was', () => {
    const base = deriveEnvironment(7, { front: '#7a5', mid: '#683', sky: '#8bd' });
    for (const biome of ['forest', 'taiga', 'desert', 'rocky', 'jungle'] as Biome[])
      for (const mount of ['ramp', 'buried'] as const)
        for (const seed of [7, 1234, 99]) {
          const input = { seed, environment: { ...base, biome, mount, detail: 1 }, gate: desktop.gate, width: 1920, height: 1080, viewportWidth: 1440, viewportHeight: 900 };
          const { eye, place } = at(desktop, mount);
          const clear = dhdClear(eye, place);
          const feet = Array.from({ length: 24 }, (_, i) => posed(standingPose(eye, place), feetAt(i / 4))[0]);
          const [bare, with_] = [buildMount(input), buildMount({ ...input, clear })];
          expect(with_.ground).toBe(bare.ground);
          expect(with_.behind).toEqual(bare.behind);
          expect(with_.soils).toEqual(bare.soils);
          for (const shape of with_.shapes)
            for (const m of shape.d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)) {
              const [x, y] = [Number(m[1]), Number(m[2])];
              if (x > Math.min(...feet) && x < Math.max(...feet) && y > clear.foot + 12 && y < clear.shape.y + clear.shape.h) throw new Error(`${biome} ${mount} ${seed}: ${shape.fill ?? shape.stroke} ${shape.d.length} ${x},${y} in ${JSON.stringify(clear)}`);
            }
        }
  });

  it('is bumped into, hides who is behind it, and is used from close by', () => {
    const { place } = at(desktop, 'buried');
    const ground = groundOf({ ...desktop, footing: 'buried', stands: { block: dhdBlock(place), cover: dhdCover(place, CHULAK) } });
    expect(ground.cover!.triangles.length).toBeGreaterThan(1000);
    let m = standing({ x: place.x, y: 0, z: place.z + 2.2 }, Math.PI);
    expect(atDhd(place, m)).toBe(false);
    for (let i = 0; i < 120; i++) m = moved(m, { ...STILL, z: -1, pace: 'run' }, ground, 1 / 60, 1);
    // (He stops at its edge: he doesn't go through it, nor get up on it.)
    expect(m.z).toBeGreaterThan(place.z + 0.5);
    expect(m.y).toBeLessThan(0.1);
    expect(atDhd(place, m)).toBe(true);
  });
});
