// A gate dialled on the two gates' page (GateTool.tsx) by the game's own rules (shared gate.ts), as the server runs them, its sounds the game's:
// as Earth does, the ring turning to each symbol, or with a DHD. Only here: nothing is sent.
import { EMPTY_WORLD, GLYPHS, gateOf, glyphByLetter, nextWakeAt, step, type DialMode, type GateEvent, type GateState, type GateWorld, type PlanetInfo } from '@stargate/shared';
import { audio } from '../lib/audio.ts';
import { heardVolume } from '../lib/settings.ts';
import { cueSound, loopsFor, ringRoll } from '../lib/sounds.ts';
import { serverNow, useStore } from '../lib/store.ts';

const HERE = 1;
/** Abydos, dialled from Earth. */
const ADDRESS = 'aGOfLd';
/** Between two presses of a DHD's keys; before the red button, ms. */
const PRESS = 700;
const RED = 900;

export class Dialler {
  private world: GateWorld = EMPTY_WORLD;
  private planets: ReadonlyMap<number, PlanetInfo>;
  private wake: ReturnType<typeof setTimeout> | undefined;
  private hand: ReturnType<typeof setTimeout> | undefined;
  private going = false;
  /** Whether it is heard, and how loud (the free camera's: as far as one is from it). */
  sound = false;
  loud = 1;
  private address: string;

  constructor(
    readonly mode: DialMode,
    private onGate: (gate: GateState) => void,
    /** Its point of origin (Earth's) and its own address. */
    poo = 1,
    own = 'bZEjKc',
  ) {
    this.address = ADDRESS + GLYPHS.find((g) => g.id === poo)!.letter;
    this.planets = new Map([
      [HERE, { id: HERE, address: own, poo, dialMode: mode, hasIris: true }],
      [2, { id: 2, address: ADDRESS, poo: 40, dialMode: 'dhd', hasIris: false }],
    ]);
  }

  get gate(): GateState {
    return gateOf(this.world, HERE, this.planets)!;
  }

  /** Dials the whole address and opens the gate. */
  dial() {
    if (this.gate.phase !== 'idle') return;
    this.going = true;
    if (this.mode === 'earth') this.send({ type: 'queueGlyphs', planetId: HERE, glyphs: [...this.address].map((l) => glyphByLetter(l)!.id) });
    this.next();
  }

  /** Shuts it, or stops a dialling. */
  close() {
    this.going = false;
    clearTimeout(this.hand);
    this.send({ type: 'pressActivate', planetId: HERE });
  }

  iris() {
    this.send({ type: 'toggleIris', planetId: HERE });
  }

  /** As loud as it is heard from where one is. */
  hear(loud: number) {
    this.loud = loud;
    audio.setVolume(heardVolume(useStore.getState().settings) * loud);
  }

  /** A sound of the gate's, if it is heard. */
  say(cue: 'travelWormhole' | 'death') {
    if (this.sound) audio.play(cueSound(cue));
  }

  dispose() {
    clearTimeout(this.wake);
    clearTimeout(this.hand);
    audio.setLoops([]);
    audio.stopRoll();
  }

  /** The hand on the keys: the next thing to press, once the gate is ready for it. */
  private next() {
    clearTimeout(this.hand);
    if (!this.going) return;
    const { phase, dialed, auto } = this.gate;
    if (phase === 'opening' || phase === 'open') this.going = false;
    else if (phase === 'locked') this.hand = setTimeout(() => this.send({ type: 'pressActivate', planetId: HERE }), RED);
    else if (!auto && (phase === 'idle' || phase === 'dialing')) {
      const key = this.address[dialed.length];
      const keys = this.mode === 'dhd' && key !== undefined;
      this.hand = setTimeout(() => this.send(keys ? { type: 'pressGlyph', planetId: HERE, glyph: glyphByLetter(key)!.id } : { type: 'pressActivate', planetId: HERE }), keys ? PRESS : RED);
    }
  }

  private send(event: GateEvent) {
    const { world, cues, changed } = step(this.world, event, { now: serverNow(), planets: this.planets });
    this.world = world;
    const gate = this.gate;
    if (this.sound) {
      this.hear(this.loud);
      for (const cue of cues) if (cue.planetId === HERE) audio.play(cueSound(cue.name, cue.n), Math.max(0, cue.at - serverNow()));
    }
    if (changed.includes(HERE)) {
      audio.setLoops(this.sound ? loopsFor(gate, false) : []);
      const roll = this.sound ? ringRoll(gate, serverNow()) : null;
      if (roll) audio.playRoll(roll.id, roll.key, roll.durationMs);
      else audio.stopRoll();
      this.onGate(gate);
      this.next();
    }
    clearTimeout(this.wake);
    const at = nextWakeAt(this.world);
    if (at !== null) this.wake = setTimeout(() => this.send({ type: 'tick' }), Math.max(0, at - serverNow()));
  }
}
