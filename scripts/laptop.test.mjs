import { spawn } from 'node:child_process';
import { closeSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, openSync, readFileSync, readdirSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { expect, test, vi } from 'vitest';
import { SHUT, answers, asks, away, beside, big, card, cut, doubtful, draws, free, gaveBack, goes, heard, keeps, knows, laptop, later, loses, lots, may, named, needs, pack, sideOf, stays, wasLost } from './laptop.mjs';
import { advice, hidden, parts, split } from './laptopAdvice.mjs';
import { CARD_MB, cards, keepCard } from './laptopCard.mjs';
import { ours, putBack } from './laptopCargo.mjs';
import { LIST, fell, pictured } from './laptopDrive.mjs';
import { DRIVEN, begins, called, carded, cleared, faded, held, joined, nobodys, opens, over, program, says, take, tells, written, wrote } from './laptopThere.mjs';
import { here, mayStart } from './turn.mjs';
import { textOf } from './turnCheck.mjs';
import { wanted } from './turnTests.mjs';

vi.setConfig({ testTimeout: 30_000 });
const within = async (work) => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'laptop-'));
  try {
    return await work(at);
  } finally {
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
};
const put = (root, files) => Object.entries(files).forEach(([p, text]) => {
  mkdirSync(path.dirname(path.join(root, p)), { recursive: true });
  writeFileSync(path.join(root, p), text);
});
const treeOf = (files) => new Map(Object.entries(files).map(([p, text]) => [p, `h${text}`]));

test('what changed of a checkout is sent, and only that; what is gone here goes there', () => within((at) => {
  const [root, base] = [path.join(at, 'here'), path.join(at, 'there')];
  const src = path.join(base, 'w', 'sea', 'src');
  const first = { 'rust/a.rs': 'one', 'rust/deep/bé.rs': 'two', 'x.png': 'three\n\n' };
  put(root, first);
  const all = pack(root, treeOf(first), held(base, 'sea'));
  expect(all.count).toBe(3);
  take(base, 'sea', all.packed);
  expect(readFileSync(path.join(src, 'rust/deep/bé.rs'), 'utf8')).toBe('two');
  expect(pack(root, treeOf(first), held(base, 'sea'))).toBeUndefined();
  // An older file put back is as new there: cargo goes by the time.
  utimesSync(path.join(src, 'rust/a.rs'), new Date(0), new Date(0));
  put(root, { 'rust/a.rs': 'older' });
  utimesSync(path.join(root, 'rust/a.rs'), new Date(1000), new Date(1000));
  rmSync(path.join(root, 'x.png'));
  const next = { 'rust/a.rs': 'older', 'rust/deep/bé.rs': 'two' };
  const some = pack(root, treeOf(next), held(base, 'sea'));
  expect(some.count).toBe(2);
  const before = Date.now() - 2000;
  take(base, 'sea', some.packed);
  expect(readFileSync(path.join(src, 'rust/a.rs'), 'utf8')).toBe('older');
  expect(readdirSync(src)).toEqual(['rust']);
  expect(existsSync(path.join(src, 'x.png'))).toBe(false);
  expect(held(base, 'sea')).toEqual(Object.fromEntries(treeOf(next)));
  utimesSync(path.join(base, 'w', 'sea', 'tree.json'), new Date(before), new Date(before));
}));

test('nothing is written outside a checkout, and one sent in part is sent again whole', () => within((base) => {
  const of = (files, tree) => { const root = path.join(base, 'in', 'here'); put(root, files); return pack(root, treeOf(files), tree ?? {}); };
  take(base, 'sea', of({ 'a.rs': 'one' }).packed);
  expect(() => take(base, 'sea', of({ '../out.rs': 'two' }).packed)).toThrow('outside');
  expect(existsSync(path.join(base, 'w', 'sea', 'out.rs'))).toBe(false);
  expect(held(base, 'sea')).toEqual({});
}));

test('room is made by the checkouts longest unused, never the one that is to run', () => within((base) => {
  for (const [k, n] of ['old', 'older', 'mine', 'new'].entries()) {
    put(path.join(base, 'w', n), { 'tree.json': '{}' });
    const at = new Date(1e12 + [2, 1, 0, 3][k] * 1e6);
    utimesSync(path.join(base, 'w', n, 'tree.json'), at, at);
  }
  let room = 30;
  expect(cleared(base, 'mine', () => (room += 5))).toEqual(['older']);
  expect(cleared(base, 'mine', () => 99)).toEqual([]);
  expect(cleared(base, 'mine', () => 0)).toEqual(['old', 'new']);
  expect(readdirSync(path.join(base, 'w'))).toEqual(['mine']);
}));

test('only a job that does nothing but tests of the crates that need no more than their checkout goes there', () => {
  const run = 'node F:/x/scripts/rustTests.mjs';
  const of = (text, env = {}) => goes(wanted(text), env);
  const may = [`${run} world:sea sim --all`, `bash -c ${run} world 2>&1 | tail -5`, `bash -c cd /f/x/rust && ${run} sim; echo done`, `bash a.sh\nset -e\n${run} sim > out.txt`];
  expect(may.map((t) => of(t))).toEqual([true, true, true, true]);
  const not = [`${run} world overview:lib`, `${run} world | node b.mjs --x`, `cargo build && ${run} world`, `${run} world && node b.mjs --long`, `${run} --all`];
  expect(not.map((t) => of(t))).toEqual(not.map(() => false));
  // (Since the same day, by scripts/laptopCargo.mjs: two calls, or cargo's own.)
  expect([`${run} world; ${run} sim`, 'cargo test -p world'].map((t) => of(t))).toEqual([true, true]);
  // Answers kept anew are written here.
  expect(of(`${run} world`, { STARGATE_KEEP: '1' })).toBe(false);
  expect(named('F:/x/real planets')).toMatch(/^real-planets-[0-9a-f]{6}$/);
  expect(named('F:/x/sea')).not.toBe(named('F:/y/sea'));
});

test('it is told in a file of its own, and switched off by another', () => within((dir) => {
  expect(laptop(dir)).toBeUndefined();
  writeFileSync(path.join(dir, 'laptop.json'), JSON.stringify({ host: 'l', address: '127.0.0.1', folder: 'D:/x' }));
  expect(laptop(dir).host).toBe('l');
  writeFileSync(path.join(dir, 'laptop-off.json'), '{}');
  expect(laptop(dir)).toBeUndefined();
}));

