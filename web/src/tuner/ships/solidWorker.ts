// The puddle jumper as one who walks meets it (solid.ts), worked out apart from the page: some 3 s of the processor (the ship made at its finest, then its
// triangles sampled), which would hold the page up. Asked how high it stands over the ground and how far its ramp turns down to rest on it.
import { makeJumper } from './jumper.ts';
import { SOLID_LEVEL, solidOf, type ShipSolid } from './solid.ts';

export type ToSolid = { stands: number; down: number };
export type FromSolid = { solid: ShipSolid };

self.onmessage = (e: MessageEvent<ToSolid>) => {
  const solid = solidOf(makeJumper(undefined, SOLID_LEVEL), e.data.stands, e.data.down);
  (self as unknown as Worker).postMessage({ solid } satisfies FromSolid, [solid.cells.at.buffer, solid.cells.runs.buffer]);
};
