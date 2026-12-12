// The galaxy explorer's rules (/galaxyexplorer, src/galaxy/; docs/GATE_SYSTEM.md): an address names one place in three
// dimensions, the gates make a net, and what is measured of it is right.
import { LORE_ERAS, seededRandom } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { Boxes, hops, nearest, nextGates, sharedAreas } from '../src/galaxy/measure.ts';
import { LEAST_GATES, MOST_GATES, NET, drawGates, makeGalaxy as make, type NetParams } from '../src/galaxy/net.ts';
import { HOME, moved, onScreen, zoomed } from '../src/galaxy/view.ts';
import { chart, knownPlaces } from '../src/lib/galaxy/atlas.ts';
import { POWERS, POWER_COLOURS, holderAt, powersIn, territory } from '../src/galaxy/powers.ts';
import { ABYDOS, ABYDOS_PLACE, ADDRESSES, DIAL, EARTH, GALAXY_RADIUS, JOINS, LINES, SUN, addressFinder, apart, areaWidth, calibrate, fromLetters, lastsFor, meetingLine, offSheet, placeOf, randomAddress, sheetLines, sheetRibs, sheetsOf, subspaceOf, toLetters, wormholeWay, type Sheet, type Vec3 } from '../src/lib/galaxy/system.ts';

const system = calibrate();
const median = (a: number[]) => [...a].sort((x, y) => x - y)[a.length >> 1]!;

