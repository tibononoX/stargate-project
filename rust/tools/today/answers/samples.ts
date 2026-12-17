// One world as one stands on it: its gate's place, and at a few dozen places over its planet the ground, its climate, its covers, its waters, its trees, its
// stones. The world is the page's (`?seed=`), read as its modules load: a process a world (main.ts).
import { seededRandom } from '@stargate/shared';
import { chartOfLatLon, gravityHere, mapWayAt, mapWayOf, midAt, planet, RADIUS, recentre, ruggedAt, wayTo } from '../../../../web/src/tuner/camera/globe.ts';
import { onMap } from '../../../../web/src/tuner/camera/globeMap.ts';
import { climates, coversAt, farHeight, frozenAt, heightAt, watersHere, woodedAt } from '../../../../web/src/tuner/camera/land.ts';
import { GATE, SEED } from '../../../../web/src/tuner/camera/planet.ts';
import { pointOf, reliefAt } from '../../../../web/src/tuner/camera/relief.ts';
import { fineOf, thingsIn, type Which } from '../../../../web/src/tuner/camera/thingPlaces.ts';
import { latticeOf, TILE, treesIn } from '../../../../web/src/tuner/camera/treePlaces.ts';
import { finest, given } from './grown.ts';
import type { Out } from './out.ts';

const PLACES = 48;
/** A square of points round each place, so many a side, so far apart, m. */
const [SIDE, APART] = [9, 23.7];

export function samples(out: Out): void {
  const p = planet();
  const put = out.lines(`places/${SEED}`);
  put({ seed: SEED, gate: GATE, radius: RADIUS, gravity: gravityHere(), place: p.place, turn: p.turn, sea: p.sea, axis: p.axis, ridges: p.ridges, here: p.here });
  // (The map it is all read from, as the card has it.)
  for (const name of ['cells', 'wet', 'climate'] as const) out.raw(`places/${SEED}/map/${name}`, p.map[name]);
  const rand = seededRandom(SEED, 17);
  for (let k = 0; k < PLACES; k++) {
    // (Spread evenly over the ball; the first where the gate stands.)
    const [latitude, longitude] = [(Math.asin(2 * rand() - 1) * 180) / Math.PI, 360 * rand() - 180];
    recentre('gate');
    if (k > 0) recentre(chartOfLatLon(latitude, longitude));
    // (As one stands there: its map read at its finest, the tiles round it made and held, some 500 m round; what stands there, first.)
    // (After `recentre` the place is the chart's own middle, the gate's or not; the map is read a little aside of it.)
    const way = onMap(p.turn, wayTo(0, 0));
    p.lod.follow(mapWayAt(0, 0), 0, 0);
    const [face, i, j] = latticeOf(way);
    finest(out, face, Math.floor(i / TILE), Math.floor(j / TILE), 1, 90);
    if (k < 12 && k > 0) things(out, latitude, longitude, k);
    put(placeOf(k === 0 ? null : [latitude, longitude], k));
  }
}

function placeOf(at: [number, number] | null, k: number) {
  const ground = Array.from({ length: SIDE * SIDE }, (_, n) => {
    const [x, z] = [((n % SIDE) - 4) * APART, (Math.floor(n / SIDE) - 4) * APART];
    return [heightAt(x, z), farHeight(x, z)];
  });
  const y = heightAt(0, 0);
  const way = wayTo(0, 0);
  const q = pointOf(way, RADIUS);
  return {
    k, at, way, ground,
    rugged: ruggedAt(way, y),
    middle: midAt(way),
    climate: climates.at(0, 0, y),
    covers: [0.5, 10, 300].map((wide) => coversAt(0, 0, y, wide)),
    wooded: woodedAt(0, 0, y),
    waters: watersHere(0, 0),
    frozen: frozenAt(0, 0, 1),
    relief: [0, 2, 20, 200].map((px) => reliefAt(q, 1500, 0.4, px)),
  };
}

function things(out: Out, latitude: number, longitude: number, k: number): void {
  const [face, i, j] = latticeOf(mapWayOf(latitude, longitude));
  given(out, face, i, j, k);
  out.raw(`places/${SEED}/${k}.trees`, treesIn(face, Math.floor(i / TILE), Math.floor(j / TILE)));
  for (const which of ['big', 'small'] as Which[]) {
    const fine = fineOf(which);
    out.raw(`places/${SEED}/${k}.${which}`, thingsIn(which, face, Math.floor((i * fine) / TILE), Math.floor((j * fine) / TILE)));
  }
}
