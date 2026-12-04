// The owner's rule: everything that moves respects the frame rate limit (the settings, lib/frameClock.ts). CSS
// animations and transitions are held to the game clock on their own; code that animates must run on its beat
// (`onBeat`), never on requestAnimationFrame. No linter in the stack checks this, so this test reads the source:
// a requestAnimationFrame outside the clock must say, on the line above, why it is not an animation.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const SRC = fileURLToPath(new URL('../src/', import.meta.url));

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    // The local benches (git-ignored) are not the game.
    if (statSync(path).isDirectory()) return name === 'dev' ? [] : files(path);
    return /\.(ts|tsx)$/.test(name) ? [path] : [];
  });
}

describe('the frame rate limit', () => {
  it('moves every animation in code on the game clock: no requestAnimationFrame outside it, but marked one-offs', () => {
    const offenders: string[] = [];
    for (const file of files(SRC)) {
      if (file.endsWith(join('lib', 'frameClock.ts'))) continue;
      const lines = readFileSync(file, 'utf8').split('\n');
      lines.forEach((line, i) => {
        if (!/requestAnimationFrame\(/.test(line)) return;
        const marked = /Not an animation:/.test(line) || lines.slice(Math.max(0, i - 2), i).some((l) => /Not an animation:/.test(l));
        // A nested call in a marked one (the second of two frames) counts as marked.
        const nested = lines.slice(Math.max(0, i - 3), i).some((l) => /requestAnimationFrame\(/.test(l));
        if (!marked && !nested) offenders.push(`${file.slice(SRC.length)}:${i + 1}`);
      });
    }
    expect(offenders).toEqual([]);
  });

  it('holds the page\'s CSS animations to the clock from the app itself, unless the player lets the browser run them', () => {
    const app = readFileSync(join(SRC, 'App.tsx'), 'utf8');
    expect(app).toContain('settings.browserAnimations ? null : lockAnimations()');
    expect(app).toContain('setFrameLimit(');
  });
});