describe('an address is a place', () => {
  it('counts the addresses, and reads them both ways', () => {
    expect(DIAL).toHaveLength(38);
    expect(ADDRESSES).toBe(1_987_690_320);
    expect(toLetters(fromLetters('IBWOkT'))).toBe('IBWOkT');
  });

  it("puts Earth's address on Earth, and Abydos's next to it", () => {
    expect(apart(placeOf(system, EARTH), SUN)).toBeLessThan(0.5);
    expect(apart(placeOf(system, ABYDOS), ABYDOS_PLACE)).toBeLessThan(0.5);
    expect(apart(ABYDOS_PLACE, SUN)).toBeCloseTo(301, 0);
  });

  it('gives every address one place in the galaxy, on its three sheets', () => {
    const random = seededRandom(1);
    for (let i = 0; i < 300; i++) {
      const address = randomAddress(random);
      const place = placeOf(system, address);
      expect(Math.hypot(place[0], place[1])).toBeLessThanOrEqual(GALAXY_RADIUS);
      // (At the far ends of subspace, the last thousandth of the mass, places are squeezed against the edge.)
      if (Math.hypot(place[0], place[1]) > 0.9 * GALAXY_RADIUS || Math.hypot(place[0], place[1]) < 600 || Math.abs(place[2]) > 4000) continue;
      for (const sheet of sheetsOf(system, address)) expect(offSheet(system, sheet, place)).toBeLessThan(1);
    }
  });

  it('finds its way from a place to subspace', () => {
    const random = seededRandom(2);
    for (let i = 0; i < 100; i++) {
      const place = placeOf(system, randomAddress(random));
      if (Math.hypot(place[0], place[1]) > 0.9 * GALAXY_RADIUS) continue;
      const s = subspaceOf(system, place);
      expect(s.every(Number.isFinite)).toBe(true);
    }
  });

  it('minds the order of the glyphs', () => {
    const random = seededRandom(3);
    const moved = Array.from({ length: 400 }, () => {
      const [a, b, ...rest] = randomAddress(random) as [number, number, ...number[]];
      return apart(placeOf(system, [a, b, ...rest]), placeOf(system, [b, a, ...rest]));
    });
    expect(median(moved)).toBeGreaterThan(2000);
  });

  it('spreads the addresses as the stars are', () => {
    const random = seededRandom(4);
    const places = Array.from({ length: 6000 }, () => placeOf(system, randomAddress(random)));
    const far = places.map((p) => Math.hypot(p[0], p[1]));
    // Half the mass of the model is within some 16,000 light years of the centre; the disc is thin.
    expect(median(far)).toBeGreaterThan(13_000);
    expect(median(far)).toBeLessThan(19_000);
    expect(median(places.map((p) => Math.abs(p[2])))).toBeLessThan(1400);
  });

  it('draws the sheets of what is dialled so far, where they pass', () => {
    const chulak = fromLetters('IBWOkT');
    expect(sheetsOf(system, chulak.slice(0, 1))).toHaveLength(0);
    expect(sheetsOf(system, chulak.slice(0, 5))).toHaveLength(2);
    const place = placeOf(system, chulak);
    for (const sheet of sheetsOf(system, chulak)) {
      const lines = sheetLines(system, sheet, place[2]);
      const points = lines.flat();
      // In a piece or two (a third where it is cut at the far side), without gaps.
      expect(lines.length).toBeLessThan(4);
      for (const line of lines) line.forEach((p, i) => i > 0 && expect(apart(p, line[i - 1]!)).toBeLessThan(250));
      expect(points.length).toBeGreaterThan(10);
      expect(Math.min(...points.map((p) => apart(p, place)))).toBeLessThan(400);
    }
  });

  it('draws the lines where two sheets meet, through the thickness of the galaxy too, all crossing at the place', () => {
    const random = seededRandom(8);
    for (const address of [fromLetters('IBWOkT'), fromLetters('damiUP'), randomAddress(random), randomAddress(random)]) {
      const place = placeOf(system, address);
      const [a, b, c] = sheetsOf(system, address) as [Sheet, Sheet, Sheet];
      for (const [p, q] of [[a, b], [b, c], [a, c]] as const) {
        const line = meetingLine(system, p, q, Math.abs(place[2]) + 2000).flat();
        // (Its points are up to 250 light years apart.)
        expect(Math.min(...line.map((x) => apart(x, place)))).toBeLessThan(200);
        const heights = line.map((x) => x[2]);
        expect(Math.max(...heights) - Math.min(...heights)).toBeGreaterThan(300);
        for (const x of line.filter((_, i) => i % 40 === 0)) if (Math.hypot(x[0], x[1]) > 600 && Math.hypot(x[0], x[1]) < 0.9 * GALAXY_RADIUS && Math.abs(x[2]) < 4000) expect(offSheet(system, p, x)).toBeLessThan(1);
      }
    }
    // A sheet cut upright rises too.
    const rib = sheetRibs(system, sheetsOf(system, fromLetters('IB'))[0]!, 3000, 12).flat();
    expect(Math.max(...rib.map((x) => x[2]))).toBeGreaterThan(2900);
  });

  it("draws a wormhole's way: from the gate left, on to one of the address's own lines, along it to the place dialled", () => {
    const random = seededRandom(12);
    const places = [SUN, placeOf(system, fromLetters('IBWOkT')), placeOf(system, randomAddress(random))];
    for (const from of places)
      for (const address of [ABYDOS, fromLetters('damiUP'), randomAddress(random), EARTH]) {
        const there = placeOf(system, address);
        if (apart(from, there) < 1) continue;
        const { line, way } = wormholeWay(system, from, address);
        expect(apart(way[0]!, from)).toBeLessThan(1);
        expect(apart(way.at(-1)!, there)).toBeLessThan(1);
        way.forEach((p, i) => i > 0 && expect(apart(p, way[i - 1]!)).toBeLessThan(250));
        // (Its line: the one of the three that runs the closest to the way there, in subspace, where all three are straight.)
        const sheets = sheetsOf(system, address);
        const [a, b] = [subspaceOf(system, from), subspaceOf(system, there)];
        const trip = [b[0] - a[0], b[1] - a[1], b[2] - a[2]] as const;
        const along = LINES.map(([p, q]) => {
          const [n, m] = [sheets[p]!.normal, sheets[q]!.normal];
          const w = [n[1] * m[2] - n[2] * m[1], n[2] * m[0] - n[0] * m[2], n[0] * m[1] - n[1] * m[0]] as const;
          return Math.abs(w[0] * trip[0] + w[1] * trip[1] + w[2] * trip[2]) / Math.hypot(...w);
        });
        expect(along[line]).toBe(Math.max(...along));
        // (From where it has joined it, it is on both of that line's sheets.)
        const joined = way.filter((p) => Math.hypot(...subspaceOf(system, p).map((c, j) => c - b[j]!)) < (1 - JOINS) * along[line]! * 0.98);
        expect(joined.length).toBeGreaterThan(20);
        for (const p of joined) {
          if (Math.hypot(p[0], p[1]) > 0.9 * GALAXY_RADIUS || Math.hypot(p[0], p[1]) < 600 || Math.abs(p[2]) > 4000) continue;
          for (const k of LINES[line]!) expect(offSheet(system, sheets[k]!, p)).toBeLessThan(5);
        }
      }
  });

  it('finds an address for a place', () => {
    const find = addressFinder(system);
    const off = ([[-20_000, 9000, 120], [15_000, -12_000, -300], [4000, 21_000, 50], [-30_000, -4000, 10], [9000, 3000, 200]] as Vec3[]).map((place) => {
      const address = find(place);
      expect(new Set(address).size).toBe(6);
      return apart(placeOf(system, address), place);
    });
    expect(median(off)).toBeLessThan(150);
  });

  it('covers some 100 stars with each, which drift out of it: Abydos far more slowly', () => {
    expect(areaWidth([-15_000, 0, 0])).toBeGreaterThan(8);
    expect(areaWidth(SUN)).toBeLessThan(60);
    const random = seededRandom(5);
    const lost = (place: () => Vec3) => Array.from({ length: 1500 }, () => lastsFor(place(), random) < 10_000).filter(Boolean).length / 1500;
    const worlds = lost(() => placeOf(system, randomAddress(random)));
    expect(worlds).toBeGreaterThan(0.35);
    expect(worlds).toBeLessThan(0.7);
    expect(lost(() => ABYDOS_PLACE)).toBeLessThan(0.1);
  });
});

