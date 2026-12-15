// Going to another world in Play in 3D (the owner's request, 2026-12-12; docs/WORMHOLE_PLAN.md): the wormhole one travels through hides the world there as it loads.
// A world is worked out once, as its page opens (planet.ts, globe.ts): another is another page. So that nothing is seen of that, it opens in a frame inside this one, under
// the tunnel, which is drawn over the whole window by a thread of its own (voyageRun.ts): it never stops while the world there is made. The page one first
// opened stays round them all: its own world is taken down as one leaves it, and from one trip to the next the frame under the tunnel is
// another. The world there says how far it is, then that it is ready; the tunnel ends, and one is let walk out of its gate.
import type { GlyphId } from '@stargate/shared';
import { audio } from '../../lib/audio.ts';
import { cueSound } from '../../lib/sounds.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { seedOf } from '../../lib/wormhole/trip.ts';
import type { FromVoyage, Size, ToVoyage } from './voyageRun.ts';
import { VoyageRun } from './voyageRun.ts';

/** What one keeps from a world to the next, as its page has it (CameraTrial.tsx). */
export type Handed = Readonly<Record<string, unknown>>;
export type Departure = {
  /** The gate one leaves from, its address and point of origin; the address of the one there, its world's seed. */
  from: { address: string; poo: GlyphId };
  to: string;
  seed: number;
  /** How far aside of the gate's middle one went in, m, to one's right: one comes out as far (the owner's rule, 2026-12-07). */
  aside: number;
  handed: Handed;
  /** The sound as it is heard (0 to 1); the player's frame rate. */
  volume: number;
  fps: number | null;
};
/**
 * The ship nearing another planet (docs/real-sky-plan/10 phase 8): its page's address, what one keeps (the ship where it is among them), the gate one
 * comes from, as a trip's.
 */
export type Approach = { url: string; handed: Handed; from: Departure['from'] };
/**
 * The ship as the world one leaves has it, for the world ahead to draw the same: where it is from that planet's middle and its ways, in the system's axes;
 * how fast it goes (m/s), at what pace it is set to (m/s), its Supercruise if in it, its view's width (degrees); how far it is, in that planet's radii;
 * the puddle jumper flown there, all of it as it is (CameraTrial.tsx JumperHanded, docs/jumper-plan/12 phase 3), if it is the ship.
 */
export type Following = {
  at: V3;
  ahead: V3;
  up: V3;
  flies: number;
  pace: number;
  cruise: { speed: number; throttle: number } | null;
  wide: number;
  near: number;
  /** Where it goes over, in the world ahead's radii (SWAP_AT, a planet's; a big moon's, its sphere: docs/real-sky-plan/11 phase 5; 0, not yet). */
  over?: number;
  /** How open the eye is there (its exposure times its adaptation, glSky360.ts): the world ahead's held so till it takes the ship, then easing to its own. */
  seen?: number;
  jumper?: Handed;
};
type V3 = readonly [number, number, number];
/** The world ahead takes the ship within so many of its radii: its own page draws it there as a disc, as the sky draws the others (space.ts HOME_DISC). */
export const SWAP_AT = 240;
/** The world one leaves fades under the one ahead so fast, ms: both drawing the same. */
const SWAP_FADE = 400;
/** (`leaving`: how the world one leaves is taken down; the world ahead's own page sets the host's `leave` to its own as it opens.) */
type Ahead = { url: string; frame: HTMLIFrameElement; ready: boolean; eye: Following | null; swapping: boolean; out: boolean; outs: (() => void)[]; leaving: (() => void) | null };
/** The end of a trip, for the world there: through a gate, or by ship (`by`: none comes out of a gate; `follow`, the ship as the world one leaves has it, till it goes over). */
export type Arrival = Pick<Departure, 'from' | 'aside' | 'handed'> & {
  by?: 'ship';
  follow?(): Following | null;
  /** It should still take that long to be there, s; it is. */
  expect(seconds: number): void;
  ready(): void;
  /** Called as one is let out of its gate (at once, if one is): the tunnel's white begins to go. */
  onOut(f: () => void): void;
};

/**
 * An arrival by ship held in memory (docs/ONE_SYSTEM_PLAN.md phase 3): the world ahead placed in the page's stead, in place, the page made again over
 * it as one arriving by ship is, from what it was handed and the ship as it was the beat it went over (`follow`, till it is let out); let out once
 * the page has placed the ship so (`goOut`), as a page made ahead is once it has taken the ship.
 */
