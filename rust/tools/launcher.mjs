// The launcher as a player has it (rust/docs/systems/the-launcher.md), one file:
//   node tools/launcher.mjs --site=<address> [--out=folder] [--bound]
//   --site    where it asks for the game, for good: a launcher given can be told another only by the next one it takes from there
//   --out     where it goes, else `launcher-given` in the build folder (CARGO_TARGET_DIR, rust/target)
//   --bound   nothing compiled: what was built last
// (tools/launcher.ps1 is another: the owner's and the sessions' own, which starts our builds.)
// For any 64-bit processor, where the game asks for one of 2013 or after: it is what says so to a player who has none.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { forPlayer } from './beside.mjs';

const NAME = 'Stargate Galaxy Launcher.exe';
const args = process.argv.slice(2);
const option = (name) => args.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
const site = option('site');
if (!/^https?:\/\/[a-z0-9.-]+(:\d+)?$/i.test(site ?? '')) throw new Error(`--site=<https://its.name>, not ${site}`);
const built = resolve(process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../target', import.meta.url)));
const out = resolve(option('out') ?? join(built, 'launcher-given'));
const exe = forPlayer({ crate: 'launcher', cpu: 'x86-64', target: join(built, 'launcher'), env: { STARGATE_SITE: site }, build: !args.includes('--bound') });
if (!exe.includes(Buffer.from(site))) throw new Error(`it was not built for ${site}`);
mkdirSync(out, { recursive: true });
writeFileSync(join(out, NAME), exe);
console.log(`the launcher for ${site} in ${out}: ${(exe.length / 1e6).toFixed(1)} MB`);
