// The gate engine: every gate of the network, driven by player intents and the clock. Pure: no timers,
// no IO. `step(world, event, ctx)` first plays every deadline due by `ctx.now`, then applies the event,
// and returns the new world, the sounds to play (`cues`) and the gates that changed. The server calls it
// for each intent and again at `nextWakeAt(world)`; the web app only draws gate states and plays cues.
//
// The rules are the old app's (legacy/frontend/src/components/stargate/Stargate.jsx, Dhd.jsx and
// legacy/backend/src/networking/gateSync.js), run in one place instead of in every browser. Where the
// old code did something only by accident, the choice made here is written next to the code.

import { ADDRESS_LENGTH, glyphLetters, matchDestinations, type PlanetInfo } from './address.js';
import { DEGREES_PER_SLOT, glyphById, isOnDhd, ringAngle, type GlyphId } from './glyphs.js';
import { TIMINGS, type Timings } from './timings.js';

export type GatePhase =
  | 'idle'
  /** Outbound: waiting for the next glyph. Inbound: someone is dialling us, `chevrons` mirror theirs. */
  | 'dialing'
  /** Outbound: a glyph is being encoded (ring roll and chevron in EARTH mode). Ends at `until`, lights at `litAt`. */
  | 'encoding'
  /** Outbound, EARTH mode: the 7th glyph, rolling to the point of origin before the lock is checked. */
  | 'locking'
  /** Outbound: lock accepted, the lock animation runs until `until`. */
  | 'sealing'
  /** Outbound: lock refused. The red button resets the gate once `until` has passed. */
  | 'failed'
  /** Link established, waiting for the red button (outbound) or for the dialler (inbound). */
  | 'locked'
  /** The wormhole forms, its unstable vortex bursts out and is drawn back in: nobody steps through yet. */
  | 'opening'
  | 'open'
  | 'closing'
  /** `dialFail` playing before the reset. */
  | 'failing'
  /** Chevrons off, the ring rolls back to the point of origin. */
  | 'resetting';

export type Direction = 'outbound' | 'inbound';

/** The ring turns linearly from `from` to `to` (degrees) during `durationMs`. */
export interface RingMotion {
  readonly from: number;
  readonly to: number;
  readonly startedAt: number;
  readonly durationMs: number;
}

export interface IrisState {
  /** The iris's commanded position: it blocks travellers from the moment it starts closing. */
  readonly closed: boolean;
  readonly movingUntil: number | null;
}

export interface GateState {
  readonly planetId: number;
  readonly phase: GatePhase;
  readonly direction: Direction | null;
  /** When the phase started. */
  readonly since: number;
  /** End of the phase's timed part, or `null`. */
  readonly until: number | null;
  /** Idle-dialling, locked or wormhole deadline, or `null`. */
  readonly timeoutAt: number | null;
  /** Outbound: glyphs pressed so far (up to 7, the last being the point of origin). */
  readonly dialed: readonly GlyphId[];
  /** Chevrons lit, not counting the top (lock) chevron, which is lit while a link holds. */
  readonly chevrons: number;
  /** While encoding: when this glyph's chevron lights. */
  readonly litAt: number | null;
  /** Outbound: the recognised destination. Inbound: the dialling planet. */
  readonly peer: number | null;
  readonly ring: RingMotion;
  /** `null` when the gate has no iris. */
  readonly iris: IrisState | null;
  /** EARTH mode: the glyphs picked for the auto-dial (up to 7), before and while it runs. */
  readonly queued: readonly GlyphId[];
  /** EARTH mode: the auto-dial is running. */
  readonly auto: boolean;
  /** Auto-dial: when the next queued glyph is dialled. */
  readonly autoAt: number | null;
  /** The red button stopped an auto-dial: the gate fails once the glyph in progress is done. */
  readonly aborting: boolean;
}

/** Gates not in the map are idle and at rest. */
export interface GateWorld {
  readonly gates: Readonly<Record<number, GateState>>;
}

export const EMPTY_WORLD: GateWorld = { gates: {} };

