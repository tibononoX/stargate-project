// What today's gate shows of its state and how its parts move to it (web/src/features/gate/useGateMoves.ts and what is under it: lib/gateGeometry.ts,
// lib/gateMotion.ts, features/gate/useWormhole.ts), for rust/sim/src/gating.rs to be held to (rust/sim/tests/gating.rs). `gating.jsonl`, a line an answer,
// `f` what it is of:
//   constants   the numbers of the motion and of the wormhole's disc;
//   ease        each timing at shares of its time by seeded chance;
//   tween       a value sent here and there as a CSS transition would be, turned back on its way too, and where it is at moments;
//   lock        the top chevron (lockChevron) and whether a step runs (animating) of states met on the trips, at moments by seeded chance, either way of dialling;
//   frame       a frame of a trip: the game's own machine (shared `step`) run through whole dials by a made-up clock (a DHD's address key by key, opened and
//               shut; Earth's way with its queue, its iris shut and opened; an address that leads nowhere, either way; a wormhole coming in, its iris in
//               the way; a dialling given up by the clock; one found mid-roll), a frame every 8 to 40 ms: the state, what it shows, where its parts are.
// The hooks themselves need React and the page's store (useGateMoves.ts loads lib/store.ts, which reads the browser's): the pure rules under them are
// called (lockChevron, animating, ringAngleAt, passageOf, clearOf, Tween and its timings), and their glue is written out again in `Hooks` below, each part
// named after the hook it is: useRingTransition, useServerClock (read here each frame, not every 50 ms), useWormhole (the server's gate, with WebGL2),
// useGateMoves (a gate played, none shown by hand), useGateMotion, motionAt. One thing is not as today's: a state that changes again in the very frame after
// a roll began makes today's forget that roll (its effect's cleanup cancels the frame it waited for); here the roll goes on, and how often that was met is
// printed.
import { EMPTY_WORLD, addressGlyphs, gateOf, nextWakeAt, ringAngleAt, seededRandom, step, type DialMode, type GateEvent, type GateState, type GateWorld, type PlanetInfo } from '../../../../packages/shared/src/index.ts';
import { animating, lockChevron } from '../../../../web/src/lib/gateGeometry.ts';
import { IRIS, LOCK, RING_EASE, Tween, linear } from '../../../../web/src/lib/gateMotion.ts';
import { pressedSoFar } from '../../../../web/src/lib/state.ts';
import { OPEN_AT, SHUTS, WHEN, clearOf, passageOf, type Passage, type Vortex } from '../../../../web/src/lib/vortex.ts';
import type { Out } from './out.ts';

type Way = { angle: number; durationMs: number };
type Wormhole = { passage: Passage; disc: boolean; ready: boolean; vortex: Vortex | null };
type Moves = { ring: Way; lit: number; lockLit: boolean; locking: boolean; wormhole: Wormhole | null; irisClosed: boolean };
type Motion = { ring: Tween; lockTop: Tween; lockBottom: Tween; nineTop: Tween; nineBottom: Tween; iris: Tween };

/** How often a roll's waited frame would have been cancelled today. */
let forgotten = 0;

/** The hooks' glue, a frame at a time: `t` the server's clock, `now` the frame's. */
class Hooks {
  private state: Way | null = null;
  private last: GateState['ring'] | null = null;
  private soon: Way | null = null;
  private gate: GateState | null | undefined = undefined;
  private seen: Vortex | null = null;
  private motion: Motion | null = null;
  private was: Moves | null = null;

