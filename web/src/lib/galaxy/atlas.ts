// Where the canon worlds and the powers are (the owner's request, 2026-12-07; docs/GATE_SYSTEM.md, docs/LORE_FACTIONS.md): the
// galaxy explorer's, /galaxyexplorer, and the game's galaxy map's. The show gives a dozen worlds' places; the powers' homes are ours, kept to what it says
// (Yu far from Earth, Nirrti by Cronus, Ba'al by Sokar). The gate system's delays are then solved so that each world's own address,
// the game's, lands where it should (system.ts `calibrate`). Pure.
import { LORE_HELD, LORE_SEEDS, LORE_WORLDS, loreAddress, seededRandom, type LoreFactionId } from '@stargate/shared';
import { ABYDOS_PLACE, EARTH, SUN, calibrating, finish, fromLetters, heightAt, placeOf, toLetters, type Known, type System, type Vec3 } from './system.ts';

/** Where each power's space is, light years from the galactic centre (Earth at -26,700, 0); the others have their worlds only. */
export const HOMES: Partial<Record<LoreFactionId, readonly [number, number]>> = {
  ra: [-18_000, 2000],
  apophis: [-19_000, -11_500],
  heruur: [-15_000, 14_500],
  cronus: [-4500, 18_500],
  nirrti: [-9500, 27_500],
  sokar: [-9000, -19_000],
  baal: [3500, -14_500],
  yu: [20_000, 3000],
  anubis: [12_500, 14_000],
  ares: [-20_500, -23_500],
  moloc: [14_500, -22_500],
  morrigan: [25_000, -9500],
  svarog: [4500, 29_000],
  olokun: [31_000, 10_000],
  kali: [17_500, 25_000],
  bastet: [25_500, 19_500],
  camulus: [-2000, -29_500],
  amaterasu: [33_500, -1500],
  aschen: [-31_500, 19_000],
  replicators: [10_000, 2500],
  // The Free Jaffa's capital, Dakara, is deep in Ba'al's old territory.
  jaffa: [3500, -14_500],
  lucian: [-26_500, -13_500],
  ori: [-1500, 13_000],
};

/** That far from Earth, that way round (degrees from the centre's side), light years. */
const fromEarth = (far: number, way: number, z = SUN[2]): Vec3 => [SUN[0] + far * Math.cos((way * Math.PI) / 180), SUN[1] + far * Math.sin((way * Math.PI) / 180), z];

/** Merlin's three worlds and the Sangraal's: "a perfect tetrahedron", 1,500 light years a side. */
const PEAK: Vec3 = [-12_000, 7500, 700];
const tetrahedron = [0, 1, 2].map((i): Vec3 => [PEAK[0] + 866 * Math.cos((i * 2 * Math.PI) / 3), PEAK[1] + 866 * Math.sin((i * 2 * Math.PI) / 3), PEAK[2] - 1225]);

/** The worlds whose place the show gives (near enough: which way it lies from Earth is ours). */
const TOLD: Readonly<Record<string, Vec3>> = {
  Abydos: ABYDOS_PLACE,
  // 21 light years.
  'Icarus planet': fromEarth(20, 150, SUN[2] + 6.4),
  // 640 light years.
  'P4X-650': fromEarth(640, 200),
  // "Close to Earth"; less than a day by hyperspace; about a day.
  'P2C-257': fromEarth(1100, 75),
  Praxeon: fromEarth(2400, 110),
  'P6G-452': fromEarth(4200, -110),
  // 42,000 light years.
  'M4C-862': fromEarth(42_000, 14),
  // On the galaxy's outskirts.
  'P3X-474': [22_000, 41_500, 300],
  'P4M-399': [-37_500, -29_000, -400],
  "Osric's planet": PEAK,
  Castiana: tetrahedron[0]!,
  Sahal: tetrahedron[1]!,
  Vagonbrei: tetrahedron[2]!,
};
/** The worlds told to be near another: which, and how far. */
const BESIDE: Readonly<Record<string, readonly [string, number]>> = { 'P3C-249': ['P5S-117', 400], Volia: ['P4C-970', 900], 'P2A-270': ['P3W-451', 300], 'P9G-844 neighbor': ['P9G-844', 300] };
/** A few more, ours: a black hole, the Sodan's hidden world, high over the plane, and Ba'al's refuge, away from the Jaffa who took his space. */
const OURS: Readonly<Record<string, Vec3>> = { 'P2M-903': [-13_500, -29_000, 1900], 'P3W-451': [-9000, -3500, -600], 'P9G-844': [-23_000, 9500, 3400] };

export type CanonWorld = { name: string; address: string; at: Vec3 };

/** The canon worlds with the addresses the game gives them, Earth first, those with canon's own address before the rest. */
function addresses(): { name: string; address: string }[] {
  const taken = new Set([toLetters(EARTH)]);
  const drawn = LORE_WORLDS.map((w) => ({ name: w.name, ...loreAddress(w, LORE_SEEDS[w.name]?.[0] ?? 1) }));
  const worlds = [...drawn.filter((d) => d.canon), ...drawn.filter((d) => !d.canon)].filter(({ address }) => !taken.has(address) && taken.add(address));
  return [{ name: 'Earth', address: toLetters(EARTH) }, ...worlds.map(({ name, address }) => ({ name, address }))];
}

/**
 * Where the worlds should be: told by the show, beside another one, or in the space of the first power that held them, as high
 * over the plane or under it as the stars are. The other canon worlds are wherever their address says.
 */
export function knownPlaces(): Map<string, { at: Vec3; within?: number }> {
  const known = new Map<string, { at: Vec3; within?: number }>([['Earth', SUN] as const, ...Object.entries(TOLD), ...Object.entries(OURS)].map(([name, at]) => [name, { at }]));
  const beside = () => {
    for (const [name, [other, far]] of Object.entries(BESIDE)) {
      const at = known.get(other)?.at;
      if (at) known.set(name, { at: [at[0] + far * 0.8, at[1] - far * 0.6, at[2]] });
    }
  };
  beside();
  let salt = 0;
  for (const [name, eras] of Object.entries(LORE_HELD)) {
    salt++;
    const home = known.has(name) ? undefined : eras.map((id) => id && id !== 'ori' && HOMES[id]).find(Boolean);
    if (!home) continue;
    const random = seededRandom(salt, 213);
    const [far, way] = [3500 * Math.sqrt(random()), random() * 2 * Math.PI];
    known.set(name, { at: [home[0] + far * Math.cos(way), home[1] + far * Math.sin(way), heightAt(random())], within: 5000 });
  }
  beside();
  return known;
}

/** The gate system calibrated on the canon worlds, and where each of them is. */
export const chart = (): Chart => finish(charting());
export type Chart = { system: System; worlds: CanonWorld[] };

/** `chart` in steps of a few milliseconds. */
export function* charting(): Generator<undefined, Chart> {
  const list = addresses();
  yield;
  const addressOf = new Map(list.map((w) => [w.name, fromLetters(w.address)]));
  const system = yield* calibrating([...knownPlaces()].flatMap(([name, place]): Known[] => (addressOf.has(name) ? [{ address: addressOf.get(name)!, ...place }] : [])));
  return { system, worlds: list.map((w) => ({ ...w, at: placeOf(system, fromLetters(w.address)) })) };
}
