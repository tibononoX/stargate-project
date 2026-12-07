// The socket.io connection. Identity comes from the session cookie when the socket opens, so it is
// reopened after login, signup and logout. Server messages go into the store; cues go to listeners
// (the audio and animations, Phase 7).
import {
  PROTOCOL_VERSION,
  type Ack,
  type CharacterState,
  type ClientToServer,
  type CueMessage,
  type OnHorizon,
  type ServerToClient,
} from '@stargate/shared';
import { io, type Socket } from 'socket.io-client';
import { api } from './api.ts';
import { forgetBoots, takeBoots } from './character/boots.ts';
import { catchOthers, forgetOthers, takeCharacters } from './character/others.ts';
import { serverNow, useStore } from './store.ts';

let socket: Socket<ServerToClient, ClientToServer> | null = null;
const cueListeners = new Set<(cue: CueMessage) => void>();

export function onCue(listener: (cue: CueMessage) => void): () => void {
  cueListeners.add(listener);
  return () => cueListeners.delete(listener);
}

/** The connection as it is, for the session log: open or not, and how (websocket, or HTTP polling). */
export function socketInfo(): { connected: boolean; transport: string | null } | null {
  if (!socket) return null;
  return { connected: socket.connected, transport: socket.io.engine?.transport?.name ?? null };
}

export function connect(): void {
  socket?.disconnect();
  const store = useStore.getState();
  store.setConnection('connecting');
  const s: Socket<ServerToClient, ClientToServer> = io({ path: '/socket.io' });
  socket = s;
  s.on('connect', () => store.setConnection('online'));
  s.on('disconnect', (reason) => {
    store.setConnection('offline');
    // The server itself cut it: the account's sessions ended (a new password, chosen elsewhere). socket.io doesn't
    // reconnect after that by itself: reconnect as what the cookie now says (logged out, most likely).
    if (reason === 'io server disconnect' && socket === s) {
      void api
        .me()
        .catch(() => null)
        .then((me) => {
          useStore.getState().setMe(me);
          if (socket === s) connect();
        });
    }
  });
  s.on('connect_error', () => store.setConnection('offline'));
  s.on('world:snapshot', (snapshot) => {
    if (snapshot.protocol !== PROTOCOL_VERSION) return reloadForNewVersion();
    // (Another planet or another connection: its characters are told again once ours is there.)
    forgetOthers();
    forgetBoots();
    useStore.getState().snapshot(snapshot);
  });
  s.on('gate:state', (message) => useStore.getState().gateState(message));
  s.on('presence', ({ players }) => useStore.getState().presence(players));
  s.on('characters', (message) => takeCharacters(message, useStore.getState().world.planetId));
  s.on('boots', (message) => {
    const { world } = useStore.getState();
    takeBoots(message, world.planetId);
    // (Not those caught before we came, who may be back by now.)
    if (message.planetId === world.planetId) catchOthers(message.boots.filter((b) => serverNow() - b.since < 500).map((b) => b.by));
  });
  s.on('chat:message', (message) => useStore.getState().chat(message));
  s.on('gate:cue', (cue) => {
    for (const listener of cueListeners) listener(cue);
  });
  s.on('planets:changed', () => {
    void api.planets().then((planets) => useStore.getState().setPlanets(planets));
  });
}

/** Sends an intent; resolves with the server's answer (or `offline`). */
export function send<E extends keyof ClientToServer>(event: E, payload: Parameters<ClientToServer[E]>[0]): Promise<Ack> {
  const s = socket;
  if (!s?.connected) return Promise.resolve({ ok: false, error: 'ignored', reason: 'offline' });
  return new Promise((resolve) => {
    (s.timeout(5000).emit as (e: string, p: unknown, cb: (err: Error | null, ack: Ack) => void) => void)(event, payload, (err, ack) =>
      resolve(err ? { ok: false, error: 'ignored', reason: 'timeout' } : ack),
    );
  });
}

/** Tells the server our character moved (null: turned off), on the planet we are on: no answer waited for, nothing kept for later. */
export function tellCharacter(state: CharacterState | null): void {
  const { planetId } = useStore.getState().world;
  if (planetId !== null && socket?.connected) socket.emit('character:move', { planetId, state });
  if (!state) forgetOthers();
}

/** Tells the server our character steps into the event horizon here, or out of it: the others hear him, and see it ripple there. */
export function tellTouch(way: 'in' | 'out', at: OnHorizon): void {
  const { planetId } = useStore.getState().world;
  if (planetId !== null && socket?.connected) socket.emit('gate:touch', { planetId, way, at });
}

/** A new server version speaks a new protocol: reload once to get the new page. */
function reloadForNewVersion() {
  if (sessionStorage.getItem('reloadedForProtocol') === String(PROTOCOL_VERSION)) return;
  sessionStorage.setItem('reloadedForProtocol', String(PROTOCOL_VERSION));
  location.reload();
}
