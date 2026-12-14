// A world's big craters, those its map holds (docs/CRATER_PLAN.md phase 3; rule 2.9): from MAP_CRATERS_FROM km wide (the land's lattices hold the smaller,
// relief.ts) to its basins, made with its first level so that its sea, its rivers and its lakes find them (its lakes in their hollows where it has water,
// an airless world's lava seas in its lowest basins, kit.ts). Each by its cell's hash and the planet's seed, the largest first (rule 8): in each of their
// lattices' cells, turned their own way about the planet's middle, a crater where the cell's draw is under its share, its middle anywhere in it, kept where
// that lies within half a cell of the planet's sphere; laid on its map as the volcanoes are (volcanoes.ts, kinds `impact` and `basin`: riseOf), by its
// first level and its finer tiles, on the processor and the card alike. Pure.
import { cellsHold, CRATER_CELLS, CRATER_SPAN, depthsOf, seenYoung, widthOf, wornOf, type CraterWorld } from './craters.ts';
import { hash3, TURN_MATRICES, type V3 } from './globeMap.ts';
import type { Volcano } from './volcanoes.ts';

/** Their lattices' cells, km, each four times the last: craters 82 to 328 km, to 1,311, to 5,243 (no wider than the planet's radius). */
export const MAP_CELLS = [(CRATER_CELLS[0] / 1000) * 4, (CRATER_CELLS[0] / 1000) * 16, (CRATER_CELLS[0] / 1000) * 64] as const;
/** Their draws, each its own (added to the world's salt, craters.ts saltOf). */
export const MAP_SALTS = { exists: 81, mid: 82, width: 85, young: 86, worn: 87 } as const;
/** Which of the map's turns their first lattice takes, each the next. */
const TURN = 14;

/** Its big craters (`w` its craters, its radius, km), the widest first, as its map lays them (volcanoes.ts riseOf). */
export function mapCraters(w: CraterWorld, radiusKm: number): Volcano[] {
  if (w.rate <= 0 || w.old <= 0) return [];
  const out: Volcano[] = [];
  for (let l = 0; l < MAP_CELLS.length; l++) {
    const cellKm = MAP_CELLS[l]!;
    // (Counted on its old crust: its younger plains are its lowest ground, which the widest fill; its wear spares few of these.)
    const { fill, slope } = cellsHold(cellKm, w, w.old);
    if (fill <= 0) continue;
    const m = TURN_MATRICES[(TURN + l) % TURN_MATRICES.length]!;
    const r = radiusKm / cellKm;
    const n = Math.ceil(r + 1);
    for (let z = -n; z < n; z++)
      for (let y = -n; y < n; y++)
        for (let x = -n; x < n; x++) {
          if (hash3(x, y, z, MAP_SALTS.exists + w.salt) >= fill) continue;
          const p = [x + hash3(x, y, z, MAP_SALTS.mid + w.salt), y + hash3(x, y, z, MAP_SALTS.mid + 1 + w.salt), z + hash3(x, y, z, MAP_SALTS.mid + 2 + w.salt)];
          const far = Math.hypot(p[0]!, p[1]!, p[2]!);
          if (Math.abs(far - r) >= 0.5) continue;
          // (Its way in the map's frame: the lattice's turn undone.)
          const q = [p[0]! / far, p[1]! / far, p[2]! / far];
          const at: V3 = [m[0]! * q[0]! + m[3]! * q[1]! + m[6]! * q[2]!, m[1]! * q[0]! + m[4]! * q[1]! + m[7]! * q[2]!, m[2]! * q[0]! + m[5]! * q[1]! + m[8]! * q[2]!];
          const width = Math.min(radiusKm, widthOf(cellKm, slope, hash3(x, y, z, MAP_SALTS.width + w.salt)));
          const young = hash3(x, y, z, MAP_SALTS.young + w.salt) < seenYoung(width, w, w.old);
          const d = depthsOf(width, w, young ? 1 : wornOf(hash3(x, y, z, MAP_SALTS.worn + w.salt)));
          const radius = width / 2 / radiusKm;
          out.push({ at, kind: d.complex ? 'basin' : 'impact', wide: 2 * radius, high: d.rim, crater: radius, deep: d.deep, age: young ? 0 : 1, state: 'extinct', chain: -1 });
        }
  }
  return out.sort((a, b) => b.crater - a.crater);
}
/** The narrowest a map's crater is, km (its first lattice's narrowest). */
export const MAP_NARROWEST = MAP_CELLS[0] * CRATER_SPAN.smallest;