export type CueName =
  | 'earthChev'
  | 'earthLock'
  | 'earthLockFail'
  | 'dhdInput'
  | 'dhdChev'
  | 'dhdLock'
  | 'dhdOpen'
  | 'gateOpen'
  | 'gateClose'
  | 'dialFail'
  | 'chevEnd'
  | 'irisOpen'
  | 'irisClose'
  | 'irisHit'
  | 'travelWormhole'
  | 'death'
  /** EARTH mode: the auto-dial starts (a UI sound). */
  | 'startAutoDial';

/**
 * A sound (or one-off effect) to play on a planet at time `at`. `n` is the chevron number for `dhdInput`
 * and `dhdChev`. `actor` cues are only for the player whose intent caused them.
 */
export interface Cue {
  readonly planetId: number;
  readonly name: CueName;
  readonly at: number;
  readonly n?: number;
  readonly audience: 'planet' | 'actor';
}

export type GateEvent =
  /** A DHD glyph: dialled at once on a DHD-mode planet, queued for the auto-dial on an EARTH-mode one. */
  | { readonly type: 'pressGlyph'; readonly planetId: number; readonly glyph: GlyphId }
  /** EARTH mode: replace the queue (an address picked in the address book, or [] to clear it). */
  | { readonly type: 'queueGlyphs'; readonly planetId: number; readonly glyphs: readonly GlyphId[] }
  /** The red button. `canCloseInbound`: the player came through this wormhole, so may close it from here. */
  | { readonly type: 'pressActivate'; readonly planetId: number; readonly canCloseInbound?: boolean }
  | { readonly type: 'toggleIris'; readonly planetId: number }
  /**
   * `behind`: into the back of the event horizon, which kills, whichever way the wormhole goes. `vortex`: caught in the
   * unstable vortex as it opens, which kills too (the owner's rules, 2026-12-07).
   */
  | { readonly type: 'enterWormhole'; readonly planetId: number; readonly behind?: boolean; readonly vortex?: boolean }
  /** Only plays due deadlines. */
  | { readonly type: 'tick' };

export type IgnoreReason =
  | 'unknown_planet'
  | 'unknown_glyph'
  | 'not_on_dhd'
  | 'repeated_glyph'
  | 'busy'
  | 'nothing_dialed'
  | 'inbound'
  | 'no_iris'
  | 'iris_moving'
  | 'no_wormhole'
  | 'not_earth'
  | 'queue_full';

export type Outcome =
  | { readonly kind: 'done' }
  | { readonly kind: 'ignored'; readonly reason: IgnoreReason }
  /** The player goes through: the server moves them to `to`. */
  | { readonly kind: 'travel'; readonly from: number; readonly to: number }
  /** The destination's iris is closed: the player stays. */
  | { readonly kind: 'irisHit'; readonly from: number; readonly to: number }
  /** Stepped into an inbound wormhole (as in the old app), into an open one's back, or caught in the vortex: they die and stay. */
  | { readonly kind: 'wrongWay' };

export interface StepContext {
  readonly now: number;
  readonly planets: ReadonlyMap<number, PlanetInfo>;
  readonly timings?: Timings;
  /**
   * The hidden world at a whole address dialled from `from` (the server's: db/hidden.ts), asked only as the gate locks and no
   * other planet has the address. It is in `planets` once found.
   */
  readonly findHidden?: (address: string, from: number) => PlanetInfo | undefined;
}

export interface StepResult {
  readonly world: GateWorld;
  readonly cues: readonly Cue[];
  /** Planet ids whose gate state changed, in increasing order. */
  readonly changed: readonly number[];
  readonly outcome: Outcome;
}

/** Phases in which a gate belongs to an established link: dialling it fails as busy. */
const LINKED: ReadonlySet<GatePhase> = new Set(['sealing', 'locked', 'opening', 'open', 'closing']);

const MAX_TRANSITIONS_PER_STEP = 10_000;

/** A gate with no auto-dial in any state. */
const NO_AUTO = { queued: [], auto: false, autoAt: null, aborting: false } as const;

// ---------------------------------------------------------------------------------------------- queries

/** The angle of the ring at `now`. */
export function ringAngleAt(ring: RingMotion, now: number): number {
  if (ring.durationMs <= 0 || now >= ring.startedAt + ring.durationMs) return ring.to;
  if (now <= ring.startedAt) return ring.from;
  return ring.from + ((ring.to - ring.from) * (now - ring.startedAt)) / ring.durationMs;
}

