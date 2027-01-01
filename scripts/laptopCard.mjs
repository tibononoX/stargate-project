// What each test program takes of the laptop's graphics card, four GB, so that two light ones are there at once (the owner, 2027-01-01: "I find the laptop often not being used that much lately", "Build all three":
// of 36 hours its second place stood empty for seven, one that draws being there and all that waited drawing too; docs/workflow/16-the-laptop.md). Measured there as each runs (`carded` of scripts/laptopThere.mjs),
// told back in a line of what it says, and kept beside the turns.
import { appendFileSync, existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';

/** MB that those there at once may take together: Windows gives some 3,300 of its 4,096. */
export const CARD_MB = 3000;
/** What is written of one that failed with another beside it: alone, until it has been measured so again so many times as are looked at. */
const ALL_MB = 4096;
const LAST = 5;
const file = (dir) => path.join(dir, 'laptop-card.jsonl');
const SAID = /^\[laptop\] graphics memory, MB: (.*)$/m;
const SHARED = /^\[laptop\] graphics card shared$/m;

/** Keeps what a run of `crate` there told of its card, `said`; `failed`, its programs that did not pass. */
export function keepCard(dir, crate, said, failed = []) {
  const most = [...(SAID.exec(said)?.[1] ?? '').matchAll(/([\w-]+)=(\d+)/g)].map((m) => [m[1], Number(m[2])]);
  const all = SHARED.test(said) ? failed.map((unit) => [unit, ALL_MB]) : most.filter(([unit]) => !failed.includes(unit));
  for (const [unit, mb] of all) appendFileSync(file(dir), `${JSON.stringify({ at: Date.now(), unit: `${crate}:${unit}`, mb })}\n`);
}

/** What is known: `mb` of a program, `crate:unit`, the most of its last five and a tenth over, without end where it was never measured; `units` of a crate of the checkout `root`, those of its tests' folder. */
export function cards(dir, root) {
  const all = new Map();
  for (const l of existsSync(file(dir)) ? readFileSync(file(dir), 'utf8').split('\n').filter(Boolean) : []) {
    try { const { unit, mb } = JSON.parse(l); all.set(unit, [...(all.get(unit) ?? []), mb].slice(-LAST)); } catch { /* cut off as it was written */ }
  }
  return {
    mb: (unit) => (all.has(unit) ? Math.round(Math.max(...all.get(unit)) * 1.1) : Infinity),
    units: (crate) => {
      const at = root && path.join(root, 'rust', crate, 'tests');
      if (!at || !existsSync(at)) return undefined;
      return readdirSync(at, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? (existsSync(path.join(at, f.name, 'main.rs')) ? [f.name] : []) : f.name.endsWith('.rs') ? [f.name.slice(0, -3)] : []));
    },
  };
}

/** Whether two jobs, by their turns, fit its card together. */
export const fit = (a, b) => !a.draws || !b.draws || (a.card ?? Infinity) + (b.card ?? Infinity) <= CARD_MB;
