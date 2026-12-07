// Where the stargates are (docs/GATE_SYSTEM.md section 2, the net the owner likes; the galaxy explorer's, /galaxyexplorer,
// nothing of it in the game, and none of the game's own gates in it: each server keeps its own, secret). Pure.
// The first gates reached only so far: survey ships went from a hub to the next good world, and the next. Roads between the hubs,
// branches off them, along the spiral arms; later gates alone, wherever there was something to see; some gates then moved by
// others into domains of their own; and twins, a gate brought beside another one: one address for both.
import { seededRandom } from '@stargate/shared';
import { GALAXY_RADIUS, SUN, apart, armAngle, heightAt, type Vec3 } from '../lib/galaxy/system.ts';

export type Kind = 'road' | 'branch' | 'alone' | 'moved' | 'twin' | 'canon';
export type Gate = { at: Vec3; kind: Kind; /** A canon world's name, or whose domain a moved gate is in. */ name?: string; /** The gate a twin stands by. */ twin?: number };
export type Galaxy = { gates: Gate[]; hubs: Vec3[]; roads: Vec3[][] };

export type NetParams = {
  seed: number;
  /** `even`: spread as the stars are, as addresses drawn at random give them. */
  layout: 'net' | 'even';
  gates: number;
  hubs: number;
  /** How many of the gates are each, in parts of their sum. */
  roads: number;
  branches: number;
  alone: number;
  moved: number;
  /** How closely they keep to the spiral arms, 0 to 1.5. */
  arms: number;
  /** No good worlds within about that of the centre, light years. */
  centre: number;
  /** From a gate to the next on a branch, light years. */
  step: number;
  /** Gates on a branch. */
  branch: number;
  domains: number;
  twins: number;
  /** The canon worlds are hubs too: the roads go to them. */
  canonHubs: boolean;
};
/** The most gates a galaxy can have, and the least (the canon worlds, and some more). */
export const [MOST_GATES, LEAST_GATES] = [100_000, 500];
/** A number of gates drawn at random between two, whichever way round they are given, within what a galaxy can have. */
export function drawGates(from: number, to: number, random: () => number): number {
  const [a, b] = [from, to].map((n) => Math.round(Math.min(MOST_GATES, Math.max(LEAST_GATES, n || 0)))).sort((x, y) => x - y) as [number, number];
  return a + Math.floor(random() * (b - a + 1));
}

export const NET: NetParams = { seed: 7, layout: 'net', gates: 21_376, hubs: 210, roads: 30, branches: 52, alone: 12, moved: 6, arms: 1.05, centre: 7500, step: 260, branch: 12, domains: 11, twins: 8, canonHubs: false };

const EDGE = GALAXY_RADIUS - 2000;

