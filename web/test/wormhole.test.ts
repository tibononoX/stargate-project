// The wormhole one travels through (src/lib/wormhole/; docs/WORMHOLE_PLAN.md): its tube follows the way the address draws through the galaxy, as stiff as a
// tube is; its trip lasts as long as the world there takes to load, never less, hardly more; nothing in it jumps, and its light never flickers. Half way, the stars
// that close in to a slit and the two bands that come with them, as the two clips measured have them.
import { describe, expect, it } from 'vitest';
import { chart } from '../src/lib/galaxy/atlas.ts';
import { fromLetters, wormholeWay, type Vec3 } from '../src/lib/galaxy/system.ts';
import { SLIT, holeAt, litAt, starAt } from '../src/lib/wormhole/slit.ts';
import { ARRIVAL, BANDS, ENTRY, FLASHES, MOUTH, Trip, WORMHOLE_DEFAULTS, bandsOf, seedOf, type TripView, type WormholeParams } from '../src/lib/wormhole/trip.ts';
import { HEIGHTS, PLACES, RINGS, aheadOf, cross, dot, less, placeAlong, ringAt, ringFar, ringsOf, straighten, swayAt, tunnelOf, unit, type Tunnel } from '../src/lib/wormhole/tunnel.ts';

const { system, worlds } = chart();
const world = (name: string) => worlds.find((w) => w.name === name)!;
const wayTo = (from: string, to: string) => wormholeWay(system, world(from).at, fromLetters(world(to).address)).way;
const DT = 1 / 60;
/** A trip's steps, the world there after `load` seconds (never: null), told how long it should still take as it goes; `each` at every step. */
function travel(trip: Trip, load: number | null, until: number, each: (trip: Trip) => void = () => {}) {
  while (trip.time < until && !trip.over) {
    if (load !== null) {
      if (trip.time >= load) trip.ready();
      else trip.expect(load - trip.time);
    }
    trip.step(DT);
    each(trip);
  }
  return trip;
}
const column = (of: Float32Array, i: number): Vec3 => [of[3 * i]!, of[3 * i + 1]!, of[3 * i + 2]!];
const angle = (a: Vec3, b: Vec3) => Math.atan2(Math.hypot(...cross(a, b)), dot(a, b));

