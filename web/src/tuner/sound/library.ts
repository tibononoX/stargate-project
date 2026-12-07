// The sound tester's library: every sound of the game by itself, one click each. Creatures and events are made anew at
// each click (another animal of the kind, another wave); the steady sounds play alone until stopped.
import { seededRandom } from '@stargate/shared';
import { SOUND_KEYS } from '../../lib/audio.ts';
import { kawooshHits, startleHits } from '../../lib/ambience/gate.ts';
import { WHEN } from '../../lib/vortex.ts';
import { tempestLevel } from '../../lib/ambience/tempest.ts';
import { auroraStrike, boomStrike, caveStrike, chimeStrike, geyserStrike, iceStrike, snowStrike, tempestStrike, textureOf, tickStrike, tremorStrike, waveStrike, woodStrike, type Strike, type StrikeKind, type TextureId } from '../../lib/ambience/ground.ts';
import { SONGS, callOf, songOf, type Chorus, type ChorusKind, type Drone, type SongKind } from '../../lib/ambience/life.ts';
import { PLANTS, type PlantKind } from '../../lib/ambience/plants.ts';
import { dripLevel, plantLevel, thunderOf, windLevel, type Bed, type Hit } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import { PLANT_NAMES, SONG_NAMES, STRIKE_NAMES, nameOf, recordedName } from './names.ts';

export type Item = { id: string; name: string } & (
  /** Heard once, made for the scene now chosen. */
  | { plays: 'once'; make(now: number, world: SoundWorld): Hit[] }
  /** A steady sound, alone until stopped. */
  | { plays: 'on'; bed(): Bed }
  /** A key of the SGC's keyboard, pressed and let go. */
  | { plays: 'key'; big: boolean }
  /** A recorded one, once or until stopped. */
  | { plays: 'file' | 'loop'; key: string }
);
export type Group = { name: string; note: string; items: Item[] };

const fresh = () => Math.floor(Math.random() * 2 ** 31);

const song = (kind: SongKind): Item => ({
  id: `song:${kind}`,
  name: SONG_NAMES[kind],
  plays: 'once',
  make(now) {
    const random = seededRandom(fresh(), 1);
    const { pitch, level, far } = SONGS[kind];
    const made = songOf({ kind, seed: fresh(), pitch: pitch[0] + (pitch[1] - pitch[0]) * random() }, 0, random);
    // A near one at 15 m; a far animal about a kilometre off, as the planets have them.
    return [{ id: `library:${kind}:${now}`, at: now, voice: 'song', pan: 1.2 * (random() - 0.5), level: far ? (level * 15) / 900 : level, song: made, cutoff: far ? 4000 : 14000, echo: far ? 0.6 : 0.2 }];
  },
});

const ICE = { crack: 0.12, groan: 0.06, iceBoom: 0.1, ping: 0.06, creak: 0.04 } as const;
const CAVE = { drop: 0.08, stone: 0.05, spall: 0.07, sizzle: 0.04, frost: 0.025 } as const;
const STRIKES: { kind: StrikeKind; level: number; make(random: () => number): Strike }[] = [
  { kind: 'wave', level: 0.12, make: (r) => waveStrike(0.7, false, r) },
  { kind: 'geyser', level: 0.16, make: geyserStrike },
  { kind: 'boom', level: 0.3, make: (r) => boomStrike(6, r) },
  ...(Object.keys(ICE) as (keyof typeof ICE)[]).map((kind) => ({ kind, level: ICE[kind], make: (r: () => number) => iceStrike(kind, r) })),
  { kind: 'chime', level: 0.025, make: chimeStrike },
  { kind: 'tick', level: 0.02, make: tickStrike },
  { kind: 'snow', level: 0.05, make: snowStrike },
  { kind: 'tremor', level: 0.2, make: tremorStrike },
  { kind: 'crackle', level: 0.03, make: (r) => auroraStrike('crackle', r) },
  { kind: 'clap', level: 0.025, make: (r) => auroraStrike('clap', r) },
  ...(['timber', 'branch', 'deadFrond', 'litter'] as const).map((kind) => ({ kind, level: 0.07, make: (r: () => number) => woodStrike(kind, fresh(), r() < 0.5 ? -1 : 1, r) })),
  ...(['drop', 'stone', 'spall', 'sizzle', 'frost'] as const).map((kind) => ({ kind, level: CAVE[kind], make: (r: () => number) => caveStrike(kind, r, fresh()) })),
];
const strikes = STRIKES.map(({ kind, level, make }): Item => ({
  id: `strike:${kind}`,
  name: STRIKE_NAMES[kind],
  plays: 'once',
  make(now) {
    const random = seededRandom(fresh(), 2);
    return [{ id: `${kind}:library:${now}`, at: now, voice: 'strike', pan: 1.2 * (random() - 0.5), level, strike: make(random), cutoff: 14000, echo: 0.3 }];
  },
}));

