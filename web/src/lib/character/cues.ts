// What the characters do that can be heard or leaves something behind (docs/CHARACTER_PLAN.md): a foot coming down, a
// hand on a ledge, a landing, gear shaking, a breath. Whoever moves them says so (`sayCue`); whoever plays it, draws its
// dust or its prints listens (`onCue`). Neither knows the other, so either can be added to or replaced alone. Pure but
// for the list of who listens.
import type { Figure } from '@stargate/shared';

/** What a foot or a hand comes down on. A new one needs its sound (lib/ambience/foley.ts) and its traces (effects.ts). */
export const SURFACES = [
  /** The ground of the worlds. */
  'sand', 'soil', 'grass', 'leaves', 'moss', 'mud', 'gravel', 'rock', 'ash', 'salt', 'crystal', 'snow', 'ice',
  /** Under a film of water, or to the ankles in it. */
  'puddle',
  /** What people built: a platform's stone; the gate room's floor; the ramp's grating, its steel plates and rails; the gate itself. */
  'slab', 'concrete', 'grating', 'steel', 'gate',
  /** The sea's floor, in a suit's boots or not: everything slowed. */
  'seabed',
] as const;
export type SurfaceKind = (typeof SURFACES)[number];

export type CueKind =
  /** A foot coming down (`part`: walking, its heel, then its ball as the sole comes down; running, its ball alone), and leaving by the toes. */
  | 'step' | 'push'
  /** A foot turning or sliding where it stands; a skid, as he stops from a sprint (`seconds` long). */
  | 'scuff' | 'skid'
  /** Off the ground, and back on it (`force` by how hard). */
  | 'jump' | 'land'
  /** A hand taking hold, or a palm slapped down to push up; let go. */
  | 'grab' | 'release'
  /** A knee, a hip or a boot's side against what he climbs. */
  | 'bump'
  /** His clothes as a limb swings or he bends; his pack, vest and pouches shaking. */
  | 'cloth' | 'gear'
  /** His flashlight switched on or off (Play in 3D, tuner/camera/torch.ts). */
  | 'switch'
  /** A breath in or out (`force`: how hard he breathes); an effort (a pull up, a hard landing). */
  | 'inhale' | 'exhale' | 'effort';

export type CharacterCue = {
  kind: CueKind;
  /** Whose: '' the player's own, else another's id. */
  who: string;
  figure: Figure;
  /** Where, m: x to the right of the gate's middle, y up, z towards the viewer from the ring. `behind`: past the gate. */
  x: number;
  y: number;
  z: number;
  behind: boolean;
  /** What on (a breath, cloth, gear: what he stands on, unused). `wet`: how wet it is, 0 to 1 (rain, dew, meltwater). */
  surface: SurfaceKind;
  wet: number;
  /** How hard, 0 to 1: a crouched step 0.08, a walk 0.3, a run 0.6, a sprint 0.85, the hardest landing 1. */
  force: number;
  /** Which foot or hand (0 his left), and what of it. */
  side: 0 | 1;
  part?: 'heel' | 'ball';
  /** How long it goes on, s (a skid, a breath). */
  seconds?: number;
  /** Which way he goes, m/s (dust is thrown back along it). */
  vx: number;
  vz: number;
  /** A number of its own, so every page picks the same of several takes. */
  n: number;
  /** How much grass or undergrowth stands against his legs there, 0 (none, or short) to 1 (to the knees): a leg swinging through it swishes. */
  brush?: number;
};

type Listener = (cue: CharacterCue) => void;
const listeners = new Set<Listener>();
/** Hears every cue from now on; the answer stops it. */
export function onCue(listener: Listener): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
export function sayCue(cue: CharacterCue) {
  for (const l of listeners) l(cue);
}
