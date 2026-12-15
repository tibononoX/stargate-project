// The page's word said as he comes out of the gate or the ship (CameraTrial.tsx): known before it is asked to be said, the arrival's word coming at once
// when he is already out (voyage.ts onOut) as the page is made again under him (the play log of 2026-12-15: "Cannot access 'say' before
// initialization", all of the page gone on planet 2).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');

describe("the page's word on arriving", () => {
  it('is known before the arrival can ask for it', () => {
    const said = page.indexOf('    const say = (text: string, until = Infinity) => {');
    const out = page.indexOf('    ARRIVAL?.onOut(() => {');
    expect(said).toBeGreaterThan(0);
    expect(out).toBeGreaterThan(said);
  });

  it('is asked for at once by an arrival already out', () => {
    const voyage = readFileSync(new URL('../src/tuner/camera/voyage.ts', import.meta.url), 'utf8');
    expect(voyage).toContain('onOut: (f) => void (ahead.out ? f() : ahead.outs.push(f)),');
  });
});
