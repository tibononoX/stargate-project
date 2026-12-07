// Realtime: socket.io on the same HTTP server. Players connect (identity from the session cookie, or a
// guest name), sit in their planet's room, send intents, and get gate states, cues, presence and chat.
// The server runs every gate (GateRuntime); nothing a client says about a gate is trusted.
import crypto from 'node:crypto';
import type { Server as HttpServer, IncomingMessage } from 'node:http';
import {
  ADDRESS_LENGTH,
  BOOTS_STAY,
  CHAT_SNAPSHOT,
  LORE_GONE,
  MOST_BOOTS,
  PROTOCOL_VERSION,
  clientEvents,
  gateOf,
  glyphLetters,
  WHOOSHES,
  type Ack,
  type Boots,
  type CharacterState,
  type ChatMessage,
  type ClientEventName,
  type ClientPayload,
  type CueMessage,
  type OnHorizon,
  type ClientToServer,
  type GateEvent,
  type GateState,
  type GateWorld,
  type PlanetInfo,
  type PlayerView,
  type Role,
  type ServerToClient,
  type StepResult,
  type Timings,
} from '@stargate/shared';
import { Server, type Socket } from 'socket.io';
import { sessionUser } from '../auth/sessions.js';
import { planetView } from '../api/views.js';
import { hiddenWorldAt } from '../db/hidden.js';
import { toPlanetInfo, type Planet, type Repositories } from '../db/repositories.js';
import { isSuperAdmin, mayWorkIris } from '../access.js';
import { ChatLog } from './chat.js';
import { GateRuntime, realClock, type Clock } from './gateRuntime.js';
import { TokenBucket } from './rateLimit.js';

export type RealtimeDeps = {
  repos: Repositories;
  startPlanetId: number;
  clock?: Clock;
  timings?: Timings;
  /** The super admin's account id (SUPER_ADMIN): works every iris, shown as an admin. */
  superAdmin?: number | null;
  /** Behind CapRover's nginx: the players' addresses are the ones it says (for the limit on wrong addresses). */
  trustProxy?: boolean;
  /** The limit on wrong addresses (tests; `GUESSES`). */
  guesses?: { burst: number; perSecond: number };
};

/**
 * Wrong addresses dialled from one connection's address: 60 at once, then one each 6 s (faster than one can dial by hand).
 * Over that the hidden worlds don't answer it, so no script finds them by trying address after address.
 */
const GUESSES = { burst: 60, perSecond: 1 / 6 };
/** How long that is kept after the last connection, ms. */
const GUESSES_KEPT = 3_600_000;

export type Realtime = {
  io: Server<ClientToServer, ServerToClient>;
  /** Reload the planet list (after a signup) and tell clients to refetch it. */
  planetsChanged(): void;
  /** Disconnects every socket of this account (its sessions just ended): those pages reconnect as they now are. */
  signOut(userId: number): void;
  /** An account's role changed: its players show the new one. */
  accountChanged(userId: number): void;
  close(): Promise<void>;
};

type Player = PlayerView & {
  userId: number | null;
  /** The account's own role (the shown one makes the super admin an admin). */
  account: 'admin' | 'user';
  socket: Socket<ClientToServer, ServerToClient>;
  /** The planet this player came from through the gate they're standing at, if any: lets them close it. */
  arrivedFrom: number | null;
  gateBucket: TokenBucket;
  chatBucket: TokenBucket;
  /** Their character (experimental), as their page last had him; null: off, or not yet on this planet. */
  character: CharacterState | null;
  characterBucket: TokenBucket;
  /** Stepping through a wormhole: the whoosh everyone hears, where on the event horizon, whether those here have heard it yet (a character's, as he steps in), and when. */
  crossing: { whoosh: number; at: OnHorizon | null; heard: boolean; since: number } | null;
  /** Their character is on his way out of the gate they came to: those there hear him as he steps out, or after a while anyway. */
  arriving: { cue: CueMessage; timer: NodeJS.Timeout } | null;
  /** Its wrong addresses (`GUESSES`), shared by every player of the same IP address. */
  guesses: TokenBucket;
};

