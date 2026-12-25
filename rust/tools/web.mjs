// The game built for a page (rust/docs/systems/the-page.md), here (tools/web.ps1, which serves it too) and on GitHub (.github/workflows/ci.yml) alike.
//   node tools/web.mjs [--threads] [--compressed] [--driven] [--out=folder] [--bound]
//   --threads     with its jobs' threads, Workers of the browser: built by a second compiler, for the page alone (the owner, 2026-12-23)
//   --compressed  each large file beside itself as a browser takes it compressed (.br): the site's server sends those (server/src/app.ts serveGalaxy)
//   --out         where the page goes; else in the build folder (CARGO_TARGET_DIR, rust/target): web-threads, or web
//   --driven      it takes orders as a driven copy of desk does (tools/page.mjs, 'do ...'): for who tries it, never for the site
//   --bound       nothing compiled: the page put together again from what was built last
// Needs: the compiler's wasm32-unknown-unknown target (and rust-src, for the second); wasm-bindgen of Cargo.lock's version; Node.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, constants } from 'node:zlib';

const SECOND = 'nightly-2026-12-20';
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const args = process.argv.slice(2);
const [threads, compressed, bound, driven] = ['--threads', '--compressed', '--bound', '--driven'].map((a) => args.includes(a));
// (In the build folder one is told, as every session's own is: docs/WORKFLOW.md, 4.)
const built = resolve(process.env.CARGO_TARGET_DIR ?? join(root, 'target'));
const target = threads ? join(built, 'threads') : built;
const out = resolve(args.find((a) => a.startsWith('--out='))?.slice(6) ?? join(built, threads ? 'web-threads' : 'web'));

function run(what, of, env = {}) {
  const { status, error } = spawnSync(what, of, { cwd: root, stdio: 'inherit', env: { ...process.env, ...env } });
  if (error || status !== 0) throw new Error(`${what} failed${error ? `: ${error.message}` : ''}`);
}
const from = (...names) => join(root, ...names);

if (!bound) {
  const build = ['build', '--locked', '--profile', 'live', '--target', 'wasm32-unknown-unknown', '-p', 'site', '--target-dir', target, ...(driven ? ['--features', 'driven'] : [])];
  if (threads) {
    // (One memory for all of them, asked for by name: left out, it builds all the same and has none, so what is made is looked into below.)
    const link = ['--shared-memory', '--import-memory', '--max-memory=4294967296', ...['__wasm_init_tls', '__tls_size', '__tls_align', '__tls_base', '__heap_base'].map((e) => `--export=${e}`)];
    const flags = ['-Ctarget-feature=+simd128,+atomics,+bulk-memory', ...link.map((l) => `-Clink-arg=${l}`)].join(' ');
    run('cargo', [`+${SECOND}`, ...build, '-Zbuild-std=std,panic_abort'], { RUSTFLAGS: flags });
  } else {
    run('cargo', build);
  }
}

const version = /name = "wasm-bindgen"\r?\nversion = "([^"]+)"/.exec(readFileSync(from('Cargo.lock'), 'utf8'))[1];
const has = spawnSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).stdout?.trim().split(' ')[1];
if (has !== version) throw new Error(`wasm-bindgen ${version} is needed, ${has ?? 'none'} is there: cargo install wasm-bindgen-cli --version ${version}`);
mkdirSync(out, { recursive: true });
run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', out, '--out-name', 'site', join(target, 'wasm32-unknown-unknown', 'live', 'site.wasm')]);
if (threads && !/shared: *true/.test(readFileSync(join(out, 'site.js'), 'utf8'))) throw new Error("it was built without its threads' memory");

