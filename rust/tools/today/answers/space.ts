// Today's space rules (camera/space.ts, jumperSpace.ts, airSpeed.ts), each asked 200 times by a seeded chance; `spaceRules.jsonl`: a line a case,
// its numbers in the order they are asked below (sim/tests/space.rs asks the same in the same order).
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import type { Atmosphere } from '../../../../packages/shared/src/index.ts';
import { airLimit, airOver, airSpeedOf, densityAt, pressureAt, spaceFrom } from '../../../../web/src/tuner/camera/airSpeed.ts';
import * as S from '../../../../web/src/tuner/camera/space.ts';
import * as J from '../../../../web/src/tuner/camera/jumperSpace.ts';
import * as W from '../../../../web/src/tuner/camera/systemWorlds.ts';
import type { Aloft, Q } from '../../../../web/src/tuner/camera/jumperFly.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
export function space(out: Out): void {
  const put = out.lines('spaceRules');
  const random = seededRandom(31, 9);
  const r = () => random();
  const s = (k: number) => (random() * 2 - 1) * k;
  const v = (k: number): V3 => [s(k), s(k), s(k)];
  const u = (): V3 => {
    const a = v(1);
    const n = Math.hypot(...a);
    return [a[0] / n, a[1] / n, a[2] / n];
  };
  const q = (): Q => {
    const a = [s(1), s(1), s(1), s(1)];
    const n = Math.hypot(...a);
    return [a[0]! / n, a[1]! / n, a[2]! / n, a[3]! / n];
  };
  const flag = (b: boolean) => (b ? 1 : 0);
  const none = (x: number | null) => (x === null ? -1 : x);
  for (let k = 0; k < 200; k++) {
    // The air.
    const atmosphere = { pressure: r() < 0.1 ? 0.001 : r() * 3, gases: { n2: r(), o2: r(), ar: r() * 0.1, co2: r(), ch4: r() * 0.1, h2o: r() * 0.1, so2: r() * 0.1 }, dust: 0, haze: 0, clouds: 0 } as Atmosphere;
    const air = airSpeedOf(atmosphere, s(200), r() < 0.1 ? 0 : r() * 20);
    const altitude = r() * 2e5;
    const airs = [flag(!!air), air?.sea ?? 0, air?.hpa ?? 0, air?.scale ?? 0, air?.sound ?? 0, densityAt(air, altitude), airOver(air, altitude), pressureAt(air, altitude), spaceFrom(air, r() * 8000, s(9000)), Number.isFinite(airLimit(air, altitude)) ? airLimit(air, altitude) : -1];
    // The bodies.
    const bodies: S.Body[] = [
      { key: 'home', kind: 'home', at: [0, 0, 0], radius: 6e6, mass: 1, sphere: 1e9 },
      { key: 'sun', kind: 'sun', at: v(1.5e11), radius: 7e8, mass: 3e5, sphere: Infinity },
      { key: 'planet0', kind: 'planet', at: v(3e11), radius: 1e6 + r() * 7e7, mass: 0.1 + r() * 300, sphere: r() * 5e10, index: 0 },
      { key: 'planet1', kind: 'planet', at: v(3e11), radius: 1e6 + r() * 7e7, mass: 0.1 + r() * 300, sphere: r() * 5e10, index: 1 },
      { key: 'moon0', kind: 'moon', at: v(4e8), radius: 1e4 + r() * 2e6, mass: 1e-6 + r() * 0.02, sphere: 0, index: 0 },
      { key: 'moon1', kind: 'moon', at: v(4e8), radius: 1e4 + r() * 2e6, mass: 1e-6 + r() * 0.02, sphere: 0, index: 1 },
    ];
    bodies.push({ key: 'planet0moon0', kind: 'moon', at: [bodies[2]!.at[0] + s(1e9), bodies[2]!.at[1] + s(1e9), bodies[2]!.at[2] + s(1e9)], radius: 5e5, mass: 0.001, sphere: 0, index: 0, of: 0 });
    const index = (b: S.Body | null) => (b ? bodies.indexOf(b) : -1);
    const near = bodies[Math.floor(r() * bodies.length)]!;
    const off = v(r() < 0.5 ? near.radius * 8 : 9e11);
    const at: V3 = [near.at[0] + off[0], near.at[1] + off[1], near.at[2] + off[2]];
    const ahead = u();
    const one = bodies[Math.floor(r() * bodies.length)]!;
    const most = S.mostAt(bodies, at, ahead);
    const speed = r() * 1e6;
    const rules = [
      S.moonSphere(bodies[4]!, bodies), S.moonSphere(bodies[6]!, bodies), index(S.frameOf(bodies, at)), flag(S.isFar(at, 6e6, false)), flag(S.isFar(off, near.radius, true)), S.reachOf(bodies), ...S.withinReach(bodies, at), ...S.withinReach(bodies, [at[0] * 9, at[1] * 9, at[2] * 9]),
      S.edgeOf(one), index(S.withinEdge(bodies, at)), S.heldFor(one), S.allowedBy(one, at, ahead), most.most, index(most.by), S.cruised(speed, r() * 1e6, 1 / 120), S.cruised(speed, speed * 2, 1 / 120),
    ];
    // Space mode.
    const up = u();
    const axes = J.levelFrame(u()) as unknown as [V3, V3, V3];
    const spin = v(1e-4);
    const a: Aloft = { p: v(8e6), v: v(3000), q: q(), w: v(1) };
    const far = J.farOf(a, axes, spin);
    const back = J.aloftOfFar(far, axes, spin);
    const moved = J.rebased(far, 'planet0', v(1e9), v(1e9), axes);
    const top = r() < 0.1 ? 0 : r() * 2e5;
    const height = r() * 4e5;
    const own = J.ownMost(top);
    const hands = J.handsAt(top);
    const meets = (b: S.Body): J.Meets => (b.kind === 'home' ? { top: 1e5, ground: 100, own: J.ownMost(1e5) } : { top: 2e4, ground: 0, own: J.ownMost(0) });
    const reach = J.spaceMost(bodies, at, ahead, meets);
    const [drive, to, share] = [r() * 1e5, r() * 1e5, r()];
    const pull = J.pullOf(one, 9.81, 6e6);
    const modes = [
      ...J.levelFrame(up).flat(), pull.gravity, pull.radius, ...far.p, ...far.v, ...far.q, ...far.w, ...back.p, ...back.v, ...back.q, ...back.w, ...moved.p,
      J.spaceShare(height, top), own, hands, J.climbMost(r() * 3e5, top, hands), J.closesAt(s(1.2), top, hands), reach.most, index(reach.by),
      J.driveTo(s(1.2), reach.most, s(4000), share), J.drivenOn(drive, to, s(3000), share, r() < 0.5 ? one : null, 1 / 120), J.handedOver(s(3000), drive, r() * 1.1, s(1), r() * 3000), ...J.noseOf(a.q),
    ];
    // What is seen of the sun, what it is kept out of, the moons that carry it.
    const sunAt = v(1.5e11);
    const others = [0, 1, 2].map(() => ({ at: v(2e8) as V3, radius: 1e5 + r() * 3e7, v: v(2000) as V3 }));
    const p = r() < 0.3 ? ([others[0]!.at[0] + s(1e5), others[0]!.at[1] + s(1e5), others[0]!.at[2] + s(1e5)] as V3) : v(3e8);
    const kept = J.keptOut(p, a.v, others);
    const moons = others.map((o, i) => ({ key: `moon${i}`, at: o.at, v: o.v, moved: v(50) as V3, radius: o.radius, mass: 0.01, reach: J.moonReach({ radius: o.radius, mass: 1e-4 + r() * 0.02 }, 1e8 + r() * 4e8, 0.5 + r() * 300) }));
    const carry = J.carryOf(p, moons);
    const matching = J.moonMatching(carry, p, a.v, 1);
    const seen = [
      J.sunShown(p, { at: sunAt, radius: 7e8 }, others), J.sunShown(p, { at: [p[0] + others[1]!.at[0] * 600, p[1] + others[1]!.at[1] * 600, p[2] + others[1]!.at[2] * 600], radius: 7e8 }, others.map((o) => ({ at: [p[0] + o.at[0], p[1] + o.at[1], p[2] + o.at[2]] as V3, radius: o.radius }))),
      ...kept.p, ...kept.v, flag(kept.hit), ...moons.map((m) => m.reach), carry ? moons.findIndex((m) => m.key === carry.key) : -1, carry?.share ?? 0, carry?.mu ?? 0, ...J.carriedBy(carry), ...J.carriedV(carry),
      matching ? matching.speed : -1, matching ? none(matching.seconds) : -2,
    ];
    // A moon's ground's turning.
    const [d, radius] = [r() * 1e7, 1e5 + r() * 2e6];
    const was = J.groundFrameOf(axes[2], axes[0]);
    const turn = { way: u(), angle: s(0.01) };
    const now = [J.turnedAbout(was[0], turn.way, turn.angle), J.turnedAbout(was[1], turn.way, turn.angle), J.turnedAbout(was[2], turn.way, turn.angle)] as unknown as J.GroundFrame;
    const found = J.groundTurn(was, now, r());
    const with_ = J.turnedWith(a, others[0]!.at, turn);
    const matched = J.spinMatching(a.p, a.v, v(1e7), radius, { way: turn.way, rate: r() * 1e-3 }, r() * 1.1, 1);
    const movedBy = J.movedBy(a, v(1000), spin);
    const turning = [
      J.spinShare(d, radius), ...J.starsWay(a.p, spin, 6e6), ...movedBy.p, ...movedBy.v, ...J.squared(a.v, J.noseOf(a.q), v(300), 1 / 120), ...was.flat(), ...found.way, found.angle, ...with_.p, ...with_.v, ...with_.q,
      matched ? matched.speed : -1, matched ? none(matched.seconds) : -2,
    ];
    // The worlds near (systemWorlds.ts), the bodies as worlds of the system's map.
    const worlds = bodies.map((b, i) => (i >= 2 ? { ...b, id: `b${i}` } : b));
    const ownWorld: W.Own = { moon: r() < 0.5 ? 'b5' : null, round: r() < 0.5 ? 'planet0' : null, sphere: r() * 2e9 };
    const target = r() < 0.2 ? 'b4' : null;
    const nearBy = W.worldsNear(at, ahead, ownWorld, worlds, (i) => i === 0 || k % 3 === 0, 2e5, 1000, target);
    const held = worlds.filter((b) => b.id && r() < 0.6).map((b) => ({ id: b.id!, whole: r() < 0.5, scene: r() < 0.5 }));
    const wanted = W.worldsWanted(nearBy, held);
    const num = (id: string | undefined) => (id ? Number(id.slice(1)) : -1);
    const pad = (ids: string[], n: number) => Array.from({ length: n }, (_, i) => num(ids[i]));
    const offEye = r() * 1e9;
    const nears = [
      nearBy.length, ...Array.from({ length: 5 }, (_, i) => nearBy[i]).flatMap((n) => (n ? [num(n.id), n.near, n.over, n.share, n.heading, n.px, flag(n.aimed) + 2 * flag(n.make) + 4 * flag(n.done) + 8 * flag(n.takes)] : [-1, 0, 0, 0, 0, 0, 0])),
      num(wanted.make?.id), ...pad(wanted.scenes, 2), ...pad(wanted.leave, 5), W.detailPx(one.radius, offEye, 1000), ['dot', 'disc', 'ball', 'land'].indexOf(W.stageOf(one.radius, offEye, 1000)),
    ];
    put({ k, airs, rules, modes, seen, turning, nears });
  }
}
