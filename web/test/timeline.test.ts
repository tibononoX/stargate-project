// The event horizon's tool's timeline: the gate's sound as a spectrum, the moments of the opening and the closing moved by hand.
import { describe, expect, it } from 'vitest';
import { discAt, joinedAt, reachAt, widthAt, WHEN, WHEN_DEFAULTS, SHUTS, SHUTS_DEFAULTS, moveMoments } from '../src/lib/vortex.ts';
import { drawnOut } from '../src/tuner/gateSound.ts';
import { APART, DEFAULT_MOMENTS, KEYS, RATE, ROWS, SPAN, STEP, keysOf, moveKey, readKeys, rowOf, shadeOf, spectrumOf, withKeys } from '../src/tuner/timeline.ts';

const at = (keys: readonly { key: string; ms: number }[], key: string) => keys.find((k) => k.key === key)!.ms;

describe("the sound's spectrum", () => {
  it('shows a tone at its pitch, when it sounds', () => {
    for (const hz of [150, 1000, 6000]) {
      // Silence, then the tone from 0.5 s on.
      const samples = Float32Array.from({ length: RATE }, (_, i) => (i < RATE / 2 ? 0 : 0.5 * Math.sin((2 * Math.PI * hz * i) / RATE)));
      const { columns, levels, loud } = spectrumOf(samples);
      expect(columns).toBe(1000 / STEP);
      const column = (ms: number) => [...levels.slice((ms / STEP) * ROWS, (ms / STEP + 1) * ROWS)];
      expect(Math.max(...column(400))).toBe(0);
      const heard = column(750);
      expect(Math.abs(heard.indexOf(Math.max(...heard)) - rowOf(hz)), `${hz}`).toBeLessThan(3);
      expect(Math.max(...heard)).toBeGreaterThan(0.95);
      expect([loud[400 / STEP], Math.round(loud[750 / STEP]!)]).toEqual([0, 1]);
    }
  });

  it('goes from dark to near white', () => {
    const light = [0, 0.2, 0.4, 0.6, 0.8, 1].map((k) => shadeOf(k).reduce((a, b) => a + b));
    expect([...light].sort((a, b) => a - b)).toEqual(light);
    expect(shadeOf(2)).toEqual(shadeOf(1));
  });
});

describe('the sound played along', () => {
  it('is drawn out when replayed slower: longer, its pitch and its moments kept', () => {
    const rate = 8000;
    // A tone, then a knock at 0.6 s.
    const tone = Float32Array.from({ length: rate }, (_, i) => 0.4 * Math.sin((2 * Math.PI * 200 * i) / rate));
    const knock = Float32Array.from({ length: rate }, (_, i) => (i >= 0.6 * rate && i < 0.61 * rate ? 1 : 0));
    for (const pace of [0.8, 0.5, 0.1]) {
      const [a, b] = drawnOut([tone, knock], pace, rate) as [Float32Array, Float32Array];
      expect([a.length, b.length]).toEqual([Math.ceil(rate / pace), Math.ceil(rate / pace)]);
      const inside = a.slice(0.1 * a.length, 0.9 * a.length);
      const rises = inside.filter((v, i) => i > 0 && inside[i - 1]! < 0 && v >= 0).length;
      expect(Math.abs(rises / (inside.length / rate) - 200), `${pace}`).toBeLessThan(6);
      // (As loud: its grains add up.)
      expect(Math.max(...inside.slice(0, 4000))).toBeGreaterThan(0.36);
      expect(Math.max(...inside.slice(0, 4000))).toBeLessThan(0.44);
      const at = b.reduce((sum, v, i) => sum + v * i, 0) / b.reduce((sum, v) => sum + v, 0) / rate;
      expect(Math.abs(at - 0.605 / pace), `${pace}`).toBeLessThan(0.02 / pace);
    }
  });
});