/** A gate's state (idle if the world doesn't hold it), or `undefined` for an unknown planet. */
export function gateOf(
  world: GateWorld,
  planetId: number,
  planets: ReadonlyMap<number, PlanetInfo>,
): GateState | undefined {
  const planet = planets.get(planetId);
  if (!planet) return undefined;
  return world.gates[planetId] ?? restingGate(planet);
}

/** The earliest time `step` has something to do without an intent, or `null`. */
export function nextWakeAt(world: GateWorld): number | null {
  let next: number | null = null;
  for (const gate of Object.values(world.gates)) {
    const at = earliestDeadline(gate);
    if (at !== null && (next === null || at.at < next)) next = at.at;
  }
  return next;
}

export function restingGate(planet: PlanetInfo): GateState {
  const home = homeAngle(planet);
  return {
    planetId: planet.id,
    phase: 'idle',
    direction: null,
    since: 0,
    until: null,
    timeoutAt: null,
    dialed: [],
    chevrons: 0,
    litAt: null,
    peer: null,
    ring: { from: home, to: home, startedAt: 0, durationMs: 0 },
    iris: planet.hasIris ? { closed: false, movingUntil: null } : null,
    queued: [],
    auto: false,
    autoAt: null,
    aborting: false,
  };
}

// ------------------------------------------------------------------------------------------------- step

export function step(world: GateWorld, event: GateEvent, ctx: StepContext): StepResult {
  const run = new Run(world, ctx);
  run.advance();
  const outcome = event.type === 'tick' ? DONE : run.apply(event);
  run.advance();
  return run.result(outcome);
}

const DONE: Outcome = { kind: 'done' };
const ignored = (reason: IgnoreReason): Outcome => ({ kind: 'ignored', reason });

type Draft = { -readonly [K in keyof GateState]: GateState[K] };
type DeadlineKind = 'lit' | 'until' | 'auto' | 'timeout' | 'iris';

function earliestDeadline(gate: GateState): { at: number; kind: DeadlineKind } | null {
  // Tie order: a chevron lights before its step ends, a step ends before a timeout, the iris last.
  const candidates: [number | null, DeadlineKind][] = [
    [gate.litAt, 'lit'],
    [gate.until, 'until'],
    [gate.autoAt, 'auto'],
    [gate.timeoutAt, 'timeout'],
    [gate.iris?.movingUntil ?? null, 'iris'],
  ];
  let best: { at: number; kind: DeadlineKind } | null = null;
  for (const [at, kind] of candidates) {
    if (at !== null && (best === null || at < best.at)) best = { at, kind };
  }
  return best;
}

function homeAngle(planet: PlanetInfo): number {
  const poo = glyphById(planet.poo);
  return poo ? ringAngle(poo) : 0;
}

class Run {
  private readonly gates = new Map<number, GateState | Draft>();
  private readonly drafts = new Set<number>();
  private readonly cues: Cue[] = [];
  private readonly t: Timings;
  private readonly planets: ReadonlyMap<number, PlanetInfo>;
  private readonly findHidden: StepContext['findHidden'];
  private readonly end: number;
  /** The time transitions happen at: a due deadline while catching up, `ctx.now` for the intent. */
  private now: number;

  constructor(world: GateWorld, ctx: StepContext) {
    for (const gate of Object.values(world.gates)) this.gates.set(gate.planetId, gate);
    this.t = ctx.timings ?? TIMINGS;
    this.planets = ctx.planets;
    this.findHidden = ctx.findHidden;
    this.end = ctx.now;
    this.now = ctx.now;
  }

  // ----- bookkeeping

  private read(id: number): GateState | undefined {
    const stored = this.gates.get(id);
    if (stored) return stored;
    const planet = this.planets.get(id);
    return planet ? restingGate(planet) : undefined;
  }

  private edit(id: number): Draft | undefined {
    if (this.drafts.has(id)) return this.gates.get(id) as Draft;
    const current = this.read(id);
    if (!current) return undefined;
    const draft: Draft = { ...current };
    this.gates.set(id, draft);
    this.drafts.add(id);
    return draft;
  }

