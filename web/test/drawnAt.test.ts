// Play in 3D drawn at a share of the window's resolution (docs/FRAME_RATE_PLAN.md phase 6): all of it by default and in every preset but Low.
import { describe, expect, it } from 'vitest';
import { DETAIL_DEFAULTS, DETAIL_RANGES, PRESETS } from '../src/tuner/camera/detail.ts';

describe('the view drawn at a share of the window', () => {
  it('is all of it by default, three quarters in Low', () => {
    expect(DETAIL_DEFAULTS.scale).toBe(1);
    expect(PRESETS.Low.scale).toBe(0.75);
    for (const name of ['Medium', 'High', 'Ultra'] as const) expect(PRESETS[name].scale).toBe(1);
  });
  it('stays within its range', () => {
    const [min, max] = DETAIL_RANGES.scale;
    for (const p of Object.values(PRESETS)) expect(p.scale >= min && p.scale <= max).toBe(true);
    expect(min).toBeGreaterThan(0);
    expect(max).toBe(1);
  });
});