describe('the keys', () => {
  const opening = keysOf('opening', DEFAULT_MOMENTS);

  it('are every moment of the two, from the start of their sound', () => {
    expect(KEYS.opening.map((k) => k.key)).toEqual(Object.keys(WHEN_DEFAULTS).filter((k) => k !== 'sound'));
    expect(KEYS.closing.map((k) => k.key)).toEqual(Object.keys(SHUTS_DEFAULTS));
    expect(at(opening, 'flecks')).toBe(WHEN_DEFAULTS.flecks - WHEN_DEFAULTS.sound);
    for (const kind of ['opening', 'closing'] as const) {
      const keys = keysOf(kind, DEFAULT_MOMENTS);
      expect(withKeys(kind, DEFAULT_MOMENTS, keys)).toEqual(DEFAULT_MOMENTS);
      expect(keys.every((k) => k.ms >= SPAN[kind][0] && k.ms <= SPAN[kind][1])).toBe(true);
    }
  });

  it('move one by one, never past one another, or with all that follows', () => {
    const alone = moveKey('opening', opening, 'burst', at(opening, 'burst') + 103);
    expect(at(alone, 'burst')).toBe(at(opening, 'burst') + 100);
    expect(at(alone, 'full')).toBe(at(opening, 'full'));
    expect(at(moveKey('opening', opening, 'burst', 9000), 'burst')).toBe(at(opening, 'full') - APART);
    expect(at(moveKey('opening', opening, 'burst', -9000), 'burst')).toBe(at(opening, 'white') + APART);
    const all = moveKey('opening', opening, 'burst', at(opening, 'burst') + 100, true);
    expect(all.map((k, i) => k.ms - opening[i]!.ms)).toEqual([0, 0, 0, 100, 100, 100, 100, 100, 100]);
    // (Their last one holds them.)
    expect(at(moveKey('opening', opening, 'burst', 9000, true), 'calm')).toBe(SPAN.opening[1]);
  });

  it('start the flecks before the sound at the latest, and only them', () => {
    const early = moveKey('opening', opening, 'flecks', -700, true);
    expect(early.slice(1)).toEqual(opening.slice(1));
    const { opens } = withKeys('opening', DEFAULT_MOMENTS, early);
    expect([opens.flecks, opens.sound, opens.burst - opens.sound]).toEqual([WHEN_DEFAULTS.flecks, WHEN_DEFAULTS.flecks + 700, WHEN_DEFAULTS.burst - WHEN_DEFAULTS.sound]);
    expect(at(moveKey('opening', opening, 'flecks', 500), 'flecks')).toBe(0);
    expect(at(moveKey('opening', opening, 'flare', -500), 'flare')).toBe(Math.max(0, at(opening, 'flecks') + APART));
  });

  it('are read back as saved, and never out of order', () => {
    const saved = Object.fromEntries(opening.map((k) => [k.key, k.ms]));
    expect(readKeys('opening', saved)).toEqual(opening);
    for (const wrong of [null, 'x', {}, { ...saved, burst: 0 }, { ...saved, calm: '5' }, { ...saved, flecks: 100 }, { ...saved, calm: 1e6 }]) expect(readKeys('opening', wrong)).toBeNull();
  });

  it('move the opening itself, which stays whole however close they are', () => {
    try {
      // Everything squeezed against the flare.
      const squeezed = KEYS.opening.slice(2).reduce((keys, { key }) => moveKey('opening', keys, key, 0), opening);
      const { opens, shuts } = withKeys('opening', DEFAULT_MOMENTS, squeezed);
      moveMoments(opens, shuts);
      expect(WHEN.calm - WHEN.flare).toBe(7 * APART);
      for (let ms = 0; ms < WHEN.calm + 50; ms += 5) {
        const look = discAt('opening', ms);
        const numbers = [...look.mask, ...look.white, ...look.froth, look.light, joinedAt(ms), widthAt(ms), reachAt(ms, { length: 5 })];
        expect(numbers.every(Number.isFinite), `${ms}`).toBe(true);
      }
    } finally {
      moveMoments(WHEN_DEFAULTS, SHUTS_DEFAULTS);
    }
    expect([WHEN, SHUTS]).toEqual([WHEN_DEFAULTS, SHUTS_DEFAULTS]);
  });
});
