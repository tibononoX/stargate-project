// Today's grass, what the processor makes of it. `cards.jsonl`: its far cards' pictures. `packed.jsonl`: squares' covers (made up: some of one cover, some of two or more, by a seeded
// chance) and the two numbers a square's tufts read them from (land.ts `packCovers`), in the square's middle and at a place of it.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { packCovers, type Covered } from '../../../../web/src/tuner/camera/land.ts';
import { cardPictures, CARDS, GRASS_NAMES } from '../../../../web/src/tuner/camera/grassCards.ts';
import type { Out } from './out.ts';

const fnv = (bytes: Uint8Array) => {
  let h = 0x811c9dc5;
  for (const b of bytes) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};

export function grass(out: Out): void {
  // (`cards.jsonl`: the far grass's pictures, each one's bytes in a number, and the first row of some whole.)
  const cards = out.lines('cards');
  const each = CARDS.wide * CARDS.high * 4;
  const layers = GRASS_NAMES.length * CARDS.each * CARDS.kinds.length;
  const all = cardPictures(0, layers);
  for (let layer = 0; layer < layers; layer++) {
    const bytes = all.subarray(layer * each, (layer + 1) * each);
    cards({ layer, hash: fnv(bytes), sum: bytes.reduce((a, b) => a + b, 0), row: layer % 37 === 0 ? Array.from(bytes.subarray(20 * CARDS.wide * 4, 21 * CARDS.wide * 4)) : undefined });
  }
  const put = out.lines('packed');
  const random = seededRandom(77, 5);
  const one = (): Covered => {
    const shares = new Float32Array(32);
    const many = 1 + Math.floor(random() * 3);
    let left = 1;
    for (let k = 0; k < many; k++) {
      const share = k === many - 1 ? left : left * random();
      shares[Math.floor(random() * 8) + 2] += share;
      left -= share;
    }
    return { shares, only: shares.findIndex((s) => s > 0.999), north: Math.fround(random()), thin: Math.fround(0.2 + 0.8 * random()) };
  };
  for (let n = 0; n < 200; n++) {
    const first = one();
    const four = (n % 4 === 0 ? [first, first, first, first] : [first, one(), one(), one()]) as [Covered, Covered, Covered, Covered];
    const place: [number, number] = [random(), random()];
    put({ four: four.map((c) => ({ shares: Array.from(c.shares), only: c.only, north: c.north, thin: c.thin })), middle: packCovers(four), place, there: packCovers(four, place) });
  }
}