const room = (planetId: number) => `planet:${planetId}`;
/** The characters that moved are sent together, this often at most, ms: as many messages however many move. */
const CHARACTERS_EVERY = 66;
/** A character who has come through is heard this long after at the latest, ms: his page is still making the world. */
const ARRIVES = 3500;
/** He steps into an event horizon no more often than this, ms. */
const STEPS_IN = 1200;
const LINKED = new Set(['sealing', 'locked', 'opening', 'open', 'closing']);

export function attachRealtime(http: HttpServer, deps: RealtimeDeps): Realtime {
  const clock = deps.clock ?? realClock;
  const superAdmin = deps.superAdmin ?? null;
  /** Who the others see: the super admin as an admin, whatever the database says. */
  const shownRole = (user: { id: number; role: 'admin' | 'user' }): Role => (isSuperAdmin(superAdmin, user) ? 'admin' : user.role);
  const io = new Server<ClientToServer, ServerToClient>(http, {
    serveClient: false,
    maxHttpBufferSize: 16 * 1024,
    allowRequest: (req, callback) => {
      const problem = sameOrigin(req);
      callback(problem, problem === null);
    },
  });

  let planets = new Map<number, Planet>();
  let infos = new Map<number, PlanetInfo>();
  const loadPlanets = () => {
    planets = new Map(deps.repos.planets.list().map((p) => [p.id, p]));
    // A planet whose gate is gone (a canon world's, db/lore.ts) is no destination: dialling it fails, as an address
    // that leads nowhere does.
    infos = new Map([...planets.values()].filter((p) => !p.gone).map((p) => [p.id, toPlanetInfo(p)]));
    return infos;
  };

  const players = new Map<string, Player>();
  /** Who started each running auto-dial: the gate opens by itself, but the notice names them. */
  const autoDialers = new Map<number, string>();
  const chat = new ChatLog(() => clock.now());
  /** Who dials from each gate, for the hidden worlds. */
  const dialers = new Map<number, TokenBucket>();
  const limit = deps.guesses ?? GUESSES;
  const guessers = new Map<string, { bucket: TokenBucket; at: number }>();
  const guessesOf = (ip: string): TokenBucket => {
    const at = clock.now();
    for (const [key, g] of guessers) if (at - g.at > GUESSES_KEPT) guessers.delete(key);
    const g = guessers.get(ip) ?? { bucket: new TokenBucket(limit.burst, limit.perSecond, () => clock.now()), at };
    g.at = at;
    guessers.set(ip, g);
    return g.bucket;
  };
  /** A gate has its whole address and no listed planet has it: a hidden world's (db/hidden.ts)? */
  const findHidden = (address: string, from: number): PlanetInfo | undefined => {
    const guesses = dialers.get(from);
    if (guesses && !guesses.ready) return undefined;
    const planet = hiddenWorldAt(deps.repos, address);
    if (!planet) {
      guesses?.take();
      return undefined;
    }
    if (!infos.has(planet.id)) {
      planets.set(planet.id, planet);
      infos.set(planet.id, toPlanetInfo(planet));
    }
    return infos.get(planet.id);
  };
  const runtimeOptions = { clock, findHidden, ...(deps.timings ? { timings: deps.timings } : {}) };
  const runtime = new GateRuntime<Player>(loadPlanets(), onStep, runtimeOptions);

  const planetName = (id: number) => planets.get(id)?.name ?? `planet ${id}`;
  const playerList = (): PlayerView[] =>
    [...players.values()].map(({ id, name, role, planetId }) => ({ id, name, role, planetId }));
  const broadcastPresence = () => io.emit('presence', { players: playerList() });

  function say(channel: ChatMessage['channel'], kind: ChatMessage['kind'], text: string, author: Player | null = null) {
    const message = chat.add({ kind, channel, text, author: author ? { name: author.name, role: author.role } : null });
    if (channel === 'global') io.emit('chat:message', message);
    else io.to(room(channel)).emit('chat:message', message);
  }

  // ------------------------------------------------------------------------ the characters (experimental)

  /** Whose changed since the last message, by planet. */
  const moved = new Map<number, Set<string>>();
  let sending: NodeJS.Timeout | null = null;
  function characterMoved(player: Player) {
    const ids = moved.get(player.planetId) ?? new Set();
    moved.set(player.planetId, ids.add(player.id));
    sending ??= setTimeout(sendCharacters, CHARACTERS_EVERY);
  }
  function sendCharacters() {
    sending = null;
    // To the players there who have theirs on, each the others'.
    for (const [planetId, ids] of moved) {
      const here = [...players.values()].filter((p) => p.planetId === planetId && p.character);
      const changed = [...ids].map((id) => ({ id, state: here.find((p) => p.id === id)?.character ?? null }));
      for (const p of here) {
        const characters = changed.filter((c) => c.id !== p.id);
        if (characters.length > 0) p.socket.emit('characters', { planetId, all: false, characters });
      }
    }
    moved.clear();
  }
  /** The boots of those the vortex caught, by planet: in memory only, BOOTS_STAY ms. */
  const boots = new Map<number, Boots[]>();
  let pairs = 0;
  const bootsOn = (planetId: number) => (boots.get(planetId) ?? []).filter((b) => clock.now() - b.since < BOOTS_STAY);
  function leaveBoots({ id: by, planetId }: Player, { x, z, facing, figure }: CharacterState) {
    const left: Boots = { id: ++pairs, by, x, z, facing, figure, since: clock.now() };
    boots.set(planetId, [...bootsOn(planetId), left].slice(-MOST_BOOTS));
    for (const p of players.values()) if (p.planetId === planetId && p.character) p.socket.emit('boots', { planetId, boots: [left] });
  }
  /** Their character leaves this planet: turned off, through the gate, or gone with them. */
  function characterGone(player: Player) {
    if (!player.character) return;
    player.character = null;
    characterMoved(player);
  }

  function snapshotFor(player: Player) {
    const here = planets.get(player.planetId);
    player.socket.emit('world:snapshot', {
      protocol: PROTOCOL_VERSION,
      serverTime: clock.now(),
      you: { id: player.id, name: player.name, role: player.role, planetId: player.planetId, userId: player.userId },
      planetId: player.planetId,
      planet: here?.hidden ? planetView(here) : null,
      gate: runtime.gate(player.planetId)!,
      players: playerList(),
      chat: chat.recent(['global', player.planetId], CHAT_SNAPSHOT),
    });
  }

  // ------------------------------------------------------------------------ gate results -> clients

  function onStep(result: StepResult, before: GateWorld, actor: Player | undefined, now: number) {
    for (const planetId of result.changed) {
      const gate = gateOf(result.world, planetId, infos);
      if (!gate) continue;
      io.to(room(planetId)).emit('gate:state', { planetId, gate, serverTime: now });
      const previous = gateOf(before, planetId, infos);
      if (previous) notices(previous, gate, actor);
    }
    for (const cue of result.cues) {
      if (cue.name === 'travelWormhole' && actor) {
        whoosh(actor, cue.planetId);
        continue;
      }
      const message = { planetId: cue.planetId, name: cue.name, delayMs: Math.max(0, cue.at - now), ...(cue.at > now ? { due: cue.at } : {}), ...(cue.n === undefined ? {} : { n: cue.n }) };
      if (cue.audience === 'actor') actor?.socket.emit('gate:cue', message);
      else io.to(room(cue.planetId)).emit('gate:cue', message);
    }
  }

  // ------------------------------------------------------------------------ stepping through the wormhole

  const crossingOf = (player: Player, at: OnHorizon | null) => (player.crossing = { whoosh: 1 + Math.floor(Math.random() * WHOOSHES), at, heard: false, since: clock.now() });
  const whooshCue = (player: Player, planetId: number, at: OnHorizon | null): CueMessage => ({ planetId, name: 'travelWormhole', n: player.crossing?.whoosh ?? 1, delayMs: 0, by: player.id, ...(at ? { at } : {}) });
  /**
   * Someone goes through: everyone on both worlds hears the same whoosh, and sees the event horizon ripple where they went
   * in, and where they come out (the other way round: one goes in with one's back to the viewer). A character was heard
   * as he stepped in, and is there as he steps out.
   */
  function whoosh(player: Player, planetId: number) {
    const crossing = player.crossing ?? crossingOf(player, null);
    if (planetId === player.planetId) {
      if (!crossing.heard) io.to(room(planetId)).emit('gate:cue', whooshCue(player, planetId, crossing.at));
      crossing.heard = true;
      return;
    }
    const cue = whooshCue(player, planetId, crossing.at && { x: -crossing.at.x, y: crossing.at.y });
    if (player.character) player.arriving = { cue, timer: setTimeout(() => arrived(player, null), ARRIVES) };
    else io.to(room(planetId)).emit('gate:cue', cue);
  }
  function arrived(player: Player, at: OnHorizon | null) {
    if (!player.arriving) return;
    const { cue, timer } = player.arriving;
    clearTimeout(timer);
    player.arriving = null;
    player.socket.to(room(cue.planetId)).emit('gate:cue', at ? { ...cue, at } : cue);
  }

  /** The old app's server notices in the planet channels. */
  function notices(before: GateState, after: GateState, actor: Player | undefined) {
    const id = after.planetId;
    const who = actor?.name ?? autoDialers.get(id);
    if (after.phase === 'idle' || (after.direction === 'inbound' && before.direction !== 'inbound')) autoDialers.delete(id);
    if (after.direction === 'inbound' && LINKED.has(after.phase) && !(before.direction === 'inbound' && LINKED.has(before.phase))) {
      say(id, 'alert', 'Incoming offworld activation !');
    }
    // A lock refused on a canon world whose gate is gone: the channel says why.
    if (after.direction === 'outbound' && after.phase === 'failed' && before.phase !== 'failed') {
      const address = glyphLetters(after.dialed.slice(0, ADDRESS_LENGTH));
      const lost = [...planets.values()].find((p) => p.gone && p.gateAddress === address);
      if (lost) say(id, 'alert', `${lost.name}'s gate is gone: ${(lost.lore && LORE_GONE[lost.lore]) || 'it leads nowhere now.'}`);
    }
    // Phases are compared as groups: a step that catches up late can pass several at once.
    const OPEN = new Set(['opening', 'open']);
    if (after.direction === 'outbound' && OPEN.has(after.phase) && !OPEN.has(before.phase) && after.peer !== null) {
      say(id, 'alert', `${who ?? 'Someone'} opened wormhole to ${planetName(after.peer)}`);
    }
    if (OPEN.has(before.phase) && !OPEN.has(after.phase) && after.phase !== 'failing' && before.peer !== null) {
      if (before.direction === 'outbound') {
        say(id, 'alert', who ? `${who} closed wormhole to ${planetName(before.peer)}` : `Wormhole to ${planetName(before.peer)} closed`);
      } else {
        say(id, 'alert', 'Offworld vortex closing');
      }
    }
  }

  // ------------------------------------------------------------------------ connections

  io.on('connection', (socket) => {
    const now = new Date(clock.now());
    const user = sessionUser(deps.repos, socket.request, now);
    // Where they were, unless that planet is gone (deleted, or a canon world whose gate is gone): then the start.
    const was = user ? planets.get(user.currentPlanetId) : undefined;
    const startPlanet = was && !was.gone ? was.id : deps.startPlanetId;
    const role: Role = user ? shownRole(user) : 'guest';
    const player: Player = {
      id: crypto.randomUUID(),
      name: user ? user.username : `Guest${crypto.randomInt(1000, 10_000)}`,
      role,
      planetId: startPlanet,
      userId: user?.id ?? null,
      account: user?.role ?? 'user',
      socket,
      arrivedFrom: null,
      // Gate intents: bursts of 20, 10 a second. Chat: bursts of 5, one every 2 seconds.
      gateBucket: new TokenBucket(20, 10, () => clock.now()),
      chatBucket: new TokenBucket(5, 0.5, () => clock.now()),
      // His moves: bursts of 40, 25 a second (the page sends 15 at most).
      character: null,
      crossing: null,
      arriving: null,
      characterBucket: new TokenBucket(40, 25, () => clock.now()),
      guesses: guessesOf(addressOf(socket, deps.trustProxy ?? false)),
    };
    players.set(socket.id, player);
    socket.join(room(player.planetId));
    snapshotFor(player);
    broadcastPresence();
    say('global', 'info', `${player.name} connected`);
    say(player.planetId, 'info', `${player.name} joined ${planetName(player.planetId)}`);

    const gateIntent = (event: GateEvent): Ack => {
      const result = runtime.apply(event, player);
      const outcome = result.outcome;
      if (outcome.kind === 'ignored') return { ok: false, error: 'ignored', reason: outcome.reason };
      if (outcome.kind === 'travel') travel(player, outcome.to);
      return { ok: true, outcome: outcome.kind };
    };

    on(socket, 'gate:press', player.gateBucket, ({ glyph }) => {
      dialers.set(player.planetId, player.guesses);
      return gateIntent({ type: 'pressGlyph', planetId: player.planetId, glyph });
    });
    on(socket, 'gate:queue', player.gateBucket, ({ glyphs }) =>
      gateIntent({ type: 'queueGlyphs', planetId: player.planetId, glyphs }),
    );
    on(socket, 'gate:activate', player.gateBucket, () => {
      dialers.set(player.planetId, player.guesses);
      const gate = runtime.gate(player.planetId);
      const canCloseInbound =
        player.arrivedFrom !== null && gate?.direction === 'inbound' && gate.peer === player.arrivedFrom;
      const ack = gateIntent({ type: 'pressActivate', planetId: player.planetId, canCloseInbound });
      if (runtime.gate(player.planetId)?.auto) autoDialers.set(player.planetId, player.name);
      return ack;
    });
    on(socket, 'gate:iris', player.gateBucket, () => {
      // As in the old app, only logged-in players may work the iris; the iris of a player's planet (an admin's
      // choice), only its owner and the super admin (access.ts).
      if (player.userId === null) return { ok: false, error: 'not_allowed', reason: 'log_in' };
      const account = { id: player.userId, role: player.account };
      if (!mayWorkIris(superAdmin, account, planets.get(player.planetId)?.ownerId ?? null)) return { ok: false, error: 'not_allowed', reason: 'not_yours' };
      return gateIntent({ type: 'toggleIris', planetId: player.planetId });
    });
    on(socket, 'gate:enter', player.gateBucket, ({ at, behind, vortex }) => {
      // (Caught in the vortex: only a character can be. No step through, so no whoosh.)
      if (vortex) {
        const { character } = player;
        if (!character) return { ok: false, error: 'ignored', reason: 'no_character' };
        const ack = gateIntent({ type: 'enterWormhole', planetId: player.planetId, vortex });
        if (ack.ok) leaveBoots(player, character);
        return ack;
      }
      // (A character's: the step in just before.)
      if (!player.crossing?.heard || clock.now() - player.crossing.since > ARRIVES) crossingOf(player, at ?? null);
      const ack = gateIntent({ type: 'enterWormhole', planetId: player.planetId, ...(behind ? { behind } : {}) });
      player.crossing = null;
      return ack;
    });
    on(socket, 'gate:touch', player.gateBucket, ({ planetId, way, at }) => {
      if (planetId !== player.planetId || !player.character) return { ok: false, error: 'ignored', reason: 'elsewhere' };
      if (way === 'out') {
        if (player.arriving?.cue.planetId !== planetId) return { ok: false, error: 'ignored', reason: 'not_arriving' };
        arrived(player, at);
        return { ok: true };
      }
      const gate = runtime.gate(planetId);
      if (gate?.phase !== 'open' || gate.iris?.closed) return { ok: false, error: 'ignored', reason: 'no_wormhole' };
      if (player.crossing && clock.now() - player.crossing.since < STEPS_IN) return { ok: false, error: 'ignored', reason: 'too_soon' };
      crossingOf(player, at);
      whoosh(player, planetId);
      return { ok: true };
    });
    on(socket, 'character:move', player.characterBucket, ({ planetId, state }) => {
      // (Sent before their page knew they had travelled.)
      if (planetId !== player.planetId) return { ok: false, error: 'ignored', reason: 'elsewhere' };
      if (!state) characterGone(player);
      else {
        const came = !player.character;
        player.character = state;
        if (came) {
          const others = [...players.values()].filter((p) => p !== player && p.planetId === planetId && p.character);
          socket.emit('characters', { planetId, all: true, characters: others.map((p) => ({ id: p.id, state: p.character })) });
          const left = bootsOn(planetId);
          if (left.length > 0) socket.emit('boots', { planetId, boots: left });
        }
        characterMoved(player);
      }
      return { ok: true };
    });
    on(socket, 'chat:send', player.chatBucket, ({ channel, text }) => {
      say(channel === 'global' ? 'global' : player.planetId, 'message', text, player);
      return { ok: true };
    });

    socket.on('disconnect', () => {
      if (player.arriving) clearTimeout(player.arriving.timer);
      player.arriving = null;
      characterGone(player);
      players.delete(socket.id);
      broadcastPresence();
      say(player.planetId, 'info', `${player.name} left ${planetName(player.planetId)}`);
      say('global', 'info', `${player.name} disconnected`);
    });
  });

  /** Moves a player through the wormhole: new room, saved location, fresh snapshot. */
  function travel(player: Player, to: number) {
    const from = player.planetId;
    characterGone(player);
    player.socket.leave(room(from));
    say(from, 'info', `${player.name} left ${planetName(from)}`);
    player.planetId = to;
    player.arrivedFrom = from;
    player.socket.join(room(to));
    if (player.userId !== null) deps.repos.users.setCurrentPlanet(player.userId, to);
    // A hidden world is in the address book of whoever has been there, whoever dialled it (a guest's, until they leave).
    const found = !!planets.get(to)?.hidden && player.userId !== null && deps.repos.discoveries.add(player.userId, to, new Date(clock.now()).toISOString());
    snapshotFor(player);
    broadcastPresence();
    say(to, 'info', `${player.name} joined ${planetName(to)}`);
    if (found) {
      say(to, 'alert', `${player.name} discovered ${planetName(to)}: its address is now in their address book`);
      for (const other of players.values()) if (other !== player && other.userId === player.userId) other.socket.emit('planets:changed');
    }
  }

  return {
    io,
    planetsChanged() {
      runtime.setPlanets(loadPlanets());
      io.emit('planets:changed');
    },
    signOut(userId) {
      for (const player of [...players.values()]) if (player.userId === userId) player.socket.disconnect(true);
    },
    accountChanged(userId) {
      const user = deps.repos.users.findById(userId);
      if (!user) return;
      let seen = false;
      for (const player of players.values()) {
        if (player.userId !== userId) continue;
        player.account = user.role;
        player.role = shownRole(user);
        seen = true;
      }
      if (seen) broadcastPresence();
    },
    close() {
      if (sending) clearTimeout(sending);
      for (const p of players.values()) if (p.arriving) clearTimeout(p.arriving.timer);
      runtime.stop();
      return new Promise((resolve) => {
        io.close(() => resolve());
      });
    },
  };
}