export type InPlace = Arrival & { goOut(): void };
export function arrivalInPlace(from: Departure['from'], handed: Handed, following: Following): InPlace {
  let out = false;
  const outs: (() => void)[] = [];
  return {
    from,
    aside: 0,
    handed,
    by: 'ship',
    follow: () => (out ? null : following),
    expect: () => undefined,
    ready: () => undefined,
    onOut: (f) => void (out ? f() : outs.push(f)),
    goOut() {
      if (out) return;
      out = true;
      for (const f of outs.splice(0)) f();
    },
  };
}

/** How long a world is expected to take before it says, s: one whose programs the browser has (worldBlock.ts: any, once it has had one). */
const EXPECTED = 8;
/** However slow a world is, it is waited for while it says how far it is (several times a second): with no word of it for so long, ms, one arrives at whatever it shows. */
const PATIENCE = 60_000;
/** As many real pixels as the tunnel is drawn with at most. */
const PIXELS = 2560 * 1440;
/** The trip's first picture comes so long after one's last view is given to it, ms (0 to 60 measured). */
const BEGINS = 30;
/** The page turns white as one touches the surface: so much at once, all of it so long after, ms. */
const WHITE = { at: 0.45, all: 60 } as const;

/** What of an address is about a place on a world: not for the next one. */
const PLACES = ['at', 'x', 'z', 'turn', 'fly', 'tilt', 'moon', 'planet', 'phase', 'away', 'back', 'body', 'land', 'hour', 'day', 'dial', 'view', 'fov', 'shot', 'aloft', 'orbit', 'pitch', 'aim', 'near', 'still', 'eye'];

/** The address of a world's page, from this one's. */
export function worldUrl(here: string, seed: number): string {
  const url = new URL(here);
  for (const p of PLACES) url.searchParams.delete(p);
  url.searchParams.set('seed', String(seed));
  return url.href;
}

/**
 * Coming out of the gate there (the owner, 2026-12-13: "remove the autowalk when getting out of the arrival gate. just make it move forward through the event horizon and
 * stop it right in front, the player needs to gain back control as soon as possible after exiting the gate"; one walked on for 2.2 s): one begins so far before its
 * middle, m, half in its event horizon, and steps on out of it by oneself, stopping right in front of it, so far, m, or after so long at most, s (something in the way).
 */
export const STEPS_OUT = { from: 0.3, stops: 1.1, most: 1.2 } as const;
/** Whether one still steps out by oneself: `out`, how far before the gate's middle one is, m; `since`, since when, s; `asks`, whether the player asks to go anywhere (it ends it at once). */
export function stepsOut(out: number, since: number, asks: boolean): boolean {
  return !asks && out < STEPS_OUT.stops && since <= STEPS_OUT.most;
}

/** The tunnel's size on a window: no more real pixels than PIXELS. */
export function tunnelSize(width: number, height: number, ratio: number): Size {
  const dpr = Math.min(2, ratio || 1, Math.sqrt(PIXELS / Math.max(1, width * height)));
  return { width: Math.max(2, Math.round(width * dpr)), height: Math.max(2, Math.round(height * dpr)), dpr };
}

class Voyages {
  /** Takes the world one is on down, as one leaves it: its page's own way (cameraMain.tsx). */
  leave: (() => void) | null = null;
  arrival: Arrival | null = null;
  private canvas: HTMLCanvasElement | null = null;
  private white: HTMLElement | null = null;
  /** The world ahead, made as the ship nears it. */
  private ahead: Ahead | null = null;
  private post: ((m: ToVoyage, transfer?: Transferable[]) => void) | null = null;
  /** Whether it can draw: not known yet, or never will. */
  private draws: boolean | null = null;
  private frame: HTMLIFrameElement | null = null;
  private heard: ((m: FromVoyage) => void) | null = null;
  private leaves: (() => void) | null = null;
  private going = false;

  /** The tunnel made ready, its programs compiled, long before one steps in: as the first world is. */
  prepare(): void {
    if (this.canvas) return;
    this.white = document.createElement('div');
    this.white.className = 'voyage-white';
    this.white.hidden = true;
    document.body.append(this.white);
    const canvas = document.createElement('canvas');
    canvas.className = 'voyage';
    canvas.hidden = true;
    canvas.setAttribute('aria-hidden', 'true');
    document.body.append(canvas);
    this.canvas = canvas;
    const hear = (m: FromVoyage) => {
      if (m.kind === 'can') this.draws = m.draws;
      else this.heard?.(m);
    };
    if (typeof canvas.transferControlToOffscreen === 'function' && typeof Worker !== 'undefined') {
      const worker = new Worker(new URL('./voyageWorker.ts', import.meta.url), { type: 'module' });
      worker.onmessage = (e: MessageEvent<FromVoyage>) => hear(e.data);
      worker.onerror = () => (this.draws = false);
      this.post = (m, transfer = []) => worker.postMessage(m, transfer);
      const off = canvas.transferControlToOffscreen();
      this.post({ kind: 'canvas', canvas: off }, [off]);
    } else {
      // (A browser that can't draw from a worker: from the page, as smooth as it lets it be.)
      const run = new VoyageRun(hear);
      this.post = (m) => run.take(m);
      this.post({ kind: 'canvas', canvas });
    }
    window.addEventListener('resize', () => this.going && this.post?.({ kind: 'size', size: this.size }));
  }

