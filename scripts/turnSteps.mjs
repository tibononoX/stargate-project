// The steps of what a turn runs (the owner, 2026-12-25: "to actually show the progression of the current thing being done in the turn instead of it being a simple
// timer", "mix both in one bar"): those its command and its scripts are to go through, by their words; and those it went through, which scripts/turnCap.ps1 sees by
// the programs that run and writes in `<ticket>.steps` beside the turns. The owner's overview draws the bar by them (rust/overview/src/read/steps.rs).
import { existsSync, readFileSync, readdirSync, rmSync, statSync } from 'node:fs';
import path from 'node:path';

/** More is no plan: a loop, or a tool's own long script. */
const MOST = 12;
const OF = [
  [/\bcargo(?:\.exe)?\s+(?:\+\S+\s+)?(?:clippy|check|c)\b/g, ['check']],
  [/\bcargo(?:\.exe)?\s+(?:\+\S+\s+)?(?:build|b|run|r)\b/g, ['build']],
  [/\bcargo(?:\.exe)?\s+(?:\+\S+\s+)?(?:test|t|bench)\b/g, ['build', 'test']],
  [/\brustTests\.mjs["']?[ \t]+(?![^\n;|&]*--list)[\w-]/g, ['build', 'test']],
  [/\bvitest\b/g, ['test']],
  [/\bdrive\.mjs\b[^\n]*--build\b[^\n]*--do=|\bdrive\.mjs\b[^\n]*--do=[^\n]*--build\b/g, ['build', 'game']],
  [/\bdrive\.mjs\b[^\n]*--open|\b(?:desk|ascended)[\w-]*\.exe/g, ['game']],
];

/** Those told by the text of a command and its scripts, in order: "check", "build", "test", "game", two alike in a row being one; undefined, none is told. */
export function plan(text) {
  const lines = text.split('\n').filter((l) => !/^\s*(#|\/\/)/.test(l)).join('\n');
  const all = OF.flatMap(([what, kinds]) => [...lines.matchAll(what)].map((m) => ({ at: m.index, kinds }))).sort((a, b) => a.at - b.at);
  const out = all.flatMap((o) => o.kinds).filter((k, i, a) => k !== a[i - 1]);
  return out.length && out.length <= MOST ? out : undefined;
}

/** The turns' script sees a program some seconds after it began. */
const LATE_MS = 5000;

/** Those a turn begun at `began` went through, for those done, its files taken away. In each, `loads`: [when it was over, how long it took, its shaders' part of it], ms, for each
 *  start of the game or the editor that said so (rust/desk/src/loading.rs, `Load::over`; docs/workflow/11, W7). */
export function gone(dir, id, began = 0) {
  const taken = (end) => {
    const file = path.join(dir, `${id}.${end}`);
    const text = existsSync(file) ? readFileSync(file, 'utf8') : '';
    rmSync(file, { force: true });
    return text;
  };
  const read = (text) => {
    try {
      return JSON.parse(text);
    } catch {
      return undefined;
    }
  };
  const all = read(taken('steps'))?.steps ?? [];
  taken('tests');
  const loads = taken('loaded').split('\n').map(read).filter((l) => l?.took >= 0);
  const steps = all.length || !loads.length ? all : [{ kind: 'game', from: 0, marks: [] }];
  for (const { at, took, shaders } of loads) {
    const over = at - began;
    const step = steps.findLast((s) => /^(game|test)$/.test(s.kind) && s.from <= over + LATE_MS) ?? steps.findLast((s) => s.from <= over) ?? steps[0];
    (step.loads ??= []).push([over, took, ...(shaders === undefined ? [] : [shaders])]);
  }
  return steps.length ? steps : undefined;
}

/** What a turn that was ended from outside left behind. */
export function swept(dir, now, day = 24 * 3600_000) {
  for (const f of readdirSync(dir).filter((f) => /\.(steps(\.new)?|loaded|tests)$/.test(f))) {
    const file = path.join(dir, f);
    if (now - (statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? now) > day) rmSync(file, { force: true });
  }
}
