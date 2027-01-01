// Whether a job is ready to run, looked at before it takes its place in line (the owner, 2027-01-01, of jobs that end as they start and of pictures that show something else: "maybe sessions should have
// a clearer plan of what their job is supposed to do"; "Build it"). In the three days before, 190 of 2618 turns failed within two minutes, after 37 hours in line in all: no build folder named, a file
// that is not there, a command quoted as one word; and in 97 of the 866 that opened the game a build that failed would have gone unseen, the game of before opened and pictured in its place. A second's
// work, nothing is run. What the lists of orders ask for: turnList.mjs; whether the code compiles: turnCheck.mjs; a job made for a session, with none of this to think of: job.mjs.
import { spawn } from 'node:child_process';
import { existsSync, readFileSync, realpathSync } from 'node:fs';
import path from 'node:path';
import { wrongLists } from './turnList.mjs';

const NOT = 'NOT RUN, and no place taken in line: ';
/** So many of its last builds tell where a session builds. */
const LAST = 30;
const OWN = /\/stargate-build\/[^/]+$|\/(?:target|live)$/;

/** Where a session has built lately from that checkout: the folder most of its last builds went to, its name as Windows writes it; undefined, it is not known. */
export function usual(dir, who, root) {
  const seen = new Map();
  let lines = [];
  try {
    lines = readFileSync(path.join(dir, 'done.jsonl'), 'utf8').trim().split('\n');
  } catch { /* none done yet */ }
  for (let k = lines.length, n = 0; k-- > 0 && n < LAST; ) {
    if (!lines[k].includes(`"who":"${who}"`) || !lines[k].includes('"targets"')) continue;
    const t = JSON.parse(lines[k]);
    if (t.who !== who || t.root !== root || !t.targets?.length) continue;
    n++;
    // (A job with several is of a trial; one deeper in its folder, a release's or a trial's own.)
    if (t.targets.length === 1 && OWN.test(t.targets[0])) seen.set(t.targets[0], (seen.get(t.targets[0]) ?? 0) + 1);
  }
  const most = [...seen].sort((a, b) => b[1] - a[1]).find(([f]) => existsSync(f) || /\/stargate-build\//.test(f))?.[0];
  // (One cleared away since is made anew by the build.)
  return most && existsSync(most) ? realpathSync.native(most).replaceAll('\\', '/') : most;
}

const BUILDS = /\bcargo(?:\.exe)?\s+(?:b|build|t|test|r|run|clippy|check)\b|\brustTests\.mjs\b|\bdrive\.mjs\b[^\n]*\s--build\b/;
/** The build folder a job was not given: `{ folder }`, the one its session uses; `{ wrong }`, none is known and the driver of the game would refuse; undefined, nothing is missing. */
export function folderFor(text, { env = process.env, known = () => undefined } = {}) {
  if (env.CARGO_TARGET_DIR || !BUILDS.test(text) || /CARGO_TARGET_DIR|--target-dir/.test(text)) return undefined;
  const folder = known();
  if (folder) return { folder };
  return /\bdrive\.mjs\b[^\n]*\s--build\b/.test(text) ? { wrong: `${NOT}no build folder is named, and none is known of this session: CARGO_TARGET_DIR=F:/devWeb/stargate-build/<name> before the command (docs/WORKFLOW.md, 4)` } : undefined;
}

const OPENS = /\bdrive\.mjs\b[^\n]*\s--open=|(?:^|[\s"'/\\])(?:desk|ascended)[\w.-]*\.exe["']?\s+[^\n]*--/;
/** The line of a shell's script whose build may fail unseen, the program of before then opened after it; undefined, none. */
export function swallowed(text) {
  if (/PIPESTATUS|\brm\b[^\n]*\.exe\b|\bgrep -q[^\n]*(?:Finished|error)|\$\?/.test(text)) return undefined; // (It looks by itself, or takes the old one away first.)
  const lines = text.replace(/\\\r?\n/g, ' ').split(/\r?\n/).map((l) => (/^\s*#/.test(l) ? '' : l));
  const [stops, pipes] = [/^\s*set\s+-\w*e/m.test(text), /\bpipefail\b/.test(text)];
  return lines.find((line, k) => {
    const at = line.search(/\bcargo(?:\.exe)?\s+(?:b|build)\b/);
    if (at < 0) return false;
    const rest = line.slice(at);
    if (!OPENS.test(rest) && !lines.slice(k + 1).some((l) => OPENS.test(l))) return false;
    const end = /\|\||&&|;|$/.exec(rest);
    const piped = /\|/.test(rest.slice(0, end.index)) && !pipes;
    return piped || !(stops || end[0] === '||' || end[0] === '&&' || /\bif\b/.test(line.slice(0, at)));
  })?.trim();
}

/** How long a look at a script's words may take: past it, on a computer that is full, nothing is said. */
const READ_MS = 10_000;
/** What a program says as it reads a script, if it found fault with it. Let go of when it takes too long: Git's bash is two programs, the second holding on once the first is stopped. */
const faults = (by, args, cwd, ms = READ_MS) => new Promise((done) => {
  const child = spawn(by, args, { cwd, stdio: ['ignore', 'ignore', 'pipe'], windowsHide: true });
  let said = '';
  const ends = (code) => {
    clearTimeout(late);
    child.stderr.destroy();
    child.unref();
    done(code > 0 ? said.trim() : '');
  };
  const late = setTimeout(() => { child.kill(); ends(0); }, ms); // Not an animation: a script's own wait.
  child.stderr.on('data', (d) => (said += d));
  child.on('error', () => ends(0));
  child.on('close', ends);
});
const SCRIPT = /^(?:bash|sh|node|python3?)(?:\.exe)?$/i;
/** What is wrong with the command itself: said in one word, a script or a list that is not there, one whose own words are not understood. */
export async function unfound(command, cwd = process.cwd(), ms = READ_MS) {
  const [cmd, ...rest] = command;
  const there = (f) => existsSync(path.resolve(cwd, f));
  if (!rest.length && /\s/.test(cmd) && !there(cmd)) return `the command came as one word, quotes round all of it: after --, as it is typed, or bash -c "..."`;
  if (!SCRIPT.test(path.basename(cmd ?? ''))) return undefined;
  const file = rest.find((a) => !a.startsWith('-'));
  if (!file || /^-l?c$|^-e$|^--eval$/.test(rest[0]) || !/\.(?:sh|[cm]?js|py)$/i.test(file)) return undefined;
  if (!there(file)) return `no such file: ${file} (from ${cwd})`;
  const list = rest.find((a) => a.startsWith('--do='))?.slice(5);
  if (list && /\bdrive\.mjs$/.test(file) && !there(list)) return `no such list of orders: ${list} (from ${cwd})`;
  const [by, ...how] = /\.sh$/i.test(file) ? [cmd, '-n'] : /js$/i.test(file) ? [process.execPath, '--check'] : [];
  if (!by) return undefined;
  const said = await faults(by, [...how, file], cwd, ms);
  return /syntax|SyntaxError|unexpected/i.test(said) ? `${file} is not understood:\n${said.split(/\r?\n/).slice(0, 6).join('\n')}` : undefined;
}

/** All that is wrong with a job before it has waited at all, as it is said to whoever asks; undefined: nothing. */
export async function unready(command, text, more = {}) {
  const wrong = await unfound(command, more.cwd);
  if (wrong) return NOT + wrong;
  const line = swallowed(text);
  if (line) {
    return `${NOT}a build that fails here goes unseen, and the game of before is opened in its place:\n  ${line.slice(0, 200)}\nStop there: cargo build ... > build.log 2>&1 || { grep -A9 "^error" build.log; exit 1; }\nOr have the job made for you: scripts/job.mjs (docs/workflow/18-a-job-described.md)`;
  }
  return wrongLists(text, more);
}
