// The planet's water on its land (docs/TERRAIN_PLAN.md phase 3; TERRAIN_RULES 3.10 and 3.11; the owner's decision 10: "do a one pass, but make it
// good"): each place's runoff, its rain less what its warmth evaporates (Budyko's curve, Fu's form); where each place's water goes, a priority flood in
// from its oceans (Barnes et al. 2014), each cell flowing to the one it was reached from, ties broken by the cell's index, the same everywhere; the
// flows added down that tree, and the rock its rivers carry (TERRAIN_RULES 2.7's wear, most where the land is semi-dry, 2.10); each hollow the flood
// finds: a lake to its rim while its basin keeps it full, its floor raised by what its rivers brought since the hollow is there (more than a rift's
// sinking makes room for; one the last ice age's ice scoured is young; most lakes fill in some 10,000 to 100,000 years, only rift lakes last millions,
// 3.11), filled to its rim a flat plain they cross; where its basin cannot keep it full, shrunk to where what evaporates off it is what comes in, closed and salt, or dried to a salt flat; under
// today's ice, none; and the land that drains to no sea. Water runs only where the summer thaws it, and only on a world with liquid water. One pass,
// nothing iterated. On the first level's cells (globeMap.ts); the valleys they carve are phase 4's. Pure.

/**
 * A hollow the flood found: its cells (filled to its rim), the cell it spills over, what made it, how high its rim and its water stand (m over the sea), its area full and now (km²), what comes into it and goes out (m³/s), the share of it its rivers have
 * filled; whether it is under ice today, closed (a salt lake), a salt flat (hardly any water stays), or a plain its rivers filled.
 */
export type Lake = {
  cells: number[];
  outlet: number;
  kind: 'rift' | 'ice' | 'basin';
  rim: number;
  level: number;
  full: number;
  area: number;
  inflow: number;
  outflow: number;
  silted: number;
  frozen: boolean;
  closed: boolean;
  flat: boolean;
  plain: boolean;
};

/** What made a cell's hollows, as `WaterFacts.kind` has it: a basin between ranges, the last ice age's ice, a rift's floor. */
export const HOLLOW = { basin: 0, ice: 1, rift: 2 } as const;
/** How long since its ice left a hollow it scoured, years (Earth's ice sheets melted between some 20,000 and 8,000 years ago). */
export const ICE_LEFT = 15_000;
/** The widest hollow its ice can have dug, km² (the Earth's widest lake it dug, Superior, some 82,000): a wider one under its old ice was there before it, as old as its ranges. */
export const DUG = 250_000;
/** A lake with no way out that fills so much of its hollow has spilled over it in wetter ages, and cut its way out since (Lake Bonneville's flood, some 14,500 years ago): its rivers
 * cross it to the sea, as they do a full one. */
export const SPILLED = 0.5;
/** How long a basin between ranges, or a rift, has been one, years: as long as its ranges rise, some tens of millions of years (the Ganges' plain). */
export const BASIN_AGE = 10_000_000;
/** How fast a rift's floor sinks, mm a year (Baikal's 7 km of mud over some 30 Myr; Tanganyika's): a lake while its rivers fill it slower. */
export const SINKING = 0.5;
/** How much of the rock it wears its rain carries off, by its rain (m a year): most at some 0.3 m, where the land is semi-dry (Langbein and Schumm). */
export const carrying = (rain: number) => (2 * (rain / 0.3)) / (1 + (rain / 0.3) ** 2);

/** What the water does on each cell, as the map keeps it (`WATER` a cell): standing water's depth (m), its salt (0 to 1), its flow (log10 of 1 + m³/s), whether it drains to no sea (0 or 1). */
export const WATER = 4;

export type Water = {
  /** Where each cell's water goes (−1: the sea, or where all water ends on a world without an ocean), the sea's cell where it meets it (−1 elsewhere);
   * the flood's order, downstream first. */
  down: Int32Array;
  into: Int32Array;
  order: Int32Array;
  /** Each cell's ground once its rivers' rock settled in its hollows, m over the sea. */
  ground: Float32Array;
  /** Each cell's runoff, m a year; its flow, m³/s (what lakes evaporate taken off); the area it drains, km²; the longest way water comes to it, km. */
  runoff: Float32Array;
  /** The rock its rivers carry past each cell, km³ a year (what settled in its lakes taken off). */
  silt: Float32Array;
  flow: Float32Array;
  drains: Float32Array;
  longest: Float32Array;
  /** The lake each cell is in (−1: none), the lakes; whether a cell's water reaches no sea; whether it is an ocean's. */
  lake: Int32Array;
  lakes: Lake[];
  closed: Uint8Array;
  ocean: Uint8Array;
  /** The map's cells' water (`WATER` each). */
  channels: Float32Array;
};

