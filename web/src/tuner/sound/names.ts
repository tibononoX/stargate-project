// The soundscape's sounds in plain words, for the sound tester: its layers, its creatures, the ground's events, the
// recorded gate sounds.
import type { Material } from '../../lib/ambience/foleySounds.ts';
import type { StrikeKind, TextureId } from '../../lib/ambience/ground.ts';
import type { SongKind } from '../../lib/ambience/life.ts';
import type { PlantKind } from '../../lib/ambience/plants.ts';
import type { Hit } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';

const TEXTURES: Record<TextureId, string> = {
  lapping: 'Lapping water', bubbles: 'Marsh gas bubbling', springs: 'Hot spring', lava: 'Lava lake', shrimp: 'Snapping shrimp', crust: 'Salt crust crackling', seaBubbles: 'Bubbles rising', drips: 'Cave drips', trickle: 'Meltwater trickling', stream: 'Stream in the passages', snaps: 'Reef crackling',
};
export const PLANT_NAMES: Record<PlantKind, string> = {
  broadleaf: 'A summer wood', youngLeaves: 'Young spring leaves', dryLeaves: 'Dry autumn leaves', hardLeaves: 'Hard evergreen leaves', palms: 'Palms', needles: 'Pines and spruces', softNeedles: 'Larches, cypresses', bareBranches: 'Bare branches',
  grass: 'Green grass', dryGrass: 'Dry grass', reeds: 'Reeds', heather: 'Heather, dwarf shrubs', fans: 'Alien fronds and fans', films: 'Alien film-thin leaves', streamers: "Floaters' streamers",
};
/** What is under the boots, and what wet or cold makes of it. */
export const MATERIAL_NAMES: Record<Material, string> = {
  sand: 'Dry sand', soil: 'Packed earth', grass: 'Grass', leaves: 'Dry leaves', moss: 'Moss', mud: 'Mud', gravel: 'Gravel', rock: 'Rock', ash: 'Ash and cinders', salt: 'Salt crust', crystal: 'Crystal', snow: 'Snow', ice: 'Ice', puddle: 'Puddle',
  slab: "A platform's stone", concrete: "The gate room's floor", grating: "The ramp's grating", steel: 'Steel plates and rails', gate: 'The gate itself', seabed: "The sea's floor",
  dampSand: 'Wet sand', wetLeaves: 'Wet leaves', slush: 'Slush', film: 'A film of water', coldSnow: 'Snow in a hard frost',
};
const LAYERS: Record<string, string> = {
  character: 'The character', 'foley:cloth': 'Cloth', 'foley:gear': 'Gear', 'foley:effort': 'Efforts', 'foley:breath': 'Breath', 'foley:bubbles': 'Bubbles breathed out',
  ...Object.fromEntries(Object.entries(MATERIAL_NAMES).map(([on, name]) => [`on:${on}`, `On ${/^The /.test(name) ? name[0]!.toLowerCase() + name.slice(1) : name.toLowerCase()}`])),
  ...TEXTURES,
  ...PLANT_NAMES,
  wind: 'Wind', rain: 'Rain', drip: 'Drops from the leaves', hail: 'Hail', drift: 'Blown sand or snow', tempest: 'Violent storm, its wind', growl: "The sky's growl", ash: 'Falling ash', roomTone: 'Air handling', hum: "Mains' hum",
  crickets: 'Crickets', katydids: 'Katydids', cicadas: 'Cicadas', grasshoppers: 'Grasshoppers', frogs: 'Frogs', frogs2: 'Frogs, another kind', caveCrickets: 'Cave crickets', clicks: 'Clicking chorus', ticks: 'Waves of ticks', glass: 'Glassy chorus',
  bees: 'Bees', bladders: 'Gas bladders humming', pipes: 'Wind in hollow towers', pillars: 'Wind in stone pillars',
  wash: 'Far surf', sea: 'The water', steam: 'Steam', falls: 'Falling meltwater', breath: "Cave mouth moaning", draught: 'Draught in the passages',
  thunder: 'Thunder', base: "The base's far sounds", life: 'Calls and songs', ground: 'Water and ground events', gate: "The gate's own sounds", alarm: "Birds' alarm calls", clank: 'A far clank', door: 'A far door',
};

