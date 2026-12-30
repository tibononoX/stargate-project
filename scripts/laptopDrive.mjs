// The game driven by a list of orders on the laptop, in the place of here (the owner, 2026-12-30: "The laptop is not being used enough"; docs/workflow/16-the-laptop.md): `drive.mjs <folder> --build --do=<file>`, in a
// turn whose work is done there, sends the checkout as it is and the list, has the game built there and opened with no screen (`--unseen`), and puts its pictures and its words in <folder> as if it had been open here.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { DOUBT, begin, cut, isLost, laptop, loses, ran, wrote } from './laptop.mjs';
import { DRIVEN, doing } from './laptopThere.mjs';
import { treeOf } from './rustTests.mjs';
import { folder as turns } from './turn.mjs';

/** Its list, in the checkout: sent with it, though git knows nothing of it. */
export const LIST = 'rust/out/driven-there.txt';
/** Whether the copy fell or never opened, by its driver's end and words: its card's memory may be what it lacked, so it is done again here. */
export const fell = (code, said) => code > 1 || !/^(?:done \d+ of|\d+ of \d+ done|nothing opened)/m.test(said) || /^(?:it ended with|it is shut, or it fell|no program is driven)|it did not close: ended|not enough memory|out of memory/im.test(said);
/** What of the files that came back is the copy's own, by their names in its folder. */
export const pictured = (files) => files.flatMap(([p, d]) => (p.startsWith(`${DRIVEN}/`) ? [[p.slice(DRIVEN.length + 1), d]] : []));

/** `list`, its orders; `rest`, what else the driver and the game are told. Its driver's end and its words, as `opened` of rust/tools/drive.mjs gives them. */
export async function there(root, folder, list, rest) {
  const [dir, id] = [turns(), process.env.STARGATE_TICKET];
  const gone = (why) => { loses(dir, id, why); return { code: 1, answer: `[laptop] ${why}: all of it is done here\n` }; };
  if (isLost(dir, id)) return { code: 1, answer: '' };
  const far = laptop(dir);
  if (!far) return gone('it was switched off');
  const at = path.join(root, LIST);
  try {
    mkdirSync(path.dirname(at), { recursive: true });
    writeFileSync(at, `${list.join('\n')}\n`);
    const tree = treeOf(root).set(LIST, createHash('sha256').update(list.join('\n')).digest('hex'));
    await begin(far, dir, root, id, tree, execFileSync('rustc', ['-V'], { cwd: path.join(root, 'rust'), encoding: 'utf8' }).trim());
    const built = await ran(far, dir, root, id, ['build', '--profile', 'live', '-p', 'desk', '--bin', 'desk'], 'desk');
    if (cut(built.code, built.said)) return gone('it was cut off');
    if (built.code) return { code: 1, wrong: built.said };
    doing(dir, id, 'The game is open on the laptop');
    const { code, said } = await ran(far, dir, root, id, ['drive', ...rest], 'desk');
    if (cut(code, said, true)) return gone('it was cut off');
    if (fell(code, said)) return gone(`${DOUBT} (${said.trim().split('\n').at(-1)?.slice(0, 160)})`);
    doing(dir, id, 'Bringing its pictures back');
    for (const [name, d] of pictured(await wrote(far, root))) {
      const to = path.resolve(folder, name);
      if (!to.startsWith(path.resolve(folder) + path.sep)) throw new Error(`outside the folder: ${name}`);
      mkdirSync(path.dirname(to), { recursive: true });
      writeFileSync(to, d);
    }
    return { code, answer: `[laptop] ${said.replaceAll(/[A-Za-z]:[\\/][^\n"]*?[\\/]out[\\/]driven(?=[\\/;,\s]|$)/g, folder)}` };
  } catch (e) {
    return gone(e.message);
  } finally {
    if (existsSync(at)) rmSync(at, { force: true });
  }
}