/** What water a place's warmth could evaporate, m a year: Earth's some 0.5 m at 10 °C, 1.7 m at 27 °C, rising some 7 % a degree (Clausius-Clapeyron). */
export const evaporating = (warmth: number) => 0.25 * Math.exp(0.07 * warmth);
/** What a place loses to the air of its rain, m a year (Budyko's curve, Fu's form, w 2.6): nearly all of it where it is dry, little where it is wet;
 * by what its sun and air could evaporate there (climate.ts `pet`), or else by its warmth alone. */
export function evaporated(rain: number, warmth: number, pet = evaporating(warmth)): number {
  if (rain <= 0) return 0;
  const dryness = pet / rain;
  return rain * (1 + dryness - (1 + dryness ** 2.6) ** (1 / 2.6));
}
/** Open water evaporates a little more than the land round it. */
const OPEN = 1.2;
/** A sea of the map's cells that is an ocean (an outlet for rivers), at least this share of the planet; smaller, a hollow under the sea's level. */
const OCEAN = 0.003;
/** A closed lake under this share of its hollow's lowest cell is a salt flat. */
const FLAT = 0.3;
/** How uneven the ground under a filled hollow is taken to be, m (its water's way only). */
const UNEVEN = 30;
/** How much a place's water keeps to the steepest way: its pull down each lower neighbour is its slope times this and a hash from 0 to 1. */
const ASIDE = 0.6;
const YEAR = 365.25 * 86_400;

/**
 * A heap of cells, the lowest first; in a filled hollow, by the ground under it, so its water gathers along the hollow's lowest line as it did before
 * it was filled; then by when they came (across a true flat, the nearest to its way out first, the shortest way). The flood's order the same in every
 * browser.
 */
class Lowest {
  private items: number[] = [];
  private came: Int32Array;
  private count = 0;
  constructor(
    private z: Float64Array,
    private under: ArrayLike<number>,
  ) {
    this.came = new Int32Array(z.length);
  }
  get size() {
    return this.items.length;
  }
  private less(a: number, b: number) {
    const [za, zb] = [this.z[a]!, this.z[b]!];
    if (za !== zb) return za < zb;
    const [ua, ub] = [this.under[a]!, this.under[b]!];
    return ua < ub || (ua === ub && this.came[a]! < this.came[b]!);
  }
  push(c: number) {
    this.came[c] = this.count++;
    const h = this.items;
    h.push(c);
    for (let k = h.length - 1; k > 0; ) {
      const p = (k - 1) >> 1;
      if (!this.less(h[k]!, h[p]!)) break;
      [h[k], h[p]] = [h[p]!, h[k]!];
      k = p;
    }
  }
  pop(): number {
    const h = this.items;
    const top = h[0]!;
    const last = h.pop()!;
    if (h.length) {
      h[0] = last;
      for (let k = 0; ; ) {
        const [l, r] = [2 * k + 1, 2 * k + 2];
        let m = k;
        if (l < h.length && this.less(h[l]!, h[m]!)) m = l;
        if (r < h.length && this.less(h[r]!, h[m]!)) m = r;
        if (m === k) break;
        [h[k], h[m]] = [h[m]!, h[k]!];
        k = m;
      }
    }
    return top;
  }
}

/**
 * What a map's water comes from: each cell's height over the sea (m), its rain (m a year), its yearly and its summer's warmth (°C), what made its hollows
 * (`HOLLOW`), how fast its rock wears where water runs (mm a year: TERRAIN_RULES 2.7, some 0.02 on old flat land, 0.5 to 2 in young ranges), its share
 * of the sphere (any scale), its neighbours (up to 8 each, −1 for none); whether the world has liquid water; its radius, km; how far two cells' middles
 * are, km.
 */
export type WaterFacts = {
  over: ArrayLike<number>;
  rain: ArrayLike<number>;
  warmth: ArrayLike<number>;
  summer: ArrayLike<number>;
  /** What its sun and air could evaporate from wet ground, m a year (climate.ts, Priestley and Taylor); without it, by its warmth alone. */
  pet?: ArrayLike<number>;
  kind: ArrayLike<number>;
  wear: ArrayLike<number>;
  areas: ArrayLike<number>;
  neighbours: Int32Array;
  liquid: boolean;
  km: number;
  length: (a: number, b: number) => number;
};

