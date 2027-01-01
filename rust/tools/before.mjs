// The pictures of the game of before kept from one run to the next (tools/drive.mjs, `--before`; docs/ascended-editor-plan/13-driving-better.md, DG13): in `<folder>/before`, beside
// them, `kept.json` says which program took them, opened how, by which clock, and by which orders each. The old game is opened again only for what is not there.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';

/** What the program says of each order of a list (`--reads`, desk/src/driven/apart.rs). */
export const facts = (said) => [...(said ?? '').matchAll(/^order (\{.*\})\r?$/gm)].map((m) => JSON.parse(m[1]));

/** A list cut where it begins anew, each stretch with the lines before it that it hangs on: `{ context, lines, pictures, all }`; `all`: it hangs on every line before it.
 *  One hangs on none but the world it is on and what lasts (the weather) where it puts the eye itself, no hand has done anything before it, and the hour is its own or the clock's. */
export function stretches(orders) {
  const out = [];
  const [before, lasting] = [[], []];
  let [world, sets, touched] = [null, false, false];
  for (let k = 0; k < orders.length; ) {
    let end = k + 1;
    while (end < orders.length && !orders[end].anew) end++;
    const own = orders.slice(k, end);
    const first = own[0];
    const alone = k === 0 || (first.places && !touched && (first.timed || !sets) && !own.some((o) => o.gathers));
    const on = k > 0 && !first.on && world ? [`world ${world}`] : [];
    out.push({ all: !alone, context: alone ? [...lasting, ...on] : [...before], lines: own.map((o) => o.line), pictures: own.flatMap((o) => o.picture ?? []) });
    for (const o of own) {
      before.push(o.line);
      if (o.lasts) lasting.push(o.line);
      if (o.on) world = o.on;
      sets ||= o.sets;
      touched ||= !o.still;
    }
    k = end;
  }
  return out;
}
const key = (s) => JSON.stringify([s.context, s.lines]);

/** The orders that take the pictures of those `missing` (of `all`), in their order: all before it with one that hangs on it. */
export function takes(all, missing) {
  const far = all.findLastIndex((s) => s.all && missing.includes(s));
  return [...all.slice(0, far + 1).flatMap((s) => s.lines), ...all.slice(far + 1).filter((s) => missing.includes(s)).flatMap((s) => [...s.context, ...s.lines])];
}

/** What is in a program, or none if it is gone. */
export const sum = (exe) => (existsSync(exe) ? createHash('sha256').update(readFileSync(exe)).digest('hex').slice(0, 16) : null);

const FILE = 'kept.json';
/** A picture that program did not give after so many tries is one it cannot take. (Once is no proof: a world's ground is now and then never read, and comes the next time.) */
const TRIES = 2;
/** What is kept in a folder: none, or not to be read, nothing. */
export function read(folder) {
  try {
    return JSON.parse(readFileSync(path.join(folder, FILE), 'utf8'));
  } catch {
    return null;
  }
}
/** Which stretches are not there, for that program, those options, that clock; `why`, where all that was kept is of no use any more. */
export function lacks(folder, kept, all, { exe, sum, options, now }) {
  // (Only what makes a picture is taken; a list of none is done whole, for what it says.)
  const shown = all.filter((s) => s.pictures.length);
  if (!shown.length) return { missing: all };
  const another = (what) => ({ missing: shown, why: `those kept are from ${what}` });
  if (!kept) return { missing: shown };
  // (Gone, it is the one they are from by its name.)
  if (sum ? kept.sum !== sum : kept.exe !== exe) return another(`another program (${kept.exe}, ${kept.sum})`);
  if (JSON.stringify(kept.options) !== JSON.stringify(options)) return another(`one opened otherwise (${kept.options.join(' ') || 'no options'})`);
  if (kept.now !== now) return another(`another clock (${kept.now})`);
  const there = new Map(kept.taken.map((t) => [t.key, t]));
  return { missing: shown.filter((s) => {
    const t = there.get(key(s));
    return !t?.pictures.every((p) => (t.tries >= TRIES && t.never.includes(p)) || existsSync(path.join(folder, p)));
  }) };
}
/** Their pictures gone before they are taken, so that none of an older run is taken for one of this. */
export function clears(folder, some) {
  for (const p of some.flatMap((s) => s.pictures)) rmSync(path.join(folder, p), { force: true });
}
/** Written down once taken. `whole`: the list came to its end, so that a picture that is not there was tried for. */
export function keeps(folder, kept, some, { exe, sum, options, now }, { whole, day }) {
  const same = kept && kept.sum === sum && kept.now === now && JSON.stringify(kept.options) === JSON.stringify(options);
  const names = new Set(some.flatMap((s) => s.pictures));
  const taken = (same ? kept.taken : []).filter((t) => !t.pictures.some((p) => names.has(p)) && !some.some((s) => key(s) === t.key));
  const tried = (s) => (same && kept.taken.find((t) => t.key === key(s))?.tries) || 0;
  for (const s of some) {
    const never = s.pictures.filter((p) => !existsSync(path.join(folder, p)));
    if (whole || !never.length) taken.push({ key: key(s), pictures: s.pictures, never, tries: tried(s) + 1, day });
  }
  writeFileSync(path.join(folder, FILE), JSON.stringify({ exe, sum, options, now, taken }, null, 1));
}