test('only a tests\' script that knows of it sends its work there', () => within((dir) => {
  mkdirSync(path.join(dir, 'old', 'scripts'), { recursive: true });
  mkdirSync(path.join(dir, 'old', 'rust'));
  writeFileSync(path.join(dir, 'old', 'scripts', 'rustTests.mjs'), 'cargo();');
  writeFileSync(path.join(dir, 'old', 'scripts', 'laptop.mjs'), 'one();');
  const own = path.join(import.meta.dirname, 'rustTests.mjs').replaceAll('\\', '/');
  expect(['node ../scripts/rustTests.mjs sim', `node ${own} sim`, `node ${own.replace(/^([A-Z]):/i, '/$1')} sim`, `bash -c "node ${own} sim"`, 'node scripts/rustTests.mjs sim', 'ls'].map((c) => knows(c, path.join(dir, 'old', 'rust')))).toEqual([false, true, true, true, false, false]);
  // The checkout's own, from the folder its script goes to first.
  const root = path.dirname(import.meta.dirname).replaceAll('\\', '/');
  expect([`cd ${root}/rust`, `cd ${path.join(dir, 'old').replaceAll('\\', '/')}/rust`].map((c) => knows(`bash a.sh\n${c}\nnode ../scripts/rustTests.mjs sim`, dir))).toEqual([true, false]);
}));

test('a script goes there where all that is heavy in it is tests or a search with no window', () => {
  const of = (...lines) => { const tests = wanted(['bash x.sh', ...lines].join('\n')); return [goes(tests, {}), big(tests)]; };
  const R = 'node F:/s/scripts/rustTests.mjs';
  // The long tests of a merge, in parts by night: both places; but the one with the jumper, whose flight does not fit in the card there, and so all of them in one.
  const part = (what) => of('# long.sh', "cd F:/w || exit 1", "git log -1 --format='of %h'", `${R} ${what} "$@"`);
  expect([part('desk:rings,ball,whole,memory'), part('desk:jumper,seamless')[0], part('long')[0]]).toEqual([[true, true], false, false]);
  expect(of('export CARGO_TARGET_DIR=F:/b/mine; cd rust', 'R() { timeout -k 5 580 cargo test --profile live -p world --test mere -- --nocapture 2>&1 | grep -v "Compiling\\|Running" | head -90; }', 'echo "== with; the mend"; R', 'git show HEAD:rust/a.wgsl > a.wgsl; R')).toEqual([true, false]);
  expect(of(`${R} world:lib > F:/out.txt 2>&1; tail -40 F:/out.txt | cut -c1-200`, `F:/b/live/tools.exe docs --check | tail -3`, `${R} desk:lib`)).toEqual([true, false]);
  expect(of('lo=1; for ((i = 0; i < ${#A[@]}; i++)); do cargo test -p world --test "${A[$i]}" | tail -${n:-13}; done; [ $((lo + 1)) -gt 1 ]')).toEqual([true, false]);
  expect(of('cargo run --profile live -p world --example gates -- 4 100000 300 swamp')).toEqual([true, true]);
  expect(of('cargo test --profile live -p desk --test memory')).toEqual([true, true]);
  expect(of('cargo test --profile live -p desk --test hud -- one_name')).toEqual([true, false]);
  expect(of('cargo run --profile live -p desk --bin desk -- --world=3000 --quiet --shot=../out/a.rgba')[0]).toBe(false); // (Its folder is another.)
  expect(of('cargo run --profile live -p desk --bin desk -- --world=3000 --quiet --shot=out/a.rgba')).toEqual([true, true]);
  // The card there does not hold the flight to a moon.
  expect([`${R} desk:sea,jumper`, `${R} desk`, 'cargo test -p desk', 'cargo test -p desk --test jumper'].map((l) => of(l)[0])).toEqual([false, false, false, false]);
  const no = ['cargo build --profile live -p world --example gates', 'cargo test -p overview', 'cargo run -p desk --bin desk', 'cargo test -p world --test a -- F:/out', 'F:/b/live/desk.exe --shot', 'node tools/drive.mjs out',
    'cargo test -p world; cargo clippy -p world --fix', 'cargo run -p tools -- wires', 'cargo check --manifest-path F:/a/Cargo.toml', 'STARGATE_KEEP=1 cargo test -p world', 'python x.py; cargo test -p world', 'bash other.sh; cargo test -p world', 'cargo test -p world; "$W/show"', 'node other.mjs; cargo test -p world', 'echo "$(cargo build)"; cargo test -p world'];
  expect(no.filter((l) => of(l)[0])).toEqual([]);
  // Since 2027-01-01: whether it compiles, of any crate, what the compiler advises, the docs' made pages and their check; they leave the other place open.
  const now = ['cargo check --profile live -p desk -p ascended --all-targets 2>&1 | grep error | head -30\n[ ${PIPESTATUS[0]} = 0 ] || exit 1', 'cargo clippy --workspace --all-targets -- -D warnings', 'cargo run -q --profile live -p tools -- docs; cargo run -q -p tools -- docs --check', `${R} launcher make world:lib`];
  expect(now.map((l) => of(l))).toEqual(now.map(() => [true, false]));
  expect(now.map((l) => draws(wanted(l)))).toEqual(now.map(() => false));
  expect([['test', '-p', 'world'], ['run', '-p', 'world'], ['test', '-p', 'world', '--', 'out=F:/x'], ['test'], ['test', '-p', 'world', '../x']].map((w) => typeof may(w))).toEqual(['undefined', 'string', 'string', 'string', 'string']);
});

test('of two that draw, one at a time is there: its card holds no more', () => {
  const of = (w) => draws(wanted(`node scripts/rustTests.mjs ${w}`));
  expect(['desk:rings', 'desk:lib,hud', 'ascended', 'world sim desk:globe'].map(of)).toEqual([true, true, true, true]);
  expect(['desk:lib', 'world:suns,places', 'draw:lib ui:lib sim'].map(of)).toEqual([false, false, false]);
  expect(['cargo test -p desk --test light', 'cargo test -p desk --lib told', 'cargo run -p world --example gates'].map((c) => draws(wanted(c)))).toEqual([true, false, false]);
  const t = (id, more) => ({ id, root: id, far: true, asked: Number(id), lasts: 1, ...more });
  const there = t('0', { away: true, started: 1, draws: true });
  // (It holds back nobody who does not.)
  const line = [there, t('1', { draws: true }), t('2')];
  expect(['1', '2'].filter((id) => free(line, { id }))).toEqual(['2']);
  expect(free([{ ...there, draws: undefined }, ...line.slice(1)], { id: '1' })).toBe(true);
});

