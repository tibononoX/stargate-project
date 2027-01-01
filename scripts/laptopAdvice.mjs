// What a job is told, as it is asked for, when the laptop could do it, or a part of it, asked for another way (scripts/laptop.mjs; docs/workflow/16-the-laptop.md). Nothing is changed for it: its session alone knows whether
// one part needs what another makes.
import { CRATES, calls, drives, goes, holds, may, whole } from './laptop.mjs';
import { foretold } from './turnTests.mjs';

/** Whether the job `me` only runs tests, of crates that may be tested there, but by a script of its own round them (its words, `text`): it could go there, asked for plainly. (Of a day's jobs,
 *  2026-12-29, 59 could go there, and 224 more, sixteen hours of them, but for that.) */
export const hidden = (me, text, tests) => {
  const crates = tests?.calls ? tests.words.filter((w) => !w.startsWith('--')).map((w) => w.split(':')[0]) : [...text.matchAll(/\s-p\s+([\w-]+)/g)].map((m) => m[1]);
  return !me.far && !me.timing && me.lasts > 5 * 60_000 && Boolean(me.plan?.includes('test')) && me.plan.every((k) => ['build', 'test', 'check'].includes(k)) && crates.length > 0 && crates.every((c) => CRATES.includes(c));
};
const HIDDEN = '[turn] it only runs tests: with nothing else heavy in its script than scripts/rustTests.mjs, `cargo test -p`, `check` or `clippy`, `cargo run -p ... --example` or `-p tools -- docs`, no program started by its .exe nor folder of this computer named to them, such a job may be done on the laptop, beside those here (docs/workflow/16-the-laptop.md)';
/** Whether the job `me` builds the game, opens it and does a list in it, but with the build and the copy each by itself: as one command it could go there. */
const opened = (me, text) => !me.far && !me.timing && ['open', 'pictures'].includes(me.kind) && /\bcargo(?:\.exe)?[ \t]+build\b[^\n]*-p[ \t]+desk\b/.test(text) && drives(text).some(({ words }) => /--open=/.test(words) && /--do=/.test(words));
const OPENED = '[turn] it builds the game, then opens it for a list: as `node tools/drive.mjs <folder> --build --do=<file>` (in the place of the cargo build and of --open=), with nothing else heavy in its script, it may be done on the laptop, beside those here; the pictures come back in <folder> (docs/workflow/16-the-laptop.md)';

/** Of so many minutes of tests it is worth a job of their own: that waits in line once more, and is built there. */
const WORTH_MS = 5 * 60_000;
const short = (s) => { const one = s.replace(/\s+/g, ' ').trim(); return one.length > 110 ? `${one.slice(0, 107)}...` : one; };
/** The tests of a job that the laptop would take, `go`, were they a job of their own, what keeps them here beside them, `why`, and the tests that stay, `stay`; undefined, there are none, or the job goes as it is. */
export function parts(tests, env = process.env) {
  if (!tests || env.STARGATE_KEEP || goes(tests, env)) return undefined;
  const all = whole(tests).filter((w) => !w.startsWith('--')).flatMap((w) => { const [crate, units] = w.split(':'); return units ? units.split(',').map((u) => `${crate}:${u}`) : [w]; });
  const goesThere = (w) => CRATES.includes(w.split(':')[0]) && goes({ words: [w], rest: '' }, env);
  const [go, stay] = [all.filter(goesThere), all.filter((w) => !goesThere(w))];
  // (Without the tests' script, those asked for by cargo.)
  const cargo = [...new Set(calls(tests.rest).filter((c) => c[0] === 'test' && !may(c) && !c.some((w) => w.includes('$')) && goes({ words: [], rest: `cargo ${c.join(' ')}` }, env)).map((c) => `cargo ${c.join(' ')}`))];
  const why = holds(tests);
  return go.length + cargo.length && (why || stay.length) ? { go, stay, cargo, why } : undefined;
}
/** The names of a crate's programs together again, as they are asked for. */
const joined = (all) => [...Map.groupBy(all, (w) => w.split(':')[0])].map(([crate, some]) => (some.includes(crate) ? crate : `${crate}:${some.map((w) => w.split(':')[1]).join(',')}`)).join(' ');

/** What keeps the tests of the job `me` here, and the two jobs to ask for in its place (the owner, 2027-01-01, "Build it": in 36 hours 32 jobs held five and a half hours of tests here, one of 52 minutes for the made pages at
 *  its end). `last` tells how long such tests took the last time, ms; nothing, not known. */
export function split(me, tests, last) {
  const of = !me.far && !me.timing ? parts(tests) : undefined;
  if (!of) return undefined;
  const { go, stay, cargo, why } = of;
  // (What cargo is asked for by itself has no times kept: only of a job that is little else.)
  const long = go.length ? last(go) : me.plan?.includes('test') && me.plan.every((k) => ['build', 'test', 'check'].includes(k)) ? me.lasts : undefined;
  if (!(long > WORTH_MS)) return undefined;
  const [again, tested, minutes] = [tests.words.includes('--all') ? '--all ' : '', joined(go), Math.round(long / 60_000)];
  const [turn, script] = ['turn', 'rustTests'].map((n) => `node F:/devWeb/stargate-react/scripts/${n}.mjs`);
  const ask = (what, min, command) => `${turn} --who=${me.who} --kind=tests --for="${what}${min ? `, ${min} min` : ''}" -- ${command}`;
  return [
    `[turn] some ${minutes} min of tests stay on this computer for what is beside them: ${[why && `\`${short(why)}\``, stay.length && `${joined(stay)}, which the laptop cannot hold or do`].filter(Boolean).join('; ')}.`,
    '[turn] As a job of their own they may go to the laptop, beside this one. If they need nothing that the rest makes first, stop this and ask for the two (docs/workflow/16-the-laptop.md):',
    `  1. ${ask('<what they test>', minutes, go.length ? `${script} ${again}${tested}` : `bash -c "cd rust && ${cargo.join('; ').replaceAll('"', "'")}"`)}`,
    `  2. ${why ? `this one as it is, without ${go.length ? `${tested}${stay.length ? '' : ', the call of rustTests.mjs'}` : 'its cargo test'}` : ask('<what they test>', 0, `${script} ${again}${joined(stay)}`)}`,
  ].join('\n');
}

/** What to tell a job that could go there, or a part of it, asked for another way; `root`, the checkout it builds. */
export const advice = (me, text, tests, root = me.root, last = (words) => foretold(words, root)?.left) => split(me, tests, last) ?? (hidden(me, text, tests) ? HIDDEN : opened(me, text) ? OPENED : undefined);
