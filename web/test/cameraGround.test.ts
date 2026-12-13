// Play in 3D's star system map lays a gate's world's real ground on its ball (src/tuner/camera/maps/groundFrame.ts; the owner's request, 2026-12-13).
import { describe, expect, it } from 'vitest';
import { groundFrame } from '../src/tuner/camera/maps/groundFrame.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';

describe("a gate's world's ground on its ball, in Play in 3D's system map", () => {
  it('turns its ball onto its map: square, not mirrored, the gate where its map has it', () => {
    const { placed } = worldMap(3000);
    const f = groundFrame(placed);
    const col = (i: number) => [f[3 * i]!, f[3 * i + 1]!, f[3 * i + 2]!];
    const dot = (a: number[], b: number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
    const cross = (a: number[], b: number[]) => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
    const [m, e, n] = [col(0), col(1), col(2)];
    for (const [a, b, v] of [[m, m, 1], [e, e, 1], [n, n, 1], [m, e, 0], [m, n, 0], [e, n, 0]] as const) expect(dot(a, b)).toBeCloseTo(v, 9);
    // (Right-handed: its east is its north crossed with its meridian, as it turns.)
    expect(dot(cross(n, m), e)).toBeCloseTo(1, 9);
    // The gate, at its latitude on its prime meridian, falls where its map has it.
    const phi = (placed.latitude * Math.PI) / 180;
    const gate = [0, 1, 2].map((i) => m[i]! * Math.cos(phi) + n[i]! * Math.sin(phi));
    for (let i = 0; i < 3; i++) expect(gate[i]).toBeCloseTo(placed.up[i]!, 6);
  }, 60_000);
});