test('two that draw go together where what each was measured to take fits its card', () => within((dir) => {
  const said = (words) => `     Running tests\\hud.rs\ntest result: ok.\n${words}\n`;
  keepCard(dir, 'desk', said('[laptop] graphics memory, MB: hud=1000 screens=0 sea=2400'), []);
  keepCard(dir, 'desk', said('[laptop] graphics memory, MB: hud=800 trees=500'), ['trees']);
  keepCard(dir, 'desk', 'nothing of it', ['hud']);
  const known = cards(dir, dir);
  // The most of its last times and a tenth; never measured, or failed as it was: without end.
  expect(['hud', 'screens', 'sea', 'trees'].map((u) => known.mb(`desk:${u}`))).toEqual([1100, 0, 2640, Infinity]);
  const of = (text) => card(wanted(text), known);
  const R = 'node scripts/rustTests.mjs';
  expect([`${R} desk:lib,hud,screens world`, `${R} desk:hud,sea`, `${R} desk:hud,trees`, `${R} world sim`, 'cargo test -p desk --test hud one', 'cargo test -p desk', 'cargo clippy -p desk', `${R} desk:hud; node tools/drive.mjs out --build --do=a.txt`].map(of)).toEqual([1100, 2640, Infinity, 0, 1100, Infinity, 0, Infinity]);
  // A crate whole, by the programs its checkout has.
  for (const f of ['hud.rs', 'common/mod.rs', 'sea/main.rs']) put(path.join(dir, 'rust', 'ui', 'tests'), { [f]: '' });
  keepCard(dir, 'ui', '[laptop] graphics memory, MB: hud=100 sea=300');
  expect([card(wanted(`${R} ui`), cards(dir, dir)), known.units('draw')]).toEqual([330, undefined]);
  const t = (id, mb) => ({ id, root: id, far: true, asked: Number(id), lasts: 1, draws: true, card: mb });
  const beside = (a, b) => free([{ ...t('0', a), away: true, started: 1 }, t('1', b)], { id: '1' });
  expect([beside(1100, 1900), beside(1100, 1901), beside(1100), beside(undefined, 0)]).toEqual([true, false, false, false]);
  // One that failed with another beside it is alone again.
  keepCard(dir, 'desk', '[laptop] graphics card shared', ['hud']);
  expect(cards(dir).mb('desk:hud') > CARD_MB).toBe(true);
}));

test('what a run says is read as it is written: what is not filled yet is left for the next time, but for the last', () => within((at) => {
  const file = path.join(at, 'said.txt');
  writeFileSync(file, 'one\n\0\0\0\0');
  const from = openSync(file, 'r');
  try {
    const more = written(from);
    expect([String(more()), more()]).toEqual(['one\n', undefined]);
    writeFileSync(file, 'one\ntwo\n\0');
    expect([String(more()), more(), String(more(true)), more(true)]).toEqual(['two\n', undefined, '\0', undefined]);
  } finally {
    closeSync(from);
  }
}));

test('what each program takes of the card is told apart there, and nobody\'s where two drew', () => {
  let at = 0;
  const c = carded(() => at);
  expect(c.told(false)).toBe('');
  c.mb(50);
  c.hears('   Compiling desk v0\n     Running unittests src\\lib.rs (D:\\t\\desk-0123456789abcdef.exe)\n     Running tests\\hud.rs (D:\\t\\hud-0123456789abc');
  c.hears('def.exe)\n');
  // (What the one before still held.)
  c.mb(900);
  at = 600;
  [300, 700, 500, NaN].forEach(c.mb);
  c.hears('     Running unittests src\\main.rs (D:\\t\\desk-0123456789abcdef.exe)\n');
  expect(c.told(false)).toBe('[laptop] graphics memory, MB: lib=0 hud=700 bin-desk=0\n');
  expect(c.told(true)).toBe('[laptop] graphics card shared\n');
});

test('a job told to stay here does so only where it draws, was given back, or its folder\'s last failed there', () => {
  const [me, now] = [{ root: 'a' }, 1e9];
  const of = (why, text, past = []) => stays(why, me, wanted(text), past, now);
  const [sums, pictures] = ['node scripts/rustTests.mjs world:lib', 'node tools/drive.mjs out --build --do=a.txt'];
  const failed = { away: true, code: 1, root: 'a', ended: now - 1000 };
  expect([of('1', sums), of('back', sums), of('1', pictures), of('1', 'node scripts/rustTests.mjs desk:hud')]).toEqual([false, true, true, true]);
  expect([failed, { ...failed, root: 'b' }, { ...failed, code: 0 }, { ...failed, ended: 0 }, { ...failed, away: undefined }].map((d) => of('1', sums, [d]))).toEqual([true, false, false, false, false]);
  // Said by its own script as by its command.
  const script = `export STARGATE_HERE=1 CARGO_TARGET_DIR=F:/b\n${sums}`;
  expect([keeps(script), keeps(sums), goes(wanted(script), {}), goes(wanted(`STARGATE_KEEP=1 ${sums}`), {})]).toEqual(['1', undefined, true, false]);
});

test('one that takes both places for long lets the short ones go first, but for one the owner put first', () => {
  const t = (id, asked, more) => ({ id, asked, far: true, root: id, lasts: 60_000, ...more });
  const all = [t('long', 1, { big: true, lasts: 40 * 60_000 }), t('a', 2), t('b', 3)];
  const go = (l) => l.filter((x) => free(l, x)).map((x) => x.id);
  expect([go(all), go(all.slice(0, 1)), go([{ ...all[0], put: 0 }, ...all.slice(1)])]).toEqual([['a'], ['long'], ['long']]);
  // A short one that takes both is as the others.
  expect(go([{ ...all[0], lasts: 60_000 }, all[1]])).toEqual(['long']);
});