export const SONG_NAMES: Record<SongKind, string> = {
  whistle: 'Bird, whistled song', trill: 'Bird, trill', warble: 'Bird, warble', chirps: 'Bird, chirps', coo: 'Dove-like coo', caw: 'Crow-like caw', hoot: 'Owl-like hoot', churr: 'Nightjar-like churr', cry: 'Gull-like cry', pipe: 'Wader, piping',
  howl: 'Far howl', roar: 'Far roar', whoop: 'Far whoop', bugle: 'Far bugling', bellow: 'Far bellow',
  creak: "Floater's tether creaking", rattle: 'Lichen rattle', clicks: 'Spire builder, clicks', puff: 'Spore puff', sigh: 'Floater venting', scrape: 'Spire builder, scrape',
  grunt: 'Reef fish, grunts', knock: 'Reef fish, knocks', moan: 'Something large in the deep',
  bat: 'Bat-like, fluttering past',
};
export const STRIKE_NAMES: Record<StrikeKind, string> = {
  wave: 'Wave breaking', geyser: 'Geyser erupting', boom: 'Far volcano', crack: 'Ice cracking', groan: 'Ice groaning', iceBoom: 'Frozen sea, boom', ping: 'Frozen sea, singing', creak: 'Creak', chime: 'Crystal ringing', tick: 'Glass plain ticking',
  snow: 'Snow off a branch', tremor: 'Tidal tremor', crackle: 'Aurora, crackle', clap: 'Aurora, clap', wings: 'Birds taking off', gust: "The kawoosh's gust", timber: 'Trunk creaking', branch: 'Branches knocking', deadFrond: 'Dead frond slapping', litter: 'Dry leaves scuttling',
  drop: 'A lone drop', stone: 'Pebbles, grit, the rock settling', spall: 'Hot rock cracking', sizzle: 'A drop on hot rock', frost: 'Frost tinkling down',
  slam: 'A squall coming, then landing', onslaught: 'A great squall, the worst there is', strain: 'The gate straining under a squall', crash: 'A tree coming down', debris: 'Something torn loose, flying past', pelt: 'Something striking the gate',
};

/** An id as words, when it has no name of its own: "leafLitter" -> "Leaf litter". */
const words = (id: string) =>
  id
    .replace(/([a-z])([A-Z0-9])/g, (_, a: string, b: string) => `${a} ${b.toLowerCase()}`)
    .replace(/^./, (c) => c.toUpperCase());

/** A layer's or a level's name (engine.ts trimKey); a creature's by its species on this planet. */
export function nameOf(key: string, world?: SoundWorld): string {
  const id = key.replace(/^library:/, '');
  if (LAYERS[id]) return LAYERS[id];
  const singer = world?.life.singers.find((s) => s.id === id);
  if (singer) return SONG_NAMES[singer.kind];
  return STRIKE_NAMES[id as StrikeKind] ?? SONG_NAMES[id as SongKind] ?? words(id);
}

const side = (pan: number) => (pan < -0.25 ? 'left' : pan > 0.25 ? 'right' : 'ahead');

/** A one-off sound, named, and where it is: "Bird, trill", "34 m, left". */
export function describeHit(hit: Hit, world: SoundWorld): { name: string; where: string } {
  if (hit.voice === 'thunder') return { name: hit.thunder.bolt.kind === 'ground' ? 'Thunder, a ground strike' : 'Thunder, in the cloud', where: `${hit.thunder.distance.toFixed(1)} km, ${side(hit.pan)}` };
  if (hit.voice === 'strike') return { name: STRIKE_NAMES[hit.strike.kind], where: side(hit.pan) };
  if (hit.voice !== 'song') return { name: LAYERS[hit.voice]!, where: side(hit.pan) };
  if (hit.id.startsWith('startle:')) return { name: LAYERS.alarm!, where: side(hit.pan) };
  const [from, id = '', individual] = hit.id.split(':');
  if (from === 'library') return { name: SONG_NAMES[id as SongKind], where: side(hit.pan) };
  const who = world.life.singers.find((s) => s.id === id)?.individuals[Number(individual)];
  return { name: nameOf(id, world), where: who ? `${who.distance} m, ${side(hit.pan)}` : side(hit.pan) };
}

const RECORDED: Record<string, string> = {
  'stargate/chev_lock1': 'Chevron locking (Earth)', 'stargate/chev_usual_end': 'Chevrons going out', 'stargate/chev_usual_lock2': 'Last chevron (Earth)', 'stargate/chev_usual_lock_fail': 'Last chevron failing', 'stargate/death': 'Lost in the wormhole',
  'stargate/gateClose': 'The gate closing', 'stargate/gateOpen': 'The kawoosh', 'stargate/iris_close': 'Iris closing', 'stargate/iris_hit': 'Something hits the iris', 'stargate/iris_open': 'Iris opening',
  'stargate/ringRoll': 'The ring turning', 'stargate/ringRollFail': 'The ring going back', 'stargate/wormholeLoop': "The wormhole's hum", 'dhd/dhd_usual_dial': 'The red button', 'dhd/dhd_usual_fail': 'Dialling failed',
  'alarms/sgc_alarm': 'SGC dialling alarm', 'alarms/sgc_offworld-alarm': 'SGC offworld alarm', 'ui/notif': "The chat's bell", 'ui/startAutoDial': 'Automatic dialling',
};
/** A recorded sound's name, from its key. */
export function recordedName(key: string): string {
  const n = /_(\d)$/.exec(key)?.[1];
  return RECORDED[key] ?? (key.startsWith('dhd/') ? `DHD button ${n}` : key.includes('teleport') ? `Going through, ${n}` : `Chevron ${n}`);
}
