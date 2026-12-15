// The jumper's cockpit as the pilot left it, flown over to another world in place (docs/ONE_SYSTEM_PLAN.md phase 3: the page's run made again over the
// world ahead): its dimmers, his head turned, the keys held and the mouse as a stick, its nav's scroll, its HUD and its power already on. Nothing of it
// starts again mid-flight.
import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it, vi } from 'vitest';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');
const trial = () => read('../src/tuner/camera/CameraTrial.tsx');

/** A window that only keeps its listeners, to press keys on. */
function fakeWindow() {
  const on = new Map<string, Set<(e: unknown) => void>>();
  vi.stubGlobal('window', {
    addEventListener: (type: string, f: (e: unknown) => void) => void (on.get(type) ?? on.set(type, new Set()).get(type)!).add(f),
    removeEventListener: (type: string, f: (e: unknown) => void) => void on.get(type)?.delete(f),
  });
  const fire = (type: string, code: string) => {
    for (const f of on.get(type) ?? []) f({ code, repeat: false, metaKey: false, target: null, preventDefault: () => undefined });
  };
  return { press: (code: string) => fire('keydown', code), release: (code: string) => fire('keyup', code), listening: () => [...on.values()].reduce((n, s) => n + s.size, 0) };
}

describe('the jumper’s cockpit carried over to another world in place', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('keeps the keys held and the mouse as a stick from one run to the next, once, and only when passed on', async () => {
    const w = fakeWindow();
    vi.stubGlobal('navigator', { getGamepads: () => [] });
    const { FlyHand, handedOn } = await import('../src/tuner/camera/flyHand.ts');
    const before = new FlyHand();
    w.press('KeyW');
    w.press('KeyA');
    w.release('KeyA');
    before.mouse = { x: 0.4, y: -0.2 };
    before.dispose(true);
    expect(w.listening()).toBe(0);
    const after = new FlyHand(handedOn());
    expect([...after.now().keys]).toEqual(['KeyW']);
    expect(after.mouse).toEqual({ x: 0.4, y: -0.2 });
    // (Let go of later as any key is.)
    w.release('KeyW');
    expect([...after.now().keys]).toEqual([]);
    // (Taken once; a run let go of without passing it on passes nothing.)
    expect(handedOn()).toBeNull();
    after.dispose();
    expect(handedOn()).toBeNull();
    // (Its import is slow under a full run's load.)
  }, 30_000);

  it('is handed with the rest of the jumper as it goes over, and the run there starts from it', () => {
    const s = trial();
    const kind = s.slice(s.indexOf('type JumperHanded = {'), s.indexOf('\n};', s.indexOf('type JumperHanded = {')));
    for (const field of ['scroll?: number', 'close?:', 'dials?: [number, number, number]', 'looked?: Look', 'orbitMoved?: number', 'ramps?: Ramps', 'held?: { power: boolean; lights: boolean; ramp: boolean; mode: boolean; reverse: boolean }']) expect(kind).toContain(field);
    expect(s).toContain('nav: { picked: nav.picked, target: nav.target, scroll: nav.scroll, close: navClose && { ...navClose } }, dials: [...dials], looked: { ...head }, orbitMoved, ramps: { ...flyRamps }, held: { power: powerWas, lights: lightsWas, ramp: rampWas, mode: modeWas, reverse: reverseWas } };');
    for (const start of [
      'const flyHand = new FlyHand(cameShip ? handedOn() : null);',
      'let stickHanded: { x: number; y: number } | null = cameShip ? { ...flyHand.mouse } : null;',
      'else if (stickHanded) [flyHand.mouse, stickHanded] = [stickHanded, null];',
      'const dials: [number, number, number] = cameShip?.dials ? [...cameShip.dials] : [1, 1, 1];',
      'let head: Look = cameShip?.looked ?? LOOK_AHEAD;',
      'let orbitMoved = cameShip?.orbitMoved ?? -Infinity;',
      'let flyRamps = cameShip?.ramps ?? NO_RAMPS;',
      'scroll: cameShip?.nav?.scroll ?? 0,',
      '= cameShip?.nav?.close ?? null;',
      'let powerWas = cameShip?.held?.power ?? false;',
      'let lightsWas = cameShip?.held?.lights ?? false;',
      'let rampWas = cameShip?.held?.ramp ?? false;',
      'let modeWas = cameShip?.held?.mode ?? false;',
      'let reverseWas = cameShip?.held?.reverse ?? false;',
      // (Its HUD not coming on again, its power not heard coming on again.)
      'let [hudOn, hudOff, hudWasOn] = [-Infinity, -Infinity, !!cameShip?.on];',
      'const heardFrom = cameShip ?? ship;',
    ])
      expect(s).toContain(start);
    // (The run let go of passing on what is held.)
    expect(s).toContain('flyHand.dispose(true);');
  });
});
