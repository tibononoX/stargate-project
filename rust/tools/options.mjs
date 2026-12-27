// Whether each of our crates is compiled one way, whatever is asked for: `node tools/options.mjs` from rust/ (nothing is built; docs/workflow/14, BT2).
// Cargo gives a library the options wanted by all that is asked for at once: `cargo build -p desk` and `cargo test -p world` wanted different ones of some small
// libraries, so `world` and all that rests on those was made anew for each. A library told here has its options named by the lowest of our crates that reaches it
// (base/Cargo.toml, "One set of options").
import { execFile } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HOME = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');

/** Cargo's own list of what it would compile: our libraries, each as all that it is made of (its libraries, their options, how each is compiled). */
export function made(units) {
  const seen = new Map();
  const whole = (k) => {
    if (!seen.has(k)) {
      const u = units[k];
      const name = u.pkg_id.replace(/^.*[/\\#]([^/\\#]+?)(?:[#@]([^#@]+))?$/, '$1 $2');
      const own = `${name} [${u.features.join(',')}]${u.target.kind.includes('proc-macro') || u.profile.opt_level === '0' ? ' (a build step)' : ''}`;
      const all = new Set([own]);
      seen.set(k, all);
      for (const d of u.dependencies) for (const x of whole(d.index)) all.add(x);
    }
    return seen.get(k);
  };
  const ours = new Map();
  units.forEach((u, k) => {
    if (!u.pkg_id.startsWith('path+') || u.mode !== 'build' || !u.target.kind.includes('lib')) return;
    const of = ours.get(u.target.name) ?? new Map();
    of.set([...whole(k)].sort().join('\n'), whole(k));
    ours.set(u.target.name, of);
  });
  return ours;
}

/** Left as they are: `make` takes its options from the card's library where a test has both, at a second's cost; nothing rests on `overview`, asked for alone. */
const LEFT = ['make', 'overview'];

/** The crates made more ways in all than any one asking needs, and by which libraries. `ways`: [how it was asked, `made` of it]. */
export function differ(ways) {
  const told = [];
  for (const crate of new Set(ways.flatMap(([, all]) => [...all.keys()]))) {
    if (LEFT.includes(crate)) continue;
    const has = ways.filter(([, all]) => all.has(crate));
    const all = new Map(has.flatMap(([how, of]) => [...of.get(crate)].map(([key, on]) => [key, { how, on }])));
    if (all.size <= Math.max(...has.map(([, of]) => of.get(crate).size))) continue;
    const sets = [...all.values()];
    const some = [...new Set(sets.flatMap(({ on }) => [...on]))].filter((lib) => !sets.every(({ on }) => on.has(lib)));
    told.push({ crate, ways: all.size, libraries: some.map((lib) => `${lib}, as in ${sets.find(({ on }) => on.has(lib)).how}`).sort() });
  }
  return told;
}

const asked = (args) =>
  new Promise((done, fail) =>
    // (Its list of units is for the trial version of Cargo alone, but for this word.)
    execFile('cargo', [...args, '--profile', 'live', '--offline', '--unit-graph', '-Zunstable-options'], { cwd: HOME, maxBuffer: 1 << 29, env: { ...process.env, RUSTC_BOOTSTRAP: '1' } }, (e, out, err) =>
      e ? fail(new Error(err)) : done([args.join(' '), made(JSON.parse(out).units)]),
    ),
  );

/** Every way of asking for one crate, the driven game, and all at once: what holds for these holds for any few together. */
export async function looked() {
  const crates = readdirSync(HOME).filter((d) => existsSync(path.join(HOME, d, 'Cargo.toml')));
  const list = [['test', '--workspace'], ['build', '-p', 'desk', '--features', 'driven'], ...crates.flatMap((c) => [['build', '-p', c], ['test', '-p', c]])];
  const ways = list.map(() => null);
  let at = 0;
  const next = async () => {
    for (let k = at++; k < list.length; k = at++) ways[k] = await asked(list[k]);
  };
  await Promise.all(Array.from({ length: 4 }, next));
  return differ(ways);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const told = await looked();
  for (const { crate, ways, libraries } of told) console.log(`${crate} is made ${ways} ways, by the options of:\n  ${libraries.join('\n  ')}`);
  if (!told.length) console.log('each of our crates is made one way, whatever is asked for');
  process.exitCode = told.length ? 1 : 0;
}
