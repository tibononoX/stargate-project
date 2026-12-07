import type { AddressInfo } from 'node:net';
import {
  PROTOCOL_VERSION,
  TIMINGS,
  dialSequence,
  glyphById,
  glyphByLetter,
  type Ack,
  type BootsMessage,
  type CharacterState,
  type CharactersMessage,
  type ChatMessage,
  type ClientToServer,
  type CueMessage,
  type GateState,
  type ServerToClient,
  type Snapshot,
  type Timings,
} from '@stargate/shared';
import request from 'supertest';
import { io as connect, type Socket } from 'socket.io-client';
import { afterEach, describe, expect, it } from 'vitest';
import { hashToken } from '../src/auth/sessions.js';
import { ensureHiddenGates, hiddenWorldAt } from '../src/db/hidden.js';
import { toPlanetInfo } from '../src/db/repositories.js';
import { attachRealtime, type Realtime, type RealtimeDeps } from '../src/realtime/server.js';
import { testApp } from './helpers.js';

type Client = Socket<ServerToClient, ClientToServer>;

/** Every duration divided by 100: a full EARTH dial takes a few dozen milliseconds. */
function scaled(t: Timings, factor = 0.01): Timings {
  const scale = (v: unknown): unknown =>
    typeof v === 'number' ? v * factor : Object.fromEntries(Object.entries(v as object).map(([k, x]) => [k, scale(x)]));
  return scale(t) as Timings;
}

const open: { realtime: Realtime; clients: Client[]; close: () => Promise<void> }[] = [];
afterEach(async () => {
  while (open.length > 0) await open.pop()!.close();
});

async function start(options: Pick<RealtimeDeps, 'timings' | 'superAdmin' | 'guesses'> = {}) {
  const t = testApp();
  const http = t.app.listen(0);
  await new Promise<void>((resolve) => http.once('listening', () => resolve()));
  const realtime = attachRealtime(http, { repos: t.repos, startPlanetId: 1, timings: scaled(TIMINGS), superAdmin: null, ...options });
  const url = `http://localhost:${(http.address() as AddressInfo).port}`;
  const clients: Client[] = [];
  open.push({
    realtime,
    clients,
    close: async () => {
      for (const c of clients) c.disconnect();
      await realtime.close();
    },
  });

  let sessions = 0;
  /** A logged-in player: a user and a session made directly in the database. */
  function account(username: string, currentPlanetId = 1, id?: number) {
    const user = t.repos.users.create({
      ...(id === undefined ? {} : { id }),
      username,
      email: `${username.toLowerCase()}@example.test`,
      passwordHash: 'unused',
      createdAt: '2026-12-03T12:00:00.000Z',
      currentPlanetId,
    });
    const token = `token-${++sessions}`;
    t.repos.sessions.create({
      tokenHash: hashToken(token),
      userId: user.id,
      createdAt: '2026-12-03T12:00:00.000Z',
      expiresAt: '2099-01-01T00:00:00.000Z',
    });
    return { user, cookie: `sg_session=${token}` };
  }

  /** Connects and waits for the first snapshot. Records every event it gets. */
  async function join(cookie?: string, headers: Record<string, string> = {}) {
    const socket: Client = connect(url, {
      transports: ['websocket'],
      forceNew: true,
      extraHeaders: { ...(cookie ? { cookie } : {}), ...headers },
    });
    clients.push(socket);
    const seen = { states: [] as { planetId: number; gate: GateState }[], cues: [] as CueMessage[], chat: [] as ChatMessage[], snapshots: [] as Snapshot[] };
    socket.on('gate:state', (m) => seen.states.push(m));
    socket.on('gate:cue', (m) => seen.cues.push(m));
    socket.on('chat:message', (m) => seen.chat.push(m));
    socket.on('world:snapshot', (s) => seen.snapshots.push(s));
    const snapshot = await new Promise<Snapshot>((resolve, reject) => {
      socket.once('world:snapshot', resolve);
      socket.once('connect_error', reject);
    });
    const send = <E extends keyof ClientToServer>(event: E, payload: Parameters<ClientToServer[E]>[0]) =>
      new Promise<Ack>((resolve) => (socket.emit as (e: string, p: unknown, a: (x: Ack) => void) => void)(event, payload, resolve));
    /**
     * Waits for a state of this gate that matches: the latest one already received, or any received
     * after the call (short phases can be replaced before the test looks).
     */
    const waitGate = (planetId: number, ok: (g: GateState) => boolean, ms = 2000) => {
      const latest = seen.states.findLastIndex((s) => s.planetId === planetId);
      const from = latest === -1 ? seen.states.length : latest;
      return waitFor(() => seen.states.slice(from).find((s) => s.planetId === planetId && ok(s.gate))?.gate, ms).catch(() => {
        const phases = seen.states.filter((s) => s.planetId === planetId).map((s) => s.gate.phase);
        throw new Error(`gate ${planetId} never matched; it went through: ${phases.join(' > ')}`);
      });
    };
    return { socket, snapshot, seen, send, waitGate };
  }

  /** Presses each glyph and waits for its chevron (the server ignores presses while one is encoding). */
  async function dial(player: Awaited<ReturnType<typeof join>>, letters: string) {
    const planetId = player.snapshot.planetId;
    for (const [i, letter] of [...letters].entries()) {
      expect(await player.send('gate:press', { glyph: glyphByLetter(letter)!.id })).toEqual({ ok: true, outcome: 'done' });
      if (i < 6) await player.waitGate(planetId, (g) => g.phase === 'dialing' && g.chevrons === i + 1);
    }
  }

  /** EARTH mode: queue the whole sequence, then the red button starts the auto-dial. */
  async function autoDial(player: Awaited<ReturnType<typeof join>>, letters: string) {
    const glyphs = [...letters].map((l) => glyphByLetter(l)!.id);
    expect(await player.send('gate:queue', { glyphs })).toEqual({ ok: true, outcome: 'done' });
    expect(await player.send('gate:activate', {})).toEqual({ ok: true, outcome: 'done' });
  }

  return { ...t, url, realtime, account, join, dial, autoDial };
}