  private cue(planetId: number, name: CueName, at = this.now, extra: { n?: number; actor?: boolean } = {}): void {
    const cue: Cue =
      extra.n === undefined
        ? { planetId, name, at, audience: extra.actor ? 'actor' : 'planet' }
        : { planetId, name, at, n: extra.n, audience: extra.actor ? 'actor' : 'planet' };
    this.cues.push(cue);
  }

  private planetOf(gate: GateState): PlanetInfo | undefined {
    return this.planets.get(gate.planetId);
  }

  result(outcome: Outcome): StepResult {
    const gates: Record<number, GateState> = {};
    for (const [id, gate] of this.gates) {
      const planet = this.planets.get(id);
      if (planet && !isAtRest(gate, planet, this.end)) gates[id] = gate;
    }
    return {
      world: { gates },
      cues: this.cues,
      changed: [...this.drafts].sort((a, b) => a - b),
      outcome,
    };
  }

  // ----- the clock

  advance(): void {
    for (let i = 0; i < MAX_TRANSITIONS_PER_STEP; i++) {
      let due: { gate: GateState; at: number; kind: DeadlineKind } | null = null;
      for (const gate of [...this.gates.values()].sort((a, b) => a.planetId - b.planetId)) {
        const deadline = earliestDeadline(gate);
        if (deadline && deadline.at <= this.end && (due === null || deadline.at < due.at)) {
          due = { gate, ...deadline };
        }
      }
      if (!due) {
        this.now = this.end;
        return;
      }
      this.now = due.at;
      this.fire(due.gate.planetId, due.kind);
    }
    throw new Error('gate engine: too many transitions in one step');
  }

  private fire(id: number, kind: DeadlineKind): void {
    const g = this.edit(id);
    if (!g) return;
    switch (kind) {
      case 'lit':
        g.litAt = null;
        this.lightChevron(g);
        return;
      case 'iris':
        if (g.iris) g.iris = { ...g.iris, movingUntil: null };
        return;
      case 'until':
        g.until = null;
        this.endOfStep(g);
        return;
      case 'auto':
        g.autoAt = null;
        this.autoNext(g);
        return;
      case 'timeout':
        g.timeoutAt = null;
        this.timedOut(g);
        return;
    }
  }

  private endOfStep(g: Draft): void {
    switch (g.phase) {
      case 'encoding':
        this.setPhase(g, 'dialing');
        // Auto-dial: an abort waits for the glyph in progress; otherwise the next glyph follows.
        if (g.aborting) this.fail(g);
        else if (g.auto && g.dialed.length < g.queued.length) g.autoAt = this.now + this.t.autoDialNext;
        return;
      case 'locking':
        this.checkLock(g);
        return;
      case 'sealing':
        this.setPhase(g, 'locked');
        g.timeoutAt = this.now + this.t.lockedTimeout;
        // An EARTH gate opens by itself once locked (the live app's auto-dial).
        if (g.direction === 'outbound' && this.planetOf(g)?.dialMode === 'earth') this.openLink(g);
        return;
      case 'opening':
        this.setPhase(g, 'open');
        if (g.direction === 'outbound') g.timeoutAt = this.now + this.t.wormholeMax;
        return;
      case 'closing':
      case 'failing':
        this.startReset(g);
        return;
      case 'resetting':
        this.setPhase(g, 'idle');
        return;
      default:
        // 'failed': the refusal animation is over, the red button answers again.
        return;
    }
  }

  private timedOut(g: Draft): void {
    switch (g.phase) {
      case 'dialing':
      case 'encoding':
      case 'locking':
      case 'failed':
        // 30 s without a lock: the old app's "wrongAddressStraight".
        if (g.direction === 'outbound') this.fail(g);
        return;
      case 'locked':
        // Locked but nobody pressed the red button (outbound), or the dialler never opened (inbound).
        this.forLink(g, (gate) => this.fail(gate));
        return;
      case 'open':
        this.forLink(g, (gate) => this.close(gate));
        return;
      default:
        return;
    }
  }

  // ----- intents