describe('the tube', () => {
  const TIGHTEST = 15 / 90;
  const tubes: [string, Tunnel, Vec3[]][] = [['Earth', 'Chulak'], ['Chulak', 'Earth'], ['Earth', 'Abydos'], ['Abydos', 'Dakara'], ['Earth', 'Dakara']].map(([a, b]) => [`${a} to ${b}`, tunnelOf(wayTo(a!, b!), TIGHTEST), wayTo(a!, b!)]);

  it.each(tubes)('goes from one gate to the other, %s', (_, tube, way) => {
    const end = column(tube.at, PLACES);
    const [a, b] = [way[0]!, way.at(-1)!];
    const straight: Vec3 = [b[0] - a[0], b[1] - a[1], (b[2] - a[2]) * HEIGHTS];
    // (Its whole length 1, its two ends where the gates are from one another.)
    expect(angle(end, straight)).toBeLessThan(0.01);
    const long = Array.from({ length: PLACES }, (_, i) => Math.hypot(...less(column(tube.at, i + 1), column(tube.at, i)))).reduce((s, d) => s + d, 0);
    expect(long).toBeCloseTo(1, 3);
  });

  it.each(tubes)('never bends tighter than a tube bears, %s', (_, tube) => {
    expect(tube.sharpest).toBeGreaterThanOrEqual(TIGHTEST * 0.999);
    for (let i = 1; i < PLACES; i++) expect(angle(column(tube.goes, i), column(tube.goes, i + 1)) * PLACES).toBeLessThan((1 / TIGHTEST) * 1.05);
  });

  it.each(tubes)('has sides square to its way, that never turn round it by themselves, %s', (_, tube) => {
    for (let i = 0; i <= PLACES; i += 3) {
      const [goes, side, over] = [column(tube.goes, i), column(tube.side, i), column(tube.over, i)];
      for (const [a, b] of [[goes, side], [side, over], [goes, over]] as const) expect(Math.abs(dot(a, b))).toBeLessThan(2e-3);
      for (const v of [goes, side, over]) expect(Math.hypot(...v)).toBeCloseTo(1, 4);
    }
    // (Its side turns no more than its way does, from one place to the next.)
    for (let i = 0; i < PLACES; i++) expect(angle(column(tube.side, i), column(tube.side, i + 1))).toBeLessThanOrEqual(angle(column(tube.goes, i), column(tube.goes, i + 1)) + 2e-3);
  });

  it('keeps a wide bend as it is, and opens a sharp one', () => {
    // A quarter of a circle: its radius 2/pi of its length, wider than asked.
    const wide = Array.from({ length: 200 }, (_, i): Vec3 => [Math.sin((i / 199) * (Math.PI / 2)), 1 - Math.cos((i / 199) * (Math.PI / 2)), 0]);
    expect(tunnelOf(wide, TIGHTEST).sharpest).toBeCloseTo(2 / Math.PI, 1);
    // A corner: no tube turns so; this one does, as tightly as it may, the same way.
    const corner: Vec3[] = [[0, 0, 0], [1, 0, 0], [1, 1, 0]];
    const tube = tunnelOf(corner, TIGHTEST);
    expect(tube.sharpest).toBeGreaterThanOrEqual(TIGHTEST * 0.999);
    expect(tube.sharpest).toBeLessThan(TIGHTEST * 1.2);
    expect(angle(column(tube.goes, 0), [1, 0, 0])).toBeLessThan(0.25);
    expect(angle(column(tube.goes, PLACES), [0, 1, 0])).toBeLessThan(0.25);
  });

  it('goes straight on past its ends, sways no farther than told, and has its rings where its middle is', () => {
    const tube = tubes[0]![1];
    const [end, past] = [new Float64Array(12), new Float64Array(12)];
    placeAlong(tube, 1, end);
    placeAlong(tube, 1.25, past);
    for (let j = 0; j < 3; j++) expect(past[j]).toBeCloseTo(end[j]! + 0.25 * end[3 + j]!, 5);
    for (let along = 0; along < 400; along += 1.7) for (const off of swayAt({ far: 1.2, long: 44 }, along, 12345)) expect(Math.abs(off)).toBeLessThanOrEqual(1.2);
    const where = { u: 0.3, left: 60, gone: 25 };
    const rings = new Float32Array(4 * 3 * RINGS.many);
    ringsOf(tube, where, { far: 1.2, long: 44 }, 7, rings);
    for (const i of [0, 40, 150, 290]) {
      const at = aheadOf(tube, where, { far: 1.2, long: 44 }, 7, ringFar(i));
      for (let j = 0; j < 3; j++) expect(rings[4 * i + j]).toBeCloseTo(at[j]!, 3);
      expect(rings[4 * i + 3]).toBeCloseTo(ringFar(i), 3);
    }
    for (const i of [0, 3.5, 40, 298]) expect(ringAt(ringFar(i))).toBeCloseTo(i, 6);
  });

  it('is drawn straighter by as much as asked, its sides square to its way still', () => {
    const tube = tubes[0]![1];
    const where = { u: 0.4, left: 80, gone: 25 };
    const sway = { far: 1.2, long: 44 };
    const here = new Float64Array(12);
    placeAlong(tube, where.u, here);
    const [side, over] = [6, 9].map((o) => [here[o]!, here[o + 1]!, here[o + 2]!] as Vec3) as [Vec3, Vec3];
    const ahead = unit(aheadOf(tube, where, sway, 7, 7));
    const [asItIs, rings] = [new Float32Array(4 * 3 * RINGS.many), new Float32Array(4 * 3 * RINGS.many)];
    ringsOf(tube, where, sway, 7, asItIs);
    const aside = (r: Float32Array, i: number) => Math.hypot(...less([r[4 * i]!, r[4 * i + 1]!, r[4 * i + 2]!], ahead.map((c) => c * ringFar(i)) as unknown as Vec3));
    for (const much of [0, 0.8, 1]) {
      rings.set(asItIs);
      straighten(rings, ahead, side, over, much);
      if (much === 0) expect([...rings]).toEqual([...asItIs]);
      for (const i of [20, 100, 180]) {
        expect(aside(rings, i)).toBeCloseTo(aside(asItIs, i) * (1 - much), 3);
        const [s, o] = [1, 2].map((row) => [0, 1, 2].map((j) => rings[4 * (row * RINGS.many + i) + j]!) as unknown as Vec3) as [Vec3, Vec3];
        for (const v of [s, o]) expect(Math.hypot(...v)).toBeCloseTo(1, 4);
        if (much === 1) for (const [a, b] of [[s, o], [s, ahead], [o, ahead]] as const) expect(Math.abs(dot(a, b))).toBeLessThan(0.05);
      }
    }
  });
});