  private get size(): Size {
    return tunnelSize(window.innerWidth, window.innerHeight, window.devicePixelRatio);
  }

  /** Where the gate that opens leads, from this one: its trip worked out meanwhile. */
  aim(from: string, to: string): void {
    this.prepare();
    if (this.going) return;
    this.post!({ kind: 'aim', ...this.aimed(from, to) });
    this.ready(from, to);
  }
  /** What is heard of the trip made ready (nothing, where the page has no sound yet). */
  private ready(from: string, to: string): void {
    audio.tunnel()?.aim({ seed: seedOf(from, to), calm: this.aimed(from, to).calm });
  }
  private aimed(from: string, to: string) {
    return { from, to, expected: EXPECTED, calm: matchMedia('(prefers-reduced-motion: reduce)').matches };
  }

  /**
   * The page turned white from this very moment, over the world one is still moving in, till the tunnel is over it, white too at first: whatever that one
   * waits for is never seen.
   */
  private whiten(): void {
    const { style } = this.white!;
    this.white!.hidden = false;
    style.opacity = String(WHITE.at);
    const since = performance.now();
    const stop = onBeat(() => {
      const t = Math.min(1, (performance.now() - since) / WHITE.all);
      style.opacity = String(WHITE.at + (1 - WHITE.at) * t);
      if (t === 1) stop();
    }, 'voyage');
  }

  /** Through a gate to another world, at the very moment one touches its surface; `picture` next: one's last view, as soon as it is taken. */
  depart(d: Departure): void {
    if (this.going) return;
    this.abandon();
    this.prepare();
    const url = worldUrl(location.href, d.seed);
    // (No tunnel where it can't be drawn: that world's page, as it loads.)
    if (this.draws === false) return location.assign(url);
    this.going = true;
    this.whiten();
    const canvas = this.canvas!;
    canvas.hidden = false;
    audio.setVolume(d.volume);
    audio.play(cueSound('travelWormhole'));
    this.ready(d.from.address, d.to);
    const post = this.post!;
    let patience: ReturnType<typeof setTimeout> | undefined;
    const waits = () => {
      clearTimeout(patience);
      patience = setTimeout(() => post({ kind: 'ready' }), PATIENCE);
    };
    waits();
    let out = false;
    const outs: (() => void)[] = [];
    const arrival: Arrival = {
      // (Copies, or the page one leaves would be kept whole for them.)
      from: { address: d.from.address, poo: d.from.poo },
      aside: d.aside,
      handed: JSON.parse(JSON.stringify(d.handed)) as Handed,
      expect: (seconds) => {
        waits();
        post({ kind: 'expect', seconds });
      },
      ready: () => {
        clearTimeout(patience);
        post({ kind: 'ready' });
      },
      onOut: (f) => void (out ? f() : outs.push(f)),
    };
    // (The world one leaves goes once the tunnel hides it and one's last view of it is taken.)
    let left = 2;
    this.leaves = () => {
      if (--left > 0) return;
      this.leaves = null;
      this.world(url);
      this.arrival = arrival;
    };
    this.heard = (m) => {
      if (m.kind === 'hidden') this.leaves?.();
      else if (m.kind === 'heard') {
        const tunnel = audio.tunnel();
        const at = audio.clockAt(m.when);
        // (Begun by the page as one's last view was given, unless none came.)
        if (tunnel?.playing) tunnel.at(m.at, at, m.leans);
        else if (m.white === null) tunnel?.play(m.at, at);
        tunnel?.closingIn(m.first, m.closes);
        if (m.white !== null) tunnel?.comes(m.white);
      } else if (m.kind === 'white') this.white!.hidden = true;
      else if (m.kind === 'out') {
        // (A page opened again opens the world one is on.)
        history.replaceState(null, '', url);
        this.frame?.contentWindow?.focus();
        out = true;
        for (const f of outs) f();
      } else if (m.kind === 'over') {
        clearTimeout(patience);
        canvas.hidden = true;
        audio.tunnel()?.over();
        this.heard = null;
        this.going = false;
      }
    };
    post({ kind: 'go', ...this.aimed(d.from.address, d.to), size: this.size, fps: d.fps });
  }

