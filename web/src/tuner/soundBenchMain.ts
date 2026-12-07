// The sound bench's page (soundbench.html in development, /tools/soundbench for admins): with ?run, every scene's cost (soundBench.ts costs)
// and with &parts what each part costs, written on the page and posted to scripts/bench/collect.mjs; without, nothing (the console's use).
import { costs, parts, workerCheck } from './soundBench.ts';

const query = new URLSearchParams(location.search);
Object.assign(document.body.style, { font: '14px monospace', whiteSpace: 'pre' });
document.body.append(query.has('run') ? 'measuring...\n' : 'Sound bench: add ?run, or use /src/tuner/soundBench.ts from the console.\n');
if (query.has('run')) {
  const result: Record<string, unknown> = { browser: navigator.userAgent };
  try {
    result.worker = await workerCheck();
    result.costs = await costs(query.get('scenes')?.split(','), undefined, Number(query.get('seconds') ?? 30));
    if (query.has('parts')) result.parts = await parts();
  } catch (error) {
    result.error = String((error as Error).stack ?? error);
  }
  document.body.append(JSON.stringify(result, null, 1));
  await fetch('http://127.0.0.1:8765/', { method: 'POST', body: JSON.stringify(result) }).catch(() => {});
}
