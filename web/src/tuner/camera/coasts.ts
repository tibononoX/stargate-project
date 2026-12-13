// A world's coasts and its sea's floor, each from what its plates do there (docs/TERRAIN_RULES.md 2.5 and 2.14; the owner's request, 2026-12-12:
// "Coasts that goes deep quickly exists on Earth, while also some coasts going shallow for kilometers, We need both to be computed properly as both
// are possible, so fit this in our planet generation model"). Its ocean floor cools and sinks as it ages away from the ridge that made it. A
// continent's crust never ends in a wall: it thins out towards an ocean's plate, over so many km by whether they part, slide by or push. What its
// rain and its rivers wear off its land settles on that edge and builds its shelf: the wider the longer its plates have been apart, the more rock
// its land sends down, the gentler its crust thins out; its brink where its sea stood lowest in its ice ages. So a coast left alone since its ocean
// opened goes shallow for a hundred km and more, and one an ocean's plate dives under falls off at once to its trench. Pure: what it needs of the
// map is handed to it (globeMap.ts); `thinned`, `drowned` and `plainAt` again in GLSL (tileGlsl.ts).

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const bell = (v: number, width: number) => Math.exp(-(v * v) / (width * width));

/** How far an ocean's floor goes from the ridge that makes it, km a Myr for each unit its plates part by (half of it on each side; a unit some 6 cm a year). */
export const SPREADING = 30;
/** No ocean floor is older, Myr: by then it has sunk back under another plate (the Earth's oldest, some 180 to 200). */
export const OLDEST = 180;
/** How near a ridge must be for its plate's floor to be its, km on Earth: wholly, not at all. */
export const RIDGE_REACH = [2500, 5000] as const;
/** When its floor stops sinking as the square root of its age, Myr, where Parsons and Sclater's two laws meet. */
const COOLED = 26;
/**
 * How deep an ocean's floor lies under a sea that just fills its basins, m, so many Myr after its ridge made it (Parsons and Sclater 1977): 2,500 at its ridge,
 * as the square root of its age while it cools, then slower and slower, towards 6,400.
 */
export const floorDepth = (age: number) => (age < COOLED ? 2500 + 350 * Math.sqrt(Math.max(0, age)) : 6400 - 3200 * Math.exp(-age / 62.8));

/**
 * Where a continent's plate meets an ocean's, its crust thins out, over so many km either side of where it is half gone: stretched long where they part, cut
 * short where they slide by, worn from under where the ocean's dives. That middle lies so far into its plate: behind a ridge that has just opened (the
 * Red Sea's shores), or behind the trench, which is where the two plates meet (a coast stands some 60 to 150 km off its trench).
 */
export const EDGES = { parts: 70, slides: 25, dives: 60, ridge: 110, trench: 70 } as const;
/** How much the two part, slide by and dive there, 1 in all, by how they push. */
export function doing(push: number): [parts: number, slides: number, dives: number] {
  const [parts, dives] = [smooth(0.05, 0.35, -push), smooth(0.05, 0.35, push)];
  return [parts, 1 - parts - dives, dives];
}
/** Where its crust is half gone, km into the continent's plate, and how far either side it thins out, km, as they push. */
export function edgeAt(push: number): [middle: number, wide: number] {
  const [parts, slides, dives] = doing(push);
  return [EDGES.ridge * parts + EDGES.trench * dives, EDGES.parts * parts + EDGES.slides * slides + EDGES.dives * dives];
}
/** How far that strays along their edge, km for each 1 its crust there is thicker than most: continents break along their old weaknesses, not along a line. Not over a plate that dives. */
export const STRAYS = 250;
/** How much of its continent's crust is there, 0 to 1, `into` km into the continent's plate (under 0: out on the ocean's), as they push; `grain`: how much thicker than most its crust is. */
export function thinned(into: number, push: number, grain: number): number {
  const [middle, wide] = edgeAt(push);
  return smooth(middle - wide, middle + wide, into + STRAYS * grain * (1 - doing(push)[2]));
}
/** A trench, 0 to 1, so many km over the plate that stays up (under 0: out on the one that dives): where the two meet, steeper on that side. */
export const trench = (over: number) => bell(over, over > 0 ? 60 : 45);

/**
 * What builds a shelf (2.14). `flat`: how fast quiet land wears, mm a year (km a Myr), `ranges`: how much faster its highest ranges; `kept`: how much of what
 * reaches a coast stays on its continent's edge (a third, the rest gone down to the deep; and over tens of Myr land wears some four times slower than today's
 * rivers carry: Whitehead and Clift's 371 m over the Earth's ocean floors in 65 Myr). `sinks`: a wedge of rock presses its edge down, room for so many times
 * what would fill it. How long a coast has been building its, Myr: since its ocean opened, up to `oldest`; but a plate that dives carries off what comes down to
 * it (`trenched`), one that slides by takes it along (`slid`). `front`: how steep a shelf's outer side stands, down to the deep (some 3 to 4 degrees on Earth).
 */
