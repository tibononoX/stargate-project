// A close pair's suns add up (lib/atmosphere.ts, the owner, 2026-12-07: never one or the other): as real two-sun worlds' days go
// by, their light never jumps, and a sun that comes up never takes away from the one that is up.
import { seededPlanet, skyClock, starSystem, systemSky } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bothSuns, skyLook, type SecondSun } from '../src/lib/atmosphere.ts';

/** The day the owner saw it jump. */
const START = parseInt('mxci10rh', 36);
/** The owner's world first, whose light jumped at 6:30, then the next ones with two suns close together and air. */
const worlds = [849_019, ...Array.from({ length: 400 }, (_, i) => i + 1)]
  .map((seed) => {
    const env = seededPlanet(seed);
    return { seed, env, system: starSystem(env, seed) };
  })
  .filter(({ env, system, seed }) => env.atmosphere.pressure > 0.1 && !env.day.locked && systemSky(system, env, seed, START).others.some((o) => o.role === 'sun'))
  .slice(0, 9);

function skyAt({ seed, env, system }: (typeof worlds)[number], now: number) {
  const clock = skyClock(env, seed, now);
  const body = systemSky(system, env, seed, now).others.find((o) => o.role === 'sun')!;
  const share = body.flux / (body.flux + system.star.luminosity / system.orbit.distance ** 2);
  const second: SecondSun = { altitude: body.altitude, temperature: body.temperature, share, first: system.star.temperature };
  const look = skyLook(env, clock, null, 0, null, undefined, [], second);
  const all = bothSuns(clock.sun, 0, { ...body, share, hidden: 0 });
  const colours = [...look.stops.map((s) => s.color), look.sun.cast].flatMap((c) => (c.match(/[\d.]+/g) ?? []).slice(0, 3).map(Number));
  const wash = look.wash ? [look.wash.amount * 255] : [0];
  return { seen: [look.light.r, look.light.g, look.light.b, ...colours, ...wash], all, first: clock.sun, body };
}

describe('two suns', () => {
  it('finds worlds with two suns', () => {
    expect(worlds.length).toBeGreaterThan(5);
    expect(worlds[0]!.seed).toBe(849_019);
  });

  it('never makes the light jump, all day long', () => {
    const steps = 6000;
    // (The worst step of all, and where: an expect at each step was half the time.)
    const worst = { most: 0, turned: 0, mostAt: '', turnedAt: '' };
    for (const w of worlds.slice(0, 6)) {
      let last = skyAt(w, START);
      for (let i = 1; i <= steps; i++) {
        const next = skyAt(w, START + (i / steps) * w.env.day.minutes * 60_000);
        const most = Math.max(...next.seen.map((v, k) => Math.abs(v - last.seen[k]!)));
        if (!(most <= worst.most) && !Number.isNaN(worst.most)) [worst.most, worst.mostAt] = [most, `${w.seed} at step ${i}`];
        const turned = Math.hypot(next.all.across - last.all.across, next.all.ahead - last.all.ahead, Math.sin((next.all.altitude * Math.PI) / 180) - Math.sin((last.all.altitude * Math.PI) / 180));
        if (!(turned <= worst.turned) && !Number.isNaN(worst.turned)) [worst.turned, worst.turnedAt] = [turned, `${w.seed} at step ${i}`];
        last = next;
      }
    }
    // (A quarter of a minute of a 24 hour day: a few levels of 255 at sunrise at most; it was up to 90.)
    expect(worst.most, worst.mostAt).toBeLessThan(6);
    expect(worst.turned, worst.turnedAt).toBeLessThan(0.03);
    // (36,000 skies: some seconds on a busy machine.)
  }, 60_000);

  it("adds up: a second sun coming up brightens the land, never dims it", () => {
    const { env, seed } = worlds[0]!;
    const clock = skyClock(env, seed, START);
    const lum = (first: number, second: number) => {
      const { light } = skyLook(env, { ...clock, moons: [], sun: { ...clock.sun, altitude: first } }, null, 0, null, undefined, [], { altitude: second, temperature: 4600, share: 0.3, first: 5700 });
      return 0.2126 * light.r + 0.7152 * light.g + 0.0722 * light.b;
    };
    for (const up of [1, 4, 10, 30]) {
      let before = lum(-30, up);
      for (let alt = -20; alt <= 40; alt += 0.5) {
        const now = lum(alt, up);
        expect(now, `the first at ${alt}, the second at ${up}`).toBeGreaterThan(before - 1.5);
        before = now;
      }
    }
  });

  it('takes a lone sun as it is, and two from between them, nearer to the one that gives more', () => {
    const at = (altitude: number) => ({ altitude, across: 0, ahead: Math.cos((altitude * Math.PI) / 180) });
    expect(bothSuns(at(20), 0.25, null)).toEqual({ ...at(20), shows: 0.75 });
    const both = bothSuns(at(20), 0, { ...at(40), share: 0.25, hidden: 0 });
    expect(both.altitude).toBeCloseTo(25, 0);
    expect(both.shows).toBe(1);
    // Alone in the sky: that one.
    expect(bothSuns(at(-25), 0, { ...at(10), share: 0.25, hidden: 0 }).altitude).toBeGreaterThan(8.5);
    // One hidden behind the other: the other still shines.
    expect(bothSuns(at(20), 0, { ...at(20), share: 0.3, hidden: 1 }).shows).toBe(1);
  });
});
