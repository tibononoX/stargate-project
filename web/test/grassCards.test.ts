// Play in 3D's far grass (src/tuner/camera/grassCards.ts): pictures of tufts on cards, painted by the near blades' rules (turf.ts), as much of them on each
// m² at any distance, coming and going without a gap, their cells made once and kept; and what a place's covers tell its tufts (land.ts).
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { planet } from '../src/tuner/camera/globe.ts';
import { COVERS, GRASSY, N_COVERS, ofCoverGlsl, WOODED, worldKit } from '../src/tuner/camera/cover.ts';
import { CARD_TONE, CARDS, CARDS_FROM, cardPictures, cardsOf, COMES, DRY, dryMean, FarGrass, GOES, GRASS_NAMES, GRASSES, ringOf, TONE_MOST, TUFT, TUFT_FEEDBACK, TUFT_SIZES } from '../src/tuner/camera/grassCards.ts';
import { COVER_ROOM, coversAt, groundAt, groundSquare, packCovers, planetLand, type Covered } from '../src/tuner/camera/land.ts';
import { BLADES, PATCH, REACH, share, THIN_FROM, TUFT_VS, TUFTS, Turf } from '../src/tuner/camera/turf.ts';

// (Its line ends as they are written, though a checkout on Windows ends them in two characters.)
const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe("the far grass's pictures", () => {
  const { each, kinds, wide, high } = CARDS;
  const all = cardPictures();
  /** A picture's texel: its brightness, how far up its blade, both times its cover, and its cover, 0 to 1. */
  const texel = (layer: number, x: number, y: number) => {
    const at = ((layer * high + y) * wide + x) * 4;
    return { tone: (all[at]! / 255) * TONE_MOST, up: all[at + 1]! / 255, cover: all[at + 3]! / 255 };
  };
  const over = (layer: number, rows: readonly number[], of: (t: ReturnType<typeof texel>) => number) => rows.reduce((sum, y) => sum + Array.from({ length: wide }, (_, x) => of(texel(layer, x, y))).reduce((a, b) => a + b, 0), 0) / (rows.length * wide);
  const rows = Array.from({ length: high }, (_, y) => y);

  it('are the same each time, so many of each kind', () => {
    const per = each * kinds.length;
    // (Each grass type its own: terrain rule 9.)
    expect(all.length).toBe(GRASS_NAMES.length * each * kinds.length * wide * high * 4);
    expect(cardPictures()).toEqual(all);
    // (Painted a grass type at a time, the same.)
    expect(cardPictures(per, 2 * per)).toEqual(all.subarray(per * wide * high * 4, 2 * per * wide * high * 4));
    // (Painting them all again takes half a second, more with other tests alongside.)
  }, 30000);
  it('are each as bright on the whole as their ground seen among the others', () => {
    for (let layer = 0; layer < each * kinds.length; layer++) {
      const bright = over(layer, rows, (t) => t.tone) / over(layer, rows, (t) => t.cover);
      expect(bright, `picture ${layer}`).toBeGreaterThan(CARD_TONE - 0.02);
      expect(bright, `picture ${layer}`).toBeLessThan(CARD_TONE + 0.02);
    }
  });
  it("are each grass type's own, its straw and its seed heads blade by blade, as much on the whole as its cards melt into far off (terrain rule 9)", () => {
    const per = each * kinds.length;
    const dryOf = (g: number) => {
      let [dry, cover, heads] = [0, 0, 0];
      for (let layer = g * per; layer < (g + 1) * per; layer++)
        for (let k = layer * wide * high * 4; k < (layer + 1) * wide * high * 4; k += 4) {
          [dry, cover] = [dry + all[k + 2]!, cover + all[k + 3]!];
          if (all[k + 3]! > 128 && all[k + 2]! / all[k + 3]! > DRY.head - 0.05) heads++;
        }
      return { dry: dry / cover, heads };
    };
    const means = GRASS_NAMES.map((_, g) => dryMean(all.subarray(g * per * wide * high * 4, (g + 1) * per * wide * high * 4)));
    GRASS_NAMES.forEach((name, g) => {
      const { dry, heads } = dryOf(g);
      expect(means[g], name).toBeCloseTo(dry, 5);
      const { dead, heads: stems } = GRASSES[name];
      // (Straw by its dead blades and its seed stems; none where it has neither.)
      if (!dead && !stems) expect(dry, name).toBe(0);
      else expect(dry, name).toBeGreaterThan(0.5 * DRY.dead * dead);
      expect(heads > 0, name).toBe(stems > 0);
    });
    // (The drier grasses the straw-er: a steppe's more than a meadow's, a tundra's more than an alpine turf's.)
    expect(means[GRASS_NAMES.indexOf('steppe')]!).toBeGreaterThan(means[GRASS_NAMES.indexOf('meadow')]!);
    expect(means[GRASS_NAMES.indexOf('tundra')]!).toBeGreaterThan(means[GRASS_NAMES.indexOf('alpine')]!);
  });
  it('are grass: thick near their foot, a few tips at their top, none cut off there', () => {
    for (let layer = 0; layer < each * kinds.length; layer++) {
      expect(over(layer, rows.filter((y) => y >= 0.1 * high && y < 0.3 * high), (t) => t.cover), `picture ${layer}'s foot`).toBeGreaterThan(0.3);
      expect(over(layer, [high - 1], (t) => t.cover), `picture ${layer}'s top`).toBeLessThan(0.02);
    }
  });
  it("have the near blades' own heights, widths and lean (turf.ts bladeVs), so that nothing shows where they take over", () => {
    const [blades, cards] = [source('turf.ts'), source('grassCards.ts')];
    for (const [near, far] of [
      ['float tall = a_form.x * (0.65 + 0.7 *', 'const high = (0.65 + 0.7 * random()) * (stem ? 1.4 : 1);'],
      ['float wide = (0.011 + 0.007 *', '(0.011 + 0.007 * random()) * 1.15 * wider'],
      ['[[-1.15, 0], [1.15, 0], [0, 1]]', '* 1.15 * wider'],
      ['to * (0.25 + 0.5 *', 'const bends = (0.25 + 0.5 * random()) * g.lean;'],
      ['(0.94 + 0.12 *', '(0.94 + 0.12 * random())'],
    ] as const) {
      expect(blades).toContain(near);
      expect(cards).toContain(far);
    }
  });
});

