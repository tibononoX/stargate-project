// The galaxies near enough to be seen, each where it is from the Milky Way (docs/real-sky-plan/12, the night sky's third; the owner, 2026-12-15: "1. / 2. / 3.").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { SUN } from '../src/lib/galaxy/system.ts';
import { GALAXIES, frameOf, galaxiesFrom, galaxySeen, inMilkyWay, intoGalaxy, placeIn, type Galaxy } from '../src/tuner/camera/galaxies.ts';

const read = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');
const of = (id: Galaxy['id']) => GALAXIES.find((g) => g.id === id)!;

describe('the galaxies seen from the Earth\'s place', () => {
  const seen = galaxiesFrom(of('milky-way'), SUN);
  const mag = (id: Galaxy['id']) => seen.find((g) => g.id === id)!.mag;

  it('ours as we see them: the two Clouds, Andromeda, the Triangulum, as bright as they are (V: 0.9, 2.7, 3.4, 5.7)', () => {
    expect(Math.abs(mag('lmc') - 0.9)).toBeLessThan(0.6);
    expect(Math.abs(mag('smc') - 2.7)).toBeLessThan(0.6);
    expect(Math.abs(mag('andromeda') - 3.4)).toBeLessThan(0.6);
    expect(Math.abs(mag('triangulum') - 5.7)).toBeLessThan(0.8);
    // (Andromeda some three degrees long, leaning, a spiral; the Clouds irregular.)
    const m31 = seen.find((g) => g.id === 'andromeda')!;
    expect((2 * m31.wide * 180) / Math.PI).toBeGreaterThan(2.5);
    expect(Math.abs(m31.way[0] * m31.axis[0] + m31.way[1] * m31.axis[1] + m31.way[2] * m31.axis[2])).toBeCloseTo(0.31, 2);
    expect(m31.lumpy).toBe(0);
    expect(seen.find((g) => g.id === 'lmc')!.lumpy).toBe(1);
    // (Never the one one is in.)
    expect(seen.map((g) => g.id)).not.toContain('milky-way');
  });

  it('dimmed behind our disc\'s plane: the same galaxy in it some magnitudes fainter than far out of it', () => {
    const at = (b: number): Galaxy => ({ ...of('andromeda'), at: [SUN[0] + 2e6 * Math.cos((b * Math.PI) / 180), SUN[1], SUN[2] + 2e6 * Math.sin((b * Math.PI) / 180)] });
    const inPlane = galaxySeen(at(0), SUN, of('milky-way'));
    const out = galaxySeen(at(60), SUN, of('milky-way'))!;
    expect(inPlane === null || inPlane.mag - out.mag > 3).toBe(true);
  });
});

describe('from a world of another galaxy\'s (shared lore.ts)', () => {
  it('a place of its own there, as far out as the Earth in ours; its galaxy\'s own ways and the Milky Way\'s one way into the other', () => {
    const p = placeIn(1234);
    expect(placeIn(1234)).toEqual(p);
    expect(Math.hypot(p[0], p[1])).toBeCloseTo(26_700, 3);
    const peg = of('pegasus');
    const [x, y, z] = frameOf(peg);
    for (const a of [x, y, z]) expect(Math.hypot(...a)).toBeCloseTo(1, 9);
    expect(x[0] * y[0] + x[1] * y[1] + x[2] * y[2]).toBeCloseTo(0, 9);
    const w = intoGalaxy(peg, x);
    expect(w[0]).toBeCloseTo(1, 9);
    const there = inMilkyWay(peg, [0, 0, 0]);
    expect(there).toEqual(peg.at);
  });

  it('from Pegasus the Milky Way among its smudges, seen from outside; from Destiny\'s far galaxies, none', () => {
    const from = galaxiesFrom(of('pegasus'), placeIn(5));
    const mw = from.find((g) => g.id === 'milky-way')!;
    expect(mw.mag).toBeGreaterThan(3);
    expect(mw.mag).toBeLessThan(5);
    expect(from.map((g) => g.id)).not.toContain('pegasus');
    expect(galaxiesFrom(of('destiny'), placeIn(7))).toEqual([]);
  });

  it('so in the page and the sky: each world\'s galaxy, its place, its smudges in the system\'s ways; the sky draws the brightest', () => {
    const world = read('world.ts');
    expect(world).toContain("const home = GALAXIES.find((g) => g.id === (lore?.galaxy ?? 'milky-way')) ?? GALAXIES[0]!;");
    expect(world).toContain("const place = home.id === 'milky-way' ? addressPlace(GATE.address) : placeIn(SYSTEM_SEED);");
    expect(world).toContain('const galaxies = galaxiesFrom(home, place).map((g) => ({ ...g, way: turned(turn, g.way), axis: turned(turn, g.axis) }));');
    const sky = read('glSky360.ts');
    expect(sky).toContain('beyond = u_stars * (starsAt(s, px) + milkyAt(s) + galaxiesAt(s));');
    expect(sky).toContain('const seen = [...(this.starTex?.galaxy.galaxies ?? [])].sort((a, b) => a.mag - b.mag).slice(0, GALAXY_MOST);');
  });
});
