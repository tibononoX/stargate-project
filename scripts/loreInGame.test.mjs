// The game's own copy of the lore (docs/lore/in-the-game.json) is what the site's reader reads in the docs today. After a change of docs/lore/, docs/LORE_TIMELINE.md or the worlds' lists, it is made again by
// `npx vitest run --project scripts scripts/loreInGame.test.mjs -u`, and committed with them.
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { gameLore, lines } from '../lore/game.js';
import { loreOf } from '../server/src/lore.ts';

const FILE = fileURLToPath(new URL('../docs/lore/in-the-game.json', import.meta.url));

it('has the game\'s lore as the docs have it', async () => {
  const text = gameLore(loreOf());
  const read = JSON.parse(text);
  expect(read.entries.length).toBeGreaterThan(1000);
  expect(Object.keys(read.map).filter((id) => !read.entries.some((e) => e.id === id))).toEqual([]);
  await expect(text).toMatchFileSnapshot(FILE);
});

it('draws an icon as SVG does', () => {
  expect(lines('M1 2h3v-1l2 .5z')).toEqual([[1, 2, 4, 2, 4, 1, 6, 1.5, 1, 2]]);
  // (A ring all but closed, its own way round: 3 wide about 3 under its first point.)
  const [ring] = lines('M12 9a3 3 0 1 0 .01 0');
  for (let i = 0; i < ring.length; i += 2) expect(Math.hypot(ring[i] - 12, ring[i + 1] - 12)).toBeCloseTo(3, 1);
  expect(ring.length).toBeGreaterThan(40);
  expect(Math.max(...ring)).toBeGreaterThan(14.9);
});
