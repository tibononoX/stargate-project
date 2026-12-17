// Today's game timed at the trial's views, against the Rust program's `--time` (docs/WEBGPU_PLAN.md, phase 0): the card's time for the land and the sky by the
// game's own timer, frames a second, the card's clock, the memory the game takes on it. The views gone through once first, then timed `rounds` times over.
// No other copy of the game may be open (CLAUDE.md). From the root:
//   $env:STARGATE_DEV_APP = '<the Dev app>'; node rust/tools/today/timeGame.mjs http://localhost:5191 [1km,37km: all] [rounds: 3] [--vulkan] [--bare: no trees, grass nor stones]
import { execFileSync } from 'node:child_process';
import { VIEWS, openGame, wait } from './game.mjs';

const args = process.argv.slice(2).filter((a) => !a.startsWith('--'));
const flags = process.argv.slice(2).filter((a) => a.startsWith('--') && a !== '--bare');
const bare = process.argv.includes('--bare');
const [at = 'http://localhost:5191', which = 'all', rounds = '3'] = args;
const views = which === 'all' ? Object.keys(VIEWS) : which.split(',');
const median = (v) => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)];
const clock = () => execFileSync('nvidia-smi', ['--query-gpu=clocks.sm,utilization.gpu', '--format=csv,noheader,nounits'], { encoding: 'utf8' }).trim();
const game = await openGame({ at, who: 'Rust trial, timing', inject: false, flags });
const kept = Object.fromEntries(views.map((v) => [v, []]));
try {
  const from = Date.now();
  for (let round = 0; round <= Number(rounds); round++)
    for (const view of views) {
      await game.go(view);
      if (!round) {
        console.log(`${view}: ready ${((Date.now() - from) / 1000).toFixed(0)} s after it was opened`);
        continue;
      }
      if (bare) await game.evaluate('landShot.detail({ trees: 0, things: 0, grass: 0 })');
      await wait(2500);
      await game.evaluate('landShot.trial(0)');
      const [beats, t] = [await game.evaluate('landShot.beats'), performance.now()];
      await wait(5000);
      const now = JSON.parse(await game.evaluate('JSON.stringify({ t: landShot.timing, beats: landShot.beats, once: landShot.once().now, size: [document.querySelector("canvas").width, document.querySelector("canvas").height] })'));
      const row = { land: now.t.land, sky: now.t.sky, all: now.t.all, fps: ((now.beats - beats) / (performance.now() - t)) * 1000, clock: clock() };
      kept[view].push(row);
      console.log(`${view}, round ${round}: land ${row.land?.toFixed(2)} ms, sky ${row.sky?.toFixed(2)}, all ${row.all?.toFixed(2)}, ${row.fps.toFixed(0)} frames a second, ${now.size.join(' x ')}, way ${now.once.once}; card ${row.clock}`);
    }
  for (const view of views) console.log(`${view}: land ${median(kept[view].map((r) => r.land)).toFixed(2)} ms, ${median(kept[view].map((r) => r.fps)).toFixed(0)} frames a second`);
  const ps = `(Get-Counter '\\GPU Process Memory(*)\\Dedicated Usage').CounterSamples | ? { $_.CookedValue -gt 5e7 } | % { $_.InstanceName + ' ' + [math]::Round($_.CookedValue / 1e6) }`;
  console.log('on the card, MB, by process:\n' + execFileSync('powershell', ['-NoProfile', '-Command', ps], { encoding: 'utf8' }).trim());
  console.log(execFileSync('powershell', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process -Filter \"Name='Stargate 3D Dev.exe'\" | ? { $_.CommandLine -match 'gpu-process' } | % { 'the game draws in process ' + $_.ProcessId }"], { encoding: 'utf8' }).trim());
} finally {
  await game.close();
}