test('what a run there wrote comes back, but not over what was changed here meanwhile', () => within((at) => {
  const src = path.join(at, 'w', 'sea', 'src');
  put(src, { 'rust/a.rs': 'one', 'rust/target/x': 'x' });
  expect(wrote(at, 'sea')).toEqual([]);
  writeFileSync(path.join(at, 'w', 'sea', 'began'), '');
  utimesSync(path.join(at, 'w', 'sea', 'began'), new Date(Date.now() - 5000), new Date(Date.now() - 5000));
  utimesSync(path.join(src, 'rust/a.rs'), new Date(0), new Date(0));
  put(src, { 'rust/deep/gates.tsv': 'found', 'rust/b.txt': 'theirs', 'rust/target/y': 'y', 'rust/cache/z': 'z' });
  const files = wrote(at, 'sea');
  expect(files.map(([p]) => p).sort()).toEqual(['rust/b.txt', 'rust/deep/gates.tsv']);
  // The game's own settings and places are each computer's. (The main folder's branch has no rust/.)
  if (existsSync(path.join(import.meta.dirname, '../rust/.gitignore'))) expect(ours(path.join(import.meta.dirname, '..'), ['rust/settings.json', 'rust/marks.txt', 'rust/out/a.rgba', 'rust/world/src/tried/gates.tsv'].map((p) => [p, ''])).map(([p]) => p)).toEqual(['rust/out/a.rgba', 'rust/world/src/tried/gates.tsv']);
  const here = path.join(at, 'here');
  put(here, { 'rust/b.txt': 'mine' });
  expect(putBack(here, files, new Map([['rust/b.txt', '1']]), new Map([['rust/b.txt', '2']]))).toEqual(['rust/b.txt']);
  expect([readFileSync(path.join(here, 'rust/b.txt'), 'utf8'), readFileSync(path.join(here, 'rust/deep/gates.tsv'), 'utf8')]).toEqual(['mine', 'found']);
  expect(() => putBack(here, [['../out', Buffer.from('')]], new Map(), new Map())).toThrow('outside');
}));

test('two jobs at a time there, the first of those that may go; they take no place here', () => {
  const t = (id, more) => ({ id, who: id, root: id, kind: 'tests', asked: Number(id), ...more });
  const line = [t('1', { started: 5 }), t('2', { started: 5 }), t('3', {}), t('4', { far: true }), t('5', { far: true })];
  expect(['3', '4', '5'].filter((id) => free(line, { id }))).toEqual(['4']);
  // The owner put the fifth first.
  expect(free(line.map((o) => (o.id === '5' ? { ...o, put: 0 } : o)), { id: '5' })).toBe(true);
  const there = (id, more) => t(id, { far: true, away: true, started: 1, ...more });
  const may = (...at) => ['4', '5'].filter((id) => free([...line, ...at], { id }));
  expect([may(there('0')), may(there('0'), there('9'))]).toEqual([['4'], []]);
  // Its own checkout is at work there: it goes beside, in a second folder. Nothing goes beside a big one, nor a big one beside another.
  expect([may(there('0', { root: '4' })), may(there('0', { big: true }))]).toEqual([['4'], []]);
  expect(free([...line, there('0'), t('3.5', { far: true, big: true })], { id: '4' })).toBe(true);
  expect(['desk', 'desk:lib,memory', 'desk:opening', 'desk:lib', 'world:memory', 'sim'].map((w) => big({ words: [w] }))).toEqual([true, true, true, false, false, false]);
  const busy = [t('1', { away: true, far: true, started: 5 }), t('2', { started: 5 }), t('3', {})];
  expect([mayStart(busy, '3', 10), mayStart(here(busy), '3', 10)]).toEqual([false, true]);
  const timing = [t('1', { away: true, far: true, started: 5 }), t('2', { timing: true })];
  expect([mayStart(timing, '2', 10), mayStart(here(timing), '2', 10)]).toEqual([false, true]);
});

test('whether it answers is asked first, then every so often', async () => {
  let n = 0;
  let now = 0;
  const yes = await asks({}, 50, async () => ++n < 2, () => now);
  expect([yes(), yes(), n]).toEqual([true, true, 1]);
  now = 80;
  yes();
  await new Promise((r) => setTimeout(r, 10));
  expect([yes(), n]).toEqual([false, 2]);
  expect((await asks(undefined))()).toBe(false);
  const door = net.createServer().listen(0, '127.0.0.1');
  await new Promise((r) => door.once('listening', r));
  const { port } = door.address();
  expect(await answers({ address: '127.0.0.1', port })).toBe(true);
  await new Promise((r) => door.close(r));
  expect(await answers({ address: '127.0.0.1', port }, 300)).toBe(false);
});

test('a job cut off there is told from one whose tests fail', () => {
  expect([0, 101, 255, 127, -1].map((c) => cut(c, ''))).toEqual([false, false, true, true, true]);
  expect(cut(101, 'error: failed to download `serde`')).toBe(true);
  expect(cut(101, 'error[E0425]: cannot find value\nerror: failed to get')).toBe(false);
  expect(cut(101, 'test result: FAILED. 1 passed; 1 failed')).toBe(false);
  expect(cut(101, 'test result: ok.\nmemory allocation of 4096 bytes failed')).toBe(true);
  // A program's own end is its own, but for the network's.
  expect([1, 2, 255, -1, SHUT].map((c) => cut(c, '', true))).toEqual([false, false, true, true, true]);
  // What failed is run again here, where it compiled: it is slower, and its card another.
  expect(['test result: FAILED', 'error: could not compile `desk`'].map((w) => doubtful(w))).toEqual([true, false]);
  // But not a sum that comes out wrong, which would here too (better-land, 2026-12-30): by the clock, by the card, or not told, it is.
  const says = (what) => `thread 'a' (12) panicked at world\\tests\\sea.rs:3:5:\n${what}\nnote: run with \`RUST_BACKTRACE=1\``;
  const sum = says('assertion `left == right` failed: a walker stopped\n  left: 3\n right: 4');
  expect([doubtful(sum, 'world'), doubtful(sum, 'desk'), doubtful(says('its land did not come in time'), 'world'), doubtful(says('it took 12.3 s'), 'world'), doubtful(says('no adapter'), 'world'), doubtful('', 'world')]).toEqual([false, true, true, true, true, true]);
  expect(doubtful(`${sum}\n${says('not there after 900 ms')}`, 'world')).toBe(true);
});

