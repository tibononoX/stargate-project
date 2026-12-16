// A world's volcanoes (docs/TERRAIN_RULES.md 2.8 and 2.12; docs/TERRAIN_PLAN.md phase 7c, the owner's request, 2026-12-09: "check the latest work
// ... about volcanos, and improve ours"): where each kind stands, how many, how big, in what state. Its big ones with its first level
// (`bigVolcanoes`): its hot spots' chains carried off by their plates, a continent's calderas along their tracks, a ridge's great island; a still
// lid's giants on their bulge, a lid that floods over's great shields, a heat-pipe world's paterae. Its small ones with each finer level's tiles,
// from lattices of places each its own by hash (`smallVolcanoes`): its arcs' strato-volcanoes and calderas, its rifts', its sea floors' seamounts,
// a lid that floods over's small shields. Each shaped by its kind (`riseOf`). Pure: what it needs of the map is handed to it.
import type { Regime } from '@stargate/shared';
import type { V3 } from './globeMap.ts';
import { craterSeen } from './craters.ts';

/** (Its last two not volcanoes: a world's big impact craters, simple and complex, laid on its map as these are: mapCraters.ts.) */
export const KINDS = ['shield', 'giant', 'swell', 'strato', 'caldera', 'patera', 'seamount', 'impact', 'basin'] as const;
export type Kind = (typeof KINDS)[number];
export const STATES = ['active', 'dormant', 'extinct'] as const;
export type State = (typeof STATES)[number];
/**
 * A volcano: where, how wide at its foot (radians from its middle), how high over the land round it (m; a patera's rim), its crater or caldera
 * (radians; 0 none) and how deep (m), how old (Myr), its state, the hot spot it came from (-1 none; a chain's in order from its youngest).
 */
export type Volcano = { at: V3; kind: Kind; wide: number; high: number; crater: number; deep: number; age: number; state: State; chain: number };

/**
 * Hot spots (2.12): `perArea × R² × Q` of them (Earth's some 45; `most` at the most), many weak, few strong; under a moving plate a chain, an
 * edifice every `gap` to `gap + gapMore` km, each as old as its distance over its plate's speed, worn and sunk as it ages (`kept` of its height
 * left at the last, half of the rest gone in `wear` Myr: a guyot), up to `oldest` Myr and `chainMost` edifices, none past its plate's edge;
 * a shield as wide as `slope` to `slope + slopeMore` times its height; active under `active` Myr, dormant under `dormant`. Within `ridge` km of
 * a parting edge, an Iceland: one great island, `island` times as big. On a continent its calderas (`CALDERAS`).
 */
export const SPOTS = { perArea: 45, most: 80, gap: 40, gapMore: 40, oldest: 80, chainMost: 40, kept: 0.35, wear: 6, slope: 9, slopeMore: 7, active: 0.3, dormant: 1.5, ridge: 300, island: 1.3 };
/** A continent's hot spot (Yellowstone's): a swell of `swell` m and more, its caldera `wide` km and more across, `deep` m, every `gap` to `gap + gapMore` km along its track, the swell gone in some `fades` Myr, the bowl filled in `fills`; none older than `oldest` Myr. */
export const CALDERAS = { swell: 600, wide: 50, deep: 500, gap: 80, gapMore: 40, fades: 3, fills: 1.5, oldest: 16 };
/** A still lid's giants (Mars's Tharsis): 1 to `most`, in a row over a bulge `bulge` of its radius wide (at most `bulgeMost` km) and `rise` of its shields' height, the last off its edge; their calderas `crater` of their width, `deep` of their height. */
export const GIANTS = { most: 5, bulge: 0.6, bulgeMost: 2500, rise: 0.3, crater: 0.13, deep: 0.12, slope: 12, slopeMore: 4 };
/** A lid that floods over (Venus): `perArea × R² × Q` great shields (`least` to `most`), low and very broad. */
export const SHIELDS = { perArea: 60, least: 3, most: 150, slope: 25, slopeMore: 20 };
/** A heat-pipe world (Io): a patera every `area` km², `median` km across (from `least` to `most`), more and bigger towards its poles; half active. */
export const PATERAE = { area: 100_000, median: 22, spread: 0.75, least: 2.5, most: 203 };
/**
 * The small ones, a lattice each (2.12): its arcs' centres one every some `spacing` km along them (Syracuse and Abers: 40), `from` to `from + 100`
 * km from the plates' edge by segment (some `segment` km long), in a band `band` km either side; strato-volcanoes `high` to `high + highMore` m
 * over their base over its gravity, as wide as `slope` to `slope + slopeMore` times that, a caldera one in `calderas`; active by its heat
 * (`active` of them on Earth), dormant `dormant`.
 */
