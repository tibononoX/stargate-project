// Builds one of the two apps (main.js picks by the name) both ways, into dist/: a portable file of its own ("Stargate 3D.exe",
// unpacked into a temporary folder at each start) and the folder as before ("Stargate 3D-win32-x64\Stargate 3D.exe", starting at
// once). electron-builder makes the folder as win-unpacked on its way to the portable file; it is then given the app's name,
// in place of the one built before.
//   node pack.mjs        "Stargate 3D"       (npm run pack)
//   node pack.mjs dev    "Stargate 3D Dev"   (npm run pack:dev)
import { execSync } from 'node:child_process';
import { existsSync, renameSync, rmSync } from 'node:fs';
import path from 'node:path';

const dev = process.argv[2] === 'dev';
const name = dev ? 'Stargate 3D Dev' : 'Stargate 3D';
const dist = path.join(import.meta.dirname, 'dist');
const args = ['electron-builder', '--win', 'portable', `-c.productName="${name}"`];
if (dev) args.push('-c.appId=fr.tibuntu.stargate3d.dev');
execSync(`npx.cmd ${args.join(' ')}`, { cwd: import.meta.dirname, stdio: 'inherit' });

const folder = path.join(dist, `${name}-win32-x64`);
// (Put aside whole before it is taken away: of an open copy's, deleting would take all but what it holds. Windows refuses to move it: it stays as it is.)
const old = `${folder}.old`;
rmSync(old, { recursive: true, force: true });
try {
  if (existsSync(folder)) renameSync(folder, old);
} catch {
  console.error(`${name} is open: its folder is left as it was. Close it, then build again.`);
  process.exit(1);
}
renameSync(path.join(dist, 'win-unpacked'), folder);
rmSync(old, { recursive: true, force: true });
console.log(`${path.join(dist, `${name}.exe`)}\n${path.join(folder, `${name}.exe`)}`);
