// Going to another world in Play in 3D (src/tuner/camera/voyage.ts; docs/WORMHOLE_PLAN.md): the world one leaves taken down only once the tunnel hides it, the
// one there opened in its place under it, let go into only at the end; from one trip to the next, one frame at a time. No page here: a pretended one.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { FromVoyage, ToVoyage } from '../src/tuner/camera/voyageRun.ts';
import { STEPS_OUT, stepsOut, tunnelSize, worldUrl, type Departure } from '../src/tuner/camera/voyage.ts';
import { WALK } from '../src/lib/character/moves.ts';

/** What is heard of the tunnel (lib/wormhole/tunnelSound.ts): what it is told, in order. */
const heard = vi.hoisted(() => {
  const told: unknown[][] = [];
  const tunnel = { playing: false, aim: (a: object) => void told.push(['aim', a]), play: (...a: number[]) => void (told.push(['play', ...a]), (tunnel.playing = true)), at: (...a: number[]) => void told.push(['at', ...a]), comes: (white: number) => void told.push(['comes', white]), closingIn: (first: number | null, closes: number | null) => void ((first !== null || closes !== null) && told.push(['closingIn', first, closes])), over: () => void (told.push(['over']), (tunnel.playing = false)) };
  return { told, tunnel, there: true };
});
vi.mock('../src/lib/audio.ts', () => ({ audio: { setVolume: vi.fn(), play: vi.fn(), tunnel: () => (heard.there ? heard.tunnel : null), clockAt: (when: number) => when / 1000 } }));
vi.mock('../src/tuner/camera/voyageRun.ts', () => ({ VoyageRun: class {} }));
/** The page's beats, run by hand. */
const beats = vi.hoisted(() => new Set<() => void>());
vi.mock('../src/lib/frameClock.ts', () => ({ onBeat: (f: () => void) => (beats.add(f), () => void beats.delete(f)) }));

describe("a world's address", () => {
  it('keeps how the page was opened, not where one was on the world before', () => {
    expect(worldUrl('http://localhost:5196/camera.html?nodebug&seed=3000&x=2&z=14&turn=90&fly=200&hour=9&dial&bare', 1700000107)).toBe('http://localhost:5196/camera.html?nodebug=&seed=1700000107&bare=');
    expect(worldUrl('https://stargate.tibuntu.fr/tools/camera', 12)).toBe('https://stargate.tibuntu.fr/tools/camera?seed=12');
  });
});

describe('coming out of the gate', () => {
  it('steps on out of its event horizon by itself, stops right in front of it, and gives way to the player at once', () => {
    // Begun half in it; at a walk, a step and no more: half a second, a metre from its middle, past the body's width, nowhere near the two seconds and three metres it was.
    expect(STEPS_OUT.from).toBeLessThan(0.4);
    let [out, since]: [number, number] = [STEPS_OUT.from, 0];
    while (stepsOut(out, since, false)) [out, since] = [out + WALK / 60, since + 1 / 60];
    expect(since).toBeGreaterThan(0.3);
    expect(since).toBeLessThan(0.8);
    expect(out).toBeGreaterThan(0.8);
    expect(out).toBeLessThan(1.5);
    // Anything asked for ends it there and then; and nothing holds it on for long, whatever is in its way.
    expect(stepsOut(STEPS_OUT.from, 0.05, true)).toBe(false);
    expect(stepsOut(STEPS_OUT.from, STEPS_OUT.most + 0.01, false)).toBe(false);
    expect(STEPS_OUT.most).toBeLessThan(1.5);
  });
});

describe("the tunnel's size", () => {
  it('is the window at its own pixels, never more of them than a 1440p screen has', () => {
    expect(tunnelSize(1600, 900, 1)).toEqual({ width: 1600, height: 900, dpr: 1 });
    expect(tunnelSize(800, 600, 3)).toEqual({ width: 1600, height: 1200, dpr: 2 });
    for (const [w, h, r] of [[3840, 2160, 1], [2560, 1440, 2], [5120, 1440, 1.5]] as const) {
      const s = tunnelSize(w, h, r);
      expect(s.width * s.height).toBeLessThanOrEqual(2560 * 1440 * 1.01);
      expect(s.width / s.height).toBeCloseTo(w / h, 2);
    }
    expect(tunnelSize(0, 0, 0).width).toBeGreaterThan(0);
  });
});

