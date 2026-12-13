// The experimental character (docs/CHARACTER_PLAN.md): the ground he walks on and its perspective, how he moves, what the
// player asks of him, the gate he walks through (his body: characterBody.test.ts).
import { readFileSync } from 'node:fs';
import { planetEnvironment, type Environment, type GateState } from '@stargate/shared';
import { describe, expect, it, vi } from 'vitest';
import { RAISED } from '../src/lib/gate3d/layout.ts';
import { characterGate, comingOut, crossedOf, entryOf, intoItsBack, onDisc, stillHeld } from '../src/lib/character/crossing.ts';
import { FARTHEST, OPENING, RING_BACK, RING_FRONT, RING_SIDE, THROUGH, boundless, carriedAt, ceilingAt, gradeAt, groundOf, isBehind, onScreen, scaleAt, seen, sidesAt, standAt, steepAt, surfaceAt, RADIUS, TALL, type Ground } from '../src/lib/character/ground.ts';
import { MOVES, RUN, SPRINT, STILL, WALK, moved, settled, standing, turnTo, type Input, type Mover, type Way } from '../src/lib/character/moves.ts';
import { Controls, fromKeys, fromPad, isGamepad, isHis, stillWalks, strongest, takesLetters, takesSpace, type Pad } from '../src/lib/character/controls.ts';
import { BOOK_KEY, TORCH_KEY, USE_KEY, canUse, keyName, keysKept } from '../src/lib/character/useKey.ts';
import { buildMount, GROUND_LINE, PLATFORM, RING_BOTTOM, type GateBox } from '../src/lib/mount.ts';
import { BASE, RAMP, deckAt } from '../src/lib/sgcRamp.ts';
import { groundEdge } from '../src/lib/terrain.ts';

const SCREENS = {
  '1080p': { view: { width: 1920, height: 950 }, gate: { cx: 960, top: 57, size: 650 } },
  '1440p': { view: { width: 2518, height: 1298 }, gate: { cx: 1259, top: 78, size: 650 } },
  laptop: { view: { width: 1366, height: 650 }, gate: { cx: 683, top: 39, size: 650 } },
  phone: { view: { width: 390, height: 780 }, gate: { cx: 195, top: 39, size: 390 } },
} satisfies Record<string, { view: { width: number; height: number }; gate: GateBox }>;
type Screen = keyof typeof SCREENS;

const colors = { front: '#8a7a5a', mid: '#7a6a4a', sky: '#87ceeb' };
function world(screen: Screen, mount: 'ramp' | 'buried', seed = 1234): { ground: Ground; edge: [number, number][]; cut: number } {
  const { view, gate } = SCREENS[screen];
  const environment: Environment = { ...planetEnvironment({ seed, colors }), mount };
  const width = Math.max(1920, view.width);
  const height = Math.max(1080, view.height);
  const built = buildMount({ seed, environment, gate, width, height, viewportWidth: view.width, viewportHeight: view.height });
  const land = groundEdge(seed, view.width).map((p): [number, number] => [(p.x / 100) * width, (p.y / 100) * height]);
  return { ground: groundOf({ gate, footing: mount, view, edge: built.puddles.edge, land }), edge: built.puddles.edge, cut: built.cut };
}
const floor = (screen: Screen) => groundOf({ ...SCREENS[screen], footing: 'floor' });
const earth = (screen: Screen) => groundOf({ ...SCREENS[screen], footing: 'sgc' });
/** Every ground of a screen that shows some (a whole ring's foot is past the bottom of a low window). */
const grounds = (screen: Screen) => [world(screen, 'ramp').ground, world(screen, 'buried').ground, earth(screen), ...(screen === 'laptop' ? [] : [floor(screen)])];
const go = (x: number, z: number, run = false): Input => ({ ...STILL, x, z, pace: run ? 'run' : 'walk' });
/** Him after `seconds` of the same order, a beat of 60 at a time. */
function after(m: Mover, input: Input, g: Ground, seconds: number, gravity = 1) {
  for (let t = 0; t < seconds - 1e-9; t += 1 / 60) m = moved(m, input, g, 1 / 60, gravity);
  return m;
}

