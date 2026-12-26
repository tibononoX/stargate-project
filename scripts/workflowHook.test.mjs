import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeAll, expect, test, vi } from 'vitest';
import { behind, commands, heavy, named, ours, paceTold, planAsked, shortName, unfinished, untold, wideReads } from './workflowHook.mjs';

// (Each of these starts programs, and beside two builds a start takes seconds: the usual 5 s and 10 s are too short there.)
vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

const TURN = 'node F:/devWeb/stargate-react/scripts/turn.mjs --who=x';

test.each([
  'cargo build --profile live -p desk',
  'cd rust && cargo test -p world 2>&1 | tail -5',
  'time cargo +nightly --config x.toml clippy',
  'CARGO_BUILD_JOBS=8 timeout 100 cargo t',
  'timeout -k 5 $LONG cargo build',
  'git status; npm run check',
  'npm.cmd run build -w @stargate/web',
  'npm test',
  'npx vitest related --run a.ts',
  'node F:/a/node_modules/vitest/vitest.mjs run --project scripts',
  'npx vite build',
  "bash -c 'cd rust && cargo build'",
  'powershell -NoProfile -Command "cargo build"',
  '& "F:\\a\\target\\live\\desk.exe" --world=3000 --shot=a.rgba',
  'target/live/desk-n4a.exe --pops=3',
  'target/live/desk.exe --world=3000 &',
  'Start-Process -FilePath "F:\\a\\live\\ascended.exe"',
  'cd desktop && npm run drive -- --who=x',
  'cd rust; ./target/live/desk --tour=20',
  'for p in a b; do cargo test -p $p; done',
  `${TURN} -- cargo build && cargo test`,
  'X=$(cargo build 2>&1)',
  'cd rust && node tools/drive.mjs F:/b/drive --open=F:/b/desk.exe --world=3000',
  'cargo \\\n  build',
])('refused outside a turn: %s', (line) => expect(heavy(line)).toBeTruthy());

test.each([
  `${TURN} --for="The land's tests" -- cargo test --profile live -p world`,
  `cd rust && ${TURN} -- bash -c 'cargo build && target/live/desk.exe --shot=a'`,
  `${TURN} --timing -- target/live/desk.exe --time=30 | tail -3`,
  'git commit -m "The cargo build is quicker; cargo test too"',
  "git commit -q -F - a.md <<'EOF'\nTests run:\ncargo test -p world\nnpm run check\nEOF",
  "git commit -m @'\ncargo build passes\n'@",
  'grep -rn "cargo build" docs | head',
  'cargo fmt --all',
  'cargo tree -p desk',
  'cargo --version',
  'npm run dev',
  'npm install',
  'node scripts/dev.mjs',
  'target/live/desk.exe --help',
  'target/live/tools.exe docs --check',
  `node tools/drive.mjs F:/b/drive 'wait settled' screen 'shot a.png'`,
  `${TURN} -- node tools/drive.mjs F:/b/drive --open=F:/b/desk.exe`,
  '# cargo build',
  'timeout',
  'timeout $T sleep 5',
  'timeout --help',
  "echo 'never closed",
  'ls target/live/desk.exe',
  'NO_TURN="built already, 2 s" cargo test -p world one_rule',
  "$env:NO_TURN='2 s'; cargo test one_rule",
  '',
])('left alone: %s', (line) => expect(heavy(line)).toBeUndefined());

test('a line is cut where the shell cuts it, not in its quotes', () => {
  expect(commands('a "b; c" && d | e 2>&1; f')).toEqual(['a "b; c"', 'd', 'e 2>&1', 'f']);
});

test('only this repository and its worktrees', () => {
  expect(ours('f:\\devWeb\\stargate-react\\.claude\\worktrees\\a', 'F:/devWeb/stargate-react')).toBe(true);
  expect(ours('F:/devWeb/stargate-react', 'F:\\devWeb\\stargate-react')).toBe(true);
  expect(ours('F:/devWeb/stargate-react-old', 'F:/devWeb/stargate-react')).toBe(false);
  expect(ours(undefined, 'F:/devWeb/stargate-react')).toBe(false);
});

