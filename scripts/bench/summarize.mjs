// The day/night bench's summary: for each planet, the frames a second and the graphics card's load by day, at
// dusk and dawn, and by night (the sun's height), and the worst stretch of its day.
// The year's bench (?year): each planet's frames a second and the card's load over its whole year, in its seasons, its
// slowest second and when, and the slowest frame as the clock jumped (a season's land made).
// Usage: node summarize.mjs <results.jsonl> <gpu.tsv>
import { readFileSync } from 'node:fs';

const [resultsFile, gpuFile] = process.argv.slice(2);
const gpu = readFileSync(gpuFile, 'utf8')
  .split(/\r?\n/)
  .filter(Boolean)
  .map((l) => l.split('\t').map((v) => Number(v.replace(',', '.'))));
/** The mean of the numbers there are (a second without a reading of the card counts for none). */
const mean = (all) => {
  const xs = all.filter(Number.isFinite);
  return xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : NaN;
};
const fmt = (x, w = 5) => (Number.isFinite(x) ? x.toFixed(0) : '-').padStart(w);
/** The browser's load around `t` (Windows is read about every two seconds). */
const loadAt = (t) => mean(gpu.filter(([at]) => at > t - 1500 && at <= t + 500).map(([, b]) => b));
/** The processor time the browser used around `t`, % of one core (older readings have none). */
const cpuAt = (t) => mean(gpu.filter(([at]) => at > t - 1500 && at <= t + 500).map(([, , , c]) => c));

for (const line of readFileSync(resultsFile, 'utf8').split(/\r?\n/).filter(Boolean)) {
  const r = JSON.parse(line);
  console.log(`${r.ua}\n${r.size}, a day in ${r.seconds} s, weather ${r.weather}, limit ${r.fps || 'none'} fps`);
  if (r.runs.some((run) => run.year)) console.log('planet               year h  storms |  year: fps  p95  gpu%  cpu% | slowest second: fps  gpu%  when                                      | slowest jump ms | by season: fps/gpu%');
  if (r.runs.some((run) => !run.parts && !run.cells && !run.year)) console.log('planet         |  day: fps  p95  gpu% | dusk/dawn: fps  gpu% | night: fps  p95  gpu% | worst 5 s: fps  gpu% at');
  for (const run of r.runs) {
    if (run.year) {
      const s = run.year.map((x) => ({ ...x, gpu: loadAt(x.t), cpu: cpuAt(x.t) }));
      const worst = s.reduce((a, b) => (b.beats < a.beats ? b : a), s[0] ?? {});
      const seasons = [...new Set(s.map((x) => (x.season.includes(' to ') ? 'turning' : x.season)))].map((name) => {
        const own = s.filter((x) => (x.season.includes(' to ') ? 'turning' : x.season) === name);
        return `${name} ${fmt(mean(own.map((x) => x.beats)), 0)}/${fmt(mean(own.map((x) => x.gpu)), 0)}`;
      });
      const when = `${worst.season}, ${worst.weather}, ${worst.wind} m/s, ${worst.hour}h`;
      console.log(
        `${run.label.padEnd(20)} ${fmt(run.yearHours, 6)} ${run.power.toFixed(1).padStart(7)} | ${fmt(mean(s.map((x) => x.beats)), 10)}${fmt(mean(s.map((x) => x.p95)))}${fmt(mean(s.map((x) => x.gpu)), 6)}${fmt(mean(s.map((x) => x.cpu)), 6)} | ${fmt(worst.beats, 19)}${fmt(worst.gpu, 6)}  ${when.padEnd(42)} | ${fmt(Math.max(...s.map((x) => x.jump)), 15)} | ${seasons.join(', ')}`,
      );
      continue;
    }
    if (run.cells) {
      // The matrix: each weather and variant (rows) at each moment of the day (columns): frames a second, card load.
      const times = [...new Set(run.cells.map((c) => c.time))];
      console.log(`${run.label}: game frames a second / graphics card % / processor % of a core, held a few seconds each`);
      console.log(`  ${'weather, variant'.padEnd(26)}${times.map((t) => t.padStart(19)).join('')}`);
      const rows = [...new Set(run.cells.map((c) => `${c.weather}, ${c.variant}`))];
      for (const row of rows) {
        const line = times.map((t) => {
          const c = run.cells.find((x) => `${x.weather}, ${x.variant}` === row && x.time === t);
          if (!c) return ''.padStart(19);
          const s = c.samples.map((x) => ({ ...x, gpu: loadAt(x.t), cpu: cpuAt(x.t) }));
          return `${fmt(mean(s.map((x) => x.beats)), 4)} /${fmt(mean(s.map((x) => x.gpu)), 4)}% /${fmt(mean(s.map((x) => x.cpu)), 4)}%`.padStart(19);
        });
        console.log(`  ${row.padEnd(26)}${line.join('')}`);
      }
      continue;
    }
    if (run.parts) {
      // An ablation: the planet held at one hour, each part off in turn.
      console.log(`${run.label} at ${run.hour}h, each part off in turn:                    fps   p95  gpu%  cpu%  page ms/frame`);
      for (const part of run.parts) {
        const s = part.samples.map((x) => ({ ...x, gpu: loadAt(x.t), cpu: cpuAt(x.t) }));
        const main = mean(s.map((x) => x.main));
        console.log(`  ${part.name.padEnd(46)} ${fmt(mean(s.map((x) => x.beats)))} ${fmt(mean(s.map((x) => x.p95)))} ${fmt(mean(s.map((x) => x.gpu)), 6)} ${fmt(mean(s.map((x) => x.cpu)), 5)} ${(Number.isFinite(main) ? main.toFixed(1) : '-').padStart(8)}`);
      }
      continue;
    }
    const s = run.samples.map((x) => ({ ...x, gpu: loadAt(x.t) }));
    const day = s.filter((x) => x.sun > 6);
    const twilight = s.filter((x) => x.sun <= 6 && x.sun >= -12);
    const night = s.filter((x) => x.sun < -12);
    let worst = { fps: Infinity };
    for (let i = 0; i + 5 <= s.length; i++) {
      const w = s.slice(i, i + 5);
      const fps = mean(w.map((x) => x.beats));
      if (fps < worst.fps) worst = { fps, gpu: mean(w.map((x) => x.gpu)), hour: w[2].hour };
    }
    const part = (xs, p95) => `${fmt(mean(xs.map((x) => x.beats)))}${p95 ? fmt(mean(xs.map((x) => x.p95))) : ''}${fmt(mean(xs.map((x) => x.gpu)), 6)}`;
    console.log(
      `${run.label.padEnd(14)} | ${part(day, true)}    |      ${part(twilight)}      | ${part(night, true)}   |  ${fmt(worst.fps)} ${fmt(worst.gpu, 5)}  ${String(worst.hour ?? '-').padStart(4)}h`,
    );
  }
}
