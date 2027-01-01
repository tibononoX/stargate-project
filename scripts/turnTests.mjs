// How long a turn that runs the Rust game's tests should take, by the tests themselves (the owner, 2026-12-29: "Any new data we can use to improve our workflow, turn system and
// estimated times?", "Build it"): scripts/rustTests.mjs knows which programs it is to run and how long each took the last time. The turn asks it as it is asked for, and is told anew as each
// one ends. The 55 such turns that had ended well by then, played again: 51 within twice of it and 40 within one and a half, where by their sessions' words it was 38 and 25.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { needs } from './laptop.mjs';
import { cards } from './laptopCard.mjs';

/** Where nothing alike was seen yet, ms: a build, the game open. */
const NEW = { build: 70_000, game: 90_000 };
const LAST = 10;
/** Each crate is linked and started before its first test (tried on 48 of them, from nothing to 30 s: 10 to 20 are alike). */
const CRATE = 15_000;

const CALL = /\brustTests\.mjs["']?[ \t]+([^\n;|&<>()"']*)/g;
/** What the calls of the tests' script in a text ask for, together: crates and their programs, "long", "--all"; none of those that only list; what else is in it, `rest`, and what comes `after` the last of them. */
export function wanted(text) {
  const lines = text.split('\n').filter((l) => !/^\s*(#|\/\/)/.test(l)).join('\n');
  const calls = [...lines.matchAll(CALL)].map((m) => m[1].trim().split(/\s+/)).filter((c) => !c.includes('--list'));
  const words = calls.flat().filter((w) => /^[a-z]\w*(:[\w,-]+)?$/.test(w) || w === '--all' || w === '--again');
  return { calls: calls.length, words: [...new Set(words)], rest: lines.replace(CALL, ''), after: lines.split(CALL).at(-1) };
}

/** What they come to: `left`, ms of tests by their usual times, `there`, the same on the laptop, `crates`, how many are to be built for them; undefined, not known. */
export function foretold(words, root) {
  if (!words.some((w) => w !== '--all')) return undefined;
  try {
    const said = execFileSync(process.execPath, [path.join(import.meta.dirname, 'rustTests.mjs'), ...words, '--foretell'], { cwd: root, encoding: 'utf8', timeout: 15_000, stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true });
    const { left, crates, unsure, there = left } = JSON.parse(said);
    return !unsure && left >= 0 && crates >= 0 ? { left, crates, there } : undefined;
  } catch {
    return undefined;
  }
}

const middle = (of) => of.sort((a, b) => a - b)[Math.floor(of.length / 2)];
/** How long the steps of these kinds took in a turn, all together. */
const spent = (d, kinds) => (d.steps ?? []).reduce((sum, s, k, all) => sum + (kinds.includes(s.kind) ? (all[k + 1]?.from ?? d.ended - d.started) - s.from : 0), 0);
/** The same in a usual one: the middle one of its session's last, else of everybody's. */
function usual(done, who, kinds, otherwise, away) {
  // (What the laptop did says nothing of this computer, nor the other way round.)
  const all = done.filter((d) => d.code === 0 && !d.play && Boolean(d.away) === away).map((d) => ({ who: d.who, ms: spent(d, kinds) })).filter((d) => d.ms > 0);
  const own = all.filter((d) => d.who === who).slice(-LAST);
  return middle((own.length > 2 ? own : all.slice(-6 * LAST)).map((d) => d.ms)) ?? otherwise;
}

/** What goes round the tests, ms: the builds before them, and the times the game is opened by what else its scripts do (`rest`, the steps by `plan` of scripts/turnSteps.mjs); `away`, on the laptop. */
export function round(done, who, rest = [], away = false) {
  const games = rest.filter((k) => k === 'game').length;
  return { build: usual(done, who, ['build', 'check'], NEW.build, away), builds: rest.some((k) => k === 'build' || k === 'check'), games: games && games * usual(done, who, ['game'], NEW.game, false) };
}
const LEAST = 5000;
/** How long such a turn should take, ms. */
export const whole = (tests, about) => Math.round(Math.max(LEAST, tests.left + (tests.crates || about.builds ? about.build : 0) + CRATE * tests.crates + about.games));
/** The same as a turn is asked for, here and on the laptop (`there`, by what goes round them there); nothing, not known. */
export function first(tests, about, there, root) {
  const told = foretold(tests.words, root);
  return told ? { tested: whole(told, about), there: whole({ ...told, left: told.there }, there) } : {};
}
/** The same from what the tests' script last said, `at` that moment, `of` crates being those there were to build as it began. */
export const now = ({ at, left, crates, of }, about, started) => Math.round(Math.max(LEAST, at - started + left + (of ? (about.build * crates) / of : 0) + CRATE * crates + about.games));

const file = (dir, id) => path.join(dir, `${id}.tests`);
/** Said by the tests' script as it starts and as each program ends; the turn it runs in reads it. */
export function tell(dir, id, told) {
  if (id && existsSync(dir)) writeFileSync(file(dir, id), JSON.stringify(told));
}
function said(dir, id) {
  try {
    return JSON.parse(readFileSync(file(dir, id), 'utf8'));
  } catch {
    return undefined;
  }
}
export function heard(dir, id, told = said(dir, id)) {
  return told && !told.unsure && told.at > 0 && told.left >= 0 ? told : undefined;
}

const LOOK_MS = 2000;
/** While the turn `me` runs, its ticket goes by what its tests say, written as they do; what ends that. For one call of the script alone: the first of two knows nothing of the second. */
export function follow(dir, me, about, write, every = LOOK_MS) {
  let last = 0;
  const look = () => {
    const all = said(dir, me.id);
    if (!all || all.at === last) return;
    last = all.at;
    // (On the laptop: once what kept its other place shut is over, another may go beside; `rest`, what else is in the job.)
    if (all.needs && me.far) {
      const more = needs([], about.rest, cards(dir, me.root));
      for (const k of ['big', 'draws']) me[k] = (me[k] && (all.needs[k] || more[k])) || undefined;
      // (Without end, it is null in a file.)
      const mb = me.draws ? Math.max(all.needs.card ?? Infinity, more.card) : Infinity;
      me.card = Number.isFinite(mb) ? mb : undefined;
      write();
    }
    const told = heard(dir, me.id, all);
    if (!told) return;
    const lasts = now(told, about, me.started);
    me.tested ??= lasts;
    // (Where it builds or opens the game after them, no less than was foretold: that is still to come as they end.)
    me.lasts = about.later ? Math.max(lasts, me.tested) : lasts;
    write();
  };
  const looks = setInterval(look, every); // Not an animation: a script's own look.
  return () => clearInterval(looks);
}
