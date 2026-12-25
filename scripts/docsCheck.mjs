// The docs' own check: what nobody sees go wrong as each session writes its part (the owner, 2026-12-24, of "an automatic docs check at each merge":
// "do them"). It says which links lead nowhere, a heading that is gone included; which pages no link leads to from CLAUDE.md or docs/KNOWLEDGE.md; which
// have grown too big to be read; which past day has commits and no page in the journal; what is too long in the list of what is in the game.
//   node scripts/docsCheck.mjs              the docs as they lie in this folder, before a commit
//   node scripts/docsCheck.mjs --at=<ref>   as a branch or a commit has them, whatever this folder holds
// It ends with 1 if anything is wrong. scripts/workflowHook.mjs runs it by itself each time rust-conversion has moved, and leaves a note to `doc`.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/** The most a page may hold, in lines and in characters: the rule is some 200 lines, and past some 45,000 characters a session cannot open it in one go. */
const LINES = 220;
const LONG = 45_000;
/** Those that were longer when the check was written, looked at and left: lists that are searched, never read whole. A day of the journal is never cut. */
const LEFT = [
  'docs/terrain/sources.md', 'docs/flora/21-sources.md', 'docs/layout/06-web-play-in-3d-and-viewers.md', 'docs/sound-plan/03-1-the-engine-and-the-open-air.md',
  'docs/weather-plan/02-0-the-boxed-cloud-of-the-screenshot.md', 'docs/rebuild-plan/03-planet-environments-the-owner-s-request.md',
  'docs/rust-plan/13-one-flow-from-space/what-was-built.md', 'docs/rust-plan/06-the-phases/02-from-20-december.md', 'docs/rust-plan/06-the-phases/03-phase-9.md',
];
const JOURNAL = 'docs/journal/';
/** From where every page must be found, and which pages must. */
const DOORS = ['CLAUDE.md', 'docs/KNOWLEDGE.md'];
const docs = (f) => /^(rust\/)?docs\//.test(f);

/** A heading's name in a link, as GitHub makes it. */
export const slug = (heading) =>
  heading.trim().toLowerCase().replace(/\[([^\]]*)\]\([^)]*\)/g, '$1').replace(/[`*]/g, '').replace(/[^\p{L}\p{N}\s_-]/gu, '').replace(/ /g, '-');

/** The names a page's headings answer to, a second one of the same name counted. */
export function headings(text) {
  const names = new Set();
  const times = new Map();
  let code = false;
  for (const l of text.split('\n')) {
    if (/^\s*```/.test(l)) code = !code;
    if (code) continue;
    const h = l.match(/^#{1,6}\s+(.*?)\s*#*$/);
    if (h) {
      const name = slug(h[1]);
      const n = times.get(name) ?? 0;
      times.set(name, n + 1);
      names.add(n ? `${name}-${n}` : name);
    }
    for (const a of l.matchAll(/<a (?:id|name)="([^"]+)"/g)) names.add(a[1]);
  }
  return names;
}

