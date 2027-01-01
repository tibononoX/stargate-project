// The game built for a page (rust/docs/systems/the-page.md), here (tools/web.ps1, which serves it too) and on GitHub (.github/workflows/ci.yml) alike.
//   node tools/web.mjs [--threads] [--compressed] [--driven] [--out=folder] [--bound]
//   --threads     with its jobs' threads, Workers of the browser: built by a second compiler, for the page alone (the owner, 2026-12-23)
//   --compressed  each large file beside itself as a browser takes it compressed (.br): the site's server sends those (server/src/app.ts serveGalaxy)
//   --out         where the page goes; else in the build folder (CARGO_TARGET_DIR, rust/target): web-threads, or web
//   --driven      it takes orders as a driven copy of desk does (tools/page.mjs, 'do ...'): for who tries it, never for the site
//   --check       only whether it compiles, nothing made: what the game may do and a page may not (the card's things from thread to thread) is told in a minute or two
//   --bound       nothing compiled: the page put together again from what was built last
// Needs: the compiler's wasm32-unknown-unknown target (and rust-src, for the second); wasm-bindgen of Cargo.lock's version; Node.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, constants } from 'node:zlib';
import { laidSounds, licences } from './beside.mjs';

const SECOND = 'nightly-2026-12-20';
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const args = process.argv.slice(2);
const [threads, compressed, bound, driven, check] = ['--threads', '--compressed', '--bound', '--driven', '--check'].map((a) => args.includes(a));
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
  const build = [check ? 'check' : 'build', '--locked', '--profile', 'live', '--target', 'wasm32-unknown-unknown', '-p', 'site', '--target-dir', target, ...(driven ? ['--features', 'driven'] : [])];
  if (threads) {
    // (One memory for all of them, asked for by name: left out, it builds all the same and has none, so what is made is looked into below.)
    const link = ['--shared-memory', '--import-memory', '--max-memory=4294967296', ...['__wasm_init_tls', '__tls_size', '__tls_align', '__tls_base', '__heap_base'].map((e) => `--export=${e}`)];
    const flags = ['-Ctarget-feature=+simd128,+atomics,+bulk-memory', ...link.map((l) => `-Clink-arg=${l}`)].join(' ');
    // (Not found, it is told: rustup would else fetch another, bare, 590 MB, in its own folder.)
    run('cargo', [`+${SECOND}`, ...build, '-Zbuild-std=std,panic_abort'], { RUSTFLAGS: flags, RUSTUP_AUTO_INSTALL: '0' });
  } else {
    run('cargo', build);
  }
}
if (check) {
  console.log('it compiles for a page');
  process.exit(0);
}

const version = /name = "wasm-bindgen"\r?\nversion = "([^"]+)"/.exec(readFileSync(from('Cargo.lock'), 'utf8'))[1];
const has = spawnSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).stdout?.trim().split(' ')[1];
if (has !== version) throw new Error(`wasm-bindgen ${version} is needed, ${has ?? 'none'} is there: cargo install wasm-bindgen-cli --version ${version}`);
mkdirSync(out, { recursive: true });
run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', out, '--out-name', 'site', join(target, 'wasm32-unknown-unknown', 'live', 'site.wasm')]);
if (threads && !/shared: *true/.test(readFileSync(join(out, 'site.js'), 'utf8'))) throw new Error("it was built without its threads' memory");

for (const f of ['index.html', 'page.js', 'hand.js', 'kept.js', 'page.css']) cpSync(from('site', 'page', f), join(out, f));
for (const f of ['Michroma-Regular.ttf', 'ChakraPetch-Medium.ttf']) cpSync(from('ui', 'src', 'fonts', f), join(out, 'fonts', f));
// (Their list, for a page, which cannot look into a folder.)
const names = laidSounds(join(out, 'sounds'));
writeFileSync(join(out, 'sounds', 'list.json'), JSON.stringify(names));
writeFileSync(join(out, 'licences.txt'), licences('site', 'wasm32-unknown-unknown'));

const mb = (f) => (statSync(join(out, f)).size / 1e6).toFixed(1);
for (const f of ['site_bg.wasm', 'site.js']) {
  if (existsSync(join(out, `${f}.br`))) rmSync(join(out, `${f}.br`));
  if (!compressed) continue;
  const whole = readFileSync(join(out, f));
  const params = { [constants.BROTLI_PARAM_QUALITY]: 9, [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: whole.length };
  writeFileSync(join(out, `${f}.br`), brotliCompressSync(whole, { params }));
}
console.log(`built in ${out}: the game ${mb('site_bg.wasm')} MB${compressed ? `, ${mb('site_bg.wasm.br')} compressed` : ''}, ${names.length} clips`);
