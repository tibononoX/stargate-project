// The gate in its place (docs/SOUND_PLAN.md, phase 5): what the place does to the gate's own sounds (its echo, its
// air, the sea's muffle; without air, silence: the owner, 2026-12-06), what the gate does to the place (the wildlife
// hushed from its first chevron and back a minute or two after it is idle again, a startled flurry of wings and alarm
// calls, the kawoosh's gust), the soundscape dipping under the alarms and the kawoosh. Pure, tested
// (test/ambienceGate.test.ts): everything from the gate's state (its phase and since: the same for every player).
import type { GateState } from '@stargate/shared';
import { seededRandom } from '@stargate/shared';
import { STRIKE_TRIM, type Burst, type Strike } from './ground.ts';
import { songOf } from './life.ts';
import { WINGS_SECONDS } from './vocal.ts';
import type { Hit } from './score.ts';
import { LOOPS, loopsFor } from '../sounds.ts';
import { WHEN, clearOf } from '../vortex.ts';
import type { SoundWorld } from './world.ts';

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const between = (random: () => number, lo: number, hi: number) => lo + (hi - lo) * random();

// ------------------------------------------------------------------------------------------ the place on the gate

/**
 * How the place colours the gate's own sounds (the gate, the DHD, the alarms): their share sent into the place's own
 * echo (`send`) and that echo's figures (as the soundscape's: world.ts space), how loud they come through (`level`) and
 * the highs they keep (`cutoff`, Hz). A cave's and the SGC's concrete room ring with them, a canyon's walls answer, a
 * forest softens them a little; under the sea they come muffled through the water. The air carries them as it does every
 * sound (world.ts airOf): a thin one far fainter and dull (a Mars 22 dB down, nothing above 720 Hz), a thick one a
 * little louder, none at all where there is none, not even going through (the owner, 2026-12-06: "the gate
 * shouldn't carry sound in airless conditions either, make its sound physically accurate too").
 */
export type GatePlace = { send: number; decay: number; brightness: number; predelay: number; level: number; cutoff: number };

export const OPEN_GATE: GatePlace = { send: 0, decay: 0.8, brightness: 0.5, predelay: 0.012, level: 1, cutoff: 20000 };

export function gatePlaceOf(world: SoundWorld): GatePlace {
  const s = world.space;
  const echo = { decay: s.decay, brightness: s.brightness, predelay: s.predelay ?? 0.012 };
  if (world.kind === 'undersea') return { ...echo, send: 0.5, level: 0.8, cutoff: 700 };
  return {
    ...echo,
    send: Math.min(0.75, s.send * 1.6),
    level: world.air.level,
    cutoff: Math.max(300, Math.min(20000, world.air.cutoff)),
  };
}

/** The wormhole's hum through the closed iris (a titanium-alloy shield a few centimetres off the horizon): dull and faint. */
export const IRIS_MUFFLE = { cutoff: 350, level: 0.45 };

// ------------------------------------------------------------------------------------------ the gate on the place

/**
 * Whether the gate is stirring (its first chevron lit, its ring rolling to encode, a link coming in, a wormhole
 * forming, open or closing, a dial failing or resetting): a DHD's first presses (dialing, no chevron yet) don't yet.
 */
export function stirring(gate: GateState | null): boolean {
  if (!gate || gate.phase === 'idle') return false;
  return !(gate.phase === 'dialing' && gate.chevrons === 0);
}

/** A hush comes back over this (ms) once the gate is idle again: nothing for the first 20 s, all of it by two minutes. */
export const HUSH_BACK: [number, number] = [20_000, 120_000];

/**
 * How hushed the planet's wildlife is by the gate, 0 to 1: all of it while the gate stirs (the open wormhole's hum
 * keeps it quiet), coming back over a minute or two after it is idle again (from its phase and since: the same for
 * every player).
 */
export function hushOf(gate: GateState | null, now: number): number {
  if (!gate) return 0;
  if (stirring(gate)) return 1;
  if (gate.phase !== 'idle') return 0;
  return 1 - clamp01((now - gate.since - HUSH_BACK[0]) / (HUSH_BACK[1] - HUSH_BACK[0]));
}

export type GateEvent = 'startle' | 'kawoosh';

/** Whether the vortex comes out: not through an iris shut or on its way as the gate opens (lib/vortex.ts). */
export const gusts = (gate: GateState | null) => clearOf(null, gate)?.clear ?? false;

/**
 * What the gate's change from `prev` to `gate` does to the place: its first stir startles the wildlife, its opening is
 * the kawoosh. Only a change seen happen: none from no gate known yet (the page opened on a gate already stirring) or
 * from another planet's (a player arriving).
 */
export function gateEvents(prev: GateState | null, gate: GateState | null): GateEvent[] {
  if (!prev || !gate || prev.planetId !== gate.planetId) return [];
  const out: GateEvent[] = [];
  if (stirring(gate) && !stirring(prev)) out.push('startle');
  if (gate?.phase === 'opening' && prev?.phase !== 'opening') out.push('kawoosh');
  return out;
}

/** A bird or a few taking off: their wingbeats (vocal.ts wings), slowing and fading as they climb away. */
function wingsStrike(random: () => number): Strike {
  return { kind: 'wings', partials: [], bursts: [], length: WINGS_SECONDS + 0.1, trim: STRIKE_TRIM.wings, made: { of: 'wings', seed: 1 + Math.floor(8 * random()) } };
}

