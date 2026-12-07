// A sound started sooner, to be heard with the picture.
import { describe, expect, it } from 'vitest';
import { SEEN, startsSooner } from '../src/lib/soundDelay.ts';

describe('a sound heard with the picture', () => {
  it('starts as much sooner as it would be heard after the picture is seen', () => {
    expect(startsSooner({ baseLatency: 0.01, outputLatency: 0.2 })).toBeCloseTo(0.2 - SEEN);
    // (Speakers as quick as the screen: nothing to make up for; a browser that says nothing: neither.)
    expect([{ outputLatency: 0.02 }, { baseLatency: 0.01, outputLatency: 0 }, {}].map(startsSooner)).toEqual([0, 0, 0]);
    expect(startsSooner({ outputLatency: 9 })).toBe(0.5);
  });
});