async function waitFor<T>(get: () => T | undefined, ms = 2000): Promise<T> {
  const end = Date.now() + ms;
  for (;;) {
    const value = get();
    if (value !== undefined) return value;
    if (Date.now() > end) throw new Error('timed out waiting');
    await new Promise((r) => setTimeout(r, 5));
  }
}

const EARTH = 1;
const ABYDOS = 2;

describe('joining', () => {
  it('a guest gets a name, starts on Earth, and sees the gate, players and chat', async () => {
    const s = await start();
    const guest = await s.join();
    expect(guest.snapshot).toMatchObject({ protocol: PROTOCOL_VERSION, planetId: EARTH, planet: null, you: { role: 'guest', userId: null, planetId: EARTH } });
    expect(guest.snapshot.you.name).toMatch(/^Guest\d{4}$/);
    expect(guest.snapshot.gate).toMatchObject({ planetId: EARTH, phase: 'idle', iris: { closed: false } });
    expect(guest.snapshot.players).toEqual([
      { id: guest.snapshot.you.id, name: guest.snapshot.you.name, role: 'guest', planetId: EARTH },
    ]);
    // The notices about this arrival come right after the snapshot.
    await waitFor(() => (guest.seen.chat.length >= 2 ? true : undefined));
    expect(guest.seen.chat.map((m) => [m.channel, m.kind, m.text])).toEqual([
      ['global', 'info', `${guest.snapshot.you.name} connected`],
      [EARTH, 'info', `${guest.snapshot.you.name} joined Earth`],
    ]);
  });

  it('a logged-in player gets their name and role from the session and starts where they were', async () => {
    const s = await start();
    const { user, cookie } = s.account('Hammond', ABYDOS);
    const player = await s.join(cookie);
    expect(player.snapshot.you).toMatchObject({ name: 'Hammond', role: 'user', userId: user.id, planetId: ABYDOS });
    expect(player.snapshot.gate.iris).toBeNull(); // Abydos has no iris
  });

  it('everyone sees players come and go', async () => {
    const s = await start();
    const a = await s.join();
    const presence: number[] = [];
    a.socket.on('presence', (m) => presence.push(m.players.length));
    const b = await s.join();
    await waitFor(() => (presence.at(-1) === 2 ? true : undefined));
    b.socket.disconnect();
    await waitFor(() => (presence.at(-1) === 1 ? true : undefined));
    await waitFor(() => a.seen.chat.find((m) => m.text === `${b.snapshot.you.name} disconnected`));
  });

  it("a new password signs the account out everywhere: its sockets are cut, nobody else's", async () => {
    const s = await start();
    const { user, cookie } = s.account('Hammond');
    const tabs = [await s.join(cookie), await s.join(cookie)];
    const guest = await s.join();
    const reasons: string[] = [];
    for (const tab of tabs) tab.socket.on('disconnect', (reason) => reasons.push(reason));
    s.realtime.signOut(user.id);
    await waitFor(() => (reasons.length === 2 ? true : undefined));
    // The server's own disconnect: the page reconnects by itself, with what its cookie now says (web lib/socket.ts).
    expect(reasons).toEqual(['io server disconnect', 'io server disconnect']);
    expect(guest.socket.connected).toBe(true);
  });

  it('refuses a socket opened from another site', async () => {
    const s = await start();
    await expect(s.join(undefined, { origin: 'https://evil.test' })).rejects.toThrow();
  });
});

