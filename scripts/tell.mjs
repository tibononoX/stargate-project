// What the owner's overview (rust/overview, docs/WORKFLOW.md "The owner's overview") cannot read anywhere is told it by this, in one short line a
// thing: a step of the plan passed, a question to the owner, a thing to try, what is new for a player, a figure measured. What the sessions do, their
// turns, their task lists, the commits and the bugs it reads by itself: never tell those.
//
//   node scripts/tell.mjs steps                                             the plan's steps, with their names here (p1-05)
//   node scripts/tell.mjs --who=<short name> --step=p1-05 --now|--done|--todo [--note="<what of it>"]
//   node scripts/tell.mjs --who=<short name> --phase=2 --add="<a step>" | --result="<what came of it>" | --hours=4-8
//   node scripts/tell.mjs --who=<short name> --ask="<the question>" | --try="<what to try, and where>"        prints its id
//   node scripts/tell.mjs --who=<short name> --settled=<id>
//   node scripts/tell.mjs --who=<short name> --new="<what a player now sees>"
//   node scripts/tell.mjs --who=<short name> --figure="<what>" --is=7.8 --unit=ms [--was=11.9] [--note="<how it was measured>"]
//
// It adds lines to stargate-build/overview/told.jsonl, beside the repository, never in it.
import { appendFileSync, mkdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { folder } from './turn.mjs';

const KNOWN = ['who', 'step', 'note', 'phase', 'add', 'result', 'hours', 'ask', 'try', 'settled', 'new', 'figure', 'is', 'was', 'unit'];
const STATES = ['now', 'done', 'todo'];

/** What the options say, as the lines to add: throws, in plain words, on what cannot be told. */
export function said(args, at, steps = []) {
  const o = {};
  for (const a of args) {
    const [, k, , v] = /^--([a-z]+)(=([\s\S]*))?$/.exec(a) ?? [];
    if (STATES.includes(k) && v === undefined) o.state = k;
    else if (KNOWN.includes(k) && v?.trim()) o[k] = v.trim();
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
  if (o.step) {
    if (!o.state) throw new Error('--step: with --now, --done or --todo');
    if (!steps.some((s) => s.id === o.step)) throw new Error(`no step ${o.step}: "steps" lists them`);
    out.push({ ...base, step: o.step, state: o.state, note: o.note ?? '' });
  }
  if (o.phase) {
    const phase = number('phase');
    if (o.add) out.push({ ...base, phase, add: o.add, id: `p${phase}-${id}` });
    if (o.result) out.push({ ...base, phase, result: o.result });
    if (o.hours) {
      const [, lo, hi] = /^(\d+)-(\d+)$/.exec(o.hours) ?? [];
      if (!hi || Number(lo) > Number(hi)) throw new Error('--hours: from and to, as 4-8');
      out.push({ ...base, phase, lo: Number(lo), hi: Number(hi) });
    }
  }
  if (o.ask) out.push({ ...base, ask: o.ask, id });
  if (o.try) out.push({ ...base, try: o.try, id: o.ask ? `${id}b` : id });
  if (o.settled) out.push({ ...base, settled: o.settled });
  if (o.new) out.push({ ...base, new: o.new });
  if (o.figure) {
    if (!o.is || !o.unit) throw new Error('--figure: with --is and --unit');
    out.push({ ...base, figure: o.figure, is: number('is'), ...(o.was && { was: number('was') }), unit: o.unit, note: o.note ?? '' });
  }
  if (!out.length) throw new Error('nothing to tell');
  return out;
}

/** The steps of the plan followed now, as they stand once all that was told is counted. */
export function steps(plan, told) {
  const all = (plan.dials?.[0]?.phases ?? []).flatMap((p) => p.steps.map((s) => ({ id: s.id, phase: p.n, name: s.name, state: s.state })));
  for (const t of told) {
    if (t.add) all.push({ id: t.id, phase: t.phase, name: t.add, state: 'todo' });
    const s = t.step && all.find((s) => s.id === t.step);
    if (s) s.state = t.state;
  }
  return all.sort((a, b) => a.phase - b.phase);
}

const place = () => process.env.STARGATE_OVERVIEW ?? path.join(path.dirname(folder()), 'overview');
function read(file, none) {
  try {
    return readFileSync(file, 'utf8');
  } catch {
    return none;
  }
}

function main() {
  const dir = place();
  const file = path.join(dir, 'told.jsonl');
  const lines = read(file, '').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const known = steps(JSON.parse(read(path.join(dir, 'plan.json'), '{}')), lines);
  const args = process.argv.slice(2);
  if (args[0] === 'steps') {
    for (const s of known) console.log(`${s.id.padEnd(8)} ${s.state.padEnd(5)} ${s.name}`);
    return;
  }
  const out = said(args, Date.now(), known);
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