/**
 * Registers a client event: payload checked with its zod schema, rate-limited, answered through the ack
 * (if the client asked for one). A handler error is logged and answered as `ignored`, never thrown.
 */
function on<E extends ClientEventName>(
  socket: Socket<ClientToServer, ServerToClient>,
  event: E,
  bucket: TokenBucket,
  handler: (payload: ClientPayload<E>) => Ack,
) {
  const listener = (payload: unknown, ack?: unknown) => {
    const reply = typeof ack === 'function' ? (ack as (a: Ack) => void) : () => {};
    if (!bucket.take()) return reply({ ok: false, error: 'rate_limited' });
    const parsed = clientEvents[event].safeParse(payload);
    if (!parsed.success) return reply({ ok: false, error: 'invalid' });
    try {
      reply(handler(parsed.data as ClientPayload<E>));
    } catch (error) {
      console.error('[realtime]', event, error);
      reply({ ok: false, error: 'ignored', reason: 'server_error' });
    }
  };
  (socket as unknown as { on(e: string, l: (...args: unknown[]) => void): void }).on(event, listener);
}

/** A player's IP address: behind CapRover's nginx, the one it adds last to X-Forwarded-For. */
function addressOf(socket: Socket, trustProxy: boolean): string {
  const said = trustProxy ? String(socket.handshake.headers['x-forwarded-for'] ?? '').split(',').pop()!.trim() : '';
  return said || socket.handshake.address;
}

/** Browsers send Origin on the handshake: it must be this site (no cross-site sockets). */
function sameOrigin(req: IncomingMessage): string | null {
  const origin = req.headers.origin;
  if (origin === undefined) return null;
  try {
    return new URL(origin).host === req.headers.host ? null : 'bad origin';
  } catch {
    return 'bad origin';
  }
}
