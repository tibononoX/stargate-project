// Play in 3D as it opens and as its address book is used (the owner's requests, 2026-12-13): through his eyes unless asked otherwise; an address picked, the book
// closes. Read from the code: both are a line of its page, whose own test would need the whole of WebGL.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const read = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), 'utf8');

describe('Play in 3D', () => {
  const trial = read('tuner/camera/CameraTrial.tsx');

  it('opens through his eyes, unless a trip handed another view or the address asks one', () => {
    expect(trial).toMatch(/new CameraHand\(canvas\.current!, cameKept\?\.view \?\? \(VIEWS\.find\(\(v\) => v === asked\.get\('view'\)\) as View \| undefined\) \?\? 'eyes'\)/);
  });

  it('lets its free camera down to the ground, kept over it when told so, no lower than its view cuts the ground', () => {
    expect(trial).toMatch(/const FLY_LEAST = 0\.1;/);
    expect(trial).toMatch(/const least = Math.max\(groundUnder\(x, z\), groundAt\(x, z\)\) \+ FLY_LEAST/);
  });

  it('closes its address book once an address is picked in it', () => {
    expect(trial).toMatch(/<AddressBook [^>]*onPick=\{\(\) => setBook\('shut'\)\}/);
    // (The book tells it after the address is lit; the 2D game's, given nothing, as before.)
    expect(read('features/AddressBook.tsx')).toMatch(/setDestination\(entry\);\s+onPick\?\.\(\);/);
  });
});
