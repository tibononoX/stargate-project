// The owner's reference pictures for the camera match, served in development from a folder of theirs (web/references.ts): only pictures,
// only inside that folder, in the order its match.json gives.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import { listOf, pictureIn } from '../references.ts';

const dir = mkdtempSync(join(tmpdir(), 'references-'));
afterAll(() => rmSync(dir, { recursive: true, force: true }));

describe('the reference pictures', () => {
  it('are pictures inside their folder, nothing else', () => {
    expect(pictureIn(dir, '54.webp')).toBe(resolve(dir, '54.webp'));
    expect(pictureIn(dir, 'clips/frame 1.PNG')).toBe(resolve(dir, 'clips/frame 1.PNG'));
    for (const name of ['../54.webp', 'clips/../../54.webp', 'notes.md', 'match.json', resolve(dir, '..', 'x.png'), 'a.png\0.md', '']) expect(pictureIn(dir, name), name).toBeNull();
  });

  it("are listed as its match.json says, those there; else all its pictures, by number", () => {
    mkdirSync(join(dir, 'clips'));
    for (const name of ['10.png', '9.webp', 'notes.md', 'clips/a.png']) writeFileSync(join(dir, name), 'x');
    expect(listOf(dir)).toEqual(['9.webp', '10.png']);
    writeFileSync(join(dir, 'match.json'), JSON.stringify(['clips/a.png', '10.png', 'gone.png', 'notes.md', '../9.webp', 3]));
    expect(listOf(dir)).toEqual(['clips/a.png', '10.png']);
  });
});