/** A galaxy's gates; `canon`: the worlds whose place is known from their address, Earth first; `lords`: who moves gates, and where they live. */
export function makeGalaxy(p: NetParams, canon: readonly { name: string; at: Vec3 }[], lords: readonly { name: string; at: readonly [number, number] }[]): Galaxy {
  const random = seededRandom(p.seed, 211);
  const normal = () => Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random());
  // The hubs, and so the roads, keep near the galaxy's plane: short hops can't climb out of it. A gate alone is as high as the stars are.
  const height = () => 300 * 2 * Math.atanh(1.96 * random() - 0.98);
  const gates: Gate[] = canon.map((w) => ({ at: w.at, kind: 'canon', name: w.name }));

  /** How good a place is for a gate, 0 to about 1. */
  const good = (x: number, y: number) => {
    const r = Math.hypot(x, y);
    if (r > EDGE) return 0;
    const arm = Math.cos(4 * (Math.atan2(y, x) - armAngle(r))) * Math.min(1, r / 12_000);
    if (p.layout === 'even') return (Math.exp(-r / 11_000) * (1 + 0.85 * arm) + 2.2 * Math.exp(-((r / 3600) ** 2))) / 3.2;
    const centre = p.centre > 0 ? 1 / (1 + Math.exp((p.centre - r) / (p.centre / 5))) : 1;
    return (Math.exp(-r / 14_000) * Math.max(0.04, 1 + p.arms * arm) * centre * 1.6) / (1 + 0.3 * p.arms);
  };
  const pick = (): [number, number] => {
    for (;;) {
      const [x, y] = [(random() * 2 - 1) * EDGE, (random() * 2 - 1) * EDGE];
      if (random() < good(x, y)) return [x, y];
    }
  };
  const put = (at: Vec3, kind: Kind, name?: string) => {
    if (Math.hypot(at[0], at[1]) < GALAXY_RADIUS) gates.push(name === undefined ? { at, kind } : { at, kind, name });
  };
  const anywhere = (kind: Kind) => {
    const [x, y] = pick();
    put([x, y, heightAt(random())], kind);
  };
  const twins = () => {
    const own = gates.length;
    for (let i = 0; i < p.twins && own > canon.length; i++) {
      const twin = canon.length + Math.floor(random() * (own - canon.length));
      const [x, y, z] = gates[twin]!.at;
      gates.push({ at: [x + normal() * 1.5, y + normal() * 1.5, z + normal() * 1.5], kind: 'twin', twin });
    }
  };
  // The canon worlds and the twins are among the gates there are.
  const total = Math.max(0, p.gates - canon.length - p.twins);
  if (p.layout === 'even') {
    while (gates.length < total + canon.length) anywhere('alone');
    twins();
    return { gates, hubs: [], roads: [] };
  }

  // The hubs, each with room round it, more of it farther out. Earth is one.
  const hubs: Vec3[] = p.canonHubs ? [SUN, ...canon.map((w) => w.at).filter((at) => apart(at, SUN) > 1)] : [SUN];
  const wanted = hubs.length - 1 + p.hubs;
  for (let i = 0; i < 100 * p.hubs && hubs.length < wanted; i++) {
    const [x, y] = pick();
    const room = (1300 + Math.hypot(x, y) * 0.055) * Math.min(1.6, Math.sqrt(210 / p.hubs));
    if (hubs.every((h) => Math.hypot(h[0] - x, h[1] - y) > room)) hubs.push([x, y, height()]);
  }
  const sizes = hubs.map((_, i) => (i === 0 ? 4 : Math.min(14, (random() + 1e-3) ** -0.85)));
  const size = sizes.reduce((a, b) => a + b);

  // A road between two hubs unless a third is nearer to both.
  const roads: Vec3[][] = [];
  const bend = (a: Vec3, b: Vec3, n: number): Vec3[] => {
    if (n === 0) return [a];
    const d = apart(a, b) || 1;
    const off = 0.11 * normal();
    const m: Vec3 = [(a[0] + b[0]) / 2 - (b[1] - a[1]) * off, (a[1] + b[1]) / 2 + (b[0] - a[0]) * off, (a[2] + b[2]) / 2 + normal() * d * 0.01];
    return [...bend(a, m, n - 1), ...bend(m, b, n - 1)];
  };
  for (let i = 0; i < hubs.length; i++)
    for (let j = i + 1; j < hubs.length; j++) {
      const [a, b] = [hubs[i]!, hubs[j]!];
      const d = apart(a, b) * 0.93;
      if (!hubs.some((c, k) => k !== i && k !== j && apart(a, c) < d && apart(b, c) < d)) roads.push([...bend(a, b, 4), b]);
    }
  const lengths = roads.map((r) => r.slice(1).reduce((sum, q, i) => sum + apart(q, r[i]!), 0));
  const long = lengths.reduce((a, b) => a + b, 0);

  const parts = p.roads + p.branches + p.alone + p.moved || 1;
  const upTo = (share: number) => canon.length + Math.round((total * share) / parts);
  const onRoads = upTo(p.roads);
  while (gates.length < onRoads && long > 0) {
    let w = random() * long;
    let i = 0;
    while ((w -= lengths[i]!) > 0 && i < roads.length - 1) i++;
    const road = roads[i]!;
    const u = random() * (road.length - 1);
    const j = Math.floor(u);
    const [a, b, f] = [road[j]!, road[j + 1]!, u - j];
    put([a[0] + (b[0] - a[0]) * f + normal() * 170, a[1] + (b[1] - a[1]) * f + normal() * 170, a[2] + (b[2] - a[2]) * f + normal() * 60], 'road');
  }
  // The branches: a survey ship from a hub, or off a road, from one good world to the next.
  const roadEnd = gates.length;
  const onBranches = upTo(p.roads + p.branches);
  while (gates.length < onBranches) {
    let from = gates[canon.length + Math.floor(random() * (roadEnd - canon.length))]?.at;
    if (!from || random() < 0.72) {
      let w = random() * size;
      let i = 0;
      while ((w -= sizes[i]!) > 0 && i < hubs.length - 1) i++;
      from = hubs[i]!;
    }
    let [x, y, z] = from;
    let way = random() * 2 * Math.PI;
    const mean = Math.max(1, p.branch - 3);
    for (let n = 3 + Math.floor(-Math.log(1 - random()) * mean); n > 0 && gates.length < onBranches; n--) {
      const ahead = [way, way + 0.3, way - 0.3, way + normal() * 0.5].map((h) => ({ h, g: good(x + Math.cos(h) * 1400, y + Math.sin(h) * 1400) * (0.7 + random() * 0.6) }));
      way = ahead.reduce((a, b) => (b.g > a.g ? b : a)).h + normal() * 0.1;
      const step = p.step * Math.exp(normal() * 0.5);
      x += Math.cos(way) * step;
      y += Math.sin(way) * step;
      z += normal() * step * 0.15;
      if (good(x, y) < 0.012 && random() < 0.5) break;
      put([x, y, z], 'branch');
    }
  }
  const upToAlone = upTo(p.roads + p.branches + p.alone);
  while (gates.length < upToAlone) anywhere('alone');
  // The moved ones: tight crowds round the hub nearest to each lord's home, whatever the roads do.
  const domains = lords.slice(0, Math.max(1, p.domains)).map(({ name, at: [x, y] }) => ({ name, at: hubs.reduce((a, b) => (Math.hypot(b[0] - x, b[1] - y) < Math.hypot(a[0] - x, a[1] - y) ? b : a)) }));
  while (domains.length === 0 && gates.length < total + canon.length) anywhere('alone');
  while (gates.length < total + canon.length) {
    const d = domains[Math.floor(random() * domains.length)]!;
    const [far, way] = [-Math.log(1 - random()) * 900, random() * 2 * Math.PI];
    put([d.at[0] + Math.cos(way) * far, d.at[1] + Math.sin(way) * far, d.at[2] + normal() * 250], 'moved', d.name);
  }
  twins();
  return { gates, hubs, roads };
}
