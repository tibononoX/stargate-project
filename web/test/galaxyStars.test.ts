// The galaxy's own stars round a system, as its sky shows them (docs/real-sky-plan/12, the night sky's first; the owner, 2026-12-15: "1. / 2. / 3.").
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { SUN } from '../src/lib/galaxy/system.ts';
import { galaxySkyNow, galaxySkyOf } from '../src/tuner/camera/galaxySky.ts';
import { gateOfSeed } from '../src/tuner/camera/gates.ts';
import { BRIGHTEST, DUST, FAINTEST, MILKY, MILKY_EARTH, MILKY_LOG, STAR_CELLS, absOf, cellOf, dustBetween, galaxyPicture, galaxyTurn, hueOf, milkyFrom, starCells, starsFrom, sunSeen, turned, type V3 } from '../src/tuner/camera/galaxyStars.ts';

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

  it('so in the sky: its cells read where it has them, the stars by chance where not (a world whose address is nowhere)', () => {
    const sky = read('glSky360.ts');
    expect(sky).toContain('vec4 c = texelFetch(u_starCells, ivec2(int(face) * ${STAR_CELLS} + int(cell.x), int(cell.y)), 0);');
    expect(sky).toContain('if (u.u_starsMapped) gl.uniform1f(u.u_starsMapped, this.starTex?.tex ? 1 : 0);');
    expect(read('glTrial.ts')).toContain('this.sky.setGalaxy(v.galaxy ?? null);');
    const world = read('galaxySky.ts');
    // (A world of another galaxy's at a place of its own there: the night sky's third, test/galaxies.test.ts.)
    expect(world).toContain("const place = home.id === 'milky-way' ? addressPlace(address) : placeIn(system);");
    expect(world).toContain('const cells = starCells(stars.map((s) => ({ ...s, way: turned(turn, s.way) })), STAR_CELLS);');
    expect(read('CameraTrial.tsx')).toContain('galaxy: galaxySky(),');
  });
});

describe('the Milky Way as seen from where the system lies (the night sky\'s second)', () => {
  const lum = (m: Float32Array, a: number, b: number) => {
    const i = (b * (MILKY.wide + 1) + a) * 3;
    return 0.2126 * m[i]! + 0.7152 * m[i + 1]! + 0.0722 * m[i + 2]!;
  };
  // (The column of a longitude, the row of a latitude, degrees.)
  const col = (lon: number) => Math.round(((lon / 360 + 0.5) * MILKY.wide) - 0.5);
  const row = (lat: number) => Math.round(((lat / 180 + 0.5) * MILKY.high) - 0.5);
  const brightest = (m: Float32Array) => {
    let best = { l: 0, a: 0, b: 0 };
    for (let b = 0; b < MILKY.high; b++) for (let a = 0; a < MILKY.wide; a++) if (lum(m, a, b) > best.l) best = { l: lum(m, a, b), a, b };
    return best;
  };
  const earth = milkyFrom(SUN);

  it('from the Earth\'s place: its brightest towards the galaxy\'s middle, as bright as the band was there; a band, a dark lane along its middle there', () => {
    const b = brightest(earth);
    expect(b.l).toBeCloseTo(1, 2);
    expect(MILKY_EARTH).toBeGreaterThan(0);
    // (The galaxy's middle along its +x from the Earth's place.)
    expect(Math.abs(((b.a + 0.5) / MILKY.wide - 0.5) * 360)).toBeLessThan(20);
    expect(Math.abs(((b.b + 0.5) / MILKY.high - 0.5) * 180)).toBeLessThan(10);
    // (Square to the middle, on its plane some ten times its poles'.)
    expect(lum(earth, col(90), row(0)) / lum(earth, col(90), row(85))).toBeGreaterThan(5);
    // (Towards the middle, its own plane darker than either side of it: the dust's lane.)
    const lane = [-6, 0, 6].map((lat) => lum(earth, col(3), row(lat)));
    expect(lane[1]!).toBeLessThan(Math.max(lane[0]!, lane[2]!));
  });

  it('as bright as the galaxy makes it from elsewhere: near its middle a glow over the sky, from its edge faint, from over its disc a glow below', () => {
    const inner = milkyFrom([-5000, 0, 20]);
    const edge = milkyFrom([-46_000, 0, 0]);
    expect(brightest(inner).l).toBeGreaterThan(1.5);
    expect(lum(inner, col(90), row(85))).toBeGreaterThan(10 * lum(earth, col(90), row(85)));
    expect(brightest(edge).l).toBeLessThan(0.5);
    const over = milkyFrom([-26_700, 0, 2000]);
    expect(lum(over, col(90), row(-60))).toBeGreaterThan(3 * lum(over, col(90), row(60)));
  });

  it('kept in rows of the stars\' picture under their cells: its colour, its light by its log', () => {
    const cells = new Uint8Array(6 * 4 * 4 * 4);
    const m = new Float32Array((MILKY.wide + 1) * MILKY.high * 3);
    m.set([0.5, 0.4, 0.3], 0);
    const p = galaxyPicture(cells, 4, m);
    expect(p.length).toBe(6 * 4 * (4 + MILKY.high) * 4);
    const o = 4 * 6 * 4 * 4;
    expect([p[o], p[o + 1], p[o + 2]]).toEqual([255, 204, 153]);
    const l = 0.2126 * 0.5 + 0.7152 * 0.4 + 0.0722 * 0.3;
    expect(2 ** (MILKY_LOG.low + (p[o + 3]! / 255) * (MILKY_LOG.high - MILKY_LOG.low))).toBeCloseTo(l, 1);
    const sky = read('glSky360.ts');
    expect(sky).toContain('vec3 g = s * u_galaxyTurn;');
    expect(sky).toContain('* u_starLight * 300.0 * grain;');
    expect(sky).toContain('if (u.u_galaxyTurn && this.starTex) gl.uniformMatrix3fv(u.u_galaxyTurn, false, this.starTex.galaxy.turn);');
    expect(read('galaxySky.ts')).toContain('return { picture: galaxyPicture(cells, STAR_CELLS, milkyFrom(place)), turn, galaxies };');
  });

  it('is made aside from the first moment of the page, the view not shown before it is there (docs/frame-rate-plan/05)', () => {
    // (Here, no workers: worked out when it is asked for, the same each time, and kept.)
    const asked = { seed: 3000, address: gateOfSeed(3000).address };
    const sky = galaxySkyNow(asked)!;
    expect(sky.picture.length).toBe(6 * STAR_CELLS * (STAR_CELLS + MILKY.high) * 4);
    expect(sky.picture).toEqual(galaxySkyOf(asked)!.picture);
    expect(galaxySkyNow(asked)).toBe(sky);
    const main = readFileSync(new URL('../src/tuner/cameraMain.tsx', import.meta.url), 'utf8');
    expect(main.indexOf('askGalaxySky({ seed: SYSTEM_SEED, address: GATE.address });')).toBeGreaterThan(-1);
    expect(main.indexOf('askGalaxySky({')).toBeLessThan(main.indexOf('await planetReady('));
    expect(read('CameraTrial.tsx')).toContain('r.firstDrawn && galaxySky() !== undefined && landShown(');
    // (And the gate's haze's programs before any other is asked for: waited for, they waited for all of them.)
    const made = read('glTrial.ts').slice(read('glTrial.ts').indexOf('    const gl = canvas.getContext('));
    expect(made.indexOf('new Bloom(gl)')).toBeLessThan(made.indexOf('requestProgram('));
    expect(made).toContain('this.gate = new GateWorld(gl, ([v, f]) => this.lazy(v, f), bloom);');
  });
});
