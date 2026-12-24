// What the owner's overview (rust/overview, docs/WORKFLOW.md "The owner's overview") cannot read anywhere is told it by this, in one short line a
// thing: a question to the owner, a thing to try, what is new for a player, a figure measured. What the sessions do, their turns, their task lists, the
// commits, the bugs and the plans (docs/RUST_PLANS.md) it reads by itself: never tell those.
//
//   node scripts/tell.mjs --who=<short name> --ask="<the question>" | --try="<what to try, and where>"        prints its id
//   node scripts/tell.mjs --who=<short name> --settled=<id>
//   node scripts/tell.mjs --who=<short name> --new="<what a player now sees>"
//   node scripts/tell.mjs --who=<short name> --figure="<what>" --is=7.8 --unit=ms [--was=11.9] [--note="<how it was measured>"]
//   node scripts/tell.mjs --who=<short name> --plan=<percent used> --resets=<when, as get_usage says it> [--of=<one model's own limit>]   (asked for by workflowHook.mjs)
//   node scripts/tell.mjs --who=<short name> --alert="<a few words>" [--text="<one line>"] [--open=<https link, or a folder>] [--until=<45m, 2h, 18:30 or a date>]
//        a notice over every page of the overview, its button on the taskbar flashing, until the owner puts it away. Only what they must act on soon, or asked to be
//        told. Prints its id (--settled=<id> takes it back). The same words again, within an hour or before its --until, are the same notice. The overview may
//        be closed: it is there when it opens. Exit code 0 once written, 1 if it could not be.
//
// It adds lines to stargate-build/overview/told.jsonl, beside the repository, never in it.
import { appendFileSync, mkdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { folder } from './turn.mjs';

const KNOWN = ['who', 'note', 'ask', 'try', 'settled', 'new', 'figure', 'is', 'was', 'unit', 'plan', 'resets', 'of', 'alert', 'text', 'open', 'until'];
/** What told a plan's steps until 2026-12-23: "Finishing the game" is the sum of the plans' own pages since. */
const PLANS = /^(steps|--(step|phase|add|result|hours|now|done|todo)(=[\s\S]*)?)$/;

const folderThere = (f) => path.isAbsolute(f) && !!statSync(f, { throwIfNoEntry: false })?.isDirectory();
/** What a notice may open: a page of the web or a folder, never a program. */
function opened(what) {
  if (URL.canParse(what) && new URL(what).protocol === 'https:') return new URL(what).href;
  if (folderThere(what)) return path.resolve(what);
  throw new Error('--open: an https link, or a folder that is there, by its full path');
}
/** Until when a notice matters: so long from now, the next time it is that hour, or a date. */
export function until(told, at) {
  const [, n, unit] = /^(\d+)\s*(m|h)$/.exec(told) ?? [];
  const [, hour, minute] = /^(\d{1,2}):(\d\d)$/.exec(told) ?? [];
  let end = Date.parse(told);
  if (n) end = at + Number(n) * (unit === 'h' ? 3_600_000 : 60_000);
  else if (hour) {
    const day = new Date(at);
    end = day.setHours(Number(hour), Number(minute), 0, 0);
    if (end <= at) end = day.setDate(day.getDate() + 1);
  }
  if (!(end > at)) throw new Error('--until: 45m, 2h, 18:30, or a date still to come');
  return end;
}
/** The most letters a notice's words and its line may have: it is read at a glance. */
const WORDS = 60;
const LINE = 200;

/** What the options say, as the lines to add: throws, in plain words, on what cannot be told. */
export function said(args, at) {
  const o = {};
  for (const a of args) {
    if (PLANS.test(a)) throw new Error('a step is told no more: say it in the plan\'s own page (docs/RUST_PLANS.md, docs/WORKFLOW.md 8)');
    const [, k, , v] = /^--([a-z]+)(=([\s\S]*))?$/.exec(a) ?? [];
    if (KNOWN.includes(k) && v?.trim()) o[k] = v.trim();
    else throw new Error(`not understood: ${a}`);
  }
  if (!/^[a-z0-9-]+$/.test(o.who ?? '')) throw new Error('--who: the session\'s short name, small letters, figures and dashes');
  const base = { at, who: o.who };
  const id = `t${at.toString(36)}`;
  const number = (k) => {
    if (!Number.isFinite(Number(o[k]))) throw new Error(`--${k}: a figure`);
    return Number(o[k]);
  };
  const out = [];
  if (o.ask) out.push({ ...base, ask: o.ask, id });
  if (o.try) out.push({ ...base, try: o.try, id: o.ask ? `${id}b` : id });
  if (o.settled) out.push({ ...base, settled: o.settled });
  if (o.new) out.push({ ...base, new: o.new });
  if (o.figure) {
    if (!o.is || !o.unit) throw new Error('--figure: with --is and --unit');
    out.push({ ...base, figure: o.figure, is: number('is'), ...(o.was && { was: number('was') }), unit: o.unit, note: o.note ?? '' });
  }
  if (o.plan) {
    const resets = Date.parse(o.resets ?? '');
    if (!Number.isFinite(resets) || number('plan') < 0 || number('plan') > 100) throw new Error('--plan: percent used, with --resets=<when>');
    out.push({ ...base, plan: number('plan'), resets, of: o.of ?? '' });
  }
  if (o.alert) {
    if (o.alert.length > WORDS || (o.text ?? '').length > LINE) throw new Error(`--alert: ${WORDS} letters at most, --text: ${LINE}`);
    out.push({ ...base, alert: o.alert, text: o.text ?? '', open: o.open ? opened(o.open) : '', ...(o.until && { until: until(o.until, at) }), id: `n${id.slice(1)}` });
  } else if (o.text || o.open || o.until) throw new Error('--text, --open, --until: with --alert');
  if (!out.length) throw new Error('nothing to tell');
  return out;
}

const place = () => process.env.STARGATE_OVERVIEW ?? path.join(path.dirname(folder()), 'overview');

function main() {
  const dir = place();
  const file = path.join(dir, 'told.jsonl');
  const out = said(process.argv.slice(2), Date.now());
  mkdirSync(dir, { recursive: true });
  // (One write at the file's end, whole: two sessions telling at once each keep their lines.)
  appendFileSync(file, out.map((l) => `${JSON.stringify(l)}\n`).join(''));
  for (const l of out) console.log(l.id ? `told, ${l.id}` : 'told');
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  try {
    main();
  } catch (e) {
    console.error(`[tell] ${e.message}`);
    process.exitCode = 1;
  }
}
