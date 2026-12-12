// The land up close's salts (src/tuner/camera/salts.ts; docs/LAND_UP_CLOSE_PLAN.md D5): 2090 to 2099 written only there, each rule's own.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { SALTS } from '../src/tuner/camera/salts.ts';

const files = (dir: string): string[] => readdirSync(dir).flatMap((f) => (statSync(join(dir, f)).isDirectory() ? files(join(dir, f)) : /\.tsx?$/.test(f) ? [join(dir, f)] : []));
const roots = [new URL('../src/', import.meta.url), new URL('../../packages/shared/src/', import.meta.url)].map((u) => decodeURIComponent(u.pathname.replace(/^\/(\w:)/, '$1')));

describe("the land up close's salts", () => {
  it('are each its own, within their range', () => {
    const all = Object.values(SALTS);
    expect(new Set(all).size).toBe(all.length);
    for (const s of all) expect(s >= 2090 && s <= 2099, String(s)).toBe(true);
  });

  it('are written nowhere but salts.ts', () => {
    const found = roots.flatMap(files).filter((f) => !f.endsWith('salts.ts') && /(?<![\d.])209\d(?![\d.])/.test(readFileSync(f, 'utf8')));
    expect(found).toEqual([]);
  });
});
