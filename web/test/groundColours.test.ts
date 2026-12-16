// One colour from the boots to space (docs/DETAIL_PLAN.md phase 3): what grows colours its ground once it is drawn no more (grassSeen.ts, canopy.ts, forest.ts), and the ground seen from
// space is the near land's own, averaged (globeGlsl.ts GROUND_FAR_GLSL). Its colours read off the game's pictures, place by place: the plan's table; here what they rest on.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { CANOPY_GLSL } from '../src/tuner/camera/canopy.ts';
import { COVERS, CROWNS_GLSL, crownsOver, EVERGREEN_BY, FIRE, GRASSY, MEADOW_MEAN, STONE_MEAN, THIN, TUNDRA_SOIL, WOOD_HIDES, WOODED, woodGaps, type Cover } from '../src/tuner/camera/cover.ts';
import { CROWNS_SHOWN_GLSL } from '../src/tuner/camera/forest.ts';
import { GROUND_FAR_GLSL } from '../src/tuner/camera/globeGlsl.ts';
import { GRASS_NAMES, MELTS, STRAW_TONE } from '../src/tuner/camera/grassCards.ts';
import { ALPINE, grassed, GRASS_SEEN, grassOf, grassSeenGlsl, SECOND, seenAt, SLANTS, STRAW } from '../src/tuner/camera/grassSeen.ts';
import { lookAt, type Look } from '../src/tuner/camera/look.ts';
import type { V3 } from '../src/tuner/camera/globeMap.ts';
import { PAINTS } from '../src/tuner/camera/nearWaterPaint.ts';
import { TUFT_VS } from '../src/tuner/camera/turf.ts';

const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const [trial, cards] = [source('glTrial.ts'), source('grassCards.ts')];

const only = (cover: Cover) => COVERS.map((c) => (c === cover ? 1 : 0));
const meadow = [0.4, 0.5, 0.24] as const;
const light = (c: readonly number[]) => 0.2126 * c[0]! ** 2 + 0.7152 * c[1]! ** 2 + 0.0722 * c[2]! ** 2;
/** A noise of the look's mean of what is made of it, over the land. */
const over = (of: (p: V3) => number, n = 60_000) => {
  let sum = 0;
  for (let i = 0; i < n; i++) sum += of([(i * 7919.13) % 91234, (i * 104.729) % 3000, (i * 1299.71) % 87321]);
  return sum / n;
};
const smooth = (a: number, b: number, v: number) => ((t) => t * t * (3 - 2 * t))(Math.min(1, Math.max(0, (v - a) / (b - a))));

describe('grass colours its ground past its last tufts', () => {
  it("each grass as it was measured at each slant, between them what lies between, never past them", () => {
    for (const g of GRASS_NAMES) {
      SLANTS.forEach((up, k) => seenAt(g, up).forEach((v, n) => expect(v, `${g} ${up}`).toBeCloseTo(GRASS_SEEN[g][k as 0 | 1 | 2][n as 0 | 1], 6)));
      expect(seenAt(g, 0)).toEqual(seenAt(g, SLANTS[0]));
      // (Nothing brighter or darker by far than its ground: its shares near one together, its straw paler.)
      for (const [own, straw] of GRASS_SEEN[g]) expect(own + straw, g).toBeGreaterThan(0.95), expect(own + straw, g).toBeLessThan(1.1);
    }
    expect(STRAW_TONE).toBe(STRAW);
  });
  it('a meadow paler than its ground, the straw-er its grass the paler; bare ground as it is', () => {
    const of = (c: Cover, summer = 18) => grassed(meadow, only(c), GRASSY, 1, summer);
    expect(light(of('meadows'))).toBeGreaterThan(1.1 * light(meadow));
    expect(light(of('savanna'))).toBeGreaterThan(light(of('meadows')));
    expect(light(of('meadows', 5))).toBeLessThan(light(of('meadows')));
    for (const c of COVERS) if (!GRASSY[c]) expect(of(c), c).toEqual([...meadow]);
    // (In its woods' glades the open woodland's, under its trees its floor's: the ground's own.)
    expect(light(grassed(meadow, only('woods'), GRASSY, 1, 18, 0))).toBeGreaterThan(light(meadow));
    expect(grassed(meadow, only('woods'), GRASSY, 1, 18, 1).map((v) => +v.toFixed(6))).toEqual([...meadow]);
  });
  it('the grass its tufts are, cover by cover: one table', () => {
    COVERS.forEach((c, i) => {
      if (!GRASSY[c]) return;
      const k = GRASS_NAMES.indexOf(grassOf(c));
      const line = TUFT_VS.split('\n').find((l) => l.includes(`if (cover == ${i}) return`));
      expect(line ? Number(/(\d+);$/.exec(line)![1]) : GRASS_NAMES.indexOf('meadow'), c).toBe(k);
      if (SECOND[c]) expect(line, c).toContain(`? ${GRASS_NAMES.indexOf(SECOND[c].grass)} :`);
      const glsl = grassSeenGlsl(GRASSY);
      if (GRASS_SEEN[grassOf(c)][0][0] !== 1) expect(glsl, c).toContain(`cw${i}_`);
    });
    expect(TUFT_VS).toContain(`smoothstep(${ALPINE[1].toFixed(1)}, ${ALPINE[0].toFixed(1)}, summer)`);
  });
  it('taken on by the ground as the cards melt into it, over the same distances', () => {
    expect(MELTS[0]).toBeLessThan(MELTS[1]);
    for (const text of [trial, cards]) expect(text).toContain('${MELTS[0]}');
    expect(cards).toContain('v_seen = seenBy_(type_, above);');
    expect(trial).toContain('meadow_ = mix(meadow_, grassed(meadow_, crownUp_');
  });
});

