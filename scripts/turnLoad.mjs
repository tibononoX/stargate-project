// What a turn takes of the computer (the owner, 2026-12-23: "keep "logs" or "telemetry" for each turns so we gather data and better spread the load on
// the computer"), kept with the turn once it ends (scripts/turn.mjs, done.jsonl). It is the whole computer that is measured, the other turn and the
// owner's own programs with it: `alone` is what was measured with no other turn beside. Costs a third of a millisecond a look; the graphics card is
// asked by a program of its driver, a tenth of a second, seldom, and never beside a timing.
import { execFile, execFileSync } from 'node:child_process';
import os from 'node:os';

export const LOOK_MS = 5000;
const CARD_EVERY = 4;
/** Under this share of the processor, percent, with somebody in line, there was room for one more. */
export const ROOM = 60;

/** How much of the computer the sessions may take, which the owner picks in their overview (2026-12-24: "there'll be 3 modes "Slow, normal, full" to cap how much
 *  the sessions can use from the computer, I'll let you decide the figures"; of the first: "maximum of 50% of everything [...] so I can continue using the computer").
 *    cap    the share of the processor's threads, percent, that Windows holds all the turns' programs to (scripts/turnCap.ps1), the others left to the
 *           owner's own; 0, all of them. A timing is held in the first only, where none starts: its figures would be wrong.
 *    third  a third job starts beside two while the processor, by what it did of late and what such a job takes, stays under this; 0, never; Infinity, whatever
 *           the processor does (the owner, 2026-12-25: "Yes, make both"; under 120 before it, it said no for 4.3 hours of a day: docs/workflow/11, W1). Slow has since then
 *           what Normal had ("slow should have the current normal mode behavior"; 70 before). Over a hundred: a job was measured alone, and takes less beside others
 *    games  turns that run the game at once: nothing can hold the graphics card under a share; one copy takes 14 to 46 % of it
 *  (Their names there, since "Rename those in Slower, Slow, Normal", 2026-12-24: slow is Slower, normal is Slow, full is Normal. The words here and in mode.json
 *  stay, or a mode picked before would be read as another.)
 *  (Replayed on the 589 turns before it, with their waits of 66 h: a third job and a second game together take away a quarter to a third of them, either
 *  one alone 3 and 10 %, a fourth job nothing more: the processor has 8 cores for its 16 threads.) */
export const MODES = {
  slow: { cap: 50, third: 0, games: 1, timings: false },
  normal: { cap: 75, third: 120, games: 2, timings: true },
  full: { cap: 0, third: Infinity, games: 2, timings: true },
};
/** How far back "of late" goes. */
export const LATELY_MS = 30_000;
/** What Windows and the owner's own programs take, percent, which each `alone` holds too; a job never measured. */
const REST = 8;
const UNKNOWN = 26;
const SHARED = 32;
/** The memory that must be left for a third, GB; the card's held at most with one more copy of the game, which takes some 3 of its 16 GB, MB. */
const FREE_GB = 12;
const CARD_MB = 13_000;
const GAME_MB = 3_000;

/** What such a turn takes of the processor by itself, percent, but builds and tests beside others no more than the threads they are left there (scripts/turnShare.mjs): the middle one of the last five of its session and kind measured alone, else of its kind. */
export function takes(done, t) {
  const like = (of, n) => done.filter((d) => d.kind === t.kind && !d.timing && !d.slow && d.load?.alone !== undefined && of(d)).slice(-n).map((d) => d.load.alone).sort((a, b) => a - b);
  const own = like((d) => d.who === t.who, 5);
  const all = own.length >= 3 ? own : like(() => true, 40);
  const most = ['build', 'tests'].includes(t.kind) ? SHARED : 100;
  return all.length ? Math.min(Math.max(all[Math.floor(all.length / 2)] - REST, 5), most) : UNKNOWN;
}

/** Whether there is room for one more job that takes `need`: `busy`, the processor of late, undefined until it was watched long enough; `young`, what those
 *  take that started since, which it does not show yet; `free`, GB; `third`, the mode's: without a limit, only the memory counts. */
export const roomy = ({ busy, young, need, free, third }) => free >= FREE_GB && (third === Infinity || (busy !== undefined && busy + young.reduce((a, b) => a + b, 0) + need <= third));

/** The processor's mean of late, percent, looked at each time it is asked; undefined until it was looked at long enough. */
export function lately(look = spent, now = Date.now) {
  const looks = [];
  return () => {
    looks.push({ at: now(), ...look() });
    while (looks.length > 2 && looks.at(-1).at - looks[1].at >= LATELY_MS) looks.shift();
    const [a, b] = [looks[0], looks.at(-1)];
    return b.at - a.at >= LATELY_MS && b.all > a.all ? (100 * (b.work - a.work)) / (b.all - a.all) : undefined;
  };
}

/** Whether the graphics card has the memory for one more copy of the game, with the `opening` that may not have taken theirs yet; not, where nothing tells. */
export function cardRoomy(opening, held = cardHeld) {
  const now = held();
  return now !== undefined && now + (opening + 1) * GAME_MB <= CARD_MB;
}
function cardHeld() {
  try {
    const mb = Number(execFileSync('nvidia-smi', ['--query-gpu=memory.used', '--format=csv,noheader,nounits'], { encoding: 'utf8', windowsHide: true, timeout: 4000 }).split('\n')[0]);
    return Number.isFinite(mb) && mb > 0 ? mb : undefined;
  } catch {
    return undefined;
  }
}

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