test('it takes jobs while its own overview is open, unless paused there; one at a time in its slowest mode', () => within((base) => {
  const turns = path.join(base, 'turns');
  expect(opens(base)).toBe('closed');
  mkdirSync(turns, { recursive: true });
  const open = path.join(turns, 'overview-open.json');
  writeFileSync(open, '{}');
  expect(opens(base)).toBe('yes');
  begins(base, { id: 'a', who: 'sea' });
  expect(opens(base)).toBe('yes');
  writeFileSync(path.join(turns, 'mode.json'), '{"mode":"slow"}');
  expect([opens(base), opens(base, 'a')]).toEqual(['full', 'yes']);
  expect([opens(base, 'a', 3.9), opens(base, 'a', 4)]).toEqual(['short', 'yes']);
  writeFileSync(path.join(turns, 'laptop-off.json'), '{}');
  expect(opens(base)).toBe('no');
  utimesSync(open, new Date(Date.now() - 20_000), new Date(Date.now() - 20_000));
  expect(opens(base)).toBe('closed');
}));

test('those there now are told to the one that goes beside them', () => within((dir) => {
  const told = { a: { away: true, started: 1 }, b: { started: 1 }, c: { away: true, started: 1 }, d: { far: true } };
  for (const [id, t] of Object.entries(told)) writeFileSync(path.join(dir, `${id}.ticket`), JSON.stringify({ id, ...t }));
  expect(beside(dir, 'c')).toEqual(['a']);
}));

test('a job there is stopped once its own overview is closed, and put away as lost', () => within(async (base) => {
  const turns = path.join(base, 'turns');
  for (const d of ['turns', 'rust/bin', 'w/sea/src/rust']) mkdirSync(path.join(base, d), { recursive: true });
  copyFileSync(path.join(import.meta.dirname, 'laptopThere.mjs'), path.join(base, 'there.mjs'));
  copyFileSync(path.join(import.meta.dirname, 'turnCap.ps1'), path.join(base, 'turnCap.ps1'));
  // (Node in the place of cargo: it says that it began, and goes on without end.)
  copyFileSync(process.execPath, path.join(base, 'rust', 'bin', process.platform === 'win32' ? 'cargo.exe' : 'cargo'));
  const open = path.join(turns, 'overview-open.json');
  writeFileSync(open, '{}');
  // (Kept so, as the overview does: on a full computer the job may take longer to begin than it is waited for.)
  const beats = setInterval(() => utimesSync(open, new Date(), new Date()), 2000);
  begins(base, { id: 'a', who: 'sea', checkout: 'sea' });
  const run = spawn(process.execPath, [path.join(base, 'there.mjs'), 'run', 'sea', 'a', '-e', 'console.log("began"); setInterval(() => {}, 1000)'], { stdio: ['pipe', 'pipe', 'inherit'] });
  const over = new Promise((done) => run.on('exit', done));
  await new Promise((done) => run.stdout.once('data', done));
  expect(existsSync(path.join(turns, 'a.ticket'))).toBe(true);
  clearInterval(beats);
  utimesSync(open, new Date(Date.now() - 20_000), new Date(Date.now() - 20_000));
  expect(await over).toBe(SHUT);
  expect(readdirSync(turns).sort()).toEqual(['desktop-called.json', 'done.jsonl', 'overview-open.json']);
  expect(JSON.parse(readFileSync(path.join(turns, 'done.jsonl'), 'utf8'))).toMatchObject({ id: 'a', code: 1, lost: true });
  // (Four seconds; past thirty, twice, beside three heavy jobs, 2026-12-30.)
}), 90_000);

test('a job given back is written down, and no more of it than who, what for and why', () => within((dir) => {
  gaveBack(dir, { id: 'a', who: 'sea', purpose: 'The sea', kind: 'tests', root: 'r', asked: 1, started: 2, pid: 7 }, 'it was cut off');
  expect(JSON.parse(readFileSync(path.join(dir, 'laptop-back.jsonl'), 'utf8'))).toEqual({ who: 'sea', purpose: 'The sea', kind: 'tests', root: 'r', asked: 1, started: 2, ended: expect.any(Number), away: true, why: 'it was cut off' });
}));

test('a long job of tests alone in a script of its own is told that it could go there', () => {
  const me = { plan: ['build', 'test'], lasts: 6 * 60_000 };
  const text = 'export A=1\ncargo test --profile live -p world --lib | tail -3\ncargo test -p desk --test sea';
  const of = (more, t = text) => hidden({ ...me, ...more }, t, wanted(t));
  expect(of({})).toBe(true);
  expect(of({}, 'node scripts/rustTests.mjs world desk:sea; cp a b')).toBe(true);
  // (Already so, a timing, a short one, one with pictures, a crate not tested there, nothing named.)
  expect([of({ far: true }), of({ timing: true }), of({ lasts: 60_000 }), of({ plan: ['build', 'test', 'pictures'] }), of({}, 'cargo test -p overview'), of({}, 'npx vitest run')]).toEqual(Array(6).fill(false));
});

test('long tests kept here by what is beside them are told what it is, and the two jobs to ask for instead', () => {
  const me = { who: 'sea', plan: ['build', 'test', 'build'], lasts: 20 * 60_000 };
  const call = 'node F:/r/scripts/rustTests.mjs';
  const of = (text, more, ms = 50 * 60_000) => split({ ...me, ...more }, wanted(text), () => ms);
  const made = `cd F:/r/rust\n${call} desk:rings,trees world:lib; s=$?; cargo build --profile live -p tools 2>&1 | tail -1; ./target/live/tools.exe docs | tail -8; exit $s`;
  const said = of(made);
  expect(said).toContain('some 50 min of tests');
  expect(said).toContain('for what is beside them: `cargo build --profile live -p tools');
  expect(said).toMatch(/1\. node \S+turn\.mjs --who=sea --kind=tests --for="<what they test>, 50 min" -- node \S+rustTests\.mjs desk:rings,trees world:lib\n {2}2\. this one as it is, without desk:rings,trees world:lib, the call of rustTests\.mjs$/);
  // One of them that its card cannot hold: the others may go, and it is asked for alone.
  const flown = of(`${call} --all desk:hud,jumper,pages overview`);
  expect(flown).toMatch(/beside them: desk:jumper overview, which the laptop cannot hold or do\./);
  expect(flown).toMatch(/rustTests\.mjs --all desk:hud,pages\n {2}2\. .*rustTests\.mjs --all desk:jumper overview$/);
  // By cargo itself, of a job that is little else.
  const own = 'cargo test --profile live -p world --lib | tail -3\npython sums.py';
  expect(of(own)).toMatch(/`python sums\.py`[^]*bash -c "cd rust && cargo test --profile live -p world --lib"[^]*without its cargo test$/);
  // Not one that goes as it is, that is there, a timing, short, of unknown length, with the game open or its tests all such as must stay.
  expect([of(`${call} desk:rings`), of(made, { far: true }), of(made, { timing: true }), of(made, {}, 60_000), of(made, {}, null), of(own, { plan: ['test', 'game'] }), of(`${call} desk:jumper; python a.py`), parts(wanted(made), { STARGATE_KEEP: '1' })]).toEqual(Array(8).fill(undefined));
  // The others are told as they were.
  expect(advice(me, 'cargo test -p world', wanted('cargo test -p world'), '.', () => undefined)).toContain('it only runs tests');
});