describe('the ground he walks on', () => {
  it('is measured by the gate: the ring 6.7 m across, a man of 1.80 m beside it 27 % of it', () => {
    const { ground } = world('1080p', 'buried');
    const [left, right] = [-3.35, 3.35].map((x) => seen(ground.eye, { x, y: 0, z: 0 }).x);
    expect(right! - left!).toBeCloseTo((756 / 800) * 650, 6);
    const tall = seen(ground.eye, { x: 0, y: 0, z: 0 }).y - seen(ground.eye, { x: 0, y: 1.8, z: 0 }).y;
    expect(tall / ((756 / 800) * 650)).toBeCloseTo(1.8 / 6.7, 6);
  });

  it('meets the ring where the scene draws it: the landing, the buried ground, Earth\'s ramp, the foot of a whole ring', () => {
    for (const screen of Object.keys(SCREENS) as Screen[]) {
      const { gate } = SCREENS[screen];
      const cut = gate.top + GROUND_LINE * gate.size;
      expect(seen(world(screen, 'ramp').ground.eye, { x: 0, y: PLATFORM.height, z: 0 }).y).toBeCloseTo(cut, 6);
      expect(seen(world(screen, 'buried').ground.eye, { x: 0, y: 0, z: 0 }).y).toBeCloseTo(cut, 6);
      expect(seen(earth(screen).eye, { x: 0, y: RAMP.top, z: 0 }).y).toBeCloseTo(cut, 6);
      // (Earth's ring rests on the floor the ramp goes down to.)
      expect(seen(earth(screen).eye, { x: 0, y: 0, z: 0 }).y).toBeCloseTo(gate.top + RING_BOTTOM * gate.size, 0);
      expect(seen(floor(screen).eye, { x: 0, y: 0, z: 0 }).y).toBeCloseTo(gate.top + RING_BOTTOM * gate.size, 6);
    }
  });

  it('gets nearer down the screen: he grows with it, everywhere', () => {
    for (const mount of ['ramp', 'buried'] as const)
      for (const seed of [1, 7, 1234, 98765]) {
        const { ground: g } = world('1440p', mount, seed);
        for (const x of [-9, -5, 0, 5, 9]) {
          let y = -Infinity;
          for (let z = mount === 'ramp' ? 3.5 : 0.3; z < 9.5; z += 0.1) {
            const at = seen(g.eye, { x, y: g.earth(x, z), z }).y;
            expect(at).toBeGreaterThan(y);
            y = at;
          }
        }
        expect(scaleAt(g.eye, 6)).toBeCloseTo(2 * scaleAt(g.eye, 0), 6);
      }
  });

  it('follows the edge the scene draws: his feet never over what lies behind the ground', () => {
    for (const mount of ['ramp', 'buried'] as const)
      for (const seed of [1, 7, 1234, 98765]) {
        const { ground: g, edge } = world('1440p', mount, seed);
        const line = mount === 'ramp' ? PLATFORM.landing : 0;
        for (let x = -10; x <= 10; x += 0.5) {
          const at = seen(g.eye, { x, y: g.earth(x, line), z: line });
          const near = edge.reduce((a, b) => (Math.abs(b[0] - at.x) < Math.abs(a[0] - at.x) ? b : a));
          expect(Math.abs(at.y - 3 - near[1])).toBeLessThan(6);
        }
      }
  });

  it('keeps him on the screen, from its sides to its bottom', () => {
    const { ground: g } = world('1080p', 'buried');
    const [left, right] = sidesAt(g, 5);
    expect(seen(g.eye, { x: left, y: 0, z: 5 }).x).toBeGreaterThan(0);
    expect(seen(g.eye, { x: right, y: 0, z: 5 }).x).toBeLessThan(1920);
    for (const screen of Object.keys(SCREENS) as Screen[])
      for (const ground of grounds(screen)) {
        const p = standAt(ground, 1, 99);
        expect(onScreen(ground, p)).toBe(true);
        expect(p.y).toBeCloseTo(surfaceAt(ground, p.x, p.z), 6);
      }
  });

  it('stands him by the ring when even its foot is off the screen', () => {
    const g = floor('laptop');
    const m = after(standing(standAt(g, 1, 5)), go(1, 1), g, 2);
    expect(m.z).toBeCloseTo(0.3, 6);
    expect(m.x).toBeGreaterThan(2);
  });

  it('stands him up in front of the gate when the ground beside it is under the bottom of the window', () => {
    const g = earth('laptop');
    const p = standAt(g, 3, 5);
    expect(onScreen(g, p)).toBe(true);
    expect(p.x).toBe(0);
    expect(p.y).toBeGreaterThan(0.7);
    // Nor does he leave a landing by an edge whose foot is there.
    const { ground: platform } = world('laptop', 'ramp');
    for (const input of [go(0, 1, true), go(1, 0.4, true)]) expect(onScreen(platform, after(standing(standAt(platform, 3, 0.6)), input, platform, 3))).toBe(true);
  });

  it('knows the slope underfoot, and the line the steps follow without a jump', () => {
    const { ground: g } = world('1080p', 'ramp');
    const sgc = earth('1080p');
    expect(gradeAt(sgc, 0, 3)[1]).toBeCloseTo((RAMP.rise * 3 - RAMP.top) / RAMP.length, 2);
    expect(gradeAt(sgc, 3, 3)).toEqual([0, 0]);
    expect(gradeAt(g, 0, 1)).toEqual([0, 0]);
    const down = { x: 0, z: 1 };
    expect([steepAt(g, 0, 2.2, surfaceAt(g, 0, 2.2), down), steepAt(g, 0, 1, surfaceAt(g, 0, 1), down), steepAt(sgc, 0, 3, deckAt(3), down)]).toEqual([1, 0, 0]);
    for (const ground of [g, sgc]) {
      const line = (z: number) => carriedAt(ground, 0, z, surfaceAt(ground, 0, z), { x: 0, z: 1 });
      let was = line(0.5);
      for (let z = 0.5; z < 7.8; z += 0.01) {
        const y = line(z);
        // (A step is 17 or 21 cm.)
        expect(Math.abs(y - was)).toBeLessThan(0.06);
        was = y;
      }
    }
  });
});