export const SHELVES = { flat: 0.03, ranges: 0.5, kept: 0.08, sinks: 2.5, oldest: 150, trenched: 7, slid: 25, near: [150, 400], front: 0.06 } as const;
/** How long a coast has been building its shelf, Myr: its floor's age beside it, unless an edge of its plate is near (`into` km) where they dive or slide by. */
export function building(age: number, into: number, push: number): number {
  const [, slides, dives] = doing(push);
  const near = 1 - smooth(SHELVES.near[0], SHELVES.near[1], Math.abs(into));
  const all = Math.min(SHELVES.oldest, age);
  return all + near * (dives * (Math.min(all, SHELVES.trenched) - all) + slides * (Math.min(all, SHELVES.slid) - all));
}
/**
 * How far down its own edge a coast is filled, m: its crust's depth under its shelf's brink. A wedge of `mud` km² across its coast, on an edge that goes down
 * `steep` m a metre, pressing it down as it grows. (So its shelf is some `fill / steep` m wide.)
 */
export const filled = (steep: number, mud: number) => Math.sqrt((2 * steep * Math.max(0, mud) * 1e6) / SHELVES.sinks);

/**
 * How fast a world's land wears against the Earth's, by what its rivers have to carry it with (Syvitski and Milliman 2007: the rock a river brings goes with the warmth of its
 * land, from 2 °C up, and with its water to the power 0.31): its mean warmth, °C, its mean rain against the Earth's.
 */
export const wearing = (warmth: number, rain: number) => (Math.min(30, Math.max(2, warmth)) / 15) * Math.max(0.01, rain) ** 0.31;

/**
 * Reefs (TERRAIN_RULES 3.1): where its sea is warm (a year's mean over `from` to `whole` °C), where there is life to build them and little mud comes down (under `mud` to twice
 * that, km² a Myr), over about half of such coasts (a noise some `km` across): they grow up as their shelf sinks, its brink only `top` m deep, its front `front` times as steep
 * (the Bahamas, the Great Barrier Reef).
 */
export const REEFS = { from: 21, whole: 25, mud: 3, km: 1500, top: 28, front: 3 } as const;

/**
 * Its shelf's brink, m under its sea: where its sea stood lowest in its ice ages, its waves planing it again and again (the Earth's some 130 to 140); with
 * none, where its storms' waves still stir its floor (`waves` over its gravity); as much deeper as `ice` where its ice sheets reached the sea and dug it (the
 * Antarctic's 300 to 500).
 */
export const BRINK = { waves: 70, ice: 240 } as const;

/**
 * How deep the sea is where its floor as its plates made it lies `deep` m under it: over a shelf (down to `fill`) as a beach's own curve, steep off the shore, then hardly
 * (Dean's, as the two thirds power of how far out), to its `brink`; past it down its front, `steeper` times as steep as its crust's edge, to its floor. `scale`: that
 * floor as deep as its water fills it. Never deeper than that floor; none under it where nothing fills it.
 */
export function drowned(deep: number, fill: number, brink: number, steeper: number, scale: number): number {
  const sunk = scale * deep;
  if (deep <= 0 || fill < 1) return sunk;
  // (A shelf hardly filled ends sooner, and shallower.)
  const edge = Math.min((brink * fill) / (fill + 2 * brink), scale * fill);
  if (deep <= fill) return Math.min(sunk, edge * Math.cbrt((deep / fill) ** 2));
  return Math.min(Math.max(sunk, edge), edge + Math.max(1.5 * scale, steeper) * (deep - fill));
}

/**
 * Its coasts' own plains: the same mud, laid behind its shores each time its sea stood higher (its long phases come some `high` m up). So where an edge is well filled (`fill` m down it and more)
 * its land under that rises hardly at first, `kept` of its slope at the shore, and is as it was well over it: the low plains behind a quiet coast's wide shelf, none behind one whose plate dives,
 * whose ranges rise from the beach.
 */
export const PLAINS = { high: 100, fill: 1200, kept: 0.15 } as const;
/** How high its land stands over its sea there, m, where it would stand h over it with no such plain: never under its sea, higher land always higher. */
export function plainAt(h: number, fill: number): number {
  const p = PLAINS.high * Math.min(1, fill / PLAINS.fill);
  return p > 0 && h > 0 ? (h * (h + PLAINS.kept * p)) / (h + p) : h;
}

/** What each coast's land sends down to it, and how far along it goes: the map's cells, their share of the sphere in km², how far apart they are (km), which are land,
 * how mountainous each (0 to 1). */
export type MudFacts = { areas: ArrayLike<number>; km: number; land: ArrayLike<number>; mountains: ArrayLike<number>; neighbours: Int32Array };
/** How many times it is spread over the cells round each: some 170 km along its coasts (their currents'), and off them. */
const SPREAD = 4;
/**
 * The rock its coasts get off their land, km² across them a Myr, each cell's: what wears off each place of its land goes to the coast nearest to it (as its rivers
 * have in turn, over tens of Myr), the more where it is mountainous; spread along its coast; none far from any. And `along`: any number of its coasts' own, spread
 * the same way (its mean over the coasts near each cell).
 */