describe('the net', () => {
  const lords = [
    { name: 'Apophis', at: [-19_000, -11_500] },
    { name: 'Yu', at: [20_000, 3000] },
  ] as const;
  const makeGalaxy = (p: NetParams, worlds: readonly { name: string; at: Vec3 }[]) => make(p, worlds, lords);
  const canon = [
    { name: 'Earth', at: SUN },
    { name: 'Abydos', at: ABYDOS_PLACE },
  ];
  const few = { ...NET, gates: 6000, hubs: 90 };
  const galaxy = makeGalaxy(few, canon);
  const places = galaxy.gates.map((g) => g.at);
  const count = (kind: string) => galaxy.gates.filter((g) => g.kind === kind).length / galaxy.gates.length;

  it('has as many gates as asked for, Earth first, the same for a seed', () => {
    expect(galaxy.gates).toHaveLength(6000);
    expect(galaxy.gates[0]).toEqual({ at: SUN, kind: 'canon', name: 'Earth' });
    expect(makeGalaxy(few, canon)).toEqual(galaxy);
    expect(makeGalaxy({ ...few, seed: 8 }, canon).gates[100]).not.toEqual(galaxy.gates[100]);
    expect(makeGalaxy({ ...few, layout: 'even' }, canon).gates).toHaveLength(6000);
    expect(places.every((p) => Math.hypot(p[0], p[1]) <= GALAXY_RADIUS)).toBe(true);
  });

  it('draws how many there are between two numbers, up to 100,000', () => {
    expect(MOST_GATES).toBe(100_000);
    const random = seededRandom(6);
    for (let i = 0; i < 200; i++) {
      const n = drawGates(25_000, 20_000, random);
      expect(Number.isInteger(n) && n >= 20_000 && n <= 25_000).toBe(true);
    }
    expect(drawGates(3, 3, () => 0.5)).toBe(LEAST_GATES);
    expect(drawGates(9e9, 9e9, () => 0.5)).toBe(MOST_GATES);
    expect(drawGates(NaN, 700, () => 0.999999)).toBe(700);
    expect(makeGalaxy({ ...NET, gates: MOST_GATES }, canon).gates).toHaveLength(MOST_GATES);
  });

  it('shares them out', () => {
    expect(count('road')).toBeCloseTo(0.3, 1);
    expect(count('branch')).toBeCloseTo(0.52, 1);
    expect(count('alone')).toBeCloseTo(0.12, 1);
    expect(count('moved')).toBeCloseTo(0.06, 1);
    for (const g of galaxy.gates.filter((x) => x.kind === 'moved')) {
      const lord = lords.find((l) => l.name === g.name)!;
      // (Round the hub nearest to its home.)
      expect(Math.hypot(g.at[0] - lord.at[0], g.at[1] - lord.at[1])).toBeLessThan(20_000);
    }
  });

  it('brings the roads to the canon worlds when asked', () => {
    const far: Vec3 = [30_000, 20_000, 0];
    const roads = (canonHubs: boolean) => makeGalaxy({ ...few, canonHubs }, [...canon, { name: 'Chulak', at: far }]).roads;
    expect(roads(true).some((r) => [r[0]!, r.at(-1)!].some((end) => apart(end, far) < 1))).toBe(true);
    expect(roads(false).some((r) => [r[0]!, r.at(-1)!].some((end) => apart(end, far) < 1))).toBe(false);
  });

  it('holds together by short hops where an even one would not', () => {
    const reached = (at: Vec3[]) => hops(at, 900).filter((h) => h >= 0).length / at.length;
    const even = makeGalaxy({ ...few, layout: 'even' }, canon).gates.map((g) => g.at);
    expect(reached(places)).toBeGreaterThan(2 * reached(even));
  });

  it("puts the twins in another gate's area", () => {
    const twins = galaxy.gates.flatMap((g, i) => (g.kind === 'twin' ? [i] : []));
    expect(twins).toHaveLength(NET.twins);
    const shared = sharedAreas(places);
    for (const i of twins) expect(shared).toContainEqual([galaxy.gates[i]!.twin!, i]);
  });
});