/** What a trip does to the page: elements put in it and taken out of it, its worker's messages. */
function page({ worker = true } = {}) {
  type El = { tag: string; className: string; hidden: boolean; src: string; removed: boolean; listeners: Record<string, () => void>; focused: number; style: Record<string, string> };
  const made: El[] = [];
  const workers: { sent: ToVoyage[]; say: (m: FromVoyage) => void }[] = [];
  const address = { href: 'http://localhost:5196/camera.html?seed=3000&z=14', assign: vi.fn() };
  const replaced: string[] = [];
  vi.stubGlobal('document', {
    body: { append: () => undefined },
    createElement: (tag: string) => {
      const el: El & Record<string, unknown> = { tag, className: '', hidden: false, src: '', removed: false, listeners: {}, focused: 0, style: {} };
      el.setAttribute = () => undefined;
      el.remove = () => void (el.removed = true);
      el.addEventListener = (k: string, f: () => void) => void (el.listeners[k] = f);
      if (tag === 'canvas' && worker) el.transferControlToOffscreen = () => ({});
      if (tag === 'iframe') el.contentWindow = { focus: () => void el.focused++ };
      made.push(el);
      return el;
    },
  });
  vi.stubGlobal('Worker', class {
    onmessage: (e: { data: FromVoyage }) => void = () => undefined;
    constructor() {
      const sent: ToVoyage[] = [];
      workers.push({ sent, say: (data) => this.onmessage({ data }) });
      Object.assign(this, { postMessage: (m: ToVoyage) => void sent.push(m) });
    }
  });
  vi.stubGlobal('location', address);
  vi.stubGlobal('history', { replaceState: (_: unknown, __: string, url: string) => void replaced.push(url) });
  vi.stubGlobal('matchMedia', () => ({ matches: false }));
  const window = { innerWidth: 1600, innerHeight: 900, devicePixelRatio: 1, addEventListener: () => undefined } as Record<string, unknown>;
  window.parent = window;
  vi.stubGlobal('window', window);
  return { made, workers, address, replaced, window, frames: () => made.filter((e) => e.tag === 'iframe' && !e.removed), canvas: () => made.find((e) => e.tag === 'canvas')!, white: () => made.find((e) => e.className === 'voyage-white')! };
}
const departure = (seed: number): Departure => ({ from: { address: 'IBWOkT', poo: 7 }, to: 'aGOfLd', seed, aside: 0.8, handed: { wide: 35, gone: undefined }, volume: 0.5, fps: 60 });