describe('the stars that close in to a slit', () => {
  it('leave a hole as the films have it: round at first, then squeezed flat, its width kept, its height gone', () => {
    // Half its height, half heights of the view, s after the first star: measured on "Stargate" (1994) and on "Children of the Gods", the same.
    for (const [t, high] of [[1.17, 0.9], [1.5, 0.7], [1.84, 0.49], [2.17, 0.39], [2.5, 0.29], [2.84, 0.2], [3.17, 0.12]] as const) expect(Math.abs(holeAt(t).high / high - 1), `${t} s`).toBeLessThan(0.15);
    // (And its width, its ends run out a little farther than what is seen of them, under the stars there.)
    for (const [t, wide] of [[0.5, 1.75], [0.83, 1.42], [1.17, 1.06], [1.5, 0.86], [2.3, 0.82], [2.55, 0.95], [2.8, 1.13]] as const) {
      expect(holeAt(t).wide / wide, `${t} s`).toBeGreaterThan(0.9);
      expect(holeAt(t).wide / wide, `${t} s`).toBeLessThan(1.45);
    }
    // Nothing of it in the widest window at first, hardly anything of it left at the end.
    expect(Math.min(holeAt(0).wide, holeAt(0).high)).toBeGreaterThan(Math.hypot(21 / 9, 1));
    expect(holeAt(SLIT.lit).high).toBeLessThan(0.1);
    let was = holeAt(0);
    for (let t = 0.05; t <= SLIT.lit; t += 0.05) {
      const now = holeAt(t);
      expect(now.high, `${t} s`).toBeLessThan(was.high);
      expect(now.wide / now.high, `${t} s`).toBeGreaterThan(t < 0.6 ? 0.8 : (was.wide / was.high) * 0.99);
      was = now;
    }
    expect(holeAt(1).wide / holeAt(1).high).toBeLessThan(1.3);
    expect(holeAt(2.8).wide / holeAt(2.8).high).toBeGreaterThan(5);
  });

  it('each fly on inward from where they are lit, stop, then fall back past the eye', () => {
    for (const lit of [0.3, 1.2, 2, 2.8])
      for (const turn of [0, 0.7, Math.PI / 2, 4]) {
        const off = (t: number) => {
          const s = starAt(lit, turn, t);
          return s ? Math.hypot(s.x, s.y) : null;
        };
        expect(starAt(lit, turn, lit - 0.01)).toBeNull();
        const here = starAt(lit, turn, lit)!;
        expect(here.deep).toBe(1);
        expect(Math.abs(here.x)).toBeCloseTo(holeAt(lit).wide * Math.abs(Math.cos(turn)), 6);
        // (On its way in for a third of a second, the sooner outward the more the hole is stretched that way.)
        if (lit < 2 || turn === Math.PI / 2) expect(off(lit + 0.2)!).toBeLessThan(off(lit)!);
        expect(off(lit + 1.2)!).toBeGreaterThan(1.2 * off(lit)!);
        expect(starAt(lit, turn, lit + 2)).toBeNull();
      }
    // Those at its two ends leave by the sides, hardly up or down.
    const [a, b] = [starAt(2.5, 0.3, 2.5)!, starAt(2.5, 0.3, 3.6)!];
    expect(b.x - a.x).toBeGreaterThan(1);
    expect(Math.abs(b.y)).toBeLessThan(0.25);
  });

  it('are lit one after the other, as many a second for long, then fewer and fewer', () => {
    expect(litAt(0)).toBe(0);
    expect(litAt(1)).toBeCloseTo(SLIT.lit, 6);
    const rate = (at: number) => 0.002 / (litAt(at + 0.001) - litAt(at - 0.001));
    for (let s = 0.02; s < 0.99; s += 0.02) expect(litAt(s)).toBeGreaterThan(litAt(s - 0.02));
    expect(rate(0.1)).toBeCloseTo(rate(0.7), 3);
    expect(rate(0.98)).toBeLessThan(0.5 * rate(0.7));
  });
});

