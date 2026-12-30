// Frame figures come from a timing alone (the owner, 2026-12-26: "you reserve a timing slot instead of trying to run it alongside other sessions / figure out a rule to prevent
// that from happening again"). scripts/turn.mjs refuses an ordinary turn that asks for some; what runs in one gives none (`STARGATE_TIMING` is "0": rust/desk/src/bench.rs, rust/tools/page.mjs).

import { readFileSync } from 'node:fs';
import path from 'node:path';

/** Words of frame figures. Those only: of 3,075 turns in four days "timed", "timing" and "speed" stood mostly in jobs that timed nothing; these in five, one of them no timing, and it did want them. */
const WORDS = /\bfps\b|\bframe[ -]?(?:rate|time)s?\b|\bframes? (?:a|per) second\b|\bms (?:a|per) frame\b/i;
/** The order `frames 5` of a driven copy or page, in a script: alone on its line or in its quotes. */
const ORDER = /(?:^|['"`;])[ \t]*(frames[ \t]+\d+(?:\.\d+)?)[ \t]*(?=['"`;]|$)/m;

/** What of an ordinary turn asks for frame figures, in its own words; undefined, nothing does. `text`, its command with the scripts it runs (`textOf`, scripts/turnCheck.mjs). */
export const asksFrames = (purpose, command, text) => WORDS.exec(`${purpose ?? ''}\n${command}`)?.[0] ?? ORDER.exec(text ?? command)?.[1];
/** What it is told in place of a turn. */
export const refused = (said) => `NOT RUN: it speaks of "${said}", and frame figures come from a timing alone: beside other jobs they are wrong. Ask again with --timing: it runs by itself, at any hour. What is only looked at is another run, in an ordinary turn, with no figures; if this one tells none, say so in other words.`;

/** The owner's switch of the timings (2026-12-30: "If they're paused we'll let them accumulate until I turn it back on"), a file that their overview alone writes and takes away, never a session.
 *  Undefined, they are on; else those asked for after that moment wait: the ones before it the owner has let go, together (the same day: "a button "start timing runs""), 0 none. */
export function untimed(dir) {
  try {
    const run = JSON.parse(readFileSync(path.join(dir, 'untimed.json'), 'utf8'))?.run;
    return Number.isFinite(run) ? run : 0;
  } catch (e) {
    return e.code === 'ENOENT' ? undefined : 0;
  }
}
/** Whether `t` counts in line: all but a timing the owner holds back, by the mode (`timings`) or that switch (`off`). */
export const counted = (t, timings, off) => t.started || !t.timing || t.play || (timings && !(t.asked > off));

/** Whether a timing that waits holds back the heavy jobs that have not started, but those that `fits` lets by: from when it asked (the owner, 2026-12-26: "when those jobs are long too, timings
 *  basically get stuck in the waiting list"; for an hour it had let all of them go, docs/workflow/11, W2 and W5). One that waits for open copies which hold no turn (`loose`) holds back nothing but
 *  the opening of one more, `opening`: nobody knows when those end. */
export const doorClosed = (tickets, opening = false) => tickets.some((t) => t.timing && !t.started && (opening || !t.loose));

/** What tells, look after look, whether of the copies a timing waits for, `whose` they are, one has held no turn for a while. A turn's copy is still on the timing's ticket for a moment after both
 *  are over: taken for one with no turn, it opened the door just as a turn came free, to whatever was next, and five timings stood in line all of the morning of 2026-12-30. */
export function lonely() {
  let since;
  return (whose, tickets, now) => {
    since = whose.some((who) => !tickets.some((t) => t.started && t.who === who)) ? (since ?? now) : undefined;
    return (since !== undefined && now - since >= LOOSE_MS) || undefined;
  };
}
const LOOSE_MS = 20_000;

/** Whether a job that waits should be over before the last of those that run is: it then starts though a timing is next, which waits for that one anyhow (the owner, 2026-12-26: "it should lock up
 *  much closer to the supposed end of long job"). In the three days before, the turns stood shut so for 638 minutes, 164 times. By what each ticket says it lasts (`lasts`, scripts/turnTold.mjs).
 *  One that runs past its time (`past`) lets in short tests and builds alone (the owner, 2026-12-30: "Yes, let short jobs in when running ones overrun"; it had been taken for about to end, and a
 *  turn stood empty some 33 minutes in ten hours): it goes on for as much more as such ones did, `MORE` of what it has run (rust/overview/src/read/guess.rs). */
export const fits = (me, running, now) => me.lasts > 0 && now + me.lasts <= room(me, running, now);
/** Until when those that run hold a timing back anyhow. One that was let in before it counts no longer than the time it was let in for (`until`), however late it runs or is found to be: one after
 *  another, those would keep a timing out for good. */
const room = (me, running, now) =>
  Math.max(0, ...running.filter((t) => !t.timing && !t.play && t.lasts > 0).map((t) => Math.max(Math.min(t.started + t.lasts, t.until ?? Infinity), short(me) && past(t, now) ? now + (now - t.started) * MORE : 0)));
/** That time, for `me`, which starts now among all of `tickets`; undefined where it passes no timing. */
export const until = (me, tickets, now) => {
  const running = tickets.filter((t) => t.started);
  return !me.timing && doorClosed(tickets) && fits(me, running, now) ? room(me, running, now) : undefined;
};
/** Tests or a build of three minutes at most. */
const SHORT_MS = 3 * 60_000;
const MORE = 0.45;
const short = (t) => t.lasts <= SHORT_MS && !['open', 'pictures'].includes(t.kind);
const past = (t, now) => !short(t) && !t.until && now >= t.started + t.lasts;
