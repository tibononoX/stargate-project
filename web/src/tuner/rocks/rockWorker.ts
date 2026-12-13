// The worker that makes a world's rocks (make.ts: a third of a second for all of them, off the page's thread) and their grain (grain.ts).
import type { Rock } from '@stargate/shared';
import { grainBlocks } from './grain.ts';
import { rocksOf } from './make.ts';

const scope = globalThis as unknown as { onmessage: ((e: MessageEvent<{ rock: Rock; seed: number; tint: number }>) => void) | null; postMessage(message: unknown, transfer: Transferable[]): void };
scope.onmessage = ({ data: { rock, seed, tint } }) => {
  const made = { ...rocksOf(rock, seed, tint), grain: grainBlocks() };
  scope.postMessage(made, [...[...Object.values(made.full), ...Object.values(made.rough)].flatMap((m) => [m.corners.buffer, m.triangles.buffer]), made.grain.relief.buffer, made.grain.marks.buffer]);
};
