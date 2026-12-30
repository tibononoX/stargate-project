// Frame figures come from a timing alone (the owner, 2026-12-26: "you reserve a timing slot instead of trying to run it alongside other sessions / figure out a rule to prevent
// that from happening again"). scripts/turn.mjs refuses an ordinary turn that asks for some; what runs in one gives none (`STARGATE_TIMING` is "0": rust/desk/src/bench.rs, rust/tools/page.mjs).

/** Words of frame figures. Those only: of 3,075 turns in four days "timed", "timing" and "speed" stood mostly in jobs that timed nothing; these in five, one of them no timing, and it did want them. */
const WORDS = /\bfps\b|\bframe[ -]?(?:rate|time)s?\b|\bframes? (?:a|per) second\b|\bms (?:a|per) frame\b/i;
/** The order `frames 5` of a driven copy or page, in a script: alone on its line or in its quotes. */
const ORDER = /(?:^|['"`;])[ \t]*(frames[ \t]+\d+(?:\.\d+)?)[ \t]*(?=['"`;]|$)/m;

/** What of an ordinary turn asks for frame figures, in its own words; undefined, nothing does. `text`, its command with the scripts it runs (`textOf`, scripts/turnCheck.mjs). */
export const asksFrames = (purpose, command, text) => WORDS.exec(`${purpose ?? ''}\n${command}`)?.[0] ?? ORDER.exec(text ?? command)?.[1];
/** What it is told in place of a turn. */
export const refused = (said) => `NOT RUN: it speaks of "${said}", and frame figures come from a timing alone: beside other jobs they are wrong. Ask again with --timing: it runs by itself, at any hour. What is only looked at is another run, in an ordinary turn, with no figures; if this one tells none, say so in other words.`;

/** Whether a job that waits should be over before the last of those that run is: it then starts though a timing is next, which waits for that one anyhow (the owner, 2026-12-26: "it should lock up
 *  much closer to the supposed end of long job"). In the three days before, the turns stood shut so for 638 minutes, 164 times. By what each ticket says it lasts (`lasts`, scripts/turnTold.mjs);
 *  so nothing let in puts the timing off, but where it takes longer than it should. One that runs past its time (`past`) lets in short tests and builds alone (the owner, 2026-12-30: "Yes, let short jobs in when running
 *  ones overrun"; it had been taken for about to end, and a turn stood empty some 33 minutes in ten hours): it goes on for as much more as such ones did, `MORE` of what it has run (rust/overview/src/read/guess.rs). */
export const fits = (me, running, now) => me.lasts > 0 && running.some((t) => !t.timing && !t.play && t.lasts > 0 && now + me.lasts <= Math.max(t.started + t.lasts, short(me) && past(t, now) ? now + (now - t.started) * MORE : 0));
/** Tests or a build of three minutes at most. Those let in so are all of these, and make no room by running late themselves: else, one after another, they would keep a timing out for good. */
const SHORT_MS = 3 * 60_000;
const MORE = 0.45;
const short = (t) => t.lasts <= SHORT_MS && !['open', 'pictures'].includes(t.kind);
const past = (t, now) => !short(t) && now >= t.started + t.lasts;