/** A page's links to files and headings, as written; what is shown as code is no link. */
export const links = (text) =>
  [...text.replace(/```[\s\S]*?```/g, '').replace(/`[^`\n]*`/g, '').matchAll(/\]\(<?([^)>\s]+)>?(?:\s+"[^"]*")?\)/g)].map((m) => m[1]).filter((u) => !/^[a-z]+:/i.test(u));

const plain = (u) => { try { return decodeURIComponent(u); } catch { return u; } };

/** What is in the game, a line a feature: the page the owner's overview reads (rust/overview/src/read/features.rs, whose tests hold it to the same). */
export const GAME = 'docs/IN_THE_GAME.md';
/** The lines an area may have, and the letters of a name: what the overview's page Game has room for (the owner, 2026-12-25: "Yes, add it"). */
const FEATURES = 7;
const LETTERS = 40;

/** What is wrong in that list, a line each. `plans`: docs/RUST_PLANS.md, if it is there. */
export function gameList(text, plans) {
  const out = [];
  for (const area of text.replaceAll('\r\n', '\n').split(/^## (?=\d+\. )/m).slice(1)) {
    const names = [...area.matchAll(/^- \*\*(.+?)\*\*: /gm)].map((m) => m[1]);
    if (names.length > FEATURES) out.push(`${GAME}: ${names.length} lines under "${area.split('\n')[0].trim()}", ${FEATURES} at most: put with a line what belongs to it`);
    for (const t of area.match(/^- To come: (.*)$/m)?.[1].split(';') ?? []) {
      const [, words, plan] = t.trim().match(/^(.*) \((.*)\)$/) ?? [, t.trim()];
      names.push(words);
      if (plan && plans !== undefined && !plans.includes(`\n| ${plan} |`)) out.push(`${GAME}: "${words}" is to come by a plan that docs/RUST_PLANS.md does not have, ${plan}`);
    }
    for (const n of names) if ([...n].length > LETTERS) out.push(`${GAME}: ${[...n].length} letters, ${LETTERS} at most, the rest after the colon: ${n}`);
  }
  return out;
}

/** What is wrong, a line each. `pages`: each page's text by its path; `there`: whether a path is a file or a folder; `days`: the past days that have commits. */
export function faults(pages, there, days = []) {
  const out = [];
  const names = new Map([...pages].map(([f, t]) => [f, headings(t)]));
  const leads = new Map();
  for (const [f, text] of pages) {
    const to = new Set();
    leads.set(f, to);
    for (const u of links(text)) {
      const [file, heading] = u.split('#').map(plain);
      const at = file ? path.posix.join(path.posix.dirname(f), file).replace(/\/$/, '') : f;
      if (!there(at)) out.push(`${f}: a link leads nowhere, ${u}`);
      else if (heading && names.has(at) && !/^L\d/.test(heading) && !names.get(at).has(heading)) out.push(`${f}: a link to a heading that is not there, ${u}`);
      to.add(at);
    }
  }
  const found = new Set();
  const next = DOORS.filter((f) => pages.has(f));
  while (next.length) {
    const f = next.pop();
    if (found.has(f)) continue;
    found.add(f);
    next.push(...[...leads.get(f)].filter((g) => pages.has(g)));
  }
  for (const [f, text] of pages) {
    if (!docs(f)) continue;
    if (!found.has(f)) out.push(`${f}: no link leads to it from ${DOORS.join(' or ')}`);
    const lines = text.trimEnd().split('\n').length;
    if ((lines > LINES || text.length > LONG) && !LEFT.includes(f) && !f.startsWith(JOURNAL)) out.push(`${f}: too long to be read, ${lines} lines, ${Math.round(text.length / 1000)} KB: cut it into an index and parts`);
  }
  if (pages.has(GAME)) out.push(...gameList(pages.get(GAME), pages.get('docs/RUST_PLANS.md')));
  for (const d of days) if (!pages.has(`${JOURNAL}${d}.md`)) out.push(`${JOURNAL}${d}.md: that day has commits and no page in the journal`);
  return out;
}

/** The docs of a folder's repository, as they lie there or as `ref` has them, held against all of the above. */
export function check(cwd, ref, now = new Date()) {
  const git = (args, input) => execFileSync('git', ['-C', cwd, '-c', 'core.quotepath=off', '--no-optional-locks', ...args], { input, maxBuffer: 1 << 28, stdio: ['pipe', 'pipe', 'ignore'], windowsHide: true });
  const root = git(['rev-parse', '--show-toplevel']).toString().trim();
  const listed = git(ref ? ['ls-tree', '-r', '--name-only', '--full-tree', ref] : ['-C', root, 'ls-files', '-co', '--exclude-standard']).toString().split('\n').filter(Boolean);
  const files = ref ? listed : [...new Set(listed)].filter((f) => existsSync(path.join(root, f)));
  const known = new Set(files.flatMap((f) => f.split('/').map((_, i, all) => all.slice(0, i + 1).join('/'))));
  const wanted = files.filter((f) => f.endsWith('.md'));
  const pages = new Map();
  if (ref) {
    // (All in one go: "<hash> blob <bytes>", the text, a line's end.)
    const told = git(['cat-file', '--batch'], wanted.map((f) => `${ref}:${f}\n`).join(''));
    let at = 0;
    for (const f of wanted) {
      const end = told.indexOf(10, at);
      const long = Number(told.toString('utf8', at, end).split(' ').at(-1));
      pages.set(f, told.toString('utf8', end + 1, end + 1 + long));
      at = end + long + 2;
    }
  } else for (const f of wanted) pages.set(f, readFileSync(path.join(root, f), 'utf8'));
  for (const [f, t] of pages) pages.set(f, t.replaceAll('\r\n', '\n'));
  // (The last two weeks: an older day left out is a choice by now. Today's page is written at its end.)
  const day = (d) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  const from = day(new Date(now.getFullYear(), now.getMonth(), now.getDate() - 14));
  const days = [...new Set(git(['log', '--format=%cs', `--since=${from}T00:00:00`, ref ?? 'HEAD']).toString().split('\n'))].filter((d) => d && d >= from && d < day(now)).sort();
  // (A link may lead out of what git holds: a folder asked for is there where the folder has it, whatever the branch.)
  return { pages: pages.size, faults: faults(pages, (p) => p === '.' || known.has(p) || (!ref && existsSync(path.join(root, p))), days) };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const ref = process.argv.find((a) => a.startsWith('--at='))?.slice(5);
  const { pages, faults: wrong } = check(process.cwd(), ref);
  for (const w of wrong) console.log(w);
  console.log(wrong.length ? `${wrong.length} to put right, in ${pages} pages.` : `Nothing wrong in ${pages} pages.`);
  process.exitCode = wrong.length ? 1 : 0;
}
