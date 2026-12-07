// What ties the DHD standing in the scene (features/DhdStands.tsx) to the dialling panel (features/DhdFace.tsx) on the game's page: the light on it.
// The panel slides up from the window's foot and the one standing keeps its place (the owner's choice, 2026-12-07).
import type { DhdKey } from './layout.ts';
import type { DhdLight, DhdLook } from './look.ts';
import type { DhdPlace } from './place.ts';

export type DhdLink = {
  /** The light on the one standing now (null: none stands). */
  light: DhdLight | null;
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
