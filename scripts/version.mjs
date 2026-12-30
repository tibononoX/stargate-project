// The game's versions, worked out and never typed (docs/RELEASES.md, "Versions"; the owner, 2026-12-30: "Versioning needs to be automatic"). Git alone holds them: a tag
// a release, `game-v0.3.0`, on its commit, dated the day it went out; the branch `live` at the one the friends have. Nothing of the network is asked.
//   node scripts/version.mjs     what is live, those before, what a build of here is called
import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

export const DEV = 'rust-conversion';
export const LIVE = 'live';
const TAG = 'game-v';
const git = (at, ...args) => execFileSync('git', args, { cwd: at, encoding: 'utf8', windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] }).trim();
/** What git says, or nothing where it knows no such thing. */
const maybe = (at, ...args) => {
  try {
    return git(at, ...args);
  } catch {
    return null;
  }
};
const parts = (v) => v.split('.').map(Number);
const newer = (a, b) => parts(b)[0] - parts(a)[0] || parts(b)[1] - parts(a)[1] || parts(b)[2] - parts(a)[2];
/** Whether that commit has the other in its history, or is it. */
export const holds = (at, commit, other) => maybe(at, 'merge-base', '--is-ancestor', other, commit) !== null;

/** Every version that went out, the newest first: { version, commit, at: ms since 1970 }. */
export function all(at = import.meta.dirname) {
  const lines = git(at, 'for-each-ref', '--format=%(refname:lstrip=2) %(*objectname) %(creatordate:unix)', `refs/tags/${TAG}*`).split('\n');
  const of = (line) => /^game-v(\d+\.\d+\.\d+) ([0-9a-f]{40}) (\d+)$/.exec(line);
  return lines.map(of).filter(Boolean).map(([, version, commit, s]) => ({ version, commit, at: Number(s) * 1000 })).sort((a, b) => newer(a.version, b.version));
}
/** The one the friends have; null before the first. (A fix not released yet may be on `live`, above it.) */
export function current(at = import.meta.dirname) {
  const live = maybe(at, 'rev-parse', '--verify', '--quiet', `refs/heads/${LIVE}`);
  return (live && all(at).find((v) => holds(at, live, v.commit))) || null;
}
/**
 * The number after those: with new things, the middle one goes up; `fix`, of the version it mends, the last one; `finished`, the game is (the owner alone says so).
 * Never one that is out already.
 */
export function next(versions, { fix = null, finished = false } = {}) {
  const [last] = [...versions].sort(newer);
  if (finished) {
    if (last && parts(last)[0] > 0) throw new Error(`the game is finished already: ${last}`);
    return '1.0.0';
  }
  if (fix) {
    const [big, middle] = parts(fix);
    const [of] = versions.filter((v) => parts(v)[0] === big && parts(v)[1] === middle).sort(newer);
    return `${big}.${middle}.${parts(of ?? fix)[2] + 1}`;
  }
  return last ? `${parts(last)[0]}.${parts(last)[1] + 1}.0` : '0.1.0';
}
/** What a build of ours is called: the version that comes, `-dev`, its commit. */
export const ours = (commit = 'HEAD', at = import.meta.dirname) => ({ name: `${next(all(at).map((v) => v.version))}-dev`, commit: git(at, 'rev-parse', `${commit}^{commit}`) });

/** What would be released, and its number: dev as it is, or the fix made on `live`; `dev`, for whoever picked Dev in the launcher: it takes no number, and nothing is asked of it. Refused where it would take from the friends what they have. */
export function planned({ of = null, dev = false, fix = false, finished = false } = {}, at = import.meta.dirname) {
  if (dev) {
    if (fix || finished) throw new Error('a build of dev is neither a fix nor the finished game');
    const { name, commit } = ours(of ?? DEV, at);
    return { version: name, commit };
  }
  const [out, now] = [all(at), current(at)];
  if (fix && !now) throw new Error('nothing is live yet: there is nothing to mend');
  const commit = git(at, 'rev-parse', `${of ?? (fix ? LIVE : DEV)}^{commit}`);
  if (fix) {
    if (commit === now.commit) throw new Error(`${LIVE} has no fix: it is ${now.version} as it went out`);
    if (!holds(at, commit, now.commit)) throw new Error(`a fix is made on ${LIVE}, on top of ${now.version}: ${commit.slice(0, 9)} is not`);
  }
  // (Made on `live` and never brought back into dev: the friends would lose it.)
  const live = now && git(at, 'rev-parse', LIVE);
  if (!fix && now && !holds(at, commit, live) && !holds(at, commit, now.commit)) throw new Error(`${commit.slice(0, 9)} has not all of ${now.version}, which is live: merge ${LIVE} into ${DEV} first`);
  if (!fix && live && live !== now.commit && !holds(at, commit, live)) throw new Error(`${LIVE} has a fix that ${commit.slice(0, 9)} has not: merge it into ${DEV} first, or release it (fix)`);
  const same = out.find((v) => v.commit === commit);
  if (same) throw new Error(`${commit.slice(0, 9)} is out already: ${same.version}`);
  return { version: next(out.map((v) => v.version), { fix: fix ? now.version : null, finished }), commit };
}
/** Said once the site has it whole and gives it: its tag, and `live` there. */
export function wentOut({ version, commit }, at = import.meta.dirname) {
  const has = all(at).find((v) => v.version === version);
  if (has && has.commit !== commit) throw new Error(`${version} is another build's already: ${has.commit.slice(0, 9)}`);
  if (!has) git(at, 'tag', '-a', `${TAG}${version}`, commit, '-m', `Stargate Galaxy ${version}`);
  turnedTo(commit, at);
}
/** `live` where the friends are: moved on, or back. */
export const turnedTo = (commit, at = import.meta.dirname) => void git(at, 'update-ref', `refs/heads/${LIVE}`, commit);

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const say = (v) => `${v.version}, of ${v.commit.slice(0, 9)}, out on ${new Date(v.at).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' })}`;
  const [now, mine] = [current(), ours()];
  console.log(`live     ${now ? say(now) : 'none yet'}`);
  for (const v of all().filter((v) => v.version !== now?.version)) console.log(`before   ${say(v)}`);
  console.log(`here     ${mine.name}, ${mine.commit.slice(0, 9)}`);
}
