// The wormhole drawn while a world loads (voyage.ts; docs/WORMHOLE_PLAN.md): what its worker runs (voyageWorker.ts), so that nothing the page does holds it up, or
// the page itself where a worker can't draw. Told what to do by messages, it says how far it is by others.
import { chart } from '../../lib/galaxy/atlas.ts';
import { fromLetters, placeOf, wormholeWay, type System } from '../../lib/galaxy/system.ts';
import { onBeat, setFrameLimit } from '../../lib/frameClock.ts';
import { WormholeRenderer } from '../../lib/wormhole/glWormhole.ts';
import { ENTRY, Trip, WORMHOLE, seedOf, type TripEnds } from '../../lib/wormhole/trip.ts';

export type Size = { width: number; height: number; dpr: number };
export type ToVoyage =
  /** Where it draws: its programs compile from then on. */
  | { kind: 'canvas'; canvas: OffscreenCanvas | HTMLCanvasElement }
  /** Stepping in: from a gate's address to another's, one's last view; how long the world there should take, s; the player's frame rate; less motion. */
  | { kind: 'go'; from: string; to: string; picture: ImageBitmap | null; expected: number; size: Size; fps: number | null; calm: boolean }
  | { kind: 'size'; size: Size }
  /** The world there should still take that long, s; is there. */
  | { kind: 'expect'; seconds: number }
  | { kind: 'ready' };
export type FromVoyage =
  /** It can draw, or never will. */
  | { kind: 'can'; draws: boolean }
  /** All of the view is hidden now; the tunnel's end is all white; the world there shows through it, more and more; nothing of it is left. */
  | { kind: 'hidden' | 'white' | 'out' | 'over'; frames?: number[] };

/** Never more than that between two steps of the trip, s. */
const STEP = 1 / 60;

export class VoyageRun {
  private renderer: WormholeRenderer | null = null;
  private system: System | null = null;
  private trip: Trip | null = null;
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
      case 'go': {
        if (!this.renderer) return;
        setFrameLimit(m.fps);
        this.size = m.size;
        this.renderer.setPicture(m.picture);
        m.picture?.close();
        const system = (this.system ??= chart().system);
        const { way } = wormholeWay(system, placeOf(system, fromLetters(m.from)), fromLetters(m.to));
        this.trip = new Trip(way, seedOf(m.from, m.to), m.expected, WORMHOLE, m.calm);
        this.told = 'entering';
        this.frames = [];
        this.run();
        return;
      }
      case 'size':
        this.size = m.size;
        return;
      case 'expect':
        return this.trip?.expect(m.seconds);
      case 'ready':
        return this.trip?.ready();
    }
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
    this.stop = onBeat((now) => {
      const { trip, renderer } = this;
      // (Asked for before its programs are there: it starts once they are, one's last view still on the page.)
      if (!trip || !renderer?.ready) return;
      const dt = last ? Math.min(0.25, (now - last) / 1000) : 0;
      if (last) this.frames.push(Math.round((now - last) * 10) / 10);
      last = now;
      for (let left = dt; left > 1e-6; left -= STEP) trip.step(Math.min(STEP, left));
      renderer.draw(trip.view(Math.min(0.05, dt)), WORMHOLE, this.size.width, this.size.height, this.size.dpr);
      if (this.told === 'entering' && trip.time >= ENTRY.white) this.tell('hidden');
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
