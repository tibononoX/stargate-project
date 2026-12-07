// What ties the DHD standing in the scene (features/DhdStands.tsx) to the dialling panel (features/DhdFace.tsx) on the game's page: one DHD, which
// comes up to the player as the panel is opened and goes back to its place as it is put away.
import type { DhdKey } from './layout.ts';
import type { DhdLight, DhdLook } from './look.ts';
import type { DhdPlace } from './place.ts';
import type { Pose } from './pose.ts';

export type DhdLink = {
  /** How far up the panel is: 0 put away, 1 up. */
  up: number;
  /** The one standing, as it is seen now; none: the panel comes from under the screen's foot. */
  standing: { pose: Pose; light: DhdLight } | null;
  /** It keeps its place while the panel is up: the characters stand about it. */
  stays: boolean;
};

/** A DHD for the scene: its keys, what is lit on it, its link to a panel (none: a preview's). */
export type SceneDhd = {
  keys: readonly DhdKey[];
  look: Pick<DhdLook, 'keys' | 'dome' | 'domeNext'>;
  link?: DhdLink;
  /** Told where it is on the screen (null: nowhere), for the page's button over it. */
  onPlaced?: (box: { x: number; y: number; w: number; h: number } | null) => void;
  /** The player's character is within reach of it, or no longer; he uses it. */
  onNear?: (near: boolean) => void;
  onUse?: () => void;
};

/** The same for a character: where it is. */
export type NearDhd = Pick<SceneDhd, 'onNear' | 'onUse'> & { place: DhdPlace };
