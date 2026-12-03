import {
  EMPTY_WORLD,
  gateOf,
  glyphByLetter,
  nextWakeAt,
  step,
  type Cue,
  type GateEvent,
  type GateState,
  type GateWorld,
  type PlanetInfo,
  type StepResult,
} from '../src/index.js';

const poo = (letter: string): number => glyphByLetter(letter)!.id;

// Earth, Abydos and Tollan are the built-in planets of legacy/backend/planets.sql; the rest are made up
// for the edge cases (P4 and P5 share their first four glyphs, P6 contains Tollan's point of origin,
// P7's point of origin is in Earth's address).
export const EARTH: PlanetInfo = { id: 1, address: 'bZEjKc', poo: poo('A'), dialMode: 'earth', hasIris: true };
export const ABYDOS: PlanetInfo = { id: 2, address: 'aGOfLd', poo: poo('n'), dialMode: 'dhd', hasIris: false };
export const TOLLAN: PlanetInfo = { id: 3, address: 'FgakKR', poo: poo('B'), dialMode: 'dhd', hasIris: false };
export const P4: PlanetInfo = { id: 4, address: 'MNOPQR', poo: poo('S'), dialMode: 'dhd', hasIris: false };
export const P5: PlanetInfo = { id: 5, address: 'MNOPXY', poo: poo('T'), dialMode: 'earth', hasIris: false };
export const P6: PlanetInfo = { id: 6, address: 'BCDHIJ', poo: poo('U'), dialMode: 'dhd', hasIris: false };
export const P7: PlanetInfo = { id: 7, address: 'UVWXYZ', poo: poo('E'), dialMode: 'dhd', hasIris: false };

export const PLANETS: ReadonlyMap<number, PlanetInfo> = new Map(
  [EARTH, ABYDOS, TOLLAN, P4, P5, P6, P7].map((planet) => [planet.id, planet]),
);

/** The engine on a fake clock. */
export class Sim {
  world: GateWorld = EMPTY_WORLD;
  now = 0;
  cues: Cue[] = [];
  last!: StepResult;

  send(event: GateEvent): StepResult {
    this.last = step(this.world, event, { now: this.now, planets: PLANETS });
    this.world = this.last.world;
    this.cues.push(...this.last.cues);
    return this.last;
  }

  press(planetId: number, letter: string): StepResult {
    return this.send({ type: 'pressGlyph', planetId, glyph: glyphByLetter(letter)!.id });
  }

  red(planetId: number, canCloseInbound = false): StepResult {
    return this.send({ type: 'pressActivate', planetId, canCloseInbound });
  }

  /** Moves the clock forward and plays what's due. */
  advance(ms: number): StepResult {
    this.now += ms;
    return this.send({ type: 'tick' });
  }

  /** Jumps to the next deadline. */
  wake(): StepResult {
    const at = nextWakeAt(this.world);
    if (at === null) throw new Error('nothing scheduled');
    return this.advance(Math.max(0, at - this.now));
  }

  /** Wakes until the gate leaves its timed phases (encoding, locking, sealing, ...). */
  settle(planetId: number): void {
    const timed = new Set(['encoding', 'locking', 'sealing', 'opening', 'closing', 'failing', 'resetting']);
    for (let i = 0; i < 100 && (timed.has(this.gate(planetId).phase) || this.gate(planetId).until !== null); i++) {
      this.wake();
    }
  }

  /** Presses each letter and waits for its chevron before the next one. */
  dial(planetId: number, letters: string): void {
    for (const letter of letters) {
      const result = this.press(planetId, letter);
      if (result.outcome.kind !== 'done') throw new Error(`press ${letter}: ${JSON.stringify(result.outcome)}`);
      this.settle(planetId);
    }
  }

  /**
   * EARTH mode: queues the letters (each press only queues), presses the red button, and waits until the
   * auto-dial is over (opening, failed or reset).
   */
  autoDial(planetId: number, letters: string): void {
    for (const letter of letters) {
      const result = this.press(planetId, letter);
      if (result.outcome.kind !== 'done') throw new Error(`queue ${letter}: ${JSON.stringify(result.outcome)}`);
    }
    const red = this.red(planetId);
    if (red.outcome.kind !== 'done') throw new Error(`red: ${JSON.stringify(red.outcome)}`);
    const dialling = new Set(['dialing', 'encoding', 'locking', 'sealing']);
    for (let i = 0; i < 200 && this.gate(planetId).direction === 'outbound' && dialling.has(this.gate(planetId).phase); i++) {
      this.wake();
    }
  }

  gate(planetId: number): GateState {
    return gateOf(this.world, planetId, PLANETS)!;
  }

  /** Cue names played on a planet so far, then forgets them. */
  takeCues(planetId: number): string[] {
    const mine = this.cues.filter((cue) => cue.planetId === planetId);
    this.cues = this.cues.filter((cue) => cue.planetId !== planetId);
    return mine.map((cue) => (cue.n === undefined ? cue.name : `${cue.name}:${cue.n}`));
  }

  clearCues(): void {
    this.cues = [];
  }
}

/** Earth's address for a DHD-mode dialler with point of origin `poo`. */
export const toEarthFromAbydos = EARTH.address + 'n';
export const toAbydosFromEarth = ABYDOS.address + 'A';
