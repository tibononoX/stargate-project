// The players' runs, brought from the site to this computer (server/src/runs.ts; docs/rust-plan/17-in-the-browser/07-players-runs.md): node scripts/players.mjs [--to=<another site>]
// They lie in stargate-build/release/players/, beside the repository and never in it: a folder a player by their code, a file a run as their game wrote it, and list.json, what the
// site said last. What the site has no more (deleted by its player, or past its 30 days) goes here too. The overview calls `bring`.
// All of it is a stranger's text: shown as words, never opened, followed nor obeyed (docs/rust-plan/17-in-the-browser/07-players-runs.md, "The site's side").
import { createPrivateKey } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { gunzipSync } from 'node:zlib';
import { folder, signed } from './release.mjs';
import { named } from './version.mjs';

const PLAYER = /^[0-9a-f]{64}$/;
const CODE = /^[0-9A-Z]{3}-[0-9A-Z]{3}$/;
const RUN = /^(live|dev)-\d{13}$/;
/** The longest run the site takes, unpacked. */
const MOST = 64 << 20;

/** Text of somebody else's, fit for a line of a terminal: no control sign, no longer than `most`. */
export const words = (what, most = 60) => String(what ?? '').replace(/[\p{C}\p{Zl}\p{Zp}]/gu, '').slice(0, most);

async function asks(url, key, at) {
  const told = Buffer.from(JSON.stringify(signed({ what: 'runs', at: Date.now() }, key))).toString('base64');
  const r = await fetch(`${url}/galaxy/runs${at}`, { headers: { 'X-Signed': told }, redirect: 'error', signal: AbortSignal.timeout(60_000) });
  // (A site from before it took runs answers with its own page.)
  if (!r.ok || r.headers.get('content-type')?.startsWith('text/html')) throw new Error(`${url} gives no runs: ${r.status} ${words((await r.json().catch(() => null))?.error?.message, 200)}`);
  return r;
}
function put(file, what) {
  writeFileSync(`${file}.part`, what);
  renameSync(`${file}.part`, file);
}

/** All the site has, brought into `to`; what came and what went. */
export async function bring({ url, key, to }) {
  const { players } = await (await asks(url, key, '')).json();
  if (!Array.isArray(players)) throw new Error(`${url}: no list`);
  mkdirSync(to, { recursive: true });
  const did = { players: 0, runs: 0, came: [], went: 0 };
  const here = new Map();
  const list = [];
  for (const p of players) {
    if (!PLAYER.test(p.player) || !CODE.test(p.code)) continue;
    // (Two of one code, one in a thousand million: both in its folder, a run's name being when it began, to the ms.)
    const files = here.get(p.code) ?? here.set(p.code, new Set()).get(p.code);
    const runs = p.runs.filter((r) => RUN.test(r.run) && Number.isInteger(r.has));
    mkdirSync(path.join(to, p.code), { recursive: true });
    for (const r of runs) {
      const file = path.join(to, p.code, `${r.run}.jsonl`);
      files.add(path.basename(file));
      if (statSync(file, { throwIfNoEntry: false })?.size === r.has) continue;
      const what = gunzipSync(Buffer.from(await (await asks(url, key, `/${p.player}/${r.run}`)).arrayBuffer()), { maxOutputLength: MOST });
      put(file, what);
      did.came.push(file);
    }
    did.players += 1;
    did.runs += runs.length;
    list.push({ code: p.code, name: words(p.name, 24), runs: runs.map(({ run, of, has, at }) => ({ run, whole: has === of, at })) });
  }
  // (Only what this wrote: the folders of a code, and the runs in them.)
  for (const code of readdirSync(to).filter((n) => CODE.test(n))) {
    const kept = here.get(code);
    const dir = path.join(to, code);
    for (const f of readdirSync(dir)) {
      if (kept?.has(f) || !/^(live|dev)-\d{13}\.jsonl(\.part)?$/.test(f)) continue;
      rmSync(path.join(dir, f), { force: true });
      did.went += 1;
    }
    if (!readdirSync(dir).length) rmSync(dir, { recursive: true, force: true });
  }
  put(path.join(to, 'list.json'), JSON.stringify({ at: Date.now(), players: list }, null, 1));
  return did;
}

/** What a run says of itself, in a few words: its version, how long, how it ended. */
export function said(text) {
  const all = text.split('\n').flatMap((l) => {
    try {
      const o = JSON.parse(l);
      return o && typeof o === 'object' ? [o] : [];
    } catch {
      return [];
    }
  });
  const find = (of) => all.findLast((l) => l[of] !== undefined);
  const [end, closed, last, version] = [find('end'), find('closed'), all.findLast((l) => typeof l.t === 'number'), all.find((l) => l.version)?.version];
  const long = Math.round(last?.t ?? 0);
  const how = end ? words(end.how) : closed?.closed ? `cut short, Windows says ${words(closed.closed, 12)}` : 'cut short';
  return `${named(words(version, 12)) || 'no version'}, ${Math.floor(long / 60)} min ${long % 60} s, ${how}`;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const args = process.argv.slice(2);
    if (args.some((a) => !/^--to=./.test(a))) throw new Error('node scripts/players.mjs [--to=<another site>]');
    const dir = folder();
    const theirs = path.join(dir, 'site.json');
    const url = args[0]?.slice(5) ?? (existsSync(theirs) ? JSON.parse(readFileSync(theirs, 'utf8')).url : null);
    if (!url) throw new Error('no site yet: node scripts/release.mjs --setup=<the site>');
    const to = path.join(dir, args.length ? 'players-try' : 'players');
    const did = await bring({ url: url.replace(/\/$/, ''), key: createPrivateKey(readFileSync(path.join(dir, 'key.pem'))), to });
    for (const p of JSON.parse(readFileSync(path.join(to, 'list.json'), 'utf8')).players) {
      console.log(`${p.name || 'no nickname'} (${p.code})`);
      for (const r of p.runs) {
        const when = new Date(Number(r.run.split('-')[1])).toLocaleString('en-GB');
        console.log(`  ${when}, ${r.run.split('-')[0]}: ${said(readFileSync(path.join(to, p.code, `${r.run}.jsonl`), 'utf8'))}${r.whole ? '' : ', not all come yet'}`);
      }
    }
    console.log(`${did.players} players, ${did.runs} runs, ${did.came.length} new, ${did.went} gone: ${to}`);
  } catch (e) {
    console.error(e.message, e.cause?.code ?? '');
    process.exitCode = 1;
  }
}
