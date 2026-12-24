// What the owner's overview (rust/overview, docs/WORKFLOW.md "The owner's overview") cannot read anywhere is told it by this, in one short line a
// thing: a question to the owner, a thing to try, what is new for a player, a figure measured. What the sessions do, their turns, their task lists, the
// commits, the bugs and the plans (docs/RUST_PLANS.md) it reads by itself: never tell those.
//
//   node scripts/tell.mjs --who=<short name> --ask="<the question>" | --try="<what to try, and where>"        prints its id
//   node scripts/tell.mjs --who=<short name> --settled=<id>
//   node scripts/tell.mjs --who=<short name> --new="<what a player now sees>"
//   node scripts/tell.mjs --who=<short name> --figure="<what>" --is=7.8 --unit=ms [--was=11.9] [--note="<how it was measured>"]
//   node scripts/tell.mjs --who=<short name> --plan=<percent used> --resets=<when, as get_usage says it> [--of=<one model's own limit>]   (asked for by workflowHook.mjs)
//
// It adds lines to stargate-build/overview/told.jsonl, beside the repository, never in it.
import { appendFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { folder } from './turn.mjs';

const KNOWN = ['who', 'note', 'ask', 'try', 'settled', 'new', 'figure', 'is', 'was', 'unit', 'plan', 'resets', 'of'];
/** What told a plan's steps until 2026-12-23: "Finishing the game" is the sum of the plans' own pages since. */
const PLANS = /^(steps|--(step|phase|add|result|hours|now|done|todo)(=[\s\S]*)?)$/;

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
