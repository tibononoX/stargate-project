// What lays a gate's world's ground on its ball in Play in 3D's star system map (groundWorker.ts, glMap.ts): its prime meridian (the gate's), its
// east and its north (heavens.ts `gateBasis`, as the 3D world's sky turns it) on its map's frame (globeMap.ts `onMap`). By columns: a way of its ball
// (as the system map turns it) taken onto its map. Pure, tested (test/cameraGround.test.ts).
import { onMap, toMap } from '../globeMap.ts';
import { gateBasis } from '../heavens.ts';
import type { Placed } from '../place.ts';

export function groundFrame(placed: Placed): number[] {
  const turn = toMap(placed, placed.latitude);
  const b = gateBasis(placed.latitude, placed.facing);
  return [b.meridian, b.east, b.axis].flatMap((v) => onMap(turn, v));
}