test('a session is called as it last called itself in that folder, else by its worktree', () => {
  const done = [{ who: 'old', root: 'F:/r/w/a-1b2c3d' }, { who: 'load-time', root: 'F:/r/w/a-1b2c3d' }, { who: 'other', root: 'F:/r/w/b' }];
  expect(shortName('F:/r/w/a-1b2c3d', 'F:/r', done)).toBe('load-time');
  expect(shortName('F:/r/w/rust-moss-9ee905', 'F:/r', done)).toBe('rust-moss');
  expect(shortName('F:/r', 'F:/r', done)).toBeUndefined();
  const app = () => 'plants';
  expect(shortName('F:/r/w/a-1b2c3d', 'F:/r', done, app)).toBe('load-time');
  expect(shortName('F:/r/w/rust-moss-9ee905', 'F:/r', done, app)).toBe('plants');
});

test('the name a session gives the turn tool is read', () => {
  expect(named('cd a && node F:/r/scripts/turn.mjs --who=load-time --timing -- cargo test')).toBe('load-time');
  expect(named('node F:/r/scripts/turn.mjs --timing --for=x --who=plants')).toBe('plants');
  expect(named('node F:/r/scripts/turn.mjs --who=moss; node F:/r/scripts/turn.mjs list')).toBe('moss');
  expect(named('(node F:/r/scripts/turn.mjs --who="moss")')).toBe('moss');
  expect(named('node F:/r/scripts/turn.mjs list')).toBeUndefined();
  expect(named('node a.mjs --who=x')).toBeUndefined();
  expect(named('node F:/r/scripts/turn.mjs --who=<your short name> -- x')).toBeUndefined();
});

test('commits are told once, and not when the session told them itself', () => {
  const commits = ['abcdef12 Moss on the north side', '1234567a Moss'];
  const text = untold('claude/moss', commits, [], 'moss');
  expect(text).toContain('claude/moss is at abcdef1, 2 commits past rust-conversion');
  expect(untold('claude/moss', commits, [{ to: 'merging', text }], 'moss')).toBeUndefined();
  expect(untold('claude/moss', commits, [{ to: 'merging', text: 'Moss is done: abcdef12' }], 'moss')).toBeUndefined();
  expect(untold('claude/moss', commits, [{ to: 'all', text: 'abcdef12' }], 'moss')).toBeTruthy();
  expect(untold('rust-conversion', commits, [], 'x')).toBeUndefined();
  expect(untold('claude/moss', [], [], 'moss')).toBeUndefined();
});

test('a commit says itself that its piece is not finished', () => {
  for (const t of ['Work in hand: the page\'s sum.', 'Begun, not built yet: the ride through the gate', 'Snow covers the leaves (ticket 98). Not built yet.', 'The spurs calmer. Not looked at in the game yet.', 'WIP slopes', 'The river, not yet tried'])
    expect(unfinished(t), t).toBe(true);
  for (const t of ['The ridge mended and looked at', 'Ideas for flying, nothing agreed yet', 'The page: its loading screen is not left before its world is in', 'The cabin lit (built, tested)', 'Snow is not looked for under water'])
    expect(unfinished(t), t).toBe(false);
});

test('a branch that lacks the trunk\'s commits is told how many, and where it will conflict', () => {
  expect(behind([], [])).toBeUndefined();
  expect(behind(['1a2b3c4d The river'], [])).toMatch(/1 commit your branch lacks.*The river.*merges by itself/);
  expect(behind(['a', 'b'], ['rust/desk/src/flown.rs'])).toMatch(/2 commits.*conflict in rust\/desk\/src\/flown\.rs\./);
});

test('a long line full of quotes is read at once', () => {
  const from = performance.now();
  heavy(`echo ${'"a\'b '.repeat(20_000)}`);
  heavy(`cat <<'EOF'\n${'cargo build "\n'.repeat(20_000)}`);
  expect(performance.now() - from).toBeLessThan(1500);
});

