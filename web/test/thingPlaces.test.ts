// Where every rock, bush and flower is (src/tuner/camera/thingPlaces.ts; docs/land-up-close-plan/13-rocks-bushes-and-flowers.md): one place each, the same whoever
// looks and from however far, as many as its ground has, clear of the trees, of one another and of the gate, told as its ground is (its season, its snow). The
// processor's way, the graphics card's the same (treePlacesGlsl.ts; glThings.ts compareThings measures them against each other in the page).
import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import { chartOfLatLon, mapWayOf, planet, recentre, UP } from '../src/tuner/camera/globe.ts';
import { onMap } from '../src/tuner/camera/globeMap.ts';
import { climates, groundAt, KAWOOSH, KAWOOSH_MARGIN, limits, points, TREE, woodedAt } from '../src/tuner/camera/land.ts';
import { frameAt, thingsAtGate } from '../src/tuner/camera/glThings.ts';
import { areaOf, BIG, bigOf, BREAKS, KIND_BITS, SHOWS, CLASSES, classOf, coverOf, FIELDS, FINE, fineOf, gatheredThings, kindOf, LAIN, LIES, liesOf, mayBe, OFTEN, PATCHES_OF, ROCKY, ROOMS, SHADED, SIZED, SLOPES, southOf, thingsIn, TREE_ROOM, warmthOf, WARMTH, wideOf, widestFirst, type Which } from '../src/tuner/camera/thingPlaces.ts';
import { acrossOf, BLOCK, chartFit, footOf, gathered, latticeOf, moundIn, moundNear, MOUNDS, onChart, PATCHES, RAW, TILE, TILES, treesIn, wayOfCell, WORDS, type Trees } from '../src/tuner/camera/treePlaces.ts';
import { GROWN_FS, LIES_FS } from '../src/tuner/camera/treePlacesGlsl.ts';
import { sizeIn } from '../src/tuner/camera/thingPlaces.ts';
import { FRAMES, PAIRS, picturedOf, PLANT_TINT, speckVs, thingVs } from '../src/tuner/camera/thingsGlsl.ts';
import { COVERS } from '../src/tuner/camera/cover.ts';
import { ballOf, isPlant, isRock, KINDS, modelOf, ROCK_TINT, type Kind } from '../src/tuner/camera/things.ts';
import { BROKEN, rocksOf, WORN } from '../src/tuner/rocks/make.ts';
import { has } from '../src/tuner/camera/forms.ts';
import { worldForms } from '../src/tuner/camera/worldBlock.ts';

// (The planet worked out once: some seconds.)
beforeAll(() => void planet(), 60_000);
afterEach(() => void recentre('gate'));

type Lying = { i: number; j: number; x: number; y: number; z: number; kind: Kind; size: number; cover: string; south: number; mean: number; half: number; lies: number };
/** A block's things by what is kept of them, where they are on the chart now. */
function lying(which: Which, face: number, bi: number, bj: number, t: Trees): Lying[] {
  const fine = fineOf(which);
  const fit = chartFit(face, bi, bj, undefined, fine);
  return Array.from({ length: t.words.length / LAIN }, (_, k) => {
    const [place, kept, lies, warm] = [0, 1, 2, 3].map((n) => t.words[LAIN * k + n]!) as [number, number, number, number];
    const { x, z } = onChart(fit, ...acrossOf(place));
    const [mean, half] = warmthOf(warm);
    return { i: (bi * BLOCK + ((place & 65535) + 0.5) / 256) / fine, j: (bj * BLOCK + ((place >>> 16) + 0.5) / 256) / fine, x, y: footOf(t, kept), z, kind: kindOf(kept), size: bigOf(kept), cover: coverOf(lies), south: southOf(lies), mean, half, lies: liesOf(warm) };
  });
}
/** The things of the tile a place of the planet is in, the chart moved there; which tile; how many hectares it is. */
function round(which: Which, [latitude, longitude]: readonly [number, number]): { things: Lying[]; face: number; ti: number; tj: number; hectares: number } {
  recentre('gate');
  recentre(chartOfLatLon(latitude, longitude));
  const [face, i, j] = latticeOf(mapWayOf(latitude, longitude));
  const [ti, tj] = [Math.floor((i * fineOf(which)) / TILE), Math.floor((j * fineOf(which)) / TILE)];
  const n = BLOCK / TILE;
  return { things: lying(which, face, Math.floor(ti / n), Math.floor(tj / n), gatheredThings(thingsIn(which, face, ti, tj))), face, ti, tj, hectares: (areaOf(which, ti, tj) * TILE * TILE) / 1e4 };
}
/** A place of each ground on the trial's world, its whole tile of that one cover (the woods treePlaces.test.ts's). */
const AT = { meadow: [43.1491, 65.0614], woods: [-6.3742, -78.1575], desert: [22.0488, 56.072], rock: [-64.7071, 80.6033], ice: [46.7773, -133.9169], taiga: [-49.552, -26.8781], savanna: [13.5914, -41.5222] } as const;
const count = (things: readonly Lying[], ...of: Kind[]) => things.filter((t) => of.includes(t.kind)).length;
const ROCKS: Kind[] = [...WORN, ...BROKEN];