  apply(event: Exclude<GateEvent, { type: 'tick' }>): Outcome {
    const current = this.read(event.planetId);
    if (!current) return ignored('unknown_planet');
    switch (event.type) {
      case 'pressGlyph':
        return this.pressGlyph(event.planetId, event.glyph);
      case 'queueGlyphs':
        return this.queueGlyphs(current, event.glyphs);
      case 'pressActivate':
        return this.pressActivate(current, event.canCloseInbound ?? false);
      case 'toggleIris':
        return this.toggleIris(current);
      case 'enterWormhole':
        return event.vortex ? this.caughtInVortex(current) : this.enterWormhole(current, event.behind === true);
    }
  }

  private pressGlyph(planetId: number, glyphId: GlyphId): Outcome {
    const current = this.read(planetId)!;
    const planet = this.planetOf(current)!;
    const glyph = glyphById(glyphId);
    if (!glyph) return ignored('unknown_glyph');
    if (!isOnDhd(glyph, planet.poo)) return ignored('not_on_dhd');
    if (planet.dialMode === 'earth') return this.queueGlyphs(current, [...current.queued, glyphId]);

    const previewed = current.direction === 'inbound' && current.phase === 'dialing';
    if (!previewed && current.phase !== 'idle' && current.phase !== 'dialing') return ignored('busy');
    if (!previewed && current.dialed.includes(glyphId)) return ignored('repeated_glyph');

    const g = this.edit(planetId)!;
    if (previewed) {
      // Someone is dialling us but hasn't locked: our own dialling wins and their preview stops here.
      // (The old app mixed both on one gate.) Their lock can still take this gate over later.
      Object.assign(g, { direction: null, peer: null, chevrons: 0 });
    }
    return this.dial(g, glyphId);
  }

  /** EARTH mode: set the glyphs to auto-dial. Only while nothing is dialling out from this gate. */
  private queueGlyphs(current: GateState, glyphs: readonly GlyphId[]): Outcome {
    const planet = this.planetOf(current)!;
    if (planet.dialMode !== 'earth') return ignored('not_earth');
    const free = current.phase === 'idle' || (current.direction === 'inbound' && current.phase === 'dialing');
    if (!free || current.auto) return ignored('busy');
    if (glyphs.length > ADDRESS_LENGTH + 1) return ignored('queue_full');
    for (const id of glyphs) {
      const glyph = glyphById(id);
      if (!glyph) return ignored('unknown_glyph');
      if (!isOnDhd(glyph, planet.poo)) return ignored('not_on_dhd');
    }
    if (new Set(glyphs).size !== glyphs.length) return ignored('repeated_glyph');
    this.edit(current.planetId)!.queued = [...glyphs];
    return DONE;
  }

  /** The red button with seven glyphs queued: dial them one by one. */
  private startAuto(g: Draft): void {
    if (g.direction === 'inbound') Object.assign(g, { direction: null, peer: null, chevrons: 0 }); // our dial wins over a preview
    Object.assign(g, { direction: 'outbound', auto: true, aborting: false, dialed: [] });
    this.setPhase(g, 'dialing');
    g.autoAt = this.now + this.t.autoDialFirst;
    g.timeoutAt = this.now + this.t.idleDialTimeout;
    this.cue(g.planetId, 'startAutoDial');
  }

  private autoNext(g: Draft): void {
    if (!g.auto || g.aborting || g.phase !== 'dialing' || g.direction !== 'outbound') return;
    const next = g.queued[g.dialed.length];
    if (next !== undefined) this.dial(g, next);
  }

  /** Dials one glyph from this gate (DHD press, or the auto-dial's next glyph). */
  private dial(g: Draft, glyphId: GlyphId): Outcome {
    const planetId = g.planetId;
    const planet = this.planetOf(g)!;
    const glyph = glyphById(glyphId)!;
    g.direction = 'outbound';
    g.dialed = [...g.dialed, glyphId];
    g.timeoutAt = this.now + this.t.idleDialTimeout;
    const n = g.dialed.length;

    if (n <= ADDRESS_LENGTH) {
      if (planet.dialMode === 'earth') {
        const roll = this.rollTo(g, ringAngle(glyph));
        const e = this.t.earthEncode;
        this.cue(planetId, 'earthChev', this.now + Math.max(0, roll - e.soundBeforeRollEnd));
        this.setPhase(g, 'encoding', this.now + roll + e.doneAfterRoll);
        g.litAt = this.now + roll + e.litAfterRoll;
      } else {
        // The old app played dhd_usual_<n+1> here (so the 6th and 7th glyphs sounded the same and
        // dhd_usual_1 never played); this plays glyph n's own sound.
        this.cue(planetId, 'dhdInput', this.now, { n });
        this.setPhase(g, 'encoding', this.now + this.t.dhdEncode);
        g.litAt = this.now + this.t.dhdEncode;
      }
      return DONE;
    }

    // The 7th glyph: the point of origin.
    if (planet.dialMode === 'earth') {
      const roll = this.rollTo(g, ringAngle(glyph));
      this.setPhase(g, 'locking', this.now + roll);
    } else {
      this.cue(planetId, 'dhdInput', this.now, { n });
      this.checkLock(g);
    }
    return DONE;
  }