describe('his moves', () => {
  const { ground: plain } = world('1440p', 'buried');
  const { ground: ramp } = world('1440p', 'ramp');
  const sgc = earth('1440p');

  it('walks and runs the way he is asked, as far each way as diagonally, and stops', () => {
    for (const [input, speed] of [[go(1, 0), WALK], [go(0, 1), WALK], [go(Math.SQRT1_2, Math.SQRT1_2), WALK], [go(-1, 0, true), RUN], [{ ...go(0, 1), pace: 'sprint' }, SPRINT], [go(0.5, 0), WALK / 2]] as const) {
      const m = after(standing(standAt(plain, 0, 3)), input, plain, 0.8);
      expect(Math.hypot(m.vx, m.vz)).toBeCloseTo(speed, 2);
      expect(Math.abs(turnTo(m.facing, Math.atan2(input.x, input.z)))).toBeLessThan(0.05);
      const still = after(m, STILL, plain, 0.6);
      expect(Math.hypot(still.vx, still.vz)).toBe(0);
    }
  });

  it('moves the same whatever the frame rate', () => {
    const start = standing(standAt(plain, 0, 3));
    const run = (fps: number) => {
      let m = start;
      for (let i = 0; i < fps; i++) m = moved(m, go(1, 0, true), plain, 1 / fps);
      return m;
    };
    for (const fps of [30, 45, 144]) expect(Math.abs(run(fps).x - run(60).x)).toBeLessThan(0.05);
  });

  it('is stopped by the gate, the sides and the bottom of the screen, and stands there', () => {
    for (const g of [plain, ramp, earth('1080p'), floor('1080p')])
      for (const input of [go(0, -1, true), go(0, 1, true), go(1, 0, true), go(-1, 0, true)]) {
        const m = after(standing(standAt(g, 5, 5)), input, g, 8);
        // (Beside the ring he goes on behind it, where there is ground: below.)
        expect(m.z).toBeGreaterThanOrEqual(Math.max(FARTHEST, Math.min(0.3, g.drawn(m.x))) - 1e-6);
        expect(onScreen(g, m)).toBe(true);
        const [left, right] = sidesAt(g, m.z);
        expect(m.x).toBeGreaterThanOrEqual(left - 1e-6);
        expect(m.x).toBeLessThanOrEqual(right + 1e-6);
        expect(Math.hypot(m.vx, m.vz)).toBeLessThan(0.05);
      }
  });

  it('climbs the steps to the landing, slower than he walks, and comes back down', () => {
    const start = standing(standAt(ramp, 0, 4));
    let m = start;
    let t = 0;
    let top = 0;
    while (m.y < PLATFORM.height - 0.001 && t < 5) {
      m = moved(m, go(0, -1), ramp, 1 / 60);
      top = Math.max(top, m.y > 0.4 && m.y < 0.8 ? -m.vz : 0);
      t += 1 / 60;
      expect(m.grounded).toBe(true);
    }
    expect(m.y).toBeCloseTo(PLATFORM.height, 6);
    expect(top).toBeLessThan(WALK * 0.7);
    m = after(m, go(0, -1), ramp, 2);
    expect(m.z).toBeCloseTo(0.3, 2);
    m = after(m, go(0, 1), ramp, 5);
    expect(m.y).toBeLessThan(0.05);
    expect(m.z).toBeGreaterThan(3.4);
  });

  it('does not walk through the platform, its walls, or up its face', () => {
    const face = after(standing(standAt(ramp, 3, 4)), go(0, -1, true), ramp, 3);
    expect(face.y).toBeLessThan(0.1);
    expect(face.z).toBeGreaterThan(PLATFORM.landing + 0.15);
    const wall = after(standing(standAt(ramp, 3, 2.6)), go(-1, 0, true), ramp, 3);
    expect(wall.x).toBeGreaterThan(2.35 + 0.15);
    const beside = after(standing(standAt(ramp, 5, 1.2)), go(-1, 0, true), ramp, 3);
    expect(beside.x).toBeGreaterThan(PLATFORM.width / 2 + 0.15);
  });

  it('climbs the SGC\'s ramp between its rails, which stop him, as what holds the gate does', () => {
    let m = standing(standAt(sgc, 0, 7.6));
    expect(m.y).toBe(0);
    for (let t = 0; t < 7; t += 1 / 60) {
      m = moved(m, go(0, -1), sgc, 1 / 60);
      expect(m.grounded).toBe(true);
    }
    expect(m.z).toBeCloseTo(0.3, 2);
    expect(m.y).toBeCloseTo(deckAt(0.3), 6);
    for (const way of [-1, 1]) {
      const rail = after({ ...m, ...{ z: 3, y: deckAt(3) } }, go(way, 0, true), sgc, 1.5);
      expect(Math.abs(rail.x)).toBeCloseTo(RAMP.clear - RADIUS, 2);
      expect(rail.y).toBeCloseTo(deckAt(3), 2);
    }
    // From the floor beside it, neither up its side nor through the base of the clamps' posts.
    const side = after(standing(standAt(sgc, 3, 4)), go(-1, 0, true), sgc, 2);
    expect(side.x).toBeCloseTo(RAMP.half + RADIUS, 2);
    expect(side.y).toBe(0);
    const base = after(standing(standAt(sgc, 4, 3)), go(0, -1, true), sgc, 2);
    expect(base.z).toBeCloseTo(BASE.near + RADIUS, 2);
  });

  it('drops off the landing, sooner the heavier the world, clear of its face', () => {
    const edge = after(standing(standAt(ramp, 3, 0.8)), go(0, -1), ramp, 0.5);
    expect(edge.y).toBeCloseTo(PLATFORM.height, 6);
    const fall = (gravity: number) => {
      let m = edge;
      let air = 0;
      for (let i = 0; i < 600; i++) {
        m = moved(m, go(0, 1), ramp, 1 / 60, gravity);
        if (!m.grounded) air += 1 / 60;
      }
      expect(m.grounded).toBe(true);
      expect(m.y).toBeLessThan(0.05);
      return air;
    };
    expect(fall(1)).toBeCloseTo(Math.sqrt((2 * PLATFORM.height) / 9.81), 1);
    expect(fall(0.4)).toBeGreaterThan(fall(1) * 1.4);
    expect(fall(2)).toBeLessThan(fall(1) * 0.8);
  });

  /** A jump held for `held` s: how high he goes, how long he is off the ground, where he comes down. */
  const jump = (g: Ground, from: Mover, input: Input, held: number, gravity = 1) => {
    let m = from;
    let top = 0;
    let air = 0;
    for (let t = 0; t < 6; t += 1 / 60) {
      m = moved(m, { ...input, jump: t < held }, g, 1 / 60, gravity);
      top = Math.max(top, m.y - from.y);
      if (m.grounded && t > 0.1) break;
      air += 1 / 60;
    }
    return { top, air, m };
  };

  it('jumps 1.1 m on Earth, higher where he weighs less, less high if let go at once', () => {
    const start = standing(standAt(plain, 0, 4));
    const full = jump(plain, start, STILL, 2);
    expect(full.top).toBeGreaterThan(1.05);
    expect(full.top).toBeLessThan(1.15);
    // (His knees bend first.)
    expect(full.air - MOVES.wind).toBeCloseTo(0.94, 1);
    expect(jump(plain, start, STILL, 3, 0.4).top).toBeCloseTo(2.75, 1);
    expect(jump(plain, start, STILL, 2, 2).top).toBeLessThan(0.6);
    const tap = jump(plain, start, STILL, 0.03);
    expect(tap.top).toBeGreaterThan(0.35);
    expect(tap.top).toBeLessThan(0.6);
    expect(full.m.y).toBeCloseTo(surfaceAt(plain, full.m.x, full.m.z), 6);
    // Held, he doesn't jump again by himself.
    let m = full.m;
    for (let t = 0; t < 1; t += 1 / 60) m = moved(m, { ...STILL, jump: true }, plain, 1 / 60);
    expect(m.grounded).toBe(true);
  });

  it('jumps as high whatever the frame rate', () => {
    const top = (fps: number) => {
      let m = standing(standAt(plain, 0, 4));
      let y = 0;
      for (let i = 0; i < fps; i++) {
        m = moved(m, { ...STILL, jump: true }, plain, 1 / fps);
        y = Math.max(y, m.y);
      }
      return y;
    };
    for (const fps of [30, 45, 144]) expect(Math.abs(top(fps) - top(60))).toBeLessThan(0.03);
  });

  it('takes a jump asked for just before he lands, or just after an edge', () => {
    const tall = jump(plain, standing(standAt(plain, 0, 4)), STILL, 0.2);
    // Pressed again 5 hundredths of a second before he comes down.
    let m = standing(standAt(plain, 0, 4));
    let jumps = 0;
    let was = true;
    for (let t = 0; t < 1.5; t += 1 / 60) {
      m = moved(m, { ...STILL, jump: t < 0.2 || (t > tall.air - 0.06 && t < tall.air + 0.1) }, plain, 1 / 60);
      if (was && !m.grounded) jumps++;
      was = m.grounded;
    }
    expect(jumps).toBe(2);
    // Off the landing's edge at a walk, then Space.
    m = after(standing(standAt(ramp, 3, 1)), go(0, 1), ramp, 0.2);
    while (m.grounded) m = moved(m, go(0, 1), ramp, 1 / 60);
    const left = m.y;
    m = moved(moved(m, go(0, 1), ramp, 1 / 60), { ...go(0, 1), jump: true }, ramp, 1 / 60);
    expect(m.vy).toBeGreaterThan(4);
    for (let t = 0; t < 0.3; t += 1 / 60) m = moved(m, { ...go(0, 1), jump: true }, ramp, 1 / 60);
    expect(m.y).toBeGreaterThan(left + 0.5);
  });

  it('jumps onto the platform from the ground, not through its side', () => {
    // Beside the steps, up its face: he needs a full jump.
    const foot = after(standing(standAt(ramp, 3, 3)), go(0, -1), ramp, 2);
    expect(foot.y).toBeLessThan(0.1);
    const up = jump(ramp, foot, go(0, -1), 2);
    expect(up.m.y).toBeCloseTo(PLATFORM.height, 6);
    expect(up.m.z).toBeLessThan(PLATFORM.landing);
    // (Or a tap: his hands do the rest.)
    const tap = moved(foot, { ...go(0, -1), jump: true }, ramp, 1 / 60);
    expect(tap.act).toMatchObject({ kind: 'mantle', rail: 0 });
    const short = jump(ramp, foot, go(0, -1, true), 0.02);
    expect(short.m.y).toBeCloseTo(PLATFORM.height, 6);
  });

  it('vaults the SGC\'s handrail, and lands on the floor beside the ramp', () => {
    const deck = after(standing(standAt(sgc, 0.9, 4)), go(1, 0), sgc, 0.6);
    expect(deck.x).toBeCloseTo(RAMP.clear - RADIUS, 2);
    let m = deck;
    for (let t = 0; t < 2; t += 1 / 60) m = moved(m, { ...go(1, 0, true), jump: t < 1 }, sgc, 1 / 60);
    expect(m.x).toBeGreaterThan(RAMP.half + 0.15);
    expect(m.y).toBe(0);
  });

  it('crouches while asked, and goes slowly then', () => {
    const start = standing(standAt(plain, 0, 4));
    const m = after(start, { ...go(1, 0, true), crouch: true }, plain, 1);
    expect(m.crouched).toBe(true);
    expect(Math.hypot(m.vx, m.vz)).toBeCloseTo(MOVES.crouch, 2);
    expect(after(m, go(1, 0), plain, 0.5).crouched).toBe(false);
    expect(after(start, { ...STILL, jump: true, crouch: true }, plain, 0.2).crouched).toBe(false);
  });

  it('finds a place to stand when the screen changes', () => {
    const m = standing(standAt(world('1440p', 'ramp').ground, 8, 8));
    for (const screen of Object.keys(SCREENS) as Screen[])
      for (const g of grounds(screen)) {
        const there = settled(m, g);
        expect(onScreen(g, there)).toBe(true);
        expect(settled(there, g)).toBe(there);
      }
  });
});