describe('woods colour their ground as their trees go', () => {
  it('what is drawn is not painted too: the trees and what is painted under them add up to the wood, however thick, from whatever slant', () => {
    for (const full of [0, 0.2, 0.4, 0.7, 1])
      for (const up of [0.1, 0.3, 0.6, 1]) {
        const [drawn, all] = [woodGaps(full, up, WOOD_HIDES.drawn), woodGaps(full, up, WOOD_HIDES.all)];
        const painted = 1 - all / drawn;
        expect(painted, `${full} ${up}`).toBeGreaterThanOrEqual(0);
        expect(drawn * (1 - painted)).toBeCloseTo(all, 9);
      }
    // (A thin wood's ground stays its own between its trees, a closed one's is its roof; seen along, any wood closes.)
    expect(1 - woodGaps(0.3, 1, WOOD_HIDES.all) / woodGaps(0.3, 1, WOOD_HIDES.drawn)).toBeLessThan(0.15);
    expect(1 - woodGaps(1, 1, WOOD_HIDES.all) / woodGaps(1, 1, WOOD_HIDES.drawn)).toBeGreaterThan(0.8);
    expect(woodGaps(0.3, 0.1, WOOD_HIDES.all)).toBeLessThan(0.1);
    for (const v of [WOOD_HIDES.drawn, WOOD_HIDES.all]) expect(CROWNS_SHOWN_GLSL).toContain(v.toFixed(2));
  });
  it("by its trees' own rule: none where a savanna burnt, half on an evergreen forest's dry side, smaller towards their limit", () => {
    for (const n of [EVERGREEN_BY.sparse, ...EVERGREEN_BY.dry, FIRE.open, FIRE.shut, THIN.fewest, THIN.smallest, +(WOODED.savanna * (1 - FIRE.fewest)).toFixed(4)]) expect(CROWNS_GLSL, String(n)).toContain(String(n));
    expect(CROWNS_GLSL).toContain('wide * wide');
  });
  it("two colours too small to tell apart are their light's mean, not their numbers'", () => {
    expect(CANOPY_GLSL).toContain('vec3 among(vec3 a, vec3 b, float k) { return sqrt(mix(a * a, b * b, k)); }');
    const [dark, pale] = [0.2, 0.6];
    expect(Math.sqrt((dark ** 2 + pale ** 2) / 2)).toBeGreaterThan((dark + pale) / 2 + 0.04);
  });
});

describe('space paints with the near land', () => {
  it('by its functions, none of its own colours left', () => {
    for (const f of ['grassed(', 'among(', 'crownsShown(', 'floorShare(', 'crownsLess(', 'crownsGrown(', 'fireFar(']) {
      expect(GROUND_FAR_GLSL, f).toContain(f);
      if (f !== 'fireFar(') expect(trial + CANOPY_GLSL, f).toContain(f);
    }
    // (Its crowns' colour and light the near land's for the same pixel: copied, the land's programs took 80 % longer to compile.)
    expect(GROUND_FAR_GLSL).toContain('crownedBy_ > 0.0 ? crown_ : leaf');
    for (const f of ['crownsHere(', 'crownLight(']) expect(GROUND_FAR_GLSL, f).not.toContain(f);
    expect(trial).toContain('crownLit_ = crownLight(-look_, from_,');
    expect(GROUND_FAR_GLSL).not.toContain('leaf * 1.25');
    expect(GROUND_FAR_GLSL).toContain(`vec3(${PAINTS.gravel.join(', ')})`);
    expect(GROUND_FAR_GLSL).toContain(`vec3(${PAINTS.salt.join(', ')})`);
    // (Its climate by how high its land stands, not by its coasts' noise: that drew a net of snow from 1,000 km up.)
    expect(GROUND_FAR_GLSL).toContain('(landHigh_ - m.x - u_land.x)');
  });
  it("its meadows, its rock and a tundra's bare patches the near land's on the whole", () => {
    const dry = over((p) => smooth(0.3, 0.7, lookAt(p, 'tint' as Look)));
    [0.8, 0.9, 0.78].forEach((low, k) => {
      const [a, b] = [[0.78, 0.93, 0.8][k]!, [1.08, 1.04, 0.95][k]!];
      expect(MEADOW_MEAN[k]).toBeCloseTo(0.5 * low + 0.5 * (a + (b - a) * dry), 2);
    });
    expect(trial).toContain('meadow_ = mix(GRASS_ * vec3(0.8, 0.9, 0.78), grassAt(');
    expect(STONE_MEAN).toBeCloseTo(0.9 + 0.16 * over((p) => smooth(-0.03, 0.03, lookAt(p, 'stone' as Look) - 0.5)), 2);
    expect(TUNDRA_SOIL).toBeCloseTo(0.35 * over((p) => smooth(-0.03, 0.03, 0.6 * lookAt(p, 'tops' as Look) + 0.4 * lookAt(p, 'tops2' as Look) - 0.62)), 2);
  });
  it('each pattern lost into its mean as it falls under a pixel, not left as specks', () => {
    for (const [name, size] of [['tint', '47.0'], ['stone', '190.0']]) expect(trial).toMatch(new RegExp(`look\\('${name}'.*fades\\(px, ${size}\\)`));
    expect(trial).toContain('fades(px, 11.0)');
  });
});
