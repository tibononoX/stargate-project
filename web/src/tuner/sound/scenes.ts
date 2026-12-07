// The sound tester's scenes: ready-made places and weathers, one click each. `hears`: the layers and one-off sounds a
// scene is there to show (test/soundTester.test.ts checks that each plays them).
import { CALM, DEFAULTS, type Hand, type Setup } from './setup.ts';

export type Scene = { name: string; note: string; setup: Setup; hears: string[] };
export type SceneGroup = { name: string; scenes: Scene[] };

const scene = (name: string, note: string, hears: string[], setup: Partial<Omit<Setup, 'hand'>>, hand: Partial<Hand> = {}): Scene => ({ name, note, hears, setup: { ...DEFAULTS, ...setup, hand: { ...CALM, ...hand } } });
const DOWNPOUR: Partial<Hand> = { rain: 0.9, wind: 0.6, wet: 1, puddles: 0.7, showery: 0.6 };

const VIOLENT: Partial<Hand> = { power: 5, rain: 1, wind: 0.95, wet: 1, puddles: 0.8, showery: 0.6, farStorm: 1 };

export const SCENES: SceneGroup[] = [
  {
    name: 'Calm',
    scenes: [
      scene('Forest at dawn', 'The dawn chorus, a light wind in the leaves', ['wind', 'song'], { biome: 'forest', hour: 6, season: 'spring' }, { temperature: 14 }),
      scene('Summer meadow', 'Grasshoppers, the wind in the grass', ['wind', 'grasshoppers'], { biome: 'plains', variant: 'flowers', hour: 14, season: 'summer' }, { temperature: 25 }),
      scene('Jungle at night', 'Insects and frogs on all sides', ['crickets', 'frogs'], { biome: 'jungle', variant: 'lowland', hour: 23 }, { temperature: 25, wind: 0.1, wet: 0.5 }),
      scene('Savanna at dusk', 'Insects, far animals', ['wind', 'crickets'], { biome: 'savanna', hour: 20 }, { temperature: 24 }),
      scene('Swamp at night', 'Frogs, lapping water, marsh gas', ['frogs', 'lapping', 'bubbles'], { biome: 'swamp', variant: 'cypress', hour: 22 }, { temperature: 22, wind: 0.15 }),
    ],
  },
  {
    name: 'Weather',
    scenes: [
      scene('Soft rain on leaves', 'A steady rain, drops from the canopy', ['rain', 'drip'], { biome: 'forest', season: 'summer' }, { rain: 0.3, wet: 0.8, wind: 0.1, showery: 0.1 }),
      scene('After the rain', 'The wood still dripping', ['drip'], { biome: 'forest', season: 'summer', hour: 10 }, { wet: 0.7, puddles: 0.5, wind: 0.2, temperature: 16 }),
      scene('Rain on open water', 'A flooded salt flat', ['rain'], { biome: 'saltflat', variant: 'mirror' }, { rain: 0.5, wet: 1, puddles: 1, wind: 0.1, showery: 0.3 }),
      scene('Thunderstorm', 'A downpour, lightning near and far', ['rain', 'thunder'], { biome: 'jungle', variant: 'lowland', hour: 17 }, { ...DOWNPOUR, lightning: 1, farStorm: 1, temperature: 24 }),
      scene('Storm far off', 'A dry evening, thunder beyond the horizon', ['thunder'], { biome: 'plains', variant: 'grass', hour: 20 }, { farStorm: 1, temperature: 22 }),
      scene('Hailstorm', 'Hail on rock and soil, thunder over it', ['hail', 'thunder'], { biome: 'rocky', variant: 'barren' }, { hail: 0.9, rain: 0.2, wind: 0.6, lightning: 0.6, temperature: 8 }),
      scene('Blizzard', 'Driven snow, everything hushed', ['wind', 'drift'], { biome: 'ice', variant: 'glacier' }, { snow: 1, snowCover: 1, wind: 0.95, temperature: -20 }),
      scene('Dust storm', 'Sand hissing over the ground', ['wind', 'drift'], { biome: 'desert', variant: 'erg', hour: 14 }, { dust: 1, wind: 0.9, temperature: 35 }),
    ],
  },
  {
    name: 'Violent storms (×5)',
    scenes: [
      scene('Hurricane in the jungle', 'The worst there is: the roar, the howl, trees coming down', ['tempest', 'growl', 'rain', 'thunder', 'slam', 'crash', 'debris'], { biome: 'jungle', variant: 'lowland', hour: 17 }, { ...VIOLENT, lightning: 1, temperature: 26 }),
      scene('Hurricane on the coast', 'Seas breaking on the cliffs under it', ['tempest', 'wave', 'slam', 'pelt'], { biome: 'beach', variant: 'cliffs', hour: 18 }, { ...VIOLENT, lightning: 0.6, temperature: 24 }),
      scene('Supercell, heavy hail', 'Ice clattering down, a sky that never stops growling', ['growl', 'hail', 'thunder'], { biome: 'plains', variant: 'grass', hour: 19 }, { ...VIOLENT, wind: 0.6, rain: 0.5, hail: 1, lightning: 1, temperature: 16 }),
      scene('Hail in a violent wind', 'It comes in waves, as the wind rises and drops', ['tempest', 'hail', 'growl'], { biome: 'plains', variant: 'grass', hour: 19 }, { ...VIOLENT, rain: 0.5, hail: 1, lightning: 1, temperature: 16 }),
      scene('Violent dust storm', 'Sand and stones flung past at 180 km/h', ['tempest', 'drift', 'debris'], { biome: 'desert', variant: 'erg', hour: 14 }, { power: 5, dust: 1, wind: 0.95, temperature: 38 }),
      scene('Violent blizzard', 'No shelter anywhere', ['tempest', 'drift'], { biome: 'ice', variant: 'glacier' }, { power: 5, snow: 1, snowCover: 1, wind: 0.95, temperature: -30 }),
      scene('The same storm, twice an ordinary one', 'A hard one, not yet a monster', ['rain', 'thunder'], { biome: 'jungle', variant: 'lowland', hour: 17 }, { ...VIOLENT, power: 2, lightning: 1, temperature: 26 }),
    ],
  },
  {
    name: 'Wind',
    scenes: [
      scene('A breath in the leaves', 'One branch trembling, then another', ['broadleaf'], { biome: 'forest', season: 'summer', hour: 14 }, { wind: 0.2, temperature: 22 }),
      scene('Summer wood, windy', 'Gusts coming through the trees and going by', ['wind', 'broadleaf', 'needles', 'timber'], { biome: 'forest', season: 'summer', hour: 14 }, { wind: 0.6, temperature: 18 }),
      scene('Summer wood in a gale', 'The whole wood roaring, trunks creaking', ['broadleaf', 'timber', 'branch'], { biome: 'forest', season: 'summer', hour: 14 }, { wind: 1, temperature: 16 }),
      scene('Autumn wood', 'Dry leaves, some of them scuttling by', ['dryLeaves', 'litter'], { biome: 'forest', season: 'autumn', hour: 15 }, { wind: 0.5, temperature: 10 }),
      scene('Winter wood', 'The wind in bare branches', ['bareBranches', 'branch'], { biome: 'forest', season: 'winter', hour: 15 }, { wind: 0.7, temperature: 2 }),
      scene('Pines in the wind', 'The sough of conifers, climbing with each gust', ['needles', 'timber'], { biome: 'taiga', hour: 13, season: 'summer' }, { wind: 0.6, temperature: 12 }),
      scene('Palms in the trade wind', 'Fronds clattering over the surf', ['palms', 'deadFrond'], { biome: 'beach', variant: 'tropical', hour: 16 }, { wind: 0.6, temperature: 28 }),
      scene('Dry savanna, windy', 'Dry grass hissing', ['dryGrass', 'litter'], { biome: 'savanna', season: 'dry', hour: 14 }, { wind: 0.55, temperature: 32 }),
      scene('Reeds and cypresses', 'A swamp in the wind', ['reeds', 'softNeedles'], { biome: 'swamp', variant: 'cypress', hour: 14 }, { wind: 0.5, temperature: 22 }),
      scene('Heather moor', 'Wiry heather, tors whistling', ['heather', 'wind'], { biome: 'heath', variant: 'moor', hour: 14 }, { wind: 0.8, temperature: 9 }),
      scene('Canyon', 'The walls moaning', ['wind'], { biome: 'desert', variant: 'canyon', hour: 17 }, { wind: 0.75, temperature: 28 }),
      scene('Gale on bare rock', 'A hoarse wind whistling past edges', ['wind'], { biome: 'rocky', variant: 'barren' }, { wind: 1, temperature: 5 }),
    ],
  },
  {
    name: 'Water, ice and fire',
    scenes: [
      scene('Waves on a beach', 'Surf, gulls', ['wash', 'wave'], { biome: 'beach', variant: 'tropical', hour: 10 }, { wind: 0.35, temperature: 24 }),
      scene('Surf against cliffs', 'Heavy seas booming on rock', ['wash', 'wave'], { biome: 'beach', variant: 'cliffs' }, { wind: 0.8, temperature: 14 }),
      scene('Frozen sea', 'The ice booming, creaking, singing', ['iceBoom'], { biome: 'ice', variant: 'pack', hour: 20 }, { wind: 0.1, temperature: -25 }),
      scene('Glacier', 'Cracks and groans', ['crack'], { biome: 'ice', variant: 'glacier', hour: 13 }, { wind: 0.15, temperature: -3 }),
      scene('Hot springs', 'Bubbling pools and steam', ['springs'], { biome: 'geothermal', variant: 'springs' }, { wind: 0.1, temperature: 10 }),
      scene('Lava lake in the rain', 'The melt churning, rain hissing on it', ['lava', 'rain'], { biome: 'volcanic', variant: 'lava', hour: 21 }, { rain: 0.5, temperature: 25 }),
      scene('Ash fall', 'The faintest ticks', ['ash'], { biome: 'volcanic', variant: 'ash' }, { ash: 0.9, wind: 0.1, temperature: 20 }),
      scene('Crystal plain', 'Shards ringing in the wind', ['chime'], { biome: 'crystal', variant: 'shards' }, { wind: 0.6, temperature: 10 }),
    ],
  },
  {
    name: 'Alien life',
    scenes: [
      scene('Fungal forest', 'Clicking, the wind in hollow columns', ['clicks', 'pipes'], { biome: 'fungal', variant: 'columns', hour: 23 }, { wind: 0.5, temperature: 18 }),
      scene('Frond forest', 'Sweeping fronds, waves of ticks', ['fans', 'ticks'], { biome: 'frond', variant: 'fronds', hour: 12 }, { wind: 0.4, temperature: 20 }),
      scene('Lantern marsh', 'Glassy trills over the water', ['glass', 'lapping'], { biome: 'lantern', variant: 'marsh', hour: 23 }, { temperature: 20, wind: 0.2 }),
      scene('Floater grove', 'Gas bladders humming', ['bladders'], { biome: 'floaters', variant: 'tethered', hour: 21 }, { wind: 0.35, temperature: 18 }),
      scene('Spire reef', 'Towers sounding their notes in the wind', ['pipes'], { biome: 'spires', variant: 'reef' }, { wind: 0.7, temperature: 20 }),
    ],
  },
  {
    name: 'Under the sea, underground',
    scenes: [
      scene('Coral reef', 'Everything muffled: the swell, the reef crackling, fish', ['sea', 'snaps', 'seaBubbles', 'song'], { biome: 'undersea', variant: 'coral' }),
      scene('Kelp forest', 'The swell, the kelp creaking', ['sea', 'creak'], { biome: 'undersea', variant: 'kelp' }),
      scene('The abyss', 'The deep, something large far off', ['sea', 'song'], { biome: 'undersea', variant: 'abyss' }),
      scene('Storm over the reef', 'Rain on the surface, thunder through the water', ['sea', 'thunder'], { biome: 'undersea', variant: 'coral' }, { ...DOWNPOUR, lightning: 1 }),
      scene('Dark cave', 'Drips and their echo', ['drips'], { biome: 'cavern', variant: 'dark', seed: 1 }),
      scene('A lone drop', 'A damp cave: one drop, a long wait, another', ['drop', 'stone'], { biome: 'cavern', variant: 'dark', seed: 2 }),
      scene('Dry cave', 'No water: a draught, a pebble falling now and then', ['draught', 'stone'], { biome: 'cavern', variant: 'dark', seed: 5 }),
      scene('A stream in the dark', 'Water running somewhere in the passages', ['stream', 'stone'], { biome: 'cavern', variant: 'dark', seed: 4 }),
      scene('Crystal cave', 'Drips ringing the crystals', ['drips', 'chime'], { biome: 'cavern', variant: 'crystals', seed: 1 }),
      scene('Magma cave', 'Lava and steam, hot rock cracking, a drop boiling away', ['lava', 'steam', 'spall', 'sizzle'], { biome: 'cavern', variant: 'magma' }),
      scene('Fungal cave', 'Cave crickets, bats fluttering past', ['drips', 'caveCrickets', 'song'], { biome: 'cavern', variant: 'fungi', seed: 1 }),
      scene('Cave open to a storm', 'The wind moaning in the shaft, thunder down it', ['breath', 'thunder'], { biome: 'cavern', variant: 'shaft' }, { ...DOWNPOUR, wind: 0.9, lightning: 1 }),
      scene('Ice cave in the deep cold', 'Its water frozen: a draught, frost tinkling down', ['draught', 'frost'], { biome: 'icecave', variant: 'blue' }, { temperature: -30, wind: 0.2 }),
      scene('Ice cave, a moulin', 'Meltwater falling into the ice', ['falls', 'trickle'], { biome: 'icecave', variant: 'moulin' }, { temperature: 0, wind: 0.5 }),
    ],
  },
  {
    name: 'Other airs, and home',
    scenes: [
      scene("The SGC's gate room", "The mountain's air handling, far doors", ['roomTone', 'hum'], { earth: true }),
      scene('A Mars', 'A thin air: faint and dull', ['wind'], { biome: 'desert', variant: 'erg', air: 'mars' }, { wind: 0.8, dust: 0.7, temperature: -50 }),
      scene('A Titan', 'Slow methane rain in a dense air', ['rain'], { biome: 'rocky', variant: 'barren', air: 'titan' }, { rain: 0.6, methane: true, wind: 0.15, temperature: -60 }),
      scene('Airless', 'Silence: no air, so no sound, even from the gate', [], { biome: 'rocky', variant: 'barren', air: 'airless' }),
    ],
  },
];

export const ALL_SCENES: Scene[] = SCENES.flatMap((g) => g.scenes);