test('a copy built, then opened by itself for a list, is told of the one command that does both', () => {
  const text = 'cd F:/r/rust\ncargo build --profile live -p desk --bin desk\ncp $T/live/desk.exe F:/x/a.exe\nnode tools/drive.mjs F:/x/out --open=F:/x/a.exe --do=F:/x/a.txt';
  const of = (more, t = text) => /--build --do=/.test(advice({ kind: 'open', plan: ['build', 'game'], lasts: 1, ...more }, t, wanted(t)) ?? '');
  expect([of({}), of({ kind: 'pictures' }), of({ far: true }), of({ timing: true }), of({}, text.replace('--do=F:/x/a.txt', '')), of({}, text.replace('cargo build', 'echo'))]).toEqual([true, true, false, false, false, false]);
});

test('what keeps the other place shut there is run first, then what draws: the rest leaves room beside it', () => {
  const todo = ['world:lib', 'desk:landing', 'desk:lib', 'desk:memory', 'ascended:planet', 'desk:trees'].map((t) => ({ name: t.split(':')[0], unit: t.split(':')[1] }));
  const names = (some) => some.map((t) => `${t.name}:${t.unit}`);
  const all = lots(todo).map(names);
  expect(all).toEqual([['desk:memory'], ['desk:landing', 'desk:trees'], ['ascended:planet'], ['world:lib'], ['desk:lib']]);
  expect(all.map((_, k) => needs(all.slice(k).flat()))).toEqual([{ big: true, draws: true }, { big: false, draws: true }, { big: false, draws: true }, { big: false, draws: false }, { big: false, draws: false }]);
  // One that searches, after the tests, takes all of it still.
  expect(needs([], 'cargo run --profile live -p world --example gates').big).toBe(true);
  // A job for the other place starts as soon as the first lot is over.
  const other = { id: 'b', far: true, asked: 2 };
  const beside = (more) => free([{ id: 'a', far: true, away: true, started: 1, asked: 1, ...more }, other], other);
  expect([beside({ big: true, draws: true }), beside({ draws: true })]).toEqual([false, true]);
});

test('what the card keeps of old builds goes, the oldest first, down to what it may take', () => within((dir) => {
  const now = Date.now();
  const put3 = () => [['old', 300], ['older', 600], ['new', 5]].forEach(([n, age]) => { const f = path.join(dir, n); writeFileSync(f, 'x'.repeat(1000)); utimesSync(f, new Date(now - age * 60_000), new Date(now - age * 60_000)); });
  const gb = (bytes) => bytes / 2 ** 30;
  put3();
  expect([faded(dir, gb(3000), now), faded(dir, gb(2000), now), readdirSync(dir).sort()]).toEqual([0, 1, ['new', 'old']]);
  // One just written is another job's.
  expect([faded(dir, 0, now), readdirSync(dir), faded(path.join(dir, 'none'), 0, now)]).toEqual([1, ['new'], 0]);
}));

test('two versions of the scripts have each its own side there; whether it takes a job is asked of the one all know', () => {
  const [one, other] = ['a', 'b'].map((text) => sideOf(['run'], text));
  expect(one).toMatch(/^there-[0-9a-f]{8}\.mjs$/);
  expect([one === other, sideOf(['take'], 'a') === one, sideOf(['open'], 'a')]).toEqual([false, true, 'there.mjs']);
});

test('each call of the desktop says that it is there', () => within((base) => {
  called(base, 5);
  expect(readFileSync(path.join(base, 'turns', 'desktop-called.json'), 'utf8')).toBe('{"at":5}');
}));

test('a list done in the game built from the checkout may go there, beside one that does not draw', () => within((dir) => {
  const of = (text) => goes(wanted(text), {});
  const one = 'node tools/drive.mjs F:/x/out --build --world=3000 --who="World - Better land" --do=F:/x/a.txt --most=600';
  expect([of(one), of(`cd F:/r/rust || exit 1\nexport CARGO_TARGET_DIR=F:/x\n${one} 2>&1 | cut -c1-200`), draws(wanted(one)), big(wanted(one))]).toEqual([true, true, true, false]);
  // (A program of this computer's own, one kept or compared here, the editor, no list, a run or devices of here; the game by its name beside it.)
  const not = ['--open=F:/x/desk.exe --do=a.txt', '--build --keep=before', '--build --do=a.txt --before=before', '--build=ascended --do=a.txt', '--build', '--build --do=a.txt --pads', '--build --do=a.txt --from-run=17:3'];
  expect(not.map((w) => of(`node tools/drive.mjs F:/x/out ${w}`))).toEqual(not.map(() => false));
  expect(of(`${one}\nF:/x/desk.exe --shot=a`)).toBe(false);
  // As a turn reads it, the driver's own words left out.
  const at0 = path.join(import.meta.dirname, '../rust');
  if (existsSync(path.join(at0, 'tools/drive.mjs'))) expect([goes(wanted(textOf(one.split(' '), at0)), {}), knows(textOf(one.split(' '), at0), at0)]).toEqual([true, true]);
  // Only by a driver that knows of it: an older one would open its copy here, counted by nobody.
  put(dir, { 'new/rust/tools/drive.mjs': "import('../../scripts/laptopDrive.mjs')", 'old/rust/tools/drive.mjs': 'x' });
  const at = (d) => path.join(dir, d).replaceAll('\\', '/');
  expect([knows(one, at('new')), knows(one, at('old')), knows(one, at('none')), knows(`cd ${at('old')}/rust\n${one}`, at('new')), knows(`R=${at('new')}\ncd $R/rust\n${one}`, at('none'))]).toEqual([true, false, false, false, true]);
}));