/**
 * The wildlife startled by the gate's first stir (`at`, server time): where there are birds, a flurry of wings taking
 * off on all sides and sharp alarm calls, a few, quickly; then the hush. None where nothing flies (under the sea, in a
 * cave, an alien world's own life: it only falls silent).
 */
export function startleHits(world: SoundWorld, at: number, random = seededRandom(world.seed ^ Math.floor(at / 1000), 701)): Hit[] {
  const birds = world.life.singers.filter((s) => s.class === 'bird' && s.active === 'dawn');
  if (birds.length === 0) return [];
  const hits: Hit[] = [];
  const flights = 3 + Math.floor(random() * 4);
  for (let k = 0; k < flights; k++) {
    const metres = between(random, 15, 80);
    hits.push({ id: `startle:wings:${at}:${k}`, at: at + between(random, 0, 900), voice: 'strike', pan: between(random, -0.9, 0.9), level: 0.05 * Math.min(1, 15 / metres), strike: wingsStrike(random), cutoff: 16000, echo: 0.2 });
  }
  const calls = 2 + Math.floor(random() * 3);
  for (let k = 0; k < calls; k++) {
    const bird = birds[Math.floor(random() * birds.length)]!;
    const who = bird.individuals[Math.floor(random() * bird.individuals.length)]!;
    // Its alarm call: a hard quick scolding, or a thin high seep (vocal.ts).
    const song = songOf({ ...bird, pitch: Math.min(5200, Math.max(2200, bird.pitch * 1.2)) }, 0, random, true);
    hits.push({ id: `startle:call:${at}:${k}`, at: at + between(random, 100, 1500), voice: 'song', pan: who.pan, level: bird.level * Math.min(1, 15 / who.distance), song, cutoff: 16000, echo: 0.2 });
  }
  return hits;
}

/** The vortex bursts out this long after the gate starts opening, and its gust comes a moment later, ms. */
const GUST = WHEN.burst + 260;

/**
 * The kawoosh's gust (`at`: the gate opening), a moment after the vortex lunges: a rush of air from the gate and what it
 * stirs round it (leaves, sand, snow; in a cave the gust's echo; in the SGC's room, little); under the sea a deep thump
 * and a rush of bubbles instead.
 */
export function kawooshHits(world: SoundWorld, at: number, random = seededRandom(world.seed ^ Math.floor(at / 1000), 703)): Hit[] {
  const start = at + GUST;
  const strike = (bursts: Burst[], partials: Strike['partials'] = []): Strike => {
    const end = Math.max(...bursts.map((b) => b.at + b.attack + b.hold + b.decay), ...partials.map((p) => p.at + p.attack + p.hold + p.decay));
    return { kind: 'gust', partials, bursts, length: end + 0.1, trim: STRIKE_TRIM.gust };
  };
  if (world.kind === 'undersea') {
    return [{ id: `kawoosh:${at}`, at: start, voice: 'strike', pan: 0, level: 0.2, cutoff: 5000, echo: 0.5, strike: { ...strike([], [{ at: 0, from: 38, to: 28, level: 1, attack: 0.01, hold: 0, decay: 1.2 }]), length: 4.3, made: { of: 'rush', seed: 1 + Math.floor(3 * random()) } } }];
  }
  const rush: Burst = { at: 0, band: 400, to: 1500, q: 0.5, level: 1, attack: 0.15, hold: 0.3, decay: 1.5 };
  if (world.kind !== 'open') return [{ id: `kawoosh:${at}`, at: start, voice: 'strike', pan: 0, level: world.kind === 'gateRoom' ? 0.05 : 0.1, cutoff: 16000, echo: 0.8, strike: strike([rush]) }];
  const stirred: Burst[] = [];
  const canopy = world.cover.leaves + world.cover.needles;
  if (canopy > 0.3) stirred.push({ at: 0.15, band: between(random, 2500, 3500), to: 2500, q: 0.7, level: 0.6 * canopy, attack: 0.05, hold: 0.5, decay: 1.2 });
  if (world.grains === 'snow') stirred.push({ at: 0.1, band: 7000, to: 6000, q: 0.6, level: 0.4, attack: 0.05, hold: 0.4, decay: 1 });
  else if (world.cover.open > 0.5) stirred.push({ at: 0.1, band: 6000, to: 5000, q: 0.6, level: 0.35, attack: 0.05, hold: 0.4, decay: 1 });
  return [{ id: `kawoosh:${at}`, at: start, voice: 'strike', pan: 0, level: 0.12, cutoff: 16000, echo: 0.3, strike: strike([rush, ...stirred]) }];
}

// ------------------------------------------------------------------------------------------ ducking

/** The soundscape under the SGC's alarms (about 4 dB down, the owner's decision 5) and under the kawoosh (6 dB, for 2.5 s). */
export const DUCK = { alarm: 0.6, kawoosh: 0.5, kawooshSeconds: 2.5 };

/**
 * How far the soundscape gives way to the gate in a storm `loud` dB over a plain rain (score.ts stormLoud): the gate's own sounds were set against quieter worlds. While
 * it dials, locks or closes, all of it; not while a wormhole only stands open.
 */
export const underStorm = (gate: GateState | null, loud: number) => (stirring(gate) && gate?.phase !== 'open' ? 10 ** (-loud / 20) : 1);

/** Whether an alarm sounds (lib/sounds.ts loopsFor: the SGC's, on Earth). */
export function alarmSounds(gate: GateState | null, alarm: boolean): boolean {
  return loopsFor(gate, alarm).some((key) => key === LOOPS.sgcAlarm || key === LOOPS.offworldAlarm);
}
