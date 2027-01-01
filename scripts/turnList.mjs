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
    return list && exe && !/\$/.test(list + exe) ? [{ list, exe, built: Boolean(build) }] : [];
  });
}

const reads = (exe, list, cwd) => spawnSync(exe, [`--reads=${list}`], { cwd, encoding: 'utf8', timeout: 20_000, windowsHide: true }).stdout ?? '';

/** What is wrong with a job's lists, as it is said to whoever asks; undefined: nothing, or it can't be told (no build yet, a list not written yet). `cwd`: where the job is asked from. */
export async function wrongLists(text, { cwd = process.cwd(), target, says = reads } = {}) {
  for (const { list, exe, built } of lists(text, target)) {
    const [file, by] = [list, exe].map((f) => path.resolve(cwd, f));
    if (!existsSync(file) || !existsSync(by)) continue;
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
      const said = says(by, whole, cwd);
      // (A build older than that option says something else: nothing is known.)
      if (said.startsWith('not all')) {
        const old = built ? `\n(Read by the build of ${statSync(by).mtime.toLocaleString('en-GB')}: if the order is newer than it, ask again with --unchecked.)` : '';
        return `NOT RUN, and no place taken in line: ${list}, ${said.trim()}${old}`;
      }
    } catch (e) {
      return `NOT RUN, and no place taken in line: ${list}: ${e.message}`;
    } finally {
      rmSync(at, { recursive: true, force: true });
    }
  }
  return undefined;
}