/** Its seas: those big enough to be oceans are where rivers end (none so big: its biggest); a smaller hollow under the sea's level is land like any
 * other. 1 for an ocean's cell. */
export function oceansOf(over: ArrayLike<number>, areas: ArrayLike<number>, neighbours: Int32Array): Uint8Array {
  const n = over.length;
  const total = Array.from(areas).reduce((s, v) => s + v, 0);
  const each = neighbours.length / n;
  const ocean = new Uint8Array(n);
  const seen = new Uint8Array(n);
  let [biggest, most] = [[] as number[], 0];
  for (let c = 0; c < n; c++) {
    if (seen[c] || over[c]! > 0) continue;
    const part: number[] = [c];
    seen[c] = 1;
    let area = 0;
    for (let k = 0; k < part.length; k++) {
      const a = part[k]!;
      area += areas[a]!;
      for (let e = 0; e < each; e++) {
        const b = neighbours[a * each + e]!;
        if (b >= 0 && !seen[b] && over[b]! <= 0) {
          seen[b] = 1;
          part.push(b);
        }
      }
    }
    if (area >= OCEAN * total) for (const a of part) ocean[a] = 1;
    if (area > most) [biggest, most] = [part, area];
  }
  if (most < OCEAN * total) for (const a of biggest) ocean[a] = 1;
  return ocean;
}