describe('dialling, travel and the iris', () => {
  it('dials from Earth to Abydos: both rooms follow, the wormhole opens, the player travels and is saved there', async () => {
    // (The gates' sound later than a late timer: 4 ms after they open, scaled as the rest.)
    const s = await start({ timings: { ...scaled(TIMINGS), openSound: 500 } });
    const { user, cookie } = s.account('Hammond', EARTH);
    const dialer = await s.join(cookie);
    const watcher = await s.join(s.account('Daniel', ABYDOS).cookie);
    const earth = toPlanetInfo(s.repos.planets.findById(EARTH)!);
    const abydos = toPlanetInfo(s.repos.planets.findById(ABYDOS)!);

    // Earth dials in EARTH mode: the sequence is queued, the red button starts the auto-dial, and the
    // gate opens by itself once locked.
    await s.autoDial(dialer, dialSequence(earth, abydos)!);
    await waitFor(() => dialer.seen.cues.find((c) => c.name === 'startAutoDial'));
    await dialer.waitGate(EARTH, (g) => g.phase === 'open', 5000);
    // The destination saw our chevrons, then the lock, and got the alert.
    expect(watcher.seen.states.some((m) => m.gate.phase === 'dialing' && m.gate.direction === 'inbound')).toBe(true);
    expect(watcher.seen.states.some((m) => m.gate.direction === 'inbound' && m.gate.chevrons === 6)).toBe(true);
    await waitFor(() => watcher.seen.chat.find((m) => m.channel === ABYDOS && m.text === 'Incoming offworld activation !'));
    await watcher.waitGate(ABYDOS, (g) => g.phase === 'open');
    await waitFor(() => dialer.seen.chat.find((m) => m.text === 'Hammond opened wormhole to Abydos'));
    // (By the server's clock, as the picture is: however late the page reads it.)
    const opens = watcher.seen.cues.find((c) => c.name === 'gateOpen' && c.planetId === ABYDOS)!;
    const opening = watcher.seen.states.find((m) => m.planetId === ABYDOS && m.gate.phase === 'opening')!;
    expect(opens.due! - opening.gate.since).toBeCloseTo(500);

    expect(await dialer.send('gate:enter', {})).toEqual({ ok: true, outcome: 'travel' });
    const arrived = await waitFor(() => dialer.seen.snapshots.at(-1)?.planetId === ABYDOS ? dialer.seen.snapshots.at(-1) : undefined);
    expect(arrived.gate).toMatchObject({ phase: 'open', direction: 'inbound', peer: EARTH });
    expect(arrived.players.find((p) => p.name === 'Hammond')?.planetId).toBe(ABYDOS);
    expect(s.repos.users.findById(user.id)!.currentPlanetId).toBe(ABYDOS);
    await waitFor(() => watcher.seen.cues.find((c) => c.name === 'travelWormhole'));
    await waitFor(() => watcher.seen.chat.find((m) => m.text === 'Hammond joined Abydos'));

    // The traveller may close the wormhole from this side; the player who was already there may not.
    expect(await watcher.send('gate:activate', {})).toEqual({ ok: false, error: 'ignored', reason: 'inbound' });
    expect(await dialer.send('gate:activate', {})).toEqual({ ok: true, outcome: 'done' });
    await watcher.waitGate(ABYDOS, (g) => g.phase === 'idle');
    expect(watcher.seen.cues.some((c) => c.name === 'gateClose' && c.planetId === ABYDOS)).toBe(true);
    await waitFor(() => watcher.seen.chat.find((m) => m.channel === ABYDOS && m.text === 'Offworld vortex closing'));
  });

  it("a planet whose gate is gone (a canon world's) can't be dialled: the dial fails, nothing reaches it", async () => {
    const s = await start();
    const gone = s.repos.planets.create({ name: 'Vorash', seed: 77, frontColor: 'a', midColor: 'b', skyColor: 'c', gateAddress: 'cEjFWH', pooGlyphId: 30, dialMode: 'dhd', ownerId: null, lore: 'Vorash', gone: true });
    s.realtime.planetsChanged();
    const dialer = await s.join(s.account('Daniel', ABYDOS).cookie);
    const abydos = toPlanetInfo(s.repos.planets.findById(ABYDOS)!);
    await s.dial(dialer, gone.gateAddress + glyphById(abydos.poo)!.letter);
    // The lock is refused, as for an address that leads nowhere; it never seals nor locks; the channel says why.
    await dialer.waitGate(ABYDOS, (g) => g.phase === 'failed', 5000);
    expect(dialer.seen.states.some((m) => m.planetId === ABYDOS && ['sealing', 'locked', 'open'].includes(m.gate.phase))).toBe(false);
    await waitFor(() => dialer.seen.chat.find((m) => m.channel === ABYDOS && m.text.startsWith("Vorash's gate is gone: Its star")));
  });

  it('sends a player whose planet is gone to the start planet', async () => {
    const s = await start();
    const { cookie } = s.account('Daniel', ABYDOS);
    s.repos.planets.setGone(ABYDOS, true);
    s.realtime.planetsChanged();
    const player = await s.join(cookie);
    expect(player.snapshot.planetId).toBe(EARTH);
  });

  it('runs timeouts on the server: a lock nobody opens resets both gates without any client', async () => {
    const s = await start();
    const dialer = await s.join(s.account('Hammond', ABYDOS).cookie);
    const watcher = await s.join(); // a guest on Earth
    await s.dial(dialer, `${s.repos.planets.findById(EARTH)!.gateAddress}n`);
    await watcher.waitGate(EARTH, (g) => g.phase === 'locked');
    dialer.socket.disconnect(); // nobody left on Abydos
    await watcher.waitGate(EARTH, (g) => g.phase === 'idle');
    const phases = watcher.seen.states.filter((m) => m.planetId === EARTH).map((m) => m.gate.phase);
    // A late timer catches up in one step (the room may get 'idle' without 'failing'); the cues are all sent.
    const after = phases.slice(phases.indexOf('locked') + 1);
    expect(after.at(-1)).toBe('idle');
    expect(after.every((p) => p === 'failing' || p === 'idle')).toBe(true);
    expect(watcher.seen.cues.filter((c) => c.planetId === EARTH).map((c) => c.name)).toContain('dialFail');
  });

  it('the iris: logged-in players only; a closed iris stops travellers', async () => {
    const s = await start();
    const guard = await s.join(s.account('Hammond', EARTH).cookie);
    const guest = await s.join();
    expect(await guest.send('gate:iris', {})).toEqual({ ok: false, error: 'not_allowed', reason: 'log_in' });
    expect(await guard.send('gate:iris', {})).toEqual({ ok: true, outcome: 'done' });
    await guest.waitGate(EARTH, (g) => g.iris?.closed === true && g.iris.movingUntil === null);

    const traveller = await s.join(s.account('Daniel', ABYDOS).cookie);
    await s.dial(traveller, `${s.repos.planets.findById(EARTH)!.gateAddress}n`);
    await traveller.waitGate(ABYDOS, (g) => g.phase === 'locked');
    await traveller.send('gate:activate', {});
    await traveller.waitGate(ABYDOS, (g) => g.phase === 'open');
    expect(await traveller.send('gate:enter', {})).toEqual({ ok: true, outcome: 'irisHit' });
    // The traveller hears their death; Earth hears the hit; only the traveller gets the "actor" cues.
    await waitFor(() => traveller.seen.cues.find((c) => c.name === 'death'));
    await waitFor(() => guard.seen.cues.find((c) => c.name === 'irisHit' && c.planetId === EARTH));
    expect(guard.seen.cues.some((c) => c.name === 'death')).toBe(false);
    expect(traveller.seen.snapshots).toHaveLength(1); // still on Abydos
  });

  it("a player's planet's own iris (an admin's choice): its owner and the super admin work it, nobody else", async () => {
    const s = await start({ superAdmin: 900 });
    const owner = s.account('Carter');
    const planet = s.repos.planets.create({ name: 'Froid-3', seed: 42, frontColor: 'w', midColor: 'w', skyColor: 'b', gateAddress: 'MNOPQR', pooGlyphId: 26, dialMode: 'dhd', ownerId: owner.user.id, hasIris: true });
    s.realtime.planetsChanged();
    s.repos.users.setCurrentPlanet(owner.user.id, planet.id);
    const other = s.account('Teal', planet.id);
    const boss = s.account('Boss', planet.id, 900);
    const carter = await s.join(owner.cookie);
    expect(carter.snapshot.planetId).toBe(planet.id);
    expect(carter.snapshot.gate.iris).toEqual({ closed: false, movingUntil: null });
    expect(await (await s.join(other.cookie)).send('gate:iris', {})).toEqual({ ok: false, error: 'not_allowed', reason: 'not_yours' });
    expect(await carter.send('gate:iris', {})).toEqual({ ok: true, outcome: 'done' });
    await carter.waitGate(planet.id, (g) => g.iris?.closed === true && g.iris.movingUntil === null);
    const chief = await s.join(boss.cookie);
    expect(chief.snapshot.you.role).toBe('admin'); // the super admin shows as an admin
    expect(await chief.send('gate:iris', {})).toEqual({ ok: true, outcome: 'done' });
    await carter.waitGate(planet.id, (g) => g.iris?.closed === false && g.iris.movingUntil === null);
    // Taken away while closed: gone at once (no closed iris left behind to stop travellers); back, open.
    expect(await carter.send('gate:iris', {})).toEqual({ ok: true, outcome: 'done' });
    await carter.waitGate(planet.id, (g) => g.iris?.closed === true && g.iris.movingUntil === null);
    s.repos.planets.setIris(planet.id, false);
    s.realtime.planetsChanged();
    await carter.waitGate(planet.id, (g) => g.iris === null);
    s.repos.planets.setIris(planet.id, true);
    s.realtime.planetsChanged();
    await carter.waitGate(planet.id, (g) => g.iris?.closed === false);
  });

  it('shows an account made an admin at once, to everyone', async () => {
    const s = await start();
    const { user, cookie } = s.account('Hammond');
    const hammond = await s.join(cookie);
    const watcher = await s.join();
    const seen: string[] = [];
    watcher.socket.on('presence', (m) => seen.push(m.players.find((p) => p.id === hammond.snapshot.you.id)?.role ?? ''));
    s.repos.users.setRole(user.id, 'admin');
    s.realtime.accountChanged(user.id);
    await waitFor(() => (seen.includes('admin') ? true : undefined));
  });

  it('answers bad, ignored and too-fast intents through the ack', async () => {
    const s = await start();
    const p = await s.join();
    expect(await p.send('gate:press', { glyph: 'A' as unknown as number })).toEqual({ ok: false, error: 'invalid' });
    expect(await p.send('gate:press', { glyph: 40 })).toEqual({ ok: false, error: 'ignored', reason: 'not_on_dhd' });
    expect(await p.send('gate:enter', {})).toEqual({ ok: false, error: 'ignored', reason: 'no_wormhole' });
    const answers = await Promise.all(Array.from({ length: 30 }, () => p.send('gate:enter', {})));
    expect(answers.filter((a) => !a.ok && a.error === 'rate_limited').length).toBeGreaterThan(0);
  });
});

