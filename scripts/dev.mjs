// `npm run dev`: the server (tsx watch, port 8000) and the web dev server (Vite, port 5174) together.
// Vite forwards /api and /socket.io to the server. Ctrl+C stops both.
import { spawn } from 'node:child_process';

const apps = [
  ['server', '@stargate/server'],
  ['web', '@stargate/web'],
];

const children = apps.map(([name, workspace]) => {
  // one command string through the shell: npm is npm.cmd on Windows
  const child = spawn(`npm run dev -w ${workspace}`, { stdio: 'inherit', shell: true });
  child.on('exit', (code) => {
    console.log(`[dev] ${name} stopped (${code ?? 'signal'})`);
    stopAll();
  });
  return child;
});

let stopping = false;
function stopAll() {
  if (stopping) return;
  stopping = true;
  for (const child of children) if (child.exitCode === null) child.kill();
}

process.on('SIGINT', stopAll);
process.on('SIGTERM', stopAll);
