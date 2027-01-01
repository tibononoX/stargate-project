// What a session is told of the times it tells (the owner, 2026-12-24: "Make sure the sessions give a more accurate estimate too"): as it asks for a turn,
// how its last ones turned out beside what it said; as the turn ends, how long it took. The owner's overview reads the same words (rust/overview/src/read/guess.rs).

const ONES = ['one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve'];
const WORDS = { a: 1, an: 1, few: 3, fifteen: 15, twenty: 20, thirty: 30, forty: 40, fifty: 50, ...Object.fromEntries(ONES.map((w, k) => [w, k + 1])) };
const UNITS = { s: 1e3, seconds: 1e3, minute: 6e4, minutes: 6e4, min: 6e4, h: 36e5, hour: 36e5, hours: 36e5 };
const number = (w) => WORDS[w] ?? (/^\d+(\.\d+)?$/.test(w ?? '') ? Number(w) : undefined);

/** The time told in some words, ms, the last one told; undefined, none. */
export function timeTold(words) {
  const of = (words ?? '').toLowerCase().split(/[^\p{L}\p{N}.]+/u).map((w) => w.replace(/^\.+|\.+$/g, '')).filter(Boolean);
  let out;
  of.forEach((w, k) => {
    const unit = Object.hasOwn(UNITS, w) && UNITS[w];
    // ("45 s", "1 min 55 s", "1 h 5 min", as the turn says it; not what an apostrophe leaves.)
    if (!unit || (/^[sh]$/.test(w) && !/^\d/.test(of[k - 1] ?? ''))) return;
    const back = (n) => of[k - n];
    let much;
    if (back(2) === 'half' && /^an?$/.test(back(1))) much = 0.5;
    else if (back(3) === 'and' && back(2) === 'a' && back(1) === 'half') much = number(back(4)) + 0.5;
    else {
      const to = number(back(1));
      const from = /^(or|to)$/.test(back(2) ?? '') ? number(back(3)) : undefined;
      much = from === undefined ? to : (from + to) / 2;
    }
    const more = of[k + 1] === 'and' && of[k + 2] === 'a' ? ({ half: 0.5, quarter: 0.25 }[of[k + 3]] ?? 0) : 0;
    const ms = Math.trunc((much + more) * unit);
    const on = (w === 's' && /^min(utes?)?$/.test(back(2) ?? '')) || (/^min(utes?)?$/.test(w) && /^h(ours?)?$/.test(back(2) ?? ''));
    if (ms > 0) out = on ? (out ?? 0) + ms : ms;
  });
  return out;
}

/** What a turn is for, the time told at its end left out: the title of the game's window opened in it. */
export function what(purpose) {
  const [, first, last] = /^(.*\S)\s*[:;,.]\s+(.+)$/s.exec(purpose ?? '') ?? [];
  return (last && timeTold(last) && last.split(/\s+/).length <= 7 ? first : (purpose ?? '')).trim();
}

/** "45 s", "2 min 10 s": to five seconds, what a session can say. */
export const long = (ms) => {
  const s = Math.max(5, Math.round(ms / 5000) * 5);
  return s < 60 ? `${s} s` : `${Math.floor(s / 60)} min${s % 60 ? ` ${s % 60} s` : ''}`;
};

const LAST = 8;
/** Fewer say nothing yet; nearer than a third is near enough. */
const FEW = 3;
const NEAR = 4 / 3;

/** How many times as long as told a session's last turns of the same sort took, the middle one, with how many they are; undefined, too few to say. */
export function turnedOut(done, me) {
  const alike = (d) => d.who === me.who && d.code === 0 && !d.play && !d.kept && d.kind !== 'open' && !!d.timing === !!me.timing;
  const times = done.filter((d) => alike(d) && timeTold(d.purpose)).slice(-LAST).map((d) => (d.ended - d.started) / timeTold(d.purpose));
  return times.length < FEW ? undefined : { times: times.sort((a, b) => a - b)[Math.floor(times.length / 2)], of: times.length };
}

/** As it asks: where its times are off, by how much, and what this one's should then be. */
export function asked(done, me) {
  if (me.tested) return `[turn] it should take some ${long(me.tested)}, by how long the tests it is to run took the last time: the line goes by that`;
  const told = timeTold(me.purpose);
  const out = me.play || me.kind === 'open' || !told ? undefined : turnedOut(done, me);
  if (!out || (out.times < NEAR && out.times > 1 / NEAR)) return undefined;
  return `[turn] your last ${out.of} ${me.timing ? 'timings' : 'turns'} took ${out.times.toFixed(1)} times as long as you told: this one, told ${long(told)}, takes some ${long(told * out.times)} by that. Tell the next ones so`;
}

/** As it ends. */
export function ended(me, now) {
  const told = timeTold(me.purpose);
  const took = `[turn] it took ${long(now - me.started)}`;
  return told ? `${took}, you had told ${long(told)}` : `${took}: tell that, last in --for, for the next one like it`;
}

const BRIEF_MS = 60_000;
/** Whether it is a short job, by what it tells put right by how its session's last ones turned out: those told a minute that take four are none. */
export function brief(done, me) {
  const told = timeTold(me.purpose);
  if (me.timing || me.play) return undefined;
  if (me.tested) return me.tested <= BRIEF_MS || undefined;
  if (!told) return undefined;
  const out = me.kind === 'open' ? undefined : turnedOut(done, me);
  return told * Math.max(out?.times ?? 1, 1) <= BRIEF_MS || undefined;
}
/** How much each of its last ones counts beside the one after it; how many of everybody's own it is drawn towards. */
const [LESS, BY] = [0.7, 2];
/** How many times as long as told such a job takes: its session's last eight, the latest the most, drawn towards the middle one of everybody's last sixty. The same sum as the owner's overview
 *  makes (`usual`, rust/overview/src/read/guess.rs); the middle one of its session's alone came out 28 % too long, the middle one of 1,724 jobs (2027-01-01). */
function leans(done, me) {
  const open = (d) => !!d.kept || d.kind === 'open';
  const like = done.filter((d) => d.code === 0 && !d.play && !d.away && open(d) === open(me) && !!d.timing === !!me.timing && timeTold(d.purpose));
  const off = (d) => Math.log(Math.max(1, d.ended - d.started) / timeTold(d.purpose));
  const all = like.slice(-60).map(off).sort((a, b) => a - b);
  const [sum, of] = like.filter((d) => d.who === me.who).slice(-LAST).map(off).reduce(([s, n], x) => [x + LESS * s, 1 + LESS * n], [0, 0]);
  return Math.exp((sum + BY * (all[Math.floor(all.length / 2)] ?? 0)) / (of + BY));
}
/** How long a job should take, ms; undefined, it told none. */
export function lasts(done, me) {
  const told = timeTold(me.purpose);
  if (me.play) return undefined;
  // (By the tests it is to run, scripts/turnTests.mjs: nearer than any words.)
  if (me.tested) return me.tested;
  if (!told) return undefined;
  return Math.round(told * leans(done, me));
}