test('a second job of one checkout there has a folder of its own', () => within(async (dir) => {
  const t = (id, more) => ({ id, root: 'F:/x/sea', away: true, started: 5, who: 'sea', ...more });
  const say = (...all) => all.forEach((x) => writeFileSync(path.join(dir, `${x.id}.ticket`), JSON.stringify(x)));
  const goes2 = async (me) => {
    say(me);
    const env = {};
    const over = away(env, dir, { host: 'none', config: 'none', folder: 'none' }, me, 5);
    const name = named('F:/x/sea');
    await over(0);
    return [env.STARGATE_SECOND, me.second, name.endsWith('-2'), named('F:/x/sea').endsWith('-2')];
  };
  say(t('a'));
  expect(await goes2(t('b', { started: 9 }))).toEqual(['1', true, true, false]);
  expect(JSON.parse(readFileSync(path.join(dir, 'b.ticket'), 'utf8')).second).toBe(true);
  // (The one in the second folder goes on: the next has the first.)
  rmSync(path.join(dir, 'a.ticket'));
  expect(await goes2(t('c', { started: 12 }))).toEqual([undefined, undefined, false, false]);
  rmSync(path.join(dir, 'b.ticket'));
  expect(await goes2(t('d', { started: 13, root: 'F:/x/land' }))).toEqual([undefined, undefined, false, false]);
}), 60_000);

test('a copy that fell there is told from one whose orders went wrong, and its pictures are its own', () => {
  expect([fell(0, 'was open, process 7\ndone 9 of 9'), fell(1, '8 of 9 done; the 2nd not: click "Page"'), fell(1, 'fatal: not a git repository'), fell(1, 'it ended with 101\n'), fell(2, ''), fell(1, 'done 9 of 9\nit did not close: ended')]).toEqual([false, false, true, true, true, true]);
  expect(pictured([['rust/out/driven/a.png', 1], ['rust/out/driven/round/b.png', 2], ['rust/out/other.png', 3], ['rust/x.rs', 4]])).toEqual([['a.png', 1], ['round/b.png', 2]]);
});

test('what is started there: cargo, or the driver of the game built there, its folder emptied', () => within((dir) => {
  expect(program(dir, ['test', '-p', 'sim'])).toEqual(['cargo', ['test', '-p', 'sim']]);
  const old = path.join(dir, 'src', DRIVEN, 'old.png');
  put(dir, { [`src/${DRIVEN}/old.png`]: 'x' });
  const [cmd, args] = program(dir, ['drive', '--most=600', '--world=8']);
  expect([cmd, args[0], args.slice(-3), existsSync(old)]).toEqual([process.execPath, 'tools/drive.mjs', ['--unseen', '--most=600', '--world=8'], false]);
  // (Its list, where the checkout has it.)
  expect(args.find((a) => a.startsWith('--do=')).replaceAll('\\', '/').endsWith(`src/${LIST}`)).toBe(true);
}));

test('a job the desktop speaks of no more is nobody\'s after three minutes', () => within((base) => {
  mkdirSync(path.join(base, 'turns'), { recursive: true });
  const min = 60_000;
  // (Never spoken of: by a desktop older than this.)
  expect(nobodys(base, '1-a', 40 * min)).toBe(false);
  says(base, '1-a=5000,2-b=0', 3 * min);
  says(base, '2-b=700', 5 * min);
  expect([nobodys(base, '1-a', 5.5 * min), nobodys(base, '1-a', 7 * min), nobodys(base, '2-b', 7 * min)]).toEqual([false, true, false]);
  expect(JSON.parse(readFileSync(path.join(base, 'turns', 'desktop-says.json'), 'utf8'))).toEqual({ '1-a': { at: 3 * min, lasts: 5000 }, '2-b': { at: 5 * min, lasts: 700 } });
}));

test('over the line held open each says what is new at once, and the desktop\'s list is the truth', () => within((base) => {
  const turns = path.join(base, 'turns');
  const said = [];
  let now = Date.now();
  const whole = [];
  const line = joined(base, (l) => { said.push(JSON.parse(l).opens); whole.push(JSON.parse(l)); }, () => now);
  const has = () => readdirSync(turns).filter((f) => f.endsWith('.ticket'));
  // A job of before the line, spoken of by nobody; another begun here a moment ago, its own turn speaking of it.
  begins(base, { id: '1-a', who: 'sea' }, now - 60_000);
  begins(base, { id: '2-b', who: 'land', with: ['1-a'] }, now - 60_000);
  says(base, '2-b=5', now - 20_000);
  writeFileSync(path.join(turns, 'overview-open.json'), '{}');
  expect([line.looks(), line.looks(), said]).toEqual([true, true, ['yes']]);
  writeFileSync(path.join(turns, 'laptop-off.json'), '{}');
  line.looks();
  expect(said).toEqual(['yes', 'no']);
  now += 5000;
  line.looks();
  expect(said).toEqual(['yes', 'no', 'no']);
  // (What its overview writes of its processor and the rest goes with it, once each time it is written; not one that is old.)
  const [dials, at] = [path.join(turns, 'overview-live.json'), now];
  const live = (since) => { put(base, { 'turns/overview-live.json': '{"processor":0.5}' }); utimesSync(dials, new Date(since), new Date(since)); whole.length = 0; line.looks(); line.looks(); return whole.filter((l) => l.live); };
  expect(live(at)).toEqual([{ opens: 'no', live: { processor: 0.5 } }]);
  expect(live(at - 11_000)).toEqual([]);
  said.splice(3);
  line.hears('not a line');
  line.hears('null');
  expect(has()).toEqual(['1-a.ticket', '2-b.ticket']);
  line.hears('{"jobs":{"3-c":700},"paused":true}');
  expect(JSON.parse(readFileSync(path.join(turns, 'desktop-joined.json'), 'utf8'))).toEqual({ at: now, jobs: ['3-c'], paused: true });
  expect(has()).toEqual(['2-b.ticket']);
  expect(JSON.parse(readFileSync(path.join(turns, 'done.jsonl'), 'utf8'))).toMatchObject({ id: '1-a', lost: true });
  now += 29_000;
  expect(line.looks()).toBe(true);
  now += 1000;
  expect(line.looks()).toBe(false);
  line.ends();
  expect(existsSync(path.join(turns, 'desktop-joined.json'))).toBe(false);
}));

test('a job that came back as the laptop was short of memory may go again five minutes later, and holds back nobody meanwhile', () => {
  const now = Date.now();
  expect(later('it has 1.0 GB of memory free, 4 are needed', now)).toBe(now + 5 * 60_000);
  expect(later('it was cut off', now)).toBe(undefined);
  const all = (at) => [{ id: '1', far: true, asked: 1, later: at }, { id: '2', far: true, asked: 2 }];
  const go = (at) => ['1', '2'].filter((id) => free(all(at), { id }));
  expect([go(now + 60_000), go(now - 1)]).toEqual([['2'], ['1']]);
});

