// Today's grass, what the processor makes of it. `packed.jsonl`: squares' covers (made up: some of one cover, some of two or more, by a seeded
// chance) and the two numbers a square's tufts read them from (land.ts `packCovers`), in the square's middle and at a place of it.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { packCovers, type Covered } from '../../../../web/src/tuner/camera/land.ts';
import type { Out } from './out.ts';

export function grass(out: Out): void {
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