describe('the gate he walks through', () => {
  const places = { buried: world('1080p', 'buried').ground, ramp: world('1080p', 'ramp').ground, sgc: earth('1080p') };
  const into = (g: Ground, x: number, open: boolean, seconds = 1.2) => {
    let m = standing(standAt(g, x, 0.7));
    for (let t = 0; t < seconds; t += 1 / 60) m = moved(m, go(0, -1), g, 1 / 60, 1, open);
    return m;
  };

  it('takes him through when it is open, wherever it stands; shut, it stops him', () => {
    for (const g of Object.values(places)) {
      expect(into(g, 0.4, true).z).toBe(THROUGH);
      expect(into(g, 0.4, false).z).toBeCloseTo(0.3, 2);
    }
  });

  it('lets him in between the ring\'s sides alone', () => {
    const g = places.buried;
    expect(into(g, 1.6, true).z).toBeCloseTo(0.3, 2);
    let m = into(g, 0.9, true, 0.6);
    expect(m.z).toBeLessThan(0.3);
    for (let t = 0; t < 1; t += 1 / 60) m = moved(m, go(1, 0), g, 1 / 60, 1, true);
    expect(m.x).toBeCloseTo(OPENING, 6);
    // It shuts with him in it: out in front of it, a step on.
    for (let t = 0; t < 1; t += 1 / 60) m = moved(m, STILL, g, 1 / 60, 1, false);
    expect(m.z).toBeGreaterThanOrEqual(0.3);
    expect(m.z).toBeLessThan(0.65);
  });

  it('lets him walk round it and a few metres behind, wherever there is ground, and back', () => {
    for (const g of [places.sgc, boundless(places.sgc), floor('1440p')]) {
      let m = standing(standAt(g, 5.2, 2));
      const walk = (input: Input, seconds: number, way: Way = false) => {
        for (let t = 0; t < seconds; t += 1 / 60) {
          m = moved(m, input, g, 1 / 60, 1, way);
          // Never in the ring's stone.
          expect(m.z > RING_BACK + 1e-6 && m.z < RING_FRONT - 1e-6 && Math.abs(m.x) < RING_SIDE - 1e-6).toBe(false);
        }
      };
      walk(go(0, -1, true), 3);
      expect(m.z).toBeCloseTo(FARTHEST, 2);
      expect(isBehind(m)).toBe(true);
      walk(go(-1, 0), 3);
      expect(Math.abs(m.x)).toBeLessThan(1);
      // From behind, an open gate is a wall, as a shut one.
      walk(go(0, 1), 4, true);
      expect(m.z).toBeLessThanOrEqual(RING_BACK + 1e-6);
      expect(isBehind(m)).toBe(true);
      // (Or the end of him, if its event horizon is there: up against it and going on, not along it, nor at the ring's stone.)
      expect(intoItsBack(m, go(0, 1))).toBe(true);
      expect([intoItsBack(m, STILL), intoItsBack(m, go(1, 0)), intoItsBack({ ...m, x: 2.4 }, go(0, 1)), intoItsBack({ ...m, z: -1 }, go(0, 1)), intoItsBack({ ...m, z: -0.3 }, go(0, 1)), intoItsBack({ ...m, z: 0.4 }, go(0, 1))]).toEqual([false, false, false, false, false, false]);
      walk(go(0, -1), 1.2);
      walk(go(1, 0, true), 1.6);
      walk(go(0, 1, true), 2);
      expect(m.z).toBeGreaterThan(1);
    }
  });

  it('kills him from behind wherever he walks into the event horizon: up the steps nobody sees, or beside them', () => {
    for (const g of [places.buried, places.ramp, places.sgc, floor('1440p')].map(boundless))
      for (let x = -1.69; x <= 1.7; x += 0.1) {
        let m = standing({ x, y: surfaceAt(g, x, -3.6), z: -3.6 });
        let dead = false;
        for (let t = 0; t < 5 && !dead; t += 1 / 60) dead = intoItsBack((m = moved(m, go(0, 1), g, 1 / 60, 1, true)), go(0, 1));
        expect([g.footing, x, dead]).toEqual([g.footing, x, true]);
      }
    for (const [g, half, back] of [[places.ramp, PLATFORM.width / 2, -1.4], [places.sgc, RING_SIDE, 0]] as const) {
      const edge = seen(g.eye, { x: half, y: surfaceAt(g, 0, back), z: back });
      const steps = g.solids.filter((s) => s.z1 <= -0.9);
      expect(steps.length).toBeGreaterThan(3);
      for (const s of steps) for (const z of [s.z0, s.z1]) {
        const p = seen(g.eye, { x: s.x1, y: s.top0, z });
        expect(p.x).toBeLessThanOrEqual(edge.x);
        expect(p.y).toBeGreaterThan(edge.y);
      }
    }
  });

  it('empty, lets him through the ring to what is behind it; a wormhole forming in it puts him out first', () => {
    const land = groundOf({ ...SCREENS['1080p'], footing: 'buried', edge: [[0, 543], [1920, 543]], land: [[0, 420], [1920, 420]] });
    for (const g of [land, places.sgc]) {
      let m = standing({ x: 0.4, y: surfaceAt(g, 0.4, 1.5), z: 1.5 });
      for (let t = 0; t < 6; t += 1 / 60) m = moved(m, go(0, -1), g, 1 / 60, 1, 'empty');
      expect(m.z).toBeCloseTo(FARTHEST, 2);
      expect(m.y).toBe(g.earth(m.x, m.z));
      // And back.
      for (let t = 0; t < 6; t += 1 / 60) m = moved(m, go(0, 1), g, 1 / 60, 1, 'empty');
      expect(m.z).toBeGreaterThan(RING_FRONT);
    }
    for (const [from, to] of [[-0.3, RING_FRONT], [-0.55, RING_BACK]] as const) {
      let m = standing({ x: 0.4, y: 0, z: from });
      for (let t = 0; t < 1; t += 1 / 60) m = moved(m, STILL, land, 1 / 60, 1, false);
      // (Put out, he goes on a step.)
      expect((m.z - to) * Math.sign(to)).toBeGreaterThanOrEqual(-1e-6);
      expect(Math.abs(m.z - to)).toBeLessThan(0.35);
    }
    // No way back round it on a narrow window: the ring over the SGC's deck stays shut.
    const phone = earth('phone');
    expect(phone.round).toBe(false);
    let m = standing({ x: 0, y: surfaceAt(phone, 0, 1.5), z: 1.5 });
    for (let t = 0; t < 2; t += 1 / 60) m = moved(m, go(0, -1), phone, 1 / 60, 1, 'empty');
    expect(m.z).toBeCloseTo(RING_FRONT, 3);
    // Where the land shows no ground behind, he stays in front.
    const bare = groundOf({ ...SCREENS['1080p'], footing: 'buried', edge: [[0, 543], [1920, 543]], land: [[0, 700], [1920, 700]] });
    m = standing({ x: 0.4, y: 0, z: 1.5 });
    for (let t = 0; t < 2; t += 1 / 60) m = moved(m, go(0, -1), bare, 1 / 60, 1, 'empty');
    expect(m.z).toBeCloseTo(RING_FRONT, 3);
  });

  it('is open to him as to a click: not while it dials or shuts, nor behind an iris', () => {
    const gate = (phase: GateState['phase'], iris: GateState['iris'] = null) => ({ phase, iris }) as GateState;
    const enter = () => Promise.resolve('back' as const);
    const meets = (g: GateState | null) => {
      const { filled, open, empty, deadly } = characterGate(g, enter);
      expect(deadly).toBe(g?.phase === 'open');
      expect(empty).toBe(!!g && !filled && g.phase !== 'opening');
      return [filled, open];
    };
    expect(meets(null)).toEqual([false, false]);
    expect(meets(gate('idle'))).toEqual([false, false]);
    expect(meets(gate('dialing'))).toEqual([false, false]);
    expect(meets(gate('opening'))).toEqual([false, false]);
    expect(meets(gate('open'))).toEqual([true, true]);
    expect(meets(gate('closing'))).toEqual([true, false]);
    expect(meets(gate('open', { closed: true, movingUntil: 1 }))).toEqual([true, false]);
    expect(meets(gate('idle', { closed: true, movingUntil: null }))).toEqual([true, false]);
    expect(meets(gate('open', { closed: false, movingUntil: 1 }))).toEqual([true, true]);
  });

  it('knows from the server\'s answer what became of him', () => {
    expect(crossedOf({ ok: true, outcome: 'travel' })).toBe('travel');
    expect(crossedOf({ ok: true, outcome: 'wrongWay' })).toBe('lost');
    expect(crossedOf({ ok: true, outcome: 'irisHit' })).toBe('lost');
    expect(crossedOf({ ok: false, error: 'ignored', reason: 'no_wormhole' })).toBe('back');
    expect(crossedOf({ ok: false, error: 'ignored', reason: 'offline' })).toBe('back');
  });

  it('does not let the key he went in with turn him back into it', () => {
    const held = go(0, -1);
    expect(stillHeld(held, go(0, -1, true))).toBe(held);
    expect(stillHeld(held, go(0.3, -0.9))).toBe(held);
    expect(stillHeld(held, STILL)).toBe(null);
    expect(stillHeld(held, go(1, 0))).toBe(null);
    expect(stillHeld(held, go(0, 1))).toBe(null);
    expect(stillHeld(null, go(0, -1))).toBe(null);
    expect(stillHeld(STILL, go(0, -1))).toBe(null);
  });

  it('ripples the event horizon where he touches it: below its middle', () => {
    const at = onDisc(0.5, 1.25);
    expect(at.x).toBeGreaterThan(0.1);
    expect(at.x).toBeLessThan(0.3);
    expect(at.y).toBeLessThan(-0.1);
    expect(at.x ** 2 + at.y ** 2).toBeLessThan(1);
    expect(onDisc(0, 0.58 * 3.35).y).toBeCloseTo(0, 2);
    // (Our own gate stands 20 cm higher: the ripple is as much lower on its water.)
    expect(onDisc(0, 0.58 * 3.35 + 0.195, RAISED).y).toBeCloseTo(0, 2);
  });
});

