// The socket.io protocol between the web app and the server. Clients only send intents; the server
// checks them (these zod schemas), runs the gates, and sends states, cues, presence and chat.
import { z } from 'zod';
import type { Environment } from './environment.js';
import type { CueName, GateState } from './gate.js';

export const CHAT_MAX = 300;
/** Messages kept in memory, as the old app (it sent all of them on every message; we send new ones only). */
export const CHAT_HISTORY = 1500;
/** Messages per channel sent when a player arrives. */
export const CHAT_SNAPSHOT = 100;

const within = (least: number, most: number) => z.number().min(least).max(most);
/** Who the experimental character can be (Settings > Experimental). */
export const FIGURES = ['man', 'woman'] as const;
export type Figure = (typeof FIGURES)[number];
/**
 * The experimental character as his player's page has him (docs/CHARACTER_PLAN.md): where he is in front of the gate, in
 * metres (`x` to the right of its middle, `z` towards the viewer, `over` what is under him), his speed, the way he faces,
 * what he is asked to do (`goX`, `goZ` the way to go, 1 long at most; what is held down) and who he is. The other pages go on from
 * there by the same rules, so it is sent when that changes, not at every step. The server passes it on and keeps nothing.
 */
export const PACES = ['walk', 'run', 'sprint'] as const;
export type Pace = (typeof PACES)[number];
/** What he does with his hands besides going about (web lib/character/acts.ts): getting up on something, over a railing from outside, vaulting one. */
export const ACTS = ['mantle', 'over', 'vault'] as const;
/** An act on its way: how far along it is and how long it takes (s), waiting or not; the edge, which way goes onto it, its heights, m. */
const characterAct = z.strictObject({
  kind: z.enum(ACTS),
  t: within(0, 10),
  long: within(0.1, 10),
  clings: z.boolean(),
  along: within(-60, 60),
  from: within(0, 2),
  x: within(-60, 60),
  z: within(-12, 12),
  way: within(-4, 4),
  base: within(-5, 60),
  top: within(-5, 60),
  rail: within(0, 2),
});
export const characterState = z.strictObject({
  x: within(-60, 60),
  z: within(-5, 12),
  over: within(0, 60),
  vx: within(-12, 12),
  vy: within(-60, 60),
  vz: within(-12, 12),
  facing: within(-4, 4),
  goX: within(-1, 1),
  goZ: within(-1, 1),
  pace: z.enum(PACES),
  jump: z.boolean(),
  crouch: z.boolean(),
  act: characterAct.nullable(),
  figure: z.enum(FIGURES),
});
export type CharacterState = z.infer<typeof characterState>;

/** A place on the event horizon: from its middle, its radius 1, `x` to the right, `y` up. */
const onHorizon = z.strictObject({ x: within(-1, 1), y: within(-1, 1) });
export type OnHorizon = z.infer<typeof onHorizon>;
/** The whoosh of stepping through is one of so many. */
export const WHOOSHES = 7;

// ------------------------------------------------------------------------------------------ client -> server

export const clientEvents = {
  'gate:press': z.strictObject({ glyph: z.number().int() }),
  /** EARTH mode: queue a whole sequence for the auto-dial (an address picked in the address book), or [] to clear. */
  'gate:queue': z.strictObject({ glyphs: z.array(z.number().int()).max(7) }),
  'gate:activate': z.strictObject({}),
  'gate:iris': z.strictObject({}),
  /** `at`: where on the event horizon it was clicked (a character's is said by `gate:touch`). `behind`: a character walked into its back, which kills. `vortex`: one caught in the unstable vortex as it opens, which kills too. */
  'gate:enter': z.strictObject({ at: onHorizon.optional(), behind: z.literal(true).optional(), vortex: z.literal(true).optional() }),
  /**
   * A character steps into the event horizon (past turning back), or out of it on the world he has come to: the players
   * there hear him and see it ripple then, where he does.
   */
  'gate:touch': z.strictObject({ planetId: z.number().int(), way: z.enum(['in', 'out']), at: onHorizon }),
  /** The player's character on this planet (their own, or it is late), seen by the players there who have theirs on; null: turned off. */
  'character:move': z.strictObject({ planetId: z.number().int(), state: characterState.nullable() }),
  'chat:send': z.strictObject({
    channel: z.enum(['global', 'planet']),
    text: z
      .string()
      .trim()
      .min(1)
      .max(CHAT_MAX)
      .refine((s) => !/[\u0000-\u001f\u007f]/.test(s)),
  }),
} as const;