  private pressActivate(current: GateState, canCloseInbound: boolean): Outcome {
    if (this.planetOf(current)?.dialMode === 'earth') {
      const free = current.phase === 'idle' || (current.direction === 'inbound' && current.phase === 'dialing');
      if (free && current.queued.length > 0 && !current.auto) {
        // Fewer than seven glyphs: the red button clears them. Seven: the auto-dial starts.
        const g = this.edit(current.planetId)!;
        if (current.queued.length < ADDRESS_LENGTH + 1) g.queued = [];
        else this.startAuto(g);
        return DONE;
      }
      if (current.direction === 'outbound' && current.auto && (current.phase === 'dialing' || current.phase === 'encoding')) {
        // "ABORTING SEQUENCE": the glyph in progress finishes, then the dial fails.
        const g = this.edit(current.planetId)!;
        Object.assign(g, { auto: false, autoAt: null, aborting: true });
        if (current.phase === 'dialing') this.fail(g);
        return DONE;
      }
    }
    if (current.direction === 'inbound') {
      if (current.phase === 'open' && canCloseInbound) {
        this.forLink(this.edit(current.planetId)!, (gate) => this.close(gate));
        return DONE;
      }
      return ignored('inbound');
    }
    if (current.direction !== 'outbound') {
      return current.phase === 'idle' ? ignored('nothing_dialed') : ignored('busy');
    }
    const g = this.edit(current.planetId)!;
    switch (current.phase) {
      case 'dialing':
      case 'encoding':
        // Red button before a lock: the dial fails (even mid-roll, as in the old app).
        this.fail(g);
        return DONE;
      case 'failed':
        if (current.until !== null) return ignored('busy');
        this.fail(g);
        return DONE;
      case 'locked':
        this.openLink(g);
        return DONE;
      case 'open':
        this.forLink(g, (gate) => this.close(gate));
        return DONE;
      default:
        return ignored('busy');
    }
  }

  private toggleIris(current: GateState): Outcome {
    if (!current.iris) return ignored('no_iris');
    if (current.iris.movingUntil !== null) return ignored('iris_moving');
    const g = this.edit(current.planetId)!;
    const closed = !current.iris.closed;
    g.iris = { closed, movingUntil: this.now + (closed ? this.t.irisClose : this.t.irisOpen) };
    this.cue(g.planetId, closed ? 'irisClose' : 'irisOpen');
    return DONE;
  }

  private enterWormhole(current: GateState, behind: boolean): Outcome {
    if (current.phase !== 'open' || current.peer === null) return ignored('no_wormhole');
    const from = current.planetId;
    if (current.direction === 'inbound' || behind) {
      this.cue(from, 'death', this.now, { actor: true });
      this.cue(from, 'travelWormhole');
      return { kind: 'wrongWay' };
    }
    const to = current.peer;
    const destination = this.read(to);
    if (destination?.iris?.closed) {
      this.cue(from, 'travelWormhole');
      this.cue(from, 'death', this.now + this.t.travelDeath, { actor: true });
      this.cue(from, 'irisHit', this.now + this.t.irisHit, { actor: true });
      this.cue(to, 'irisHit', this.now + this.t.irisHit);
      return { kind: 'irisHit', from, to };
    }
    this.cue(from, 'travelWormhole');
    this.cue(to, 'travelWormhole');
    return { kind: 'travel', from, to };
  }

