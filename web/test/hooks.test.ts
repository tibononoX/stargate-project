// React's rule: a component calls the same hooks on every render. PlanetScene returns early on a planet without
// a landscape (Earth's SGC); a hook after that return broke the page on crossing from Earth to another planet
// (React error 310, a blank screen). No linter in the stack checks this, so this test reads the source.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

/** The body of `export function name(` up to its closing brace at the start of a line. */
function body(file: string, name: string): string {
  const src = readFileSync(new URL(`../src/features/${file}`, import.meta.url), 'utf8');
  const start = src.indexOf(`export function ${name}(`);
  expect(start, name).toBeGreaterThan(-1);
  const end = src.indexOf('\n}\n', start);
  return src.slice(start, end);
}

describe('hooks before early returns', () => {
  it.each([
    ['PlanetScene.tsx', 'PlanetScene'],
    ['Dhd.tsx', 'Dhd'],
    ['GatePage.tsx', 'GatePage'],
  ])('%s: no hook after the first early return', (file, name) => {
    const code = body(file, name);
    const early = code.search(/\n {2}if \([^\n]*\) return null;/);
    if (early === -1) return;
    const after = code.slice(early);
    expect(after.match(/\buse[A-Z]\w*\(/g) ?? []).toEqual([]);
  });
});
