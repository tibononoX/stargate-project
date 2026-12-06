// Every light of the system lights the sky and the land from where it is (lib/atmosphere.ts skyLook).
import { ATMOSPHERE_PRESETS, deriveEnvironment, skyClock, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { skyLook } from '../src/lib/atmosphere.ts';

const env: Environment = { ...deriveEnvironment(5), biome: 'plains', sky: 'atmosphere', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, star: { temperature: 5778, insolation: 1 }, day: { minutes: 24, offset: 0, latitude: 30 }, moons: 0 };
const clock = skyClock(env, 1, 0);
const at = (altitude: number) => ({ ...clock, sun: { ...clock.sun, altitude }, moons: [] });
const lum = (c: { r: number; g: number; b: number }) => 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
const top = (look: ReturnType<typeof skyLook>) => lum(Object.fromEntries(['r', 'g', 'b'].map((k, i) => [k, Number(look.stops[0]!.color.match(/[\d.]+/g)![i])])) as never);

describe('a close pair of suns', () => {
  it('keeps it day while the second is up after the first has set, its light on the land and its own glow', () => {
    const second = { altitude: 12, temperature: 4500, share: 0.4, first: 5778 };
    const alone = skyLook(env, at(-10));
    const pair = skyLook(env, at(-10), null, 0, null, undefined, [], second);
    expect(lum(pair.light)).toBeGreaterThan(lum(alone.light) * 2);
    expect(pair.night).toBeLessThan(alone.night);
    expect(pair.glow2).not.toBeNull();
    expect(alone.glow2).toBeNull();
    // Both up: the same light as one sun of their sum, about.
    const noon = skyLook(env, at(50));
    const both = skyLook(env, at(50), null, 0, null, undefined, [], { ...second, altitude: 50, temperature: 5778 });
    expect(Math.abs(lum(both.light) - lum(noon.light))).toBeLessThan(lum(noon.light) * 0.1);
  });
});

describe('one sun of a close pair in front of the other', () => {
  it("cuts the hidden one's light on the land and its glow by as much as it covers, a trace left", () => {
    const second = { altitude: 12, temperature: 4500, share: 0.4, first: 5778 };
    const shown = skyLook(env, at(-10), null, 0, null, undefined, [], second);
    const half = skyLook(env, at(-10), null, 0, null, undefined, [], { ...second, hidden: 0.5 });
    const whole = skyLook(env, at(-10), null, 0, null, undefined, [], { ...second, hidden: 1 });
    const alone = skyLook(env, at(-10));
    expect(lum(half.light)).toBeLessThan(lum(shown.light));
    expect(lum(whole.light)).toBeLessThan(lum(half.light));
    // (The eye adapts to the dimmer light: the land looks less than its light's fall.)
    expect(lum(whole.light)).toBeLessThan(lum(shown.light) * 0.4);
    expect(lum(whole.light)).toBeLessThan(lum(alone.light) * 2);
    const alpha = (css: string) => Number(css.match(/[\d.]+/g)![3]);
    expect(alpha(whole.glow2!.inner)).toBeLessThan(alpha(shown.glow2!.inner) * 0.05);
    // The first sun hidden by the second in front of it: its share of the light cut as an eclipse cuts it.
    const both = { ...second, altitude: 40 };
    expect(lum(skyLook(env, at(40), null, 0.6, null, undefined, [], both).light)).toBeLessThan(lum(skyLook(env, at(40), null, 0, null, undefined, [], both).light));
  });
});

describe('a far companion star at night', () => {
  it('brightens the night sky and the land in its colour', () => {
    const night = skyLook(env, at(-40));
    const lit = skyLook(env, at(-40), null, 0, null, undefined, [{ color: { r: 255, g: 200, b: 150 }, strength: 15 }]);
    expect(top(lit)).toBeGreaterThan(top(night));
    expect(lum(lit.light)).toBeGreaterThan(lum(night.light));
  });
});