// The program itself, as Claude Code runs it, on a repository made for the purpose.
const root = mkdtempSync(path.join(os.tmpdir(), 'workflow-hook-'));
const repo = path.join(root, 'repo');
const tree = path.join(repo, '.claude', 'worktrees', 'moss-0a1b2c');
const turns = path.join(root, 'stargate-build', 'turns');
const run = (event, at = tree) => {
  const env = { ...process.env };
  delete env.STARGATE_TURNS;
  env.LOCALAPPDATA = path.join(root, 'app');
  const r = spawnSync(process.execPath, [path.join(repo, 'scripts', 'workflowHook.mjs')], { input: typeof event === 'string' ? event : JSON.stringify({ cwd: at, ...event }), encoding: 'utf8', env });
  expect(r.status).toBe(0);
  return r.stdout && JSON.parse(r.stdout).hookSpecificOutput;
};
const notes = () => readFileSync(path.join(turns, 'notes.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));

beforeAll(() => {
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: repo, stdio: 'ignore' });
  mkdirSync(path.join(repo, 'scripts'), { recursive: true });
  mkdirSync(path.join(repo, 'rust'));
  mkdirSync(turns, { recursive: true });
  for (const f of ['workflowHook.mjs', 'piece.mjs']) cpSync(path.join(import.meta.dirname, f), path.join(repo, 'scripts', f));
  writeFileSync(path.join(repo, 'rust', 'Cargo.toml'), '');
  git('init', '-q', '-b', 'rust-conversion');
  git('add', '.');
  git('commit', '-q', '-m', 'start');
  git('worktree', 'add', '-q', '-b', 'claude/moss', tree);
  git('-C', tree, 'commit', '-q', '--allow-empty', '-m', 'Moss');
});
test('a session another started goes by the name the app gave it', () => {
  const d = path.join(root, 'app', 'Claude-Data', 'a', 'claude-code-sessions', 'b', 'c');
  mkdirSync(d, { recursive: true });
  writeFileSync(path.join(d, 'local_1.json'), JSON.stringify({ cliSessionId: 'the-one', spawnedFrom: { name: 'lichens' } }));
  expect(run({ hook_event_name: 'SessionStart', session_id: 'the-one' }).additionalContext).toContain('--who=lichens');
  expect(run({ hook_event_name: 'SessionStart', session_id: 'another' }).additionalContext).toContain('--who=moss');
});
afterAll(() => rmSync(root, { recursive: true, force: true }));

test('a build is refused with the command to run, in the session\'s own name', () => {
  const said = run({ hook_event_name: 'PreToolUse', tool_name: 'Bash', tool_input: { command: 'cargo build' } });
  expect(said.permissionDecision).toBe('deny');
  expect(said.permissionDecisionReason).toContain('scripts/turn.mjs --who=moss --for=');
  expect(run({ hook_event_name: 'PreToolUse', tool_name: 'Bash', tool_input: { command: 'git status' } })).toBe('');
  expect(run({ hook_event_name: 'PreToolUse', tool_name: 'Bash', tool_input: { command: 'cargo build' } }, os.tmpdir())).toBe('');
});

test('the rules are given as a session starts', () => {
  // (Asked once: each asking starts the hook's program, and four of them beside a build took over the test's 5 s.)
  const rules = run({ hook_event_name: 'SessionStart', source: 'startup' }).additionalContext;
  expect(rules).toContain('--who=moss');
  expect(rules).toContain('A ticket you mended is closed by you');
  expect(rules).toContain('A plan you work on is always up to date');
  expect(rules).toContain('scripts/mergeDocs.mjs --say=');
  expect(rules).toContain('ask for all you need at once');
  expect(rules).toContain('an open copy of your build that you drive by orders');
  expect(rules).toContain('"Who works on them", docs/RUST_PLANS.md');
  expect(run({ hook_event_name: 'SessionStart', source: 'startup' }, os.tmpdir())).toBe('');
});

test('a session keeps the name it gave itself, in the main folder too', () => {
  const start = () => run({ hook_event_name: 'SessionStart', session_id: 'mine' }, repo).additionalContext;
  expect(start()).toContain('--who=<your short name>');
  expect(run({ hook_event_name: 'PreToolUse', session_id: 'mine', tool_input: { command: 'node F:/r/scripts/turn.mjs --who=lava' } }, repo)).toBe('');
  expect(start()).toContain('--who=lava');
});

test('commits left untold are told as the turn ends, once', () => {
  expect(run({ hook_event_name: 'Stop' })).toBe('');
  expect(run({ hook_event_name: 'Stop' })).toBe('');
  expect(notes()).toHaveLength(1);
  expect(notes()[0]).toMatchObject({ from: 'moss', to: 'merging' });
  run({ hook_event_name: 'Stop' }, repo);
  expect(notes()).toHaveLength(1);
});

