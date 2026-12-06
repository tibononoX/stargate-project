import { describe, expect, it } from 'vitest';
import { GIANT_KINDS, GIANT_ODDS, GIANT_ORBITS, RING_COLORS, RING_MATERIALS, deriveEnvironment, gasGiant, giantAtmosphere, giantColor, giantCycle, giantNow, giantPhase, type Environment, type GasGiant } from '../src/index.js';

const COLORS = { front: 'red', mid: 'green', sky: 'blue' };
const seeds = Array.from({ length: 2000 }, (_, i) => i + 1);

describe('gas giants in the sky', () => {
  it('hang over about one planet in five, of every kind, the same for every player', () => {
    const giants = seeds.map(gasGiant);
    const share = giants.filter(Boolean).length / seeds.length;
    expect(share).toBeGreaterThan(GIANT_ODDS - 0.04);
    expect(share).toBeLessThan(GIANT_ODDS + 0.04);
    for (const kind of GIANT_KINDS) expect(giants.some((g) => g?.kind === kind), kind).toBe(true);
    for (const orbit of GIANT_ORBITS) expect(giants.some((g) => g?.orbit === orbit), orbit).toBe(true);
    expect(gasGiant(123)).toEqual(gasGiant(123));
  });

  it('are well placed and drawn: above the hills, bands from the top down, rings on every Saturn', () => {
    for (const g of seeds.map(gasGiant)) {
      if (!g) continue;
      expect(g.altitude).toBeGreaterThanOrEqual(g.orbit === 'far' ? 16 : 4);
      // Far, it looks like a big moon; very close, it fills much of the sky.
      if (g.orbit === 'far') expect(g.size).toBeLessThanOrEqual(120);
      if (g.orbit === 'very close') expect(g.size).toBeGreaterThanOrEqual(280);
      expect(Math.abs(g.across)).toBeLessThanOrEqual(0.75);
      expect(g.bands[0]!.from).toBe(-1);
      for (let i = 1; i < g.bands.length; i++) expect(g.bands[i]!.from).toBeGreaterThan(g.bands[i - 1]!.from);
      if (g.kind === 'saturnian') expect(g.rings).not.toBeNull();
      // Jupiter's and Neptune's kinds: none, or faint dusty rings.
      if ((g.kind === 'jovian' || g.kind === 'neptunian') && g.rings) for (const l of g.rings.ringlets) expect(l.opacity).toBeLessThan(0.25);
      if (g.rings) expect(g.rings.outer).toBeGreaterThan(g.rings.inner);
    }
  });

  it('do not change anything else about a planet (their own random stream)', () => {
    // The environment is rolled as before: same air, star, day and moons whether or not there is a giant.
    expect(deriveEnvironment(77, COLORS)).toEqual(deriveEnvironment(77, COLORS));
    expect(Object.keys(deriveEnvironment(77, COLORS))).not.toContain('giant');
  });

  it('show phases through the day: nearly new by noon when ahead of us, fuller at midnight', () => {
    const seed = seeds.find((s) => gasGiant(s)?.motion.kind === 'locked')!;
    const giant = gasGiant(seed)!;
    const env: Environment = { ...deriveEnvironment(seed, COLORS), day: { minutes: 60, offset: 0, latitude: 0 } };
    const dayMs = 60 * 60_000;
    // Phase 0 is midnight, 0.5 noon.
    const midnight = giantPhase(giant, env, seed, 0);
    const noon = giantPhase(giant, env, seed, dayMs / 2);
    expect(midnight.lit).toBeGreaterThan(noon.lit);
    for (let t = 0; t < dayMs; t += dayMs / 24) {
      const { lit, toward } = giantPhase(giant, env, seed, t);
      expect(lit).toBeGreaterThanOrEqual(0);
      expect(lit).toBeLessThanOrEqual(1);
      expect(Number.isFinite(toward)).toBe(true);
    }
  });
});