  /**
   * Caught in the vortex: the death is theirs alone, as the others are (nobody hears more over the kawoosh). Any time while
   * the gate opens: the page, which saw it reach him, may be a little ahead of the server's clock. A shut iris holds it back.
   */
  private caughtInVortex(current: GateState): Outcome {
    if (current.phase !== 'opening' || current.iris?.closed) return ignored('no_wormhole');
    this.cue(current.planetId, 'death', this.now, { actor: true });
    return { kind: 'wrongWay' };
  }

  // ----- sequences

  /** A glyph's chevron lights: show it, then try to recognise the destination. */
  private lightChevron(g: Draft): void {
    const planet = this.planetOf(g);
    if (!planet) return;
    g.chevrons = g.dialed.length;
    if (planet.dialMode === 'dhd') this.cue(g.planetId, 'dhdChev', this.now, { n: g.chevrons });

    const matches = matchDestinations(g.dialed, this.planets.values(), g.planetId);
    if (matches.length > 1) return; // still ambiguous: nothing changes
    const match = matches[0];
    if (!match) {
      // The glyphs so far match no planet: drop the destination and its preview.
      if (g.peer !== null) this.stopPreview(g.peer, g.planetId);
      g.peer = null;
      return;
    }
    if (g.peer !== null && g.peer !== match.id) this.stopPreview(g.peer, g.planetId);
    g.peer = match.id;

    // Show our chevrons on the destination, unless it's busy with anything else.
    const dest = this.read(match.id)!;
    const ours = dest.direction === 'inbound' && dest.phase === 'dialing' && dest.peer === g.planetId;
    if (!ours && dest.phase !== 'idle') return;
    const d = this.edit(match.id)!;
    if (!ours) this.setPhase(d, 'dialing');
    d.direction = 'inbound';
    d.peer = g.planetId;
    d.chevrons = g.chevrons;
    this.cue(d.planetId, 'dhdChev', this.now, { n: d.chevrons });
  }

  /** The 7th glyph is in place: lock onto the destination or refuse. */
  private checkLock(g: Draft): void {
    const planet = this.planetOf(g)!;
    const address = glyphLetters(g.dialed.slice(0, ADDRESS_LENGTH));
    const pooOk = g.dialed[ADDRESS_LENGTH] === planet.poo;
    let destination = g.peer === null ? undefined : this.planets.get(g.peer);
    if (!destination && pooOk && address !== planet.address) {
      // A hidden world answers now, not before; busy, it is as if there were none.
      destination = this.findHidden?.(address, g.planetId);
      if (destination) g.peer = destination.id;
    }
    const addressOk = destination !== undefined && address === destination.address;
    const busy = destination !== undefined && LINKED.has(this.read(destination.id)!.phase);

    g.auto = false;
    if (!destination || !pooOk || !addressOk || busy) {
      // A busy or unknown destination is forgotten; a wrong point of origin keeps it (and its preview),
      // as in the old app. Either way the gate waits for the red button or the idle timeout.
      if (!addressOk || busy) g.peer = null;
      if (planet.dialMode === 'earth') {
        this.cue(g.planetId, 'earthLockFail');
        this.setPhase(g, 'failed', this.now + this.t.earthLockFail);
      } else {
        // The old app gives no sound here in DHD mode.
        this.setPhase(g, 'failed');
      }
      return;
    }

    const earth = planet.dialMode === 'earth';
    const destDelay = earth ? this.t.earthLock.destDelay : this.t.dhdLock;
    if (earth) this.cue(g.planetId, 'earthLock');
    else this.cue(g.planetId, 'dhdLock', this.now + this.t.dhdLock);
    this.setPhase(g, 'sealing', this.now + (earth ? this.t.earthLock.total : this.t.dhdLock));
    g.timeoutAt = null;
    this.claim(destination.id, g.planetId, destDelay);
  }

  /** The destination becomes the inbound end of a link, whatever it was doing (it wasn't linked). */
  private claim(destId: number, fromId: number, delay: number): void {
    const d = this.edit(destId)!;
    if (d.direction === 'outbound' && d.peer !== null) this.stopPreview(d.peer, destId);
    this.holdRing(d);
    this.setPhase(d, 'locked');
    Object.assign(d, {
      direction: 'inbound',
      peer: fromId,
      dialed: [],
      chevrons: ADDRESS_LENGTH,
      litAt: null,
      timeoutAt: this.now + delay + this.t.inboundLockedTimeout,
      ...NO_AUTO,
    });
    this.cue(destId, 'dhdLock', this.now + delay);
  }