  /** useRingTransition. */
  private ring(gate: GateState | null, t: number): Way {
    this.state ??= gate ? { angle: ringAngleAt(gate.ring, t), durationMs: 0 } : { angle: 0, durationMs: 0 };
    const changed = gate !== this.gate;
    this.gate = gate;
    if (changed && gate && this.last !== gate.ring) {
      this.last = gate.ring;
      const remaining = gate.ring.startedAt + gate.ring.durationMs - t;
      this.soon = remaining <= 0 ? null : { angle: gate.ring.to, durationMs: remaining };
      this.state = remaining <= 0 ? { angle: gate.ring.to, durationMs: 0 } : { angle: ringAngleAt(gate.ring, t), durationMs: 0 };
    } else if (this.soon) {
      if (changed) forgotten++;
      this.state = this.soon;
      this.soon = null;
    }
    return this.state;
  }
  /** useWormhole, the server's gate. */
  private wormhole(gate: GateState | null, t: number): Wormhole | null {
    this.seen = clearOf(this.seen, gate);
    const passage = passageOf(gate);
    if (!passage) return null;
    const ms = t - passage.at;
    if (passage.kind === 'closing' && ms >= SHUTS.gone) return null;
    return { passage, disc: passage.kind === 'opening' ? ms >= WHEN.white : ms < SHUTS.white, ready: passage.kind === 'opening' && gate?.phase === 'open', vortex: this.seen };
  }
  /** useGateMoves, then useGateMotion. */
  frame(gate: GateState | null, mode: DialMode, t: number, now: number): Moves {
    const ring = this.ring(gate, t);
    const lock = lockChevron(gate, mode, t);
    const shown: Moves = { ring, lit: gate?.chevrons ?? 0, lockLit: lock.lit, locking: lock.locking, wormhole: this.wormhole(gate, t), irisClosed: gate?.iris?.closed === true };
    if (!this.motion) {
      const down = (to: number) => new Tween(shown.locking ? to : 0);
      this.motion = { ring: new Tween(shown.ring.angle), lockTop: down(LOCK.top), lockBottom: down(LOCK.bottom), nineTop: down(LOCK.top), nineBottom: down(LOCK.bottom), iris: new Tween(shown.irisClosed ? IRIS.closed : 0) };
    }
    const [m, was] = [this.motion, this.was];
    if (!was || was.ring.angle !== shown.ring.angle || was.ring.durationMs !== shown.ring.durationMs) m.ring.set(shown.ring.angle, now, shown.ring.durationMs, RING_EASE);
    if (!was || was.locking !== shown.locking || was.lockLit !== shown.lockLit) {
      m.lockTop.set(shown.locking ? LOCK.top : 0, now, LOCK.ms, linear);
      m.lockBottom.set(shown.locking ? LOCK.bottom : 0, now, LOCK.ms, linear);
      const ms = shown.lockLit ? LOCK.litMs : 0;
      m.nineTop.set(shown.locking ? LOCK.top : 0, now, ms, linear);
      m.nineBottom.set(shown.locking ? LOCK.bottom : 0, now, ms, linear);
    }
    if (!was || was.irisClosed !== shown.irisClosed) m.iris.set(shown.irisClosed ? IRIS.closed : 0, now, IRIS.ms, IRIS.ease);
    this.was = shown;
    return shown;
  }
  /** motionAt. */
  at(now: number): number[] {
    const m = this.motion!;
    return [m.ring.value(now), m.lockTop.value(now), m.lockBottom.value(now), m.nineTop.value(now), m.nineBottom.value(now), m.iris.value(now)];
  }
}

const HERE = 1;
const THERE = 2;
/** Between two presses of a DHD's keys; before the red button, ms (tuner/dialler.ts). */
const PRESS = 700;
const RED = 900;
/** The frame's clock against the server's. */
const AHEAD = 1_764_999_000_000.375;

type Run = { go: (event: GateEvent) => void; on: (ms: number) => void; until: (phase: GateState['phase'], most: number) => void; gate: () => GateState };

