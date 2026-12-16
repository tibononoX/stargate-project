// Where everything that lies and grows among the trees is, what it is and how big (docs/land-up-close-plan/13-rocks-bushes-and-flowers.md; part 10's phase 5, its
// R3: one place a thing, whoever looks and from however far). Two lattices of the planet's own: what is big, a rock, a bush, a log or a stump, one at most in each
// of the trees' cells (treePlaces.ts); what is small, ferns, stones, tufts, flowers and mushrooms, one at most in each cell a quarter as wide (FINE). Before, each
// was drawn at random in pieces of 40 m, and only within 270 m, the small ones within 50.
//
// A cell's own numbers say where in it a thing may be, which and how big; its place says whether it is there: its ground's patterns (stony fields, drifts of
// flowers, its woods: look.ts), its climate and its cover. A rock, a bush or a log keeps clear of every place a tree may grow at, and of its like that come before
// it. Each stands on the finest land drawn there, the one walked on. Nothing of it goes by the chart or by who looks.
//
// The graphics card works them out a block at a time, as it does the trees (treePlacesGlsl.ts GROWN_FS, LIES_FS; kept by glThings.ts); here the processor's way,
// the same: for the tests, and to measure the two against each other (glThings.ts compareThings). A CHANGE TO ONE IS A CHANGE TO THE OTHER. Pure.
import { fieldOf } from './biomeKit.ts';
import { BARE_UNDER } from './biomes.ts';
import { COVERS, GRASSY, gumsBy, WOODED, worldKit, type Cover } from './cover.ts';
import type { V3 } from './globeMap.ts';
import { bedAt, bigSlope, climates, craters, fireOf, points, seaAt, summerAt, TREE, watersHere, woodBy, woodedAt } from './land.ts';
import { BARRED, CLEAR, barredBy, rimmed } from './nearWater.ts';
import { FLOATS, isWet, NO_WATER_BY, poolOf, TIDE, wetKind } from './wetGround.ts';
import { craterBlocksAt, OWN_AT, pointOf } from './relief.ts';
import { lookAt, lookPoint } from './look.ts';
import { SALTS } from './salts.ts';
import { BROKEN, WORN } from '../rocks/make.ts';
import { ballOf, isPlant, isRock, KINDS, type Kind } from './things.ts';
import { BLOCK, CELLS, climbOf, clumpOf, drawOf, gatheredBy, grownIn, metricOf, moundIn, moundNear, MOUNDS, PATCHES, placeIn, RAW, ROUND, SAVANNA_BY, TILE, TILES, wayOfCell, type Trees } from './treePlaces.ts';
import { has } from './forms.ts';
import { worldForms } from './worldBlock.ts';

/** The two lattices: what is big stands in the trees' own cells, what is small in cells so many times narrower. */
export type Which = 'big' | 'small';
export const FINE = 4;
export const fineOf = (which: Which) => (which === 'small' ? FINE : 1);
export const BIG = ['bush', ...WORN, ...BROKEN, 'log', 'stump', 'thorn', 'mound', 'greyShrub', 'paddle', 'heart', 'drift', 'tipMound', 'bracken', 'gorse'] as const satisfies readonly Kind[];
/** What a kind is told by: its place in KINDS. */
const N = Object.fromEntries(KINDS.map((k, i) => [k, i])) as Record<Kind, number>;

/**
 * How many there may be to a square metre, where its ground is all of what it lies on (its pattern's, its climate's and its cover's shares of it after): as many on
 * the whole as there were of each on each ground (a hectare of meadow: some 95 bushes, 27 rocks, 290 stones, 400 tufts, 560 flowers).
 */
export const OFTEN = {
  // (A wood's fallen trunks and logs, some 45 a hectare under full trees, and big (SIZED, sizeIn; the owner, 2026-12-13: "keep bigger stuff in forests like fallen
  // trunks, logs"): 34 before, the cells' room for no more beside the bushes.)
  rock: 0.00875, log: 0.0045, bush: 0.03, stone: 0.075, fern: 0.094, tuft: 0.1,
  // (An old wood's windthrow mounds, where its trees fell over the centuries, under full trees: docs/biomes-plan/10, S242.)
  tipMound: 0.006,
  // (The flora's flowers and mushrooms come in clumps of a few: fewer clumps, as many flowers. Its berry shrubs carpet a taiga's floor in patches, its lichen
  // the dry patches where its trees stand apart, its cushion plants the gravel under the bare rock: the biomes plan's part 08.)
  mushroom: 0.015, yellow: 0.04, orange: 0.025, white: 0.05, spike: 0.03, berry: 0.35, lichen: 0.1, cushion: 0.08,
} as const;
/**
 * A cover's own in a bush's or a tuft's place (`ofCover`): in a savanna so many of its bushes thorn bushes (its termite mounds stand where their squares
 * have them: treePlaces.ts MOUNDS); a desert's bushes its grey shrubs; so many of a savanna's tufts tussocks, all of a desert's (its hummock grass, on a
 * world without cacti); so many of a tundra's and a tussock moor's tufts earth hummocks (part 10); in an evergreen forest so many of its bushes bracken, of its
 * tufts tussocks, kept on its dry side (phase 7: cover.ts gumsBy); in a mediterranean so many of its bushes cistus (grey shrubs), the rest maquis, `maquis`
 * times as many as elsewhere (part 08: half its ground), so many of its tufts lavender and thyme (heather), as many more tussocks; on a heath so many of its
 * tufts heather, of its bushes gorse, as many more bracken; in a temperate rainforest so many of its tufts ferns. Their numbers keptAt's.
 */
