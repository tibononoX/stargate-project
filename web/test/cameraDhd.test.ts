// The DHD used by hand in Play in 3D (src/tuner/camera/dhdUse.ts, dhdHand.ts, gates.ts; the owner's requests, 2026-12-12).
import { GLYPHS, LORE_GONE, LORE_SEEDS, LORE_WORLDS, gateOf, glyphById, glyphByLetter, seededAddress, seededPlanet, type GateState, type PlanetInfo } from '@stargate/shared';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { STILL } from '../src/lib/character/moves.ts';
import { HEAD, KEY_HEIGHT, around, dhdKeys, dialHeight, keyOutline } from '../src/lib/dhd/layout.ts';
import { DOME } from '../src/lib/dhd/mesh.ts';
import { toWorld } from '../src/lib/dhd/place.ts';
import { panelOf, project } from '../src/lib/dhd/view.ts';
import { dhdGlyphs } from '../src/lib/state.ts';
import { DhdHand, type DhdBeat } from '../src/tuner/camera/dhdHand.ts';
import { HOLD, STICKS, UNUSED, asideOf, between, bookBeside, inTheWay, overDial, partAt, seenAt, used, wayAt, type Eye, type Near, type Part, type Use } from '../src/tuner/camera/dhdUse.ts';
import { NOWHERE, anyGate, canonGates, gateOfSeed, saidOf, worldOf } from '../src/tuner/camera/gates.ts';

const PLACE = { x: -4.1, y: 0.2, z: 4.6, turn: 0.35 };
const KEYS = dhdKeys(dhdGlyphs(GLYPHS, { poo: 7 }));
const WINDOWS = [[1600, 900], [1920, 1080], [2560, 1440], [2560, 1080], [1366, 768], [1280, 720], [1024, 768], [900, 600], [600, 900]] as const;
/** The middle of a key's top, and the dome's, in the world. */
const middleOf = (k: (typeof KEYS)[number]) => {
  const r = (HEAD[k.ring].r0 + HEAD[k.ring].r1) / 2;
  const [x, z] = around(r, k.angle);
  return toWorld(PLACE, [x, dialHeight(k.ring, r) + KEY_HEIGHT, z]);
};
const DOME_TOP = toWorld(PLACE, [0, DOME.base + DOME.rise, 0]);

describe('its key', () => {
  /** What it comes to: each beat, whether it is down; `near`, how near one is; `eyes`, through his eyes. */
  const press = (beats: readonly boolean[], near: Near | ((beat: number) => Near) = 'reach', from: Use = UNUSED, eyes = false) => {
    let u = from;
    beats.forEach((down, i) => (u = used(u, i * 20, { pressed: down && !beats[i - 1], down }, typeof near === 'function' ? near(i) : near, eyes)));
    return u;
  };
  const held = (ms: number) => Array.from({ length: Math.ceil(ms / 20) + 1 }, () => true);

  it('tapped beside the DHD takes the camera over its dial, and back; anywhere else it does nothing', () => {
    const over = press([true, true, false]);
    expect(over.using).toBe('dial');
    expect(press([false, false], 'reach', over).using).toBe('dial');
    expect(press([true], 'reach', over)).toEqual(UNUSED);
    expect(press([true, true, false], 'beside')).toEqual(UNUSED);
    expect(press([true, true, false], null)).toEqual(UNUSED);
    // Pressed and let go between two beats: a tap too.
    expect(used(UNUSED, 5, { pressed: true, down: false }, 'reach', false).using).toBe('dial');
  });
  it("tapped through his eyes presses what one looks at, once, and the camera never goes over the dial (the owner's request)", () => {
    for (const near of ['reach', 'beside'] as const) {
      expect(press([true, true, false], near, UNUSED, true)).toMatchObject({ using: 'no', taps: true });
      expect(press([true, true, false, false], near, UNUSED, true)).toEqual(UNUSED);
    }
    expect(press([true, true, false], null, UNUSED, true)).toEqual(UNUSED);
    expect(press([true, true], 'reach', UNUSED, true).taps).toBe(false);
    expect(used(UNUSED, 5, { pressed: true, down: false }, 'reach', true).taps).toBe(true);
    // Running past it, within reach as its key goes down.
    expect(press([true, true, false], (beat) => (beat === 0 ? 'reach' : null), UNUSED, true)).toMatchObject({ there: true, taps: true });
    expect(press([true, true, false]).taps).toBe(false);
  });
  it('held brings the mouse, anywhere, until it is let go; the camera stays where it is', () => {
    for (const near of ['reach', null] as const)
      for (const eyes of [true, false]) {
        expect(press(held(HOLD - 20), near, UNUSED, eyes).using).toBe('no');
        expect(press(held(HOLD), near, UNUSED, eyes).using).toBe('held');
        expect(press([...held(HOLD), true, true], near, UNUSED, eyes).using).toBe('held');
        expect(press([...held(HOLD), false], near, UNUSED, eyes)).toEqual(UNUSED);
      }
  });
  it('tapped within reach by someone running past still counts, and one stays over the dial till one is away from it', () => {
    expect(press([true, true, false], (beat) => (beat === 0 ? 'reach' : 'beside')).using).toBe('dial');
    const over = press([true, false]);
    expect(press([false], 'beside', over).using).toBe('dial');
    expect(press([false], null, over)).toEqual(UNUSED);
  });
});