const on = (id: string, name: string, make: () => Omit<Bed, 'id'>): Item => ({ id: `bed:${id}`, name, plays: 'on', bed: () => ({ id: `library:${id}`, ...make() }) });
const wind = (id: string, name: string, speed: number, through: Record<string, number>) =>
  on(id, name, () => ({ voice: 'wind', level: windLevel(speed), params: { speed, open: 1, rough: 0.2, hollow: 0, keen: 0.2, note1: 95, note2: 140, edge1: 6, edge2: 15, ...through } }));
const plant = (id: string, name: string, kind: PlantKind, speed: number) =>
  on(id, name, () => {
    const made = { kind, amount: 1, seed: fresh() };
    return { voice: 'plants', level: plantLevel(made, speed), params: { speed, ahead: speed, past: speed, upwind: -0.7, wet: 0 }, plant: made };
  });
const rain = (id: string, name: string, strength: number, ground: Record<string, number>) =>
  on(id, name, () => ({ voice: 'rain', level: 0.16 * strength ** 0.75, params: { rain: strength, gust: 1, leaves: 0, hard: 0, water: 0, soft: 0, snow: 0, methane: 0, sleet: 0, ...ground } }));
const drip = (id: string, name: string, rate: number, lands: Record<string, number>) =>
  on(id, name, () => ({ voice: 'drip', level: dripLevel(rate), params: { rate, leaves: 0, ground: 0, water: 0, shake: 0, fine: 0, ...lands } }));
const hail = (id: string, name: string, ground: Record<string, number>) => on(id, name, () => ({ voice: 'hail', level: 0.18, params: { hail: 0.8, leaves: 0, hard: 0, water: 0, soft: 0, snow: 0, ...ground } }));
const chorus = (kind: ChorusKind) =>
  on(kind, nameOf(kind), () => {
    const seed = fresh();
    const made: Chorus = { id: `library:${kind}`, kind, class: 'alien', active: 'always', seed, call: callOf(kind, seededRandom(seed, 7)), individuals: 8, level: 0.08, warmth: 'none' };
    return { voice: 'chorus', level: made.level, params: { pace: 1 }, chorus: made };
  });
const drone = (made: Drone) => on(made.kind, nameOf(made.kind), () => ({ voice: made.kind, level: 0.06, params: { speed: 8 }, drone: made }));
const texture = (id: TextureId) => on(id, nameOf(id), () => ({ voice: 'texture', level: 0.06, params: { rain: 0, wet: id === 'drips' || id === 'stream' ? 1 : 0.2 }, texture: textureOf(id, fresh()) }));
const steady = (id: string, level: number, voice: Bed['voice'], params: Record<string, number> = {}, tones?: Bed['tones']) => on(id, nameOf(id), () => ({ voice, level, params, ...(tones ? { tones } : {}) }));

const thunder = (km: number, kind: 'ground' | 'cloud'): Item => ({
  id: `thunder:${kind}:${km}`,
  name: kind === 'ground' ? `Strike at ${km} km` : km === 0 ? 'In the cloud, overhead' : `In the cloud, ${km} km off`,
  plays: 'once',
  make(now, world) {
    const pan = 1.4 * (Math.random() - 0.5);
    // (A moment for the worker to make it.)
    return [{ id: `thunder:library:${now}`, at: now + 400, voice: 'thunder', pan, thunder: thunderOf(world.seed, fresh(), km, 343, pan, kind) }];
  },
});

const recorded = (test: (key: string) => boolean) => SOUND_KEYS.filter(test).map((key): Item => ({ id: key, name: recordedName(key), plays: key.endsWith('Loop') || key.startsWith('alarms/') ? 'loop' : 'file', key }));