describe('the canon worlds and the powers (atlas.ts, powers.ts)', () => {
  const { system: charted, worlds } = chart();
  const at = new Map(worlds.map((w) => [w.name, w.at]));
  it("puts them where the show says, each by the address the game gives it", () => {
    expect(worlds[0]).toEqual({ name: 'Earth', address: 'bZEjKc', at: placeOf(charted, EARTH) });
    const far = (a: string, b = 'Earth') => apart(at.get(a)!, at.get(b)!);
    expect(far('Abydos')).toBeCloseTo(301, 0);
    expect(far('Icarus planet')).toBeCloseTo(21, 0);
    expect(far('P4X-650')).toBeCloseTo(640, 0);
    expect(far('M4C-862')).toBeCloseTo(42_000, -1);
    expect(far('P3C-249', 'P5S-117')).toBeCloseTo(400, 0);
    const four = ["Osric's planet", 'Castiana', 'Sahal', 'Vagonbrei'];
    for (const a of four) for (const b of four) if (a < b) expect(Math.abs(far(a, b) - 1500)).toBeLessThan(3);
  });
  it('puts the worlds a power held in its space, some far off the plane', () => {
    for (const [name, place] of knownPlaces()) if (at.has(name)) expect(Math.hypot(at.get(name)![0] - place.at[0], at.get(name)![1] - place.at[1]), name).toBeLessThan(place.within ? 8000 : 5);
    const heights = worlds.map((w) => Math.abs(w.at[2]));
    expect(heights.filter((z) => z > 3000).length).toBeGreaterThan(8);
    expect(median(heights)).toBeLessThan(2000);
    // Up there an address covers more room, for as many stars.
    expect(areaWidth([-20_000, 0, 5000])).toBeGreaterThan(1.5 * areaWidth([-20_000, 0, 0]));
  });
  it("gives each power its space, era by era", () => {
    const holders = LORE_ERAS.map((_, era) => {
      const powers = powersIn(era, worlds);
      return (name: string) => holderAt(powers, at.get(name)![0], at.get(name)![1]);
    });
    expect(holders[0]!('Pangar')).toBe('ra');
    expect(holders[1]!('Cartego')).toBe('apophis');
    expect(holders[3]!('Dakara')).toBe('baal');
    expect(holders[4]!('Dakara')).toBe('jaffa');
    expect(holders[2]!('M4C-862')).not.toBe('ra');
    expect(holderAt(powersIn(1, worlds), 0, -51_000)).toBeNull();
    const map = territory(powersIn(1, worlds), 40, 104_000, GALAXY_RADIUS);
    expect(map).toHaveLength(1600);
    const held = map.filter((c) => c >= 0).length / (1600 * Math.PI * 0.25);
    expect(held).toBeGreaterThan(0.2);
    expect(held).toBeLessThan(0.9);
    expect(new Set(Object.values(POWER_COLOURS)).size).toBe(POWERS.length);
  });
});

describe('its view', () => {
  const size = { w: 800, h: 600 };
  it('shows Earth above the centre, and keeps what is under the pointer there, dragged or zoomed', () => {
    const [x, y] = onScreen(HOME, size)(SUN);
    expect(x).toBeCloseTo(400);
    expect(y).toBeLessThan(300);
    for (const view of [HOME, { ...HOME, turn: 40, tilt: 50 }, { ...HOME, turn: -70, tilt: 88, across: 20_000 }]) {
      const at = onScreen(view, size)(ABYDOS_PLACE);
      const dragged = onScreen(moved(view, size, 35, -20), size)(ABYDOS_PLACE);
      expect(dragged[0] - at[0]).toBeCloseTo(35);
      expect(dragged[1] - at[1]).toBeCloseTo(-20);
      const near = onScreen(zoomed(view, size, 0.2, at[0] - 400, at[1] - 300), size)(ABYDOS_PLACE);
      expect(near[0]).toBeCloseTo(at[0]);
      expect(near[1]).toBeCloseTo(at[1]);
    }
    expect(zoomed(HOME, size, 1e-9).across).toBe(20);
  });
});

describe('the measures', () => {
  const line: Vec3[] = [0, 100, 190, 600, 640].map((x) => [x, 0, 0]);
  it('counts hops within reach', () => {
    expect([...hops(line, 120)]).toEqual([0, 1, 2, -1, -1]);
    expect([...hops(line, 500)]).toEqual([0, 1, 1, 2, 2]);
    expect(hops([], 10)).toHaveLength(0);
  });
  it('finds the nearest, and how far the next ones are', () => {
    expect(nearest(line, line[2]!, 2, 2).map((n) => n.index)).toEqual([1, 0]);
    expect(nextGates(line)).toEqual([40, 40, 90, 90, 100]);
    // (One farther off than it first looks.)
    expect(nextGates([[0, 0, 0], [3000, 0, 0]])).toEqual([3000, 3000]);
    expect(new Boxes(line, 95).within([150, 0, 0]).sort()).toEqual([1, 2]);
  });
});