  /**
   * The world ahead, as the ship nears another planet (docs/real-sky-plan/10 phase 8): its page made in a frame of this page, unseen, drawing from the start
   * what the ship sees (`follow`); the same address again changes nothing, another gives the first up.
   */
  approach(d: Approach): void {
    if (this.going || this.ahead?.url === d.url) return;
    this.abandon();
    const frame = document.createElement('iframe');
    frame.className = 'voyage-world voyage-ahead';
    frame.title = 'Play in 3D';
    frame.tabIndex = -1;
    const ahead: Ahead = { url: d.url, frame, ready: false, eye: null, swapping: false, out: false, outs: [], leaving: this.leave };
    this.ahead = ahead;
    // (Read by its page as it opens.)
    this.arrival = {
      by: 'ship',
      from: { address: d.from.address, poo: d.from.poo },
      aside: 0,
      handed: JSON.parse(JSON.stringify(d.handed)) as Handed,
      expect: () => undefined,
      ready: () => void (ahead.ready = true),
      onOut: (f) => void (ahead.out ? f() : ahead.outs.push(f)),
      follow: () => (ahead.out ? null : ahead.eye),
    };
    frame.src = d.url;
    document.body.append(frame);
  }
  /** The ship as it is now, each beat of the world one leaves: once the world ahead is there and the ship where it goes over (`over`), it goes over. */
  follow(eye: Following): void {
    const a = this.ahead;
    if (!a || a.swapping) return;
    a.eye = eye;
    if (a.ready && eye.near < (eye.over ?? SWAP_AT)) this.swap(a);
  }
  /** The world ahead given up (the ship turned away from it): its frame let go. */
  abandon(): void {
    const a = this.ahead;
    if (!a || a.swapping) return;
    // (Its page taken down, its graphics card's memory given back, if it had opened; the world one is on's own again.)
    if (this.leave !== a.leaving) this.leave?.();
    this.leave = a.leaving;
    a.frame.remove();
    this.ahead = null;
  }
  /** Over to the world ahead: it shows over the one left, both drawing the same; that one taken down, the ship flies on from it where it is. */
  private swap(a: Ahead): void {
    a.swapping = true;
    const since = performance.now();
    const stop = onBeat(() => {
      const t = Math.min(1, (performance.now() - since) / SWAP_FADE);
      a.frame.style.opacity = String(t);
      if (t < 1) return;
      stop();
      // (The world one leaves taken down; the one ahead's own takedown, which its page set as it opened, the one to call next.)
      a.leaving?.();
      this.frame?.remove();
      this.frame = a.frame;
      a.frame.classList.remove('voyage-ahead');
      a.frame.style.opacity = '';
      a.frame.tabIndex = 0;
      this.ahead = null;
      // (A page opened again opens the world one is on.)
      history.replaceState(null, '', a.url);
      a.frame.contentWindow?.focus();
      a.out = true;
      for (const f of a.outs) f();
    }, 'voyage');
  }

  /** One's last view of the world one leaves (none could be taken: null). */
  picture(picture: ImageBitmap | null): void {
    if (!this.leaves) return picture?.close();
    this.post!({ kind: 'picture', picture }, picture ? [picture] : []);
    // (Heard from now on: the page is about to be busy with the world one leaves, and would begin it late.)
    audio.tunnel()?.play(0, audio.clockAt(performance.timeOrigin + performance.now() + BEGINS));
    this.leaves();
  }

  /** The world one leaves taken down, the one there opened in its place. */
  private world(url: string): void {
    this.leave?.();
    this.leave = null;
    this.frame?.remove();
    const frame = document.createElement('iframe');
    frame.className = 'voyage-world';
    frame.title = 'Play in 3D';
    frame.src = url;
    document.body.append(frame);
    this.frame = frame;
    // (The keys go to it from now on, though nobody moves before the tunnel ends.)
    frame.addEventListener('load', () => frame.contentWindow?.focus());
  }
}

declare global {
  interface Window {
    stargateVoyages?: Voyages;
  }
}

/** Whoever makes the trips for this page: the page round it, if it is one's world at the end of one, else itself. */
export function voyages(): Voyages {
  try {
    const round = window.parent !== window ? window.parent.stargateVoyages : undefined;
    if (round) return round;
  } catch {
    // (Another site's page round it: none of ours.)
  }
  return (window.stargateVoyages ??= new Voyages());
}

/** The trip this page is the end of, if any: taken once, as it opens. */
export function arrivalHere(): Arrival | null {
  if (window.parent === window) return null;
  const host = voyages();
  return host === window.stargateVoyages ? null : host.arrival;
}
