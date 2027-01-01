import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, expect, test } from 'vitest';
import { pictures, toSee, vague, wrongLists } from './turnList.mjs';
import { waited } from './turnRenew.mjs';
import { folderFor, swallowed, unfound, unready, usual } from './turnReady.mjs';

const at = realpathSync.native(mkdtempSync(path.join(os.tmpdir(), 'turnReady-')));
afterAll(() => rmSync(at, { recursive: true, force: true }));
const put = (name, text) => writeFileSync(path.join(at, name), text);

test('a build folder not named is the one the session builds in, and only one that is its own', () => {
  const [mine, other] = ['stargate-build/Sea', 'stargate-build/sea/next-out'].map((f) => path.join(at, f).replaceAll('\\', '/'));
  mkdirSync(other, { recursive: true });
  const row = (who, root, targets) => JSON.stringify({ who, root, targets });
  put('done.jsonl', [row('sea', 'F:/a', [mine]), row('sea', 'F:/a', [other]), row('sea', 'F:/a', [other]), row('sea', 'F:/b', [`${at}/target`]), row('sea', 'F:/a', [mine, other]), row('sky', 'F:/a', [at])].join('\n'));
  // (A release's own folder is never taken, though it was built in more often.)
  expect(usual(at, 'sea', 'F:/a')?.toLowerCase()).toBe(mine.toLowerCase());
  for (const [who, root] of [['sea', 'F:/b'], ['sky', 'F:/a'], ['none', 'F:/a']]) expect(usual(at, who, root), who).toBeUndefined();
  expect(usual(path.join(at, 'nowhere'), 'sea', 'F:/a')).toBeUndefined();
  const of = (text, env = {}, known = () => 'F:/mine') => folderFor(text, { env, known });
  expect(of('node tools/drive.mjs out --build --do=a.txt')).toEqual({ folder: 'F:/mine' });
  expect(of('cargo build -p desk')).toEqual({ folder: 'F:/mine' });
  for (const text of ['node look.mjs', 'export CARGO_TARGET_DIR=F:/x; cargo build']) expect(of(text), text).toBeUndefined();
  expect(of('cargo build', { CARGO_TARGET_DIR: 'F:/x' })).toBeUndefined();
  expect(of('node tools/drive.mjs out --build --do=a.txt', {}, () => undefined).wrong).toMatch(/^NOT RUN.*CARGO_TARGET_DIR=/);
  expect(of('cargo build', {}, () => undefined)).toBeUndefined();
});

test('a build that fails unseen, the game of before opened after it, is told; one that stops there is not', () => {
  const opens = 'node tools/drive.mjs out --open=live/desk.exe --do=a.txt';
  for (const text of [`cargo build -p desk 2>&1 | grep "^error"\n${opens}`, `cargo build -p desk\n${opens}`, `set -e\ncargo build -p desk | tail -3\n${opens}`, `cargo build -p desk 2>&1 | tail -3 && ${opens}`, 'cargo build -p desk; ./live/desk.exe --shot=a.ppm']) expect(swallowed(text), text).toMatch(/^cargo build/);
  for (const text of [`cargo build -p desk > b.log 2>&1 || { cat b.log; exit 1; }\n${opens}`, `set -eo pipefail\ncargo build -p desk 2>&1 | tail -3\n${opens}`, `cargo build -p desk && ${opens}`, `if cargo build -p desk; then ${opens}; fi`, `rm -f live/desk.exe; cargo build -p desk | tail -3\n${opens}`,
    `cargo build -p desk | tail -3\nnode tools/drive.mjs out --build --do=a.txt`, 'cargo build -p desk | tail -3', `# cargo build | tail\n${opens}`]) expect(swallowed(text), text).toBeUndefined();
});

