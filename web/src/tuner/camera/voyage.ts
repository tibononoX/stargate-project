// Going to another world in Play in 3D (the owner's request, 2026-12-12; docs/WORMHOLE_PLAN.md): the wormhole one travels through hides the world there as it loads.
// A world is worked out once, as its page opens (planet.ts, globe.ts): another is another page. So that nothing is seen of that, it opens in a frame inside this one, under
// the tunnel, which is drawn over the whole window by a thread of its own (voyageRun.ts): it never stops while the world there is made. The page one first
// opened stays round them all: its own world is taken down as one leaves it, and from one trip to the next the frame under the tunnel is
// another. The world there says how far it is, then that it is ready; the tunnel ends, and one is let walk out of its gate.
import type { GlyphId } from '@stargate/shared';
import { audio } from '../../lib/audio.ts';
import { cueSound } from '../../lib/sounds.ts';
import type { FromVoyage, Size, ToVoyage } from './voyageRun.ts';
import { VoyageRun } from './voyageRun.ts';

/** What one keeps from a world to the next, as its page has it (CameraTrial.tsx). */
export type Handed = Readonly<Record<string, unknown>>;
export type Departure = {
  /** The gate one leaves from, its address and point of origin; the address of the one there, its world's seed. */
  from: { address: string; poo: GlyphId };
  to: string;
  seed: number;
  /** One's last view. */
  picture: ImageBitmap | null;
  /** How far aside of the gate's middle one went in, m, to one's right: one comes out as far (the owner's rule, 2026-12-07). */
  aside: number;
  handed: Handed;
  /** The sound as it is heard (0 to 1); the player's frame rate. */
  volume: number;
  fps: number | null;
};
/** The end of a trip, for the world there. */
export type Arrival = Pick<Departure, 'from' | 'aside' | 'handed'> & {
  /** It should still take that long to be there, s; it is. */
  expect(seconds: number): void;
  ready(): void;
  /** Called as one is let out of its gate (at once, if one is): the tunnel's white begins to go. */
  onOut(f: () => void): void;
};

/** How long a world is expected to take before it says, s: one whose programs the browser has (worldBlock.ts: any, once it has had one). */
const EXPECTED = 8;
/** However slow a world is, one arrives after so long, ms: at whatever it shows (why it can't be drawn, said there). */
const PATIENCE = 120_000;
/** As many real pixels as the tunnel is drawn with at most. */
const PIXELS = 2560 * 1440;

/** What of an address is about a place on a world: not for the next one. */
const PLACES = ['at', 'x', 'z', 'turn', 'fly', 'tilt', 'moon', 'hour', 'day', 'dial', 'view', 'fov', 'shot'];
/** The address of a world's page, from this one's. */
export function worldUrl(here: string, seed: number): string {
  const url = new URL(here);
  for (const p of PLACES) url.searchParams.delete(p);
  url.searchParams.set('seed', String(seed));
  return url.href;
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
  private post: ((m: ToVoyage, transfer?: Transferable[]) => void) | null = null;
  /** Whether it can draw: not known yet, or never will. */
  private draws: boolean | null = null;
  private frame: HTMLIFrameElement | null = null;
  private heard: ((m: FromVoyage) => void) | null = null;
  private going = false;

  /** The tunnel made ready, its programs compiled, before one steps in: as a gate opens. */
  prepare(): void {
    if (this.canvas) return;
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

  /** Through a gate to another world. */
  depart(d: Departure): void {
    if (this.going) return;
    this.prepare();
    const url = worldUrl(location.href, d.seed);
    // (No tunnel where it can't be drawn: that world's page, as it loads.)
    if (this.draws === false) return location.assign(url);
    this.going = true;
    const canvas = this.canvas!;
    canvas.hidden = false;
    audio.setVolume(d.volume);
    audio.play(cueSound('travelWormhole'));
    const post = this.post!;
    const patience = setTimeout(() => post({ kind: 'ready' }), PATIENCE);
    let out = false;
    const outs: (() => void)[] = [];
    const arrival: Arrival = {
      // (Copies, or the page one leaves would be kept whole for them.)
      from: { address: d.from.address, poo: d.from.poo },
      aside: d.aside,
      handed: JSON.parse(JSON.stringify(d.handed)) as Handed,
      expect: (seconds) => post({ kind: 'expect', seconds }),
      ready: () => post({ kind: 'ready' }),
      onOut: (f) => void (out ? f() : outs.push(f)),
    };
    this.heard = (m) => {
      if (m.kind === 'hidden') {
        this.world(url);
        this.arrival = arrival;
      } else if (m.kind === 'out') {
        // (A page opened again opens the world one is on.)
        history.replaceState(null, '', url);
        this.frame?.contentWindow?.focus();
        out = true;
        for (const f of outs) f();
      } else if (m.kind === 'over') {
        clearTimeout(patience);
        canvas.hidden = true;
        this.heard = null;
        this.going = false;
      }
    };
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    post({ kind: 'go', from: d.from.address, to: d.to, picture: d.picture, expected: EXPECTED, size: this.size, fps: d.fps, calm }, d.picture ? [d.picture] : []);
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
