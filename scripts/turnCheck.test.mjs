import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test, vi } from 'vitest';
import { MENDS_MS, mayStart, placed, places } from './turn.mjs';
import { anew, builds, errors, textOf, told } from './turnCheck.mjs';

vi.setConfig({ testTimeout: 200_000 });
const here = import.meta.dirname;
const WRONG = "overview\\src\\pages\\turns.rs:78:22: error[E0433]: cannot find type `UiBuilder` in this scope";

test('the Rust code of a job is found by its command and by the scripts it runs, where they go', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'check-'));
  try {
    mkdirSync(path.join(at, 'own', 'rust'), { recursive: true });
    writeFileSync(path.join(at, 'own', 'rust', 'Cargo.toml'), '');
    mkdirSync(path.join(at, 'web'));
    const own = path.join(at, 'own').replaceAll('\\', '/');
    writeFileSync(path.join(at, 'a.sh'), 'cd rust\ncargo clippy -p x && cargo test\n');
    expect(textOf(['bash', path.join(at, 'a.sh')])).toContain('cargo clippy');
    expect(builds('cargo build --profile live', own)).toBe(own);
    expect(builds('cd rust; cargo +nightly test', own)).toBe(own);
    expect(builds('node ../scripts/rustTests.mjs desk:lib', own)).toBe(own);
    for (const words of ['--all desk:lib', '"desk:lib"', '--all --again world']) expect(builds(`node ../scripts/rustTests.mjs ${words}`, own)).toBe(own);
    expect([builds('node ../scripts/rustTests.mjs --list desk', own), builds('node ../scripts/rustTests.mjs', own)]).toEqual([undefined, undefined]);
    // A script that hands on what it is given; not one whose parts have arguments of their own.
    writeFileSync(path.join(at, 'part.sh'), 'cd rust\nnode rustTests.mjs "$@"\n');
    expect(textOf(['bash', path.join(at, 'part.sh'), 'desk:lib', 'world'])).toContain('rustTests.mjs desk:lib world');
    expect(told('echo $2 $3', ['a', 'b'])).toBe('echo b $3');
    expect(told('run() { cargo test "$@"; }\nrun $1', ['a'])).toBe('run() { cargo test "$@"; }\nrun $1');
    expect(textOf(['node', path.join(here, 'rustTests.mjs'), 'desk'])).not.toContain('import');
    expect(builds(`cd "${own}/rust" && cargo t`, path.join(at, 'web'))).toBe(own);
    expect([builds('cargo fmt', own), builds('npx vitest run', own), builds('cargo build', path.join(at, 'web'))]).toEqual([undefined, undefined, undefined]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('one checkout\'s crates never pass for another\'s: what is known of them goes as it changes, the others\' crates stay', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'anew-'));
  try {
    const known = path.join(at, 'into', 'live', '.fingerprint');
    const [a, b] = ['a', 'b'].map((r) => path.join(at, r));
    for (const r of [a, b]) {
      mkdirSync(path.join(r, 'rust', 'sea'), { recursive: true });
      writeFileSync(path.join(r, 'rust', 'sea', 'Cargo.toml'), '[package]\nname = "sea"\n');
    }
    const all = ['sea-0123456789abcdef', 'sea-ice-0123456789abcdef', 'wgpu-0123456789abcdef'];
    const looked = (root) => {
      for (const f of all) mkdirSync(path.join(known, f), { recursive: true });
      anew(path.join(at, 'into'), root);
      return readdirSync(known);
    };
    expect([looked(a), looked(a), looked(b), looked(b), looked(a)]).toEqual([all.slice(1), all, all.slice(1), all, all.slice(1)]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('what does not compile is told once each, warnings and cargo\'s own troubles left out', () => {
  expect(errors(`${WRONG}\r\n${WRONG}\na.rs:1:2: warning: unused\nerror: could not compile \`overview\` (lib) due to 1 previous error\nb.rs:3:4: error: expected one of\n`)).toEqual([WRONG, 'b.rs:3:4: error: expected one of']);
  expect(errors('error: failed to download `x`\nerror: could not find `Cargo.toml`')).toEqual([]);
});

test('what is being mended keeps its place, number and all; what would use it waits, and holds nobody back', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'place-'));
  try {
    const place = { id: '5-1', who: 'sea', root: 'r', kind: 'build', asked: 5, at: 1000 };
    writeFileSync(path.join(at, '5-1.place'), JSON.stringify(place));
    const me = (more) => ({ id: '9-2', who: 'sea', root: 'r', kind: 'build', asked: 9, ...more });
    for (const other of [{ who: 'land' }, { root: 's' }, { kind: 'tests' }, { timing: true }]) expect(placed(at, me(other), 2000)).toBe(undefined);
    const again = me();
    expect([placed(at, again, 2000), again.id, again.asked, places(at, 2000).length]).toEqual([path.join(at, '5-1.place'), '5-1', 5, 1]);
    writeFileSync(path.join(at, '5-1.place'), JSON.stringify(place));
    expect([places(at, 1000 + MENDS_MS), existsSync(path.join(at, '5-1.place'))]).toEqual([[], false]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
  const pictures = { id: 'p', who: 'sea', root: 'r', kind: 'pictures', asked: 6, mends: true };
  const other = { id: 'o', who: 'land', root: 's', kind: 'tests', asked: 7 };
  expect([mayStart([pictures, other], 'p', 10), mayStart([pictures, other], 'o', 10)]).toEqual([false, true]);
});

/** A repository with Rust code, the turns taken by another's job, and a cargo that says `said` and ends so. */
function trial(said, code) {
  const at = mkdtempSync(path.join(os.tmpdir(), 'checked-'));
  const [repo, turns] = [path.join(at, 'repo'), path.join(at, 'turns')];
  mkdirSync(path.join(repo, 'rust'), { recursive: true });
  mkdirSync(turns);
  writeFileSync(path.join(repo, 'rust', 'Cargo.toml'), '');
  const git = (...a) => execFileSync('git', ['-C', repo, '-c', 'user.name=a', '-c', 'user.email=a@example.com', ...a], { stdio: 'ignore' });
  git('init', '-q');
  git('add', '-A');
  git('commit', '-qm', 'one');
  const holder = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore' });
  for (const k of [1, 2]) writeFileSync(path.join(turns, `${k}.ticket`), JSON.stringify({ id: String(k), who: 'land', kind: 'tests', pid: holder.pid, asked: k, started: k, what: 'x' }));
  const cargo = path.join(at, 'cargo.mjs');
  writeFileSync(cargo, `process.stderr.write(${JSON.stringify(said)}); process.exit(${code});`);
  writeFileSync(path.join(at, 'job.sh'), '# cargo build\n');
  const env = { ...process.env, STARGATE_TURNS: turns, STARGATE_CARGO: JSON.stringify([process.execPath, cargo]) };
  const asks = (...own) => {
    // (The job says that it ran; its script only that it builds.)
    const child = spawn(process.execPath, [path.join(here, 'turn.mjs'), '--who=sea', '--kind=build', '--for=a trial, one minute', ...own, '--', process.execPath, '-e', 'console.log("it ran")', path.join(at, 'job.sh')], { cwd: repo, env });
    const out = { said: '', child };
    for (const s of [child.stdout, child.stderr]) s.setEncoding('utf8').on('data', (d) => (out.said += d));
    out.over = new Promise((r) => child.on('close', r));
    return out;
  };
  // (What held the job to its share of the computer lets go of the folder a moment after it: waited for, and no failure of the test's.)
  const clear = async () => {
    holder.kill();
    for (let k = 0; k < 40; k++) {
      try {
        return rmSync(at, { recursive: true, force: true });
      } catch {
        await new Promise((r) => setTimeout(r, 250));
      }
    }
  };
  return { turns, asks, clear, free: () => [1, 2].forEach((k) => rmSync(path.join(turns, `${k}.ticket`), { force: true })) };
}

test('for real: what does not compile is told while it waits, and has its place again once asked again', async () => {
  const t = trial(`${WRONG}\n`, 101);
  try {
    const first = t.asks();
    expect(await first.over).toBe(1);
    expect(first.said).toMatch(/NOT RUN: it does not compile[\s\S]*cannot find type `UiBuilder`/);
    expect(first.said).not.toContain('it ran');
    const place = readdirSync(t.turns).find((f) => f.endsWith('.place'));
    expect(JSON.parse(readFileSync(path.join(t.turns, 'checks.jsonl'), 'utf8'))).toMatchObject({ who: 'sea', wrong: 1 });
    const again = t.asks('--unchecked');
    await vi.waitFor(() => expect(again.said).toContain('back in the place it had in line'), { timeout: 90_000 });
    expect(existsSync(path.join(t.turns, place.replace('.place', '.ticket')))).toBe(true);
    t.free();
    expect(await again.over).toBe(0);
    expect(again.said).toContain('it ran');
    expect(readdirSync(t.turns).filter((f) => /place|checked|ticket|lock/.test(f))).toEqual([]);
  } finally {
    await t.clear();
  }
});

test('for real: what compiles, or what cargo itself fails at, waits on and runs', async () => {
  for (const [said, code, lines] of [['', 0, 1], ['error: failed to download `x`\n', 101, 0]]) {
    const t = trial(said, code);
    try {
      const job = t.asks();
      if (lines) await vi.waitFor(() => expect(existsSync(path.join(t.turns, 'checks.jsonl'))).toBe(true), { timeout: 90_000 });
      else await new Promise((r) => setTimeout(r, 3000));
      expect(job.child.exitCode).toBe(null);
      t.free();
      expect(await job.over).toBe(0);
      expect(job.said).toContain('it ran');
    } finally {
      await t.clear();
    }
  }
});

test('of a script in parts, the one asked for, and a command kept under a name where it is called', () => {
  const text = 'R="node F:/s/rustTests.mjs"\ncase $1 in\n1) $R draw world:tried ;;\n2|b) ${R} desk:sea ;;\nesac\necho done';
  expect(told(text, ['1'])).toBe('R=\n $R draw world:tried \necho done'.replace('$R', 'node F:/s/rustTests.mjs'));
  expect(told(text, ['b'])).toContain('rustTests.mjs desk:sea');
  expect(told(text, ['b'])).not.toContain('draw');
  // Not known which: all of them. A name given twice, or by another, is left as it is.
  expect(told(text, [])).toMatch(/draw[^]*desk:sea/);
  expect(told('R="cargo test"\n$R\nR="cargo run"\n$R')).toBe('R="cargo test"\n$R\nR="cargo run"\n$R');
  expect(told('R="cargo test -p $C"\n$R')).toBe('R="cargo test -p $C"\n$R');
});