describe('each grassy cover its own grass (docs/flora/02, the flora\'s grass place by place)', () => {
  it('stands to the thigh at most, its seed stems with it; a meadow as it was; every grassy cover its own; its blades and its cards told which', () => {
    // (Its tallest blade: its height at its tallest place, the most a blade stands over it, a seed stem's more: turf.ts TUFT_VS, bladeVs; LOOK_RULES.)
    for (const [name, g] of Object.entries(GRASSES)) expect(g.tall * (0.34 / GRASSES.meadow.tall) * 1.35 * (g.heads > 0 ? 1.4 : 1), name).toBeLessThanOrEqual(0.85);
    expect(GRASSES.meadow).toMatchObject({ tall: 0.32, thick: 1, clumps: 0, wide: 1, lean: 1, dead: 0 });
    for (const cover of COVERS.filter((c) => GRASSY[c] > 0)) expect(TUFT_VS, cover).toContain(`if (cover == ${COVERS.indexOf(cover)})`);
    expect(TUFT_VS).toContain('t_lie = vec4(n.xz, fade, float(type_));');
    for (const file of ['turf.ts', 'grassCards.ts']) expect(source(file), file).toContain('int type_ = int(a_lie.w + 0.5);');
  });
});

describe('as much grass at any distance (the owner, 2026-12-12: it thinned out on the hills)', () => {
  it('stands on each m²: the near blades wider as they thin out, the cards of each ring as many blades as wide', () => {
    /** A near blade's width at its foot, turned to the eye, m (turf.ts). */
    const width = 2 * 1.15 * (0.011 + 0.007 / 2);
    const near = ((TUFTS * BLADES) / PATCH ** 2) * width;
    for (const off of [5, THIN_FROM, 25, REACH]) expect(share(off) * (1 / share(off)) * near).toBeCloseTo(near, 6);
    expect(share(REACH)).toBeCloseTo(THIN_FROM / REACH, 6);
    for (const [r, { rows, tufts, wider }] of CARDS.kinds.entries()) {
      const there = (cardsOf(r) / ringOf(r).cell ** 2) * rows * tufts * CARDS.blades * width * wider;
      expect(there / near, `ring ${r}`).toBeGreaterThan(0.9);
      expect(there / near, `ring ${r}`).toBeLessThan(1.1);
      // (Each picture as wide as its ring's cards are.)
      expect(CARDS.kinds[r]!.across).toBe(ringOf(r).across);
    }
  });
  it('comes before the other goes, each at its own distance: never less of it where one kind gives way to the next', () => {
    // (grassCards.ts COMES_GLSL.)
    const comes = (off: number, a: number, b: number, chance: number) => {
      const t = Math.min(1, Math.max(0, (off - (a + (b - a) * 0.5 * chance)) / (0.5 * (b - a))));
      return t * t * (3 - 2 * t);
    };
    const mean = (of: (chance: number) => number) => Array.from({ length: 200 }, (_, k) => of((k + 0.5) / 200)).reduce((a, b) => a + b, 0) / 200;
    for (let off = 0.4 * CARDS_FROM; off <= CARDS_FROM; off += 0.5) {
      const old = mean((c) => 1 - comes(off, GOES * CARDS_FROM, CARDS_FROM, c));
      const next = mean((c) => comes(off, COMES[0] * CARDS_FROM, COMES[1] * CARDS_FROM, c));
      expect(old + next, `${off} m`).toBeGreaterThan(0.97);
    }
    // (Faded, never grown or shrunk: how far off they are is in how much of a pixel they cover alone.)
    expect(TUFT_VS).toContain('t_form = vec4((0.09 + 0.25 * turf.z) * G_TALL[type_] / 0.32 * shown, turn, chance, gust);');
    expect(TUFT_VS.slice(TUFT_VS.indexOf('if (u_far < 0.5) {'))).not.toMatch(/shown \*= [^;]*\boff\b/);
  });
});