/** A trip: `mode`, how this gate dials; `iris`, whether it has one; `late`, the page comes so long after it began, ms. */
function trip(put: (v: unknown) => void, name: string, n: number, mode: DialMode, iris: boolean, late: number, plan: (run: Run, to: PlanetInfo, here: PlanetInfo) => void): void {
  const random = seededRandom(20261220, n);
  const here: PlanetInfo = { id: HERE, address: 'bZEjKc', poo: mode === 'earth' ? 1 : 41, dialMode: mode, hasIris: iris };
  const to: PlanetInfo = { id: THERE, address: 'aGOfLd', poo: 40, dialMode: 'dhd', hasIris: false };
  const planets = new Map([[HERE, here], [THERE, to]]);
  const hooks = new Hooks();
  const from = 1_765_000_000_000 + 1000 * n;
  let world: GateWorld = EMPTY_WORLD;
  let t = from;
  /** As the page has it: told only as it changes (tuner/dialler.ts `send`). */
  let gate: GateState = gateOf(world, HERE, planets)!;
  let frames = 0;
  const locks = (g: GateState) => {
    for (let k = 0; k < 6; k++) {
      const at = g.since + (k === 0 ? 0 : 4200 * random() - 200);
      for (const m of ['dhd', 'earth'] as const) put({ f: 'lock', gate: g, mode: m, at, v: [lockChevron(g, m, at).locking, lockChevron(g, m, at).lit, animating(g, at)] });
    }
  };
  const go = (event: GateEvent) => {
    const r = step(world, event, { now: t, planets });
    world = r.world;
    if (r.changed.includes(HERE)) {
      gate = gateOf(world, HERE, planets)!;
      locks(gate);
    }
  };
  const frame = () => {
    // (No gate yet for the page's first frames, as the store has none.)
    const seen = frames++ < 3 || t - from < late ? null : gate;
    const now = t - AHEAD;
    const moves = hooks.frame(seen, mode, t, now);
    const w = moves.wormhole;
    put({
      f: 'frame', trip: name, mode, t, now, gate: seen,
      moves: { ring: [moves.ring.angle, moves.ring.durationMs], lit: moves.lit, lockLit: moves.lockLit, locking: moves.locking, irisClosed: moves.irisClosed, wormhole: w && { kind: w.passage.kind, at: w.passage.at, disc: w.disc, ready: w.ready, vortex: w.vortex && [w.vortex.at, w.vortex.clear] } },
      pose: hooks.at(now),
      animating: animating(seen, t),
      idle: (seen?.phase ?? 'idle') === 'idle' && pressedSoFar(seen, false) === 0,
    });
  };
  const on = (ms: number) => {
    const until = t + ms;
    while (t < until) {
      const next = Math.min(until, t + 8 + 32 * random());
      for (let wake = nextWakeAt(world); wake !== null && wake <= next; wake = nextWakeAt(world)) {
        t = Math.max(t, wake);
        go({ type: 'tick' });
      }
      t = next;
      frame();
    }
  };
  const until = (phase: GateState['phase'], most: number) => {
    for (const end = t + most; gate.phase !== phase && t < end; ) on(50);
    if (gate.phase !== phase) throw new Error(`${name}: never ${phase} (${gate.phase})`);
  };
  frame();
  plan({ go, on, until, gate: () => gate }, to, here);
  console.log(`${name}: ${frames} frames, ${((t - from) / 1000).toFixed(1)} s`);
}

const press = (planetId: number, glyph: number): GateEvent => ({ type: 'pressGlyph', planetId, glyph });
const red = (planetId: number): GateEvent => ({ type: 'pressActivate', planetId });
const iris = (planetId: number): GateEvent => ({ type: 'toggleIris', planetId });
/** An address no gate has. */
const NOWHERE = 'KcbZEj';