describe('chat', () => {
  it('global reaches everyone, the planet channel only that planet; the server names the author', async () => {
    const s = await start();
    const onEarth = await s.join(s.account('Hammond', EARTH).cookie);
    const onAbydos = await s.join(s.account('Daniel', ABYDOS).cookie);
    expect(await onEarth.send('chat:send', { channel: 'global', text: '  Hello all  ' })).toEqual({ ok: true });
    expect(await onEarth.send('chat:send', { channel: 'planet', text: 'Hello Earth' })).toEqual({ ok: true });
    const global = await waitFor(() => onAbydos.seen.chat.find((m) => m.kind === 'message'));
    expect(global).toMatchObject({ channel: 'global', text: 'Hello all', author: { name: 'Hammond', role: 'user' } });
    await waitFor(() => onEarth.seen.chat.find((m) => m.text === 'Hello Earth' && m.channel === EARTH));
    expect(onAbydos.seen.chat.some((m) => m.text === 'Hello Earth')).toBe(false);
  });

  it('refuses a spoofed author, empty or long messages, and floods', async () => {
    const s = await start();
    const p = await s.join();
    const send = (payload: unknown) => p.send('chat:send', payload as { channel: 'global'; text: string });
    expect(await send({ channel: 'global', text: 'hi', author: 'Tibuntu' })).toEqual({ ok: false, error: 'invalid' });
    expect(await send({ channel: 'global', text: '   ' })).toEqual({ ok: false, error: 'invalid' });
    expect(await send({ channel: 'global', text: 'x'.repeat(301) })).toEqual({ ok: false, error: 'invalid' });
    const s2 = await start();
    const q = await s2.join();
    const answers = await Promise.all(Array.from({ length: 8 }, (_, i) => q.send('chat:send', { channel: 'global', text: `m${i}` })));
    expect(answers.filter((a) => a.ok)).toHaveLength(5);
  });

  it('a new player gets the recent messages of Global and of their planet', async () => {
    const s = await start();
    const a = await s.join(s.account('Hammond', EARTH).cookie);
    await a.send('chat:send', { channel: 'planet', text: 'only on Earth' });
    const b = await s.join(s.account('Daniel', ABYDOS).cookie);
    const c = await s.join(s.account('Sam', EARTH).cookie);
    expect(b.snapshot.chat.some((m) => m.text === 'only on Earth')).toBe(false);
    expect(c.snapshot.chat.some((m) => m.text === 'only on Earth')).toBe(true);
  });
});