test('work that is not finished is not told, and is at the first end after it is', () => {
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: tree, stdio: 'ignore' });
  const ends = () => { expect(run({ hook_event_name: 'Stop' })).toBe(''); return notes().length; };
  const before = notes().length;
  const ticket = path.join(turns, '1.ticket');
  const turn = (who, pid) => writeFileSync(ticket, JSON.stringify({ id: '1', who, pid, asked: 1 }));
  git('commit', '-q', '--allow-empty', '-m', 'Work in hand: moss on stones');
  expect(ends()).toBe(before);
  // Said finished, but its turn waits still: not told; the turn over, told, though nothing new was committed.
  git('commit', '-q', '--allow-empty', '-m', 'Moss on stones');
  turn('moss', process.pid);
  expect(ends()).toBe(before);
  rmSync(ticket);
  expect(ends()).toBe(before + 1);
  expect(notes().at(-1).text).toContain('Work in hand: moss on stones');
  expect(ends()).toBe(before + 1);
  // Another's turn, or one whose process is gone, holds nothing back.
  git('commit', '-q', '--allow-empty', '-m', 'Moss on bark');
  turn('lichens', process.pid);
  expect(ends()).toBe(before + 2);
  git('commit', '-q', '--allow-empty', '-m', 'Moss on roofs');
  turn('moss', spawnSync(process.execPath, ['-e', '']).pid);
  expect(ends()).toBe(before + 3);
  rmSync(ticket);
  git('reset', '-q', '--hard', 'HEAD~4');
});

test('a session is told once each time the trunk moves on without its branch', () => {
  const git = (at, ...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: at, stdio: 'ignore' });
  const moves = (at, text) => { writeFileSync(path.join(at, 'bank.txt'), text); git(at, 'add', '.'); git(at, 'commit', '-q', '-m', `The bank, ${text}`); };
  const looks = (at = tree) => run({ hook_event_name: 'PreToolUse', session_id: 'late', tool_input: { command: 'git status' } }, at);
  expect(looks()).toBe('');
  moves(repo, 'steep');
  expect(looks().additionalContext).toMatch(/1 commit your branch lacks.*The bank, steep.*merges by itself/);
  expect(looks().permissionDecision).toBeUndefined();
  expect(looks()).toBe('');
  expect(looks(repo)).toBe('');
  moves(tree, 'low');
  moves(repo, 'high');
  git(repo, 'pack-refs', '--all');
  expect(run({ hook_event_name: 'SessionStart', session_id: 'late' }).additionalContext).toMatch(/2 commits your branch lacks.*conflict in bank\.txt\./);
  expect(looks().additionalContext).toContain('conflict in bank.txt.');
  git(repo, 'reset', '-q', '--hard', 'HEAD~2');
});

test('the docs are checked once each time the trunk has moved, and what is wrong is told to their session, once', () => {
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: repo, stdio: 'ignore' });
  const program = path.join(repo, 'scripts', 'docsCheck.mjs');
  const told = () => { expect(run({ hook_event_name: 'Stop' }, repo)).toBe(''); return notes().filter((n) => n.to === 'doc'); };
  const known = (text) => { writeFileSync(path.join(repo, 'docs', 'KNOWLEDGE.md'), text); git('add', 'docs'); git('commit', '-q', '-m', 'Docs'); };
  mkdirSync(path.join(repo, 'docs'));
  known('[gone](gone.md)');
  // (Without its program, as in a main folder older than it, nothing is said.)
  expect(told()).toHaveLength(0);
  cpSync(path.join(import.meta.dirname, 'docsCheck.mjs'), program);
  expect(told()).toHaveLength(1);
  expect(told()).toHaveLength(1);
  expect(told()[0]).toMatchObject({ from: 'docs-check' });
  expect(told()[0].text).toContain('docs/KNOWLEDGE.md: a link leads nowhere, gone.md');
  // The same fault at the next merge: not told again; another one: told; put right: nothing.
  git('commit', '-q', '--allow-empty', '-m', 'Moss');
  expect(told()).toHaveLength(1);
  known('[lost](lost.md)');
  expect(told()).toHaveLength(2);
  known('nothing');
  expect(told()).toHaveLength(2);
  rmSync(program);
  git('reset', '-q', '--hard', 'HEAD~4');
});