describe('what is under the mouse', () => {
  const through: [string, Eye, number][] = [
    ['over its dial', overDial(PLACE, { w: 1600, h: 900 }).eye, overDial(PLACE, { w: 1600, h: 900 }).focal],
    ['through his eyes', { x: -3.72, y: 1.86, z: 5.5, pitch: 0.7, yaw: 0.35, level: 0.5 }, 864],
    ['through his eyes, his head leaning', { x: -3.6, y: 1.9, z: 5.4, pitch: 0.65, yaw: 0.5, level: 0.5, roll: 0.02 }, 864],
    ['from behind him', { x: -1.6, y: 2.6, z: 10.2, pitch: 0.15, yaw: 0.42, level: 0.5 }, 1427],
  ];
  const SIZE = { w: 1600, h: 900 };

  it('is the key whose middle is there, and the dome, from anywhere one may stand', () => {
    for (const [name, eye, focal] of through) {
      for (const [i, k] of KEYS.entries()) {
        const [x, y] = seenAt(eye, focal, SIZE, middleOf(k));
        const part = partAt(eye, focal, SIZE, PLACE, KEYS, x, y);
        // (Seen from low down, the dome may stand before a key of the far side.)
        if (part !== 'dome' || k.ring === 'outer' || Math.cos(k.angle) > -0.5) expect(part, `${name}: ${k.glyph.label}`).toBe(i);
      }
      const [x, y] = seenAt(eye, focal, SIZE, DOME_TOP);
      expect(partAt(eye, focal, SIZE, PLACE, KEYS, x, y), name).toBe('dome');
    }
  });
  it('is one key or the next everywhere round a ring, as the panel of the 2D game has it; nothing beside the dial, nor from under it', () => {
    const { eye, focal, box } = overDial(PLACE, SIZE);
    for (const ring of ['inner', 'outer'] as const) {
      const r = (HEAD[ring].r0 + HEAD[ring].r1) / 2;
      let last = -1;
      for (let i = 0; i < 400; i++) {
        const angle = (i / 400) * 2 * Math.PI;
        const [x, z] = around(r, angle);
        const part = partAt(eye, focal, SIZE, PLACE, KEYS, ...seenAt(eye, focal, SIZE, toWorld(PLACE, [x, dialHeight(ring, r) + KEY_HEIGHT, z])));
        if (part === 'dome') continue;
        expect(part, `${ring} ${i}`).not.toBeNull();
        const k = KEYS[part as number]!;
        expect(k.ring).toBe(ring);
        expect(Math.abs(Math.atan2(Math.sin(angle - k.angle), Math.cos(angle - k.angle)))).toBeLessThanOrEqual(k.half + 1e-3);
        last = part as number;
      }
      expect(last).toBeGreaterThanOrEqual(0);
    }
    for (const [x, y] of [[box.x0 - 12, (box.y0 + box.y1) / 2], [box.x1 + 12, (box.y0 + box.y1) / 2], [800, box.y0 - 40], [10, 10]] as const) expect(partAt(eye, focal, SIZE, PLACE, KEYS, x, y)).toBeNull();
    expect(partAt({ ...eye, y: 0.4, pitch: -0.3 }, focal, SIZE, PLACE, KEYS, ...seenAt({ ...eye, y: 0.4, pitch: -0.3 }, focal, SIZE, middleOf(KEYS[0]!)))).toBeNull();
  });
  it('is found the way it is seen: a point of the view and its way are each other', () => {
    for (const [, eye, focal] of through)
      for (const [x, y] of [[800, 450], [120, 60], [1500, 880]] as const) {
        const way = wayAt(eye, focal, SIZE, x, y);
        const [bx, by] = seenAt(eye, focal, SIZE, [eye.x + 3 * way[0], eye.y + 3 * way[1], eye.z + 3 * way[2]]);
        expect([bx, by].map((v) => Math.round(v * 1e6) / 1e6)).toEqual([x, y]);
      }
  });
});