export type ClientEventName = keyof typeof clientEvents;
export type ClientPayload<E extends ClientEventName> = z.infer<(typeof clientEvents)[E]>;

/** Every client event may carry an ack callback; the server answers with this. */
export type Ack =
  | { ok: true; outcome?: string }
  | { ok: false; error: 'invalid' | 'rate_limited' | 'not_allowed' | 'ignored'; reason?: string };

// ------------------------------------------------------------------------------------------ server -> client

export type Role = 'admin' | 'user' | 'guest';

/** A connected player. One account in two tabs is two players, as in the old app. */
export type PlayerView = { id: string; name: string; role: Role; planetId: number };

/** `channel` is 'global' or a planet id. Server notices have no author. */
export type ChatMessage = {
  id: number;
  at: string;
  kind: 'message' | 'info' | 'alert';
  channel: 'global' | number;
  author: { name: string; role: Role } | null;
  text: string;
};

/** A planet as the API and a snapshot send it. */
export type PlanetView = {
  id: number;
  name: string;
  seed: number;
  colors: { front: string; mid: string; sky: string };
  address: string;
  /** Its point of origin, a glyph id. */
  poo: number;
  dialMode: 'earth' | 'dhd';
  hasIris: boolean;
  alarm: boolean;
  /** The stored environment, or the one derived from the seed and colours (the planet's day runs on it either way). */
  environment: Environment;
  /** Whether the owner has chosen it (false: derived). */
  environmentChosen: boolean;
  /** The iris of a player's planet: only its owner and the super admin work it (Earth's: anyone logged in). */
  privateIris: boolean;
  /** A canon world of the franchise (loreWorlds.ts): its name there; null for any other planet. */
  lore: string | null;
  /** Its gate is gone: dialling it fails. */
  gone: boolean;
  /** A hidden world: sent only to the players who have been there. */
  hidden: boolean;
  /** A canon world's description (lore.ts notes, in our own words), or null. */
  about: string | null;
  /** Why its gate is gone (loreWorlds.ts LORE_GONE), or null. */
  goneWhy: string | null;
};

export type Snapshot = {
  protocol: number;
  /** Server clock, to place timed animations (`since`, `ring.startedAt`...) on the client's clock. */
  serverTime: number;
  you: PlayerView & { userId: number | null };
  planetId: number;
  /** The planet itself when it is a hidden world (the planet list may not have it); null: it is in the list. */
  planet: PlanetView | null;
  gate: GateState;
  players: PlayerView[];
  chat: ChatMessage[];
};

/** `at`, `by` (stepping through the wormhole, `n` the whoosh everyone hears): where the event horizon ripples, and who it was, whose own page has rippled it already. */
export type CueMessage = { planetId: number; name: CueName; n?: number; delayMs: number; /** When it is due (server time), one still to come: by the clock the picture goes by, however late the message is read. */ due?: number; at?: OnHorizon; by?: string };

/** The characters on a planet: those that changed since the last time (null: gone), or `all` the others there, to one who has just come. */
export type CharactersMessage = { planetId: number; all: boolean; characters: { id: string; state: CharacterState | null }[] };

/** The boots left of someone the vortex caught as a gate opened (`by`: the player), where they stood, since when (server time): the players there who have their characters on see them. */
export type Boots = { id: number; by: string; x: number; z: number; facing: number; figure: Figure; since: number };
/** They stay this long, ms; at most so many pairs on a planet. */
export const BOOTS_STAY = 180_000;
export const MOST_BOOTS = 12;
export type BootsMessage = { planetId: number; boots: Boots[] };

export interface ServerToClient {
  'world:snapshot': (snapshot: Snapshot) => void;
  'gate:state': (message: { planetId: number; gate: GateState; serverTime: number }) => void;
  'gate:cue': (cue: CueMessage) => void;
  presence: (message: { players: PlayerView[] }) => void;
  'chat:message': (message: ChatMessage) => void;
  characters: (message: CharactersMessage) => void;
  /** Some just left there, or those there are, to one who has just come. */
  boots: (message: BootsMessage) => void;
  /** A planet was created: refetch /api/planets. */
  'planets:changed': () => void;
}

export type ClientToServer = {
  [E in ClientEventName]: (payload: ClientPayload<E>, ack?: (ack: Ack) => void) => void;
};
