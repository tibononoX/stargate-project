// What a tile's cells are worked out from, as the graphics card is given it (web/src/tuner/camera/glTiles.ts): its numbers by the names of world/rules/tileNumbers.wgsl,
// its lists, its first level's planes. With the tile itself beside it, the rule can be held alone.
import { jetsOf } from '../../../../web/src/tuner/camera/climate.ts';
import { COOLING, ownSalt, type GlobeMap, type MapPlan, type TileKey } from '../../../../web/src/tuner/camera/globeMap.ts';
import { DOMES } from '../../../../web/src/tuner/camera/marks.ts';
import { DISTRICT_SCALES } from '../../../../web/src/tuner/camera/shapes.ts';
import { tileLists } from '../../../../web/src/tuner/camera/tileLists.ts';
import { TRIBUTARIES } from '../../../../web/src/tuner/camera/valleys.ts';
import type { Out } from './out.ts';

/** The first level's six planes, four numbers a cell, one after another: cells, waters, salts, benches, mantle, shelves. */
export function planes(out: Out, name: string, plan: MapPlan, base: GlobeMap): void {
  const n = base.size * base.size * 6;
  const all = new Float32Array(6 * 4 * n);
  const mixed = (values: ArrayLike<number>[]) => Float32Array.from({ length: 4 * n }, (_, k) => values[k % 4]![k >> 2]!);
  [base.cells, mixed([plan.raised, plan.settled, plan.lakes, plan.surface]), mixed([plan.salt, plan.baseRain, plan.shapes.lakeShare, plan.shapes.district]), plan.benches, plan.mantle, plan.shelves].forEach((p, k) => all.set(p, 4 * n * k));
  out.raw(`${name}/planes`, all);
}

export function given(out: Out, at: string, plan: MapPlan, base: GlobeMap, key: TileKey): void {
  const lists = tileLists(plan, base, key);
  const { setup } = lists;
  const { land, history } = plan;
  const f = setup.finer;
  out.raw(`${at}.lists`, lists.texels.slice(0, Math.max(1, lists.used) * 4));
  out.parted(`${at}.numbers`, {
    tile: [key.level, key.face, key.i, key.j],
    standing: [plan.inside, plan.up, plan.down, plan.scale],
    sunward: [...(plan.sunward ?? [0, 1, 0]), plan.sunward ? 1 : 0],
    plateAt: plan.plates.map((p) => [...p.at, p.weight]),
    plateSpin: plan.plates.map((p) => [...p.spin, p.continent ? 1 : 0]),
    rects: lists.rects.map((l) => l.map((r) => [r.face, r.i0, r.j0, r.w, r.h, r.at])),
    finer: [f.warp, f.crust, f.interior, f.floor, f.worn, f.swell, f.rough, f.rift],
    districtG: DISTRICT_SCALES.map((g) => Math.max(1, Math.round(setup.faceSide / g))),
    volcanoes: lists.volcanoes, fans: lists.fans, mouths: lists.mouths,
    ice: [COOLING[history.iceAges], history.iceAges === 'none' && history.climate !== 'frozen' ? 0 : 1],
    G: setup.G, radiusKm: plan.radiusKm, cellM: setup.box, cellRad: setup.cellRad, step: setup.step, faceSide: setup.faceSide,
    peak: land.peak, lapse: land.lapse, level: plan.level, spread: plan.spread, tropics: plan.tropics,
    lastJet: plan.jets === 0 ? -1 : jetsOf(plan.tropics, plan.jets).at(-1)!, spin: plan.retrograde ? -1 : 1,
    size: base.size, saltN: land.salt % 997, own: ownSalt(land), plates: plan.plates.length, streams: Math.min(TRIBUTARIES, key.level - 1),
    domesG: Math.max(1, Math.round(setup.faceSide / DOMES.spacing)), beside: 1,
  });
}