describe('coming out of the next gate', () => {
  const [ramp, buried, sgc] = [world('1080p', 'ramp').ground, world('1080p', 'buried').ground, earth('1080p')];
  it('he is as far from its middle as he went in, on the other side of it, as high and as fast', () => {
    for (const [from, to] of [[sgc, ramp], [ramp, buried], [buried, sgc]] as const) {
      // Running in to the right of the middle, then jumping in to the left of it.
      let m: Mover = { ...standing({ x: 0.83, y: surfaceAt(from, 0.83, 1.2), z: 1.2 }, Math.PI), vz: -RUN };
      let before = m;
      while (m.z > THROUGH) m = moved((before = m), go(0, -1, true), from, 1 / 60, 1, true);
      const run = comingOut(entryOf(m, before, from, 'run'), to);
      expect(run.x).toBeCloseTo(-0.83, 6);
      expect(run.y).toBeCloseTo(surfaceAt(to, -0.83, THROUGH), 6);
      expect(run.z).toBe(THROUGH);
      expect(run.vz).toBeGreaterThan(RUN * 0.7);
      expect(run.grounded).toBe(true);
      const air: Mover = { ...m, x: -0.4, y: surfaceAt(from, -0.4, m.z) + 0.6, vx: 0.2, vy: 1.5, grounded: false };
      const leapt = comingOut(entryOf(air, before, from, 'run'), to);
      expect(leapt.x).toBeCloseTo(0.4, 6);
      expect(leapt.y - surfaceAt(to, 0.4, THROUGH)).toBeCloseTo(0.6, 6);
      expect([leapt.vx, leapt.vy, leapt.grounded]).toEqual([-0.2, 1.5, false]);
      // Out he comes, and lands.
      let n = leapt;
      for (let i = 0; i < 90; i++) n = moved(n, go(0, 1), to, 1 / 60, 1, true);
      expect(n.grounded).toBe(true);
      expect(n.z).toBeGreaterThan(0.5);
      expect(n.x).toBeGreaterThan(0.3);
    }
  });

  it('a click on the event horizon brings him out at its middle, walking', () => {
    expect(comingOut(null, sgc)).toMatchObject({ x: 0, z: THROUGH, vz: WALK, grounded: true });
  });
});