export function mudOf(f: MudFacts, along: ArrayLike<number>[] = []): { mud: Float32Array; along: Float32Array[] } {
  const n = f.areas.length;
  const each = f.neighbours.length / n;
  const mouth = new Int32Array(n).fill(-1);
  const queue: number[] = [];
  // Its coasts: its land beside its sea. Then its land behind them, the nearest first.
  for (let c = 0; c < n; c++) {
    if (!f.land[c]) continue;
    for (let e = 0; e < each; e++) {
      const b = f.neighbours[c * each + e]!;
      if (b >= 0 && !f.land[b]) {
        mouth[c] = c;
        queue.push(c);
        break;
      }
    }
  }
  const coasts = queue.length;
  const load = new Float64Array(n);
  for (let k = 0; k < queue.length; k++) {
    const c = queue[k]!;
    load[mouth[c]!] = load[mouth[c]!]! + f.areas[c]! * (SHELVES.flat + SHELVES.ranges * f.mountains[c]!);
    for (let e = 0; e < each; e++) {
      const b = f.neighbours[c * each + e]!;
      if (b < 0 || !f.land[b] || mouth[b]! >= 0) continue;
      mouth[b] = mouth[c]!;
      queue.push(b);
    }
  }
  // Spread: each field's sum over the coasts near a cell, over how much coast there is near it.
  const spread = (from: Float64Array): Float64Array => {
    let was = from;
    for (let p = 0; p < SPREAD; p++) {
      const now = new Float64Array(n);
      for (let c = 0; c < n; c++) {
        let [sum, all] = [was[c]!, 1];
        for (let e = 0; e < each; e++) {
          const b = f.neighbours[c * each + e]!;
          if (b < 0) continue;
          sum += was[b]!;
          all++;
        }
        now[c] = sum / all;
      }
      was = now;
    }
    return was;
  };
  const only = (v: (c: number) => number) => {
    const out = new Float64Array(n);
    for (let k = 0; k < coasts; k++) out[queue[k]!] = v(queue[k]!);
    return spread(out);
  };
  const here = only(() => 1);
  const mean = (v: (c: number) => number) => {
    const sum = only(v);
    return Float32Array.from({ length: n }, (_, c) => (here[c]! > 1e-9 ? sum[c]! / here[c]! : 0));
  };
  const mud = mean((c) => (SHELVES.kept * load[c]!) / (1.2 * f.km));
  // (A straight coast's own share of the cells round it, spread: some 0.24. Fading well off it, so that no island far out has a continent's shelf.)
  for (let c = 0; c < n; c++) mud[c] = mud[c]! * smooth(0.004, 0.06, here[c]!);
  return { mud, along: along.map((v) => mean((c) => v[c]!)) };
}

/**
 * Its sea's colours by how deep it is, looking down into it: its deep water's dark blue; over its shelves (from `from` m to `to` m) greener and paler, for its rivers' mud and all that lives in the
 * light there; and its floor through it, pale sand, so much of its light lost a metre on the way down and back, red first, then green and blue (Maritorena, Morel and Gentili 1994: some 0.35, 0.075
 * and 0.065 each way in clear water; `fades`: both ways, as colours are painted, 2.2 times as slowly as light itself): turquoise over some 20 m and less. (`film`: its thinnest water is still water.)
 */
export const WATERS = { deep: [0.025, 0.085, 0.17], shelf: [0.05, 0.19, 0.28], from: 260, to: 40, floor: [0.62, 0.66, 0.52], fades: [0.32, 0.068, 0.059], film: 1.5 } as const;
/** Its sea's colour where its floor lies so far `over` it, m (under 0). In GLSL the same: `SEA_GLSL`. */
export function seaAt(over: number): [number, number, number] {
  const down = Math.max(0, -over);
  const k = 1 - smooth(WATERS.to, WATERS.from, down);
  return WATERS.deep.map((deep, i) => {
    const water = deep + (WATERS.shelf[i]! - deep) * k;
    return water + (WATERS.floor[i]! - water) * Math.exp(-WATERS.fades[i]! * (down + WATERS.film));
  }) as [number, number, number];
}
const v3 = (c: readonly number[]) => `vec3(${c.map((v) => (Number.isInteger(v) ? `${v}.0` : String(v))).join(', ')})`;
export const SEA_GLSL = `
vec3 seaAt(float over) {
  float down = max(0.0, -over);
  vec3 water = mix(${v3(WATERS.deep)}, ${v3(WATERS.shelf)}, 1.0 - smoothstep(${WATERS.to}.0, ${WATERS.from}.0, down));
  return mix(water, ${v3(WATERS.floor)}, exp(-${v3(WATERS.fades)} * (down + ${WATERS.film})));
}`;