export const IN_PLACE = { lavaFerns: 0.6, thorn: 0.7, tussock: 0.5, cotton: 0.5, feather: 0.5, hummock: 0.35, bracken: 0.5, cistus: 0.3, maquis: 2, lavender: 0.3, heather: 0.6, gorse: 0.4, ferns: 0.7 } as const;
/** The kind there by its cover (`k`: its own, 0 to 1). GLSL treePlacesGlsl.ts ofCover: the same. */
export function ofCover(kind: Kind, cover: Cover, k: number): Kind {
  if (kind === 'tuft' && (cover === 'tundra' || cover === 'tussock moor') && k >= 1 - IN_PLACE.hummock) return 'hummock';
  if (kind === 'bush' && cover === 'savanna') return k < IN_PLACE.thorn ? 'thorn' : 'bush';
  if (kind === 'bush' && cover === 'desert') return 'greyShrub';
  if (kind === 'bush' && cover === 'jungle') return k < 0.5 ? 'paddle' : 'heart';
  if (kind === 'bush' && cover === 'beach') return 'drift';
  if (kind === 'tuft' && (cover === 'desert' || cover === 'beach' || cover === 'cold desert' || cover === 'tussock moor' || (cover === 'savanna' && k < IN_PLACE.tussock))) return 'tussock';
  // (The tundra's tufts its cotton grass and its sedges' tussocks; half the steppe's its feather grass; a cold desert's bushes its grey shrubs: phase 6.)
  if (kind === 'tuft' && cover === 'tundra') return k < IN_PLACE.cotton ? 'cotton' : 'tussock';
  if (kind === 'tuft' && cover === 'steppe' && k < IN_PLACE.feather) return 'feather';
  if (kind === 'bush' && cover === 'cold desert') return 'greyShrub';
  if (cover === 'evergreen forest') return kind === 'bush' && k < IN_PLACE.bracken ? 'bracken' : kind === 'tuft' && k < IN_PLACE.tussock ? 'tussock' : kind;
  if (cover === 'temperate rainforest' && kind === 'tuft' && k < IN_PLACE.ferns) return 'fern';
  if (cover === 'heath and moor') return kind === 'tuft' && k < IN_PLACE.heather ? 'heather' : kind === 'bush' ? (k < IN_PLACE.gorse ? 'gorse' : k < 2 * IN_PLACE.gorse ? 'bracken' : kind) : kind;
  // (An old flow's, in its cracks: ferns, its tufts of grass, grey shrubs among its bushes. docs/flora/18.)
  if (cover === 'old lava') return kind === 'tuft' ? (k < IN_PLACE.lavaFerns ? 'fern' : 'tussock') : kind;
  if (cover === 'mediterranean') return kind === 'bush' && k < IN_PLACE.cistus ? 'greyShrub' : kind === 'tuft' ? (k < IN_PLACE.lavender ? 'heather' : k < 2 * IN_PLACE.lavender ? 'tussock' : kind) : kind;
  return kind;
}
/** So many of its fallen trees are logs, the rest stumps. */
const LOGS = 0.7;
/**
 * How many of a place's rocks and stones lie as they broke, the rest worn round (docs/land-up-close-plan/14-the-rocks.md): a few everywhere; more the colder its year
 * (from 9 °C down to 0: frost splits them, and what would round them hardly works there), where it is dry, over the trees' limit, and under steep slopes, which
 * they fell from (the tangent of its big forms'); never all.
 */
export const BREAKS = { some: 0.12, frost: 0.55, warm: 9, dry: 0.2, wets: [0.15, 0.5], bare: 0.3, steep: 0.35, slopes: [0.2, 0.6], most: 0.92 } as const;
export const brokenAt = (warm: number, wets: number, bare: number, big: number) =>
  Math.min(BREAKS.most, BREAKS.some + BREAKS.frost * (1 - smooth(0, BREAKS.warm, warm)) + BREAKS.dry * (1 - smooth(BREAKS.wets[0], BREAKS.wets[1], wets)) + BREAKS.bare * bare + BREAKS.steep * smooth(BREAKS.slopes[0], BREAKS.slopes[1], big));
/** The bedrock shows in nothing smaller than that, of SIZED (some 0.9 m): a broken block there. */
export const SHOWS = 0.16;
/** Which of its world's rocks, or of its stones, one is (rocks/make.ts): as it broke or worn (its chance, 0 to 1, against brokenAt), one of the four of each (which). */
export function formOf(kind: 'rock' | 'stone', chance: number, which: number, broken: number, size: number): Kind {
  const fresh = chance < broken;
  if (kind === 'stone') return fresh ? 'stone2' : 'stone';
  const form = (fresh ? BROKEN : WORN)[which]!;
  return form === 'rock8' && size < SHOWS ? 'rock5' : form;
}
/**
 * Rocks lie in fields, over hundreds of metres (look.ts rough, rough2): so many times their number within, this few between (their mean 1); and more the steeper
 * the ground, up to where none would stay (the tangent of its slope).
 */