export const LIBRARY: Group[] = [
  { name: 'Birds', note: 'Another bird of the kind at each click.', items: (['whistle', 'trill', 'warble', 'chirps', 'coo', 'caw', 'hoot', 'churr', 'cry', 'pipe'] as const).map(song) },
  { name: 'Far animals', note: 'About a kilometre off: quiet.', items: (['howl', 'roar', 'whoop', 'bugle', 'bellow'] as const).map(song) },
  { name: 'Alien calls', note: 'No animal of Earth.', items: (['creak', 'rattle', 'clicks', 'puff', 'sigh', 'scrape'] as const).map(song) },
  { name: 'Sea life', note: 'Best heard in an undersea scene.', items: (['grunt', 'knock', 'moan'] as const).map(song) },
  { name: 'Cave life', note: 'Best heard in a cave scene.', items: (['bat'] as const).map(song) },
  { name: 'Choruses', note: 'Many at once; another species each time.', items: (['crickets', 'katydids', 'cicadas', 'grasshoppers', 'frogs', 'clicks', 'ticks', 'glass'] as const).map(chorus) },
  {
    name: 'Humming and sounding',
    note: 'Bees, and what the wind plays on alien worlds.',
    items: [
      drone({ id: 'bees', kind: 'bees', class: 'insect', pitch: 220 }),
      drone({ id: 'bladders', kind: 'bladders', class: 'alien', pitches: [58, 83, 121, 170] }),
      drone({ id: 'pipes', kind: 'pipes', class: 'alien', pitches: [110, 163, 227, 310], q: 25 }),
      steady('pillars', 0.06, 'tones', {}, { pitches: [90, 130, 205], q: 18 }),
    ],
  },
  {
    name: 'Trees and grass in the wind',
    note: "A fresh wind (9 m/s) through each, without the wind's own sound; another planet's at each click.",
    items: [
      ...(Object.keys(PLANTS) as PlantKind[]).map((kind) => plant(`plant:${kind}`, PLANT_NAMES[kind], kind, 9)),
      plant('plantBreath', 'A summer wood, hardly a breath', 'broadleaf', 2.5),
      plant('plantGale', 'A summer wood in a gale', 'broadleaf', 22),
      plant('plantPineGale', 'Pines in a gale', 'needles', 22),
      plant('plantBareGale', 'Bare branches in a gale', 'bareBranches', 22),
    ],
  },
  {
    name: 'Wind',
    note: 'The air itself, over different land.',
    items: [
      wind('windOpen', 'Over a plain', 8, {}),
      wind('windSmooth', 'Over a salt flat', 14, { rough: 0, keen: 0 }),
      wind('windRough', 'Over cinders and boulders', 14, { rough: 0.9, keen: 0.3 }),
      wind('windHollow', 'Moaning in a canyon', 14, { rough: 0.5, hollow: 1, keen: 0.4 }),
      wind('windGale', 'A gale whistling', 22, { rough: 0.4, keen: 0.9 }),
      on('driftSand', 'Sand blowing', () => ({ voice: 'drift', level: 0.12, params: { snow: 0, speed: 0.7 } })),
      on('driftSnow', 'Snow blowing', () => ({ voice: 'drift', level: 0.12, params: { snow: 1, speed: 0.7 } })),
    ],
  },
  {
    name: 'Rain, hail, ash',
    note: 'By what they fall on.',
    items: [
      rain('drizzle', 'Drizzle', 0.15, { leaves: 0.5, soft: 0.5 }),
      rain('rainLeaves', 'Rain on leaves', 0.6, { leaves: 1 }),
      rain('rainRock', 'Rain on rock', 0.6, { hard: 1 }),
      rain('rainSoil', 'Rain on soil', 0.6, { soft: 1 }),
      rain('drizzleWater', 'Drizzle on water', 0.2, { water: 1 }),
      rain('rainWater', 'Rain on water', 0.6, { water: 1 }),
      rain('downpourWater', 'A downpour on water', 1, { water: 1 }),
      rain('rainPuddles', 'Rain in puddles', 0.6, { puddle: 1 }),
      rain('downpour', 'A downpour', 1, { leaves: 0.4, hard: 0.2, water: 0.2, soft: 0.2 }),
      rain('methane', 'Methane rain', 0.6, { hard: 1, methane: 1 }),
      rain('sleet', 'Sleet', 0.5, { hard: 0.5, soft: 0.5, sleet: 0.8 }),
      drip('dripping', 'Leaves dripping in the rain', 0.8, { leaves: 0.55, ground: 0.3, water: 0.15 }),
      drip('dripAfter', 'Leaves dripping after it', 0.25, { leaves: 0.55, ground: 0.3, water: 0.15 }),
      drip('dripPool', 'Dripping into a pool', 0.4, { water: 1 }),
      drip('dripShaken', 'Shaken by a gust', 0.5, { leaves: 0.6, ground: 0.4, shake: 1 }),
      hail('hailRock', 'Hail on rock', { hard: 1 }),
      hail('hailSoil', 'Hail on soil', { soft: 1 }),
      hail('hailLeaves', 'Hail on leaves', { leaves: 1 }),
      hail('hailWater', 'Hail on water', { water: 1 }),
      hail('hailPuddles', 'Hail in puddles', { puddle: 1 }),
      steady('ash', 0.16, 'ash', { ash: 1 }),
    ],
  },
  {
    name: "A violent world's storms",
    note: 'Past any ordinary gale: the steady ones alone, then what they do, a new one at each click.',
    items: [
      on('tempest60', 'The roar and the howl, 60 m/s', () => ({ voice: 'tempest', level: tempestLevel(1, 60), params: { speed: 60, wet: 0 } })),
      on('tempest100', 'The worst gust, 100 m/s, its rain', () => ({ voice: 'tempest', level: tempestLevel(1, 100), params: { speed: 100, wet: 1 } })),
      rain('deluge', 'A deluge', 1, { leaves: 0.4, hard: 0.2, water: 0.1, soft: 0.2, puddle: 0.1, deluge: 1 }),
      hail('hailFierce', 'A violent hailstorm', { soft: 0.6, hard: 0.4, fierce: 1 }),
      steady('growl', 0.32, 'growl'),
      ...(['slam', 'onslaught', 'crash', 'debris', 'pelt', 'strain'] as const).map(
        (kind): Item => ({ id: `strike:${kind}`, name: STRIKE_NAMES[kind], plays: 'once', make: (now) => [{ id: `${kind}:library:${now}`, at: now, voice: 'strike', pan: 0, level: { slam: 1.5, onslaught: 2, crash: 1.2, debris: 0.9, pelt: 0.8, strain: 0.75 }[kind], strike: tempestStrike(kind, Math.random, Math.random() < 0.5 ? 'wood' : 'stone', Math.random() < 0.5 ? -1 : 1), cutoff: 14000, echo: 0.35 }] }),
      ),
    ],
  },
  { name: 'Thunder', note: 'At once, without its delay; a new flash each time.', items: [...[0.3, 1, 3, 8, 15].map((km) => thunder(km, 'ground')), thunder(0, 'cloud'), thunder(6, 'cloud')] },
  {
    name: 'Water, lava, steam',
    note: 'The steady ones.',
    items: [
      ...(['lapping', 'bubbles', 'springs', 'lava', 'shrimp', 'crust', 'seaBubbles', 'drips', 'trickle', 'stream', 'snaps'] as const).map(texture),
      steady('wash', 0.06, 'wash', { period: 10 }),
      steady('sea', 0.07, 'sea', { depth: 8, period: 10, rain: 0 }),
      steady('steam', 0.06, 'steam'),
      steady('falls', 0.08, 'falls'),
      steady('breath', 0.06, 'breath', { wind: 0.8, rain: 0 }, { pitches: [52, 74], q: 4 }),
    ],
  },
  { name: 'Water and ground events', note: 'A new one at each click.', items: strikes },
  {
    name: 'Set off by the gate',
    note: 'By its first chevron and its opening, in the scene now chosen (wings only where there are birds).',
    items: [
      { id: 'gate:startle', name: 'Wings and alarm calls', plays: 'once', make: (now, world) => startleHits(world, now) },
      { id: 'gate:gust', name: STRIKE_NAMES.gust, plays: 'once', make: (now, world) => kawooshHits(world, now - WHEN.burst) },
    ],
  },
  { name: 'The gate', note: 'Recorded; heard through the place now chosen.', items: recorded((k) => k.startsWith('stargate/')) },
  { name: 'The DHD, the alarms, the page', note: 'Recorded; the alarms play until clicked again.', items: recorded((k) => !k.startsWith('stargate/')) },
  {
    name: "The SGC's gate room",
    note: 'Under the mountain (its far sounds only in its own scene).',
    items: [
      { id: 'key:symbol', name: "A key of the keyboard", plays: 'key', big: false },
      { id: 'key:enter', name: "The keyboard's Enter", plays: 'key', big: true },
      steady('roomTone', 0.1, 'roomTone'),
      steady('hum', 0.035, 'hum', { mains: 60, buzz: 0.35 }),
      ...(['clank', 'door'] as const).map(
        (voice): Item => ({ id: `base:${voice}`, name: nameOf(voice), plays: 'once', make: (now) => [{ id: `base:library:${now}`, at: now, voice, pan: 1.2 * (Math.random() - 0.5), level: 0.25, pitch: voice === 'door' ? 1 : 160 + 260 * Math.random() }] }),
      ),
    ],
  },
];
