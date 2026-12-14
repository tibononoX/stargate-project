// The galaxy's own stars round a system, as its sky shows them (docs/real-sky-plan/12, the night sky's first; the owner, 2026-12-15: "1. / 2. / 3.").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { SUN } from '../src/lib/galaxy/system.ts';
import { BRIGHTEST, DUST, FAINTEST, absOf, cellOf, dustBetween, galaxyTurn, hueOf, starCells, starsFrom, sunSeen, turned, type V3 } from '../src/tuner/camera/galaxyStars.ts';

const read = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');
const apart = (a: V3, b: V3) => Math.acos(Math.min(1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2]));

describe('the galaxy\'s stars round a place in it', () => {
  const here = starsFrom(SUN);

  it('from the Earth\'s place as many as the Earth\'s sky shows: some 9,000 down to the 6.5th magnitude, a hundred and more brighter than the 3rd', () => {
    const to = (m: number) => here.filter((s) => s.mag < m).length;
    expect(to(6.5)).toBeGreaterThan(7000);
    expect(to(6.5)).toBeLessThan(11_000);
    expect(to(3)).toBeGreaterThan(80);
    expect(to(3)).toBeLessThan(250);
    expect(Math.max(...here.map((s) => s.mag))).toBeLessThanOrEqual(FAINTEST);
  });

  it('the same stars for everyone: from a light year aside, the far ones where they were, the near ones moved', () => {
    expect(starsFrom(SUN)).toEqual(here);
    const aside = starsFrom([SUN[0] + 1, SUN[1], SUN[2]]);
    const far = here.filter((s) => s.far > 2000 && s.mag < 5);
    expect(far.length).toBeGreaterThan(10);
    for (const s of far) {
      const same = aside.find((o) => Math.abs(o.temperature - s.temperature) < 1e-9);
      expect(same, `${s.far}`).toBeTruthy();
      expect(apart(same!.way, s.way)).toBeLessThan(1e-3);
    }
  });

  it('thicker along the galaxy\'s plane: the stars one sees one by one a little, as ours (its band the faint ones, unresolved: the night sky\'s second)', () => {
    // (Within 10 degrees of its plane, 17 % of the sky: some 26 % of them there.)
    const near = here.filter((s) => Math.abs(s.way[2]) < Math.sin((10 * Math.PI) / 180)).length / here.length;
    expect(near).toBeGreaterThan(0.22);
    expect(near).toBeLessThan(0.4);
  });

  it('dimmed by the disc\'s dust, its plane the most; a sun as bright as its light from where it is', () => {
    expect(dustBetween([0, 0, 0], [1000, 0, 0])).toBeCloseTo(DUST.perLy * 1000, 6);
    expect(dustBetween([0, 0, 1000], [1000, 0, 1000])).toBeLessThan(dustBetween([0, 0, 0], [1000, 0, 0]) / 10);
    expect(dustBetween([0, 0, 0], [0, 0, 3000])).toBeLessThan(DUST.perLy * DUST.height);
    // (The Sun from ten parsecs: its absolute magnitude; from Alpha Centauri, near its own first.)
    expect(absOf(1)).toBeCloseTo(4.83, 6);
    expect(sunSeen([0, 0, 0], [32.6156, 0, 0], 1, 5778)!.mag).toBeCloseTo(4.83 + DUST.perLy * 32.6156, 6);
    expect(sunSeen([0, 0, 0], [4.37, 0, 0], 1, 5778)!.mag).toBeCloseTo(0.46, 0);
    expect(sunSeen([0, 0, 0], [1e5, 0, 0], 1, 5778)).toBeNull();
  });
});

describe('turned into the system\'s ways, baked into the sky\'s cells', () => {
  it('a turn of each system\'s own, any way at all, a true turn', () => {
    const t = galaxyTurn(3000);
    expect(galaxyTurn(3000)).toEqual(t);
    expect(galaxyTurn(3001)).not.toEqual(t);
    const cols = [0, 1, 2].map((c) => [t[c * 3]!, t[c * 3 + 1]!, t[c * 3 + 2]!] as const);
    for (const a of cols) expect(Math.hypot(...a)).toBeCloseTo(1, 9);
    expect(cols[0]![0] * cols[1]![0] + cols[0]![1] * cols[1]![1] + cols[0]![2] * cols[1]![2]).toBeCloseTo(0, 9);
    expect(turned(t, [1, 0, 0])).toEqual(cols[0]);
  });

  it('each way in the cell the sky\'s starsAt finds for it; the brightest of a cell kept, its magnitude and colour as written', () => {
    expect(cellOf([1, 0, 0], 180)).toMatchObject({ face: 0, x: 90, y: 90 });
    expect(cellOf([0, -1, 0], 180).face).toBe(3);
    expect(cellOf([0, 0, 1], 180).face).toBe(4);
    const cells = starCells([{ way: [1, 0, 0], mag: 4, temperature: 5600 }, { way: [1, 0.0001, 0], mag: 2, temperature: 30_000 }], 180);
    const at = (90 * 6 * 180 + 0 * 180 + 90) * 4;
    expect(BRIGHTEST + (cells[at + 2]! / 255) * (FAINTEST - BRIGHTEST)).toBeCloseTo(2, 1);
    expect((cells[at + 3]! - 1) / 254).toBeCloseTo(hueOf(30_000), 2);
    expect(hueOf(30_000)).toBe(0);
    expect(cells.filter((_, i) => i % 4 === 3 && cells[i]! > 0)).toHaveLength(1);
  });

  it('so in the sky: its cells read where it has them, the stars by chance where not; a world of another galaxy\'s keeps those', () => {
    const sky = read('glSky360.ts');
    expect(sky).toContain('vec4 c = texelFetch(u_starCells, ivec2(int(face) * ${STAR_CELLS} + int(cell.x), int(cell.y)), 0);');
    expect(sky).toContain('if (u.u_starsMapped) gl.uniform1f(u.u_starsMapped, this.starTex?.tex ? 1 : 0);');
    expect(read('glTrial.ts')).toContain('this.sky.setStars(v.starCells ?? null);');
    const world = read('world.ts');
    expect(world).toContain("const place = lore && lore.galaxy !== 'milky-way' ? null : addressPlace(GATE.address);");
    expect(world).toContain('return (galaxyCells = starCells(stars.map((s) => ({ ...s, way: turned(turn, s.way) })), STAR_CELLS));');
    expect(read('CameraTrial.tsx')).toContain('starCells: galaxySky(),');
  });
});
