// The new light's views (docs/rust-plan/15-the-new-light/03-the-steps.md): the game's pictures of tools/today/light.views, all from one start with no window, its
// clock held, each begun as if alone (`--alike`), so that it is the same each time; how still each is; what each takes the card. Kept a folder a set, out of git:
// <view>.png, figures.json, which names the commit and the options each was taken by. One view again: its name after the folder. From rust/, in a turn (docs/WORKFLOW.md, 1), the game built in CARGO_TARGET_DIR (or its .exe
// told: --exe=...):
//   node tools/today/light.mjs take <folder> [view,view] [--new-light: any option of the game's own]
//   node tools/today/light.mjs time <folder> [view,view]      in a turn of --timing: nothing else open; into the same figures.json
//   node tools/today/light.mjs table <folder>                  the plan's table of figures
//   ... --list=suns       another list's views: suns.views
//   node tools/today/compare.mjs --sets <before> <after>       one set against another
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { apart, png } from './compare.mjs';

const RUST = resolve(import.meta.dirname, '../..');
/** The list of views asked for: `--list=suns` is suns.views (the suns' plan, rust-plan/19), taken with --clear; the new light's own if none is. */
const list = (rest) => join(import.meta.dirname, `${rest.find((a) => a.startsWith('--list='))?.slice(7) ?? 'light'}.views`);
const SIZE = [2560, 1440];
/** World 3000 at a moment of its own, the plan's window. */
const START = ['--world=3000', '--now=1765000000000', `--size=${SIZE.join('x')}`, '--alike'];
/** Frames timed, a view. */
const FRAMES = 120;

/** The list's views, or those named alone: each its name and its line. */
export function listed(text, names) {
  const lines = text.split(/\r?\n/).filter((l) => l.trim() && !l.startsWith('#'));
  const by = new Map(lines.map((l) => [l.split(/\s+/)[0], l]));
  for (const n of names ?? []) if (!by.has(n)) throw new Error(`no view ${n}: ${[...by.keys()].join(', ')}`);
  return (names ?? [...by.keys()]).map((n) => [n, by.get(n)]);
}
/** Four bytes a pixel, the lowest row first, as the card gives them: rows of three from the top. */
export function upright(raw, [w, h]) {
  const rgb = Buffer.alloc(3 * w * h);
  for (let y = 0; y < h; y++) for (let x = 0, to = 3 * w * y, from = 4 * w * (h - 1 - y); x < w; x++, to += 3, from += 4) [rgb[to], rgb[to + 1], rgb[to + 2]] = [raw[from], raw[from + 1], raw[from + 2]];
  return rgb;
}
/** A picture off the card, of the size all are taken at, with something in it (four sets were once told equal, all black: nothing had been drawn). */
export function sized(raw, name, [w, h] = SIZE) {
  if (raw.length !== 4 * w * h) throw new Error(`${name}: ${raw.length} bytes, not a picture of ${w} x ${h}`);
  if (raw.every((v, k) => k % 4 === 3 || v === raw[k % 4])) throw new Error(`${name}: one colour all over: nothing was drawn`);
  return raw;
}
/** The plan's table: a view, where and when it is (its line of the list), all its passes, the slowest four, how still. */
export function table({ views }, lines = new Map()) {
  const rows = Object.entries(views).map(([name, v]) => {
    const passes = Object.entries(v.passes ?? {}).sort((a, b) => b[1] - a[1]);
    const all = passes.reduce((n, p) => n + p[1], 0);
    const at = lines.get(name)?.trim().split(/\s+/).slice(1).join(' ');
    return `| ${name} | ${at ? `\`${at}\`` : ''} | ${passes.length ? all.toFixed(2) : ''} | ${passes.slice(0, 4).map(([p, ms]) => `${p} ${ms.toFixed(2)}`).join(', ')} | ${v.still ? `${v.still.mean.toFixed(3)}, ${v.still.worst}` : ''} |`;
  });
  return ['| View | Its place, hour, height, turn, and what else | The card, ms | Its slowest passes | Still: mean, worst |', '|---|---|---|---|---|', ...rows].join('\n');
}

function gone(what, folder, rest) {
  const to = resolve(folder);
  const names = rest.find((a) => !a.startsWith('--'))?.split(',');
  const exe = rest.find((a) => a.startsWith('--exe='))?.slice(6) ?? join(process.env.CARGO_TARGET_DIR ?? join(RUST, 'target'), 'live/desk.exe');
  const own = rest.filter((a) => a.startsWith('--') && !a.startsWith('--exe=') && !a.startsWith('--list='));
  const views = listed(readFileSync(list(rest), 'utf8'), names);
  mkdirSync(to, { recursive: true });
  writeFileSync(join(to, 'views.txt'), views.map((v) => v[1]).join('\n'));
  const timed = what === 'time' ? [`--time=${FRAMES}`] : [];
  // (Asked before the run: another commit may be made meanwhile. The game's own build is not asked: build first.)
  const by = [execFileSync('git', ['describe', '--always', '--dirty'], { cwd: RUST, encoding: 'utf8' }).trim(), ...own].join(' ');
  const run = spawnSync(resolve(exe), [...START, `--views=${join(to, 'views.txt')}`, `--shot=${join(to, 'v')}`, ...timed, ...own], { cwd: RUST, stdio: 'inherit' });
  if (run.status !== 0) throw new Error(`${exe} ended with ${run.status}`);
  const file = join(to, 'figures.json');
  const figures = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : { views: {} };
  for (const [name] of views) {
    const at = (end) => join(to, `v-${name}${end}`);
    // (Taken again by another build, or with other options: what was told of it before is of that one.)
    const told = figures.views[name]?.by === by ? figures.views[name] : { by };
    figures.views[name] = told;
    if (what === 'time') Object.assign(told, JSON.parse(readFileSync(at('.json'), 'utf8')));
    else {
      const [one, next] = ['.rgba', '.next.rgba'].map((e) => sized(readFileSync(at(e)), name));
      const { mean, most } = apart(one, next, SIZE[0]);
      told.still = { mean, worst: most };
      writeFileSync(join(to, `${name}.png`), png(...SIZE, upright(one, SIZE)));
    }
    for (const e of ['.rgba', '.next.rgba', '.json']) rmSync(at(e), { force: true });
  }
  // (In the list's own order, whichever was taken again last.)
  const order = listed(readFileSync(list(rest), 'utf8')).map((v) => v[0]);
  figures.views = Object.fromEntries(order.filter((n) => figures.views[n]).map((n) => [n, figures.views[n]]));
  writeFileSync(file, JSON.stringify(figures, null, 1));
}

if (process.argv[1] === import.meta.filename) {
  const [what, folder, ...rest] = process.argv.slice(2);
  if (what === 'table') console.log(table(JSON.parse(readFileSync(join(folder, 'figures.json'), 'utf8')), new Map(listed(readFileSync(list(rest), 'utf8')))));
  else if (folder && (what === 'take' || what === 'time')) gone(what, folder, rest);
  else throw new Error('take, time or table, and a folder: see the first lines of tools/today/light.mjs');
}