describe('where each rock, bush and flower is', () => {
  it('has as many of each as its ground grows: bushes and flowers in a meadow, ferns and logs under trees, rocks alone on sand, hardly any on ice', { timeout: 120_000 }, () => {
    const at = (name: keyof typeof AT) => ({ big: round('big', AT[name]), small: round('small', AT[name]) });
    const a = (r: { things: Lying[]; hectares: number }, ...of: Kind[]) => count(r.things, ...of) / r.hectares;
    const [meadow, woods, desert, ice] = [at('meadow'), at('woods'), at('desert'), at('ice')];
    expect(a(meadow.big, 'bush')).toBeGreaterThan(30);
    expect(a(meadow.big, 'bush')).toBeLessThan(200);
    expect(a(meadow.small, 'yellow', 'orange', 'white')).toBeGreaterThan(100);
    // (A cold meadow, tundra: its tufts its cotton grass and its sedges' tussocks, phase 6.)
    expect(a(meadow.small, 'tuft', 'cotton', 'tussock')).toBeGreaterThan(100);
    expect(a(meadow.big, 'log', 'stump')).toBe(0);
    expect(a(woods.small, 'fern')).toBeGreaterThan(40);
    expect(a(woods.big, 'log', 'stump')).toBeGreaterThan(1);
    expect(a(desert.big, ...ROCKS)).toBeGreaterThan(4);
    expect(a(desert.small, 'yellow', 'orange', 'white', 'tuft', 'fern')).toBe(0);
    expect(a(desert.big, 'bush')).toBeLessThan(a(meadow.big, 'bush') / 5);
    expect(a(ice.big, ...ROCKS)).toBeLessThan(15);
    expect(a(ice.big, 'bush') + a(ice.small, 'yellow', 'orange', 'white', 'tuft')).toBe(0);
    for (const r of [meadow, woods, desert, ice]) {
      expect(r.big.things.every((t) => (BIG as readonly Kind[]).includes(t.kind))).toBe(true);
      expect(r.small.things.some((t) => (BIG as readonly Kind[]).includes(t.kind))).toBe(false);
    }
    // (As big as their kind is, a few great boulders among many small rocks.)
    for (const t of [...meadow.big.things, ...woods.small.things]) {
      expect(t.size, t.kind).toBeGreaterThanOrEqual(SIZED[t.kind][0] - 1e-6);
      expect(t.size, t.kind).toBeLessThanOrEqual(SIZED[t.kind][0] + SIZED[t.kind][1] + 1e-6);
    }
    const rocks = [...desert.big.things, ...meadow.big.things].filter((t) => isRock(t.kind)).map((t) => t.size).sort((p, q) => p - q);
    expect(rocks[rocks.length >> 1]).toBeLessThan(0.9);
    expect(rocks[rocks.length - 1]).toBeGreaterThan(1.8);
  });

  it('carpets a taiga’s floor with berry shrubs, no grass nor flowers on it; lichen and cushions on the open cold ground; spikes in the meadows (phase 2)', { timeout: 120_000 }, () => {
    const a = (r: { things: Lying[]; hectares: number }, ...of: Kind[]) => count(r.things, ...of) / r.hectares;
    // (The "meadow" here is a cold one, tundra over its whole tile.)
    const [taiga, cold, woods] = [round('small', AT.taiga), round('small', AT.meadow), round('small', AT.woods)];
    expect([taiga, cold, woods].map((r) => [...new Set(r.things.map((t) => t.cover))])).toEqual([['taiga'], ['tundra'], ['woods']]);
    expect(a(taiga, 'berry')).toBeGreaterThan(800);
    expect(a(taiga, 'tuft', 'yellow', 'orange', 'white', 'spike', 'cushion')).toBe(0);
    expect(a(cold, 'berry')).toBeGreaterThan(200);
    expect(a(cold, 'lichen')).toBeGreaterThan(50);
    expect(a(cold, 'cushion')).toBeGreaterThan(5);
    // (Where trees stand close, hardly any lichen: none in the woods, fewer under the taiga's trees than on the open tundra.)
    expect(a(woods, 'lichen', 'cushion')).toBe(0);
    expect(a(taiga, 'lichen')).toBeLessThan(a(cold, 'lichen'));
    expect(a(woods, 'tuft')).toBeGreaterThan(100);
    expect(a(woods, 'spike')).toBeGreaterThan(10);
    for (const t of [...taiga.things, ...cold.things]) expect(t.size, t.kind).toBeLessThanOrEqual(SIZED[t.kind][0] + SIZED[t.kind][1] + 1e-6);
  });

  it('strews a savanna with thorn bushes, termite mounds and tussocks, a desert with grey shrubs and (without cacti) hummock grass (phase 3)', { timeout: 120_000 }, () => {
    const a = (r: { things: Lying[]; hectares: number }, ...of: Kind[]) => count(r.things, ...of) / r.hectares;
    const [savanna, desert, woods] = [{ big: round('big', AT.savanna), small: round('small', AT.savanna) }, { big: round('big', AT.desert), small: round('small', AT.desert) }, round('big', AT.woods)];
    expect([...new Set(savanna.big.things.map((t) => t.cover))]).toEqual(['savanna']);
    expect(a(savanna.big, 'thorn')).toBeGreaterThan(5);
    expect(a(savanna.big, 'mound')).toBeGreaterThan(0);
    expect(a(savanna.small, 'tussock')).toBeGreaterThan(50);
    expect(a(desert.big, 'greyShrub')).toBeGreaterThan(3);
    expect(a(desert.big, 'mound')).toBe(0);
    expect(a(desert.small, 'tussock') > 0).toBe(!has(worldForms().bits, 'cactus'));
    expect(a(woods, 'thorn', 'mound', 'greyShrub')).toBe(0);
  });

  it("heaves a tundra's ground into earth hummocks and leaves an old wood's floor its windthrow mounds; both past the first 32 kinds, kept whole (part 10)", { timeout: 120_000 }, () => {
    const a = (r: { things: Lying[]; hectares: number }, ...of: Kind[]) => count(r.things, ...of) / r.hectares;
    const tundras = ([[-48, -90], [-56, 90], [-39, -33], [-12, 174]] as const).map((at) => round('small', at));
    const tundra = { things: tundras.flatMap((r) => r.things), hectares: tundras.reduce((sum, r) => sum + r.hectares, 0) };
    const [woods, savanna] = [round('big', AT.woods), round('big', AT.savanna)];
    expect(KINDS.indexOf('hummock')).toBeGreaterThan(31);
    expect(KINDS.indexOf('tipMound')).toBeGreaterThan(31);
    expect(KINDS.length).toBeLessThanOrEqual(2 ** KIND_BITS);
    // (Lying() reads each back from what is kept: its kind and its size there whole.)
    expect(a(tundra, 'hummock')).toBeGreaterThan(30);
    for (const h of tundra.things.filter((t) => t.kind === 'hummock')) expect(h.size).toBeGreaterThanOrEqual(SIZED.hummock[0] - 1e-9);
    expect(a(woods, 'tipMound')).toBeGreaterThan(10);
    expect(a(woods, 'tipMound')).toBeLessThan(80);
    expect(a(savanna, 'tipMound') + a(round('small', AT.savanna), 'hummock')).toBe(0);
  });

  it("stands a savanna's termite mounds evenly spaced where their squares have them, its thorns crowding them where its world has thickets (part 10)", { timeout: 120_000 }, () => {
    const r = round('big', AT.savanna);
    const mounds = r.things.filter((t) => t.kind === 'mound');
    // (Each where its square's is, to a 256th of a cell; some 3 a hectare, 0.5 to 6 in the sources: F36, S237, S239.)
    for (const m of mounds) {
      const at = moundIn(r.face, Math.floor(m.i), Math.floor(m.j));
      expect(at).not.toBeNull();
      expect(Math.abs(m.i - Math.floor(m.i) - (at![0] + 0.5) / 256)).toBeLessThan(1e-6);
      expect(Math.abs(m.j - Math.floor(m.j) - (at![1] + 0.5) / 256)).toBeLessThan(1e-6);
    }
    expect(mounds.length / r.hectares).toBeGreaterThan(1);
    expect(mounds.length / r.hectares).toBeLessThan(5);
    // (Evenly spaced: Clark and Evans's R well over 1, S247.)
    const [xs, zs] = [mounds.map((m) => m.x), mounds.map((m) => m.z)];
    const area = (Math.max(...xs) - Math.min(...xs)) * (Math.max(...zs) - Math.min(...zs));
    const nearest = mounds.map((m) => Math.min(...mounds.filter((o) => o !== m).map((o) => Math.hypot(o.x - m.x, o.z - m.z))));
    expect(nearest.reduce((a, b) => a + b, 0) / nearest.length / (0.5 / Math.sqrt(mounds.length / area))).toBeGreaterThan(1.3);
    // (Its thorns: so many more round its mounds where its world has thickets (S238), as many as elsewhere where they are bare (S237).)
    const thorns = r.things.filter((t) => t.kind === 'thorn');
    const by = thorns.filter((t) => moundNear(r.face, Math.floor(t.i), Math.floor(t.j), t.i - Math.floor(t.i), t.j - Math.floor(t.j)) < MOUNDS.thicket).length / thorns.length;
    const cells = (MOUNDS.thicket ** 2 * Math.PI) / MOUNDS.every ** 2;
    if (has(worldForms().bits, 'thickets')) expect(by).toBeGreaterThan(2 * cells);
    else expect(by).toBeLessThan(1.5 * cells);
  });

  it('lays rocks as they broke where it freezes, on bare rock and under steep slopes, worn round where it is warm; the bedrock showing only in what is big', { timeout: 120_000 }, () => {
    const broken = (r: { things: Lying[] }) => {
      const rocks = r.things.filter((t) => (ROCKS as string[]).includes(t.kind));
      return rocks.filter((t) => (BROKEN as readonly string[]).includes(t.kind)).length / Math.max(1, rocks.length);
    };
    // (By the equator, warm and wet, few; on the bare rock near the pole, most; a cool hilly meadow between.)
    const [woods, meadow, rock] = [round('big', AT.woods), round('big', AT.meadow), round('big', AT.rock)];
    for (const r of [woods, meadow]) expect(r.things.filter((t) => isRock(t.kind)).length).toBeGreaterThan(20);
    expect(broken(woods)).toBeGreaterThan(0.03);
    expect(broken(woods)).toBeLessThan(0.35);
    expect(broken(meadow)).toBeGreaterThan(broken(woods));
    expect(broken(rock)).toBeGreaterThan(broken(woods) + 0.3);
    // (Every form of each family is laid somewhere: the four of each by the cell's own number.)
    const all = new Set([...meadow.things, ...rock.things, ...round('big', AT.desert).things].map((t) => t.kind));
    for (const form of ROCKS.filter((f) => f !== 'rock8')) expect(all.has(form), form).toBe(true);
    for (const t of [...meadow.things, ...rock.things]) if (t.kind === 'rock8') expect(t.size).toBeGreaterThanOrEqual(SIZED.rock8[0] + SHOWS * SIZED.rock8[1] - 1e-6);
  });

  it('has as many to the square metre whatever its cell’s size: a cell narrower by its cube’s corner holds one the less often', () => {
    const p = [1234, 5, -777] as const;
    for (const which of ['big', 'small'] as const) {
      const often = (area: number) => Array.from({ length: 20_000 }, (_, k) => mayBe(which, p, 0.5, area, (k + 0.5) / 20_000, 0.5)).filter(Boolean).length / 20_000 / area;
      const [wide, narrow] = which === 'big' ? [28, 17] : [1.9, 1.1];
      expect(often(narrow) / often(wide), which).toBeCloseTo(1, 2);
    }
  });

  it('keeps each where it is, whatever the chart: the same cells, the same things, as high', { timeout: 60_000 }, () => {
    for (const which of ['big', 'small'] as const) {
      const { things, face, ti, tj } = round(which, AT.meadow);
      expect(things.length).toBeGreaterThan(200);
      recentre({ x: 2600, z: -1900 });
      const n = BLOCK / TILE;
      const [bi, bj] = [Math.floor(ti / n), Math.floor(tj / n)];
      const again = lying(which, face, bi, bj, gatheredThings(thingsIn(which, face, ti, tj)));
      expect(again.map((t) => [t.i, t.j, t.kind, t.size, t.cover])).toEqual(things.map((t) => [t.i, t.j, t.kind, t.size, t.cover]));
      expect(Math.max(...again.map((t, k) => Math.abs(t.y - things[k]!.y)))).toBeLessThan(1e-3);
      for (const t of again.filter((_, k) => k % 40 === 0)) {
        const is = points.chart(points.fromMap(wayOfCell(face, t.i, t.j)));
        expect(Math.hypot(t.x - is.x, t.z - is.z)).toBeLessThan(2e-3);
      }
    }
  });

  it('lays each on the ground walked on, over the sea, what is big in no tree and in no other', { timeout: 60_000 }, () => {
    const { things, face, ti, tj } = round('big', AT.woods);
    const fit = chartFit(face, Math.floor((ti * TILE) / BLOCK), Math.floor((tj * TILE) / BLOCK));
    const { words } = gathered(treesIn(face, ti, tj));
    const trees = Array.from({ length: words.length / WORDS }, (_, k) => ({ ...onChart(fit, ...acrossOf(words[WORDS * k]!)) }));
    expect(trees.length).toBeGreaterThan(400);
    const room = (t: Lying) => ROOMS[t.kind as (typeof BIG)[number]] * t.size;
    for (const t of things) {
      expect(Math.abs(groundAt(t.x, t.z) - t.y), 'its foot, m').toBeLessThan(0.02);
      expect(t.y).toBeGreaterThan(limits.sea);
      for (const o of trees) if (Math.abs(o.x - t.x) < 5) expect(Math.hypot(o.x - t.x, o.z - t.z), 'from a tree, m').toBeGreaterThan(TREE_ROOM + room(t) - 0.02);
      for (const o of things) if (o !== t && Math.abs(o.x - t.x) < 8) expect(Math.hypot(o.x - t.x, o.z - t.z), 'from another, m').toBeGreaterThan(room(o) + room(t) - 0.02);
    }
    // (The small ones on it too: each place its own triangle's height.)
    for (const t of round('small', AT.woods).things.filter((_, k) => k % 7 === 0)) expect(Math.abs(groundAt(t.x, t.z) - t.y)).toBeLessThan(0.02);
  });

  it('tells each as its ground is: its cover, its half of the planet, its warmth to an eighth of a degree', { timeout: 60_000 }, () => {
    // (One place in each half of the planet.)
    for (const name of ['meadow', 'rock'] as const) {
      const { things } = round('big', AT[name]);
      for (const t of things.filter((_, k) => k % 5 === 0)) {
        const y = groundAt(t.x, t.z);
        const c = climates.at(t.x, t.z, y);
        woodedAt(t.x, t.z, y, c);
        expect(t.cover).toBe(TREE.cover);
        expect(t.south).toBe(AT[name][0] < 0 ? 1 : 0);
        expect(Math.abs(t.mean - (TREE.warm + 1.5 * TREE.field)), 'its year, °C').toBeLessThan(0.5 / WARMTH.of + 0.02);
        expect(Math.abs(t.half - c.half), 'half its swing, °C').toBeLessThan(0.5 / WARMTH.of + 0.02);
      }
      // (Over the trees' limit the ground is painted bare all year, its rocks so too; in a meadow snow lies as the season has it.)
      const all = (lies: number) => things.filter((t) => t.lies === lies).length / things.length;
      if (name === 'meadow') expect(all(LIES.season)).toBe(1);
      else expect(all(LIES.never)).toBeGreaterThan(0.9);
    }
  });

  it('leaves the gate, its DHD and where the kawoosh comes out clear, whatever the chart', { timeout: 60_000 }, () => {
    for (const which of ['big', 'small'] as const) {
      const fine = fineOf(which);
      const gate = latticeOf(onMap(planet().turn, UP));
      const b = { face: gate[0], i: Math.floor((gate[1] * fine) / BLOCK), j: Math.floor((gate[2] * fine) / BLOCK) };
      // (A thing in every cell of its block: those left out are only those round it.)
      const kind = which === 'big' ? 'bush' : 'yellow';
      const raw = new Uint32Array(BLOCK * BLOCK * RAW);
      for (let k = 0; k < BLOCK * BLOCK; k++) raw.set([((k % BLOCK) << 8) | 128 | (Math.floor(k / BLOCK) << 24) | (128 << 16), 0, 255 | (KINDS.indexOf(kind) << 8), 1], k * RAW);
      const here = () => lying(which, b.face, b.i, b.j, gatheredThings(raw, thingsAtGate(b, which)));
      const left = here();
      expect(left.length).toBeLessThan(BLOCK * BLOCK);
      expect(left.length).toBeGreaterThan(BLOCK * BLOCK * 0.9);
      for (const t of left) {
        const reach = which === 'big' ? ROOMS.bush * t.size : 0;
        expect(Math.hypot(t.x, t.z)).toBeGreaterThan(3.6 + reach);
        expect(Math.hypot(t.x + 4.1, t.z - 4.6)).toBeGreaterThan(1.5 + reach - 0.01);
        expect(Math.abs(t.x) < KAWOOSH.wide + KAWOOSH_MARGIN && t.z > 0 && t.z < KAWOOSH.long + KAWOOSH_MARGIN, `${t.x}, ${t.z}`).toBe(false);
      }
      recentre({ x: 900, z: 400 });
      expect(here().map((t) => [t.i, t.j])).toEqual(left.map((t) => [t.i, t.j]));
      recentre('gate');
    }
  });

  it('hands the card each tile’s things the widest first, none lost, and knows how many are so wide', { timeout: 60_000 }, () => {
    const n = BLOCK / TILE;
    const { face, ti, tj } = round('big', AT.meadow);
    const raw = new Uint32Array(BLOCK * BLOCK * RAW);
    const [bi, bj] = [Math.floor(ti / n), Math.floor(tj / n)];
    for (const [a, c] of [[0, 0], [1, 0], [3, 2]] as const) thingsIn('big', face, bi * n + a, bj * n + c, raw);
    const t = gatheredThings(raw);
    const { words, upTo } = widestFirst(t);
    const each = PATCHES / TILES;
    const four = (of: Uint32Array, k: number) => Array.from(of.subarray(LAIN * k, LAIN * (k + 1))).join();
    for (let tile = 0; tile < TILES; tile++) {
      const [first, end] = [t.ends[tile * each]!, t.ends[(tile + 1) * each]!];
      const wide = Array.from({ length: end - first }, (_, k) => ((w) => classOf(wideOf(kindOf(w), bigOf(w))))(words[LAIN * (first + k) + 1]!));
      expect(wide).toEqual([...wide].sort((a, b) => b - a));
      for (let c = 0; c < CLASSES; c++) expect(upTo[tile * CLASSES + c]).toBe(wide.filter((v) => v >= c).length);
      const all = (of: Uint32Array) => Array.from({ length: end - first }, (_, k) => four(of, first + k)).sort();
      expect(all(words)).toEqual(all(t.words));
    }
    // (None of those still seen there left out: a class begins under the width asked for.)
    for (const w of [0.05, 0.2, 1.31, 6]) for (const v of [w, w * 1.01, w * 1.4]) expect(classOf(v)).toBeGreaterThanOrEqual(classOf(w));
  });

  it('paints each kind whole: its model in its ball, its pictures all round over the ground, its two colours the world’s', () => {
    // (The rocks a world's own, the ball they fill the same in all: rocks.test.ts for all the bedrocks.)
    const quarried = rocksOf('granite', 3000, ROCK_TINT).full;
    for (const kind of KINDS) {
      const { centre, radius } = ballOf(kind);
      const corners = isRock(kind) ? quarried[kind].corners : modelOf(kind).corners;
      let most = 0;
      const tints = new Set<number>();
      for (let i = 0; i < corners.length; i += 9) {
        // (What goes into the ground, where it goes in.)
        // (A rock's: what is over its ground, where it is seen; rocks.test.ts.)
        if (!isRock(kind) || corners[i + 1]! > -0.01) most = Math.max(most, Math.hypot(corners[i]! - centre[0], Math.max(0, corners[i + 1]!) - centre[1], corners[i + 2]! - centre[2]));
        if (corners[i + 6]! < 0) tints.add(Math.floor(-corners[i + 6]! - 0.5));
      }
      if (isRock(kind)) expect(most, kind).toBeLessThan(radius + 1e-3);
      else expect(most, kind).toBeCloseTo(radius, 6);
      for (const t of tints) expect(PAIRS[kind], `${kind}: ${t}`).toContain(t);
      // (A plant's colours its own, its leaves its kind's now: plants.ts.)
      if (isPlant(kind)) expect([tints.size, ...PAIRS[kind]], kind).toEqual([0, PLANT_TINT, PLANT_TINT]);
      expect(picturedOf(kind).to).toBeLessThan(picturedOf(kind).from);
    }
    for (let j = 0; j < FRAMES; j++)
      for (let i = 0; i < FRAMES; i++) {
        const { way, right, up } = frameAt(i, j);
        const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
        for (const [a, b, is] of [[way, way, 1], [right, right, 1], [up, up, 1], [way, right, 0], [way, up, 0], [right, up, 0]] as const) expect(dot(a, b)).toBeCloseTo(is, 9);
        expect(way[1]).toBeGreaterThanOrEqual(-1e-9);
      }
  });

  it('is worked out and drawn by the same numbers on the card', () => {
    for (const [kind, often] of Object.entries(OFTEN)) expect(GROWN_FS, kind).toContain(String(+(often * (kind === 'rock' ? SLOPES.steep : 1)).toFixed(6)));
    for (const n of [FIELDS.few, FIELDS.from, FIELDS.to, PATCHES_OF.open, PATCHES_OF.wooded, SHADED.tuft, SHADED.flower, ROCKY.ice, ROCKY['bare rock'], ...Object.values(BREAKS).flat(), SHOWS]) expect(GROWN_FS, String(n)).toContain(String(n));
    expect(LIES_FS).toContain(String(TREE_ROOM));
    // (Its rocks' and fallen trunks' sizes by the same formulas, run here as the card has them: its logs had stayed the old size, e25aba7.)
    const sizes = /float sizeIn\(int kind, float r, float grows\) \{([\s\S]*?)\n\}/.exec(GROWN_FS)![1]!.split('\n').filter((l) => l.includes('return'));
    for (const [k, kind] of (['rock', 'log'] as const).entries()) {
      const card = new Function('r', 'grows', 'return ' + sizes[k]!.replace(/^.*?return /, '').replace(/;\s*$/, '').replace(/pow\(/g, 'Math.pow(')) as (r: number, grows: number) => number;
      for (const r of [0.05, 0.3, 0.5, 0.77, 0.99]) expect(card(r, 1), `${kind} ${r}`).toBeCloseTo(sizeIn(kind, r, 1), 9);
    }
    const [far, near] = [speckVs('#version 300 es'), thingVs('#version 300 es', false)];
    for (const kind of KINDS) {
      const ball = `vec4(${[...ballOf(kind).centre, ballOf(kind).radius].map((v) => (Number.isInteger(v) ? v.toFixed(1) : String(+v.toFixed(6)))).join(', ')})`;
      expect(far, kind).toContain(ball);
      expect(near, kind).toContain(ball);
    }
    expect(COVERS.length).toBeLessThan(32);
    // (Its covers in five bits; its kinds in six, past 32 with the ground's own shapes: things.ts KINDS has them all.)
    expect(KINDS.length).toBeLessThanOrEqual(2 ** KIND_BITS);
    expect(FINE).toBe(4);
  });
});
