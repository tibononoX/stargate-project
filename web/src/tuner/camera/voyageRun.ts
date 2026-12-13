// The wormhole drawn while a world loads (voyage.ts; docs/WORMHOLE_PLAN.md): what its worker runs (voyageWorker.ts), so that nothing the page does holds it up, or
// the page itself where a worker can't draw. Told what to do by messages, it says how far it is by others.
import { chart } from '../../lib/galaxy/atlas.ts';
import { fromLetters, placeOf, wormholeWay, type System } from '../../lib/galaxy/system.ts';
import { onBeat, setFrameLimit } from '../../lib/frameClock.ts';
import { WormholeRenderer } from '../../lib/wormhole/glWormhole.ts';
import { Trip, WORMHOLE, seedOf, type TripEnds } from '../../lib/wormhole/trip.ts';

export type Size = { width: number; height: number; dpr: number };
export type Aim = { from: string; to: string; expected: number; calm: boolean };
export type ToVoyage =
  /** Where it draws: its programs compile from then on. */
  | { kind: 'canvas'; canvas: OffscreenCanvas | HTMLCanvasElement }
  /** A gate opens from an address to another: the trip worked out, before one steps in. How long the world there should take, s; less motion. */
  | ({ kind: 'aim' } & Aim)
  /** Stepping in: all white from that moment; the player's frame rate. */
  | ({ kind: 'go'; size: Size; fps: number | null } & Aim)
  /** One's last view, as soon as it is taken (none: null): it goes from there. */
  | { kind: 'picture'; picture: ImageBitmap | null }
  | { kind: 'size'; size: Size }
  /** The world there should still take that long, s; is there. */
  | { kind: 'expect'; seconds: number }
  | { kind: 'ready' };
export type FromVoyage =
  /** It can draw, or never will. */
  | { kind: 'can'; draws: boolean }
  /** All of the view is hidden, by white; the tunnel's end is all white; the world there shows through it, more and more; nothing of it is left. */
  | { kind: 'hidden' | 'white' | 'out' | 'over'; frames?: number[] }
  /**
   * For its sound (lib/wormhole/tunnelSound.ts), several times a second: the trip's moment `at`, s, drawn at `when` (ms, on the computer's clock), how far to a side its tunnel goes off,
   * when all turns white at its end once that is known.
   */
  | { kind: 'heard'; at: number; when: number; leans: number; white: number | null; first: number | null; closes: number | null };

/** Never more than that between two steps of the trip, s. */
const STEP = 1 / 60;
/** One's last view is waited for, all white, so long at most, ms. */
const WAITS = 400;
/** Where it is in the trip is said so often for its sound, ms. */
const SAYS = 150;

export class VoyageRun {
  private renderer: WormholeRenderer | null = null;
  private system: System | null = null;
  private trip: Trip | null = null;
  private aimed: { at: string; trip: Trip } | null = null;
  /** One's last view is there, or none will come. */
  private pictured = false;
  private size: Size = { width: 2, height: 2, dpr: 1 };
  private stop: (() => void) | null = null;
  private told: TripEnds | 'entering' | 'hidden' = 'entering';
  private frames: number[] = [];

  constructor(private readonly say: (m: FromVoyage) => void) {}

  take(m: ToVoyage): void {
    switch (m.kind) {
      case 'canvas':
        try {
          this.renderer = new WormholeRenderer(m.canvas);
        } catch {
          return this.say({ kind: 'can', draws: false });
        }
        this.system = chart().system;
        return this.waits();
      case 'aim':
        this.aimed = this.aimAt(m);
        return;
      case 'go': {
        if (!this.renderer) return;
        setFrameLimit(m.fps);
        this.size = m.size;
        // (White before anything else: then what wasn't ready.)
        this.renderer.white(m.size.width, m.size.height);
        this.renderer.setPicture(null);
        this.pictured = false;
        this.told = 'entering';
        this.frames = [];
        this.trip = this.aimAt(m).trip;
        this.aimed = null;
        this.run();
        return;
      }
      case 'picture':
        if (this.trip) this.renderer?.setPicture(m.picture);
        m.picture?.close();
        this.pictured = true;
        return;
      case 'size':
        this.size = m.size;
        return;
      case 'expect':
        return this.trip?.expect(m.seconds);
      case 'ready':
        return this.trip?.ready();
    }
  }

  /** The trip between two gates, the one worked out already if it is that one. */
  private aimAt({ from, to, expected, calm }: Aim): { at: string; trip: Trip } {
    const at = `${from}>${to}>${calm}`;
    if (this.aimed?.at === at) return this.aimed;
    const system = (this.system ??= chart().system);
    const { way } = wormholeWay(system, placeOf(system, fromLetters(from)), fromLetters(to));
    return { at, trip: new Trip(way, seedOf(from, to), expected, WORMHOLE, calm) };
  }

  /** Its programs on their way: said once they are there. */
  private waits(): void {
    const r = this.renderer!;
    if (r.ready || r.failed) return this.say({ kind: 'can', draws: !r.failed });
    setTimeout(() => this.waits(), 30);
  }

  private run(): void {
    this.stop?.();
    let last = 0;
    let first = 0;
    let said = -Infinity;
    let ends = false;
    this.stop = onBeat((now) => {
      const { trip, renderer } = this;
      if (!trip || !renderer) return;
      first ||= now;
      if (!last && (!renderer.ready || (!this.pictured && now - first < WAITS))) {
        renderer.white(this.size.width, this.size.height);
        if (this.told === 'entering') this.tell('hidden');
        return;
      }
      const dt = last ? Math.min(0.25, (now - last) / 1000) : 0;
      if (last) this.frames.push(Math.round((now - last) * 10) / 10);
      last = now;
      for (let left = dt; left > 1e-6; left -= STEP) trip.step(Math.min(STEP, left));
      renderer.draw(trip.view(Math.min(0.05, dt)), WORMHOLE, this.size.width, this.size.height, this.size.dpr);
      // (At once as the world is there: its end is to be heard from then on.)
      if (now - said > SAYS || (!ends && trip.readyAt !== null)) {
        [said, ends] = [now, trip.readyAt !== null];
        this.say({ kind: 'heard', at: trip.time, when: performance.timeOrigin + now, leans: trip.leans, white: trip.whiteFrom, ...trip.slitHeard });
      }
      if (this.told === 'entering') this.tell('hidden');
      else if (this.told === 'hidden' && trip.state !== 'going') this.tell('white');
      else if (this.told === 'white' && trip.state === 'out') this.tell('out');
      else if (this.told === 'out' && trip.over) {
        this.stop?.();
        [this.stop, this.trip] = [null, null];
        this.renderer?.setPicture(null);
        this.say({ kind: 'over', frames: this.frames });
      }
    }, 'wormhole');
  }
  private tell(what: 'hidden' | 'white' | 'out'): void {
    this.told = what;
    this.say({ kind: what });
  }
}
