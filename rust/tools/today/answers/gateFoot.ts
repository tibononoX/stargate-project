// The ground at the Stargate's foot as today's Play in 3D tells its gate each beat (web/src/tuner/camera/glTrial.ts `groundAtGate`, and the line after
// it, `this.gate.footHigh`): its colour, how high the land is drawn under its legs, what its years laid on it, its moss's colour. A world a process (the
// page's world is read from its address as the modules load): `gateFoot/<seed>.jsonl`, first what the rule reads of every cover (foot.ts `landsGround`,
// rocks/paint.ts `GROWS`) and of the world, then a line a moment of its year: what it read then (its covers' shares at the gate and how far north,
// land.ts `coversAt(0, 0, 0, 0)`; its tones; its colours) and the four it answered. Then the same asked with the chart's middle at forty other places of
// its planet (`at`: a latitude and a longitude; samples.ts's way there), where other covers are: no gate stands there, the rule is the same.
// At the gate as one stands there: the map's finest squares round it made and held first (`finest`, as the places' answers were made), which its
// covers are read from; without them a gate on a border of two covers has its coarser map's (worlds 6 and 66). Not at the other places.
// Its heights' level here is not the game's: the game sets its gate's ground to 0 once those finest squares are there (globe.ts `settle`, not exported, in
// `planetReady`, which asks for a worker); here it was set on the map's first level alone (`planet`), tens to hundreds of metres off. So each line at the
// gate also has `gate`, the gate's own ground on this level (`heightAt(0, 0)`: 0 in the game), which `high` is to be read over; and `stood`, its covers
// read at that height (`coversAt(0, 0, gate, 0)`): what `coversAt(0, 0, 0, 0)` reads in the game. They differ from `shares` on world 66 alone (its
// climate 320 m lower is a desert's, not a steppe's).
// How: `groundAtGate` itself is called, the renderer's own private method, on a `this` made of the two things it reads and writes (`tones`, `gate`):
// nothing of it is written again here. `footHigh` is one line of `draw`, which cannot be called without a card: that line is written again here, with
// today's `groundAt` and its `GATE_LEGS` (2.4, not exported).
import { LAG, seededRandom, yearPhase } from '../../../../packages/shared/src/index.ts';
import { COVERS, N_COVERS, TONES_EACH, tonesNow } from '../../../../web/src/tuner/camera/cover.ts';
import { landsGround } from '../../../../web/src/tuner/camera/foot.ts';
import { LIVES } from '../../../../web/src/tuner/camera/glThings.ts';
import { TrialRenderer } from '../../../../web/src/tuner/camera/glTrial.ts';
import { chartOfLatLon, mapWayAt, planet, recentre, wayTo } from '../../../../web/src/tuner/camera/globe.ts';
import { aside, facePoint, LEVELS, onMap, TILE_WATER, tileOf, type V3 as Way } from '../../../../web/src/tuner/camera/globeMap.ts';
import { coversAt, groundAt, heightAt } from '../../../../web/src/tuner/camera/land.ts';
import { tilesUnder } from '../../../../web/src/tuner/camera/lod.ts';
import { BODY, ENV, SEED } from '../../../../web/src/tuner/camera/planet.ts';
import { SHAPE } from '../../../../web/src/tuner/camera/relief.ts';
import { alongOf, CELL, latticeOf, TILE } from '../../../../web/src/tuner/camera/treePlaces.ts';
import { worldMap } from '../../../../web/src/tuner/camera/worldMap.ts';
import { COLORS } from '../../../../web/src/tuner/camera/world.ts';
import { GROWS } from '../../../../web/src/tuner/rocks/paint.ts';
import type { Out } from './out.ts';

/** glTrial.ts's own, not exported. */
const GATE_LEGS = 2.4;
/** The moments: ms of the world's time, a fixed one first, then through its year. */
const MOMENTS = [1765000000000, 0, 2.6e9, 7.9e9, 1.31e10, 2.2e10, 4.4e10];
/** So many other places of its planet. */
const ELSEWHERE = 40;

type V3 = readonly [number, number, number];
type Asked = { tones: Float32Array; gate: { aged: number[]; moss: number[] } };
type Rule = (this: Asked, floor: readonly number[], rock: readonly number[], grass: readonly number[]) => V3;

