// The sky on the graphics card (lib/glSky.ts): the painted sky's CSS read as the browser lays it out, the stars' places,
// the twinkle and a pulsar's flicker as app.css has them, the glares' fade and the aureoles as PlanetScene drew them,
// the air's turbulence undone exactly, the black hole's texture holding its whole shape (lib/blackHole.ts).
import { describe, expect, it } from 'vitest';
import { BLACK_HOLE, domeAt, edgeStreaks, faceArms } from '../src/lib/blackHole.ts';
import { airNow, aureoleStops, backThroughAir, FADE_A, holeExtent, linearGradientOf, pulseAt, skyBands, starPoints, SUN_BLOOM, sunGlare, sunIn, throughAir, twinkleAt } from '../src/lib/glSky.ts';

/** A gradient's t at a point. */
const tAt = (g: NonNullable<ReturnType<typeof linearGradientOf>>, x: number, y: number) => (x - g.x) * g.dx + (y - g.y) * g.dy;

describe('the painted sky, read from its CSS', () => {
  it('lays a gradient out as the browser does: 0deg runs up, 90deg right, the default down', () => {
    const up = linearGradientOf('linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)', 1920, 1080)!;
    expect(tAt(up, 960, 1080)).toBeCloseTo(0, 6);
    expect(tAt(up, 960, 0)).toBeCloseTo(1, 6);
    expect(up.stops.map((s) => s.at)).toEqual([0, 1]);
    expect(up.stops[0]!.color.map((c) => +c.toFixed(3))).toEqual([+(211 / 255).toFixed(3), +(242 / 255).toFixed(3), 1, 1]);
    const right = linearGradientOf('linear-gradient(90deg, red, blue)', 400, 200)!;
    expect(tAt(right, 0, 100)).toBeCloseTo(0, 6);
    expect(tAt(right, 400, 100)).toBeCloseTo(1, 6);
    const down = linearGradientOf('linear-gradient(#000, #fff)', 400, 200)!;
    expect(tAt(down, 200, 200)).toBeCloseTo(1, 6);
    const named = linearGradientOf('linear-gradient(to bottom, red, blue)', 400, 200)!;
    expect([named.x, named.y, named.dx, named.dy]).toEqual([down.x, down.y, down.dx, down.dy]);
  });

  it('runs a slanted line from corner to corner, as long as the box needs', () => {
    // 45deg over a square: the gradient line is the diagonal, from the bottom left to the top right corner.
    const g = linearGradientOf('linear-gradient(45deg, red, blue)', 100, 100)!;
    expect(tAt(g, 0, 100)).toBeCloseTo(0, 6);
    expect(tAt(g, 100, 0)).toBeCloseTo(1, 6);
    expect(tAt(g, 0, 0)).toBeCloseTo(0.5, 6);
    // "to top right" on a wide box: its middle line passes through the other two corners.
    const c = linearGradientOf('linear-gradient(to top right, red, blue)', 400, 100)!;
    expect(tAt(c, 0, 0)).toBeCloseTo(0.5, 6);
    expect(tAt(c, 400, 100)).toBeCloseTo(0.5, 6);
    expect(tAt(c, 400, 0)).toBeCloseTo(1, 6);
  });

  it('places stops as CSS does: missing ones spread evenly, none before the one before, two places for one colour', () => {
    const g = linearGradientOf('linear-gradient(180deg, red, green, blue 80%, white 50%, black)', 100, 100)!;
    expect(g.stops.map((s) => +s.at.toFixed(3))).toEqual([0, 0.4, 0.8, 0.8, 1]);
    const two = linearGradientOf('linear-gradient(red 10% 20%, blue)', 100, 100)!;
    expect(two.stops.map((s) => s.at)).toEqual([0.1, 0.2, 1]);
    const px = linearGradientOf('linear-gradient(red 0px, blue 50px)', 100, 200)!;
    expect(px.stops[1]!.at).toBeCloseTo(0.25, 6);
  });

  it('takes a plain colour as a flat sky, and nothing it cannot read', () => {
    const flat = linearGradientOf('rgb(10, 20, 30)', 100, 100)!;
    expect(flat.stops).toHaveLength(1);
    expect(flat.dx).toBe(0);
    expect(linearGradientOf('radial-gradient(red, blue)', 100, 100)).toBeNull();
  });
});