describe('hidden worlds (db/hidden.ts)', () => {
  const abydosPoo = glyphById(40)!.letter;
  /** A server with hidden worlds, the address of one: none of the listed planets' has its first glyph, so dialling it points to none of them on the way. */
  async function hiding(options: Parameters<typeof start>[0] = {}) {
    const s = await start(options);
    ensureHiddenGates(s.repos, 30);
    const listed = s.repos.planets.list().map((p) => p.gateAddress).join('');
    const { address } = s.db.prepare<[], { address: string }>('SELECT address FROM hidden_gates').all().find((g) => !listed.includes(g.address[0]!))!;
    return { ...s, address };
  }

  it('say nothing until the point of origin is in, then answer; who goes there knows them, followers too, a guest for now', async () => {
    const s = await hiding();
    const { user, cookie } = s.account('Hammond', ABYDOS);
    const dialer = await s.join(cookie);
    const follower = s.account('Sam', ABYDOS);
    const sam = await s.join(follower.cookie);
    await s.dial(dialer, s.address);
    expect(dialer.seen.states.every((m) => m.gate.peer === null)).toBe(true);
    expect(s.repos.planets.findByAddress(s.address)).toBeUndefined();
    await dialer.send('gate:press', { glyph: glyphByLetter(abydosPoo)!.id });
    await dialer.waitGate(ABYDOS, (g) => g.phase === 'locked');
    const planet = s.repos.planets.findByAddress(s.address)!;
    expect(planet.hidden).toBe(true);
    await dialer.send('gate:activate', {});
    await dialer.waitGate(ABYDOS, (g) => g.phase === 'open' && g.peer === planet.id);
    // Opening it is not having been there.
    expect(s.repos.discoveries.has(user.id, planet.id)).toBe(false);
    for (const [p, id] of [[dialer, user.id], [sam, follower.user.id]] as const) {
      expect(await p.send('gate:enter', {})).toEqual({ ok: true, outcome: 'travel' });
      const there = await waitFor(() => p.seen.snapshots.find((x) => x.planetId === planet.id));
      expect(there.planet).toMatchObject({ id: planet.id, name: planet.name, address: s.address, hidden: true });
      expect(s.repos.discoveries.has(id, planet.id)).toBe(true);
      await waitFor(() => p.seen.chat.find((m) => m.channel === planet.id && m.text.includes(`discovered ${planet.name}`)));
    }
    // Back later: they start there, with the planet.
    expect((await s.join(cookie)).snapshot).toMatchObject({ planetId: planet.id, planet: { id: planet.id } });
  });

  it('say nothing to a wrong point of origin, nor to themselves', async () => {
    const s = await hiding();
    const p = await s.join(s.account('Hammond', ABYDOS).cookie);
    const other = 'BCDEFGHIJKL'.split('').find((l) => !s.address.includes(l) && l !== abydosPoo)!;
    await s.dial(p, s.address + other);
    await p.waitGate(ABYDOS, (g) => g.phase === 'failed' && g.peer === null);
    expect(s.repos.planets.findByAddress(s.address)).toBeUndefined();
    const planet = hiddenWorldAt(s.repos, s.address)!;
    s.realtime.planetsChanged();
    const there = await s.join(s.account('Sam', planet.id).cookie);
    await s.dial(there, s.address + glyphById(planet.pooGlyphId)!.letter);
    await there.waitGate(planet.id, (g) => g.phase === 'failed' && g.peer === null);
  });

  it('stop answering whoever has tried too many wrong addresses (no script finds them); the listed planets still do', async () => {
    const s = await hiding({ guesses: { burst: 1, perSecond: 0.0001 } });
    const p = await s.join(s.account('Hammond', ABYDOS).cookie);
    const failed = async (address: string) => {
      await s.dial(p, address + abydosPoo);
      await p.waitGate(ABYDOS, (g) => g.phase === 'failed');
      await p.send('gate:activate', {});
      await p.waitGate(ABYDOS, (g) => g.phase === 'idle');
    };
    await failed('MNOPQR');
    await new Promise((r) => setTimeout(r, 1000)); // (the presses' own limit)
    await failed(s.address);
    expect(s.repos.planets.findByAddress(s.address)).toBeUndefined();
    await new Promise((r) => setTimeout(r, 1000));
    await s.dial(p, s.repos.planets.findById(EARTH)!.gateAddress + abydosPoo);
    await p.waitGate(ABYDOS, (g) => g.phase === 'locked' && g.peer === EARTH);
  });
});