describe('a trip', () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => {
    beats.clear();
    heard.told.length = 0;
    [heard.tunnel.playing, heard.there] = [false, true];
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.resetModules();
  });

  it('takes the world one leaves down once it is hidden, opens the one there under the tunnel, and lets one out into it at the end', async () => {
    const p = page();
    const { voyages } = await import('../src/tuner/camera/voyage.ts');
    const host = voyages();
    expect(voyages()).toBe(host);
    const left = vi.fn();
    host.leave = left;
    host.prepare();
    const { sent, say } = p.workers[0]!;
    expect(p.canvas().hidden).toBe(true);
    say({ kind: 'can', draws: true });
    // (Worked out before one steps in, as the gate opens.)
    host.aim('IBWOkT', 'aGOfLd');
    expect(sent.at(-1)).toMatchObject({ kind: 'aim', from: 'IBWOkT', to: 'aGOfLd', calm: false });
    expect(p.white().hidden).toBe(true);
    host.depart(departure(1700000107));
    // (White at once, all of it within a few pictures: one is still moving in the world under it.)
    expect(p.white().hidden).toBe(false);
    expect(Number(p.white().style.opacity)).toBeGreaterThan(0.3);
    vi.advanceTimersByTime(100);
    for (const beat of [...beats]) beat();
    expect(p.white().style.opacity).toBe('1');
    expect(beats.size).toBe(0);
    // (Over the page at once; asked for twice, one trip.)
    host.depart(departure(5));
    expect(p.canvas().hidden).toBe(false);
    expect(sent.filter((m) => m.kind === 'go')).toMatchObject([{ from: 'IBWOkT', to: 'aGOfLd', fps: 60, calm: false, size: { width: 1600, height: 900 } }]);
    expect(left).not.toHaveBeenCalled();
    expect([p.frames().length, host.arrival]).toEqual([0, null]);

    // (Hidden, but one's last view of it is still being taken: that world stays till then.)
    say({ kind: 'hidden' });
    expect(left).not.toHaveBeenCalled();
    const seen = { close: vi.fn() } as unknown as ImageBitmap;
    host.picture(seen);
    expect(sent.at(-1)).toEqual({ kind: 'picture', picture: seen });
    expect(left).toHaveBeenCalledTimes(1);
    expect(p.frames().map((f) => f.src)).toEqual(['http://localhost:5196/camera.html?seed=1700000107']);
    // (One that comes when none is waited for is let go.)
    host.picture(seen);
    expect((seen as unknown as { close: () => void }).close).toHaveBeenCalledTimes(1);
    // The world there, as its page opens: where one comes from, how far aside, what one keeps. It says how far it is.
    const arrival = host.arrival!;
    expect(arrival).toMatchObject({ from: { address: 'IBWOkT', poo: 7 }, aside: 0.8, handed: { wide: 35 } });
    const out = vi.fn();
    arrival.onOut(out);
    arrival.expect(4);
    arrival.ready();
    expect(sent.slice(-2)).toEqual([{ kind: 'expect', seconds: 4 }, { kind: 'ready' }]);
    expect(p.white().hidden).toBe(false);
    say({ kind: 'white' });
    // (The page's own white gone while the tunnel's is over it, or it would hide the world there.)
    expect(p.white().hidden).toBe(true);
    expect([out.mock.calls.length, p.replaced.length]).toEqual([0, 0]);

    say({ kind: 'out' });
    expect(out).toHaveBeenCalledTimes(1);
    // (Whatever of that page begins only now is told at once.)
    const late = vi.fn();
    arrival.onOut(late);
    expect(late).toHaveBeenCalledTimes(1);
    expect(p.replaced).toEqual(['http://localhost:5196/camera.html?seed=1700000107']);
    expect((p.frames()[0] as unknown as { focused: number }).focused).toBe(1);
    expect(p.canvas().hidden).toBe(false);
    say({ kind: 'over' });
    expect(p.canvas().hidden).toBe(true);

    // On from there: the same tunnel, another frame in place of that one, nothing more of the first page to take down.
    host.depart(departure(1700000335));
    host.picture(null);
    expect(p.frames()).toHaveLength(1);
    say({ kind: 'hidden' });
    expect(p.frames().map((f) => f.src)).toEqual(['http://localhost:5196/camera.html?seed=1700000335']);
    expect(left).toHaveBeenCalledTimes(1);
    expect(p.workers).toHaveLength(1);
    expect(host.arrival).not.toBe(arrival);
  });

  it('is heard from the very moment one is in it, before the page is busy with the world one leaves; then kept in step with its picture to its end', async () => {
    const p = page();
    const { voyages } = await import('../src/tuner/camera/voyage.ts');
    const { seedOf } = await import('../src/lib/wormhole/trip.ts');
    const host = voyages();
    host.leave = () => void heard.told.push(['left']);
    host.prepare();
    const { say } = p.workers[0]!;
    say({ kind: 'can', draws: true });
    const told = () => heard.told.map(([what]) => what);
    // (Made ready as the gate opens, for the trip its picture will make: the same bands.)
    host.aim('IBWOkT', 'aGOfLd');
    expect(heard.told).toEqual([['aim', { seed: seedOf('IBWOkT', 'aGOfLd'), calm: false }]]);
    host.depart(departure(1700000107));
    say({ kind: 'hidden' });
    host.picture(null);
    expect(told()).toEqual(['aim', 'aim', 'play', 'left']);
    expect(heard.told[2]![1]).toBe(0);
    say({ kind: 'heard', at: 1.2, when: 5000, leans: 0.4, white: null, first: null, closes: null });
    expect(heard.told.at(-1)).toEqual(['at', 1.2, 5, 0.4]);
    // (The stars closing in, as soon as their coming is sure; the tube closing round one again after them.)
    say({ kind: 'heard', at: 2.2, when: 6000, leans: 0, white: null, first: 5.6, closes: null });
    expect(heard.told.slice(-2)).toEqual([['at', 2.2, 6, 0], ['closingIn', 5.6, null]]);
    say({ kind: 'heard', at: 6, when: 9800, leans: 0, white: 8.5, first: 5.6, closes: null });
    expect(heard.told.slice(-3)).toEqual([['at', 6, 9.8, 0], ['closingIn', 5.6, null], ['comes', 8.5]]);
    for (const kind of ['white', 'out', 'over'] as const) say({ kind });
    expect(heard.told.at(-1)).toEqual(['over']);
    // (Its last heard out; told once more as it is: nothing begins again.)
    say({ kind: 'heard', at: 9, when: 12800, leans: 0, white: 8.5, first: null, closes: null });
    expect(told().filter((what) => what === 'play')).toHaveLength(1);
  });

  it('goes as well where the page has no sound, and joins in if it has one only once on the way', async () => {
    const p = page();
    const { voyages } = await import('../src/tuner/camera/voyage.ts');
    const host = voyages();
    heard.there = false;
    host.aim('IBWOkT', 'aGOfLd');
    host.depart(departure(1));
    const { say } = p.workers[0]!;
    host.picture(null);
    say({ kind: 'hidden' });
    say({ kind: 'heard', at: 1, when: 1000, leans: 0, white: null, first: null, closes: null });
    expect([heard.told.length, p.frames().length]).toEqual([0, 1]);
    heard.there = true;
    say({ kind: 'heard', at: 2, when: 2000, leans: 0, white: null, first: null, closes: null });
    expect(heard.told).toEqual([['play', 2, 2]]);
  });

  it('waits for a world as long as it says how far it is, however slow; not for one that says nothing', async () => {
    const p = page();
    const { voyages } = await import('../src/tuner/camera/voyage.ts');
    const host = voyages();
    host.depart(departure(1));
    const { sent, say } = p.workers[0]!;
    host.picture(null);
    say({ kind: 'hidden' });
    const ended = () => sent.filter((m) => m.kind === 'ready').length;
    // (Floorp: over two minutes, in a large window.)
    for (let s = 0; s < 200; s += 50) {
      vi.advanceTimersByTime(50_000);
      host.arrival!.expect(10);
    }
    expect(ended()).toBe(0);
    vi.advanceTimersByTime(61_000);
    expect(ended()).toBe(1);
  });

  it("goes without its tunnel where that can't be drawn: the world's own page", async () => {
    const p = page();
    const { voyages } = await import('../src/tuner/camera/voyage.ts');
    voyages().prepare();
    p.workers[0]!.say({ kind: 'can', draws: false });
    voyages().depart(departure(12));
    expect(p.address.assign).toHaveBeenCalledWith('http://localhost:5196/camera.html?seed=12');
    expect(p.frames()).toHaveLength(0);
  });

  it('is made by the page round it, for a world at the end of one', async () => {
    const p = page();
    const { arrivalHere, voyages } = await import('../src/tuner/camera/voyage.ts');
    // (A page of its own: no trip brought one there.)
    expect(arrivalHere()).toBeNull();
    const round = { arrival: { aside: 1 } };
    p.window.parent = { stargateVoyages: round };
    expect(voyages()).toBe(round);
    expect(arrivalHere()).toBe(round.arrival);
    // (In a frame of another site: as a page of its own.)
    p.window.parent = { get stargateVoyages(): never { throw new Error('cross-origin'); } };
    expect(arrivalHere()).toBeNull();
  });
});