describe('the camera over its dial', () => {
  it('has all of the dial in the window, as big as the 2D game has it, no key smaller', () => {
    /** How wide a shape is where it is narrowest. */
    const least = (points: readonly (readonly [number, number])[]) =>
      Math.min(
        ...Array.from({ length: 24 }, (_, i) => {
          const [c, s] = [Math.cos((i * Math.PI) / 24), Math.sin((i * Math.PI) / 24)];
          const across = points.map(([x, y]) => x * c + y * s);
          return Math.max(...across) - Math.min(...across);
        }),
      );
    for (const [w, h] of WINDOWS) {
      const name = `${w}x${h}`;
      const { eye, focal, box } = overDial(PLACE, { w, h });
      expect(box.x0, name).toBeGreaterThanOrEqual(0);
      expect(box.x1, name).toBeLessThanOrEqual(w);
      expect(box.y0, name).toBeGreaterThan(0);
      expect(box.y1, name).toBeLessThan(h);
      if (w / h < 1.5) continue;
      const panel = panelOf(w, h).view;
      const here = Math.min(...KEYS.map((k) => least(keyOutline(k).map((p) => seenAt(eye, focal, { w, h }, toWorld(PLACE, p))))));
      const there = Math.min(...KEYS.map((k) => least(keyOutline(k).map((p) => project(panel, p)))));
      expect(here / there, name).toBeGreaterThan(0.85);
    }
  });
  it('sees the gate beyond it: chevrons on both its sides, so that they are seen to light', () => {
    const SIZE = { w: 1600, h: 900 };
    const { eye, focal, box } = overDial({ ...PLACE, y: 0 }, SIZE);
    // (The gate buried as Play in 3D has it: its middle 2.14 m up, its chevrons some 3.05 m from it.)
    const seen = [40, 80, 120, 240, 280, 320, 0].filter((turn) => {
      const a = (turn * Math.PI) / 180;
      const [x, y] = seenAt(eye, focal, SIZE, [Math.sin(a) * 3.05, 2.14 + Math.cos(a) * 3.05, 0]);
      return x > 0 && x < SIZE.w && y > 0 && y < box.y0 + 30;
    });
    expect(seen).toEqual([80, 120, 240, 280]);
  });
  it('leaves the address book clear of the dial, and of its rim where there is room; none on a phone held upright', () => {
    for (const [w, h] of WINDOWS) {
      const name = `${w}x${h}`;
      const book = bookBeside(PLACE, { w, h });
      expect(book === null, name).toBe(w < 650);
      if (!book) continue;
      expect(book.left, name).toBeGreaterThanOrEqual(0);
      expect(book.width, name).toBeGreaterThanOrEqual(200);
      expect(book.left + book.width, name).toBeLessThanOrEqual(overDial(PLACE, { w, h }).box.x0);
      expect(book.top, name).toBeGreaterThan(0);
      expect(book.top + book.height, name).toBeLessThan(h);
    }
  });
  it('goes there the short way round, and not through whoever stands before it', () => {
    const a: Eye = { x: 0, y: 2, z: 0, pitch: 0.2, yaw: 3, level: 0.5, roll: 0.01 };
    const b: Eye = { x: 1, y: 1, z: 2, pitch: 0.4, yaw: -3, level: 0.7 };
    expect(between(a, b, 0)).toEqual(a);
    expect(between(a, b, 1)).toMatchObject({ x: 1, y: 1, z: 2, level: 0.7, roll: 0 });
    const turn = between(a, b, 0.5).yaw;
    expect(Math.cos(turn - Math.PI)).toBeCloseTo(1, 3);
    const { eye } = overDial(PLACE, { w: 1600, h: 900 });
    expect(inTheWay(eye, PLACE, { x: -3.75, z: 5.5 })).toBe(true);
    expect(inTheWay(eye, PLACE, { x: -4.4, z: 3.6 })).toBe(false);
  });
});