describe('new planets', () => {
  it('a signup makes the planet dialable at once and tells clients to refetch', async () => {
    const s = await start();
    const p = await s.join();
    let changed = 0;
    p.socket.on('planets:changed', () => changed++);
    // The app was built without the hook: wire it like index.ts does.
    const res = await request(s.url)
      .post('/api/auth/signup')
      .send({
        username: 'Carter',
        email: 'carter@example.test',
        password: 'correct horse battery',
        planet: { name: 'Chulak', seed: 1, colors: { front: 'red', mid: 'red', sky: 'red' }, dialMode: 'dhd' },
      });
    expect(res.status).toBe(201);
    s.realtime.planetsChanged();
    await waitFor(() => (changed > 0 ? true : undefined));
    await s.autoDial(p, 'MNOPQRA'); // Earth's point of origin is A
    await p.waitGate(EARTH, (g) => g.peer === res.body.user.planetId, 5000);
  });
});

describe('the characters (experimental)', () => {
  const standing: CharacterState = { x: -2.6, z: 4.4, over: 0, vx: 0, vy: 0, vz: 0, facing: 0.35, goX: 0, goZ: 0, pace: 'run', jump: false, crouch: false, act: null, figure: 'man' };
  type Player = Awaited<ReturnType<Awaited<ReturnType<typeof start>>['join']>>;
  /** What a page was told of the others' characters, and where it has them. */
  function watch(player: Player) {
    const messages: CharactersMessage[] = [];
    const others = new Map<string, CharacterState>();
    player.socket.on('characters', (m) => {
      messages.push(m);
      if (m.all) others.clear();
      for (const c of m.characters) if (c.state) others.set(c.id, c.state);
      else others.delete(c.id);
    });
    return { messages, others };
  }
  const move = (player: Player, state: CharacterState | null, planetId = EARTH) => player.send('character:move', { planetId, state });
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));

  it('are seen by the players of the planet who have theirs on, as they come, move, and are turned off', async () => {
    const s = await start();
    const [a, b, without, elsewhere] = [await s.join(), await s.join(), await s.join(), await s.join(s.account('Daniel', ABYDOS).cookie)];
    const [seenByA, seenByB, seenWithout, seenElsewhere] = [watch(a), watch(b), watch(without), watch(elsewhere)];
    const idA = a.snapshot.you.id;
    expect(await move(a, standing)).toEqual({ ok: true });
    await move(elsewhere, standing, ABYDOS);
    await pause(90);
    // One who comes is told of those already there, at once; they, of him.
    await move(b, { ...standing, x: 3 });
    await waitFor(() => (seenByB.others.size === 1 ? true : undefined));
    expect(seenByB.messages[0]).toEqual({ planetId: EARTH, all: true, characters: [{ id: idA, state: standing }] });
    await waitFor(() => (seenByA.others.size === 1 ? true : undefined));
    expect(seenByA.others.get(b.snapshot.you.id)!.x).toBe(3);
    const walking: CharacterState = { ...standing, x: 1, vx: 1.7, goX: 1, facing: 1.57, figure: 'woman' };
    await move(a, walking);
    await waitFor(() => (seenByB.others.get(idA)?.x === 1 ? true : undefined));
    expect(seenByB.others.get(idA)).toEqual(walking);
    await move(a, null);
    await waitFor(() => (seenByB.others.size === 0 ? true : undefined));
    // Nobody is sent their own; without a character, or elsewhere, nothing of them.
    expect(seenByA.messages.flatMap((m) => m.characters).some((c) => c.id === idA)).toBe(false);
    expect(seenWithout.messages).toEqual([]);
    expect(seenElsewhere.messages.flatMap((m) => m.characters)).toEqual([]);
  });

  it('leave the planet with their player: through the gate, or gone', async () => {
    const s = await start();
    const a = await s.join(s.account('Hammond').cookie);
    const b = await s.join();
    const there = await s.join(s.account('Daniel', ABYDOS).cookie);
    const [seenByB, seenThere] = [watch(b), watch(there)];
    const idA = a.snapshot.you.id;
    await move(there, standing, ABYDOS);
    await move(b, standing);
    await move(a, { ...standing, z: -0.4, goZ: -1 });
    await waitFor(() => (seenByB.others.has(idA) ? true : undefined));
    const planet = (id: number) => toPlanetInfo(s.repos.planets.findById(id)!);
    await s.autoDial(a, dialSequence(planet(EARTH), planet(ABYDOS))!);
    await a.waitGate(EARTH, (g) => g.phase === 'open', 5000);
    expect(await a.send('gate:enter', {})).toEqual({ ok: true, outcome: 'travel' });
    await waitFor(() => (seenByB.others.has(idA) ? undefined : true));
    // A move sent before the page knew is not taken for one on the new planet.
    expect(await move(a, standing, EARTH)).toEqual({ ok: false, error: 'ignored', reason: 'elsewhere' });
    expect(seenThere.others.has(idA)).toBe(false);
    await move(a, { ...standing, z: -0.5, goZ: 1 }, ABYDOS);
    await waitFor(() => (seenThere.others.has(idA) ? true : undefined));
    a.socket.disconnect();
    await waitFor(() => (seenThere.others.has(idA) ? undefined : true));
  });

  it('are heard by everyone as they step into the wormhole and out of it, the event horizon rippling where they do', async () => {
    const s = await start();
    const a = await s.join(s.account('Hammond').cookie);
    const b = await s.join();
    const there = await s.join(s.account('Daniel', ABYDOS).cookie);
    const by = a.snapshot.you.id;
    const whooshes = (p: Player) => p.seen.cues.filter((c) => c.name === 'travelWormhole');
    const planet = (id: number) => toPlanetInfo(s.repos.planets.findById(id)!);
    const touch = (way: 'in' | 'out', planetId: number, x = 0.3) => a.send('gate:touch', { planetId, way, at: { x, y: -0.2 } });
    await move(a, standing);
    expect(await touch('in', EARTH)).toEqual({ ok: false, error: 'ignored', reason: 'no_wormhole' });
    await s.autoDial(a, dialSequence(planet(EARTH), planet(ABYDOS))!);
    await a.waitGate(EARTH, (g) => g.phase === 'open', 5000);
    // He steps in: all of them here hear it, him too, the same whoosh; nobody yet on the other side. Once.
    expect(await touch('in', EARTH)).toEqual({ ok: true });
    expect(await touch('in', EARTH)).toEqual({ ok: false, error: 'ignored', reason: 'too_soon' });
    const heard = (await waitFor(() => whooshes(b)[0]))!;
    expect(heard).toMatchObject({ planetId: EARTH, at: { x: 0.3, y: -0.2 }, by });
    expect(heard.n).toBeGreaterThanOrEqual(1);
    expect(heard.n).toBeLessThanOrEqual(7);
    await waitFor(() => whooshes(a)[0]);
    expect(await a.send('gate:enter', {})).toEqual({ ok: true, outcome: 'travel' });
    await pause(40);
    expect(whooshes(there)).toEqual([]);
    // He steps out, on the other side of the gate's middle.
    await move(a, { ...standing, x: -0.8, z: -0.5 }, ABYDOS);
    expect(await touch('out', ABYDOS, -0.3)).toEqual({ ok: true });
    expect(await waitFor(() => whooshes(there)[0])).toEqual({ ...heard, planetId: ABYDOS, at: { x: -0.3, y: -0.2 } });
    expect(await touch('out', ABYDOS)).toEqual({ ok: false, error: 'ignored', reason: 'not_arriving' });
    await pause(40);
    expect([whooshes(a), whooshes(b), whooshes(there)].map((w) => w.length)).toEqual([1, 1, 1]);
    expect(await a.send('gate:touch', { planetId: ABYDOS, way: 'in', at: { x: 4, y: 0 } })).toEqual({ ok: false, error: 'invalid' });
  });

  it('a click through the wormhole is heard on both worlds at once, the same whoosh, its ripple mirrored; one that kills, by those there', async () => {
    const s = await start();
    const a = await s.join(s.account('Hammond').cookie);
    const b = await s.join();
    const there = await s.join(s.account('Daniel', ABYDOS).cookie);
    const whooshes = (p: Player) => p.seen.cues.filter((c) => c.name === 'travelWormhole');
    const planet = (id: number) => toPlanetInfo(s.repos.planets.findById(id)!);
    await s.autoDial(a, dialSequence(planet(EARTH), planet(ABYDOS))!);
    await there.waitGate(ABYDOS, (g) => g.phase === 'open', 5000);
    // The wrong way: those on that world hear it.
    expect(await there.send('gate:enter', { at: { x: 0, y: 0 } })).toEqual({ ok: true, outcome: 'wrongWay' });
    await waitFor(() => whooshes(there)[0]);
    expect(whooshes(b)).toEqual([]);
    // Into its back: the end of them too, on the world that dialled.
    expect(await b.send('gate:enter', { at: { x: 0.2, y: 0 }, behind: true })).toEqual({ ok: true, outcome: 'wrongWay' });
    await waitFor(() => whooshes(a)[0]);
    expect(whooshes(there)).toHaveLength(1);
    for (const p of [a, b]) p.seen.cues.length = 0;
    expect(await a.send('gate:enter', { at: { x: 0.5, y: 0.1 } })).toEqual({ ok: true, outcome: 'travel' });
    const [here, far] = [await waitFor(() => whooshes(b)[0]), await waitFor(() => whooshes(there)[1])];
    expect(here).toMatchObject({ at: { x: 0.5, y: 0.1 }, by: a.snapshot.you.id });
    expect(far).toEqual({ ...here, planetId: ABYDOS, at: { x: -0.5, y: 0.1 } });
  });

  it('are caught by the vortex as a gate opens, the death theirs alone; nobody steps through until it is back in', async () => {
    const s = await start({ timings: { ...scaled(TIMINGS), kawoosh: 400 } });
    const [a, b] = [await s.join(s.account('Hammond').cookie), await s.join()];
    const planet = (id: number) => toPlanetInfo(s.repos.planets.findById(id)!);
    await move(a, standing);
    expect(await a.send('gate:enter', { vortex: true })).toEqual({ ok: false, error: 'ignored', reason: 'no_wormhole' });
    // Who sees the boots left there: those with a character, him too.
    const c = await s.join();
    await move(c, standing);
    const boots = [a, b, c].map((p) => {
      const seen: BootsMessage[] = [];
      p.socket.on('boots', (message) => seen.push(message));
      return seen;
    });
    await s.autoDial(a, dialSequence(planet(EARTH), planet(ABYDOS))!);
    await a.waitGate(EARTH, (g) => g.phase === 'opening', 5000);
    expect(await a.send('gate:enter', {})).toEqual({ ok: false, error: 'ignored', reason: 'no_wormhole' });
    await move(a, { ...standing, x: 0.5, z: 1.5, figure: 'woman' });
    expect(await a.send('gate:enter', { vortex: true })).toEqual({ ok: true, outcome: 'wrongWay' });
    await move(a, null);
    const left = { planetId: EARTH, boots: [{ id: expect.any(Number), by: a.snapshot.you.id, x: 0.5, z: 1.5, facing: standing.facing, figure: 'woman', since: expect.any(Number) }] };
    await waitFor(() => boots[0]![0] && boots[2]![0]);
    expect(boots).toEqual([[left], [], [left]]);
    // (One without a character is not there to be caught.)
    expect(await b.send('gate:enter', { vortex: true })).toEqual({ ok: false, error: 'ignored', reason: 'no_character' });
    // (Whoever comes later sees them too.)
    await move(b, standing);
    await waitFor(() => boots[1]![0]);
    expect(boots[1]).toEqual([left]);
    await waitFor(() => a.seen.cues.find((c) => c.name === 'death'));
    await a.waitGate(EARTH, (g) => g.phase === 'open', 5000);
    expect(b.seen.cues.filter((c) => c.name === 'death' || c.name === 'travelWormhole')).toEqual([]);
    expect(await a.send('gate:enter', {})).toEqual({ ok: true, outcome: 'travel' });
  });

  it('are passed on together, however fast they come, and what makes no sense is refused', async () => {
    const s = await start();
    const [a, b] = [await s.join(), await s.join()];
    const seen = watch(b);
    await move(b, standing);
    for (let i = 0; i < 20; i++) void move(a, { ...standing, x: i / 10 });
    await waitFor(() => (seen.others.get(a.snapshot.you.id)?.x === 1.9 ? true : undefined));
    expect(seen.messages.length).toBeLessThan(8);
    const wrong = [{ ...standing, x: 1000 }, { ...standing, vx: 99 }, { ...standing, goX: 2 }, { ...standing, name: 'Teal\'c' }, { ...standing, figure: 'unas' }, { x: 1 }, 'here'];
    for (const state of wrong) expect(await move(a, state as unknown as CharacterState)).toEqual({ ok: false, error: 'invalid' });
    const answers = await Promise.all(Array.from({ length: 60 }, () => move(a, standing)));
    expect(answers.some((r) => !r.ok && r.error === 'rate_limited')).toBe(true);
  });
});