  /** The red button's dhdOpen sound, then both gates open, their own sound a moment after their first flecks. */
  private openLink(g: Draft): void {
    this.cue(g.planetId, 'dhdOpen');
    this.forLink(g, (gate) => {
      this.cue(gate.planetId, 'gateOpen', this.now + this.t.openSound);
      this.setPhase(gate, 'opening', this.now + this.t.open + this.t.kawoosh);
      gate.timeoutAt = null;
    });
  }

  /** `dialFail`, then reset. */
  private fail(g: Draft): void {
    Object.assign(g, { auto: false, autoAt: null });
    this.holdRing(g);
    this.cue(g.planetId, 'dialFail');
    this.setPhase(g, 'failing', this.now + this.t.fail);
    g.litAt = null;
    g.timeoutAt = null;
  }

  private close(g: Draft): void {
    this.cue(g.planetId, 'gateClose');
    this.setPhase(g, 'closing', this.now + this.t.close);
    g.timeoutAt = null;
  }

  private startReset(g: Draft): void {
    const planet = this.planetOf(g);
    if (!planet) return;
    if (g.direction === 'outbound' && g.peer !== null) this.stopPreview(g.peer, g.planetId);
    const roll = this.rollTo(g, homeAngle(planet));
    Object.assign(g, { direction: null, peer: null, dialed: [], chevrons: 0, litAt: null, timeoutAt: null, ...NO_AUTO });
    this.cue(g.planetId, 'chevEnd', this.now + Math.max(0, roll - this.t.chevEndBeforeRollEnd));
    if (roll > 0) this.setPhase(g, 'resetting', this.now + roll);
    else this.setPhase(g, 'idle');
  }

  /** If `destId` is showing `fromId`'s chevrons, it goes dark at once (the old app's "offworldFail"). */
  private stopPreview(destId: number, fromId: number): void {
    const dest = this.read(destId);
    if (!dest || dest.direction !== 'inbound' || dest.phase !== 'dialing' || dest.peer !== fromId) return;
    const d = this.edit(destId)!;
    Object.assign(d, { direction: null, peer: null, chevrons: 0 });
    this.setPhase(d, 'idle');
    this.cue(destId, 'chevEnd');
  }

  /** Runs `fn` on the gate and, if it's half of a link, on the other half. */
  private forLink(g: Draft, fn: (gate: Draft) => void): void {
    fn(g);
    if (g.peer === null) return;
    const other = this.read(g.peer);
    if (other && other.peer === g.planetId && other.direction !== null && other.direction !== g.direction) {
      fn(this.edit(g.peer)!);
    }
  }

  private setPhase(g: Draft, phase: GatePhase, until: number | null = null): void {
    g.phase = phase;
    g.since = this.now;
    g.until = until;
  }

  /** Starts a roll from wherever the ring is now; returns its duration. */
  private rollTo(g: Draft, angle: number): number {
    const from = ringAngleAt(g.ring, this.now);
    const durationMs = Math.round((Math.abs(angle - from) / DEGREES_PER_SLOT) * this.t.rollMsPerSlot);
    g.ring = { from, to: angle, startedAt: this.now, durationMs };
    return durationMs;
  }

  private holdRing(g: Draft): void {
    const at = ringAngleAt(g.ring, this.now);
    g.ring = { from: at, to: at, startedAt: this.now, durationMs: 0 };
  }
}

function isAtRest(gate: GateState, planet: PlanetInfo, now: number): boolean {
  if (gate.phase !== 'idle' || gate.timeoutAt !== null || gate.until !== null) return false;
  if (gate.iris && (gate.iris.closed || gate.iris.movingUntil !== null)) return false;
  if (gate.queued.length > 0 || gate.auto || gate.autoAt !== null || gate.aborting) return false;
  return gate.ring.to === homeAngle(planet) && now >= gate.ring.startedAt + gate.ring.durationMs;
}