describe("the player's hand on it", () => {
  afterEach(() => void vi.unstubAllGlobals());
  /** A view 1600 by 900 that can hold the mouse, what is drawn over it, and the hand; `beat` goes 1/60 s on. */
  function hand(eyes: boolean) {
    const on = new Map<string, (e: object) => void>();
    const listens = { addEventListener: (k: string, f: (e: object) => void) => on.set(k, f), removeEventListener: () => undefined };
    const page = { pointerLockElement: null as object | null, exitPointerLock: () => void (page.pointerLockElement = null) };
    vi.stubGlobal('window', listens);
    vi.stubGlobal('document', page);
    const view = { ...listens, clientWidth: 1600, clientHeight: 900, style: { cursor: '' }, getBoundingClientRect: () => ({ left: 0, top: 0 }), requestPointerLock: () => void (page.pointerLockElement = view) };
    const classes = new Set<string>();
    const drawn = { classList: { toggle: (c: string, is: boolean) => void (is ? classes.add(c) : classes.delete(c)) }, style: { transform: '' }, hidden: true, lastElementChild: { textContent: '' } };
    const dials: boolean[] = [];
    const h = new DhdHand(view as unknown as HTMLElement, drawn as unknown as HTMLElement, { place: PLACE, keys: KEYS }, (over) => dials.push(over));
    /** Through his eyes, standing before it, looking down at its dial; or from behind him. */
    let own: Eye = eyes ? { x: -3.72, y: 1.86, z: 5.5, pitch: 0.7, yaw: 0.35, level: 0.5 } : { x: -1.6, y: 2.6, z: 10.2, pitch: 0.15, yaw: 0.42, level: 0.5 };
    const focal = eyes ? 864 : 1427;
    let [now, was] = [0, false];
    const pressed: Part[] = [];
    const said: string[] = [];
    let seen = h.see(own, focal, { w: 1600, h: 900 }, 1 / 60, false, eyes);
    const beat = (down: boolean, more: Partial<DhdBeat> = {}, times = 1) => {
      let way = STILL;
      for (let i = 0; i < times; i++) {
        now += 1000 / 60;
        way = h.step({ now, dt: 1 / 60, key: { pressed: down && !was, down }, near: true, beside: true, eyes, held: false, away: false, way: STILL, ask: ASKS, keys: KEYS.map(() => 'idle'), press: (p) => void pressed.push(p), say: (text) => void said.push(text), ...more });
        was = down;
        seen = h.see(own, focal, { w: 1600, h: 900 }, 1 / 60, false, eyes);
        if (seen.stays) own = { ...own, yaw: own.yaw + seen.stays[0], pitch: own.pitch + seen.stays[1] };
      }
      return way;
    };
    /** Where the drawn mouse is, px. */
    const at = () => drawn.style.transform.match(/[\d.]+/g)!.map(Number) as [number, number];
    /** The view turned so that a place of the DHD's is in its middle. */
    const lookAt = ([x, y, z]: readonly [number, number, number]) => {
      const [dx, dy, dz] = [x - own.x, y - own.y, z - own.z];
      own = { ...own, yaw: Math.atan2(-dx, -dz), pitch: Math.atan2(-dy, Math.hypot(dx, dz)) };
      seen = h.see(own, focal, { w: 1600, h: 900 }, 1 / 60, false, eyes);
    };
    return { h, beat, at, page, view, drawn, classes, dials, pressed, said, lookAt, fire: (k: string, e: object) => on.get(k)!(e), eye: () => seen.eye, own: () => own, focal };
  }
  const WALKS = { ...STILL, z: -1 };
  const ASKS: DhdBeat['ask'] = { turn: 0, way: 0, drag: { x: 0, y: 0 }, view: 'middle', map: false, free: false };

  it('gives the mouse back over the dial and takes it again after, if the view held it', () => {
    const t = hand(false);
    t.page.pointerLockElement = t.view;
    t.beat(true, {}, 3);
    t.beat(false);
    expect([t.h.points, t.page.pointerLockElement, t.dials]).toEqual([true, null, [true]]);
    // The browser's own mouse then: none drawn.
    expect(t.classes.has('own')).toBe(false);
    t.beat(false, {}, 120);
    const there = overDial(PLACE, { w: 1600, h: 900 }).eye;
    expect(t.eye().x).toBeCloseTo(there.x, 2);
    expect(t.eye().yaw).toBeCloseTo(there.yaw, 2);
    t.beat(true);
    expect([t.h.points, t.page.pointerLockElement === t.view, t.dials]).toEqual([false, true, [true, false]]);
    t.beat(false, {}, 240);
    expect(t.eye()).toEqual(t.own());
  });
  it('stays there, come to it walking, until the keys are let go; walking again takes one away', () => {
    const t = hand(false);
    t.beat(true, { way: WALKS });
    expect(t.beat(false, { way: WALKS })).toEqual(STILL);
    t.beat(false, { way: WALKS }, 30);
    expect(t.h.points).toBe(true);
    t.beat(false, {}, 3);
    expect(t.h.points).toBe(true);
    expect(t.beat(false, { way: WALKS })).toEqual(WALKS);
    expect(t.h.points).toBe(false);
  });
  it('lets one leave it by asking to see otherwise', () => {
    const t = hand(false);
    t.beat(true);
    t.beat(false, {}, 3);
    expect(t.h.points).toBe(true);
    t.beat(false, { ask: { ...ASKS, view: 'far' } });
    expect([t.h.points, t.dials]).toEqual([false, [true, false]]);
  });
  it('through his eyes, presses the key in the middle of the view at a tap, the camera where it is, the mouse still turning the view', () => {
    const t = hand(true);
    t.page.pointerLockElement = t.view;
    for (const i of [3, 30]) {
      t.lookAt(middleOf(KEYS[i]!));
      t.beat(false, {}, 40);
      // Marked: a dot, a ring round it, the symbol's name once it has rested there.
      expect([t.drawn.hidden, t.drawn.style.transform, t.classes.has('aim'), t.classes.has('own'), t.classes.has('hand'), t.drawn.lastElementChild.textContent]).toEqual([false, '', true, false, true, KEYS[i]!.glyph.label]);
      t.beat(true, {}, 5);
      expect(t.pressed).toEqual([]);
      // Walking on as he presses it.
      expect(t.beat(false, { way: WALKS })).toEqual(WALKS);
      expect([t.pressed.splice(0), t.h.down, t.h.points, t.dials, t.page.pointerLockElement === t.view]).toEqual([[i], i, false, [], true]);
      expect(t.eye()).toEqual(t.own());
      // Seen down a moment, pressed once.
      t.beat(false, {}, 12);
      expect([t.pressed, t.h.down]).toEqual([[], null]);
    }
    // The dome, its red button, as well.
    t.lookAt(DOME_TOP);
    t.beat(true, {}, 3);
    t.beat(false);
    expect(t.pressed).toEqual(['dome']);
  });
  it('presses what one looked at as its key went down, though one looks on before it is let go; what one comes to, if there was nothing', () => {
    const t = hand(true);
    t.lookAt(middleOf(KEYS[5]!));
    t.beat(true);
    t.lookAt(middleOf(KEYS[6]!));
    t.beat(true, {}, 4);
    t.beat(false);
    expect(t.pressed.splice(0)).toEqual([5]);
    t.lookAt([0, 2, 0]);
    t.beat(false, {}, 2);
    expect([t.classes.has('aim'), t.classes.has('hand')]).toEqual([true, false]);
    t.beat(true, {}, 2);
    t.lookAt(middleOf(KEYS[7]!));
    t.beat(false);
    expect(t.pressed.splice(0)).toEqual([7]);
    // Nothing there at all: nothing.
    t.lookAt([0, 2, 0]);
    t.beat(true, {}, 3);
    t.beat(false);
    expect([t.pressed, t.said]).toEqual([[], []]);
  });
  it('marks the middle of the view through his eyes alone, in reach; out of it a tap presses nothing, and says so', () => {
    const t = hand(true);
    t.lookAt(middleOf(KEYS[5]!));
    t.beat(false, { near: false });
    expect(t.drawn.hidden).toBe(true);
    t.beat(true, { near: false }, 3);
    t.beat(false, { near: false });
    expect([t.pressed, t.said, t.h.down]).toEqual([[], ['Too far to reach its symbols.'], null]);
    // The menu over the view: no mark, and a press begun before it comes to nothing.
    t.beat(true, {}, 2);
    expect(t.drawn.hidden).toBe(false);
    t.beat(false, { held: true }, 2);
    expect(t.drawn.hidden).toBe(true);
    t.beat(false, {}, 3);
    expect([t.pressed, t.drawn.hidden]).toEqual([[], false]);
    // Its key held: the mouse in its place, from the same middle; nothing pressed as it is let go.
    t.page.pointerLockElement = t.view;
    t.beat(true, {}, 20);
    expect([t.classes.has('aim'), t.classes.has('own'), t.at().map(Math.round)]).toEqual([false, true, [800, 450]]);
    t.beat(false);
    expect([t.classes.has('aim'), t.classes.has('own'), t.drawn.style.transform, t.pressed]).toEqual([true, false, '', []]);
    // From behind him: the camera over the dial, as ever, and no mark.
    const b = hand(false);
    b.beat(false, {}, 3);
    expect(b.drawn.hidden).toBe(true);
    b.beat(true, {}, 3);
    b.beat(false);
    expect([b.dials, b.pressed]).toEqual([[true], []]);
  });
  it('presses the key the drawn mouse is on, its key held; one goes on walking meanwhile', () => {
    const t = hand(true);
    t.page.pointerLockElement = t.view;
    t.beat(true, {}, 20);
    expect(t.drawn.hidden).toBe(false);
    expect(t.classes.has('own')).toBe(true);
    expect(t.at().map(Math.round)).toEqual([800, 450]);
    const i = 25;
    const [x, y] = seenAt(t.eye(), t.focal, { w: 1600, h: 900 }, middleOf(KEYS[i]!));
    t.fire('pointermove', { movementX: x - 800, movementY: y - 450 });
    // (Space, or A, presses it too, and he doesn't jump.)
    expect(t.beat(true, { way: { ...WALKS, jump: true } })).toEqual(WALKS);
    expect(t.pressed.splice(0)).toEqual([i]);
    t.fire('pointerdown', { button: 0 });
    t.beat(true);
    expect([t.pressed, t.h.down]).toEqual([[i], i]);
    t.fire('pointerup', {});
    t.beat(true, {}, 40);
    expect([t.pressed, t.h.down, t.drawn.lastElementChild.textContent]).toEqual([[i], null, KEYS[i]!.glyph.label]);
    // Out of reach, nothing is pressed.
    t.fire('pointerdown', { button: 0 });
    t.beat(true, { near: false });
    expect([t.pressed, t.said]).toEqual([[i], ['Too far to reach its symbols.']]);
    t.beat(false, { near: false });
    expect([t.h.points, t.drawn.hidden]).toEqual([false, true]);
  });
  it('has the view follow the mouse a little and softly, the mouse stuck to what it is on', () => {
    for (const eyes of [true, false]) {
      const t = hand(eyes);
      t.page.pointerLockElement = t.view;
      t.beat(true, {}, 20);
      expect(t.eye()).toEqual(t.own());
      t.fire('pointermove', { movementX: 260, movementY: -90 });
      const way = wayAt(t.eye(), t.focal, { w: 1600, h: 900 }, 1060, 360);
      const [round] = asideOf(t.own(), way);
      expect(round).toBeLessThan(0);
      let [last, most] = [0, 0];
      for (let i = 0; i < 90; i++) {
        t.beat(true);
        // Stuck to it all the while.
        const [x, y] = t.at();
        const [a, b] = asideOf(t.eye(), wayAt(t.eye(), t.focal, { w: 1600, h: 900 }, x, y));
        const [c, d] = asideOf(t.eye(), way);
        expect(Math.abs(a - c) + Math.abs(b - d)).toBeLessThan(1e-3);
        const turned = t.eye().yaw - t.own().yaw;
        most = Math.max(most, Math.abs(turned - last));
        last = turned;
      }
      // Some of the way to it, and never in a jump: less than a fifth of it in a beat.
      expect(last).toBeCloseTo(round * STICKS.share, 3);
      expect(most).toBeLessThan(Math.abs(round) * STICKS.share * 0.2);
      // Let go: through his eyes it stays so, the camera's own from then on; behind him it comes back on him.
      const before = t.eye();
      t.beat(false);
      expect(Math.abs(t.eye().yaw - before.yaw)).toBeLessThan(0.004);
      t.beat(false, {}, 120);
      expect(t.eye()).toEqual(t.own());
      if (eyes) expect(t.own().yaw).toBeCloseTo(before.yaw, 6);
      else expect(t.own().yaw).toBe(0.42);
    }
  });
});

