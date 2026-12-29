// The game as a player has it, away from the repository (rust/docs/systems/window-and-devices.md, "Away from the repository"), whole in one folder:
//   node tools/away.mjs [--driven] [--out=folder] [--bound]
//   --out     where it goes; else `away-game` in the build folder (CARGO_TARGET_DIR, rust/target). Emptied first: refused if it holds anything else
//   --driven  it takes orders as a driven copy of desk does (tools/drive.mjs): for who tries it, never for a player
//   --bound   nothing compiled: put together again from what was built last
// Without the development's own (`watch`), Microsoft's C++ library built in, and no folder of this computer named in it: built apart from the rest (its own
// folder of the build folder, `away`), as those words to the compiler are another build of every library.
// Needs, beside Rust: the Windows SDK, whose shader compiler goes with it (its `Redist` folder is what Microsoft lets one give).
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { laidSounds, licences } from './beside.mjs';

const NAME = 'Stargate Galaxy.exe';
const PLATFORM = 'x86_64-pc-windows-msvc';
const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const args = process.argv.slice(2);
const built = resolve(process.env.CARGO_TARGET_DIR ?? join(root, 'target'));
const target = join(built, 'away');
const out = resolve(args.find((a) => a.startsWith('--out='))?.slice(6) ?? join(built, 'away-game'));

const SDK = join(process.env['ProgramFiles(x86)'] ?? 'C:/Program Files (x86)', 'Windows Kits', '10');
const COMPILER = ['dxc.exe', 'dxcompiler.dll', 'dxil.dll'];
const redist = join(SDK, 'Redist', 'D3D', 'x64');
const none = COMPILER.filter((f) => !existsSync(join(redist, f)));
if (none.length) throw new Error(`the Windows SDK's ${none.join(', ')} not found in ${redist}`);

if (!args.includes('--bound')) {
  // (Told so, .cargo/config.toml's own are not read: its processor said again.)
  const hidden = [[join(process.env.CARGO_HOME ?? join(homedir(), '.cargo')), 'cargo'], [homedir(), 'home'], [root, 'rust']];
  const flags = ['-Ctarget-cpu=x86-64-v3', '-Ctarget-feature=+crt-static', ...hidden.reverse().map(([from, to]) => `--remap-path-prefix=${from}=${to}`)];
  const { status, error } = spawnSync('cargo', ['build', '--locked', '--profile', 'live', '-p', 'desk', '--bin', 'desk', '--no-default-features', ...(args.includes('--driven') ? ['--features', 'driven'] : []), '--target-dir', target], {
    cwd: root, stdio: 'inherit', env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f') },
  });
  if (error || status !== 0) throw new Error(`cargo failed${error ? `: ${error.message}` : ''}`);
}
const exe = readFileSync(join(target, 'live', 'desk.exe'));
// What would keep it from a player, looked for in what was built.
const holds = (what) => exe.includes(Buffer.from(what, 'latin1'));
for (const [what, why] of [[homedir(), 'this computer\'s user is named in it'], ['VCRUNTIME140.dll', 'it asks for Microsoft\'s C++ library']]) if (holds(what)) throw new Error(`not to be given: ${why}`);

const OURS = [NAME, 'compiler', 'sounds', 'licences.txt'];
const others = existsSync(out) ? readdirSync(out).filter((f) => !OURS.includes(f)) : [];
if (others.length) throw new Error(`${out} holds something else (${others.slice(0, 3).join(', ')}): another folder`);
rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, 'compiler'), { recursive: true });
writeFileSync(join(out, NAME), exe);
for (const f of COMPILER) cpSync(join(redist, f), join(out, 'compiler', f));
const sounds = laidSounds(join(out, 'sounds'));
const sdk = readdirSync(join(SDK, 'Licenses')).sort().at(-1);
for (const f of ['sdk_license.rtf', 'sdk_third_party_notices.rtf']) cpSync(join(SDK, 'Licenses', sdk, f), join(out, 'compiler', f));
writeFileSync(join(out, 'licences.txt'), licences('desk', PLATFORM, [["Microsoft's shader compiler (the folder compiler)", 'Its licence and notices are beside it: sdk_license.rtf, sdk_third_party_notices.rtf.']]));

const all = readdirSync(out, { recursive: true, withFileTypes: true }).filter((f) => f.isFile());
const mb = (bytes) => (bytes / 1e6).toFixed(1);
console.log(`the game for a player in ${out}: ${all.length} files, ${mb(all.reduce((sum, f) => sum + statSync(join(f.parentPath, f.name)).size, 0))} MB; the program alone ${mb(exe.length)}, ${sounds.length} sounds`);