test('a list of the game too long is told as it is committed or handed over, to the session that changed it alone', () => {
  const git = (at, ...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: at, stdio: 'ignore' });
  const page = (at, name) => { mkdirSync(path.join(at, 'docs'), { recursive: true }); writeFileSync(path.join(at, 'docs', 'IN_THE_GAME.md'), `## 1. The land\n\n- **${name}**: x\n`); };
  const keep = (at) => { git(at, 'add', 'docs'); git(at, 'commit', '-q', '-m', 'The list'); };
  const does = (command) => JSON.stringify(run({ hook_event_name: 'PreToolUse', session_id: 'list', tool_input: { command } }, tree));
  const long = 'Go through the wormhole on a bar, as one likes';
  const tip = (at) => execFileSync('git', ['rev-parse', 'HEAD'], { cwd: at, encoding: 'utf8' }).trim();
  const were = [repo, tree].map((at) => [at, tip(at)]);
  const catchUp = () => git(tree, 'merge', '-q', '--no-edit', 'rust-conversion');
  page(repo, 'Lakes');
  keep(repo);
  catchUp();
  const begun = tip(tree);
  does('git status');
  page(tree, long);
  // (Without its program nothing is said of it, and the rest goes on.)
  expect(does('git commit -am x')).not.toContain('letters');
  expect(run({ hook_event_name: 'PreToolUse', session_id: 'list', tool_input: { command: 'cargo build' } }, tree).permissionDecision).toBe('deny');
  cpSync(path.join(import.meta.dirname, 'docsCheck.mjs'), path.join(repo, 'scripts', 'docsCheck.mjs'));
  expect(does('git commit -am x')).toContain(`letters, 40 at most, the rest after the colon: ${long}`);
  expect(does('git status')).not.toContain('letters');
  keep(tree);
  expect(does('node F:/x/scripts/turn.mjs --who=list --to=merging --say=done')).toContain(long);
  page(tree, 'Rivers');
  expect(does('git commit -am x')).not.toContain('letters');
  // (Another's, come in with the trunk: not this session's to mend.)
  git(tree, 'reset', '-q', '--hard', begun);
  page(repo, long);
  keep(repo);
  catchUp();
  expect(does('git commit -am x')).not.toContain('letters');
  for (const [at, was] of were) git(at, 'reset', '-q', '--hard', was);
  rmSync(path.join(repo, 'scripts', 'docsCheck.mjs'));
});

test('files of code read by hundreds of lines are told from the rest', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'wide-'));
  mkdirSync(path.join(at, 'rust'));
  for (const f of ['rust/a.rs', 'b.md', 'c.mjs']) writeFileSync(path.join(at, f), 'x\n'.repeat(400));
  writeFileSync(path.join(at, 'few.rs'), 'x\n'.repeat(40));
  const lines = (line) => wideReads(line, at).map((f) => f.lines);
  try {
    for (const line of ['cat rust/a.rs', 'cd rust && cat a.rs', 'cat c.mjs | cut -c1-200', "sed -n '1,$p' rust/a.rs", `cat "${at}/rust/a.rs" 2>/dev/null`]) expect([line, lines(line)]).toEqual([line, [400]]);
    expect(lines('sed -n 20,300p rust/a.rs')).toEqual([281]);
    expect(lines("sed -n '1,150p;200,320p' rust/a.rs")).toEqual([271]);
    expect(lines('cat rust/a.rs | head -300; head -n 260 c.mjs')).toEqual([300, 260]);
    for (const line of ['cat few.rs b.md', 'sed -n 1,250p rust/a.rs', 'cat rust/a.rs | grep x', 'cat rust/a.rs | head', 'cat rust/a.rs > c.mjs', 'cat $S/a.rs', "sed -i 's/x/y/' rust/a.rs", 'grep -n x rust/a.rs', 'cat gone.rs', 'git log | head -400']) expect([line, lines(line)]).toEqual([line, []]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a file read wide has its outline spoken of once, and what was in hand is given back after a summing up', () => {
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: tree, stdio: 'ignore' });
  const looks = (command, at = tree) => run({ hook_event_name: 'PreToolUse', session_id: 'reads', tool_input: { command } }, at).additionalContext;
  const wide = 'cat rust/moss.rs';
  writeFileSync(path.join(tree, 'rust', 'moss.rs'), `/// Grows.\nfn grow() {}\n${'// x\n'.repeat(300)}`);
  git('add', '.');
  git('commit', '-q', '-m', 'Moss, not built yet');
  writeFileSync(path.join(tree, 'rust', 'fern.rs'), 'fn unrolls() {}\n');
  looks('git status');
  expect(looks(wide)).toMatch(/^302 lines of moss\.rs at once\. .*scripts\/piece\.mjs <file>/);
  expect(looks(wide)).toBeUndefined();
  // (Summed up: said again, and its files in short, the uncommitted and the committed, once.)
  expect(run({ hook_event_name: 'SessionStart', source: 'compact', session_id: 'reads' }).additionalContext).toContain('scripts/piece.mjs <file>');
  const back = looks(wide);
  expect(back).toMatch(/lines of moss\.rs at once/);
  expect(back).toMatch(/changing before the summing up[\s\S]*rust\/moss\.rs \(302 lines\)\n +2 fn grow\(\) {2}\/\/ Grows/);
  expect(back).toContain('1 fn unrolls()');
  expect(back.length).toBeLessThan(10_000);
  expect(looks('git status')).toBeUndefined();
  // (A start of another kind gives nothing back.)
  run({ hook_event_name: 'SessionStart', source: 'resume', session_id: 'reads' });
  expect(looks('git status')).toBeUndefined();
  rmSync(path.join(tree, 'rust', 'fern.rs'));
  git('reset', '-q', '--hard', 'HEAD~1');
});