describe('what the player asks', () => {
  const pad = (axes: number[], held: Record<number, number> = {}): Pad => ({ connected: true, mapping: 'standard', axes, buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: (held[i] ?? 0) > 0.5, value: held[i] ?? 0 })) });

  it('takes WASD by the keys\' places, 1 long whichever way, running, and Shift to sprint', () => {
    expect(fromKeys(new Set(['KeyW']))).toEqual(go(0, -1, true));
    expect(fromKeys(new Set(['KeyS', 'ShiftLeft']))).toEqual({ ...go(0, 1), pace: 'sprint' });
    const diagonal = fromKeys(new Set(['KeyD', 'KeyS']));
    expect(Math.hypot(diagonal.x, diagonal.z)).toBeCloseTo(1, 9);
    expect(fromKeys(new Set(['KeyA', 'KeyD']))).toEqual(STILL);
    expect(fromKeys(new Set(['Space', 'KeyC']))).toEqual({ ...STILL, jump: true, crouch: true });
    expect(['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ShiftLeft', 'ShiftRight', 'Space', 'KeyC'].every(isHis)).toBe(true);
    expect(['KeyF', 'KeyE', 'ControlLeft', 'ArrowUp', 'toString'].some(isHis)).toBe(false);
  });

  it('takes a stick by its tilt, none near its middle, and the cross, and sprints as it is pressed', () => {
    expect(fromPad(pad([0.1, -0.1]))).toEqual(STILL);
    const half = fromPad(pad([0.56, 0]));
    expect(half.x).toBeGreaterThan(0.4);
    expect(half.x).toBeLessThan(0.6);
    const full = fromPad(pad([0.75, 0.75], { 10: 1 }));
    expect(Math.hypot(full.x, full.z)).toBeCloseTo(1, 6);
    expect([half.pace, full.pace]).toEqual(['run', 'sprint']);
    expect(fromPad(pad([0, 0], { 12: 1 }))).toEqual(go(0, -1, true));
    expect(fromPad(pad([0, 0], { 0: 1 }))).toEqual({ ...STILL, jump: true });
    expect(fromPad(pad([0, 0], { 1: 1 }))).toEqual({ ...STILL, crouch: true });
    expect(fromPad({ connected: true, mapping: 'standard', axes: [], buttons: [] })).toEqual(STILL);
    // (The free camera takes the cross for its view: then it moves nobody, but its stick still does.)
    expect(fromPad(pad([0, 0], { 12: 1 }), false)).toEqual(STILL);
    expect(fromPad(pad([0.75, 0]), false).x).toBeGreaterThan(0.5);
  });

  it('follows whichever asks the most', () => {
    expect(strongest([{ ...STILL, pace: 'sprint' }, { ...STILL, x: 0.5, jump: true }, go(0, -1, true)])).toEqual({ ...go(0, -1), pace: 'sprint', jump: true });
    expect(strongest([])).toEqual(STILL);
  });

  it('walks once told to, until asked to sprint somewhere', () => {
    const sprint: Input = { ...go(1, 0), pace: 'sprint' };
    expect([go(1, 0, true), STILL, { ...STILL, pace: 'sprint' as const }, { ...sprint, crouch: true }].every((i) => stillWalks(true, i))).toBe(true);
    expect(stillWalks(true, sprint)).toBe(false);
    expect([STILL, sprint].some((i) => stillWalks(false, i))).toBe(false);
  });

  it('a tap of Left Alt walks or runs; Alt+Tab, another shortcut or typing changes nothing', () => {
    const on = new Map<string, (e: object) => void>();
    vi.stubGlobal('window', { addEventListener: (k: string, f: (e: object) => void) => on.set(k, f), removeEventListener: (k: string) => on.delete(k) });
    vi.stubGlobal('document', { activeElement: null });
    vi.stubGlobal('navigator', {});
    try {
      const c = new Controls();
      let stopped = 0;
      const key = (type: 'keydown' | 'keyup', code: string, more: object = {}) => on.get(type)!({ code, target: null, ctrlKey: false, altKey: false, metaKey: false, repeat: false, preventDefault: () => stopped++, ...more });
      const tap = () => (key('keydown', 'AltLeft', { altKey: true }), key('keyup', 'AltLeft'));
      key('keydown', 'KeyW');
      expect(c.read()).toEqual(go(0, -1, true));
      tap();
      // (Both the press and the release kept from the browser's menu.)
      expect([c.read(), stopped]).toEqual([go(0, -1), 2]);
      tap();
      expect(c.read().pace).toBe('run');
      // D pressed before Alt is let go: his, not the address bar's.
      key('keydown', 'AltLeft', { altKey: true });
      stopped = 0;
      key('keydown', 'KeyD', { altKey: true });
      expect(stopped).toBe(1);
      key('keyup', 'KeyW');
      key('keyup', 'AltLeft');
      expect(c.read()).toEqual(go(1, 0));
      // Sprinting ends the walking, after Shift is let go too.
      key('keydown', 'ShiftLeft');
      expect(c.read().pace).toBe('sprint');
      key('keyup', 'ShiftLeft');
      expect(c.read().pace).toBe('run');
      key('keydown', 'AltLeft', { altKey: true });
      on.get('blur')!({});
      key('keyup', 'AltLeft');
      key('keydown', 'AltLeft', { altKey: true });
      key('keydown', 'ArrowLeft', { altKey: true });
      key('keyup', 'AltLeft');
      key('keydown', 'AltLeft', { altKey: true, target: { tagName: 'INPUT', type: 'text' } });
      key('keyup', 'AltLeft');
      key('keydown', 'KeyS', { altKey: true });
      expect(c.read()).toEqual(STILL);
      c.dispose();
      expect(on.size).toBe(0);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('tells the key that uses the DHD pressed from held: F, or the one picked; X on a controller', () => {
    const on = new Map<string, (e: object) => void>();
    vi.stubGlobal('window', { addEventListener: (k: string, f: (e: object) => void) => on.set(k, f), removeEventListener: (k: string) => on.delete(k) });
    vi.stubGlobal('document', { activeElement: null });
    const pads: Pad[] = [];
    vi.stubGlobal('navigator', { getGamepads: () => pads });
    try {
      const c = new Controls();
      const key = (type: 'keydown' | 'keyup', code: string, more: object = {}) => on.get(type)!({ code, target: null, ctrlKey: false, altKey: false, metaKey: false, repeat: false, preventDefault: () => undefined, ...more });
      expect(c.using()).toEqual({ pressed: false, down: false, pad: false });
      key('keydown', 'KeyF');
      expect(c.using()).toEqual({ pressed: true, down: true, pad: false });
      key('keydown', 'KeyF', { repeat: true });
      expect(c.using()).toEqual({ pressed: false, down: true, pad: false });
      key('keyup', 'KeyF');
      expect(c.using()).toEqual({ pressed: false, down: false, pad: false });
      // Pressed and let go before it is asked: pressed all the same.
      key('keydown', 'KeyF');
      key('keyup', 'KeyF');
      expect(c.using()).toEqual({ pressed: true, down: false, pad: false });
      key('keydown', 'KeyE');
      key('keydown', 'KeyF', { target: { tagName: 'INPUT', type: 'search' } });
      expect(c.used()).toBe(false);
      // Held as a field is clicked (the address book's search): still held, and not written in it; pressed again there, it is.
      let kept = 0;
      const field = { target: { tagName: 'INPUT', type: 'search' }, preventDefault: () => kept++ };
      key('keydown', 'KeyW');
      key('keydown', 'KeyF');
      vi.stubGlobal('document', { activeElement: field.target });
      expect([c.read(), c.using().down]).toEqual([STILL, true]);
      key('keydown', 'KeyF', { ...field, repeat: true });
      expect(kept).toBe(1);
      key('keyup', 'KeyF', field);
      expect(c.using().down).toBe(false);
      key('keydown', 'KeyF', field);
      key('keydown', 'KeyF', { ...field, repeat: true });
      expect([kept, c.using()]).toEqual([1, { pressed: false, down: false, pad: false }]);
      vi.stubGlobal('document', { activeElement: null });
      // The page left with it down: let go.
      key('keydown', 'KeyF');
      on.get('blur')!({});
      expect(c.using().down).toBe(false);
      c.useKey = 'KeyT';
      key('keydown', 'KeyF');
      expect(c.used()).toBe(false);
      key('keydown', 'KeyT');
      expect(c.used()).toBe(true);
      key('keyup', 'KeyT');
      // (X held already as he comes: not until it is let go.)
      pads.push(pad([0, 0], { 2: 1 }));
      expect(c.using()).toEqual({ pressed: true, down: true, pad: true });
      expect(c.using()).toEqual({ pressed: false, down: true, pad: true });
      pads[0] = pad([0, 0]);
      expect(c.using().down).toBe(false);
    } finally {
      vi.unstubAllGlobals();
    }
  });
  it('has any letter, digit or sign for that key that nothing else has, called as it is written on the keyboard', () => {
    expect(['KeyF', 'KeyE', 'KeyT', 'Digit1', 'Comma'].every((code) => canUse(code))).toBe(true);
    expect(canUse(USE_KEY) && canUse(BOOK_KEY) && canUse(TORCH_KEY)).toBe(true);
    expect(['KeyW', 'KeyC', 'KeyV', 'KeyM', 'KeyG', 'Space', 'ShiftLeft', 'Escape', 'Enter', 'ArrowUp', 'F5', 'Tab', ''].some((code) => canUse(code))).toBe(false);
    expect(['KeyF', 'Digit1'].map((c) => keyName(c, null))).toEqual(['F', '1']);
    // On a French keyboard, Q's place has A.
    expect(keyName('KeyQ', new Map([['KeyQ', 'a']]))).toBe('A');
  });
  it("is never the address book's, which is H unless another is picked, nor the flashlight's, T unless another is (the owner's requests, 2026-12-12 and 13)", () => {
    expect(keysKept(null, null)).toEqual({ useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT' });
    expect([canUse('KeyH', 'KeyH'), canUse('KeyH', 'KeyF'), canUse('KeyT', ['KeyF', 'KeyT']), canUse('KeyT', ['KeyF', 'KeyH'])]).toEqual([false, true, false, true]);
    expect(keysKept('KeyE', 'KeyB', 'KeyL')).toEqual({ useKey: 'KeyE', bookKey: 'KeyB', torchKey: 'KeyL' });
    // What can't be it: as it comes; two the same, the first default none has.
    expect(keysKept('KeyW', 'Escape', 'Space')).toEqual({ useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT' });
    expect(keysKept('KeyE', 'KeyE')).toEqual({ useKey: 'KeyE', bookKey: 'KeyH', torchKey: 'KeyT' });
    expect(keysKept('KeyE', 'KeyB', 'KeyB')).toEqual({ useKey: 'KeyE', bookKey: 'KeyB', torchKey: 'KeyT' });
    // (H picked to use the DHD before there was a key for the book; T for either before there was one for the flashlight.)
    expect(keysKept('KeyH', null)).toEqual({ useKey: 'KeyH', bookKey: 'KeyF', torchKey: 'KeyT' });
    expect(keysKept('KeyT', 'KeyB', null)).toEqual({ useKey: 'KeyT', bookKey: 'KeyB', torchKey: 'KeyF' });
    expect(keysKept('KeyF', 'KeyT', null)).toEqual({ useKey: 'KeyF', bookKey: 'KeyT', torchKey: 'KeyH' });
  });
  it('is never written out where the page names it: it would go wrong once another is picked', () => {
    // (The places that name it: the hint at the DHD, Settings > Experimental, Play in 3D.)
    for (const file of ['features/GatePage.tsx', 'features/SettingsPanel.tsx', 'tuner/camera/CameraTrial.tsx']) {
      const text = readFileSync(new URL(`../src/${file}`, import.meta.url), 'utf8');
      expect(text, file).toContain('useKeyName(');
      for (const line of text.split('\n').filter((l) => !/^\s*(\/\/|\*|\/\*)/.test(l))) expect(line, file).not.toMatch(/(?<!or )\b[A-Z](, or (X|RB))?: (use the DHD|step back|press the symbol|the address book)|DHD, [A-Z] opens|Beside it, [A-Z]\b|[Hh]old [A-Z]\b|\b[A-Z] \(or (X|RB)\)/);
    }
  });

  it('listens to gamepads alone, not to flight sticks and throttles', () => {
    expect(isGamepad(pad([0, 0]))).toBe(true);
    expect(isGamepad({ ...pad([0, 0], { 0: 1 }), mapping: '' })).toBe(false);
    expect(isGamepad({ ...pad([0, 0]), connected: false })).toBe(false);
    expect(isGamepad(null)).toBe(false);
  });

  it('leaves Space to a button that has the keyboard', () => {
    expect(takesSpace({ tagName: 'BUTTON' })).toBe(true);
    expect(takesSpace({ tagName: 'INPUT', type: 'checkbox' })).toBe(true);
    expect(takesSpace({ tagName: 'INPUT', type: 'range' })).toBe(false);
    expect(takesSpace({ tagName: 'BODY' })).toBe(false);
    expect(takesSpace(null)).toBe(false);
  });

  it('leaves the keys to what is typed', () => {
    expect(takesLetters({ tagName: 'INPUT', type: 'text' })).toBe(true);
    expect(takesLetters({ tagName: 'input', type: 'search' })).toBe(true);
    expect(takesLetters({ tagName: 'TEXTAREA' })).toBe(true);
    expect(takesLetters({ tagName: 'SELECT' })).toBe(true);
    expect(takesLetters({ tagName: 'DIV', isContentEditable: true })).toBe(true);
    expect(takesLetters({ tagName: 'INPUT', type: 'range' })).toBe(false);
    expect(takesLetters({ tagName: 'BUTTON' })).toBe(false);
    expect(takesLetters(null)).toBe(false);
  });
});
