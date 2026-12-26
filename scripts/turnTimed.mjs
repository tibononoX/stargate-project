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
