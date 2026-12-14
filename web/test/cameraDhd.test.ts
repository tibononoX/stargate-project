// The DHD used by hand in Play in 3D, and the address book (src/tuner/camera/dhdUse.ts, dhdHand.ts, onPage.ts, gates.ts; the owner's requests, 2026-12-12).
import { readFileSync } from 'node:fs';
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
import { CameraHand } from '../src/tuner/camera/hand.ts';
import { RIG_DEFAULTS } from '../src/tuner/camera/rig.ts';
import { HOLD, STICKS, UNUSED, asideOf, between, bookAfter, bookAside, bookBeside, dhdHints, follows, inTheWay, opensBook, overDial, partAt, seenAt, used, wayAt, type Book, type Eye, type Near, type Part, type Use } from '../src/tuner/camera/dhdUse.ts';
import { OnPage } from '../src/tuner/camera/onPage.ts';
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

describe('its control hints', () => {
  it('say only what its key would do now, as it is ready, in the view’s bottom right corner as the map’s, never in its middle', () => {
    const text = (a: Parameters<typeof dhdHints>[0]) => dhdHints(a).map((h) => `${h.how} ${h.key}/${h.pad} ${h.what}`);
    const at = { eyes: true, idle: true, use: 'F' };
    expect(text({ ...at, aimed: 3 })).toEqual(['Press F/X to press the symbol']);
    expect(text({ ...at, aimed: 'dome' })).toEqual(['Press F/X for the address book']);
    expect(text({ ...at, idle: false, aimed: 'dome' })).toEqual(['Press F/X to press the red button']);
    expect(text({ ...at, aimed: null })).toEqual(['Hold F/X for the mouse']);
    expect(text({ eyes: false, idle: false, aimed: null, use: 'E' })).toEqual(['Press E/X to use the DHD']);
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    // (Or what it does to the puddle jumper looked at: its own, before the DHD's, jumperHere.ts doesTo.)
    expect(page).toContain(' : atKeys && !held && !dhd.points ? dhdHints(');
    expect(page).not.toMatch(/say\([^)]*, or X:/);
    const css = readFileSync(new URL('../src/tuner/camera/camera.css', import.meta.url), 'utf8');
    const corner = css.slice(css.indexOf('.camera-trial-hints {'), css.indexOf('}', css.indexOf('.camera-trial-hints {')));
    expect(corner).toContain('right: 16px');
    expect(corner).toContain('bottom: 14px');
  });
});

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
  it("leaves it there when its key opens it, wherever one is: it stays as the camera goes over the dial; over the view on a phone", () => {
    for (const [w, h] of WINDOWS) {
      const [beside, aside] = [bookBeside(PLACE, { w, h }), bookAside(PLACE, { w, h })];
      if (beside) expect(aside).toEqual(beside);
      expect(aside.left).toBeGreaterThanOrEqual(0);
      expect(aside.left + aside.width).toBeLessThanOrEqual(w);
      expect(aside.top + aside.height).toBeLessThan(h);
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

describe("the address book's key (the owner's request, 2026-12-12)", () => {
  const after = (...what: Parameters<typeof bookAfter>[1][]) => what.reduce<Book>(bookAfter, 'shut');
  it('opens it and shuts it; open, it stays as the camera goes over the dial and comes back', () => {
    expect([after('key'), after('key', 'key')]).toEqual(['key', 'shut']);
    expect([after('key', 'over'), after('key', 'over', 'left')]).toEqual(['key', 'key']);
  });
  it('the dial brings it by itself, till one leaves it; its key shuts it there too, or keeps it', () => {
    expect([after('over'), after('over', 'left')]).toEqual(['dial', 'shut']);
    expect([after('over', 'key'), after('over', 'key', 'left')]).toEqual(['shut', 'shut']);
    expect(after('over', 'key', 'key', 'left')).toBe('key');
  });
  it("is H, or the one picked, or a controller's right bumper: once a press, whatever one does meanwhile; not while typing, nor while the menu shows", () => {
    const on = new Map<string, (e: object) => void>();
    const listens = { addEventListener: (k: string, f: (e: object) => void) => on.set(k, f), removeEventListener: () => undefined };
    const buttons = Array.from({ length: 17 }, () => ({ pressed: false, value: 0 }));
    vi.stubGlobal('window', listens);
    vi.stubGlobal('document', { pointerLockElement: null });
    vi.stubGlobal('navigator', { getGamepads: () => [{ connected: true, mapping: 'standard', axes: [0, 0, 0, 0], buttons }] });
    try {
      const hand = new CameraHand(listens as unknown as HTMLElement);
      const key = (code: string, more: object = {}) => on.get('keydown')!({ code, target: null, ctrlKey: false, altKey: false, metaKey: false, repeat: false, preventDefault: () => undefined, ...more });
      const asks = () => hand.read(RIG_DEFAULTS).book;
      expect(asks()).toBe(false);
      key('KeyW');
      key('KeyH');
      key('KeyH', { repeat: true });
      expect([asks(), asks()]).toEqual([true, false]);
      expect(hand.read(RIG_DEFAULTS)).toMatchObject({ keys: true, free: false, map: false, view: 'middle' });
      key('KeyH', { target: { tagName: 'INPUT', type: 'search' } });
      key('KeyH', { ctrlKey: true });
      expect(asks()).toBe(false);
      hand.locked = true;
      key('KeyH');
      expect(asks()).toBe(false);
      hand.locked = false;
      expect(asks()).toBe(false);
      hand.bookKey = 'KeyJ';
      key('KeyH');
      expect(asks()).toBe(false);
      key('KeyJ');
      expect(asks()).toBe(true);
      buttons[5]!.pressed = true;
      expect([asks(), asks()]).toEqual([true, false]);
      buttons[5]!.pressed = false;
      expect(asks()).toBe(false);
    } finally {
      vi.unstubAllGlobals();
    }
  });
});

describe("the player's hand on it", () => {
  afterEach(() => void vi.unstubAllGlobals());
  /** The address book over the view: its box, px; what the mouse is over in it is called this. */
  const BOOK = { x0: 13, x1: 305, y0: 270, y1: 855 };
  /** A view 1600 by 900 that can hold the mouse, what is drawn over it, the address book if it is there, and the hand; `beat` goes 1/60 s on. */
  function hand(eyes: boolean, { book = false, there = true, flies = false } = {}) {
    const on = new Map<string, (e: object) => void>();
    const listens = { addEventListener: (k: string, f: (e: object) => void) => on.set(k, f), removeEventListener: () => undefined };
    const page = { ...listens, pointerLockElement: null as object | null, exitPointerLock: () => void (page.pointerLockElement = null) };
    vi.stubGlobal('window', listens);
    vi.stubGlobal('document', page);
    const inBook = (at: { x: number; y: number } | null) => book && !!at && at.x > BOOK.x0 && at.x < BOOK.x1 && at.y > BOOK.y0 && at.y < BOOK.y1;
    const picked: { x: number; y: number }[] = [];
    let triggers = 0;
    const onPage: ConstructorParameters<typeof DhdHand>[3] = {
      over: (at, _, trigger) => ((triggers = trigger), inBook(at) ? { hand: true, name: 'Chulak' } : null),
      press: (at) => inBook(at) && picked.push(at) > 0,
    };
    const view = { ...listens, clientWidth: 1600, clientHeight: 900, style: { cursor: '' }, getBoundingClientRect: () => ({ left: 0, top: 0 }), requestPointerLock: () => void (page.pointerLockElement = view) };
    const classes = new Set<string>();
    const drawn = { classList: { toggle: (c: string, is: boolean) => void (is ? classes.add(c) : classes.delete(c)) }, style: { transform: '' }, hidden: true, lastElementChild: { textContent: '' } };
    const dials: boolean[] = [];
    const h = new DhdHand(view as unknown as HTMLElement, drawn as unknown as HTMLElement, { place: PLACE, keys: KEYS }, onPage, (over) => dials.push(over));
    /** Through his eyes, standing before it, looking down at its dial; or from behind him. */
    let own: Eye = eyes ? { x: -3.72, y: 1.86, z: 5.5, pitch: 0.7, yaw: 0.35, level: 0.5 } : { x: -1.6, y: 2.6, z: 10.2, pitch: 0.15, yaw: 0.42, level: 0.5 };
    const focal = eyes ? 864 : 1427;
    let [now, was] = [0, false];
    const pressed: Part[] = [];
    const said: string[] = [];
    let opened = 0;
    const see =() => h.see(own, focal, { w: 1600, h: 900 }, 1 / 60, { eyes, there, flies });
    let seen = see();
    const beat = (down: boolean, more: Partial<DhdBeat> = {}, times = 1) => {
      let way = STILL;
      for (let i = 0; i < times; i++) {
        now += 1000 / 60;
        way = h.step({ now, dt: 1 / 60, key: { pressed: down && !was, down, pad: false }, near: true, beside: true, eyes, held: false, away: false, way: STILL, ask: ASKS, keys: KEYS.map(() => 'idle'), idle: false, menu: false, mouse: false, open: () => void opened++, press: (p) => void pressed.push(p), say: (text) => void said.push(text), ...more });
        was = down;
        seen = see();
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
      seen = see();
    };
    return { h, beat, at, page, view, drawn, classes, dials, pressed, picked, opened: () => opened, triggers: () => triggers, said, lookAt, fire: (k: string, e: object) => on.get(k)!(e), eye: () => seen.eye, own: () => own, focal };
  }
  const WALKS = { ...STILL, z: -1 };
  const ASKS: DhdBeat['ask'] = { turn: 0, way: 0, drag: { x: 0, y: 0 }, view: 'middle', map: false, free: false, faster: 0 };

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
  it('through his eyes, at a DHD wholly idle (the gate shut, nothing pressed), opens the address book at a tap of its red button within reach, pressing nothing', () => {
    const tap = { ...UNUSED, taps: true };
    expect(opensBook(tap, 'dome', true, true)).toBe(true);
    expect([opensBook(tap, 3, true, true), opensBook(tap, null, true, true), opensBook(tap, 'dome', false, true), opensBook(tap, 'dome', true, false), opensBook(UNUSED, 'dome', true, true)]).toEqual([false, false, false, false, false]);
    const t = hand(true);
    t.page.pointerLockElement = t.view;
    // A symbol: pressed, as ever.
    t.lookAt(middleOf(KEYS[3]!));
    t.beat(false, { idle: true }, 10);
    t.beat(true, { idle: true }, 5);
    t.beat(false, { idle: true });
    expect([t.opened(), t.pressed.splice(0)]).toEqual([0, [3]]);
    t.beat(false, { idle: true }, 12);
    // Its red button: the address book.
    t.lookAt(DOME_TOP);
    t.beat(false, { idle: true }, 10);
    t.beat(true, { idle: true }, 3);
    t.beat(false, { idle: true });
    expect([t.opened(), t.pressed]).toEqual([1, []]);
    // Something pressed already, or the gate going: the red button, as ever.
    t.beat(true, {}, 3);
    t.beat(false);
    expect([t.opened(), t.pressed.splice(0)]).toEqual([1, ['dome']]);
    // Out of reach: neither.
    const away = { idle: true, near: false, beside: false };
    t.beat(true, away, 3);
    t.beat(false, away);
    expect([t.opened(), t.pressed]).toEqual([1, []]);
  });
  it('with the address book open by its key, leaves the mouse to the view; its key held, the mouse there and the view held still, nothing sticky', () => {
    expect([follows({ ...UNUSED, using: 'held' }, false), follows({ ...UNUSED, using: 'held' }, true), follows(UNUSED, false)]).toEqual([true, false, false]);
    for (const eyes of [true, false]) {
      const t = hand(eyes, { book: true });
      t.page.pointerLockElement = t.view;
      // Only seen: no mouse, the view turned by it as ever.
      t.beat(false, { menu: true }, 5);
      expect(t.h.points).toBe(false);
      // Its key held a long while: the mouse moves alone, the camera where it was.
      t.beat(true, { menu: true }, 20);
      expect(t.h.points).toBe(true);
      t.fire('pointermove', { movementX: 260, movementY: -90 });
      t.beat(true, { menu: true }, 90);
      expect(t.eye()).toEqual(t.own());
      t.beat(false, { menu: true }, 5);
      expect([t.h.points, t.eye()]).toEqual([false, t.own()]);
    }
  });
  it('opened at the DHD, has the mouse there without its key, till one goes out of its reach', () => {
    expect([bookAfter('shut', 'dhd'), bookAfter('key', 'dhd'), bookAfter('dhd', 'away'), bookAfter('key', 'away'), bookAfter('dhd', 'key')]).toEqual(['dhd', 'key', 'shut', 'key', 'shut']);
    const t = hand(true, { book: true });
    t.page.pointerLockElement = t.view;
    t.beat(false, { menu: true, mouse: true }, 5);
    expect(t.h.points).toBe(true);
    t.fire('pointermove', { movementX: 260, movementY: -90 });
    t.beat(false, { menu: true, mouse: true }, 60);
    expect(t.eye()).toEqual(t.own());
    t.beat(false, {}, 2);
    expect(t.h.points).toBe(false);
  });
  it('knows what in the middle of the view its key would press now, through his eyes and within reach: a symbol that can be, or the red button', () => {
    const t = hand(true);
    t.page.pointerLockElement = t.view;
    t.lookAt(middleOf(KEYS[3]!));
    t.beat(false, {}, 3);
    expect(t.h.aimed).toBe(3);
    // Already pressed, or lit as it can't be: nothing.
    t.beat(false, { keys: KEYS.map((_, i) => (i === 3 ? 'active' : 'idle')) }, 2);
    expect(t.h.aimed).toBe(null);
    t.lookAt(DOME_TOP);
    t.beat(false, {}, 2);
    expect(t.h.aimed).toBe('dome');
    // Out of reach, or the mouse there: nothing.
    t.beat(false, { near: false, beside: false }, 2);
    expect(t.h.aimed).toBe(null);
    t.beat(false, { menu: true, mouse: true }, 2);
    expect(t.h.aimed).toBe(null);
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
  it('gives the address book what is on it: pressed there, nothing of the DHD behind it; its words said, longer to come', () => {
    const t = hand(true, { book: true });
    t.page.pointerLockElement = t.view;
    // The DHD's dial brought under the book, so that a key is behind the mouse.
    const [x, y] = [160, 560];
    t.lookAt(middleOf(KEYS[25]!));
    t.beat(true, {}, 20);
    expect(t.at().map(Math.round)).toEqual([800, 450]);
    t.fire('pointermove', { movementX: x - 800, movementY: y - 450 });
    t.fire('pointerdown', { button: 0 });
    expect(t.beat(true, { way: { ...WALKS, jump: true } })).toEqual(WALKS);
    expect([t.picked.length, t.pressed, t.h.down]).toEqual([2, [], null]);
    expect([t.picked[0]!.x, t.picked[0]!.y].map(Math.round)).toEqual([x, y]);
    expect(t.classes.has('hand')).toBe(true);
    t.beat(true, {}, 30);
    expect(t.drawn.lastElementChild.textContent).toBe('');
    t.beat(true, {}, 15);
    expect(t.drawn.lastElementChild.textContent).toBe('Chulak');
    // A controller's triggers are told to it.
    t.beat(true, { ask: { ...ASKS, faster: 0.6 } });
    expect(t.triggers()).toBe(0.6);
    // Out of it again, on the DHD: a key as ever.
    t.fire('pointermove', { movementX: 640, movementY: -110 });
    const part = partAt(t.eye(), t.focal, { w: 1600, h: 900 }, PLACE, KEYS, ...t.at());
    expect(part).not.toBeNull();
    t.fire('pointerdown', { button: 0 });
    t.beat(true);
    expect([t.picked.length, t.pressed]).toEqual([2, [part]]);
  });
  it('lets the view come back to its own way while the mouse is on the address book, the mouse still on what it is on', () => {
    for (const eyes of [true, false]) {
      const t = hand(eyes, { book: true });
      t.page.pointerLockElement = t.view;
      t.beat(true, {}, 20);
      t.fire('pointermove', { movementX: -400, movementY: 0 });
      t.beat(true, {}, 40);
      expect(t.eye().yaw - t.own().yaw).toBeGreaterThan(0.03);
      const [x] = t.at();
      t.fire('pointermove', { movementX: 200 - x, movementY: 150 });
      const there = t.at();
      t.beat(true, {}, 120);
      expect(t.at()).toEqual(there);
      expect(t.eye().yaw).toBeCloseTo(t.own().yaw, 3);
      // Let go there, the camera is as it was before.
      t.beat(false, {}, 3);
      expect(t.own().yaw).toBeCloseTo(eyes ? 0.35 : 0.42, 3);
    }
  });
  it('brings the mouse far from the gate too, the view following it, nothing of a DHD there; flying, the view turns by its hand alone', () => {
    const far = hand(true, { there: false });
    far.page.pointerLockElement = far.view;
    far.beat(true, { near: false, beside: false }, 20);
    far.fire('pointermove', { movementX: -300, movementY: 0 });
    far.fire('pointerdown', { button: 0 });
    far.beat(true, { near: false, beside: false }, 60);
    expect(far.eye().yaw - far.own().yaw).toBeGreaterThan(0.05);
    expect([far.pressed, far.said, far.h.down]).toEqual([[], [], null]);
    const flying = hand(false, { flies: true, book: true });
    flying.page.pointerLockElement = flying.view;
    flying.beat(true, { near: false, beside: false }, 20);
    flying.fire('pointermove', { movementX: -600, movementY: 100 });
    flying.fire('pointerdown', { button: 0 });
    flying.beat(true, { near: false, beside: false }, 30);
    expect(flying.eye()).toEqual(flying.own());
    expect(flying.picked).toHaveLength(1);
    // (Its key does nothing there once the book is shut: CameraTrial.tsx says `away`.)
    flying.beat(true, { away: true });
    expect(flying.drawn.hidden).toBe(true);
  });
  it("shows a controller's mouse at once, though the view holds none; the browser's own as it moves", () => {
    const t = hand(true);
    const X = { pressed: true, down: true, pad: true };
    t.beat(true, { key: X });
    t.beat(true, { key: { ...X, pressed: false } }, 20);
    expect([t.drawn.hidden, t.classes.has('own'), t.at().map(Math.round)]).toEqual([false, true, [800, 450]]);
    t.beat(true, { key: { ...X, pressed: false }, ask: { ...ASKS, turn: -1 } }, 6);
    // (Some 70 px, less what the view has followed it.)
    expect(t.at()[0]).toBeGreaterThan(855);
    expect(t.at()[0]).toBeLessThan(870);
    t.fire('pointermove', { clientX: 300, clientY: 200 });
    expect([t.classes.has('own'), t.at()]).toEqual([false, [300, 200]]);
  });
});

describe('what of the page is under the drawn mouse', () => {
  afterEach(() => void (vi.unstubAllGlobals(), vi.useRealTimers()));
  type El = { name: string; tagName: string; type?: string; title: string; in: El | null; marked: boolean; clicks: number; focused: number; scrollTop: number; scrollHeight: number; clientHeight: number };
  /** A page: the view in its stage; a book with a bar, a search, a list of two addresses; a button in the corner. `under` is what is under the mouse. */
  function pageOf() {
    const el = (name: string, tagName: string, inside: El | null, more: Partial<El> = {}): El => {
      const e: El = { name, tagName, title: '', in: inside, marked: false, clicks: 0, focused: 0, scrollTop: 0, scrollHeight: 2000, clientHeight: 500, ...more };
      const up = (is: (e: El) => boolean) => {
        for (let at: El | null = e; at; at = at.in) if (is(at)) return at;
        return null;
      };
      return Object.assign(e, {
        contains: (other: El) => {
          for (let at: El | null = other; at; at = at.in) if (at === e) return true;
          return false;
        },
        closest: (of: string) => up((at) => (of.startsWith('.') ? at.name === of.slice(1) : of.split(', ').includes(at.tagName.toLowerCase()))),
        querySelector: () => list,
        setAttribute: () => void (e.marked = true),
        removeAttribute: () => void (e.marked = false),
        click: () => void e.clicks++,
        focus: () => (e.focused++, on.get('focusin')!({ target: e })),
      });
    };
    const on = new Map<string, (e: object) => void>();
    const once: (() => void)[] = [];
    const listens = {
      addEventListener: (k: string, f: (e?: object) => void, how?: { once?: boolean }) => (typeof how === 'object' && how.once ? once.push(f) : on.set(k, f)),
      removeEventListener: () => undefined,
    };
    const stage = el('stage', 'DIV', null);
    const view = Object.assign(el('view', 'CANVAS', stage), listens, { getBoundingClientRect: () => ({ left: 10, top: 20 }) });
    const book = el('addressBook', 'DIV', null);
    const search = el('addressSearch', 'INPUT', book, { type: 'search' });
    const list = el('planetList', 'UL', book);
    const [chulak, abydos] = ['Chulak', 'Abydos'].map((title) => el('abEntry', 'BUTTON', list, { title }));
    const menu = el('camera-menu-open', 'BUTTON', null);
    const doc = { pointerLockElement: view as object | null, exitPointerLock: () => void (doc.pointerLockElement = null), hasFocus: () => here, elementFromPoint: (x: number, y: number) => ((asked = [x, y]), under) };
    let [under, here, asked, taken]: [El | null, boolean, number[], number] = [view, true, [], 0];
    vi.stubGlobal('window', listens);
    vi.stubGlobal('document', doc);
    const page = new OnPage(view as unknown as HTMLElement, stage as unknown as HTMLElement, () => void taken++);
    return { page, doc, view, book, search, list, chulak: chulak!, abydos: abydos!, inName: el('abName', 'SPAN', chulak!), menu, on: (e: El | null) => (under = e), leaveWindow: (is: boolean) => (here = !is), fire: (k: string, e: object = {}) => on.get(k)!(e), done: () => once.splice(0).forEach((f) => f()), asked: () => asked, taken: () => taken };
  }
  const AT = { x: 100, y: 300 };

  it('is found where the mouse is on the page, marked as pointed at, its words given; the view is none of it', () => {
    const t = pageOf();
    expect(t.page.over(AT, 0.016, 0)).toBeNull();
    expect(t.asked()).toEqual([110, 320]);
    expect(t.page.press(AT)).toBe(false);
    t.on(t.inName);
    expect(t.page.over(AT, 0.016, 0)).toEqual({ hand: true, name: 'Chulak' });
    expect([t.chulak.marked, t.page.press(AT), t.chulak.clicks]).toEqual([true, true, 1]);
    t.on(t.abydos);
    t.page.over(AT, 0.016, 0);
    expect([t.chulak.marked, t.abydos.marked]).toEqual([false, true]);
    // (Between two of them: on the book all the same, nothing pressed behind it.)
    t.on(t.list);
    expect([t.page.over(AT, 0.016, 0), t.page.press(AT), t.abydos.marked]).toEqual([{ hand: false, name: '' }, true, false]);
    t.on(t.menu);
    t.page.over(AT, 0.016, 0);
    expect(t.page.press(AT) && t.menu.clicks).toBe(1);
    expect(t.page.over(null, 0.016, 0)).toBeNull();
    expect(t.menu.marked).toBe(false);
  });
  it('scrolls the list softly where the wheel asks, from anywhere on the book, to its ends and no further; not off the book', () => {
    const t = pageOf();
    const beats = (n: number, trigger = 0) => {
      const seen: number[] = [];
      for (let i = 0; i < n; i++) (t.page.over(AT, 1 / 60, trigger), seen.push(t.list.scrollTop));
      return seen;
    };
    t.fire('wheel', { deltaY: 100, deltaMode: 0 });
    expect(beats(10).at(-1)).toBe(0);
    t.on(t.book);
    beats(1);
    t.fire('wheel', { deltaY: 100, deltaMode: 0 });
    t.fire('wheel', { deltaY: 100, deltaMode: 0 });
    const way = beats(40);
    expect(way[0]).toBeGreaterThan(10);
    expect(way[0]).toBeLessThan(80);
    expect(way.every((v, i) => i === 0 || v >= way[i - 1]!)).toBe(true);
    expect(way.at(-1)).toBe(200);
    // (Firefox counts in lines.)
    t.fire('wheel', { deltaY: 3, deltaMode: 1 });
    expect(beats(40).at(-1)).toBeGreaterThan(280);
    t.fire('wheel', { deltaY: 9000, deltaMode: 0 });
    expect(beats(60).at(-1)).toBe(1500);
    t.fire('wheel', { deltaY: -9000, deltaMode: 0 });
    expect(beats(60).at(-1)).toBe(0);
    // A controller's trigger, for as long as it is held.
    expect(beats(60, 1).at(-1)).toBeGreaterThan(800);
    t.on(t.view);
    const was = t.list.scrollTop;
    expect(beats(30, 1).at(-1)).toBe(was);
  });
  it("gives the browser's mouse back to write in its search, and takes it again once that is left", () => {
    vi.useFakeTimers();
    const t = pageOf();
    t.on(t.search);
    expect([t.page.press(AT), t.search.focused, t.search.clicks, t.doc.pointerLockElement]).toEqual([true, 1, 0, null]);
    // Still written in: the browser's window left and come back to.
    t.leaveWindow(true);
    t.fire('focusout', { relatedTarget: null });
    expect(t.taken()).toBe(0);
    t.leaveWindow(false);
    // Left with Esc: at once.
    t.fire('focusout', { relatedTarget: null });
    expect(t.taken()).toBe(1);
    t.fire('focusout', { relatedTarget: null });
    expect(t.taken()).toBe(1);
    // Left by a click: once it is over, so that what is clicked gets all of it.
    t.doc.pointerLockElement = t.view;
    t.page.press(AT);
    t.fire('pointerdown');
    t.fire('focusout', { relatedTarget: t.chulak });
    vi.runAllTimers();
    expect(t.taken()).toBe(1);
    t.fire('pointerup');
    t.done();
    expect(t.taken()).toBe(1);
    vi.runAllTimers();
    expect(t.taken()).toBe(2);
    // The mouse the browser's already, as over the dial: nothing to take again.
    t.doc.pointerLockElement = null;
    t.page.press(AT);
    t.fire('focusout', { relatedTarget: null });
    expect(t.taken()).toBe(2);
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