test('a turn that waits goes by what the overview hears of the laptop, and asks it only where that says nothing', () => within(async (dir) => {
  const says1 = (opens, at) => writeFileSync(path.join(dir, 'laptop-says.json'), JSON.stringify({ at, opens }));
  expect(heard(dir, 0)).toBe(undefined);
  says1('no', 1000);
  expect([heard(dir, 5000), heard(dir, 14_000)]).toEqual([false, undefined]);
  let [asked, now] = [0, 5000];
  const yes = await asks({ dir }, 10_000, async () => ++asked > 0, () => now);
  expect([yes(), asked]).toEqual([false, 0]);
  says1('yes', 6000);
  now = 90_000;
  yes();
  await new Promise((r) => setTimeout(r, 10));
  expect([yes(), asked]).toEqual([true, 1]);
  says1('closed', now);
  expect(yes()).toBe(false);
}));

test.runIf(process.platform === 'win32')('a job put away there is stopped, and does not come back', () => within(async (base) => {
  const turns = path.join(base, 'turns');
  copyFileSync(path.join(import.meta.dirname, 'laptopThere.mjs'), path.join(base, 'there.mjs'));
  begins(base, { id: 'a', who: 'sea' });
  put(base, { 'turns/overview-open.json': '{}', 'w/sea/src/rust/tools/drive.mjs': 'setInterval(() => {}, 1000)', 'turnCap.ps1': '' });
  const run = spawn(process.execPath, [path.join(base, 'there.mjs'), 'run', 'sea', 'a', 'drive'], { stdio: ['pipe', 'ignore', 'inherit'] });
  const ended = new Promise((r) => run.once('exit', r));
  const pid = () => JSON.parse(readFileSync(path.join(turns, 'a.ticket'), 'utf8')).pid;
  while (!pid()) await new Promise((r) => setTimeout(r, 100));
  const its = pid();
  over(base, 'a', 1);
  // (Its overview is open all the while.)
  const open = setInterval(() => utimesSync(path.join(turns, 'overview-open.json'), new Date(), new Date()), 2000);
  expect(await ended).toBe(1);
  clearInterval(open);
  expect([existsSync(path.join(turns, 'a.ticket')), (() => { try { return process.kill(its, 0); } catch { return false; } })()]).toEqual([false, false]);
}));

test('why it was lost is read once', () => within((dir) => {
  loses(dir, 'a', 'gone');
  expect([wasLost(dir, 'a'), wasLost(dir, 'a')]).toEqual(['gone', undefined]);
}));

test('what it is at is written as for a job here', () => within((dir) => {
  let now = 0;
  const hears = tells(dir, 'a', () => now);
  const read = () => JSON.parse(readFileSync(path.join(dir, 'a.steps'), 'utf8'));
  now = 1000;
  hears('   Compiling base v0.1.0 (D:\\x)\n   Comp', 'world');
  now = 2000;
  hears('iling world v0.1.0\r\n', 'world');
  expect(read().now).toBe('world');
  hears('  Downloaded serde v1.0.1\n', 'world');
  expect(read().now).toBe('> Fetching code libraries');
  now = 5000;
  hears('     Running unittests src\\lib.rs (D:\\t\\world-0123456789abcdef.exe)\ntest result: ok. 1 passed\n     Running tests\\sea.rs (D:\\t\\sea-0123456789abcdef.exe)\ntest a ... ok\n', 'world');
  now = 9000;
  hears('test result: ok. 3 passed; 0 failed; finished in 4.00s\n', 'world');
  const first = { kind: 'build', from: 0, marks: [['base', 1000], ['world', 2000]] };
  const tests = { kind: 'test', from: 5000, marks: [['world', 5000], ['world-sea', 9000]] };
  expect(read()).toEqual({ steps: [first, tests], now: 'world-sea' });
  // Its next crate goes on from there.
  now = 10_000;
  tells(dir, 'a', () => now, 0)('   Compiling sim v0.1.0\n', 'sim');
  expect(read().steps.map((s) => s.kind)).toEqual(['build', 'test', 'build']);
}));

test('the laptop keeps its jobs as the turns are kept: a lost one put away by the next, not one it goes beside', () => within((base) => {
  const turns = path.join(base, 'turns');
  const about = (id) => ({ id, who: 'sea', purpose: 'The sea', lasts: 60_000, waited: 2000 });
  begins(base, about('a'), 10_000);
  expect(JSON.parse(readFileSync(path.join(turns, 'a.ticket'), 'utf8'))).toMatchObject({ who: 'sea', kind: 'tests', asked: 8000, started: 10_000, lasts: 60_000 });
  expect(JSON.parse(readFileSync(path.join(turns, 'a.steps'), 'utf8'))).toEqual({ steps: [], now: '> Receiving its files' });
  tells(turns, 'a', () => 12_000, 10_000)('   Compiling sim v0.1.0\n', 'sim');
  writeFileSync(path.join(turns, 'gone.steps'), '{}');
  begins(base, about('c'), 15_000);
  over(base, 'c', 0, 16_000);
  begins(base, { ...about('d'), with: ['a'] }, 17_000);
  expect(readdirSync(turns).filter((f) => f.endsWith('.ticket'))).toEqual(['d.ticket']);
  begins(base, { ...about('b'), with: ['d'] }, 20_000);
  expect(readdirSync(turns).filter((f) => f.endsWith('.ticket'))).toEqual(['b.ticket', 'd.ticket']);
  over(base, 'd', 0, 25_000);
  over(base, 'b', 0, 30_000);
  over(base, 'b', 0, 31_000);
  // (Its card written once more by what waited for it, and put away again: told once.)
  writeFileSync(path.join(turns, 'b.ticket'), JSON.stringify({ id: 'b', who: 'sea', started: 20_000 }));
  over(base, 'b', 1, 32_000, { lost: true });
  expect(readdirSync(turns)).toEqual(['done.jsonl']);
  const done = readFileSync(path.join(turns, 'done.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
  expect(done.map((d) => [d.id, d.code, d.lost, d.ended])).toEqual([['a', 1, true, 15_000], ['c', 0, undefined, 16_000], ['d', 0, undefined, 25_000], ['b', 0, undefined, 30_000]]);
  expect(done[0].steps[0].marks).toEqual([['sim', 2000]]);
}));
