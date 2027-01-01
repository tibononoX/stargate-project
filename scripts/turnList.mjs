// Whether a list of orders for a driven copy of the game is understood, read before its job takes its place in line (the night of 2026-12-31: five copies and more were lost after half an hour of
// waiting, each to one wrong order). tools/drive.mjs reads it too, but only once its turn has come. Read here by a build that is there already (`--reads`: no game, a second). Words alone: a
// planet, a plant or a seat that is not in the game passes, and fails there (rust/docs/recipes/driving-an-open-copy.md).
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/** The lists a job's words give to `drive.mjs`, each with the program to read it by: the one it opens, or the last one built of what it builds. One named by a shell's variable is not known. */
export function lists(text, target = process.env.CARGO_TARGET_DIR) {
  return [...text.matchAll(/\bdrive\.mjs\b([^\n;|&]*)/g)].flatMap(([, said]) => {
    const named = (what) => /^(["']?)(.*)\1$/.exec(new RegExp(`--${what}=("[^"]*"|'[^']*'|\\S+)`).exec(said)?.[1] ?? '')[2];
    const build = /\s--build(\s|$)/.test(said) ? 'desk' : named('build');
    const exe = named('open') || (build && target && path.join(target, 'live', `${build}${process.platform === 'win32' ? '.exe' : ''}`));
    const list = named('do');
    return list && !/\$/.test(list + exe) ? [{ list, exe, built: Boolean(build), said }] : [];
  });
}

const PICTURES = /^\s*(?:look|film|shot)\s+("[^"]*"|\S+)/i;
const SHOWS = /\bshows((?:\s+"[^"]+")+)/i;
/** The pictures a list takes, each with what it must show, as its line says: `look surf.png "a beach" at 13 # shows "the sea" "sand"` (none said: empty). */
export const pictures = (all) => all.split(/\r?\n/).flatMap((line) => {
  const file = PICTURES.exec(line)?.[1].replaceAll('"', '');
  return file ? [{ file, line: line.trim(), shows: [...(SHOWS.exec(line)?.[1] ?? '').matchAll(/"([^"]+)"/g)].map((m) => m[1]) }] : [];
});

/** What a list leaves to chance, though every order of it is understood: a picture that does not say what it must show, or is taken at no hour asked for (night as well as day), or on no world named. `said`: the
 *  words it is opened with. (The owner, 2027-01-01: "the view wasn't showing what it was supposed to show. This needs to be prevented". Of some 35 such runs in three days a quarter were at night, a quarter
 *  turned the wrong way, a quarter at a place that had nothing of the kind.) */
export function vague(all, said = '') {
  const lines = all.split(/\r?\n/).map((l) => l.trim()).filter((l) => l && !l.startsWith('#'));
  const taken = pictures(all);
  if (!taken.length) return undefined;
  const wrong = taken.filter((p) => !p.shows.length).map((p) => `${p.line.slice(0, 120)}\n    what must it show? ... # shows "the sea" "sand"`);
  // (The editor's pictures are of its own window, its models: no hour, no world.)
  if (!/--build=ascended|ascended[\w.-]*\.exe/.test(said)) {
    const bare = (l) => l.replace(/#.*$/, '');
    const timed = (l) => /^hour\b/i.test(l) || /^(?:look|film)\b.*\b(?:at|hours)\s+[\d.]/i.test(bare(l)) || /^(?:look|film)\b.*\bnow\b/i.test(bare(l)) || /^spot\b.*\st\d/i.test(l);
    const first = lines.findIndex((l) => PICTURES.test(l));
    if (!/--(?:hour|now|time|spot|from-report|from-run)=/.test(said) && !lines.slice(0, first + 1).some(timed)) wrong.push(`${lines[first].slice(0, 120)}\n    at what hour? "hour 13" before it, or "at 13" in it`);
    const placed = (l) => /^(?:world|spot|go|dial)\b/i.test(l) || /^look\b.*"\s*\d+\s/i.test(l);
    if (!/--(?:world|spot|from-report|from-run|resume|before)\b|\$/.test(said) && !lines.slice(0, first + 1).some(placed)) wrong.push('on what world? --world=3000, or "world 3000" first in the list');
  }
  return wrong.length ? wrong.join('\n') : undefined;
}

const reads = (exe, list, cwd) => spawnSync(exe, [`--reads=${list}`], { cwd, encoding: 'utf8', timeout: 20_000, windowsHide: true }).stdout ?? '';

/** What is wrong with a job's lists, as it is said to whoever asks; undefined: nothing, or it can't be told (no build yet, a list not written yet). `cwd`: where the job is asked from. */
export async function wrongLists(text, { cwd = process.cwd(), target, says = reads } = {}) {
  for (const { list, exe, built, said } of lists(text, target)) {
    const [file, by] = [list, exe || '.'].map((f) => path.resolve(cwd, f));
    if (!existsSync(file)) continue;
    // (Pictures of before kept already are found again by the very lines that took them.)
    const of = /^\s*("[^"]*"|\S+)/.exec(said)?.[1].replaceAll('"', '');
    const less = /--before=/.test(said) && of && existsSync(path.resolve(cwd, of, 'before')) ? undefined : vague(readFileSync(file, 'utf8'), said);
    if (less) return `NOT RUN, and no place taken in line: ${list} leaves to chance what its pictures show (docs/workflow/18-a-job-described.md):\n${less}`;
    if (!exe || !existsSync(by)) continue;
    const at = mkdtempSync(path.join(os.tmpdir(), 'list-'));
    try {
      // (`do "boarding"` is the driver's own: that list's orders put in its place, by the driver of the folder asked from.)
      let all = readFileSync(file, 'utf8');
      const driver = path.join(cwd, 'tools', 'drive.mjs');
      if (/^\s*do\s/im.test(all)) {
        if (!existsSync(driver)) continue;
        all = (await import(pathToFileURL(driver).href)).whole_of(all.split(/\r?\n/)).join('\n');
      }
      const whole = path.join(at, 'list.txt');
      writeFileSync(whole, all);
      const answer = says(by, whole, cwd);
      // (A build older than that option says something else: nothing is known.)
      if (answer.startsWith('not all')) {
        const old = built ? `\n(Read by the build of ${statSync(by).mtime.toLocaleString('en-GB')}: if the order is newer than it, ask again with --unchecked.)` : '';
        return `NOT RUN, and no place taken in line: ${list}, ${answer.trim()}${old}`;
      }
    } catch (e) {
      return `NOT RUN, and no place taken in line: ${list}: ${e.message}`;
    } finally {
      rmSync(at, { recursive: true, force: true });
    }
  }
  return undefined;
}

/** What is to be looked for in a job's pictures once it has run, a line each, by what its lists say they must show; empty: nothing was said. */
export function toSee(text, cwd = process.cwd()) {
  return lists(text).flatMap(({ list }) => {
    const file = path.resolve(cwd, list);
    return existsSync(file) ? pictures(readFileSync(file, 'utf8')).filter((p) => p.shows.length).map((p) => `  ${p.file}: ${p.shows.join(', ')}`) : [];
  });
}
