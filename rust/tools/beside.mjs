// What goes with the game wherever it is given, a page (web.mjs) or a player's folder (away.mjs): its sounds, and the licences of what it is made with; and how
// a program for a player is built (away.mjs, launcher.mjs).
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const text = (f) => readFileSync(f, 'utf8').replaceAll('\r\n', '\n').trim();

/**
 * A program as a player has it: Microsoft's C++ library built in, no folder of this computer named in it, for a processor of the kind `cpu`. Built apart from the
 * rest (`target`), as those words to the compiler are another build of every library. Its bytes, looked at for what would keep it from a player.
 */
export function forPlayer({ crate, bin = crate, cpu, target, more = [], env = {}, build = true }) {
  if (build) {
    // (Told so, .cargo/config.toml's own are not read: its processor said again.)
    const hidden = [[process.env.CARGO_HOME ?? join(homedir(), '.cargo'), 'cargo'], [homedir(), 'home'], [root, 'rust']];
    const flags = [`-Ctarget-cpu=${cpu}`, '-Ctarget-feature=+crt-static', ...hidden.reverse().map(([from, to]) => `--remap-path-prefix=${from}=${to}`)];
    const { status, error } = spawnSync('cargo', ['build', '--locked', '--profile', 'live', '-p', crate, '--bin', bin, ...more, '--target-dir', target], {
      cwd: root, stdio: 'inherit', env: { ...process.env, ...env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f') },
    });
    if (error || status !== 0) throw new Error(`cargo failed${error ? `: ${error.message}` : ''}`);
  }
  const exe = readFileSync(join(target, 'live', `${bin}.exe`));
  const holds = (what) => exe.includes(Buffer.from(what, 'latin1'));
  for (const [what, why] of [[homedir(), 'this computer\'s user is named in it'], ['VCRUNTIME140.dll', 'it asks for Microsoft\'s C++ library']]) if (holds(what)) throw new Error(`not to be given: ${why}`);
  return exe;
}

/** Today's clips and the real sounds in takes, as desk reads them, laid in `to`: their names, without `.mp3`. */
export function laidSounds(to) {
  rmSync(to, { recursive: true, force: true });
  return [resolve(root, '..', 'web', 'src', 'assets', 'sounds'), join(root, 'sound', 'recordings')].flatMap((dir) =>
    readdirSync(dir, { recursive: true, withFileTypes: true })
      .filter((f) => f.isFile() && f.name.endsWith('.mp3'))
      .map((f) => {
        const n = relative(dir, join(f.parentPath, f.name)).replaceAll('\\', '/').replace(/\.mp3$/, '');
        mkdirSync(dirname(join(to, n)), { recursive: true });
        cpSync(join(dir, `${n}.mp3`), join(to, `${n}.mp3`));
        return n;
      })
      .sort(),
  );
}

/**
 * The licences of all that `crate` is made with for `platform`, which most of them ask to go with it: each library by its name, then each text once.
 * `more`: others' things that go with it, [whose, the text].
 */
export function licences(crate, platform, more = []) {
  // (It asks for the libraries of every crate here, this one's or not: a computer that has only ever built one downloads the others now.)
  const { stdout, status, error } = spawnSync('cargo', ['metadata', '--format-version=1', '--locked', '--filter-platform', platform], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });
  if (error || status !== 0) throw new Error(`cargo metadata failed${error ? `: ${error.message}` : ''}`);
  const { packages, resolve: { nodes } } = JSON.parse(stdout);
  const [byId, uses] = [new Map(packages.map((p) => [p.id, p])), new Map(nodes.map((n) => [n.id, n.deps.filter((d) => d.dep_kinds.some((k) => k.kind === null)).map((d) => d.pkg)]))];
  const met = new Set();
  const go = (id) => { if (!met.has(id)) { met.add(id); uses.get(id).forEach(go); } };
  go(packages.find((p) => p.name === crate).id);
  const texts = new Map();
  const add = (what, who) => texts.set(what, [...(texts.get(what) ?? []), who]);
  const lines = [...met].map((id) => byId.get(id)).filter((p) => p.source).sort((a, b) => a.name.localeCompare(b.name)).map((p) => {
    const folder = dirname(p.manifest_path);
    for (const f of readdirSync(folder).filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f) && statSync(join(folder, f)).isFile())) add(text(join(folder, f)), p.name);
    return `${p.name} ${p.version}: ${p.license ?? 'see its text'}${p.authors.length ? `, ${p.authors.map((a) => a.replace(/ *<[^>]*>/, '')).join(', ')}` : ''}${p.repository ? `, ${p.repository}` : ''}`;
  });
  for (const f of ['OFL-Michroma.txt', 'OFL-ChakraPetch.txt']) add(text(join(root, 'ui', 'src', 'fonts', f)), `the font ${f.slice(4, -4)}`);
  for (const [who, what] of more) add(what, who);
  const all = [...texts].map(([what, who]) => `${'='.repeat(100)}\n${who.join(', ')}\n\n${what}`);
  return `Stargate Galaxy is made with these libraries, and with Rust's own (MIT OR Apache-2.0, https://www.rust-lang.org):\n\n${lines.join('\n')}\n\n${all.join('\n\n')}\n`;
}