describe('how a gas giant moves', () => {
  const env = (seed: number, latitude = 20): Environment => ({ ...deriveEnvironment(seed, COLORS), day: { minutes: 60, offset: 0, latitude } });
  const dayMs = 60 * 60_000;
  const giants = seeds.map((seed) => ({ seed, g: gasGiant(seed) })).filter((x) => x.g !== null) as { seed: number; g: NonNullable<ReturnType<typeof gasGiant>> }[];

  it('keeps every giant as it was before giants moved (motion is drawn last from its stream)', () => {
    expect([gasGiant(2)!.kind, gasGiant(2)!.orbit, Math.round(gasGiant(2)!.size), +gasGiant(2)!.altitude.toFixed(1), +gasGiant(2)!.across.toFixed(2)]).toEqual(['saturnian', 'far', 105, 29.6, 0.26]);
    expect([gasGiant(35)!.kind, gasGiant(35)!.orbit, Math.round(gasGiant(35)!.size), +gasGiant(35)!.altitude.toFixed(1), +gasGiant(35)!.across.toFixed(2)]).toEqual(['ice', 'very close', 409, 25.4, 0.03]);
  });

  it('is tidally locked when close (always when very close); far out, its moon often turns on its own', () => {
    const share = (orbit: string) => {
      const of = giants.filter((x) => x.g.orbit === orbit);
      return of.filter((x) => x.g.motion.kind === 'free').length / of.length;
    };
    expect(share('very close')).toBe(0);
    expect(share('close')).toBeLessThan(0.3);
    expect(share('far')).toBeGreaterThan(0.3);
  });

  it('locked: hangs where it is, swaying a few degrees each day (libration), back where it was a day later', () => {
    const { seed, g } = giants.find((x) => x.g.motion.kind === 'locked')!;
    const sway = (g.motion as { sway: number }).sway;
    expect(sway).toBeGreaterThan(0.5);
    expect(sway).toBeLessThan(6);
    const at = (t: number) => giantNow(g, env(seed), t);
    const alts = Array.from({ length: 24 }, (_, i) => at((i * dayMs) / 24).altitude);
    expect(Math.max(...alts) - Math.min(...alts)).toBeGreaterThan(0.1);
    for (const a of alts) expect(Math.abs(a - g.altitude)).toBeLessThanOrEqual(sway);
    expect(at(dayMs * 0.3).across).toBeCloseTo(at(dayMs * 1.3).across, 9);
  });

  it('free: rises and sets, coming back a little later each day, lit as it really is (also behind the view)', () => {
    const { seed, g } = giants.find((x) => x.g.motion.kind === 'free' && Math.abs((x.g.motion as { declination: number }).declination) < 10)!;
    const e = env(seed);
    const alts = Array.from({ length: 48 }, (_, i) => giantNow(g, e, (i * dayMs) / 24).altitude);
    expect(Math.max(...alts)).toBeGreaterThan(30);
    expect(Math.min(...alts)).toBeLessThan(-30);
    const cycle = giantCycle(g)!;
    expect(cycle).toBeGreaterThan(1);
    expect(cycle).toBeLessThan(1.4);
    const t = dayMs * 0.37;
    expect(giantNow(g, e, t + cycle * dayMs).across).toBeCloseTo(giantNow(g, e, t).across, 6);
    for (let i = 0; i < 48; i++) {
      const { lit } = giantPhase(giantNow(g, e, (i * dayMs) / 24), e, seed, (i * dayMs) / 24);
      expect(lit).toBeGreaterThanOrEqual(0);
      expect(lit).toBeLessThanOrEqual(1);
    }
    expect(giantCycle(giants.find((x) => x.g.motion.kind === 'locked')!.g)).toBeNull();
  });
});

describe("a gas giant's rings", () => {
  const rings = seeds.map(gasGiant).flatMap((g) => (g?.rings ? [{ kind: g.kind, r: g.rings }] : []));

  it('vary: their span, how many ringlets, their widths, the gaps between, how dense; ordered inside their span', () => {
    expect(new Set(rings.map((x) => x.r.ringlets.length)).size).toBeGreaterThanOrEqual(5);
    const spans = rings.map((x) => x.r.outer - x.r.inner);
    expect(Math.max(...spans) / Math.min(...spans)).toBeGreaterThan(5);
    for (const { r } of rings) {
      expect(r.ringlets[0]!.from).toBe(0);
      expect(r.ringlets.at(-1)!.to).toBe(1);
      for (let i = 0; i < r.ringlets.length; i++) {
        const l = r.ringlets[i]!;
        expect(l.to).toBeGreaterThan(l.from);
        if (i > 0) expect(l.from).toBeGreaterThanOrEqual(r.ringlets[i - 1]!.to);
      }
    }
    // Some have a wide gap (like Saturn's Cassini division).
    expect(rings.some(({ r }) => r.ringlets.some((l, i) => i > 0 && l.from - r.ringlets[i - 1]!.to > 0.08))).toBe(true);
  });

  it('are icy, rocky or metallic: Saturns mostly icy, faint rings dusty, some banded giants ringed faintly', () => {
    for (const m of RING_MATERIALS) expect(rings.some((x) => x.r.material === m), m).toBe(true);
    const saturns = rings.filter((x) => x.kind === 'saturnian');
    expect(saturns.filter((x) => x.r.material === 'icy').length / saturns.length).toBeGreaterThan(0.5);
    expect(rings.some((x) => x.kind === 'jovian')).toBe(true);
    expect(RING_COLORS.metallic.sheen).not.toBeNull();
  });
});

