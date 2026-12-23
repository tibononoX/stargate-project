// What a turn takes of the computer (the owner, 2026-12-23: "keep "logs" or "telemetry" for each turns so we gather data and better spread the load on
// the computer"), kept with the turn once it ends (scripts/turn.mjs, done.jsonl). It is the whole computer that is measured, the other turn and the
// owner's own programs with it: `alone` is what was measured with no other turn beside. Costs a third of a millisecond a look; the graphics card is
// asked by a program of its driver, a tenth of a second, seldom, and never beside a timing.
import { execFile } from 'node:child_process';
import os from 'node:os';

export const LOOK_MS = 5000;
const CARD_EVERY = 4;
/** Under this share of the processor, percent, with somebody in line, there was room for one more. */
export const ROOM = 60;

const mean = (all) => (all.length ? Math.round(all.reduce((a, b) => a + b, 0) / all.length) : undefined);

/** The looks of a turn, in short. A look: how busy the processor was since the last, percent, the memory free, GB, the other turns running, whether
 *  one waited that this turn is to tell of. A card's: percent, and MB held. */
export function summed(looks, cards, every = LOOK_MS) {
  if (!looks.length) return undefined;
  const busy = looks.map((l) => l.cpu).sort((a, b) => a - b);
  return {
    cpu: mean(busy),
    high: Math.round(busy[Math.floor(0.9 * (busy.length - 1))]),
    alone: mean(looks.filter((l) => !l.beside).map((l) => l.cpu)),
    beside: Math.max(...looks.map((l) => l.beside)),
    free: Math.round(Math.min(...looks.map((l) => l.free))),
    card: mean(cards.map((c) => c.busy)),
    held: cards.length ? Math.max(...cards.map((c) => c.held)) : undefined,
    room: Math.round((looks.filter((l) => l.waited && l.cpu < ROOM).length * every) / 1000),
  };
}

/** Two stretches of one turn told as one, each by how long it was, ms. */
export function joined(a, longA, b, longB) {
  if (!a || !b) return a ?? b;
  const by = (k) => (a[k] === undefined || b[k] === undefined ? (a[k] ?? b[k]) : Math.round((a[k] * longA + b[k] * longB) / Math.max(longA + longB, 1)));
  const most = (k) => (a[k] === undefined && b[k] === undefined ? undefined : Math.max(a[k] ?? 0, b[k] ?? 0));
  return { cpu: by('cpu'), high: most('high'), alone: by('alone'), beside: most('beside'), free: Math.min(a.free, b.free), card: by('card'), held: most('held'), room: a.room + b.room };
}

/** The processor's time so far, all its threads': at work, and in all. */
function spent() {
  const all = os.cpus().map((c) => c.times);
  const work = all.reduce((a, t) => a + t.user + t.nice + t.sys + t.irq, 0);
  return { work, all: work + all.reduce((a, t) => a + t.idle, 0) };
}

/** Watches until it is stopped, which gives what it saw. `turns` gives those there are now; `me`, this one's id. */
export function watch(turns, me, timing) {
  const looks = [];
  const cards = [];
  let last = spent();
  const card = () =>
    execFile('nvidia-smi', ['--query-gpu=utilization.gpu,memory.used', '--format=csv,noheader,nounits'], { windowsHide: true, timeout: 4000 }, (e, out) => {
      const [busy, held] = String(out ?? '').split('\n')[0].split(',').map(Number);
      if (!e && Number.isFinite(busy) && Number.isFinite(held)) cards.push({ busy, held });
    });
  const look = () => {
    try {
      const now = spent();
      const running = turns().filter((t) => t.started).sort((a, b) => a.started - b.started);
      // (One of those running tells of who waited, or it would be told twice.)
      const waited = running[0]?.id === me && turns().some((t) => !t.started && !t.timing);
      if (now.all > last.all) looks.push({ cpu: (100 * (now.work - last.work)) / (now.all - last.all), free: os.freemem() / 2 ** 30, beside: running.filter((t) => t.id !== me).length, waited });
      last = now;
      if (!timing && looks.length % CARD_EVERY === 1) card();
    } catch { /* What is not seen is not told: the job goes on. */ }
  };
  const beat = setInterval(look, LOOK_MS); // Not an animation: a script's own look.
  return () => {
    clearInterval(beat);
    if (!looks.length) look();
    return summed(looks, cards);
  };
}
