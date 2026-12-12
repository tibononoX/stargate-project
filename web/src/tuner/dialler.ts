// A gate dialled on the two gates' page (GateTool.tsx) and in Play in 3D (camera/useDialling.ts) by the game's own rules (shared gate.ts), as the server
// runs them, its sounds the game's: as Earth does, the ring turning to each symbol, or with a DHD, by itself (`dial`) or by hand, a key at a time
// (`press`, `red`). Only here: nothing is sent.
import { EMPTY_WORLD, GLYPHS, gateOf, glyphByLetter, nextWakeAt, step, type DialMode, type GateEvent, type GateState, type GateWorld, type GlyphId, type Outcome, type PlanetInfo } from '@stargate/shared';
import { audio } from '../lib/audio.ts';
import { heardVolume } from '../lib/settings.ts';
import { cueSound, loopsFor, ringRoll } from '../lib/sounds.ts';
import { serverNow, useStore } from '../lib/store.ts';

/** This gate, and the one it dials unless told of others (`among`): Abydos, from Earth. */
const HERE = 1;
const ADDRESS = 'aGOfLd';
/** Between two presses of a DHD's keys; before the red button, ms. */
const PRESS = 700;
const RED = 900;
/** How long ago another gate dialled this one, for whoever comes out of it (`openFrom`), ms: its vortex is long gone. */
const AGO = 30_000;

export class Dialler {
  private world: GateWorld = EMPTY_WORLD;
  private planets: ReadonlyMap<number, PlanetInfo>;
  private here = HERE;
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
    return gateOf(this.world, this.here, this.planets)!;
  }

  /** Which gate it is, and those it reaches: the address book's. At rest from then on. */
  among(here: PlanetInfo, others: readonly PlanetInfo[]) {
    this.still();
    clearTimeout(this.wake);
    this.world = EMPTY_WORLD;
    this.here = here.id;
    this.planets = new Map([here, ...others].map((p) => [p.id, p]));
    this.onGate(this.gate);
  }

  /**
   * Its wormhole open from another gate, dialled a while ago, as one finds it coming out of it (Play in 3D: camera/voyage.ts), until that gate shuts it
   * (`shutFrom`).
   */
  openFrom(from: PlanetInfo) {
    this.still();
    clearTimeout(this.wake);
    const here = this.planets.get(this.here)!;
    this.planets = new Map([...this.planets, [from.id, { ...from, dialMode: 'dhd', hasIris: false }]]);
    let at = serverNow() - AGO;
    const go = (event: GateEvent) => {
      this.world = step(this.world, event, { now: at, planets: this.planets }).world;
    };
    this.world = EMPTY_WORLD;
    for (const glyph of [...[...here.address].map((l) => glyphByLetter(l)!.id), from.poo]) {
      go({ type: 'pressGlyph', planetId: from.id, glyph });
      at += PRESS;
    }
    at += 2 * RED;
    go({ type: 'pressActivate', planetId: from.id });
    at = serverNow();
    go({ type: 'tick' });
    audio.setLoops(this.sound ? loopsFor(this.gate, false) : []);
    this.onGate(this.gate);
  }
  /** The gate that dialled this one shuts it. */
  shutFrom() {
    const { direction, peer } = this.gate;
    if (direction === 'inbound' && peer !== null) this.send({ type: 'pressActivate', planetId: peer });
  }

  /** Dials a whole address by itself (its six symbols and this gate's point of origin) and opens the gate. */
  dial(address = this.address) {
    if (this.gate.phase !== 'idle') return;
    this.address = address;
    this.going = true;
    if (this.mode === 'earth') this.send({ type: 'queueGlyphs', planetId: this.here, glyphs: [...this.address].map((l) => glyphByLetter(l)!.id) });
    this.next();
  }

  /** Shuts it, or stops a dialling. */
  close() {
    this.red();
  }

  /** A symbol pressed on its DHD, by hand: what comes of it. */
  press(glyph: GlyphId): Outcome {
    this.still();
    return this.send({ type: 'pressGlyph', planetId: this.here, glyph });
  }

  /** Its red button, by hand: opens it once its address has locked, gives up the dialling before that, shuts it when it is open. */
  red(): Outcome {
    this.still();
    return this.send({ type: 'pressActivate', planetId: this.here });
  }

  iris() {
    this.send({ type: 'toggleIris', planetId: this.here });
  }

  /** No longer dialled by itself. */
  private still() {
    this.going = false;
    clearTimeout(this.hand);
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
    else if (phase === 'locked') this.hand = setTimeout(() => this.send({ type: 'pressActivate', planetId: this.here }), RED);
    else if (!auto && (phase === 'idle' || phase === 'dialing')) {
      const key = this.address[dialed.length];
      const keys = this.mode === 'dhd' && key !== undefined;
      this.hand = setTimeout(() => this.send(keys ? { type: 'pressGlyph', planetId: this.here, glyph: glyphByLetter(key)!.id } : { type: 'pressActivate', planetId: this.here }), keys ? PRESS : RED);
    }
  }

  private send(event: GateEvent): Outcome {
    const { world, cues, changed, outcome } = step(this.world, event, { now: serverNow(), planets: this.planets });
    this.world = world;
    const gate = this.gate;
    if (this.sound) {
      this.hear(this.loud);
      for (const cue of cues) if (cue.planetId === this.here) audio.play(cueSound(cue.name, cue.n), Math.max(0, cue.at - serverNow()));
    }
    if (changed.includes(this.here)) {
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
    return outcome;
  }
}
