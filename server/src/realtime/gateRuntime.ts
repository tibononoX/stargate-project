// Runs the pure gate engine with a real clock: every intent and every due deadline goes through
// `step()`, and one timer is kept for the next deadline (`nextWakeAt`). Single process, in memory, like
// the old app: gates are idle again after a restart.
import {
  EMPTY_WORLD,
  gateOf,
  nextWakeAt,
  step,
  type GateEvent,
  type GateState,
  type GateWorld,
  type PlanetInfo,
  type StepContext,
  type StepResult,
  type Timings,
} from '@stargate/shared';

export type Clock = {
  now(): number;
  setTimeout(fn: () => void, ms: number): unknown;
  clearTimeout(handle: unknown): void;
};

export const realClock: Clock = {
  now: () => Date.now(),
  setTimeout: (fn, ms) => setTimeout(fn, ms),
  clearTimeout: (handle) => clearTimeout(handle as NodeJS.Timeout),
};

/** Called after every step with the world before it (to tell what changed). */
export type StepListener<A> = (result: StepResult, before: GateWorld, actor: A | undefined, now: number) => void;

const MAX_DELAY = 2_147_483_647; // setTimeout's limit (~24.8 days)

export class GateRuntime<A = unknown> {
  private world: GateWorld = EMPTY_WORLD;
  private planets: ReadonlyMap<number, PlanetInfo>;
  private timer: unknown = null;
  private stopped = false;

  constructor(
    planets: ReadonlyMap<number, PlanetInfo>,
    private readonly onStep: StepListener<A>,
    private readonly options: { clock?: Clock; timings?: Timings; findHidden?: StepContext['findHidden'] } = {},
  ) {
    this.planets = planets;
  }

  private get clock(): Clock {
    return this.options.clock ?? realClock;
  }

  now(): number {
    return this.clock.now();
  }

  apply(event: GateEvent, actor?: A): StepResult {
    const before = this.world;
    const now = this.clock.now();
    const { timings, findHidden } = this.options;
    const ctx: StepContext = { now, planets: this.planets, ...(timings ? { timings } : {}), ...(findHidden ? { findHidden } : {}) };
    const result = step(before, event, ctx);
    this.world = result.world;
    this.schedule();
    this.onStep(result, before, actor, now);
    return result;
  }

  gate(planetId: number): GateState | undefined {
    return gateOf(this.world, planetId, this.planets);
  }

  /**
   * New planets (signups) become dialable at once. A planet that gains or loses its iris (an admin's choice in the
   * planet editor) gets it at once too, open, even while its gate is busy; its room is told.
   */
  setPlanets(planets: ReadonlyMap<number, PlanetInfo>): void {
    const old = this.planets;
    this.planets = planets;
    const gates: Record<number, GateState> = { ...this.world.gates };
    const changed: number[] = [];
    for (const [id, planet] of planets) {
      const stored = gates[id];
      if (stored && (stored.iris !== null) !== planet.hasIris) {
        gates[id] = { ...stored, iris: planet.hasIris ? { closed: false, movingUntil: null } : null };
        changed.push(id);
      } else if (!stored && old.get(id) && old.get(id)!.hasIris !== planet.hasIris) {
        changed.push(id);
      }
    }
    if (changed.length === 0) return;
    const before = this.world;
    this.world = { gates };
    this.schedule();
    this.onStep({ world: this.world, cues: [], changed, outcome: { kind: 'done' } }, before, undefined, this.clock.now());
  }

  stop(): void {
    this.stopped = true;
    if (this.timer !== null) this.clock.clearTimeout(this.timer);
    this.timer = null;
  }

  private schedule(): void {
    if (this.timer !== null) this.clock.clearTimeout(this.timer);
    this.timer = null;
    if (this.stopped) return;
    const at = nextWakeAt(this.world);
    if (at === null) return;
    const delay = Math.min(MAX_DELAY, Math.max(0, at - this.clock.now()));
    this.timer = this.clock.setTimeout(() => {
      this.timer = null;
      this.apply({ type: 'tick' });
    }, delay);
  }
}