describe("the far grass's cells", () => {
  /** A graphics card that does nothing, counting what it is sent. */
  const card = () => {
    const sent = { cells: 0, cards: 0, worked: 0 };
    const gl = new Proxy({} as Record<string, unknown>, {
      get: (_, k) => {
        if (typeof k !== 'string') return undefined;
        if (/^[A-Z][A-Z0-9_]*$/.test(k)) return 1;
        if (k === 'getParameter') return () => 4;
        if (k === 'getExtension') return () => null;
        if (k === 'drawArrays') return (_m: number, _first: number, count: number) => (sent.worked += count);
        if (k === 'bufferSubData') return (_t: number, _at: number, data: Float32Array) => (sent.cells++, (sent.cards += data.length / 8));
        return () => ({});
      },
    });
    return { gl: gl as unknown as WebGL2RenderingContext, sent };
  };
  type Cell = { i: number; j: number; cards: Float32Array; round: number[] } | null;
  const held = (far: FarGrass) => (far as unknown as { rings: { cells: Cell[] }[] }).rings.map((r) => r.cells.filter((c) => c !== null));
  const settle = (far: FarGrass, sent: { cells: number }, eye: { x: number; z: number }, unrolled: [number, number] = [0, 0]) => {
    // (Till a good many beats made none: on a busy machine one's time may be up before its first.)
    for (let k = 0, none = 0; k < 8000 && none < 40; k++) {
      const was = sent.cells;
      far.prepare(eye, [], 1000, true, unrolled);
      none = sent.cells === was ? none + 1 : 0;
    }
  };

  it('cover every ring, are made once and kept: a step makes only those that come', { timeout: 60_000 }, () => {
    planetLand(null, -1000, { summer: 18, rain: 1, lapse: 0.0065, edge: 0.5, half: 8, term: 0.1, driest: 0.2 });
    const { gl, sent } = card();
    const far = new FarGrass(gl);
    settle(far, sent, { x: 3, z: -2 });
    const first = sent.cells;
    const rings = held(far);
    expect(rings.length).toBe(5);
    for (const [r, cells] of rings.entries()) {
      const { outer, cell } = ringOf(r);
      // (Every place between where its cards begin and end, or as far as any is drawn, has its cell.)
      for (let k = 0; k < 400; k++) {
        const off = ringOf(r).inner * COMES[0] + (k / 400) * (Math.min(outer, 1000) - ringOf(r).inner * COMES[0]) * 0.999;
        const [x, z] = [3 + off * Math.cos(k * 2.4), -2 + off * Math.sin(k * 2.4)];
        expect(cells.some((c) => c!.i === Math.floor(x / cell) && c!.j === Math.floor(z / cell)), `ring ${r}, ${off.toFixed(0)} m`).toBe(true);
      }
      for (const c of cells) expect(c!.cards.length).toBe(cardsOf(r) * 8);
    }
    far.prepare({ x: 3, z: -2 }, [], 1000, true, [0, 0]);
    expect(sent.cells).toBe(first);
    // (Eight metres on: a row of the first ring's, fewer of the others'.)
    settle(far, sent, { x: 11, z: -2 });
    expect(sent.cells - first).toBeGreaterThan(5);
    expect(sent.cells - first).toBeLessThan(80);
  });
  it('come with near patches of ground made a few milliseconds a beat, all there once one stops; on a world where no plant grows, none of either', { timeout: 60_000 }, () => {
    const { gl } = card();
    const turf = new Turf(gl);
    const patches = () => (turf as unknown as { patches: Map<string, unknown> }).patches.size;
    const there = (beats: number) => {
      for (let k = 0; k < beats; k++) turf.prepare({ x: 500, y: 1, z: 0 }, [], REACH);
      return patches();
    };
    worldKit.noPlants = 1;
    expect(there(3)).toBe(0);
    worldKit.noPlants = 0;
    const all = there(400);
    expect(all).toBeGreaterThan(150);
    expect(there(5)).toBe(all);
    expect(source('turf.ts')).toContain('if (performance.now() > until) break;');
  });
  it('have their numbers worked out once, and again once the season has turned a little', { timeout: 60_000 }, () => {
    const { gl, sent } = card();
    const far = new FarGrass(gl);
    settle(far, sent, { x: 0, z: 0 });
    const worked = (from: number[]) => {
      const was = sent.worked;
      far.work(new Float32Array(from));
      return sent.worked - was;
    };
    const all = held(far).reduce((n, cells) => n + cells.reduce((m, c) => m + c!.cards.length / 8, 0), 0);
    expect(worked([0.5, 0.25])).toBe(all);
    expect(worked([0.5, 0.25])).toBe(0);
    expect(worked([0.502, 0.25])).toBe(0);
    expect(worked([0.51, 0.25])).toBe(all);
  });
  it('go with the chart as it moves, their grass where it was', { timeout: 60_000 }, () => {
    const { gl, sent } = card();
    const far = new FarGrass(gl);
    settle(far, sent, { x: 0, z: 0 });
    const before = held(far)[0]!.map((c) => [c!.i, c!.j, c!.cards[0]!, c!.round[2]!]);
    const made = sent.cells;
    far.moved(-500, 200, false);
    // (The same places by how far the chart has gone in all: none made again.)
    far.prepare({ x: -500, z: 200 }, [], 1000, true, [500, -200]);
    const after = held(far)[0]!.map((c) => [c!.i, c!.j, c!.cards[0]!, c!.round[2]!]);
    expect(after.length).toBe(before.length);
    for (const [k, [i, j, x, z]] of before.entries()) {
      expect(after[k]!.slice(0, 2)).toEqual([i, j]);
      expect(after[k]![2]).toBeCloseTo(x! - 500, 3);
      expect(after[k]![3]).toBeCloseTo(z! + 200, 3);
    }
    expect(sent.cells - made).toBe(made);
  });
  it('stand on the land to some centimetres, what is known of it already left alone', { timeout: 60_000 }, () => {
    planet();
    for (const [x0, z0] of [[40, -30], [-180, 95], [2600, 800]] as const) {
      const high = new Float32Array(25).fill(NaN);
      high[7] = -12345;
      groundSquare(x0, z0, 2, 5, high);
      expect(high[7]).toBe(-12345);
      for (const k of [0, 4, 12, 18, 24]) expect(Math.abs(high[k]! - groundAt(x0 + 2 * (k % 5), z0 + 2 * Math.floor(k / 5)))).toBeLessThan(0.15);
    }
  });
});