for (const f of ['index.html', 'page.js', 'hand.js', 'kept.js', 'page.css']) cpSync(from('site', 'page', f), join(out, f));
for (const f of ['Michroma-Regular.ttf', 'ChakraPetch-Medium.ttf']) cpSync(from('ui', 'src', 'fonts', f), join(out, 'fonts', f));
// Today's clips and the real sounds in takes, as desk reads them, and their list.
const clips = [resolve(root, '..', 'web', 'src', 'assets', 'sounds'), from('sound', 'recordings')];
const sounds = join(out, 'sounds');
rmSync(sounds, { recursive: true, force: true });
const names = clips.flatMap((dir) => readdirSync(dir, { recursive: true, withFileTypes: true })
  .filter((f) => f.isFile() && f.name.endsWith('.mp3'))
  .map((f) => {
    const n = relative(dir, join(f.parentPath, f.name)).replaceAll('\\', '/').replace(/\.mp3$/, '');
    mkdirSync(dirname(join(sounds, n)), { recursive: true });
    cpSync(join(dir, `${n}.mp3`), join(sounds, `${n}.mp3`));
    return n;
  })
  .sort());
writeFileSync(join(sounds, 'list.json'), JSON.stringify(names));

// The licences of all it is made with, which most of them ask to go with it: each library by its name, then each text once (/legal sends to it).
{
  // (It asks for the libraries of every crate here, the page's or not: a computer that has only ever built the page downloads the others now.)
  const { stdout, status, error } = spawnSync('cargo', ['metadata', '--format-version=1', '--locked', '--filter-platform', 'wasm32-unknown-unknown'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });
  if (error || status !== 0) throw new Error(`cargo metadata failed${error ? `: ${error.message}` : ''}`);
  const { packages, resolve: { nodes } } = JSON.parse(stdout);
  const [byId, uses] = [new Map(packages.map((p) => [p.id, p])), new Map(nodes.map((n) => [n.id, n.deps.filter((d) => d.dep_kinds.some((k) => k.kind === null)).map((d) => d.pkg)]))];
  const met = new Set();
  const go = (id) => { if (!met.has(id)) { met.add(id); uses.get(id).forEach(go); } };
  go(packages.find((p) => p.name === 'site').id);
  const texts = new Map();
  const add = (text, who) => texts.set(text, [...(texts.get(text) ?? []), who]);
  const lines = [...met].map((id) => byId.get(id)).filter((p) => p.source).sort((a, b) => a.name.localeCompare(b.name)).map((p) => {
    const folder = dirname(p.manifest_path);
    for (const f of readdirSync(folder).filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f) && statSync(join(folder, f)).isFile())) add(readFileSync(join(folder, f), 'utf8').replaceAll('\r\n', '\n').trim(), p.name);
    return `${p.name} ${p.version}: ${p.license ?? 'see its text'}${p.authors.length ? `, ${p.authors.map((a) => a.replace(/ *<[^>]*>/, '')).join(', ')}` : ''}${p.repository ? `, ${p.repository}` : ''}`;
  });
  for (const f of ['OFL-Michroma.txt', 'OFL-ChakraPetch.txt']) add(readFileSync(from('ui', 'src', 'fonts', f), 'utf8').replaceAll('\r\n', '\n').trim(), `the font ${f.slice(4, -4)}`);
  const all = [...texts].map(([text, who]) => `${'='.repeat(100)}\n${who.join(', ')}\n\n${text}`);
  writeFileSync(join(out, 'licences.txt'), `Stargate Galaxy is made with these libraries, and with Rust's own (MIT OR Apache-2.0, https://www.rust-lang.org):\n\n${lines.join('\n')}\n\n${all.join('\n\n')}\n`);
}

const mb = (f) => (statSync(join(out, f)).size / 1e6).toFixed(1);
for (const f of ['site_bg.wasm', 'site.js']) {
  if (existsSync(join(out, `${f}.br`))) rmSync(join(out, `${f}.br`));
  if (!compressed) continue;
  const whole = readFileSync(join(out, f));
  const params = { [constants.BROTLI_PARAM_QUALITY]: 9, [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: whole.length };
  writeFileSync(join(out, `${f}.br`), brotliCompressSync(whole, { params }));
}
console.log(`built in ${out}: the game ${mb('site_bg.wasm')} MB${compressed ? `, ${mb('site_bg.wasm.br')} compressed` : ''}, ${names.length} clips`);
