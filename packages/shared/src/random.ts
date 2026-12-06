// The seeded random everything drawn from a seed uses. On its own (@stargate/shared/random) so the web's render worker
// (web/src/lib/ambience/renderWorker.ts) loads nothing else of the rules.

/** A small, good PRNG (mulberry32): the derived values use their own stream, so the hills don't change. */
export function seededRandom(seed: number, salt = 0): () => number {
  let a = (Math.imul(seed | 0, 0x9e3779b1) ^ Math.imul(salt + 1, 0x85ebca77)) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