describe('the gates it reaches', () => {
  const planetOf = (id: number, over: Partial<Planet>): Planet => ({ ...worldOf(5, seededPlanet(5)), id, name: `P${id}`, ...seededAddress(1000 + id), seed: 1000 + id, ...over });
  const canon = (name: string, id: number): Planet => {
    const seed = LORE_SEEDS[name]![0]!;
    return planetOf(id, { name, seed, lore: name, ...gateOfSeed(seed), gone: name in LORE_GONE, goneWhy: LORE_GONE[name] ?? null });
  };
  const EARTH = planetOf(1, { name: 'Earth', address: 'bZEjKc', poo: 1, dialMode: 'earth' });
  const LIST = [EARTH, canon('Abydos', 2), canon('Chulak', 9), canon('Tollana', 12), planetOf(50, { name: 'Someone’s' }), planetOf(51, { hidden: true })];
  const HERE = worldOf(3000, seededPlanet(3000));

  it("are the address book's canon worlds, Earth among them, whatever else the game has; the one of this seed is here", () => {
    const { here, planets } = canonGates(LIST, HERE);
    expect(here).toBe(HERE);
    expect(here.id).toBe(NOWHERE);
    expect(planets.map((p) => p.name)).toEqual(['World 3000', 'Earth', 'Abydos', 'Chulak', 'Tollana']);
    const chulak = canonGates(LIST, worldOf(LORE_SEEDS.Chulak![0]!, seededPlanet(LORE_SEEDS.Chulak![0]!)));
    expect(chulak.here.id).toBe(9);
    expect(chulak.planets.filter((p) => p.name === 'Chulak')).toHaveLength(1);
  });
  it("gives a seed's world its address: canon's own for a canon world, the seed's for any other", () => {
    expect(gateOfSeed(3000)).toEqual(seededAddress(3000));
    const abydos = LORE_WORLDS.find((w) => w.name === 'Abydos')!;
    const gate = gateOfSeed(LORE_SEEDS.Abydos![0]!);
    expect(gate.address).toBe('aGOfLd');
    expect(gate.poo).toBe(abydos.poo);
    // Its own symbol is on its DHD.
    expect(dhdKeys(dhdGlyphs(GLYPHS, gate)).some((k) => k.own)).toBe(true);
  });
  it('picks one to dial by itself that answers, and that one could come back from', () => {
    const { here, planets } = canonGates(LIST, HERE);
    const sequence = anyGate(here, planets)!;
    const to = planets.find((p) => p.address === sequence.slice(0, 6))!;
    expect([to.gone, to.lore !== null || to.id === 1]).toEqual([false, true]);
    expect(sequence[6]).toBe(glyphById(here.poo)!.letter);
    expect(anyGate(here, [here])).toBeNull();
  });
  it('says which gate it opens to, or why none answers', () => {
    const { here, planets } = canonGates(LIST, HERE);
    const info = new Map<number, PlanetInfo>([[here.id, { id: here.id, address: here.address, poo: here.poo, dialMode: 'dhd', hasIris: false }]]);
    const rest = gateOf({ gates: {} }, here.id, info)!;
    const out = (phase: GateState['phase'], address: string, last: number, peer: number | null = null): GateState => ({ ...rest, direction: 'outbound', phase, dialed: [...[...address].map((l) => glyphByLetter(l)!.id), last], peer });
    const say = (after: GateState, before = out('dialing', 'bZEjK', 2)) => saidOf(before, after, here, planets);
    const chulak = planets.find((p) => p.name === 'Chulak')!;
    expect(say(out('opening', chulak.address, here.poo, 9))).toBe('The gate opens to Chulak.');
    expect(say(out('failed', 'ZjKcQd', here.poo))).toMatch(/^No gate answers at that address/);
    expect(say(out('failed', chulak.address, here.poo === 5 ? 6 : 5, 9))).toMatch(/point of origin of the gate you dial from/);
    expect(say(out('failed', 'aGOfLd', here.poo))).toBe(`Abydos's gate is gone: ${LORE_GONE.Abydos}`);
    expect(say(out('open', chulak.address, here.poo, 9), out('opening', chulak.address, here.poo, 9))).toBeNull();
    expect(say(rest)).toBeNull();
    expect(say(out('failed', 'ZjKcQd', here.poo), out('failed', 'ZjKcQd', here.poo))).toBeNull();
  });
});