export function waterOf({ over, rain, warmth, summer, pet, kind, wear, areas, neighbours, liquid, km, length }: WaterFacts): Water {
  const n = over.length;
  const total = Array.from(areas).reduce((s, v) => s + v, 0);
  const kmOf = (c: number) => (areas[c]! / total) * 4 * Math.PI * km * km;
  const each = neighbours.length / n;
  const ocean = oceansOf(over, areas, neighbours);
  // Its runoff: only where its summer thaws what falls (else it stays, ice); none at all without liquid water.
  const runoff = new Float32Array(n);
  if (liquid) for (let c = 0; c < n; c++) if (!ocean[c] && summer[c]! > 0) runoff[c] = Math.max(0, rain[c]! - evaporated(rain[c]!, warmth[c]!, pet ? pet[c]! : undefined));
  // The flood: in from its oceans (none: from its lowest place, where all its water ends), each cell reached from the lowest one round it.
  const filled = Float64Array.from(over, (v) => Math.round(v));
  const down = new Int32Array(n).fill(-1);
  const into = new Int32Array(n).fill(-1);
  const order = new Int32Array(n);
  const done = new Uint8Array(n);
  // (The ground under a filled hollow a little uneven, as no ground is even: its water gathers into rivers, never in parallel lines down an even
  // slope; by the cell's index, the same everywhere.)
  const under = Float64Array.from(over, (v, c) => v + UNEVEN * ((Math.imul(c + 1, 0x9e3779b1) >>> 0) / 2 ** 32 - 0.5));
  const heap = new Lowest(filled, under);
  let seas = 0;
  for (let c = 0; c < n; c++)
    if (ocean[c]) {
      done[c] = 1;
      heap.push(c);
      seas++;
    }
  let low = -1;
  if (!seas) {
    low = 0;
    for (let c = 1; c < n; c++) if (filled[c]! < filled[low]!) low = c;
    done[low] = 1;
    heap.push(low);
  }
  for (let k = 0; heap.size; k++) {
    const c = heap.pop();
    order[k] = c;
    for (let e = 0; e < each; e++) {
      const b = neighbours[c * each + e]!;
      if (b < 0 || done[b]) continue;
      done[b] = 1;
      filled[b] = Math.max(filled[b]!, filled[c]!);
      down[b] = ocean[c] ? -1 : c;
      if (ocean[c]) into[b] = c;
      heap.push(b);
    }
  }
  // Its rivers gather (TERRAIN_RULES 3.10: a tree, never strips side by side): off its hollows each place's water goes to one of the places lower round
  // it, the steepest way most often, by the place's hash (salt 2050) now and then a little aside, as the ground's small unevenness sends it; so down
  // an even slope its streams meet and join, as in Scheidegger's model. (Always to a lower place: the flood's order still runs downstream first.)
  for (let c = 0; c < n; c++) {
    if (ocean[c] || filled[c]! > over[c]! + 0.5 || down[c]! < 0) continue;
    let [best, most] = [down[c]!, -1];
    for (let e = 0; e < each; e++) {
      const b = neighbours[c * each + e]!;
      if (b < 0 || ocean[b] || filled[b]! >= filled[c]!) continue;
      const slope = (filled[c]! - filled[b]!) / Math.max(1e-6, length(c, b));
      const pull = slope * (ASIDE + (Math.imul(Math.imul(c + 1, 0x85ebca6b) ^ Math.imul(b + 1, 0xc2b2ae35) ^ 2050, 0x27d4eb2f) >>> 0) / 2 ** 32);
      if (pull > most) [best, most] = [b, pull];
    }
    down[c] = best;
  }
  // The flows, from the farthest up: what each drains, how far its water has come, the rock its rivers carry.
  const flow = new Float32Array(n);
  const drains = new Float32Array(n);
  const longest = new Float32Array(n);
  const silt = new Float64Array(n);
  for (let c = 0; c < n; c++) {
    flow[c] = (runoff[c]! * kmOf(c) * 1e6) / YEAR;
    silt[c] = runoff[c]! > 0 ? (wear[c]! / 1e6) * carrying(rain[c]!) * kmOf(c) : 0;
  }
  for (let k = n - 1; k >= 0; k--) {
    const c = order[k]!;
    const d = down[c]!;
    if (d < 0 || ocean[c]) continue;
    flow[d] = flow[d]! + flow[c]!;
    silt[d] = silt[d]! + silt[c]!;
  }
  // Its hollows: the cells the flood filled over their ground, each group of them one, spilling over the cell its water leaves by (none without
  // liquid water).
  const lake = new Int32Array(n).fill(-1);
  const lakes: Lake[] = [];
  const hollow = (cells: number[], outlet: number, rim: number): Lake => {
    const most = (k: number) => cells.filter((a) => kind[a] === k).length >= cells.length / 2;
    const full = cells.reduce((s, a) => s + kmOf(a), 0);
    return {
      cells,
      outlet,
      kind: most(HOLLOW.rift) ? 'rift' : most(HOLLOW.ice) && full <= DUG ? 'ice' : 'basin',
      rim,
      level: rim,
      full,
      area: 0,
      inflow: 0,
      outflow: 0,
      silted: 0,
      frozen: false,
      closed: false,
      flat: false,
      plain: false,
    };
  };
  // (Without a sea, where all its water ends: a lake with no way out.)
  if (low >= 0 && liquid) {
    lake[low] = 0;
    lakes.push({ ...hollow([low], -1, filled[low]!), closed: true });
  }
  for (let c = 0; c < n && liquid; c++) {
    if (lake[c]! >= 0 || ocean[c] || filled[c]! <= over[c]! + 0.5) continue;
    const id = lakes.length;
    const cells = [c];
    lake[c] = id;
    for (let k = 0; k < cells.length; k++)
      for (let e = 0; e < each; e++) {
        const b = neighbours[cells[k]! * each + e]!;
        if (b >= 0 && lake[b]! < 0 && !ocean[b] && filled[b]! > over[b]! + 0.5 && filled[b] === filled[c]) {
          lake[b] = id;
          cells.push(b);
        }
      }
    let outlet = c;
    while (outlet >= 0 && lake[outlet] === id) outlet = down[outlet]!;
    lakes.push(hollow(cells, outlet, filled[c]!));
  }
  // Each hollow, the farthest up first.
  const ground = Float32Array.from(over);
  const at = new Int32Array(n);
  order.forEach((c, k) => (at[c] = k));
  for (const l of [...lakes].sort((a, b) => (b.outlet >= 0 ? at[b.outlet]! : -1) - (a.outlet >= 0 ? at[a.outlet]! : -1))) {
    // What comes in: all that flows into it, from outside and from its own shores, and the rock its rivers bring.
    const exits = l.cells.filter((c) => down[c] === l.outlet || down[c]! < 0);
    l.inflow = exits.reduce((s, c) => s + flow[c]!, 0);
    const brought = exits.reduce((s, c) => s + silt[c]!, 0);
    const mean = (v: ArrayLike<number>) => l.cells.reduce((s, c) => s + v[c]!, 0) / l.cells.length;
    let [lost, kept] = [0, brought];
    if (mean(summer) <= 0) {
      // Under its ice today: no lake; its water goes on as ice.
      l.frozen = true;
      l.outflow = l.inflow;
      kept = 0;
    } else {
      const net = Math.max(0, OPEN * (pet ? mean(pet) : evaporating(mean(warmth))) - mean(rain));
      const loses = (net * l.full * 1e6) / YEAR;
      const lowFirst = [...l.cells].sort((a, b) => over[a]! - over[b]! || a - b);
      if (l.inflow >= SPILLED * loses && !l.closed) {
        // Kept full, spilling over, fresh; what its rivers brought since its hollow is there, more than a rift's sinking makes room for, built out
        // from its shallows to its rim (deltas: the lake left in its deepest part); filled whole, a plain they cross.
        const years = l.kind === 'ice' ? ICE_LEFT : BASIN_AGE;
        const sinks = l.kind === 'rift' ? (SINKING / 1e6) * l.full : 0;
        let left = Math.max(0, brought - sinks) * years * 1000;
        const room = l.cells.reduce((s, c) => s + (l.rim - over[c]!) * kmOf(c), 0);
        l.silted = Math.min(1, left / Math.max(1e-9, room));
        for (let k = lowFirst.length - 1; k >= 0 && left > 0; k--) {
          const c = lowFirst[k]!;
          const fills = Math.min(left, (l.rim - over[c]!) * kmOf(c));
          ground[c] = over[c]! + fills / kmOf(c);
          left -= fills;
        }
        l.area = l.cells.reduce((s, c) => (ground[c]! < l.rim - 0.5 ? s + kmOf(c) : s), 0);
        l.plain = l.area === 0;
        // (One that spilled over in a wetter age, and has not filled since: all it gets today goes to the air.)
        lost = Math.min(l.inflow, (net * l.area * 1e6) / YEAR);
        if (l.plain) kept = 0;
        l.outflow = l.inflow - lost;
      } else {
        // Closed: as big as its inflow can keep, filling its hollow from its lowest cells; salt; hardly any, a salt flat.
        l.closed = true;
        lost = l.inflow;
        const want = net > 0 ? (l.inflow * YEAR) / (net * 1e6) : l.full;
        let area = 0;
        l.level = over[lowFirst[0]!]!;
        for (const c of lowFirst) {
          if (area >= want) break;
          area += kmOf(c);
          l.level = over[c]!;
        }
        l.area = Math.min(l.full, want);
        l.flat = want < FLAT * kmOf(lowFirst[0]!);
        if (l.flat) l.level = over[lowFirst[0]!]!;
      }
    }
    // (What it loses never reaches the land below it, nor what settles in it.)
    for (let c = l.outlet; c >= 0 && (lost > 0 || kept > 0); c = down[c]!) {
      flow[c] = Math.max(0, flow[c]! - lost);
      silt[c] = Math.max(0, silt[c]! - kept);
    }
  }
  // What each place drains and how far its water has come, never on past a closed lake, where it ends.
  for (let c = 0; c < n; c++) drains[c] = ocean[c] ? 0 : kmOf(c);
  for (let k = n - 1; k >= 0; k--) {
    const c = order[k]!;
    const d = down[c]!;
    if (d < 0 || ocean[c] || (lake[c]! >= 0 && lakes[lake[c]!]!.closed && lake[d] !== lake[c])) continue;
    drains[d] = drains[d]! + drains[c]!;
    longest[d] = Math.max(longest[d]!, longest[c]! + length(c, d));
  }
  // The land that drains to no sea: whatever's way down ends in a closed lake.
  const closed = new Uint8Array(n);
  for (const c of order) {
    if (ocean[c] || !liquid) continue;
    const l = lake[c]!;
    if (l >= 0 && lakes[l]!.closed) closed[c] = 1;
    else if (down[c]! >= 0) closed[c] = closed[down[c]!]!;
  }
  const channels = new Float32Array(n * WATER);
  for (let c = 0; c < n; c++) {
    const l = lake[c]! >= 0 ? lakes[lake[c]!]! : null;
    const open = l && !l.flat && !l.plain && !l.frozen;
    channels[c * WATER] = open ? Math.max(0, Math.round(l.level - ground[c]!)) : 0;
    channels[c * WATER + 1] = l?.closed && over[c]! <= l.level ? 1 : 0;
    channels[c * WATER + 2] = Math.round(Math.log10(1 + flow[c]!) * 1000) / 1000;
    channels[c * WATER + 3] = closed[c]!;
  }
  return { down, into, order, ground, runoff, silt: Float32Array.from(silt), flow, drains, longest, lake, lakes, closed, ocean, channels };
}