export const FIELDS = { few: 0.35, many: 2.3, from: 0.42, to: 0.78 } as const;
export const SLOPES = { flat: 0.85, steep: 2, from: 0.12, to: 0.5, none: [0.9, 1.25] } as const;
/** Bushes stand in patches, some 60 m across (look.ts groves), and more of them among trees: so many of OFTEN in the open, so many more in a thick wood. */
export const PATCHES_OF = { few: 0.4, many: 1.6, from: 0.3, to: 0.7, open: 0.36, wooded: 0.24 } as const;
/** How much fewer tufts and flowers there are in a thick wood. */
export const SHADED = { tuft: 0.3, flower: 0.4 } as const;
/** How much each cover has of some (1 but these): on ice few rocks show; bare rock breaks into more. */
export const ROCKY: Record<Cover, number> = fieldOf('rocky');
/** The covers flowers, tufts and bushes keep off whatever their climate: no soil. */
export const SOIL: Record<Cover, number> = fieldOf('soil');
/** How much of each cover's floor its berry shrubs and its lichen take (biomeKit.ts); how much of its open ground grows grass, its tufts and flowers with it. */
export const SHRUBS: Record<Cover, number> = fieldOf('shrubs');
export const LICHEN: Record<Cover, number> = fieldOf('lichen');
/** The covers whose ground is stone, their lichen on it and so many moss cushions as a grassy cover's (phase 6: polar desert, bare rock). */
export const ON_STONE: Partial<Record<Cover, number>> = { 'polar desert': 0.3, 'bare rock': 0.1 };
/** Cushion plants keep to the gravel under the bare rock: where summers are so warm, °C, from none to all. */
export const CUSHIONS = [BARE_UNDER + 4, BARE_UNDER + 0.5] as const;

/** How big each kind is, m (its model some metre big): its least, how much more at its most; kept in a byte. */
const ROCKS = [0.25, 4.1] as const;
const PEBBLES = [0.1, 0.4] as const;
export const SIZED: Record<Kind, readonly [least: number, more: number]> = {
  rock: ROCKS, rock2: ROCKS, rock3: ROCKS, rock4: ROCKS, rock5: ROCKS, rock6: ROCKS, rock7: ROCKS, rock8: ROCKS, stone: PEBBLES, stone2: PEBBLES,
  bush: [0.3, 1], log: [1.2, 5], stump: [0.55, 0.8], fern: [0.35, 0.4], tuft: [0.24, 0.24], yellow: [0.2, 0.14], orange: [0.2, 0.14], white: [0.18, 0.12], mushroom: [0.08, 0.09],
  // (The flora's own heights: things.ts scaleOf.)
  berry: [0.15, 0.25], lichen: [0.05, 0.08], cushion: [0.04, 0.1], spike: [0.4, 0.8],
  thorn: [0.9, 2.5], mound: [1, 2.5], greyShrub: [0.6, 1.4], tussock: [0.35, 0.5], paddle: [1.5, 3.9], heart: [0.6, 1.4], drift: [0.4, 0.8], cotton: [0.3, 0.3], feather: [0.3, 0.4],
  hummock: [0.15, 0.3], tipMound: [0.5, 0.7], bracken: [0.7, 0.8], heather: [0.2, 0.3], gorse: [0.75, 1.5], glasswort: [0.15, 0.2],
  // (Reeds and cattails over one's head; a lily's pads lie on their water.)
  lily: [0.05, 0.03], reed: [1.5, 1.5], cattail: [1.3, 1], papyrus: [2.4, 1.8], iris: [0.6, 0.5], pencils: [0.12, 0.1],
};
/** How far round its middle each big one takes room, m (times its size), and a tree's place: none there stands in another. */
export const ROOMS: Record<(typeof BIG)[number], number> = { bush: 0.62, rock: 0.6, rock2: 0.5, rock3: 0.72, rock4: 0.68, rock5: 0.56, rock6: 0.67, rock7: 0.69, rock8: 0.68, log: 0.5, stump: 0.8,
  thorn: 0.6, mound: 0.45, greyShrub: 0.5, paddle: 0.45, heart: 0.7, drift: 0.5, tipMound: 1.6, bracken: 0.9, gorse: 0.85 };
export const TREE_ROOM = 1.5;
/** None lies lower over the sea, m. */
export const DRY = 0.5;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const mix = (a: number, b: number, t: number) => a + (b - a) * t;

// ------------------------------------------------------------------------------------------------ a cell's own numbers

