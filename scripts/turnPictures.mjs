// The pictures handed over with a finished piece, for the owner's overview (docs/workflow/3-one-session-merges.md; the owner, 2026-12-26: "pictures (when available) would be great",
// "don't make sessions take pics on purpose for this, reuse final test pics IF they exist"): copied beside the turns, as a session clears its own away; the overview makes them small and
// keeps them (rust/overview/src/read/pictured.rs), then takes these away.
import { copyFileSync, existsSync, mkdirSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';

/** So many with one note. */
export const MOST = 3;
const KINDS = /\.(png|jpe?g)$/i;

/** `--picture=<file>` or `--picture="<file>|<what it shows>"`, told apart; what is wrong with them is said before anything is written. */
export function pictures(args) {
  const all = args.filter((a) => a.startsWith('--picture=')).map((a) => a.slice('--picture='.length)).map((a) => {
    const cut = a.indexOf('|');
    return cut < 0 ? { file: a.trim(), words: '' } : { file: a.slice(0, cut).trim(), words: a.slice(cut + 1).trim() };
  });
  if (all.length > MOST) throw new Error(`--picture: ${MOST} at most, those that show best what it changes`);
  const wrong = all.find((p) => !KINDS.test(p.file) || !existsSync(p.file));
  if (wrong) throw new Error(`--picture=${wrong.file}: ${KINDS.test(wrong.file) ? 'no such file' : 'a .png or a .jpg'}`);
  return all;
}

/** Each copied into the turns' folder with a line of its own beside it, written last: whoever finds that one finds its picture whole. */
export function handOver(dir, who, note, all, at) {
  const to = path.join(dir, 'pictures');
  if (all.length) mkdirSync(to, { recursive: true });
  all.forEach((p, k) => {
    const id = `${at}-${process.pid}-${k + 1}`;
    const name = `${id}${path.extname(p.file).toLowerCase()}`;
    copyFileSync(p.file, path.join(to, name));
    // (The first given is the first shown: the newest of them.)
    writeFileSync(path.join(to, `${id}.new`), JSON.stringify({ at: at - k, who, words: p.words, note, files: [name] }));
    renameSync(path.join(to, `${id}.new`), path.join(to, `${id}.json`));
  });
}