describe('the stars and what moves them', () => {
  it('reads every star of the scene path', () => {
    expect(Array.from(starPoints('M12.5,30h0.01M-4,7.25h0.01'))).toEqual([12.5, 30, -4, 7.25]);
  });

  it('twinkles from full to 0.55 and back over 3.5 s each way, in fortieths of its swing', () => {
    expect(twinkleAt(0)).toBe(1);
    expect(twinkleAt(3.5)).toBeCloseTo(0.55, 9);
    expect(twinkleAt(7)).toBe(1);
    expect(twinkleAt(1.75)).toBeCloseTo(0.775, 2);
    expect(twinkleAt(2)).toBeCloseTo(twinkleAt(5), 9);
    for (let t = 0; t < 7; t += 0.13) {
      const v = twinkleAt(t);
      expect(v).toBeGreaterThanOrEqual(0.55 - 1e-9);
      expect(v).toBeLessThanOrEqual(1);
      expect(Math.abs(((1 - v) / 0.45) * 40 - Math.round(((1 - v) / 0.45) * 40))).toBeLessThan(1e-6);
    }
  });

  it("flickers a pulsar from full to 0.45 and back each period", () => {
    expect(pulseAt(0, 1)).toBe(1);
    expect(pulseAt(0.5, 1)).toBeCloseTo(0.45, 9);
    expect(pulseAt(2, 2)).toBe(1);
    expect(pulseAt(0.25, 1)).toBeCloseTo(pulseAt(0.75, 1), 9);
  });
});

describe("the sun's glare and the aureoles", () => {
  it('fades the glare from full by the sun to nothing at its edge, never brighter outwards', () => {
    expect(FADE_A[0]).toBe(1);
    expect(FADE_A[FADE_A.length - 1]).toBeCloseTo(0, 9);
    for (let i = 1; i < FADE_A.length; i++) expect(FADE_A[i]!).toBeLessThanOrEqual(FADE_A[i - 1]!);
  });

  it("gives the aureole's stops as PlanetScene's CSS had them", () => {
    const stops = aureoleStops({ inner: 'rgba(255, 200, 120, 0.500)', outer: 'rgba(120, 140, 200, 0.100)' });
    expect(stops).toHaveLength(11);
    expect(stops[0]).toMatchObject({ t: 0, r: 255, g: 200, b: 120 });
    // Its fade starts a little over full (its tail is taken off it), as the CSS's did.
    expect(stops[0]!.a).toBeGreaterThan(0.5);
    expect(stops[0]!.a).toBeLessThan(0.52);
    // From a third of the way out, all the outer colour; nothing left at the edge.
    expect(stops[7]).toMatchObject({ r: 120, g: 140, b: 200 });
    expect(stops[10]!.a).toBeCloseTo(0, 9);
  });
});

describe("the air's turbulence, undone per pixel", () => {
  it('takes a point back to where it was on the body, whatever the sway, shear and flattening', () => {
    const c = { x: 300, y: 120 };
    for (const air of [[0, 0, 1], [1.2, 0.01, 0.9], [-0.8, -0.004, 0.97]] as [number, number, number][]) {
      for (const p of [{ x: 310, y: 100 }, { x: 280, y: 140 }, c]) {
        const seen = throughAir(p, c, air);
        const back = backThroughAir(seen, c, air);
        expect(back.x).toBeCloseTo(p.x, 9);
        expect(back.y).toBeCloseTo(p.y, 9);
      }
    }
  });

  it('flattens a body about its centre and moves it as features/AirShimmer.tsx does (translate, skew, scale)', () => {
    const c = { x: 50, y: 50 };
    const air: [number, number, number] = [1, Math.tan((2 * Math.PI) / 180), 0.8];
    // The SVG transform: translate(shift 0) translate(c) skewX(shear) translate(-c) translate(c) scale(1 ratio) translate(-c).
    const p = { x: 60, y: 30 };
    const flat = { x: p.x, y: c.y + (p.y - c.y) * air[2] };
    const skew = { x: c.x + (flat.x - c.x) + air[1] * (flat.y - c.y), y: flat.y };
    const svg = { x: skew.x + air[0], y: skew.y };
    const seen = throughAir(p, c, air);
    expect(seen.x).toBeCloseTo(svg.x, 9);
    expect(seen.y).toBeCloseTo(svg.y, 9);
  });

  it('holds a body still in still air or with reduced motion, flattened all the same', () => {
    const look = { ratio: 0.95, shimmer: 0.6, sway: 1.2 };
    expect(airNow({ look, seed: 3, r: 20 }, 4.2, true)).toEqual([0, 0, 0.95]);
    expect(airNow({ look: { ...look, sway: 0.01 }, seed: 3, r: 20 }, 4.2, false)).toEqual([0, 0, 0.95]);
    expect(airNow(null, 4.2, false)).toEqual([0, 0, 1]);
    const moving = airNow({ look, seed: 3, r: 20 }, 4.2, false);
    expect(Math.abs(moving[0])).toBeLessThanOrEqual(1.2);
  });
});

