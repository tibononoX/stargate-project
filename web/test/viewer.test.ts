import { deriveEnvironment, skyClock } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { decodeView, encodeView, giantFor, giantOfKind, hourAndDay, timeAt } from '../src/viewer/conditions.ts';

const env = deriveEnvironment(42, { front: 'red', mid: 'green', sky: 'blue' });

describe('the scene viewer (web/viewer.html)', () => {
  it('picks the moment of the planet hour asked for, today or days away', () => {
    const now = 1_800_000_000_000;
    for (const hour of [0, 6.5, 12, 21.25]) expect(skyClock(env, 42, timeAt(env, hour, 0, now)).hour).toBeCloseTo(hour, 6);
    const dayMs = env.day.minutes * 60_000;
    expect(timeAt(env, 12, 3, now) - timeAt(env, 12, 0, now)).toBeCloseTo(3 * dayMs, 3);
  });

  it("forces a gas giant: the seed's, none, or one of a kind placed by hand", () => {
    expect(giantFor({ mode: 'seed' })).toBeUndefined();
    expect(giantFor({ mode: 'none' })).toBeNull();
    const g = giantFor({ mode: 'kind', kind: 'saturnian', size: 400, altitude: 20, across: 0.2, tilt: -10 })!;
    expect(g.kind).toBe('saturnian');
    expect(g.rings).not.toBeNull();
    expect([g.size, g.altitude, g.across, g.tilt, g.orbit]).toEqual([400, 20, 0.2, -10, 'very close']);
    expect(giantOfKind('neptunian').spot).not.toBeNull();
  });
});

describe('the scene viewer share link', () => {
  it('carries a view whole through a link, and refuses what is not one', () => {
    const view = { planetId: 6, seed: 170579, env, at: 1_800_000_123_456, weather: 'fog', giant: { mode: 'kind' as const, kind: 'saturnian' as const, size: 300, altitude: 25, across: -0.3, tilt: 12 }, open: true, chevrons: 7, frame: 'Desktop 1920 × 1080' };
    const text = encodeView(view);
    expect(text).toMatch(/^[A-Za-z0-9_-]+$/);
    expect(decodeView(text)).toEqual(view);
    expect(decodeView('not-a-view')).toBeNull();
    expect(decodeView(encodeView({ ...view, env: {} as never }))).toBeNull();
    // Anyone can write a link: out-of-range or unknown parts are refused.
    expect(decodeView(encodeView({ ...view, weather: '<script>' }))).toBeNull();
    expect(decodeView(encodeView({ ...view, chevrons: 99 }))).toBeNull();
    expect(decodeView(encodeView({ ...view, giant: { ...view.giant, kind: 'brown' as never } }))).toBeNull();
    expect(decodeView(encodeView({ ...view, env: { ...env, atmosphere: { ...env.atmosphere, pressure: -5 } } }))).toBeNull();
  });

  it('opens on the same moment, whenever the link is opened', () => {
    const at = 1_800_000_123_456;
    for (const later of [0, 3_600_000, 86_400_000 * 5]) {
      const { hour, days } = hourAndDay(env, at, at + later);
      expect(timeAt(env, hour, days, at + later)).toBeCloseTo(at, -1);
    }
  });
});