function trips(put: (v: unknown) => void): void {
  const keyed = (run: Run, address: string, poo: number) => {
    for (const glyph of [...addressGlyphs(address), poo]) {
      run.go(press(HERE, glyph));
      run.on(PRESS);
    }
  };
  trip(put, 'dhd', 0, 'dhd', false, 0, (run, to, here) => {
    run.on(400);
    keyed(run, to.address, here.poo);
    run.until('locked', 5000);
    run.on(RED);
    run.go(red(HERE));
    run.on(12_000);
    run.go(red(HERE));
    run.on(6000);
  });
  for (const [name, late] of [['earth', 0], ['earthLate', 3100]] as const)
    trip(put, name, 1, 'earth', true, late, (run, to, here) => {
      run.on(400);
      run.go({ type: 'queueGlyphs', planetId: HERE, glyphs: [...addressGlyphs(to.address), here.poo] });
      run.on(RED);
      run.go(red(HERE));
      // (It opens by itself once its address has locked.)
      run.until('open', 90_000);
      run.on(4000);
      // (Its iris shut, opened as soon as it lets, and shut again: its blades turned back on their way.)
      run.go(iris(HERE));
      run.on(2650);
      run.go(iris(HERE));
      run.on(1300);
      run.go(iris(HERE));
      run.on(2900);
      run.go(iris(HERE));
      run.on(4000);
      run.go(red(HERE));
      run.on(6000);
    });
  trip(put, 'nowhere', 2, 'dhd', false, 0, (run, _to, here) => {
    run.on(300);
    keyed(run, NOWHERE, here.poo);
    run.on(9000);
  });
  trip(put, 'earthNowhere', 3, 'earth', true, 0, (run, _to, here) => {
    run.on(300);
    run.go({ type: 'queueGlyphs', planetId: HERE, glyphs: [...addressGlyphs(NOWHERE), here.poo] });
    run.on(RED);
    run.go(red(HERE));
    run.until('failed', 90_000);
    run.on(3000);
    run.go(red(HERE));
    run.on(6000);
  });
  trip(put, 'inbound', 4, 'earth', true, 0, (run, to, here) => {
    run.on(300);
    for (const [k, glyph] of [...addressGlyphs(here.address), to.poo].entries()) {
      run.go(press(THERE, glyph));
      run.on(PRESS);
      // (Its iris shut as the other dials: in the vortex's way.)
      if (k === 4) run.go(iris(HERE));
    }
    run.on(2 * RED);
    run.go(red(THERE));
    run.on(1200);
    run.go(iris(HERE));
    run.on(10_000);
    run.go(iris(HERE));
    run.on(4000);
    run.go(red(THERE));
    run.on(6000);
  });
  trip(put, 'givenUp', 5, 'dhd', false, 0, (run, to) => {
    run.on(300);
    for (const glyph of addressGlyphs(to.address).slice(0, 3)) {
      run.go(press(HERE, glyph));
      run.on(PRESS);
    }
    run.on(33_000);
  });
  trip(put, 'stopped', 6, 'earth', false, 0, (run, to, here) => {
    run.on(300);
    run.go({ type: 'queueGlyphs', planetId: HERE, glyphs: [...addressGlyphs(to.address), here.poo] });
    run.on(RED);
    run.go(red(HERE));
    run.on(9000);
    // (Its red button as it dials by itself: told to stop.)
    run.go(red(HERE));
    run.on(12_000);
  });
}

const EASES = { linear, ring: RING_EASE, iris: IRIS.ease } as const;
type Ease = keyof typeof EASES;

function tweens(put: (v: unknown) => void): void {
  const random = seededRandom(20261220, 100);
  for (const ease of Object.keys(EASES) as Ease[]) {
    const at = [-0.5, 0, 1e-9, 0.5, 1 - 1e-9, 1, 1.5, ...Array.from({ length: 300 }, () => 1.2 * random() - 0.1)];
    put({ f: 'ease', ease, at, v: at.map((t) => EASES[ease](t)) });
  }
  for (let n = 0; n < 200; n++) {
    // (Few places to go to, so that it is often turned back to where it came from.)
    const places = [0, -60, LOCK.top, 360 * random(), 400 * random() - 200];
    const first = places[Math.floor(random() * places.length)]!;
    const tween = new Tween(first);
    let now = 5000 * random();
    const steps = Array.from({ length: 12 }, () => {
      now += random() < 0.15 ? 0 : 2500 * random();
      const [to, ms, ease] = [places[Math.floor(random() * places.length)]!, random() < 0.15 ? 0 : 100 + 3000 * random(), (['linear', 'ring', 'iris'] as const)[Math.floor(random() * 3)]!];
      const set = random() < 0.8;
      if (set) tween.set(to, now, ms, EASES[ease]);
      const at = [now, now + 1, now + 3200 * random(), now - 10];
      return { set, to, now, ms, ease, at, v: at.map((t) => [tween.value(t), tween.moving(t), tween.target]) };
    });
    put({ f: 'tween', n, first, steps });
  }
}

export function gating(out: Out): void {
  const put = out.lines('gating');
  put({ f: 'constants', lock: [LOCK.ms, LOCK.litMs, LOCK.top, LOCK.bottom], iris: [IRIS.ms, IRIS.closed], disc: [WHEN.white, SHUTS.white, SHUTS.gone], openAt: OPEN_AT });
  tweens(put);
  trips(put);
  console.log(`a roll's waited frame cancelled today, kept here: ${forgotten} times`);
}
