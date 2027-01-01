// The way of working of docs/WORKFLOW.md given to every Claude session on this repository, whatever its branch holds (the owner, 2026-12-23: "every
// session needs to be included in our workflow by default"). Claude Code runs it by itself, from this user's own settings (~/.claude/settings.json,
// "hooks"), as most branches were made before these rules; elsewhere than in this repository it does nothing.
//   SessionStart   the rules in short, as a session starts, goes on or was summed up
//   PreToolUse     a build, a test run or a run of pictures outside a turn is refused, with the command to run in its place; a branch that lacks
//                  what was merged since is told so, once each time the trunk moves ("before starting each steps so they're always up to date");
//                  and, as it commits or hands over, what is too long in the list of what is in the game, if its branch changed it; a file read by
//                  hundreds of lines has an outline: said once a file; and with the first command after a summing up, the outlines of what was in
//                  hand (docs/workflow/12-reading-less.md). A wait by hand is refused, and a third answer in a row that only looks is spoken of
//                  (docs/workflow/17-nothing-done-twice.md, ND4 and ND5)
//   Stop           commits left on a branch and told to nobody are told to the session that merges, by a note, once they are finished as far as can
//                  be seen (the owner, 2026-12-23, of the notes for unfinished work: "Stop those notes"); and the docs are held against their
//                  check (docsCheck.mjs), once each time the trunk has moved: what is wrong goes in a note to the docs' session
// A guard against forgetting, not a lock: a script of a session's own is not read. Whatever goes wrong in here, the session goes on as without it.
import { execFileSync } from 'node:child_process';
import { appendFileSync, closeSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, readSync, rmSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

// (Without it, or with one older than its list, all the rest of this goes on.)
const { GAME, gameList } = await import('./docsCheck.mjs').catch(() => ({}));

/** The session that merges, and the one the owner talks to, by their short names. */
const MERGER = 'merging';
const MAIN = 'stargate-game';
/** The one that keeps the docs in order. */
const DOCS = 'doc';
const TRUNK = 'rust-conversion';
/** Branches that are nobody's own piece. */
const SHARED = [TRUNK, 'rebuild', 'main', 'dev', 'HEAD'];

/** The commands of a shell line, apart: cut where the shell cuts, never inside quotes; what a here-document or here-string holds is left out. `piped`: one that
 *  reads what the one before it says begins with "| ". */
export function commands(line, piped = false) {
  const text = line
    .replace(/@(['"])\r?\n[\s\S]*?\r?\n\1@/g, "''")
    .replace(/<<-?\s*(['"]?)([A-Za-z_]\w*)\1([^\n]*)\n[\s\S]*?\n[ \t]*\2(?=\r?\n|$|\))/g, '$3');
  const out = [];
  let now = '';
  let quote = '';
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quote) {
      now += c;
      if (c === '\\' && quote === '"' && /["\\$`]/.test(text[i + 1] ?? '')) now += text[++i];
      else if (c === quote) quote = '';
    } else if (c === "'" || c === '"') {
      quote = c;
      now += c;
    } else if (/[\n;|&()]/.test(c) && !(c === '&' && /[<>]$/.test(now))) {
      out.push(now);
      now = piped && c === '|' && text[i + 1] !== '|' && text[i - 1] !== '|' ? '| ' : '';
    } else if (c === '\\' && /\r?\n/.test(text.slice(i + 1, i + 3))) {
      now += ' ';
      i += text[i + 1] === '\r' ? 2 : 1;
    } else now += c;
  }
  out.push(now);
  return out.map((s) => s.trim()).filter((s) => s && s !== '|' && !s.startsWith('#'));
}

/** A command's words, their quotes taken off. */
const words = (command) => (command.match(/(?:"(?:\\.|[^"\\])*"|'[^']*'|[^\s"'])+/g) ?? []).map((w) => w.replace(/"((?:\\.|[^"\\])*)"|'([^']*)'/g, (_, a, b) => a ?? b));

const CARGO = /^(build|b|test|t|run|r|check|c|clippy|bench|doc|rustc|rustdoc|nextest|install)$/;
const RUNS = /^(check|build|test|bench|typecheck|shots?|drive)\b/;

/** What is heavy in a shell line and has no turn, as it was typed, or undefined. */
export function heavy(line) {
  if (/\bNO_TURN\s*=\s*\S/.test(line)) return undefined;
  for (const command of commands(line)) {
    let w = words(command);
    // (What stands before a command: a shell's own word, a variable set for it, what times or limits it.)
    for (;;) {
      if (/^(time|nohup|exec|command|env|do|then|else|if|while|until|!|\{|start|start-process|-filepath)$/i.test(w[0] ?? '') || /^[A-Za-z_]\w*=/.test(w[0] ?? '')) w = w.slice(1);
      else if (w[0] === 'timeout') {
        w = w.slice(1);
        while (/^-/.test(w[0] ?? '')) w = w.slice(/^-[ks]$/.test(w[0]) ? 2 : 1);
        w = w.slice(1);
      } else break;
    }
    if (!w.length) continue;
    const name = path.basename(w[0].replaceAll('\\', '/')).replace(/\.(exe|cmd|bat)$/i, '').toLowerCase();
    const rest = w.slice(1);
    if (name === 'node' && rest.some((x) => /(^|[\\/])turn\.mjs$/.test(x))) continue;
    if (/^(bash|sh|zsh|powershell|pwsh|cmd)$/.test(name)) {
      const at = rest.findIndex((x) => /^(-l?i?c|-command|\/c)$/i.test(x));
      const inner = at >= 0 && heavy(name === 'cmd' || /^p/.test(name) ? rest.slice(at + 1).join(' ') : (rest[at + 1] ?? ''));
      if (inner) return inner;
      continue;
    }
    const plain = rest.filter((x, i) => !/^[-+]/.test(x) && !/^(--config|-C|--color|-w|--workspace|--prefix)$/.test(rest[i - 1] ?? ''));
    const isHeavy =
      name === 'cargo' ? CARGO.test(plain[0] ?? '') && !rest.includes('--help')
      : /^(npm|pnpm|yarn)$/.test(name) ? plain[0] === 'test' || plain[0] === 't' || (/^run(-script)?$/.test(plain[0] ?? '') && RUNS.test(plain[1] ?? ''))
      : /^(npx|vitest|vite|node)$/.test(name) ? [w[0], ...rest].some((x) => /(^|[\\/])vitest(\.mjs)?$/.test(x)) || (/^(npx|vite)$/.test(name) && [w[0], ...plain].join(' ').includes('vite build')) || (name === 'node' && (rest[0] === '--test' || (rest.some((x) => /(^|[\\/])drive\.mjs$/.test(x)) && rest.some((x) => x.startsWith('--open=')))))
      // (Any run of the game or of the editor, opened to be played with too: it holds a turn until it is closed.)
      : /^(desk|ascended|stargate 3d dev)/.test(name) && !rest.includes('--help');
    if (isHeavy) return command.length > 160 ? `${command.slice(0, 157)}...` : command;
  }
  return undefined;
}

/** What a command begins with, past a shell's own words, the variables set for it and what times it. */
const begins = (command) => words(command.replace(/^(?:(?:\| |do|then|else|if|while|until|!|\{|time|command|exec)\s+|[A-Za-z_]\w*=\S*\s+)+/, ''));
/** A sleep of so many seconds is a wait. */
const WAIT = 15;
const UNIT = { s: 1, m: 60, h: 3600, d: 86_400 };
/** The wait by hand in a shell line, as it was typed, or undefined: a sleep of WAIT seconds or more, or a loop round any. Not what drives an open copy, nor asks a server just started. */
export function waitsByHand(line) {
  if (/\bNO_TURN\s*=\s*\S/.test(line)) return undefined;
  const all = commands(line);
  if (all.some((c) => /\bdrive\.mjs\b|\blocalhost\b|\b127\.0\.0\.1\b/.test(c))) return undefined;
  let loops = 0;
  for (const command of all) {
    if (/^(while|until|for|foreach)\b/i.test(command)) loops++;
    const w = begins(command);
    if (/^(bash|sh)$/.test(w[0] ?? '') && /^-l?c$/.test(w[1] ?? '')) {
      const inner = waitsByHand(w[2] ?? '');
      if (inner) return inner;
    }
    const slept = /^sleep$/.test(w[0] ?? '') ? w.slice(1).reduce((s, x) => { const m = /^([\d.]+)([smhd]?)$/.exec(x); return s + (m ? m[1] * (UNIT[m[2]] ?? 1) : 0); }, 0)
      : /^start-sleep$/i.test(w[0] ?? '') ? Number(w.find((x) => /^[\d.]+$/.test(x)) ?? 0) / (w.some((x) => /^-m/i.test(x)) ? 1000 : 1)
      : undefined;
    if (slept !== undefined && (loops || slept >= WAIT)) return command.slice(0, 160);
    if (/^(done|\})/.test(command)) loops = Math.max(0, loops - 1);
  }
  return undefined;
}
const WAITED = (command) => `Not run: a wait by hand, "${command}". Your job tells you as it ends: go on with the next piece, or end your turn. What must be waited for otherwise goes in the background (run_in_background).`;

const LOOKS = /^(cd|grep|rg|cat|head|tail|nl|ls|wc|find|sort|uniq|cut|tr|awk|echo|printf|stat|file|tree|pwd|true|sed|git|node)$/;
const GIT_LOOKS = /^(log|show|diff|status|grep|blame|ls-files|ls-tree|rev-parse|rev-list|branch|cat-file)$/;
/** Whether a shell line only looks: at files, or at what git has. */
export function onlyLooks(line) {
  const all = commands(line, true);
  return all.length > 0 && all.every((command) => {
    if (/(^|[^2&=-])>(?!\s*(&|\/dev\/null))/.test(command.replace(/"[^"]*"|'[^']*'/g, ''))) return false;
    const w = begins(command);
    if (!w.length || /^(for|done|fi)$/.test(w[0])) return true;
    if (!LOOKS.test(w[0])) return false;
    if (w[0] === 'sed') return !w.some((x) => /^-[a-z]*i/.test(x));
    if (w[0] === 'find') return !w.some((x) => /^-(delete|exec)/.test(x));
    if (w[0] === 'git') return GIT_LOOKS.test(w.slice(1).filter((x, i, a) => !x.startsWith('-') && a[i - 1] !== '-C')[0] ?? '');
    return w[0] !== 'node' || /(^|[\\/])piece\.mjs$/.test(w[1] ?? '');
  });
}
/** How many answers in a row, the last ones of a conversation's record, only looked: each may ask for several things at once, and is written a line a thing. */
export function looksInARow(lines) {
  const answers = [];
  for (const l of lines) {
    if (l.isSidechain) continue;
    const content = l.message?.content;
    if (l.type === 'user' && !(Array.isArray(content) && content.some((c) => c.type === 'tool_result'))) answers.push({ looks: false });
    if (l.type !== 'assistant' || !Array.isArray(content)) continue;
    const asks = content.filter((c) => c.type === 'tool_use');
    if (!asks.length) continue;
    const looks = asks.every((c) => /^(Read|Grep|Glob)$/.test(c.name) || (c.name === 'Bash' && onlyLooks(String(c.input?.command ?? ''))));
    const same = answers.find((a) => a.id && a.id === l.message.id);
    if (same) same.looks &&= looks; else answers.push({ id: l.message.id, looks });
  }
  const till = answers.findLastIndex((a) => !a.looks);
  return answers.length - 1 - till;
}
const TAIL = 400_000;
/** Said at the third such answer in a row, once between two summings up; it refuses nothing. */
export function looksTold(mark, line, record) {
  if (!record || !onlyLooks(line) || (existsSync(mark) && readFileSync(mark, 'utf8').split('\n').includes('looks'))) return undefined;
  const size = statSync(record, { throwIfNoEntry: false })?.size;
  if (!size) return undefined;
  const last = Buffer.alloc(Math.min(size, TAIL));
  const file = openSync(record, 'r');
  try { readSync(file, last, 0, last.length, size - last.length); } finally { closeSync(file); }
  const lines = last.toString('utf8').split('\n').flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } });
  if (looksInARow(lines) < 3) return undefined;
  mkdirSync(path.dirname(mark), { recursive: true });
  appendFileSync(mark, 'looks\n');
  return 'The third answer in a row that only looks: each reads the whole conversation again. Ask for all you still need in one answer. (Said once.)';
}

/** Over so many lines of one file at once, its outline is spoken of. */
const WIDE = 250;
const CODE_FILE = /\.(rs|wgsl|tsx?|mjs)$/i;
/** The files of code a shell line reads over WIDE lines of at once (cat, sed -n, head, tail, with nothing after them that picks among the lines): `{ file, lines }`
 *  each, the file by its full path. */
export function wideReads(line, cwd) {
  if (!/\b(cat|sed|head|tail|nl)\b/.test(line)) return [];
  const all = commands(line, true);
  const out = [];
  let at = cwd;
  const full = (f) => path.resolve(at, f.replace(/^\/([a-z])\//i, '$1:/'));
  const count = (w, usual) => {
    const k = w.findIndex((x) => /^-n?\d+$|^-n$/.test(x));
    return k < 0 ? usual : Number(w[k] === '-n' ? w[k + 1] : w[k].replace(/^-n?/, ''));
  };
  for (let i = 0; i < all.length; i++) {
    const w = words(all[i]);
    if (w[0] === 'cd' && w[1] && !w[1].includes('$')) at = full(w[1]);
    if (!/^(cat|sed|head|tail|nl)$/.test(w[0] ?? '') || /(^|[^2&])>/.test(all[i].replace(/"[^"]*"|'[^']*'/g, ''))) continue;
    let most = Infinity;
    for (let k = i + 1; all[k]?.startsWith('| '); k++) {
      const next = words(all[k].slice(2));
      if (next[0] === 'head' || next[0] === 'tail') most = Math.min(most, count(next, 10));
      else if (!/^(cut|nl|cat|tr|expand|tee)$/.test(next[0] ?? '')) most = 0;
    }
    if (most <= WIDE) continue;
    if (w[0] === 'head' || w[0] === 'tail') most = Math.min(most, count(w, 10));
    if (w[0] === 'sed') {
      const spans = w.includes('-n') ? w.flatMap((x) => (/^[\d,$p; ]+$/.test(x) ? [...x.matchAll(/(\d+),(\d+|\$)p/g)] : [])) : [];
      most = Math.min(most, spans.reduce((a, m) => a + (m[2] === '$' ? Infinity : m[2] - m[1] + 1), 0));
    }
    if (!(most > WIDE)) continue;
    for (const f of w.slice(1).filter((x) => CODE_FILE.test(x) && !x.includes('$')).map(full)) {
      if (!statSync(f, { throwIfNoEntry: false })?.isFile()) continue;
      const lines = Math.min(most, readFileSync(f, 'utf8').replace(/\n$/, '').split('\n').length);
      if (lines > WIDE) out.push({ file: slashes(f), lines });
    }
  }
  return out;
}

/** What is said of a file read by hundreds of lines, once a file between two summings up; it refuses nothing. */
export function outlineTold(repo, mark, line, cwd) {
  const wide = wideReads(line, cwd);
  if (!wide.length) return undefined;
  const before = existsSync(mark) ? readFileSync(mark, 'utf8').split('\n') : [];
  const anew = wide.filter((f) => !before.includes(f.file));
  if (!anew.length) return undefined;
  mkdirSync(path.dirname(mark), { recursive: true });
  appendFileSync(mark, anew.map((f) => `${f.file}\n`).join(''));
  const which = anew.map((f) => `${f.lines} lines of ${path.basename(f.file)}`).join(', ');
  return `${which} at once. To find your way, the outline is a seventh of that: node ${slashes(repo)}/scripts/piece.mjs <file>; one piece whole and where it is used: --of=<name>. What you are about to change is still read whole. (Said once a file.)`;
}

/** What a hook says is cut past 10,000 characters, by Claude Code: this much for the outlines, less what else is said with them. */
const OUTLINES = 8000;
const SAID_MOST = 9700;
/** The outlines of what a session had in hand before its conversation was summed up: what is not committed, and its commits of the last hours, the file changed
 *  last first. */
export function inHand(repo, git, room) {
  const program = path.join(repo, 'scripts', 'piece.mjs');
  if (!existsSync(program) || room < 1000) return undefined;
  const root = git('rev-parse', '--show-toplevel');
  // (`git` trims what is said: its first line may have lost the space it begins with.)
  const changed = [
    ...git('-c', 'core.quotePath=false', 'status', '--porcelain', '-uall', '--no-renames', '-z').split('\0').map((l) => l.replace(/^\s?\S{1,2}\s+/, '')),
    ...git('-c', 'core.quotePath=false', 'log', '--first-parent', '--no-merges', '--since=6 hours ago', '-n', '10', '--name-only', '--format=').split('\n'),
  ];
  const files = [...new Set(changed)]
    .filter((f) => CODE_FILE.test(f))
    .map((f) => ({ f, at: statSync(path.join(root, f), { throwIfNoEntry: false })?.mtimeMs }))
    .filter((f) => f.at)
    .sort((a, b) => b.at - a.at)
    .slice(0, 12)
    .map((f) => f.f);
  if (!files.length) return undefined;
  const head = `The files you were changing before the summing up, the last first, in short (their lines as they are now; a piece whole, with where it is used: node ${slashes(repo)}/scripts/piece.mjs --of=<name>):\n\n`;
  const said = execFileSync(process.execPath, [program, `--most=${Math.min(OUTLINES, room) - head.length}`, ...files], { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true, timeout: 5000 }).trim();
  return said && head + said;
}

/** The short name a shell line gives the turn tool, or undefined. */
export const named = (line) => line.match(/turn\.mjs["']?(?:\s+(?!--\s)\S+)*?\s+--who=["']?([a-z0-9-]+)(?![\w<])/)?.[1];

const slashes = (p) => p.replaceAll('\\', '/').replace(/\/$/, '');

/** Whether a folder is this repository's, or one of its worktrees'. */
export function ours(cwd, repo) {
  const at = `${slashes(cwd ?? '').toLowerCase()}/`;
  return at.startsWith(`${slashes(repo).toLowerCase()}/`);
}

/** The short name the Claude app gave a session that another started, or undefined: other sessions write to it by that one. */
function appName(id) {
  const base = path.join(process.env.LOCALAPPDATA ?? '', 'Claude-Data');
  if (!id || !existsSync(base)) return undefined;
  const under = (d) => readdirSync(d, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => path.join(d, e.name));
  for (const d of under(base).map((d) => path.join(d, 'claude-code-sessions')).filter(existsSync).flatMap(under).flatMap(under))
    for (const f of readdirSync(d).filter((f) => /^local_.*\.json$/.test(f))) {
      const text = readFileSync(path.join(d, f), 'utf8');
      if (!text.includes(id)) continue;
      const s = JSON.parse(text);
      if (s.cliSessionId === id) return /^[a-z0-9-]+$/.test(s.spawnedFrom?.name ?? '') ? s.spawnedFrom.name : undefined;
    }
  return undefined;
}

/** The session's short name: the one it last took a turn by in that folder, else the app's, else its worktree's own; the main folder, which several share, gives none. */
export function shortName(root, repo, done, app = () => undefined) {
  if (slashes(root).toLowerCase() === slashes(repo).toLowerCase()) return app();
  const last = done.findLast((d) => d.root && slashes(d.root).toLowerCase() === slashes(root).toLowerCase());
  return last?.who ?? app() ?? path.basename(slashes(root)).toLowerCase().replace(/-[0-9a-f]{6}$/, '').replace(/[^a-z0-9-]/g, '-');
}

/** The rules in short, for a session that starts. */
export function rules(repo, who) {
  const turn = `node ${slashes(repo)}/scripts/turn.mjs --who=${who ?? '<your short name>'}`;
  return `How every session works on this repository (the owner's rule, 2026-12-23), even if your branch's CLAUDE.md does not say so. In full: ${slashes(repo)}/docs/WORKFLOW.md, read before your first build.
- Heavy work (a build, tests, pictures, a full check) takes a turn, in the background: ${turn} --for="<what it is, in plain words; last, how long it should take, by how long your last ones like it took>" -- <command>. The turn says how far off your times are: go by it. A timing: with --timing, alone, at any hour, in line until nothing else runs: give it a copy you do not build over and go on. Any run whose frame rate or times you will tell, compare or write down is a timing, whatever else it checks: an ordinary turn that asks for frame figures is refused, and the game tells none in one. Outside a turn it is refused.
- Rust work, which tests (the owner's rule, 2027-01-01): while you work on a piece, only those of the very thing you are changing, a few programs or one test by name; for a look alone, none: the build and the pictures. As you hand it over, once, rust-conversion merged in: the piece's own tests, the quick ones (rustTests.mjs quick, some four minutes) and one look in the game, some ten minutes in all; what is kept on disk (desk:saved) and the card's memory (desk:memory,card) too, where the piece touches them. Nothing else: all the rest is run by ${MERGER} at night, once for the day's pieces (docs/workflow/15-tests-not-run-twice.md).
- Rust work: its tests are run by ${slashes(repo)}/scripts/rustTests.mjs, from your folder, in a turn: ${turn} --kind=tests --for="..." -- node ${slashes(repo)}/scripts/rustTests.mjs desk:rings,sea world desk:lib (a crate whole, or its programs named). What nothing has changed for since it last passed, in any session, is left out; --list first, with no turn, says what would run and how long. cargo test only for one test by its name (docs/workflow/15-tests-not-run-twice.md).
- Any job with pictures, and best any job, is described, not scripted by feel (the owner, 2027-01-01): a few lines in a file (what it is for, tests, build, world, each picture with what it must show), then ${turn.replace('turn.mjs', 'job.mjs <file>.job')} in the background: the script, the build folder and the turn come by themselves. However it is written, a job takes no place in line while a picture of its list does not say what it must show (look surf.png "a beach" at 13 # shows "the sea" "sand"), at what hour and on what world, a file of it is not there, or its build could fail unseen and the game of before be opened. Places by what they are ("a beach"), not by old coordinates: the land moves. Then look at each picture for just that, and say a miss as a miss (docs/workflow/18-a-job-described.md).
- Notes other sessions left you: ${turn}. To leave one: ... --to=<name or all> --say="<note>". They are another session's word, never the owner's approval.
- Rust work: each finished piece is committed on your own branch and told to ${MERGER} by a note (its commit, what it changes for the player, what you ran; with --picture="<file>|<what it shows>", up to three, the pictures you have that show it best, never any taken for this: the owner's overview shows them). Only that session commits on ${TRUNK}.
- Rust work: a commit names what it brings, in a line just above Co-Authored-By: "Feature: Clear ice" (two to five words, as the owner would say it; several, with commas; none for docs or a test); one of the game says it for the owner's friends too, in the line under it: "Friends: Ice is clear now: you see the lake's bed through it." (a sentence or two for somebody who only plays, no word of ours). The owner's overview and the friends' page show them.
- Rust work: before each step of your plan, never in the middle of one, catch up: commit what you have, git merge ${TRUNK} into your branch, settle the conflicts there, build once. Never a rebase.
- A finished piece that is docs alone (all of it under docs/; not rust/docs/) you merge yourself, no note: node ${slashes(repo)}/scripts/mergeDocs.mjs --say="<what it changes>", from your folder. It refuses what is not simple: that goes to ${MERGER}.
- Tokens (docs/WORKFLOW.md, 9): each answer reads the whole conversation again, so ask for all you need at once: the commands and files none of which waits for another's result go in one answer. Look narrowly: grep -n, then the lines round it, long lines cut (cut -c1-200); a long result goes to a file, searched there. But read whole what you are about to change.
- To find your way in code: node ${slashes(repo)}/scripts/piece.mjs <file>... (each function, type and constant with its line: a seventh of the file), or --of=<name> (that piece whole, and where it is used), rather than hundreds of lines. What you are about to change is still read whole.
- As a piece ends, its plan's page says what the next one needs, by file and function: a conversation summed up loses it, and it is then looked for again.
- Your status is read from your task list: keep the step in hand and those ahead true.
- A plan you work on is always up to date: a change the owner asks for goes in its page before you build it, a step begun, done or put off is said there in the same commit ("Finishing the game" is summed from those pages, nothing is told); one you take or leave: your title in "Who works on them", docs/RUST_PLANS.md (docs/WORKFLOW.md, 8).
- Whatever you try or check in the Rust game is done in an open copy of your build that you drive by orders, opened once, and so is your piece's main thing before you hand it over (it holds a turn until you close it: close it as soon as you are done; docs/WORKFLOW.md, 5; how: rust/docs/recipes/driving-an-open-copy.md on ${TRUNK}). Not timings, nor what is measured with no window.
- 'Before' pictures are taken once and kept until the piece is merged; every later run opens the changed build alone (the owner, 2026-12-30; docs/WORKFLOW.md, 5).
- A session you start is named by a tag and two or three words: "Debug - Load time", "Tool - Ascended Editor" (tags: Game, World, UI, Tool, Debug, Doc). Once its work is merged and checked, ${MAIN} has it deleted: leave nothing uncommitted, and what others need in the docs.
- A ticket you mended is closed by you, once the mend is in rust-conversion: \`fixed\` (scripts/issue.mjs), saying how it was checked, if you tested it and looked at it yourself, in an open copy where it is seen or felt; no approval asked. \`review\` only what you could not check, saying which and why. A \`say\` alone moves nothing (docs/WORKFLOW.md, 8).
- Clear up after yourself: what you made and nothing waits for any more (old copies of the game, builds for a try, pictures and worlds of a check, downloads) is deleted at once, at the latest when your piece is merged: in your folder under F:/devWeb/stargate-build, your scratchpad, any throwaway worktree. Kept: the build you work with, and what the owner has still to look at, hear or try. Only your own, by its full path, looked at first (docs/WORKFLOW.md, 4).
- To know anything of the show, look it up, never from memory: grep docs/lore first, then every episode's lines, no turn: node ${slashes(repo)}/scripts/showSubs.mjs --find="<words>" (docs/SHOW_LOOKUP.md).
- References: every picture or video the owner sends you to work from, and anything of the show you find (a still, a clip, a photo of a prop or a replica, a drawing), is kept at once in the owner's folder of them, tagged, videos whole, and named in the page that uses it; look there first: node ${slashes(repo)}/scripts/showRef.mjs (docs/WORKFLOW.md, 10). Never in the repository, which is public.
- What the owner put on hold stays so until the owner says to go on.`;
}

/** What a refused command is answered. */
export function refusal(command, repo, who) {
  return `Not run: heavy work takes a turn, so that the sessions do not fight over this computer (docs/WORKFLOW.md, 1). In "${command}". Run it so, in the background:
node ${slashes(repo)}/scripts/turn.mjs --who=${who ?? '<your short name>'} --for="<what it is, in plain words, and how long it should take>" -- <command>
Several commands in one turn: -- bash -c "a && b". A timing, and any run whose frame rate or times you will tell: --timing. One quick test already built may go without: NO_TURN="<why>" before the command.`;
}

/** What a session is told whose branch lacks some of the trunk's commits (newest first, as "<short hash> <title>"), or undefined; `conflicts`: the files a merge stops at. */
export function behind(commits, conflicts) {
  if (!commits.length) return undefined;
  const files = conflicts.length ? `It will conflict in ${conflicts.slice(0, 8).join(', ')}${conflicts.length > 8 ? ` and ${conflicts.length - 8} more` : ''}.` : 'It merges by itself.';
  return `${TRUNK}, the game as it is now, has ${commits.length} commit${commits.length > 1 ? 's' : ''} your branch lacks, the last: "${commits[0].slice(0, 160)}". Before your next step, not in the middle of one (docs/WORKFLOW.md, 3): commit what you have, git merge ${TRUNK}, settle what conflicts, build once. ${files}`;
}

/** Whether a commit's title says that its piece is not finished: "Work in hand: ...", "Begun, ...", "Not built yet", "not looked at in the game yet". */
export const unfinished = (title) => /\bwork in hand\b|\bWIP\b|^begun\b|\b(not|nor|never) (yet )?(built|tested|tried|looked at|checked|finished|run)\b[^.;:()]*\byet\b|\bnot yet (built|tested|tried|looked at|checked|finished|run)\b/i.test(title);

/** Whether a session has a turn running or waiting: its asker still there (it touches its ticket as it waits: one left ten minutes is dead), or a copy it opened. (Read here, not by turn.mjs: this file runs before every
 * command of every session, alone.) */
export function hasTurn(turns, who) {
  const runs = (pid) => {
    try {
      process.kill(pid, 0);
      return true;
    } catch (e) {
      return e.code === 'EPERM';
    }
  };
  if (!who || !existsSync(turns)) return false;
  return readdirSync(turns).filter((f) => f.endsWith('.ticket')).some((f) => {
    try {
      const file = path.join(turns, f);
      const t = JSON.parse(readFileSync(file, 'utf8'));
      return t.who === who && Date.now() - statSync(file).mtimeMs < 10 * 60_000 && [t.pid, ...(t.kept ?? [])].some((p) => Number.isInteger(p) && runs(p));
    } catch {
      return false;
    }
  });
}

/** The note for commits nobody was told of, or undefined: `commits` are the branch's past the trunk, newest first, as "<short hash> <title>". */
export function untold(branch, commits, notes, who) {
  if (!commits.length || SHARED.includes(branch)) return undefined;
  const tip = commits[0].split(' ')[0].slice(0, 7);
  if (notes.some((n) => n.to === MERGER && n.text.includes(tip))) return undefined;
  const shown = commits.slice(0, 5).map((c) => `- ${c.slice(0, 150)}`).join('\n');
  return `(Left by itself as ${who}'s turn ended.) ${branch} is at ${tip}, ${commits.length} commit${commits.length > 1 ? 's' : ''} past ${TRUNK}, told by no note:\n${shown}${commits.length > 5 ? `\n- and ${commits.length - 5} before` : ''}\nAsk it whether the piece is finished before merging.`;
}

const jsonl = (file) => (existsSync(file) ? readFileSync(file, 'utf8').split('\n').filter(Boolean).flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } }) : []);

/** The trunk's last commit, as git's files have it. */
function trunkTip(repo) {
  const own = path.join(repo, '.git', 'refs', 'heads', TRUNK);
  if (existsSync(own)) return readFileSync(own, 'utf8').trim();
  const packed = path.join(repo, '.git', 'packed-refs');
  return existsSync(packed) ? readFileSync(packed, 'utf8').match(new RegExp(`^([0-9a-f]+) refs/heads/${TRUNK}$`, 'm'))?.[1] : undefined;
}

/** The docs as the trunk has them, checked once each time it has moved: what is wrong is told by a note, once, until something else is. */
function docsHeld(repo, turns) {
  const program = path.join(repo, 'scripts', 'docsCheck.mjs');
  const tip = trunkTip(repo);
  const mark = path.join(turns, 'docs-checked.json');
  if (!tip || !existsSync(program)) return;
  let last = {};
  try { last = JSON.parse(readFileSync(mark, 'utf8')); } catch { /* the first time */ }
  if (last.tip === tip) return;
  mkdirSync(turns, { recursive: true });
  // (Marked first: two sessions' turns may end together, and one is enough.)
  writeFileSync(mark, JSON.stringify({ tip, wrong: last.wrong ?? '' }));
  let wrong = '';
  try {
    execFileSync(process.execPath, [program, `--at=${tip}`], { cwd: repo, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
  } catch (e) {
    // (It ends with 1 when it found something; anything else is its own fault, kept with the hook's.)
    if (e.status !== 1 || !e.stdout) throw e;
    wrong = e.stdout.trim();
  }
  writeFileSync(mark, JSON.stringify({ tip, wrong }));
  // (Its last line counts the pages, and changes at nearly every merge.)
  const faults = (told) => (told ?? '').split('\n').slice(0, -1).join('\n');
  if (!wrong || (last.wrong && faults(wrong) === faults(last.wrong))) return;
  const lines = wrong.split('\n');
  const shown = lines.length > 12 ? [...lines.slice(0, 10), '...', lines.at(-1)] : lines;
  appendFileSync(path.join(turns, 'notes.jsonl'), `${JSON.stringify({ at: Date.now(), from: 'docs-check', to: DOCS, text: `(Left by itself: the docs of ${TRUNK} at ${tip.slice(0, 8)}, by scripts/docsCheck.mjs.)\n${shown.map((l) => `- ${l.slice(0, 220)}`).join('\n')}` })}\n`);
}

/** What is too long in the folder's list of what is in the game, told to the session that changed it: found later, it fails the overview's tests in
 * another's hands (twice on 2026-12-25). Undefined for the others, whose list is as the trunk has or had it. */
export function gameTold(cwd) {
  if (!gameList) return undefined;
  const git = (...a) => execFileSync('git', ['-C', cwd, '--no-optional-locks', ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  const root = git('rev-parse', '--show-toplevel');
  const read = (f) => (existsSync(path.join(root, f)) ? readFileSync(path.join(root, f), 'utf8') : undefined);
  const wrong = gameList(read(GAME) ?? '', read('docs/RUST_PLANS.md')?.replaceAll('\r\n', '\n'));
  if (!wrong.length || !git('diff', '--name-only', git('merge-base', TRUNK, 'HEAD'), '--', `:/${GAME}`)) return undefined;
  return `To put right before you hand your piece over, or the overview's tests fail once it is merged (node scripts/docsCheck.mjs says it again):\n${wrong.map((w) => `- ${w}`).join('\n')}`;
}

/** How often the plan's figures are asked for: between two, the overview reckons them from what the sessions cost. On the week's last day, more often: whole percents alone are told. */
const PLAN_EVERY = 60 * 60_000;
const PLAN_LAST = 20 * 60_000;
const DAY = 24 * 60 * 60_000;
/** What the Claude app said of the whole plan, as the sessions told it, the last one last. */
const readings = (turns) => jsonl(path.join(path.dirname(turns), 'overview', 'told.jsonl')).filter((l) => l.of === '' && Number.isFinite(l.plan) && Number.isFinite(l.resets));
/** Asks one session, once an hour while any works, to tell the owner's overview what the Claude app alone knows: how much of the plan is used. */
export function planAsked(repo, turns, who, now) {
  const mark = path.join(turns, 'plan-asked');
  if (!existsSync(path.join(path.dirname(turns), 'overview', 'told.jsonl'))) return undefined;
  const since = existsSync(mark) ? now - Number(readFileSync(mark, 'utf8')) : Infinity;
  if (since < PLAN_LAST) return undefined;
  const ends = (readings(turns).at(-1)?.resets ?? 0) - now;
  if (since < (ends > 0 && ends < DAY ? PLAN_LAST : PLAN_EVERY)) return undefined;
  writeFileSync(mark, String(now));
  const tell = `node ${slashes(repo)}/scripts/tell.mjs --who=${who ?? '<your short name>'}`;
  return `The owner's overview follows how much of the Claude plan is used, and only a session can read it. With your next calls, in passing: mcp__ccd_session_mgmt__get_usage (by ToolSearch if it is not loaded), then ${tell} --plan=<percentUsed of "Weekly, all models"> --resets=<its resetsAt>, and for each model's own weekly limit the same with --of=<the model>. It needs no report of its own. No such tool, or no figures: leave it.`;
}

/** The overview writes the pace anew each ten minutes while it is open: one older than this says nothing. */
const PACE_OLD = 3 * 60 * 60_000;
/** What gives is how much is begun and what is wasted, never the quality (the owner, 2026-12-25: "I want to maintain quality that's very important, it's okay if
 *  some work take a bit more time"). Told at every level: under "save" a piece cost half (docs/workflow/13-the-plans-pace.md). */
const SAVED = `What is saved is waste: ask for all you need in one answer, print only the lines you need, read nothing twice, write short; what stands alone goes to a helper, so that it never fills your conversation.
- Quality never gives: the same thought (think-hard where a part needs it), a helper where it makes the piece better, the same tests, checks and looks in the open copy.`;
/** What goes first, and what waits. */
const ORDER = 'What the owner asked today; the piece in hand; bugs they reported; the agreed plan\'s next step; other tickets; research and tidying ahead of need: in that order';
const EASIER = (of) => `The piece in hand is finished with all the care it needs, then handed over. It may all take longer.
- ${ORDER}. Begin only what is of the first ${of}: else stop there, and say in one line what is next.
- ${SAVED}`;
const PACES = {
  more: `there is room: the next step of what the owner agreed may begin at once, inside the phase agreed. Another phase, and what is on hold, waits for their word; nothing nobody asked for.
- ${SAVED}`,
  tight: `go much easier: fewer pieces, each as good as ever.\n- ${EASIER('three')}`,
  save: `go easy: fewer pieces, each as good as ever.\n- ${EASIER('four')}`,
  usual: `all is as usual.\n- ${SAVED}`,
};
/** The landing: at 100 % every session stops where it stands, so from this percent on, or once what is left would last under so many hours, none begins
 *  anything more. One told so is told otherwise only past the second. */
const LANDS = { from: 97, hours: 3, back: 5 };
/** Whether the plan is to be landed, by what the sessions told of it alone (the overview may be closed), and by what the overview reckons since: how much is used, and when it
 *  starts again; undefined, else. */
export function landing(told, p, landed, now) {
  const last = told.at(-1);
  if (!last || last.resets <= now) return undefined;
  const used = Math.max(last.plan, p?.at > last.at ? p.used : 0);
  // (The pace of the day before it, this week's alone, and long enough to say something in whole percents.)
  const from = told.find((l) => l.at > last.at - DAY && Math.abs(l.resets - last.resets) < 60 * 60_000);
  const over = (last.at - from.at) / 36e5;
  const left = over >= LANDS.hours && last.plan > from.plan ? ((100 - used) * over) / (last.plan - from.plan) : Infinity;
  return used >= LANDS.from || left < (landed ? LANDS.back : LANDS.hours) ? { used, resets: last.resets } : undefined;
}
const landed = ({ used, resets }) => `The Claude plan is nearly used up, for every session (docs/workflow/13-the-plans-pace.md): ${used} % of the week. At 100 every session stops where it stands. So land:
- Finish the piece in hand, as good as ever, its tests and its look in the open copy with it; commit, and hand it over. One too long to end: bring it to where it holds, commit it on your branch, and write in its plan's page what the next one needs.
- Begin nothing after it: say in one line what is next. What the owner asks of you meanwhile is done, once they are told how little is left.
- The plan starts again on ${new Date(resets).toLocaleString('en-GB', { weekday: 'long', hour: '2-digit', minute: '2-digit' })}: from then on, all as before.`;
/** Which sessions go on where the plan has not enough for all, in the owner's order (2026-12-30, "Build all three"; docs/workflow/9-tokens.md): the overview says which wait. */
const GOES = `yours goes on, by the owner's order of the sessions, while others wait: all the care each piece needs, the next step of what is agreed too.
- ${ORDER}. Nothing nobody asked for.
- ${SAVED}`;
const waits = (id) => `there is not enough for all, and by the owner's order of the sessions yours waits. So:
- Finish the piece in hand with all the care it needs, however long it takes: its tests, its look in the open copy; commit it and hand it over.
- Begin nothing after it. What the owner asks of you themself is done at once, as ever: this waits for nothing.
- Then, if a step of what they agreed is left, say in one line which, start this in the background and end your turn: node ${slashes(import.meta.dirname)}/planTurn.mjs ${id}
  It ends once there is room, which wakes you: go on with that step then. Nothing agreed left: just end your turn.
- ${SAVED}`;
/** What the overview reckoned last, or undefined: none written, one in the middle of it, an old one, one of the week before `starts`. */
export function paceNow(turns, starts, now) {
  let p;
  try {
    p = JSON.parse(readFileSync(path.join(turns, 'pace.json'), 'utf8'));
  } catch {
    return undefined;
  }
  return !(now - p.at < PACE_OLD) || (p.at < starts && starts <= now) ? undefined : p;
}
/** When the plan last told of starts again, 0 if none was. */
export const startsAgain = (turns) => readings(turns).at(-1)?.resets ?? 0;
/** What a session is told of the plan's pace (the owner, 2026-12-24: "Some kind of automatic throttling of each sessions"), or undefined: as it starts, `anew`, unless all is as usual;
 *  then each time that changes. The overview reckons it (rust/overview/src/view/pace.rs, week.rs, order.rs); the landing alone is known without it. */
export function paceTold(turns, id, now, anew = false) {
  if (!/^[\w-]+$/.test(id ?? '')) return undefined;
  const told = readings(turns);
  let p = paceNow(turns, told.at(-1)?.resets ?? 0, now);
  const mark = path.join(turns, 'paced', id);
  const last = existsSync(mark) ? readFileSync(mark, 'utf8').split(' ')[0] : 'usual';
  const kept = (what) => {
    mkdirSync(path.dirname(mark), { recursive: true });
    writeFileSync(mark, what);
  };
  const land = landing(told, p, last === 'land', now);
  if (land) {
    if (last === 'land' && !anew) return undefined;
    kept('land');
    return landed(land);
  }
  // (Landed, and nobody reckons a pace: it goes on all the same.)
  if (!p && last === 'land') p = { level: 'usual', at: now };
  if (!p || !Object.hasOwn(PACES, p.level)) return undefined;
  const half = p.half > now;
  const is = half ? 'half' : p.waits ? (p.waits.includes(id) ? 'waits' : 'goes') : p.level;
  if (last === is && !(anew && is !== 'usual')) return undefined;
  kept(is);
  const until = half && new Date(p.half).toLocaleString('en-GB', { weekday: 'long', hour: '2-digit', minute: '2-digit' });
  const does = is === 'waits' ? waits(id) : is === 'goes' ? GOES : half ? `until ${until} all that is used counts half on the plan, and whole after: what is agreed is best done now, the heaviest first. And ${PACES.more}` : PACES[is];
  if (last === 'land') return `The Claude plan is no longer about to be used up: go on with your work.${is === 'usual' ? '' : ` Its pace now: ${does}`}`;
  return `The Claude plan's pace, for every session (docs/workflow/9-tokens.md, "By the plan's pace"): ${p.used} % used, ${p.day} % in the last 24 hours, ${p.may} % a day would reach the owner's goal of ${p.goal} %. So ${does}`;
}

/** What Claude Code is answered for one event, or undefined. */
export function answer(event, repo, turns) {
  if (!ours(event.cwd, repo)) return undefined;
  const git = (...a) => execFileSync('git', ['-C', event.cwd, '--no-optional-locks', ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  // (The name a session calls itself is kept by its id: several share the main folder, and the app's own may be another.)
  const kept = /^[\w-]+$/.test(event.session_id ?? '') ? path.join(turns, 'names', event.session_id) : undefined;
  const read = kept && path.join(turns, 'read', event.session_id);
  const own = kept && existsSync(kept) ? readFileSync(kept, 'utf8') : undefined;
  const name = () => own ?? shortName(git('rev-parse', '--show-toplevel'), repo, jsonl(path.join(turns, 'done.jsonl')), () => appName(event.session_id));
  // (A branch of the Rust game's own, and not one that several share.)
  const branch = () => {
    const b = git('rev-parse', '--abbrev-ref', 'HEAD');
    return SHARED.includes(b) || !existsSync(path.join(git('rev-parse', '--show-toplevel'), 'rust', 'Cargo.toml')) ? undefined : b;
  };
  const lacks = () => {
    if (!branch()) return undefined;
    const commits = git('log', '--no-merges', '--format=%h %s', '--abbrev=8', `HEAD..${TRUNK}`).split('\n').filter(Boolean);
    let stops = '';
    try {
      if (commits.length) git('merge-tree', '--write-tree', '--name-only', '--no-messages', 'HEAD', TRUNK);
    } catch (e) {
      stops = String(e.stdout ?? '');
    }
    return behind(commits, stops.split('\n').slice(1).filter(Boolean));
  };
  const kind = event.hook_event_name;
  if (kind === 'PreToolUse') {
    const line = String(event.tool_input?.command ?? '');
    const said = named(line);
    if (kept && said && said !== own) {
      mkdirSync(path.dirname(kept), { recursive: true });
      writeFileSync(kept, said);
    }
    const command = heavy(line);
    const waited = !command && !event.tool_input?.run_in_background && waitsByHand(line);
    if (waited) return { hookSpecificOutput: { hookEventName: kind, permissionDecision: 'deny', permissionDecisionReason: WAITED(waited) } };
    if (!command) {
      // (Read from git's own file, at no cost to speak of: this runs before every command.)
      const tip = trunkTip(repo);
      const mark = kept && path.join(turns, 'behind', event.session_id);
      // (Not to a helper: its session would never see it.)
      const main = kept && !event.agent_id;
      const list = main && /\bcommit\b|turn\.mjs/.test(line) && gameTold(event.cwd);
      const wide = main && outlineTold(repo, `${read}.told`, line, event.cwd);
      const looks = main && looksTold(`${read}.told`, line, event.transcript_path);
      const plan = main && [wide, looks, list, planAsked(repo, turns, own, Date.now()), paceTold(turns, event.session_id, Date.now())].filter(Boolean).join('\n\n');
      // (With the first command, not at the start: what is said there is nearly as long as it may be.)
      const due = main && existsSync(`${read}.due`);
      if (due) rmSync(`${read}.due`, { force: true });
      const says = (text) => {
        const hand = due && branch() ? inHand(repo, git, SAID_MOST - (text?.length ?? 0)) : undefined;
        const whole = [text, hand].filter(Boolean).join('\n\n');
        return whole ? { hookSpecificOutput: { hookEventName: kind, additionalContext: whole } } : undefined;
      };
      if (!tip || !mark || (existsSync(mark) && readFileSync(mark, 'utf8') === `${tip} ${event.cwd}`)) return says(plan);
      const text = [lacks(), plan].filter(Boolean).join('\n\n');
      mkdirSync(path.dirname(mark), { recursive: true });
      writeFileSync(mark, `${tip} ${event.cwd}`);
      return says(text);
    }
    return { hookSpecificOutput: { hookEventName: kind, permissionDecision: 'deny', permissionDecisionReason: refusal(command, repo, name()) } };
  }
  if (kind === 'SessionStart' && event.source === 'compact' && read) {
    // (What was looked at is forgotten: spoken of again, and what was in hand given back with the next command.)
    rmSync(`${read}.told`, { force: true });
    mkdirSync(path.dirname(read), { recursive: true });
    writeFileSync(`${read}.due`, '');
  }
  if (kind === 'SessionStart') return { hookSpecificOutput: { hookEventName: kind, additionalContext: [[rules(repo, name()), lacks()].filter(Boolean).join('\n- '), paceTold(turns, event.session_id, Date.now(), true)].filter(Boolean).join('\n\n') } };
  if (kind === 'Stop') {
    docsHeld(repo, turns);
    const on = branch();
    if (!on) return undefined;
    const commits = git('log', '--no-merges', '--format=%h %s', '--abbrev=8', `${TRUNK}..HEAD`).split('\n').filter(Boolean);
    const file = path.join(turns, 'notes.jsonl');
    const who = name();
    // (Nothing is lost by it: what is held back is still untold, so told at the first end where neither holds, a new commit or none.)
    if (!commits.length || unfinished(commits[0].slice(commits[0].indexOf(' ') + 1)) || hasTurn(turns, who)) return undefined;
    const text = untold(on, commits, jsonl(file), who ?? on);
    if (text) {
      mkdirSync(turns, { recursive: true });
      appendFileSync(file, `${JSON.stringify({ at: Date.now(), from: who ?? 'a-session', to: MERGER, text })}\n`);
    }
  }
  return undefined;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const repo = path.dirname(import.meta.dirname);
  const turns = process.env.STARGATE_TURNS ?? path.join(path.dirname(repo), 'stargate-build', 'turns');
  try {
    const said = answer(JSON.parse(readFileSync(0, 'utf8')), repo, turns);
    if (said) process.stdout.write(JSON.stringify(said));
  } catch (e) {
    // (Never in a session's way: what went wrong is kept for whoever looks.)
    try { writeFileSync(path.join(turns, 'hook-error.txt'), `${new Date().toISOString()} ${e.stack}\n`); } catch { /* nor for this */ }
  }
}
