// The socket.io protocol between the web app and the server. Clients only send intents; the server
// checks them (these zod schemas), runs the gates, and sends states, cues, presence and chat.
import { z } from 'zod';
import type { CueName, GateState } from './gate.js';

export const CHAT_MAX = 300;
/** Messages kept in memory, as the old app (it sent all of them on every message; we send new ones only). */
export const CHAT_HISTORY = 1500;
/** Messages per channel sent when a player arrives. */
export const CHAT_SNAPSHOT = 100;

// ------------------------------------------------------------------------------------------ client -> server

export const clientEvents = {
  'gate:press': z.strictObject({ glyph: z.number().int() }),
  /** EARTH mode: queue a whole sequence for the auto-dial (an address picked in the address book), or [] to clear. */
  'gate:queue': z.strictObject({ glyphs: z.array(z.number().int()).max(7) }),
  'gate:activate': z.strictObject({}),
  'gate:iris': z.strictObject({}),
  'gate:enter': z.strictObject({}),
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

export type Snapshot = {
  protocol: number;
  /** Server clock, to place timed animations (`since`, `ring.startedAt`...) on the client's clock. */
  serverTime: number;
  you: PlayerView & { userId: number | null };
  planetId: number;
  gate: GateState;
  players: PlayerView[];
  chat: ChatMessage[];
};

export type CueMessage = { planetId: number; name: CueName; n?: number; delayMs: number };

export interface ServerToClient {
  'world:snapshot': (snapshot: Snapshot) => void;
  'gate:state': (message: { planetId: number; gate: GateState; serverTime: number }) => void;
  'gate:cue': (cue: CueMessage) => void;
  presence: (message: { players: PlayerView[] }) => void;
  'chat:message': (message: ChatMessage) => void;
  /** A planet was created: refetch /api/planets. */
  'planets:changed': () => void;
}

export type ClientToServer = {
  [E in ClientEventName]: (payload: ClientPayload<E>, ack?: (ack: Ack) => void) => void;
};