describe('the trip', () => {
  const way = wayTo('Earth', 'Chulak');
  const seed = seedOf(world('Earth').address, world('Chulak').address);
  const trip = (expected = 8, params: WormholeParams = WORMHOLE_DEFAULTS, calm = false) => new Trip(way, seed, expected, params, calm);

  it('never ends before the world is there, however long that takes', () => {
    const waits = travel(trip(), null, 100, (t) => {
      expect(t.state).toBe('going');
      expect(t.left).toBeGreaterThan(ARRIVAL.from);
    });
    expect(waits.arrivesIn).toBeNull();
    // (No light at its end meanwhile; then it is seen more and more, and wholly before all is white.)
    expect(waits.view()).toMatchObject({ light: 0, seen: 0, flood: 0 });
    const seen: number[] = [];
    travel(trip(), 5, 60, (t) => {
      const v = t.view();
      if (t.state === 'going' && v.light > 0) seen.push(v.light * v.seen);
    });
    expect(seen[0]).toBeLessThan(0.1);
    expect(seen.at(-1)).toBeGreaterThan(0.95);
    // (Nor, told it takes 30 s, does its end come near before that.)
    travel(trip(), 30, 29, (t) => expect(t.left).toBeGreaterThan(ARRIVAL.from));
  });

  it.each([0, 3, 8, 20, 45])('ends a few seconds after it is there (%i s)', (load) => {
    const t = travel(trip(), load, 120);
    expect(t.over).toBe(true);
    const least = Math.max(ENTRY.turnsTo + WORMHOLE_DEFAULTS.least, load + ARRIVAL.comes);
    expect(t.whiteAt).toBeGreaterThan(least - 0.5);
    expect(t.whiteAt).toBeLessThan(least + 1.5);
    // (Its end comes all the same when told of nothing: the world that says only that it is there.)
    const silent = trip();
    while (!silent.over && silent.time < 120) {
      if (silent.time >= load) silent.ready();
      silent.step(DT);
    }
    expect(silent.whiteAt).toBeLessThan(least + 3);
  });

  it('is as long as it is thought to be: the way ahead drawn longer or shorter, all of it gone by at the end', () => {
    for (const load of [2, 8, 30]) {
      const t = travel(trip(), load, 120);
      expect(t.along, `${load} s`).toBeGreaterThan(0.93);
    }
  });

  it('opens on the dark, the stars close in, then a band of cloud above and one below, then it is whole again; and all that again while the world is not there', () => {
    const p = WORMHOLE_DEFAULTS;
    const seen: string[] = [];
    let was: TripView | null = null;
    travel(trip(60), 60, 40, (t) => {
      const v = t.view();
      const now = v.slit >= 0 && v.slit < SLIT.bands ? 'stars' : v.open > 0.99 ? 'bands' : v.open > 0 ? 'closes' : v.edge < 60 ? 'mouth' : 'tunnel';
      if (now !== seen.at(-1)) seen.push(now);
      // (Its mouth comes as its wall does; nothing of the wall is left round the stars; the bands come from overhead on.)
      if (was && now === 'mouth' && was.edge < 26) expect(was.edge - v.edge).toBeCloseTo(p.speed * DT, 3);
      if (now === 'stars' && v.slit > (MOUTH.goes + 2 * DT) * p.slitPace) expect(v.edge).toBeLessThanOrEqual(RINGS.from);
      if (was && now === 'bands') expect(v.edge).toBeGreaterThanOrEqual(was.edge);
      if (now === 'tunnel') expect([v.slit, v.open, v.rim, ...v.flat]).toEqual([-1, 0, v.rim, 1, 1]);
      was = v;
    });
    const once = ['tunnel', 'mouth', 'stars', 'bands', 'closes'];
    expect(seen.slice(0, 11)).toEqual([...once, ...once, 'tunnel']);
    // (None for who doesn't want them, at once or at all.)
    travel(trip(20, { ...p, slitAt: 0 }), 20, 60, (t) => expect(t.view()).toMatchObject({ slit: -1, open: 0, rim: 0 }));
  });

  it.each([0, 4, 7.5, 9, 14, 26, 27, 33, 60])('never cuts them short, nor waits for them but the first time (%i s)', (load) => {
    const t = trip(load);
    let last: TripView | null = null;
    travel(t, load, 120, (t) => {
      if (t.state === 'going' && t.left < 2) last = t.view();
    });
    // Either the tunnel whole round one at the end, or the bands, there for two seconds at least, the light coming between them.
    const v = last! as TripView;
    expect(v.slit === -1 || v.slit > SLIT.bands + 1.5, `${v.slit}`).toBe(true);
    expect([0, 1]).toContain(v.open);
    expect(v.light).toBe(1);
    expect(v.seen).toBeGreaterThan(0.9);
    expect(v.end[2]).toBeGreaterThan(0.8);
    expect(Math.hypot(v.end[0], v.end[1])).toBeLessThan(0.6);
    expect(t.whiteAt).toBeLessThan(Math.max(ENTRY.turnsTo + WORMHOLE_DEFAULTS.least, load + ARRIVAL.comes) + 1.5);
  });

  it('jumps nowhere: the eye turns, the tube and its end go by, smoothly', () => {
    let was: { eye: Vec3; left: number; far: Vec3 } | null = null;
    travel(trip(), 14, 60, (t) => {
      const v = t.view();
      const now = { eye: column(v.eye, 2), left: t.left, far: [v.rings[4 * 200]!, v.rings[4 * 200 + 1]!, v.rings[4 * 200 + 2]!] as Vec3 };
      if (was) {
        // (Two radians a second as it turns into the tunnel, one in its bends.)
        expect(angle(was.eye, now.eye), `the eye at ${t.time}`).toBeLessThan(2.2 * DT);
        expect(Math.abs(now.left - was.left), `its end at ${t.time}`).toBeLessThan(3);
        expect(Math.hypot(...less(now.far, was.far)), `the tube at ${t.time}`).toBeLessThan(3);
      }
      was = now;
    });
  });

  it('shows the world there only once it is all white, then lets it through', () => {
    let white = false;
    travel(trip(), 6, 60, (t) => {
      const v = t.view();
      if (t.state === 'going') expect(v.there).toBe(1);
      if (t.state !== 'going') {
        expect(v.white).toBe(1);
        white = true;
      }
      if (t.state === 'white') expect(v.there).toBe(1);
    });
    expect(white).toBe(true);
  });

  it('is all white from its first picture, and shows nothing that stands still: as the white goes, the last view is coming up and breaking up already', () => {
    // (The owner, 2026-12-12: "the effect should appear immediately, right now we can see the screen freeze then the effect kicks in".)
    const t = trip();
    expect(t.view().white).toBe(1);
    let was = { smear: 0, closer: 0 };
    travel(t, null, ENTRY.gone, (t) => {
      const v = t.view();
      if (v.white > 0.98) return;
      expect(v.smear, `at ${t.time}`).toBeGreaterThan(0.15);
      expect(v.closer, `at ${t.time}`).toBeGreaterThan(was.closer);
      if (t.time < ENTRY.drawn) expect(v.smear, `at ${t.time}`).toBeGreaterThan(was.smear);
      was = v;
    });
    expect(ENTRY.back).toBeLessThanOrEqual(0.5);
    // (All broken up by the time nothing of the white is left but a second: the tunnel is there two seconds in.)
    expect(ENTRY.turnsTo).toBeLessThanOrEqual(2.1);
  });

  it('knows when it turns white as soon as the world is there, and which way its tunnel goes off: what is heard of it goes by these', () => {
    for (const load of [2, 6, 8, 17.3]) {
      let said: number | null = null;
      const trip = new Trip(wayTo('Earth', 'Chulak'), 5, 8);
      travel(trip, load, 60, (t) => {
        if (said === null) expect(t.whiteFrom === null).toBe(t.readyAt === null);
        said ??= t.whiteFrom;
        t.view();
        expect(Math.abs(t.leans)).toBeLessThanOrEqual(1 + 1e-9);
      });
      // (Told 2.6 s ahead, it is right within a few pictures; then it is what it was.)
      expect(Math.abs(trip.whiteAt! - said!)).toBeLessThan(0.08);
      expect(trip.whiteFrom).toBe(trip.whiteAt);
    }
    // (One looks at its wall first, the tunnel to one's right; then into it.)
    const trip = new Trip(wayTo('Earth', 'Chulak'), 5, 8);
    trip.view();
    expect(trip.leans).toBeGreaterThan(0.8);
    travel(trip, null, ENTRY.turnsTo + 0.1, (t) => void t.view());
    expect(Math.abs(trip.leans)).toBeLessThan(0.6);
  });

  it('is worked out in a few milliseconds, or the step into the gate would be held up', () => {
    const before = performance.now();
    for (const [a, b] of [['Earth', 'Abydos'], ['Abydos', 'Dakara'], ['Chulak', 'Earth'], ['Earth', 'Chulak']] as const) new Trip(wayTo(a, b), 1, 8);
    // (Some 5 ms each; 300 to 800 before its tube was eased by its waves.)
    expect((performance.now() - before) / 4).toBeLessThan(80);
  });

  it('is the same for the same address, another the other way round', () => {
    const [a, b] = [trip(), trip()].map((t) => travel(t, 9, 8).view()) as [TripView, TripView];
    expect([...a.bands]).toEqual([...b.bands]);
    expect([...a.eye]).toEqual([...b.eye]);
    expect(seedOf('abcdef', 'ghijkl')).not.toBe(seedOf('ghijkl', 'abcdef'));
    expect(seedOf('abcdef', 'ghijkl')).toBe(seedOf('abcdef', 'ghijkl'));
  });

  it('never lights the whole view more often than it may, whatever its numbers', () => {
    expect(FLASHES).toBeLessThanOrEqual(2);
    for (const params of [WORMHOLE_DEFAULTS, { ...WORMHOLE_DEFAULTS, apartLeast: 0, apartMost: 0 }])
      for (const s of [1, seed, 4_000_000_000]) {
        const bands = bandsOf(params, s, 120);
        expect(bands.length).toBeGreaterThan(50);
        for (let i = 1; i < bands.length; i++) expect(bands[i]!.at - bands[i - 1]!.at).toBeGreaterThanOrEqual(1 / FLASHES - 1e-9);
        // (Some come at one, some overtake; never more at once than are drawn.)
        expect(new Set(bands.map((b) => Math.sign(b.goes))).size).toBe(2);
      }
    const t = travel(trip(), 9, 8);
    expect(t.view().bands).toHaveLength(3 * BANDS);
    // Nor with the tunnel's mouth, as bright a ring going by as the stars come.
    const mouth = WORMHOLE_DEFAULTS.slitAt + MOUTH.goes;
    travel(trip(30), 30, mouth + 0.4, (t) => {
      const v = t.view();
      if (Math.abs(t.time - mouth) < 0.6 / FLASHES) for (let k = 0; k < BANDS; k++) if (v.bands[3 * k + 2]! > 0) expect(Math.abs(v.bands[3 * k]!), `at ${t.time}`).toBeGreaterThan(1);
    });
  });

  it('is calm for who asks for less motion: no band of light, no stars closing in, no streaks, no turn, slower', () => {
    const [calm, full] = [trip(8, WORMHOLE_DEFAULTS, true), trip()];
    travel(calm, 8, 60, (t) => {
      const v = t.view();
      expect(Math.max(...v.bands)).toBe(0);
      expect([v.streaks, v.picture, v.smear, v.turned]).toEqual([0, 0, 0, 0]);
      expect([v.slit, v.open, v.rim, v.night]).toEqual([-1, 0, 0, 1]);
    });
    expect(calm.over).toBe(true);
    expect(travel(trip(8, WORMHOLE_DEFAULTS, true), 8, 8).gone).toBeLessThan(0.5 * travel(full, 8, 8).gone);
  });
});