export const ARCS = { spacing: 40, from: 120, segment: 400, band: 20, high: 1500, highMore: 2000, slope: 2.5, slopeMore: 2.5, calderas: 0.1, active: 0.6, dormant: 0.25 };
/** Its continental rifts' volcanoes: along their floor (within `floor` km of the edge) and their shoulders (some `shoulder` km off), `share` of the lattice's places. */
export const RIFTS = { floor: 40, shoulder: 170, share: 0.3 };
/** Its sea floors' seamounts (some 70 over a km a million km²): one a lattice place `spacing` km apart where the floor is `deep` m under its sea and more, `least` m high and more (a power law), at most `most`; as wide as `slope` times their height. */
export const SEAMOUNTS = { spacing: 120, share: 0.9, deep: 2000, least: 1000, most: 4000, slope: 5, slopeMore: 5 };
/** A lid that floods over's small shields (Venus's tens of thousands): `share` of a lattice `spacing` km apart, `least` to `least + more` km wide, low; shown only on levels whose cells are under `shown` km. */
export const SMALL_SHIELDS = { spacing: 30, share: 0.6, least: 1.6, more: 3.4, shown: 3 };

const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** A sequence of numbers 0 to 1 from a few integers (mulberry32 over their hash): each lattice place its own. */
function draws(...n: number[]): () => number {
  let h = 0x9e3779b9;
  for (const v of n) h = Math.imul(h ^ (v | 0), 0x85ebca6b) ^ (h >>> 13);
  return () => {
    h = (h + 0x6d2b79f5) | 0;
    let t = Math.imul(h ^ (h >>> 15), 1 | h);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
/** A way off `at` towards `way` by an angle (radians). */
const along = (at: V3, way: V3, angle: number): V3 => {
  const w = unit(cross(cross(at, way), at));
  return unit([at[0] * Math.cos(angle) + w[0] * Math.sin(angle), at[1] * Math.cos(angle) + w[1] * Math.sin(angle), at[2] * Math.cos(angle) + w[2] * Math.sin(angle)]);
};

/**
 * How high a volcano stands over the land round it at an angle `off` from its middle (radians), on a level whose cells are `cell` radians: one
 * narrower than some of them spread over them, its volume kept (so that every level's mean stays its first level's), its crater only where its
 * cells show it. Shields and giants broad domes; seamounts and strato-volcanoes cones steepening to their top (a strato-volcano's concave);
 * swells and calderas' rises low and broad; a patera a low rim round its bowl.
 */
export function riseOf(v: Volcano, off: number, cell: number): number {
  const wide = Math.max(v.wide, 1.2 * cell);
  if (off >= wide) return 0;
  // (An impact crater, its bowl `crater` wide, its depth `deep`, its rim `high` (craters.ts crater): as a cell so wide sees it, whole from some six cells
  // across, then the dip that holds as much, wider than a cell's width at the least, as shallow as it is wider.)
  if (v.kind === 'impact' || v.kind === 'basin') {
    const r = wide / 2;
    const k = (v.crater / r) ** 2;
    const gone = r > v.crater ? 1 : Math.min(1, Math.max(0, (cell / v.crater - 0.3) / 0.3));
    return craterSeen(off / r, v.deep * k, v.high * k, v.kind === 'basin', gone);
  }
  const s = off / wide;
  const k = (v.wide / wide) ** 2;
  let h: number;
  switch (v.kind) {
    case 'strato':
      h = (1 - s) ** (v.state === 'extinct' ? 1.4 : 1.8);
      break;
    case 'seamount':
      h = (1 - s) ** 1.3;
      break;
    case 'swell':
    case 'caldera':
    case 'patera':
      h = (1 - s * s) ** 2;
      break;
    default:
      h = (1 - s * s) ** 1.5;
  }
  h *= v.high * k;
  // Its crater or caldera: a flat floor, steep walls.
  if (v.crater > 1.5 * cell && off < v.crater) h -= v.deep * (1 - (off / v.crater) ** 6);
  return h;
}
/** How much of it is steep slopes and rock, 0 to 1 (the map's `mount`): a cone's flanks, a shield's or a swell's hardly. */
export function roughOf(v: Volcano, off: number, cell: number): number {
  const wide = Math.max(v.wide, 1.2 * cell);
  if (off >= wide || v.kind === 'impact' || v.kind === 'basin') return 0;
  const s = off / wide;
  const steep = v.kind === 'strato' || v.kind === 'seamount' ? 0.6 : v.kind === 'giant' ? 0.35 : 0.2;
  return steep * (1 - s * s) * Math.min(1, v.wide / wide);
}

/** What the big ones need of the map: the plate a place is on (-1 none), how it moves there (a way along the ground), its speed (cm a year), whether
 * on a continent, how far a parting edge is (km; Infinity none). */
export type PlateFacts = { plate: number; motion: V3; speed: number; continent: boolean; parting: number };
export type BigFacts = { seed: number; radiusKm: number; regime: Regime; heat: number; shield: number; plateAt: (d: V3) => PlateFacts };

/** A world's big volcanoes, those its first level shows (2.12): by its regime, its size, its heat (`heat`: Earth's 1) and its shields' height. */
export function bigVolcanoes(f: BigFacts): Volcano[] {
  const out: Volcano[] = [];
  if (f.regime === 'ice') return out;
  const random = draws(f.seed, 2007);
  const sphere = (): V3 => {
    const z = 2 * random() - 1;
    const a = 2 * Math.PI * random();
    return [Math.sqrt(1 - z * z) * Math.cos(a), z, Math.sqrt(1 - z * z) * Math.sin(a)];
  };
  const R = f.radiusKm;
  const area = (R / 6371) ** 2;
  const rad = (km: number) => km / R;
  const stateBy = (age: number): State => (age < SPOTS.active && random() < Math.min(1, 0.4 + f.heat) ? 'active' : age < SPOTS.dormant ? 'dormant' : 'extinct');
  if (f.regime === 'heatpipe') {
    // Io's paterae: flat calderas, the biggest lava lakes; more and bigger towards the poles, half of them active.
    const count = Math.min(8000, Math.max(1, Math.round((4 * Math.PI * R * R) / PATERAE.area)));
    for (let i = 0; i < count; i++) {
      let at = sphere();
      while (random() > 0.6 + 0.4 * at[1] * at[1]) at = sphere();
      const normal = Math.sqrt(-2 * Math.log(Math.max(1e-9, random()))) * Math.cos(2 * Math.PI * random());
      const across = Math.min(PATERAE.most, Math.max(PATERAE.least, PATERAE.median * Math.exp(PATERAE.spread * normal) * (1 + 0.4 * at[1] * at[1])));
      const deep = 200 * 7.5 ** random();
      out.push({ at, kind: 'patera', wide: rad(across * 0.75), high: 0.1 * deep, crater: rad(across / 2), deep, age: 0, state: random() < 0.5 ? 'active' : 'dormant', chain: -1 });
    }
    return out;
  }
  const spots = Math.round(Math.min(SPOTS.most, SPOTS.perArea * area * f.heat));
  const shield = (at: V3, high: number, age: number, chain: number, slope = SPOTS.slope + SPOTS.slopeMore * random()): Volcano => {
    const state = stateBy(age);
    const wide = rad((high * slope) / 1000);
    return { at, kind: 'shield', wide, high, crater: state === 'extinct' ? 0 : 0.04 * wide, deep: 150, age, state, chain };
  };
  if (f.regime === 'plates') {
    for (let i = 0; i < spots; i++) {
      const start = sphere();
      const built = f.shield * (0.2 + 0.75 * random() ** 2.5);
      const under = f.plateAt(start);
      if (under.parting < SPOTS.ridge) {
        // On a ridge: one great island across its rift (Iceland), no chain: the plume stays under the ridge.
        out.push(shield(start, built * SPOTS.island, 0, i, (SPOTS.slope + SPOTS.slopeMore) * SPOTS.island));
        continue;
      }
      // Carried off by its plate: the youngest over the plume, the older ones downstream along its motion.
      let [at, age] = [start, 0];
      for (let k = 0; k < (under.continent ? 99 : SPOTS.chainMost); k++) {
        const here = k ? f.plateAt(at) : under;
        if (here.plate !== under.plate) break;
        if (under.continent) {
          // A continent's: a swell and its caldera, one after the other along its track, the old ones filled and flattened (the Snake River Plain).
          const wide = rad(70 + 40 * random());
          out.push({
            at,
            kind: 'caldera',
            wide,
            high: (CALDERAS.swell + CALDERAS.swell * random()) * Math.exp(-age / CALDERAS.fades),
            crater: rad((CALDERAS.wide + 30 * random()) / 2),
            deep: CALDERAS.deep * Math.exp(-age / CALDERAS.fills),
            age,
            state: stateBy(age),
            chain: i,
          });
        } else {
          const high = built * (0.75 + 0.25 * random()) * (SPOTS.kept + (1 - SPOTS.kept) * 0.5 ** (age / SPOTS.wear));
          if (high < 200) break;
          out.push(shield(at, high, age, i));
        }
        const gap = under.continent ? CALDERAS.gap + CALDERAS.gapMore * random() : SPOTS.gap + SPOTS.gapMore * random();
        age += gap / (10 * Math.max(0.5, here.speed));
        if (age > (under.continent ? CALDERAS.oldest : SPOTS.oldest) || Math.hypot(...here.motion) < 1e-6) break;
        at = along(at, here.motion, rad(gap));
      }
    }
    return out;
  }
  if (f.regime === 'stagnant') {
    // A still lid's plumes build in one place for billions of years: its giants in a row over their bulge, the last off its edge (Tharsis and Olympus).
    const giants = Math.max(1, Math.min(GIANTS.most, 1 + Math.floor(GIANTS.most * random() * Math.min(1, 0.4 + f.heat))));
    const middle = sphere();
    const bulge = rad(Math.min(GIANTS.bulgeMost, GIANTS.bulge * R));
    out.push({ at: middle, kind: 'swell', wide: bulge, high: GIANTS.rise * f.shield, crater: 0, deep: 0, age: 1000, state: f.heat > 0.5 ? 'dormant' : 'extinct', chain: -1 });
    const way = unit(cross(middle, sphere()));
    const row = giants > 1 ? giants - 1 : 1;
    for (let g = 0; g < giants; g++) {
      const at = g < row ? along(middle, way, (g - (row - 1) / 2) * 0.3 * bulge) : along(middle, cross(middle, way), 1.15 * bulge);
      const high = f.shield * (0.55 + 0.45 * random());
      const wide = rad((high * (GIANTS.slope + GIANTS.slopeMore * random())) / 1000);
      const state: State = f.heat > 0.6 && random() < 0.5 ? 'active' : f.heat > 0.2 ? 'dormant' : 'extinct';
      out.push({ at, kind: 'giant', wide, high, crater: GIANTS.crater * wide, deep: GIANTS.deep * high, age: 1000, state, chain: -1 });
    }
    // Its other plumes, each a shield where it stands, in provinces: most round its bulge, the rest round a second (Mars's Elysium).
    const second = sphere();
    for (let i = giants; i < spots; i++) {
      const [centre, within] = random() < 0.6 ? [middle, 1.3 * bulge] : [second, 0.5 * bulge];
      const at = along(centre, sphere(), within * Math.sqrt(random()));
      out.push(shield(at, f.shield * (0.15 + 0.3 * random() ** 2), 100 * random(), -1));
    }
    return out;
  }
  if (f.regime === 'episodic') {
    // A lid that floods over: great shields over its lava plains, low and very broad (Venus's Maat Mons, Sif Mons).
    const count = Math.round(Math.min(SHIELDS.most, Math.max(SHIELDS.least, SHIELDS.perArea * area * f.heat)));
    // (Some of them young: a lid that floods over erupts now and then all over.)
    for (let i = 0; i < count; i++) out.push(shield(sphere(), f.shield * (0.06 + 0.4 * random() ** 2), 100 * random() ** 3, -1, SHIELDS.slope + SHIELDS.slopeMore * random()));
    return out;
  }
  // A dead world's: its plumes' last shields where they stood, worn, long extinct.
  for (let i = 0; i < Math.max(1, spots); i++) out.push({ ...shield(sphere(), f.shield * (0.2 + 0.5 * random() ** 2), 1000, -1), state: 'extinct', crater: 0 });
  return out;
}

/** What the small ones need of a place: what its plates make there (`MEETINGS`' number), how far their edge is (km), how they push, its continental
 * crust (0 to 1), how far under its sea its floor is (m; under 0 over it). */
export type PlaceFacts = { meet: number; edge: number; push: number; crust: number; below: number };
export type SmallFacts = {
  seed: number;
  radiusKm: number;
  regime: Regime;
  heat: number;
  gravity: number;
  faceWay: (face: number, s: number, t: number) => V3;
  /** Where its first level says a place may hold them, cheaply: 1 an arc's or a rift's, 2 a seamount (globeMap.ts `VOLCANIC`); every bit where not said. */
  maybe?: (d: V3) => number;
  /** A smooth noise the way d, 0 to 1, its swells some km across (globeMap.ts noise3). */
  noise: (d: V3, km: number, salt: number) => number;
  placeAt: (d: V3) => PlaceFacts;
};
type Lattice = { salt: number; spacing: number; least: number; pick: (f: SmallFacts, d: V3, random: () => number) => Volcano | null };

/** Its arcs' and its rifts' volcanoes, one lattice. */
const VENTS: Lattice = {
  salt: 2054,
  spacing: ARCS.spacing,
  least: 10,
  pick: (f, d, random) => {
    if (f.maybe && !(f.maybe(d) & 1)) return null;
    const p = f.placeAt(d);
    const rad = (km: number) => km / f.radiusKm;
    const g = Math.max(0.1, f.gravity);
    if ((p.meet === 2 || p.meet === 3) && p.push > 0.15) {
      // Over where the sinking plate reaches some 100 km down: a set distance from the trench along each segment, jumping from one to the next.
      const from = ARCS.from + 25 * Math.round(4 * f.noise(d, ARCS.segment, 2056));
      if (Math.abs(p.edge - from) > ARCS.band) return null;
    } else if (p.meet === 6 && p.push < -0.15) {
      if (!(p.edge < RIFTS.floor || Math.abs(p.edge - RIFTS.shoulder) < ARCS.band) || random() > RIFTS.share) return null;
    } else return null;
    const r = random();
    const state: State = r < ARCS.active * Math.min(1.5, f.heat) ? 'active' : r < (ARCS.active + ARCS.dormant) * Math.min(1.5, f.heat) ? 'dormant' : 'extinct';
    const worn = state === 'extinct' ? 0.6 : 1;
    if (random() < ARCS.calderas) {
      // A caldera: the bowl left by a great eruption, a new cone in it some day (Tambora's, Crater Lake's).
      const across = 4 + 14 * random() ** 2;
      return { at: d, kind: 'caldera', wide: rad(across * 1.4), high: 400 * worn, crater: rad(across / 2), deep: (300 + 800 * random()) * worn, age: state === 'extinct' ? 2 : 0.05, state, chain: -1 };
    }
    const high = ((ARCS.high + ARCS.highMore * random() ** 1.5) / g) * worn;
    const wide = rad(((high / worn) * (ARCS.slope + ARCS.slopeMore * random())) / 1000);
    return { at: d, kind: 'strato', wide, high, crater: state === 'extinct' ? 0 : 0.06 * wide, deep: 150, age: state === 'extinct' ? 2 : 0.1, state, chain: -1 };
  },
};
/** Its sea floors' seamounts. */
const SEAMOUNT: Lattice = {
  salt: 2057,
  spacing: SEAMOUNTS.spacing,
  least: 40,
  pick: (f, d, random) => {
    if (random() > SEAMOUNTS.share) return null;
    if (f.maybe && !(f.maybe(d) & 2)) return null;
    const p = f.placeAt(d);
    if (p.below < SEAMOUNTS.deep || p.crust > 0.3) return null;
    const high = Math.min(SEAMOUNTS.most, SEAMOUNTS.least / Math.sqrt(Math.max(0.0625, 1 - random())));
    return { at: d, kind: 'seamount', wide: ((high * (SEAMOUNTS.slope + SEAMOUNTS.slopeMore * random())) / 1000 / f.radiusKm), high, crater: 0, deep: 0, age: 10 + 70 * random(), state: 'extinct', chain: -1 };
  },
};
/** A lid that floods over's small shields. */
const SMALL: Lattice = {
  salt: 2058,
  spacing: SMALL_SHIELDS.spacing,
  least: SMALL_SHIELDS.shown,
  pick: (f, d, random) => {
    if (random() > SMALL_SHIELDS.share) return null;
    const across = SMALL_SHIELDS.least + SMALL_SHIELDS.more * random() ** 2;
    return { at: d, kind: 'shield', wide: across / 2 / f.radiusKm, high: (30 + 170 * random()) / Math.max(0.1, f.gravity), crater: 0, deep: 0, age: 100 * random(), state: 'extinct', chain: -1 };
  },
};
/** Which lattices a regime has. */
const LATTICES: Record<Regime, Lattice[]> = { plates: [VENTS, SEAMOUNT], stagnant: [SEAMOUNT], episodic: [SMALL, SEAMOUNT], heatpipe: [], ice: [], dead: [SEAMOUNT] };

/** Where a way lies on a face of the cube seen from its middle (globeMap.ts faceWay's, back), or null where it faces away. */
function onFace(face: number, d: V3): [number, number] | null {
  const [x, y, z] = d;
  const [ma, sc, tc] = ([[x, -z, -y], [-x, z, -y], [y, x, z], [-y, x, -z], [z, x, -y], [-z, -x, -y]] as const)[face]!;
  return ma < 0.3 ? null : [(sc / ma + 1) / 2, (tc / ma + 1) / 2];
}

/**
 * A world's small volcanoes within `reach` radians of `middle`, on a level whose cells are `cellKm` across: each lattice of its regime whose
 * edifices that level can show, each place of it once (`kept`, by its lattice and place: the same for every tile and level asking); its arcs' and its rifts'
 * alone (`vents`: those that may be live, fire.ts).
 */
export function smallVolcanoes(f: SmallFacts, middle: V3, reach: number, cellKm: number, kept: Map<number, Volcano | null>, vents = false): Volcano[] {
  const out: Volcano[] = [];
  const R = f.radiusKm;
  for (const lattice of LATTICES[f.regime]) {
    if (cellKm > lattice.least || (vents && lattice !== VENTS)) continue;
    const L = Math.max(1, Math.round((Math.PI / 2) * (R / lattice.spacing)));
    // (Its edifices' widest, beyond the reach asked for.)
    const margin = 60 / R;
    const near = Math.cos(Math.min(Math.PI, reach + margin));
    for (let face = 0; face < 6; face++) {
      const on = onFace(face, middle);
      if (!on && reach + margin < 0.3) continue;
      const [s, t] = on ?? [0.5, 0.5];
      // (An angle is as much as (1 + a²) / 2 of a face's s or t at its coordinate a: never more inside it.)
      const w = on ? ((reach + margin) * (1 + Math.max((2 * s - 1) ** 2, (2 * t - 1) ** 2))) / 2 + 1 / L : 1;
      const [i0, i1] = [Math.max(0, Math.floor((s - w) * L)), Math.min(L - 1, Math.floor((s + w) * L))];
      const [j0, j1] = [Math.max(0, Math.floor((t - w) * L)), Math.min(L - 1, Math.floor((t + w) * L))];
      for (let i = i0; i <= i1; i++)
        for (let j = j0; j <= j1; j++) {
          const id = ((lattice.salt * 6 + face) * 8192 + i) * 8192 + j;
          let v = kept.get(id);
          if (v === undefined) {
            const random = draws(f.seed, lattice.salt, face, i, j);
            // (Never at a lattice place's very edge: none closer to the next than some 0.3 of its spacing. And as many a km² all over: its places
            // smaller towards its faces' edges, fewer of them kept, as many as its faces' middle has.)
            const d = f.faceWay(face, (i + 0.15 + 0.7 * random()) / L, (j + 0.15 + 0.7 * random()) / L);
            const [a, b] = [(2 * (i + 0.5)) / L - 1, (2 * (j + 0.5)) / L - 1];
            v = random() < 1 / (1 + a * a + b * b) ** 1.5 ? lattice.pick(f, d, random) : null;
            kept.set(id, v);
          }
          if (v && dot(v.at, middle) > near) out.push(v);
        }
    }
  }
  return out;
}