test('what it cannot read never stops a session', () => {
  expect(run('not json')).toBe('');
});

test('the plan\'s figures are asked of one session an hour, where there is an overview to tell', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'plan-'));
  const turns = path.join(at, 'turns');
  mkdirSync(turns);
  try {
    expect(planAsked('F:/r', turns, 'sea', 1e12)).toBeUndefined();
    mkdirSync(path.join(at, 'overview'));
    writeFileSync(path.join(at, 'overview', 'told.jsonl'), '');
    expect(planAsked('F:/r', turns, 'sea', 1e12)).toContain('node F:/r/scripts/tell.mjs --who=sea --plan=');
    expect(planAsked('F:/r', turns, 'land', 1e12 + 59 * 60_000)).toBeUndefined();
    expect(planAsked('F:/r', turns, 'land', 1e12 + 60 * 60_000)).toContain('--who=land');
    // On the week's last day, every twenty minutes.
    const from = 1e12 + 60 * 60_000;
    writeFileSync(path.join(at, 'overview', 'told.jsonl'), `${JSON.stringify({ at: 1e12, plan: 89, resets: from + 20 * 36e5, of: '' })}\n`);
    expect(planAsked('F:/r', turns, 'land', from + 19 * 60_000)).toBeUndefined();
    expect(planAsked('F:/r', turns, 'land', from + 20 * 60_000)).toContain('--who=land');
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('the plan\'s pace is told as a session starts and once at each change, with what is its own for the day, and never an old one', () => {
  const turns = mkdtempSync(path.join(os.tmpdir(), 'pace-'));
  const now = Date.UTC(2026, 11, 26, 12);
  const pace = (level, more = {}) => writeFileSync(path.join(turns, 'pace.json'), JSON.stringify({ level, at: now, used: 46, day: 13, may: 19, goal: 99, from: 7, another: 4, shares: { a: [15, 3] }, ...more }));
  const says = (id, anew = false, who = 'sea') => paceTold(turns, id, () => who, now, anew);
  try {
    expect(says('a', true)).toBeUndefined();
    pace('usual');
    expect(says('a', true)).toBeUndefined();
    pace('more');
    expect(says('a')).toMatch(/46 % used, 13 % in the last 24 hours, 19 % a day.*goal of 99 %. So there is room[^]*waste/);
    expect(says('a')).toBeUndefined();
    expect(says('a', true)).toContain('there is room');
    pace('save');
    const save = says('a');
    expect(save).toMatch(/Yours may take 1.5 % of it today; 0.3 % is gone. So go easy[^]*What the owner asked today; the piece in hand; bugs[^]*the first four[^]*Quality never gives/);
    expect(save.length).toBeLessThan(1300);
    expect(says('new')).toContain('Yours may take 0.4 % of it today; nothing is gone');
    // Half of it, then all of it, once each; from nothing the next day.
    pace('save', { shares: { a: [15, 7] } });
    expect(says('a')).toBeUndefined();
    pace('save', { shares: { a: [15, 8] } });
    expect(says('a')).toBe("The Claude plan's pace: Yours may take 1.5 % of it today; 0.8 % is gone. That is half of it, or more.");
    expect(says('a')).toBeUndefined();
    pace('save', { shares: { a: [15, 15] } });
    expect(says('a')).toContain('That is all of it: finish the piece in hand');
    expect(says('a')).toBeUndefined();
    pace('save', { from: 8, shares: { a: [15, 1] } });
    expect(says('a')).toBeUndefined();
    pace('save', { from: 8, shares: { a: [15, 9] } });
    expect(says('a')).toContain('half of it');
    // No amount where nobody is to ease; the waste is spoken of all the same.
    pace('usual', { shares: { a: [15, 15] } });
    expect(says('a')).toMatch(/goal of 99 %. So all is as usual.\n- What is saved is waste/);
    // The sessions the owner favours keep their pace.
    writeFileSync(path.join(turns, 'favour.json'), '{"tags":["World"],"whos":["sea"]}');
    pace('tight');
    expect(says('a')).toMatch(/keep your pace: the owner favours[^]*waste/);
    expect(says('b', false, 'land')).toMatch(/go much easier[^]*the first three/);
    // An old one, one of an overview of before that tells no amounts, and one half written.
    pace('more', { at: now - 4 * 36e5 });
    expect(says('a')).toBeUndefined();
    pace('save', { shares: undefined, another: undefined, from: undefined });
    expect(says('b', false, 'land')).toMatch(/goal of 99 %. So go easy/);
    expect(says('b', false, 'land')).toBeUndefined();
    writeFileSync(path.join(turns, 'pace.json'), '{"lev');
    expect(says('a')).toBeUndefined();
  } finally {
    rmSync(turns, { recursive: true, force: true });
  }
});

test('a plan nearly used up is landed, the overview open or not, and once it starts again all go on', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'land-'));
  const turns = path.join(at, 'turns');
  const [now, H] = [Date.UTC(2026, 11, 26, 18), 36e5];
  const resets = now + 10 * H;
  mkdirSync(turns);
  mkdirSync(path.join(at, 'overview'));
  const told = (...plans) => writeFileSync(path.join(at, 'overview', 'told.jsonl'), plans.map(([ago, plan, to = resets]) => `${JSON.stringify({ at: now - ago * H, plan, resets: to, of: '' })}\n{"plan":99,"resets":${to},"of":"Fable"}\n`).join(''));
  const pace = (level, used, when) => writeFileSync(path.join(turns, 'pace.json'), JSON.stringify({ level, at: when, used, day: 16, may: 4, goal: 100, times: 80 }));
  const says = (id, when = now, anew = false) => paceTold(turns, id, () => 'sea', when, anew);
  try {
    // 16 % a day: three hours of it are 2 %.
    told([23, 80], [1, 96]);
    expect(says('a')).toBeUndefined();
    told([23, 80], [1, 96], [0, 97]);
    expect(says('a')).toMatch(/97 % of the week[^]*Finish the piece in hand[^]*Begin nothing after it[^]*starts again on (Sat|Sun)[a-z]+/);
    expect(says('a', now + H)).toBeUndefined();
    expect(says('a', now + H, true)).toContain('So land');
    // 40 % a day: 95 is three hours from the end; past it, one told so goes on only five hours from it.
    told([20, 60], [0, 94]);
    expect(says('b')).toBeUndefined();
    told([20, 60], [0, 95]);
    expect(says('b')).toContain('95 % of the week');
    told([20, 60], [0, 93]);
    expect(says('b')).toBeUndefined();
    told([20, 60], [0, 90]);
    expect(says('b')).toContain('go on with your work');
    // What the overview reckons since counts; two readings of one hour say no pace.
    told([0.5, 94], [0, 96]);
    expect(says('c')).toBeUndefined();
    pace('save', 97, now + H / 2);
    expect(says('c', now + H / 2)).toContain('97 % of the week');
    // The week starts again: what was reckoned before it is worth nothing.
    expect(says('c', resets + 1)).toContain('go on with your work');
    expect(says('c', resets + 1)).toBeUndefined();
    expect(says('d', resets + 1)).toBeUndefined();
    pace('save', 0, resets + H);
    expect(says('a', resets + H)).toContain('Its pace now: go easy');
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});