test('a command that could only end as it starts is told', async () => {
  put('good.sh', 'echo one\n');
  put('bad.sh', 'if true; then echo one\n');
  put('bad.mjs', 'const a = ;\n');
  put('drive.mjs', '');
  const of = (...command) => unfound(command, at);
  expect(await of('node a.mjs --one')).toMatch(/one word/);
  expect(await of('bash', 'none.sh')).toMatch(/no such file: none\.sh/);
  expect(await of('bash', 'bad.sh')).toMatch(/bad\.sh is not understood/);
  expect(await of('node', 'bad.mjs')).toMatch(/bad\.mjs is not understood:[\s\S]*SyntaxError/);
  expect(await of('node', 'drive.mjs', 'out', '--build', '--do=none.txt')).toMatch(/no such list of orders: none\.txt/);
  for (const command of [['bash', 'good.sh', 'a'], ['bash', '-c', 'bash none.sh'], ['node', 'drive.mjs', 'out'], ['cargo', 'build'], ['node', '--test', 'x'], ['python', '-c', 'print(1)']]) expect(await of(...command), command.join(' ')).toBeUndefined();
  // (One that takes too long is let by.)
  expect(await unfound(['bash', 'bad.sh'], at, 0)).toBeUndefined();
});

test('a picture says what it must show, at what hour and on what world, or its job takes no place', async () => {
  const said = ' out --build --world=3000 --do=a.txt';
  expect(pictures('hour 9\nlook "my a.png" "a beach" at 13 # shows "the sea" "sand"\nshot b.png').map(({ file, shows }) => [file, shows])).toEqual([['my a.png', ['the sea', 'sand']], ['b.png', []]]);
  expect(vague('look a.png "a beach" at 13 # shows "the sea"', said)).toBeUndefined();
  expect(vague('hour 13\nshot a.png # shows "the gate"', said)).toBeUndefined();
  expect(vague('wait settled\nexpect "you" "on foot"', said)).toBeUndefined();
  expect(vague('look a.png "a beach" at 13', said)).toMatch(/what must it show/);
  expect(vague('look a.png "a beach" # shows "the sea"', said)).toMatch(/at what hour/);
  expect(vague('shot a.png # shows "the gate"\nhour 13', said)).toMatch(/at what hour/);
  expect(vague('look a.png "a beach" at 13 # shows "the sea"', ' out --build')).toMatch(/on what world/);
  expect(vague('world 12\nlook a.png "a beach" at 13 # shows "the sea"', ' out --build')).toBeUndefined();
  expect(vague('look a.png "20 76.8N 23.4E" at 13 # shows "the sea"', ' out --build')).toBeUndefined();
  expect(vague('shot a.png # shows "the Model Viewer"', ' out --build=ascended')).toBeUndefined();
  put('a.txt', 'look a.png "a beach" at 13\n');
  const job = `node tools/drive.mjs ${said}`;
  const at0 = { cwd: at, target: undefined };
  expect(await wrongLists(job, at0)).toMatch(/^NOT RUN.*a\.txt leaves to chance[\s\S]*look a\.png[\s\S]*what must it show/);
  // (Pictures of before are found again by their lines: not asked to be written anew.)
  mkdirSync(path.join(at, 'out', 'before'), { recursive: true });
  expect(await wrongLists(`${job} --before=x.exe`, at0)).toBeUndefined();
  put('a.txt', 'look a.png "a beach" at 13 # shows "the sea" "sand"\n');
  expect(await unready(['cargo', 'x'], job, at0)).toBeUndefined();
  expect(toSee(job, at)).toEqual(['  a.png: the sea, sand']);
  expect(await unready(['bash', 'none.sh'], job, at0)).toMatch(/^NOT RUN, and no place taken in line: no such file/);
});

test('a job that has waited already is not asked again, whatever its new scripts ask for', () => {
  expect(waited({})).toBe(false);
  expect(waited({ STARGATE_HERE: '1' })).toBe(false); // (Asked by its session to stay here: not waited yet.)
  for (const env of [{ STARGATE_RENEWED: '1-1|1|7' }, { STARGATE_HERE: 'back' }, { STARGATE_LATER: '5' }]) expect(waited(env)).toBe(true);
  expect(readFileSync(path.join(import.meta.dirname, 'turn.mjs'), 'utf8')).toMatch(/!waited\(\) && \(lacks\?\.wrong \?\? /);
});