describe('a black hole sun', () => {
  it('draws its texture big enough for its whole shape and its blur, either way it is seen', () => {
    const r = 30;
    const u = BLACK_HOLE.ring * r;
    // Edge on: the disc's tips, turned by the tilt, stay inside the texture's half-size.
    expect(holeExtent(r, 'edge', 2)).toBeGreaterThan(BLACK_HOLE.disc * u + 6);
    expect(holeExtent(r, 'edge', 2)).toBeGreaterThan(Math.hypot(0, BLACK_HOLE.domeTop * u));
    // Face on: the vortex's reach.
    expect(holeExtent(r, 'face', 2)).toBeGreaterThan(BLACK_HOLE.swirl * u + 6);
  });

  it('draws the same streaks and arms from the same seed, the dome under its measured outline', () => {
    expect(edgeStreaks(42)).toEqual(edgeStreaks(42));
    const s = edgeStreaks(42);
    expect([s.dome.length, s.under.length, s.far.length, s.near.length]).toEqual([9, 5, 7, 7]);
    for (const d of s.dome) expect(domeAt(0, d.top, d.scale)).toBeLessThanOrEqual(BLACK_HOLE.domeTop);
    const arms = faceArms(42);
    expect(arms.length).toBeGreaterThanOrEqual(6);
    expect(arms.length).toBeLessThanOrEqual(9);
    expect(faceArms(42)).toEqual(arms);
  });
});

describe("a near giant neighbour's bands", () => {
  it("bands a gas giant's disc plainly, an ice giant's faintly, a rocky world's not at all, the same for the same planet", () => {
    const gas = skyBands('giant', 30, 12345)!;
    const ice = skyBands('ice giant', 30, 12345)!;
    expect(gas.strength).toBeGreaterThan(ice.strength * 2);
    expect(gas.count).toBeGreaterThan(ice.count);
    expect(Math.abs(gas.tilt)).toBeLessThanOrEqual(0.3);
    expect(skyBands('earthlike', 30, 12345)).toBeNull();
    expect(skyBands(undefined, 30, 12345)).toBeNull();
    expect(skyBands('giant', 30, 12345)).toEqual(gas);
    expect(skyBands('giant', 30, 54321)).not.toEqual(gas);
  });

  it('shows none on a disc too small to show them, fading in as it grows', () => {
    expect(skyBands('giant', 3, 7)).toBeNull();
    expect(skyBands('giant', 8, 7)!.strength).toBeLessThan(skyBands('giant', 20, 7)!.strength);
  });
});

describe('a sun as wide as it is in the sky', () => {
  it('dazzles less the wider it is: its glare closer round it, its bloom no whiteout (the owner’s request); ours as it was', () => {
    expect(sunGlare(1)).toEqual({ reach: [4, 2.4], light: SUN_BLOOM, blend: 0 });
    expect(sunGlare(0.3)).toEqual(sunGlare(1));
    for (const size of [1.2, 1.6, 2.4, 3.5, 5.6]) {
      const [less, more] = [sunGlare(size / 1.1), sunGlare(size)];
      expect(more.light * size ** 2).toBeLessThan(less.light * (size / 1.1) ** 2);
      expect(more.reach[0]).toBeLessThan(less.reach[0]);
      expect(more.reach[1]).toBeGreaterThan(1.3);
      expect(more.blend).toBeGreaterThanOrEqual(less.blend);
    }
    // A red dwarf's, three times as wide as ours: hardly any of it added to its own face.
    expect(sunGlare(3.4).light).toBeLessThan(0.15);
  });

  it('takes the hue of the sky it stands in: nearly white in its middle, golden at its limb in a golden sky', () => {
    const own = { core: [1, 0.9, 0.85, 1], corona: [1, 0.8, 0.75, 0.9], bloom: [1, 0.7, 0.6, 0.35] } as { core: [number, number, number, number]; corona: [number, number, number, number]; bloom: [number, number, number, number] };
    const gold = { r: 205, g: 175, b: 110 };
    const face = sunIn(gold, 1, own);
    expect(Math.min(...face.core.slice(0, 3))).toBeGreaterThan(0.88);
    expect(face.limb[2]).toBeLessThan(face.core[2] - 0.1);
    expect(face.limb[0]).toBe(1);
    expect(face.bloom[2]).toBeLessThan(0.65);
    expect([face.corona[3], face.bloom[3]]).toEqual([0.9, 0.35]);
    expect(sunIn(gold, 0, own)).toMatchObject(own);
  });
});