/** A cell's number in its lattice; each of its draws after it (treePlaces.ts drawOf): 0 its place, its size; 1 its order; 2 which kind it may be, then whether it is there; 3 its shape, by the equator its half's seasons. */
export function thingHash(which: Which, face: number, i: number, j: number): number {
  let h = Math.imul(i + face * CELLS * FINE, 374761393) ^ Math.imul(j, 668265263) ^ Math.imul(which === 'big' ? SALTS.things : SALTS.smalls, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return (h ^ (h >>> 16)) >>> 0;
}

/** How strewn with fresh craters' blocks the place of the look's point p is (relief.ts craterBlocksAt: its own point is p's under OWN_AT). */
const blocksAt = (p: V3) => {
  const r = points.radius;
  return craterBlocksAt([p[0] + OWN_AT[0], p[1] + OWN_AT[1], p[2] + OWN_AT[2]], [p[0] / r, (p[1] + r) / r, p[2] / r], craters.world);
};
/**
 * Which thing a cell so big (m²) may hold at a place by its ground's patterns alone, from a chance of its own (0 to 1): as often as each may lie there, one after
 * the other; none: null. Whether it is there after all its climate, its cover and its slope say (`keptAt`).
 */
export function mayBe(which: Which, p: V3, wood: number, area: number, chance: number, shape: number): Kind | null {
  let u = chance;
  const is = (often: number) => (u -= often * area) < 0;
  // (Stony as its pattern says, or as strewn with the blocks a fresh crater threw: relief.ts craterBlocksAt, its point and its way out of the planet.)
  const stony = craters.world.rate > 0 ? Math.max(lookAt(p, 'stony'), blocksAt(p)) : lookAt(p, 'stony');
  if (which === 'big') {
    const field = FIELDS.few + FIELDS.many * smooth(FIELDS.from, FIELDS.to, 0.5 * lookAt(p, 'rough') + 0.5 * lookAt(p, 'rough2'));
    if (is(OFTEN.rock * SLOPES.steep * Math.min(1, (Math.max(0, stony) ** 2) / 0.9) * field)) return 'rock';
    if (is(OFTEN.log * wood)) return shape < LOGS ? 'log' : 'stump';
    if (is(OFTEN.tipMound * wood)) return 'tipMound';
    return is(OFTEN.bush) ? 'bush' : null;
  }
  if (is(OFTEN.stone * (0.16 + 0.8 * smooth(0.5, 0.75, stony)))) return 'stone';
  if (is(OFTEN.berry * smooth(0.7, 0.3, lookAt(p, 'tufts')))) return 'berry';
  if (is(OFTEN.lichen * smooth(0.45, 0.65, lookAt(p, 'dry')))) return 'lichen';
  if (is(OFTEN.cushion * (0.2 + 0.8 * smooth(0.5, 0.75, stony)))) return 'cushion';
  if (is(OFTEN.fern * wood * smooth(0.42, 0.62, lookAt(p, 'ferns')))) return 'fern';
  if (is(OFTEN.mushroom * (0.12 + 0.6 * wood * smooth(0.5, 0.7, lookAt(p, 'floor'))))) return 'mushroom';
  const drift = (a: 'drift' | 'drift2' | 'drift3', b: 'ragged2' | 'ragged3' | 'ragged4') => 0.04 + smooth(0.52, 0.74, 0.7 * lookAt(p, a) + 0.3 * lookAt(p, b));
  if (is(OFTEN.yellow * drift('drift', 'ragged2'))) return 'yellow';
  if (is(OFTEN.orange * drift('drift2', 'ragged3'))) return 'orange';
  if (is(OFTEN.white * drift('drift3', 'ragged4'))) return 'white';
  // (Spikes in the globe flowers' drifts, of their colour: drifts of one colour, two forms.)
  if (is(OFTEN.spike * drift('drift2', 'ragged4'))) return 'spike';
  return is(OFTEN.tuft * smooth(0.42, 0.66, lookAt(p, 'tufts'))) ? 'tuft' : null;
}
/** What a place is like, for what lies there: how wooded it is (its pattern times its cover's trees), how much its climate grows there but trees (0 to 1), how steep its ground and its big forms are (tangents), its cover. */
export type Place = { wooded: number; trees: number; grows: number; steep: number; big: number; cover: Cover; summer: number; rock: number; wets: number; near?: number; clump?: number };
/** How likely a kind is there once its patterns have it: by its climate, its cover, its slope; and how well it has grown (0 to 1). */
export function keptAt(kind: Kind, p: V3, at: Place): number {
  const { wooded, trees, grows, cover } = at;
  // (No plant, no wood nor mushroom, on a world where nothing grows, whatever its cover: its kit. A desert's or a beach's stays one there.)
  if (isPlant(kind) && worldKit.noPlants > 0.5) return 0;
  if (kind === 'rock' || kind === 'stone') {
    const held = 1 - smooth(SLOPES.none[0], SLOPES.none[1], at.steep);
    // (A cover's more than 1: as many as its cells have, where they had it.)
    return Math.min(1, (ROCKY[cover] * held * (kind === 'stone' ? 1 : mix(SLOPES.flat, SLOPES.steep, smooth(SLOPES.from, SLOPES.to, at.big)))) / (kind === 'stone' ? 1 : SLOPES.steep));
  }
  // (Under a wood's trees, not under a desert's cacti; an evergreen forest's ferns on its wet side, its laurels': cover.ts gumsBy.)
  const evergreen = cover === 'evergreen forest';
  if (kind === 'fern') return WOODED[cover] > 0 ? trees * (evergreen ? 1 - gumsBy(at.wets) : 1) : 0;
  if (kind === 'log' || kind === 'stump' || kind === 'mushroom') return WOODED[cover] > 0 ? trees : 0;
  // (Its windthrow mounds where trees stand close and fall in storms, not a savanna's apart; its earth hummocks, frost heaved, a tundra's and a moor's:
  // part 10.)
  if (kind === 'tipMound') return cover === 'woods' || cover === 'taiga' || cover === 'jungle' || evergreen || cover === 'temperate rainforest' ? trees : 0;
  if (kind === 'hummock') return cover === 'tundra' || cover === 'tussock moor' ? 1 - at.rock : 0;
  if (kind === 'berry') return SHRUBS[cover] * grows;
  // (Where its trees stand apart.)
  // (On stone too where the cover is stone, polar desert's and bare rock's, lichen and moss cushions: none where nothing grows, its kit. Phase 6.)
  const stone = ON_STONE[cover] ?? 0;
  if (kind === 'lichen') return LICHEN[cover] * (stone ? 1 - worldKit.noPlants : 1 - at.rock) * (1 - wooded) ** 2;
  if (kind === 'cushion') return (stone ? stone * (1 - worldKit.noPlants) : GRASSY[cover] * (1 - at.rock)) * smooth(CUSHIONS[0], CUSHIONS[1], at.summer);
  // (A savanna's, most in its dry half; a few at a desert's edge. A desert's grey shrubs the more the more it rains; its tussocks, its hummock grass, on a world
  // without cacti alone: part 08, forms.ts.)
  // (A savanna's on its trees' clumps, crowding its mounds' thickets where its world has them: treePlaces.ts MOUNDS, clumpOf.)
  if (kind === 'thorn')
    return cover === 'savanna' ? 0.4 * (1 - 0.6 * smooth(SAVANNA_BY.wet[0], SAVANNA_BY.wet[1], at.wets)) * (1 - at.rock) * (at.clump ?? 1) * ((at.near ?? Infinity) < MOUNDS.thicket && has(worldForms().bits, 'thickets') ? MOUNDS.more : 1) : 0;
  if (kind === 'mound') return cover === 'savanna' ? 1 - at.rock : 0;
  // (A jungle's big leaves in its gaps alone: else its floor open, dark and brown.)
  if (kind === 'paddle' || kind === 'heart') return cover === 'jungle' ? (1 - at.wooded) ** 2 * (1 - at.rock) : 0;
  if (kind === 'greyShrub') return (cover === 'desert' ? 0.4 * (0.3 + 0.7 * smooth(0.02, 0.3, at.wets)) : cover === 'cold desert' ? 0.8 : cover === 'mediterranean' ? 0.6 : 0) * (1 - at.rock);
  // (The mediterranean's lavender and thyme, the low scrub of its open, sunny ground: part 08.)
  if (kind === 'heather') return cover === 'mediterranean' || cover === 'heath and moor' ? (1 - at.rock) * (1 - at.wooded) : 0;
  // (A beach's dune grass, and its driftwood, a few, thrown up by its storms: none on a world where nothing grows, its kit.)
  if (kind === 'tussock') return (cover === 'savanna' || cover === 'tussock moor' ? 1 : evergreen ? gumsBy(at.wets) : cover === 'mediterranean' ? 0.7 : cover === 'old lava' ? 0.6 : cover === 'beach' ? 0.5 * (1 - worldKit.noPlants) : cover === 'tundra' ? 0.6 : cover === 'cold desert' ? 0.7 : cover === 'desert' && !has(worldForms().bits, 'cactus') ? 0.6 : 0) * (1 - at.rock);
  if (kind === 'glasswort') return 1 - at.rock;
  if (kind === 'drift') return cover === 'beach' ? 0.15 * (1 - worldKit.noPlants) : 0;
  const soil = grows * SOIL[cover];
  // (Bushes in patches, some 60 m across; a heath's gorse and bracken, an evergreen forest's bracken on its dry side, the same.)
  const patches = PATCHES_OF.few + (PATCHES_OF.many - PATCHES_OF.few) * smooth(PATCHES_OF.from, PATCHES_OF.to, lookAt(p, 'groves'));
  if (kind === 'gorse') return cover === 'heath and moor' ? soil * patches : 0;
  if (kind === 'bracken') return cover === 'heath and moor' ? soil * patches : evergreen ? gumsBy(at.wets) * soil * patches : 0;
  if (kind === 'bush') return soil * patches * (PATCHES_OF.open + PATCHES_OF.wooded * wooded) * (cover === 'mediterranean' ? IN_PLACE.maquis : 1);
  // (No flowers nor tufts where no grass grows: a desert's sand, a taiga's floor.)
  return GRASSY[cover] * soil * (1 - (kind === 'tuft' || kind === 'cotton' || kind === 'feather' ? SHADED.tuft : SHADED.flower) * wooded);
}
/** How big one is of its kind, 0 to 1 of SIZED, by its own number (0 to 1) and how well its like grow there: a few great boulders among many small rocks. */
export function sizeIn(kind: Kind, r: number, grows: number): number {
  if (kind === 'rock') return (1.9 * r ** 3 + 2.2 * r ** 16) / SIZED.rock[1];
  // (Fallen trunks some 1.3 to 7 m long, many of them middling: 0.9 to 3.3 m before.)
  if (kind === 'log') return r ** 1.4;
  return kind === 'bush' ? (0.5 + 0.8 * r) * (0.6 + 0.4 * grows) - SIZED.bush[0] : r;
}

// ------------------------------------------------------------------------------------------------ a tile's things

/** A cell's area there, m² (in the middle of its tile: the same all over it). */
export function areaOf(which: Which, ti: number, tj: number): number {
  const fine = fineOf(which);
  const [E, F, G] = metricOf(((ti + 0.5) * TILE) / fine, ((tj + 0.5) * TILE) / fine, points.radius);
  return Math.sqrt(E * G - F * F) / (fine * fine);
}
/** The year's mean warmth of a place and half its swing (°C) as they are kept, in eighths: 10 bits from -64, 8 bits (whether snow lies there is a matter of half a degree). */
export const WARMTH = { from: -64, of: 8 } as const;
/**
 * Whether snow lies there as its season has it, never (the bare rock over the trees, as it is painted all year) or always (where no summer melts it): its ground's
 * own lines (glTrial.ts linesAt).
 */
export const LIES = { season: 0, never: 1, always: 2 } as const;
/** A place's cover's number in COVERS has room for so many. */
export const COVER_BITS = 5;

/** What would lie in a cell, all that is near it aside: where (cells, with its place in its own), its kind, its order, how much room it takes, m; its numbers as its maker writes them (GROWN_FS). */
type Lain = { i: number; j: number; kind: Kind; order: number; room: number; raw: Uint32Array };
const asFloat = new Float32Array(1);
const asBits = new Uint32Array(asFloat.buffer);
function lainIn(which: Which, face: number, i: number, j: number, area: number): Lain | null {
  const fine = fineOf(which);
  const h = thingHash(which, face, i, j);
  const [h0, h1, h2, h3] = [drawOf(h, 0), drawOf(h, 1), drawOf(h, 2), drawOf(h, 3)];
  // (A savanna's termite mound where its square's is, in that place in its cell: treePlaces.ts MOUNDS.)
  const site = which === 'big' ? moundIn(face, i, j) : null;
  const [u, v] = site ? [(site[0] + 0.5) / 256, (site[1] + 0.5) / 256] : placeIn(h0);
  const d = points.fromMap(wayOfCell(face, (i + u) / fine, (j + v) / fine));
  const p = lookPoint(d, points.radius);
  // (None where none would be in full woods, before its land is read; which, once it is known how its trees stand there: biomeKit.ts stand.)
  if (!site && !mayBe(which, p, 1, area, (h2 & 65535) / 65536, (h3 & 255) / 256)) return null;
  const { x, z } = points.chart(d);
  const y = bedAt(x, z);
  const water = watersHere(x, z);
  if (barredBy({ ...water, depth: CLEAR })) return null;
  // (A salt flat's rim, its glasswort's alone among what is small: nearWater.ts RIM.)
  const rim = which === 'small' && rimmed(water);
  const climate = climates.at(x, z, y);
  const trees = woodedAt(x, z, y, climate);
  // (None in a hot springs' field, nor on molten rock: fire.ts.)
  const burnt = fireOf(pointOf(d, points.radius));
  if (burnt.field > 0 || burnt.molten > 0) return null;
  const pattern = woodBy(p, TREE.stand);
  const may = site ? 'mound' : mayBe(which, p, pattern, area, (h2 & 65535) / 65536, (h3 & 255) / 256);
  if (!may) return null;
  const { wets, summer, warm, field } = TREE;
  // (None in the water nor by the sea's, but what stands in a wet cover's: what is low zone by zone, a swamp's fallen trunks half sunk: wetGround.ts.)
  const big = Math.hypot(...bigSlope(x, z));
  const wetOn = isWet(TREE.cover) ? TREE.cover : null;
  const over = y - seaAt(x, z, y);
  const sunk = water.tides ? CLEAR : water.depth;
  const tide = wetOn === 'mangrove' || wetOn === 'salt marsh';
  const grownLow = wetOn && which === 'small' && may !== 'stone';
  if (!(grownLow ? tide || over >= DRY || sunk > CLEAR : over >= DRY && sunk <= (wetOn === 'swamp forest' && (may === 'log' || may === 'stump') ? 0.5 : BARRED.depth))) return null;
  const own = grownLow ? wetKind(wetOn, tide ? over : Math.min(NO_WATER_BY, TREE.low), ((h3 >>> 8) & 255) / 256, water.still, 2 * warm - summer > TIDE.winter, wetOn === 'bog' ? poolOf(lookAt(p, 'groves'), lookAt(p, 'tops'), big) : 0) : null;
  if (grownLow && !own) return null;
  // (None on the bare rock over the trees, ragged as the land is painted: glTrial.ts linesAt.)
  const rough = 260 * (lookAt(p, 'rough') - 0.5) + 120 * (lookAt(p, 'rough2') - 0.5);
  const rock = TREE.steep ? 1 : smooth(-12 * climate.lapse, 12 * climate.lapse, BARE_UNDER - summerAt(y + rough, climate));
  const grows = smooth(0.35, 1.3, wets) * smooth(3, 7, summer) * (1 - rock);
  // (How its own ground lies: its triangle's climb along the chart's x and z, then along its face's two ways.)
  const e = 0.02;
  const slope = [(bedAt(x + e, z) - bedAt(x - e, z)) / (2 * e), (bedAt(x, z + e) - bedAt(x, z - e)) / (2 * e)] as const;
  const cover = TREE.cover ?? 'meadows';
  const kind = own ?? (rim && may !== 'stone' ? 'glasswort' : ofCover(may, cover, ((h3 >>> 8) & 255) / 256));
  const savanna = cover === 'savanna' && which === 'big';
  const place: Place = { wooded: pattern * trees, trees, grows, steep: Math.hypot(...slope), big, cover, summer, rock, wets, near: savanna ? moundNear(face, i, j, u, v) : Infinity, clump: savanna ? clumpOf(lookAt(p, 'earth')) : 1 };
  // (A wet cover's own as many as its zones have of each.)
  if ((h2 >>> 16) / 65536 >= (own ? 1 - rock : keptAt(kind, p, place))) return null;
  const size01 = Math.min(1, Math.max(0, sizeIn(kind, ((h0 >>> 16) & 255) / 255, grows)));
  const size = Math.round(SIZE_STEPS * size01);
  const form = kind === 'rock' || kind === 'stone' ? formOf(kind, ((h3 >>> 8) & 255) / 256, (h3 & 255) >>> 6, brokenAt(warm, wets, rock, place.big), size01) : kind;
  const lies = -1 - summerAt(y + 0.7 * rough - 900 * Math.max(0, 0.78 - 1 / Math.hypot(1, place.big)), climate) > 0 ? LIES.always : rock > 0.5 ? LIES.never : LIES.season;
  const north = smooth(-0.05, 0.05, points.north(x, z)[1]);
  const south = ((h3 >>> 16) & 255) / 256 >= north ? 1 : 0;
  const climb = (di: number, dj: number) => {
    const [a, b] = [1, -1].map((k) => points.chart(points.fromMap(wayOfCell(face, (i + u) / fine + k * di, (j + v) / fine + k * dj)))) as [{ x: number; z: number }, { x: number; z: number }];
    const [dx, dz] = [a.x - b.x, a.z - b.z];
    return climbOf((slope[0] * dx + slope[1] * dz) / Math.hypot(dx, dz));
  };
  // (What floats lies on its water: wetGround.ts FLOATS.)
  asFloat[0] = FLOATS.includes(kind) ? Math.max(y, water.surface) : y;
  const [ci, cj] = [i & (BLOCK - 1), j & (BLOCK - 1)];
  const mean = Math.min(1023, Math.max(0, Math.round((warm + 1.5 * field - WARMTH.from) * WARMTH.of)));
  const half = Math.min(255, Math.max(0, Math.round(climate.half * WARMTH.of)));
  const raw = new Uint32Array([
    (ci << 8) | (site ? site[0] : h0 & 255) | (cj << 24) | ((site ? site[1] : (h0 >>> 8) & 255) << 16),
    asBits[0]!,
    (size | (N[form] << 7) | (COVERS.indexOf(cover) << 13) | (south << 18) | (mean << 19) | ((half & 7) << 29)) >>> 0,
    (1 | ((half >>> 3) << 1) | (lies << 6) | (climb(1, 0) << 8) | (climb(0, 1) << 16) | (Math.round(255 * Math.min(1, place.wooded)) << 24)) >>> 0,
  ]);
  return { i: (i + u) / fine, j: (j + v) / fine, kind: form, order: h1, room: which === 'big' ? ROOMS[form as (typeof BIG)[number]] * (SIZED[form][0] + (SIZED[form][1] * size) / SIZE_STEPS) : 0, raw };
}

/** A tile's things by the rule, into its block's cells as their maker writes them (`raw`: BLOCK by BLOCK cells, RAW numbers each), those the gate keeps off among them. */
export function thingsIn(which: Which, face: number, ti: number, tj: number, raw: Uint32Array = new Uint32Array(BLOCK * BLOCK * RAW)): Uint32Array {
  const [i0, j0] = [ti * TILE, tj * TILE];
  const all = CELLS * fineOf(which);
  const area = areaOf(which, ti, tj);
  const out = (i: number, j: number) => i < 0 || j < 0 || i >= all || j >= all;
  const cells = new Map<number, Lain | null>();
  const lain = (i: number, j: number) => {
    const k = (j - j0 + ROUND) * (TILE + 2 * ROUND) + i - i0 + ROUND;
    let g = cells.get(k);
    if (g === undefined) cells.set(k, (g = out(i, j) ? null : lainIn(which, face, i, j, area)));
    return g;
  };
  const trees = new Map<number, ReturnType<typeof grownIn>>();
  const tree = (i: number, j: number) => {
    const k = (j - j0 + ROUND) * (TILE + 2 * ROUND) + i - i0 + ROUND;
    let g = trees.get(k);
    if (g === undefined) trees.set(k, (g = out(i, j) ? null : grownIn(face, i, j, 0)));
    return g;
  };
  const [E, F, G] = metricOf(i0 + TILE / 2, j0 + TILE / 2, points.radius);
  const near = (a: { i: number; j: number }, b: { i: number; j: number }, least: number) => {
    const [di, dj] = [b.i - a.i, b.j - a.j];
    return E * di * di + 2 * F * di * dj + G * dj * dj < least * least;
  };
  for (let b = 0; b < TILE; b++)
    for (let a = 0; a < TILE; a++) {
      const [i, j] = [i0 + a, j0 + b];
      const c = lain(i, j);
      if (!c) continue;
      let clear = true;
      if (which === 'big')
        for (let n = 0; clear && n < 25; n++) {
          const [x, y] = [i + (n % 5) - ROUND, j + Math.floor(n / 5) - ROUND];
          const t = tree(x, y);
          if (t && near(c, t, TREE_ROOM + c.room)) clear = false;
          const g = clear ? lain(x, y) : null;
          if (g && g.order < c.order && near(c, g, c.room + g.room)) clear = false;
        }
      if (clear) raw.set(c.raw, ((j & (BLOCK - 1)) * BLOCK + (i & (BLOCK - 1))) * RAW);
    }
  return raw;
}

// ------------------------------------------------------------------------------------------------ a block's things, kept

/**
 * A block's things as they are kept and handed to the graphics card (treePlaces.ts Trees, gathered as theirs are), LAIN numbers each: its place in its block, as
 * a tree's; its foot's height (16 bits), its size (8: SIZED), its kind (8: KINDS, SIZE_STEPS); how its ground lies (16: lieOn), how wooded it is there (8), its cover (5) and
 * whether it keeps the south's seasons (1); its year's mean warmth (10) and half its swing (8: WARMTH), how snow lies there (2: LIES). Its turn and how light it is, from its place (turnOf).
 */
export const LAIN = 4;
/**
 * As its maker writes it, its size in 7 bits and its kind in 6 (KINDS: 64 at most, the ground's own shapes past 32, part 10); kept, in a byte each.
 */
export const SIZE_STEPS = 127;
export const KIND_BITS = 6;
const rawKind = (own: number) => (own >>> 7) & 63;
const rawSize = (own: number) => Math.round(((own & SIZE_STEPS) * 255) / SIZE_STEPS);
export const gatheredThings = (raw: Uint32Array, stands: ((place: number, kind: Kind, size: number) => boolean) | null = null): Trees =>
  gatheredBy(raw, LAIN, stands && ((k) => stands(raw[k]!, KINDS[rawKind(raw[k + 2]!)]!, sizeOf(KINDS[rawKind(raw[k + 2]!)]!, rawSize(raw[k + 2]!)))), (words, i, k, foot) => {
    const own = raw[k + 2]!;
    words[i] = raw[k]!;
    words[i + 1] = (foot | (rawSize(own) << 16) | (rawKind(own) << 24)) >>> 0;
    words[i + 2] = ((raw[k + 3]! >>> 8) | (((own >>> 13) & 63) << 24)) >>> 0;
    words[i + 3] = (own >>> 19) | (((raw[k + 3]! >>> 1) & 127) << 13);
  });
const sizeOf = (kind: Kind, byte: number) => SIZED[kind][0] + (SIZED[kind][1] * byte) / 255;
/** A kept thing's kind and its size, from its second number. */
export const kindOf = (word: number): Kind => KINDS[word >>> 24]!;
export const bigOf = (word: number) => sizeOf(kindOf(word), (word >>> 16) & 255);
/** Its cover, and whether it keeps the south's seasons, from its third. */
export const coverOf = (word: number): Cover => COVERS[(word >>> 24) & 31]!;
export const southOf = (word: number) => (word >>> 29) & 1;
/** Its year's mean warmth and half its swing, °C, from its fourth. */
export const warmthOf = (word: number): [mean: number, half: number] => [(word & 1023) / WARMTH.of + WARMTH.from, ((word >>> 10) & 255) / WARMTH.of];
/** How snow lies there (LIES), from its fourth too. */
export const liesOf = (word: number) => (word >>> 18) & 3;

/** How wide one is, m: its model's ball's. */
export const wideOf = (kind: Kind, size: number) => 2 * ballOf(kind).radius * size;
/** Widths in so many classes, from 0.1 m on, each a fifth over the last. */
export const CLASSES = 28;
export const classOf = (wide: number) => Math.max(0, Math.min(CLASSES - 1, Math.floor(4 * Math.log2(wide / 0.1))));
let classes: Uint8Array | null = null;
/**
 * A block's things as the graphics card is handed them: each tile's the widest first, so that of one far off only those still seen there are drawn, from its first;
 * `upTo`: for each tile, how many of its are of each class or wider.
 */
export function widestFirst(t: Trees): { words: Uint32Array; upTo: Uint32Array } {
  classes ??= Uint8Array.from({ length: KINDS.length * 256 }, (_, k) => classOf(wideOf(KINDS[k >> 8]!, sizeOf(KINDS[k >> 8]!, k & 255))));
  const words = new Uint32Array(t.words.length);
  const upTo = new Uint32Array(TILES * CLASSES);
  const next = new Uint32Array(CLASSES);
  const each = PATCHES / TILES;
  for (let tile = 0; tile < TILES; tile++) {
    const [first, end] = [t.ends[tile * each]!, t.ends[(tile + 1) * each]!];
    const of = upTo.subarray(tile * CLASSES, (tile + 1) * CLASSES);
    for (let i = first; i < end; i++) of[classes[t.words[LAIN * i + 1]! >>> 16]!]!++;
    for (let c = CLASSES - 2; c >= 0; c--) of[c]! += of[c + 1]!;
    for (let c = 0; c < CLASSES; c++) next[c] = first + (c + 1 < CLASSES ? of[c + 1]! : 0);
    for (let i = first; i < end; i++) {
      const to = next[classes[t.words[LAIN * i + 1]! >>> 16]!]!++;
      for (let k = 0; k < LAIN; k++) words[LAIN * to + k] = t.words[LAIN * i + k]!;
    }
  }
  return { words, upTo };
}