/** The map's finest squares round the chart's middle, some 500 m round, made and held by the page's own map (samples.ts's way, nothing written out). */
function finest(): void {
  const { lod, map, turn } = planet();
  const { plan } = worldMap(SEED);
  lod.follow(mapWayAt(0, 0), 0, 0);
  const [face, i, j] = latticeOf(onMap(turn, wayTo(0, 0)));
  const [ti, tj] = [Math.floor(i / TILE), Math.floor(j / TILE)];
  const round = SHAPE.ring / (0.69 * CELL) + 16 + 90;
  const at = (n: number, k: number) => (alongOf(n * TILE - round + (k / 4) * (TILE + 2 * round)) + 1) / 2;
  const ways: Way[] = [];
  for (let a = 0; a <= 4; a++)
    for (let c = 0; c <= 4; c++) {
      const q = facePoint(face, at(ti, a), at(tj, c));
      const n = Math.hypot(...q);
      ways.push(aside([q[0] / n, q[1] / n, q[2] / n], map.radiusKm));
    }
  for (const key of tilesUnder(LEVELS, ways)) {
    if (lod.holdsAll([key])) continue;
    const water = new Float32Array(TILE_WATER);
    if (!lod.add(key, tileOf(plan, map, key, water), -Infinity, water)) throw new Error('no room for a tile');
  }
  // (Seen at once, not faded in.)
  lod.tick(0);
}

export function gateFoot(out: Out): void {
  planet();
  recentre('gate');
  finest();
  const put = out.lines(`gateFoot/${SEED}`);
  const rule = (TrialRenderer.prototype as unknown as { groundAtGate: Rule }).groundAtGate;
  put({
    seed: SEED, biome: ENV.biome, habitability: BODY.habitability, lives: LIVES, legs: GATE_LEGS, each: TONES_EACH,
    covers: COVERS, lays: COVERS.map((c) => landsGround(c)), grows: COVERS.map((c) => [GROWS[c].moss, GROWS[c].lichen, GROWS[c].varnish]),
    colors: { floor: COLORS.floor, rock: COLORS.rock, grass: COLORS.grass },
    // (The land under its legs: as it is drawn, and as its height's rule has it.)
    legsAt: [-GATE_LEGS, GATE_LEGS].map((x) => ({ x, ground: groundAt(x, 0), height: heightAt(x, 0) })),
    gate: { ground: groundAt(0, 0), height: heightAt(0, 0) },
  });
  const asks = (time: number, at: readonly [number, number] | null) => {
    // (As CameraTrial.tsx sets `season.phase`, then glTrial.ts its tones.)
    const season = yearPhase(ENV, SEED, time) - 0.25 - LAG;
    const asked: Asked = { tones: new Float32Array(2 * N_COVERS * TONES_EACH * 3), gate: { aged: [], moss: [] } };
    tonesNow(ENV, SEED, season, asked.tones);
    const { shares, north } = coversAt(0, 0, 0, 0);
    const foot = rule.call(asked, COLORS.floor, COLORS.rock, COLORS.grass);
    const high = (groundAt(-GATE_LEGS, 0) + groundAt(GATE_LEGS, 0)) / 2;
    const gate = heightAt(0, 0);
    const stood = at ? null : coversAt(0, 0, gate, 0);
    put({ time, at, season, shares, north, tones: asked.tones, foot, high, aged: asked.gate.aged, moss: asked.gate.moss, gate, stood: stood && { shares: stood.shares, north: stood.north } });
  };
  for (const time of MOMENTS) asks(time, null);
  const rand = seededRandom(SEED, 23);
  for (let k = 0; k < ELSEWHERE; k++) {
    const at = [(Math.asin(2 * rand() - 1) * 180) / Math.PI, 360 * rand() - 180] as const;
    recentre(chartOfLatLon(at[0], at[1]));
    // (No finer squares made there: other inputs for the rule are all these are for, and making them takes a minute a world.)
    planet().lod.follow(mapWayAt(0, 0), 0, 0);
    asks(MOMENTS[k % MOMENTS.length]!, at);
  }
}
