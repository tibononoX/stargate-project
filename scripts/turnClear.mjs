// A build clears its own old scraps as it starts (the owner, 2026-12-25: "F: will need a cleanup soon", 51 GB free at 02:00, 26 at 05:27). The compiler keeps, for
// each set of features and flags a crate was ever built with, a folder of what it can use again, and nothing takes the old ones away: one session had 795 of them
// for 194 crates, half of their 17 GB not touched for 8 hours. One lost is one slower compile of that crate.
import { existsSync, lstatSync, readdirSync, rmSync } from 'node:fs';
import path from 'node:path';

export const OLD_MS = 8 * 3600_000;

/** Where a job's Rust code is built: what its command, or the scripts it runs, set last; else what the session has set, else the checkout's own. */
export function targets(text, root, env = process.env) {
  // (One with a variable in it is not known.)
  const told = [...text.matchAll(/(?:CARGO_TARGET_DIR=|--target-dir[= ])\s*(?:"([^"\n]+)"|'([^'\n]+)'|([^\s"';&|)]+))/g)].map((m) => m[1] ?? m[2] ?? m[3]);
  const all = told.length ? told.filter((t) => !/[$%`]/.test(t)) : [env.CARGO_TARGET_DIR ?? path.join(root, 'rust', 'target')];
  const whole = all.map((t) => t.replace(/^\/([A-Za-z])\//, '$1:/')).filter((t) => path.isAbsolute(t));
  return [...new Set(whole.map((t) => path.resolve(t).replaceAll('\\', '/').toLowerCase()))];
}

/** Whether anything of a crate's folder was written since: what is inside, its own date says little. */
function young(at, since) {
  const newer = (f) => lstatSync(f).mtimeMs >= since;
  if (newer(at)) return true;
  return readdirSync(at, { withFileTypes: true }).some((d) => {
    const one = path.join(at, d.name);
    return newer(one) || (d.isDirectory() && readdirSync(one).some((f) => newer(path.join(one, f))));
  });
}

/** Takes the old ones away from a folder of cargo's own; how many. Nothing else in it is touched, nor any folder cargo did not mark as its own. */
export function clear(target, now) {
  let gone = 0;
  if (!existsSync(path.join(target, 'CACHEDIR.TAG'))) return gone;
  for (const profile of readdirSync(target, { withFileTypes: true }).filter((d) => d.isDirectory())) {
    const kept = path.join(target, profile.name, 'incremental');
    if (!existsSync(kept) || !lstatSync(kept).isDirectory()) continue;
    for (const d of readdirSync(kept, { withFileTypes: true })) {
      const at = path.join(kept, d.name);
      // (`<crate>-<hash>`, as the compiler names them; no link, which would lead elsewhere.)
      if (!d.isDirectory() || !/^\w+-[0-9a-z]{10,}$/.test(d.name)) continue;
      try {
        if (young(at, now - OLD_MS)) continue;
        rmSync(at, { recursive: true, force: true });
        gone += 1;
      } catch { /* in use: another time */ }
    }
  }
  return gone;
}

/** As a job starts, `all` the tickets there are: its own folders, those another job that runs has too left alone; none for a timing or the owner's game. */
export function clears(me, all, now) {
  if (me.timing || me.play) return 0;
  const others = new Set(all.filter((o) => o.started && o.id !== me.id).flatMap((o) => o.targets ?? []));
  return (me.targets ?? []).filter((t) => !others.has(t)).reduce((n, t) => n + clear(t, now), 0);
}
