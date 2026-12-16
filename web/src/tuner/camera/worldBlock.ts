// This world's numbers for its shaders (worldGlsl.ts), worked out once, and the block they are read from.
import { sunwardOf } from './climate.ts';
import { planetMade, RADIUS } from './globe.ts';
import { EARTHLIKE } from './kit.ts';
import { WARP, type GlobeMap } from './globeMap.ts';
import { CUT, midShift } from './place.ts';
import { BODY, GATE_WORLD, SEED, SEEDED, SYSTEM_SEED, onWorld } from './planet.ts';
import { starSystem } from '@stargate/shared';
import { GRID, nodeSide } from './quadtree.ts';
import { OVERLAP } from './terrain.ts';
import { FINE } from './thingPlaces.ts';
import { CELL_ANGLE, CELLS, eldersOfKind, FOREST_KINDS, reachOfKind, waysOfKind } from './treePlaces.ts';
import { treesOf, type WorldTrees } from './worldTrees.ts';
import { WORLD_NUMBERS } from './worldGlsl.ts';
import { formsKept } from './forms.ts';
import { bulgeNumbers } from './bulges.ts';
import { NO_CRATERS } from './craters.ts';

type Name = (typeof WORLD_NUMBERS)[number][0];
let locked = SEEDED.day.locked !== undefined;
// (Made again for another world placed in this one's stead: planet.ts setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(
  () => void (locked = SEEDED.day.locked !== undefined),
  () => ((was) => () => void (locked = was))(locked),
);
/** Its numbers (worldGlsl.ts says what each is). */
export const worldNumbers = (): Record<Name, number | readonly number[]> => ({
  R_: RADIUS,
  twiceR_: 2 * RADIUS,
  warpK_: RADIUS / WARP.size,
  midK_: RADIUS / 80_000,
  midAt_: midShift(RADIUS),
  cutK_: RADIUS / CUT.size,
  sunward_: locked ? sunwardOf(SEED) : [0, 1, 0],
  locked_: locked ? 1 : 0,
  globeUnder_: -100 / RADIUS,
  bentBy_: OVERLAP.bent * (nodeSide(0, RADIUS) / GRID),
  spacing_: (2 * RADIUS) / 3 / 32,
  cellAngle_: CELL_ANGLE,
  perAngle_: 1 / CELL_ANGLE,
  cells_: CELLS,
  fineCells_: CELLS * FINE,
  // (Its planet is made before its view: cameraMain.tsx.)
  kit_: ((k) => [k.noWater, k.noPlants, k.caps, k.high])(planetMade()?.map.kit ?? EARTHLIKE),
  rust_: (planetMade()?.map.kit ?? EARTHLIKE).rust,
  oldSea_: (planetMade()?.map.kit ?? EARTHLIKE).oldSea,
  forms_: worldForms().bits,
  tall_: worldForms().tall,
  ...bulgeNumbers(),
  ...craterNumbers(),
  treeOwn_: FOREST_KINDS.flatMap((_, k) => [reachOfKind(k), ...waysOfKind(k)]),
  treeElders_: FOREST_KINDS.flatMap((_, k) => [...eldersOfKind(k)]),
});
/** Its craters' numbers (craters.ts CraterWorld), its map's. */
function craterNumbers() {
  const c = planetMade()?.map.craters ?? NO_CRATERS;
  return { craterAges_: [c.old, c.plains, c.parts, c.seaFloor], craterRule_: [c.rate, c.cut, c.wear, c.ice], craterComplex_: c.complex, craterSalt_: c.salt, craterFill_: c.fill };
}
/** This world's own forms of its plants (forms.ts). */
export const worldForms = () => formsKept(SEED, BODY.gravity);
const TREES = new WeakMap<GlobeMap, WorldTrees>();
/** This world's own trees (worldTrees.ts), worked out once its planet is made; none before, nor where nothing grows. */
export function worldTrees(): WorldTrees | null {
  const map = planetMade()?.map;
  if (!map || map.kit.noPlants > 0.5) return null;
  let trees = TREES.get(map);
  if (!trees) TREES.set(map, (trees = treesOf(map, worldForms().bits, SEED, SEEDED, starSystem(GATE_WORLD, SYSTEM_SEED), BODY)));
  return trees;
}

/** The numbers laid out as the card reads them (std140): each at its place, a vec3 at the start of a row of four. */
export function laidOut(numbers: Record<Name, number | readonly number[]>): ArrayBuffer {
  const places: { at: number; kind: string; of: number | readonly number[] }[] = [];
  let at = 0;
  for (const [name, kind, many] of WORLD_NUMBERS as readonly (readonly [Name, string, number?])[]) {
    if (kind === 'vec3' || kind === 'vec4') at = Math.ceil(at / 4) * 4;
    places.push({ at, kind, of: numbers[name] });
    at += kind === 'vec3' ? 3 : kind === 'vec4' ? 4 * (many ?? 1) : 1;
  }
  const out = new ArrayBuffer(16 * Math.ceil(at / 4));
  const [floats, ints] = [new Float32Array(out), new Int32Array(out)];
  for (const { at: i, kind, of } of places) {
    if (kind === 'int') ints[i] = of as number;
    else if (typeof of === 'number') floats[i] = of;
    else floats.set(of, i);
  }
  return out;
}

/** The world placed now's numbers in a block of their own: a scene of it draws by them (`useWorld`), others by theirs (docs/ONE_SYSTEM_PLAN.md phase 4). */
export function worldBuffer(gl: WebGL2RenderingContext): WebGLBuffer {
  const block = gl.createBuffer();
  gl.bindBuffer(gl.UNIFORM_BUFFER, block);
  gl.bufferData(gl.UNIFORM_BUFFER, laidOut(worldNumbers()), gl.STATIC_DRAW);
  return block;
}
/** Every program of a context draws by a world's numbers from now on. */
export const useWorld = (gl: WebGL2RenderingContext, block: WebGLBuffer): void => gl.bindBufferBase(gl.UNIFORM_BUFFER, 0, block);