describe("a gas giant's colour", () => {
  it('averages its bands by their height: warm for Jupiter, blue for Neptune', () => {
    const giants = seeds.map(gasGiant).filter((g) => g !== null);
    const jovian = giantColor(giants.find((g) => g.kind === 'jovian')!);
    const neptunian = giantColor(giants.find((g) => g.kind === 'neptunian')!);
    expect(jovian.r).toBeGreaterThan(jovian.b);
    expect(neptunian.b).toBeGreaterThan(neptunian.r);
  });
});

describe("a gas giant's air", () => {
  const seeds = Array.from({ length: 4000 }, (_, i) => i + 1).filter((s) => gasGiant(s) !== null).slice(0, 300);
  const SUN = { temperature: 5778, starlight: 1 };
  const as = (kind: GasGiant['kind'], seed: number) => ({ ...gasGiant(seed)!, kind });

  it("is a Jupiter's where Jupiter is: cold, ammonia clouds, a scale height of some tens of km", () => {
    for (const seed of seeds) {
      const air = giantAtmosphere(as('jovian', seed), seed, { temperature: 5778, starlight: 0.037 });
      expect(air.clouds).toBe('ammonia');
      // Jupiter's own 124 K; a heavier one warmer from within.
      expect(air.temperature).toBeGreaterThan(100);
      expect(air.temperature).toBeLessThan(185);
      // Jupiter's own 27 km; a light one (weaker gravity) higher, a heavy one lower.
      expect(air.scaleHeight).toBeGreaterThan(5);
      expect(air.scaleHeight).toBeLessThan(60);
    }
  });

  it('warms in its sun\'s light: water clouds in a habitable zone, its air reaching higher', () => {
    for (const seed of seeds) {
      const far = giantAtmosphere(as('saturnian', seed), seed, { temperature: 5778, starlight: 0.011 });
      const near = giantAtmosphere(as('saturnian', seed), seed, SUN);
      expect(near.temperature).toBeGreaterThan(far.temperature);
      expect(near.clouds).toBe('water');
      expect(near.scaleHeight).toBeGreaterThan(far.scaleHeight);
    }
  });

  it("reaches highest on a small light giant: an ice giant's air against its size, then a Saturn's, then a Jupiter's", () => {
    const mean = (kind: GasGiant['kind']) => seeds.reduce((sum, s) => sum + giantAtmosphere(as(kind, s), s, SUN).height, 0) / seeds.length;
    expect(mean('ice')).toBeGreaterThan(mean('saturnian'));
    expect(mean('saturnian')).toBeGreaterThan(mean('jovian'));
    // Varied from giant to giant of one kind: their masses differ.
    const jovians = seeds.map((s) => giantAtmosphere(as('jovian', s), s, SUN).height);
    expect(Math.max(...jovians) / Math.min(...jovians)).toBeGreaterThan(2);
  });

  it("holds methane as its kind does (an ice giant ten times a Jupiter's), and hazes as its sun's ultraviolet makes it", () => {
    for (const seed of seeds.slice(0, 40)) {
      expect(giantAtmosphere(as('ice', seed), seed, SUN).methane).toBeGreaterThan(5 * giantAtmosphere(as('jovian', seed), seed, SUN).methane);
      const red = giantAtmosphere(as('jovian', seed), seed, { temperature: 3200, starlight: 1 });
      const hot = giantAtmosphere(as('jovian', seed), seed, { temperature: 9000, starlight: 1 });
      expect(hot.haze.depth).toBeGreaterThan(red.haze.depth * 2);
      // A thick haze browns; a thin one over white clouds stays pale.
      expect(hot.haze.color.b).toBeLessThan(red.haze.color.b);
    }
  });

  it('floats a haze layer over some, the same for every player; the giant itself unchanged', () => {
    const layered = seeds.filter((s) => giantAtmosphere(gasGiant(s)!, s, SUN).layer !== null).length / seeds.length;
    expect(layered).toBeGreaterThan(0.15);
    expect(layered).toBeLessThan(0.7);
    expect(giantAtmosphere(gasGiant(seeds[0]!)!, seeds[0]!, SUN)).toEqual(giantAtmosphere(gasGiant(seeds[0]!)!, seeds[0]!, SUN));
  });
});