describe("what a tuft is told of its place's covers (land.ts packCovers)", () => {
  /** As TUFT_VS reads a square's two numbers, at a place in it (its own chance aside). */
  const read = ([a, b]: readonly [number, number], s: number, t: number) => {
    expect([Math.fround(a), Math.fround(b)]).toEqual([a, b]);
    const [x, y] = [a | 0, b | 0];
    const of = [(x >> 14) & 31, (x >> 19) & 31, (y >> 8) & 31, (y >> 13) & 31].map((v) => v / 31);
    const first = (of[0]! * (1 - s) + of[1]! * s) * (1 - t) + (of[2]! * (1 - s) + of[3]! * s) * t;
    return { cover: first > 0.5 ? x & 31 : (x >> 5) & 31, north: ((x >> 10) & 15) / 15, thin: (y & 255) / 255 };
  };
  const covered = (shares: Record<number, number>, north = 1, thin = 1): Covered => {
    const all = Float32Array.from({ length: N_COVERS }, (_, i) => shares[i] ?? 0);
    return { shares: all, only: all.findIndex((s) => s > 0.999), north, thin };
  };
  it('holds in two 32-bit numbers, with room for more covers than there are, read back as the card reads them', () => {
    expect(N_COVERS).toBeLessThanOrEqual(COVER_ROOM);
    expect(COVER_ROOM).toBe(32);
    for (const k of [0, 5, N_COVERS - 1]) {
      const one = covered({ [k]: 1 }, 0.33, 0.6);
      for (const [s, t] of [[0, 0], [1, 1], [0.5, 0.2]] as const) {
        const r = read(packCovers([one, one, one, one]), s, t);
        expect(r.cover).toBe(k);
        expect(r.north).toBeCloseTo(0.33, 1);
        expect(r.thin).toBeCloseTo(0.6, 2);
      }
    }
    // (The most any cover to come may ask: every bit set, still whole.)
    expect(Math.fround(2 ** 24 - 1)).toBe(2 ** 24 - 1);
    const vs = TUFT_VS.replace(/\s+/g, ' ');
    expect(vs).toContain('vec4 of_ = vec4((c_.x >> 14) & 31, (c_.x >> 19) & 31, (c_.y >> 8) & 31, (c_.y >> 13) & 31) / 31.0;');
    expect(vs).toContain('? c_.x & 31 : (c_.x >> 5) & 31;');
    expect(vs).toContain('float((c_.x >> 10) & 15) / 15.0');
    expect(vs).toContain('float(c_.y & 255) / 255.0');
  });
  it('lets a border run through a square, each tuft on its own side of it, a far card the one cover there', () => {
    // (A border across x, a quarter of the way: the steppe's share falling by 0.4 a square either side of a half.)
    const at = (x: number) => { const s = Math.min(1, Math.max(0, 0.5 - 0.4 * (x - 0.25))); return covered({ 6: s, 9: 1 - s }); };
    const square = [at(0), at(1), at(0), at(1)] as const;
    for (const [s, cover] of [[0.02, 6], [0.15, 6], [0.4, 9], [0.95, 9]] as const)
      for (const t of [0, 0.5, 1]) {
        expect(read(packCovers(square), s, t).cover, String(s)).toBe(cover);
        expect(read(packCovers(square, [s, t]), 0.5, 0.5).cover, 'a card ' + s).toBe(cover);
      }
  });
  it("finds borders where the land's own are: within a fraction of a metre, whatever the square", () => {
    // (A climate on the steppe's and the desert's border, said at each place: once the planet is made, its own is read there, the gate's.)
    const climate = { summer: 24, rain: 0.2, lapse: 0.0065, edge: 0.4, half: 8, term: 0.1, driest: 0.2 };
    planetLand(null, -1000, climate);
    const crisp = (x: number, z: number) => coversAt(x, z, 0, 0, [0, 0], climate).only;
    let [seen, off] = [0, 0];
    // (Over some 16 km each way, wherever the gate stands: a border or so in a hundred squares.)
    for (let k = 0; k < 8000 && seen < 40; k++) {
      const [x, z] = [(k % 63) * 251, Math.floor(k / 63) * 263];
      const four = ([[0, 0], [4, 0], [0, 4], [4, 4]] as const).map(([a, b]) => coversAt(x + a, z + b, 0, 4, [0, 0], climate)) as [Covered, Covered, Covered, Covered];
      if (four.every((c) => c.only === four[0].only && c.only >= 0)) continue;
      seen++;
      for (let i = 0; i < 25; i++) {
        const [s, t] = [((i % 5) + 0.5) / 5, (Math.floor(i / 5) + 0.5) / 5];
        // (Where the crisp one is the same half a metre all round, a tuft must have it.)
        const own = crisp(x + 4 * s, z + 4 * t);
        if ([[0.5, 0], [-0.5, 0], [0, 0.5], [0, -0.5]].some(([a, b]) => crisp(x + 4 * s + a!, z + 4 * t + b!) !== own)) continue;
        if (read(packCovers(four), s, t).cover !== own) off++;
      }
    }
    expect(seen).toBeGreaterThan(20);
    expect(off / (seen * 25)).toBeLessThan(0.03);
  });
  it('grows no grass on ice, bare rock or sand, and tells a wood from a meadow', () => {
    const at = (summer: number, rain: number) => {
      const climate = { summer, rain, lapse: 0.0065, edge: 0.4, half: 8, term: 0.1, driest: 0.2 };
      planetLand(null, -1000, climate);
      const c = COVERS[coversAt(10, 10, 0, 0, [0, 0], climate).only]!;
      return { top: c, wooded: WOODED[c], grass: GRASSY[c] };
    };
    expect(at(-15, 1).grass).toBe(0);
    // (Where it hardly rains at all, a desert's sand sea: cover.ts ERG.)
    expect(at(30, 0.02)).toEqual({ top: 'sand sea', wooded: 0, grass: 0 });
    expect(at(30, 0.12)).toEqual({ top: 'desert', wooded: 0, grass: 0 });
    // (A woods' climate: a wetter, cooler one is temperate rainforest now, phase 7.)
    const wet = at(18, 1.2);
    expect(wet.wooded).toBeGreaterThan(0.8);
    expect(wet.grass).toBe(1);
    expect(at(20, 0.35)).toMatchObject({ wooded: 0, grass: 1 });
    expect(GRASSY['bare rock']).toBe(0);
    expect(TUFT_VS).toContain(ofCoverGlsl('grassyOf', GRASSY));
    expect(ofCoverGlsl('woodedOf', WOODED)).toContain(`i == ${COVERS.indexOf('savanna')} ? 0.25 :`);
  });
});

describe("a tuft's numbers", () => {
  it('are given back by the card as they are read: in that order, that many floats each', () => {
    const outs = [...TUFT_VS.matchAll(/^out vec(\d) (t_\w+);/gm)].map((m) => [m[2], Number(m[1])]);
    expect(outs).toEqual(TUFT_FEEDBACK.map((name, k) => [name, TUFT_SIZES[k]]));
    expect(TUFT_SIZES.reduce((a, b) => a + b, 0)).toBe(TUFT);
    // (At most 64 floats a point, WebGL2's least for what is given back interleaved.)
    expect(TUFT).toBeLessThanOrEqual(64);
  });
});
