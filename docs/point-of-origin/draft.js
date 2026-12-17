// A gate's own point of origin, drawn from its seed (a draft: docs/backlog/01-before-the-cutover.md). In a square 100 wide, in the glyphs' own style: of the 40, 27 are of one
// piece, of one to four strokes, lopsided, leaning, uneven in thickness, their ends flared: a few stars joined up. So a path that bends, an arc, a path with a branch, a
// loop with a tail, a line broken, a long ring, two side by side, a frame as a bone, wedges alone (`starsOf`); one in six has a small piece apart; one in twenty-five is of a rarer kind, more of a picture (`partsOf`). Drawn again while too like one of the 40.
// Pure: the same seed, the same symbol, on the server and in the browser.
export const WIDE = 9.5;
/** The rarer kind's. Its parts: { line, wide, ends (1 its first end flared, 2 its last), closed }, { disc: [x, y, r] }, { ring: [x, y, r, wide] }, { area: points }. */
function partsOf(r) {
  const parts = [];
  const pick = (l) => l[Math.floor(r() * l.length)], near = (v, by) => v + (r() - 0.5) * 2 * by;
  const line = (line, ends = 3, closed = false, wide = WIDE) => parts.push({ line, ends, closed, wide });
  const arc = (x, y, R, from, to, n = 10) => Array.from({ length: n + 1 }, (_, i) => { const a = ((from + ((to - from) * i) / n) * Math.PI) / 180; return [x + R * Math.cos(a), y + R * Math.sin(a)]; });
  const moon = (x, y, s, up) => parts.push({ area: [...arc(x, y, 11 * s, up ? 180 : 0, up ? 360 : 180, 10), ...arc(x, y + (up ? 7 : -7) * s, 13 * s, up ? -32 : 32, up ? -148 : 148, 10)] });
  const marks = {
    sun: (x, y) => parts.push({ disc: [x, y, 9] }),
    ring: (x, y) => parts.push({ ring: [x, y, 8, 5.5] }),
    moon: (x, y) => moon(x, y, 1, false),
    arch: (x, y) => moon(x, y, 1, true),
    wedge: (x, y) => parts.push({ area: [[x - 9, y - 7], [x + 9, y - 7], [x, y + 10]] }),
    peak: (x, y) => parts.push({ area: [[x - 9, y + 7], [x + 9, y + 7], [x, y - 10]] }),
    gem: (x, y) => parts.push({ area: [[x, y - 10], [x + 8, y], [x, y + 10], [x - 8, y]] }),
    block: (x, y) => parts.push({ area: [[x - 7, y - 7], [x + 7, y - 7], [x + 7, y + 7], [x - 7, y + 7]] }),
    bar: (x, y) => parts.push({ area: [[x - 10, y - 3.5], [x + 10, y - 3.5], [x + 10, y + 3.5], [x - 10, y + 3.5]] }),
    bars: (x, y) => [-5.5, 5.5].forEach((d) => parts.push({ area: [[x - 9, y + d - 2.8], [x + 9, y + d - 2.8], [x + 9, y + d + 2.8], [x - 9, y + d + 2.8]] })),
    dots: (x, y) => [-8.5, 8.5].forEach((d) => parts.push({ disc: [x + d, y, 5] })),
  };
  const [j, k, l] = [near(0, 7), near(0, 6), near(0, 6)];
  // Each draws its strokes and gives the places it leaves free (two together: the same mark on both sides).
  const shapes = {
    peak: () => (line([[18, 88], [50 + j, 36 + k], [82, 88]]), [[[50 + j, 13]], [[50, 78]]]),
    fork: () => (line([[50, 90], [50, 52]], 1), line([[20, 22 + k], [50, 54], [80, 22 - k]]), [[[50, 20]], [[24, 74], [76, 74]]]),
    house: () => (line([[20, 88], [26, 44], [50, 26 + k], [74, 44], [80, 88]]), [[[50, 58]], [[50, 84]]]),
    cup: () => (line([[16, 34 + k], [32, 84], [68, 84], [84, 34 - k]]), [[[50, 56]], [[50, 26]]]),
    gate: () => (line([[28 + j, 12], [30, 88]]), line([[72 - j, 12], [70, 88]]), line([[30, 50 + k], [70, 50 + l]], 0), [[[50, 24]], [[50, 78]]]),
    gem: () => (line([[50, 12], [84, 50 + k], [50, 88], [16, 50 + l]], 0, true), [[[50, 50]]]),
    bolt: () => (line([[22, 20], [62 + j, 32], [38 + j, 64], [80, 84]]), [[[82, 46]], [[18, 62]]]),
    branch: () => (line([[26, 14], [26, 86], [82, 86]]), line([[26, 50 + k], [58, 38 + l]], 2), [[[64, 64]], [[76, 18]]]),
    wings: () => (line([[14, 30 + k], [50, 52], [86, 30 - k]]), line([[26, 74], [50, 90], [74, 74]]), [[[50, 22]]]),
    ladder: () => (line([[34, 12], [34 + j, 88]]), line([[34, 34 + k], [78, 26]], 2), line([[34 + j / 2, 62 + l], [78, 70]], 2), [[[66, 48]], [[14, 50]]]),
    trident: () => (line([[50, 90], [50, 14]]), line([[18, 24 + k], [24, 58], [76, 58], [82, 24 - k]]), [[[24, 82], [76, 82]]]),
    hook: () => (line([[24, 88], [24, 30 + k], [56, 16], [80, 42 + l], [60, 62]]), [[[52, 42]], [[66, 84]]]),
    anvil: () => (line([[16, 20], [84, 20]]), line([[50, 20], [50, 62]], 0), line([[26, 88], [50, 60 + k], [74, 88]]), [[[24, 46], [76, 46]]]),
    sickle: () => (line(arc(50, 50 + k / 2, 33, 130, 400, 14)), [[[50, 50 + k / 2]], [[56, 90]]]),
    bow: () => (line(arc(50, 22, 42, 160, 20, 10)), line([[50, 64], [50, 92]], 2), [[[50, 34]], [[22, 82], [78, 82]]]),
    tower: () => (line([[30, 88], [38, 14]]), line([[70, 88], [62, 14]]), line([[26, 14], [74, 14]]), [[[50, 42]], [[50, 76]]]),
    cross: () => (line([[20, 18 + k], [80, 84]]), line([[80, 18 + l], [20, 84]]), [[[50, 18]], [[18, 50], [82, 50]], [[50, 86]]]),
    steps: () => (line([[12, 84], [34, 84], [34, 58 + k / 2], [58, 58 + k / 2], [58, 32], [86, 32]]), [[[26, 32]], [[76, 70]]]),
    kite: () => (line([[50, 12], [78, 42 + k], [50, 62], [22, 42 + k]], 0, true), line([[50, 62], [50 + j, 92]], 2), [[[50, 40 + k / 2]], [[24, 78], [76, 78]]]),
    flag: () => (line([[28, 12], [28, 90]]), line([[28, 18], [80, 36 + k], [28, 56]], 0), [[[48, 37]], [[62, 76]]]),
    river: () => (line([[12, 38 + k], [34, 22], [62, 42], [88, 24 + l]]), line([[12, 68 + k], [34, 52], [62, 72], [88, 54 + l]]), [[[50, 92]], [[50, 10]]]),
    jaw: () => (line([[78, 14], [30, 26 + k], [22, 50], [30, 74 + l], [78, 86]]), [[[52, 50]], [[80, 50]]]),
    heron: () => (line([[18, 30 + k], [44, 14], [56, 46], [42, 88]]), line([[56, 46], [86, 60 + l]], 2), [[[24, 60]], [[78, 26]]]),
    pillars: () => (line([[22, 88], [22, 30 + k]]), line([[50, 88], [50, 14]]), line([[78, 88], [78, 30 + k]]), [[[36, 12], [64, 12]].slice(0, r() < 0.5 ? 2 : 0)].filter((p) => p.length)),
  };
  // The rarer: no strokes of the common kind, one symbol in eight, none quite the same twice.
  const some = (from, to) => from + Math.floor(r() * (to - from + 1));
  const rare = {
    stripes: () => { const n = some(4, 7), wide = near(29, 5); for (let i = 0; i < n; i++) { const [t, b] = [i / n, (i + 0.6) / n]; const x = (v) => wide * (1 - v); parts.push({ area: [[50 - x(t), 12 + 78 * t + 3], [50 + x(t), 12 + 78 * t - 3], [50 + x(b), 12 + 78 * b - 3], [50 - x(b), 12 + 78 * b + 3]] }); } },
    dawn: () => { const n = some(3, 6), R = some(12, 18); parts.push(r() < 0.6 ? { disc: [50, 56, R] } : { ring: [50, 56, R - 3, 7] }); for (let i = 0; i < n; i++) { const a = Math.PI * (1.1 + (0.8 * i) / (n - 1)); line([[50 + 42 * Math.cos(a), 56 + 42 * Math.sin(a)], [50 + 25 * Math.cos(a), 56 + 25 * Math.sin(a)]], r() < 0.5 ? 1 : 0, false, 7); } if (r() < 0.8) line([[14, 88], [86, 88]]); },
    orbits: () => { parts.push({ ring: [50, 50, 35, 7] }); marks[pick(['sun', 'gem', 'wedge', 'block', 'ring'])](50, 50); const n = some(1, 4); let a = r() * 6.283; for (let i = 0; i < n; i++, a += 0.9 + r() * 1.4) parts.push({ disc: [50 + 35 * Math.cos(a), 50 + 35 * Math.sin(a), near(9, 2.5)] }); },
    moons: () => { const n = some(2, 6), from = r() * 6.283, full = r() < 0.5; marks[pick(['sun', 'gem', 'block', 'ring', 'peak'])](50, 50); for (let i = 0; i < n; i++) { const a = from + (i * 6.283) / n, [x, y] = [50 + 33 * Math.cos(a), 50 + 33 * Math.sin(a)]; parts.push(full || (i === 0 && n > 2) ? { disc: [x, y, n > 4 ? 8 : 10] } : { ring: [x, y, n > 4 ? 6.5 : 8.5, 5] }); } },
    pyramid: () => { const n = some(3, 5), wide = near(38, 7), top = some(5, 14), high = 72 / n; for (let i = 0; i < n; i++) { const h = top + ((wide - top) * i) / (n - 1), y = 24 + high * i; parts.push({ area: [[50 - h, y], [50 + h, y], [50 + h + 4, y + high * 0.68], [50 - h - 4, y + high * 0.68]] }); } if (r() < 0.7) marks[pick(['sun', 'ring', 'moon', 'gem'])](50, 8); },
    eye: () => { line([[10, 50 + l], [50, 24 + k], [90, 50 - l], [50, 76 - k]], 0, true); marks[pick(['sun', 'ring', 'gem', 'block'])](50, 50); const n = some(0, 3); for (let i = 0; i < n; i++) line([[50 + (i - (n - 1) / 2) * 22, 96], [50 + (i - (n - 1) / 2) * 18, 82]], 1, false, 7); },
    star: () => { const n = some(3, 5), from = r(); const [A, B] = [near(40, 4), near(30, 7)]; for (let i = 0; i < n; i++) { const a = from + (i * Math.PI) / n, R = i % 2 ? B : A; line([[50 - R * Math.cos(a), 50 - R * Math.sin(a)], [50 + R * Math.cos(a), 50 + R * Math.sin(a)]], 3, false, 7); } },
    comet: () => { parts.push({ disc: [70, 28, 14] }); for (const [d, long] of [[-14, near(52, 8)], [0, near(66, 6)], [14, near(52, 8)]]) line([[62 + d * 0.7, 40 + d * 0.7], [62 + d * 0.7 - long * 0.72, 40 + d * 0.7 + long * 0.72]], 2, false, 7); },
  };
  let kind;
  if (r() < 1 / 8) rare[(kind = pick(Object.keys(rare)))]();
  else {
    const free = shapes[(kind = pick(Object.keys(shapes)))]();
    const many = [1, 1, 2, 2, 3][Math.floor(r() * 5)];
    for (let i = 0; i < many && free.length; i++) {
      const mark = pick(Object.keys(marks));
      for (const [x, y] of free.splice(Math.floor(r() * free.length), 1)[0]) marks[mark](x, y);
    }
  }
  // Turned over or leant, as a whole (never leant, those of crossing strokes: small, they read as another shape).
  const UPRIGHT = ['trident', 'ladder', 'cross', 'steps', 'anvil', 'pyramid'];
  const [flip, over] = [r() < 0.5, kind !== 'dawn' && r() < 0.3], lean = pick([0, 0, 0, -14, 12, 24, -24]) * (r() < 0.7 && !UPRIGHT.includes(kind) ? 1 : 0) * (Math.PI / 180);
  const at = ([x, y]) => { const [u, v] = [(x - 50) * (flip ? -1 : 1), (y - 50) * (over ? -1 : 1)]; return [50 + u * Math.cos(lean) - v * Math.sin(lean), 50 + u * Math.sin(lean) + v * Math.cos(lean)]; };
  return { kind, parts: parts.map((p) => (p.line ? { ...p, line: p.line.map(at) } : p.area ? { area: p.area.map(at) } : p.disc ? { disc: [...at(p.disc), p.disc[2]] } : { ring: [...at(p.ring), p.ring[2], p.ring[3]] })) };
}
/** How far a piece of a stroke is from another, from their points. */
const gap = (a, b) => {
  let least = 1e9;
  for (let i = 0; i <= 6; i++) for (let j = 0; j <= 6; j++) { const [s, t] = [i / 6, j / 6]; least = Math.min(least, Math.hypot(a[0][0] + (a[1][0] - a[0][0]) * s - b[0][0] - (b[1][0] - b[0][0]) * t, a[0][1] + (a[1][1] - a[0][1]) * s - b[0][1] - (b[1][1] - b[0][1]) * t)); }
  return least;
};
const pieces = (path) => path.slice(1).map((p, i) => [path[i], p]);
/**
 * The common kind: strokes as of stars joined up. Its lines first, then set in its square, then as thick as each star has it (so many corners a piece, `area`).
 */
function starsOf(r) {
  const between = (a, b) => a + r() * (b - a), one = () => (r() < 0.5 ? -1 : 1);
  const on = (p, way, long) => [p[0] + Math.cos(way) * long, p[1] + Math.sin(way) * long];
  const wayOf = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]);
  // (So many of each in a hundred, as the ring has them, more or less.)
  const MANY = { path: 20, branch: 15, loop: 10, arc: 8, wedge: 8, broken: 11, ring: 7, twin: 7, bone: 14, body: 5, wedges: 3, glass: 3 };
  let u = r() * Object.values(MANY).reduce((a, b) => a + b, 0);
  const kind = Object.keys(MANY).find((k) => (u -= MANY[k]) < 0) ?? 'path';
  /** How near two of its pieces may come, and how short one may be. */
  const [NEAR, SHORT] = { twin: [13, 12], bone: [11, 8], ring: [13, 7], broken: [8, 9] }[kind] ?? [17, 16];
  for (let go = 0; go < 60; go++) {
    let way = between(0, 6.283);
    /** Its lines: each a path, closed or not, its ends flared (1 the first, 2 the last). */
    const lines = [];
    const path = (from, n, turns) => { const out = [from]; for (let i = 0; i < n; i++) { out.push(on(out.at(-1), way, between(24, 52))); way += turns(i); } return out; };
    if (kind === 'arc') {
      const bend = one() * between(0.5, 1.5), n = 8, curve = [[0, 0]];
      for (let i = 0; i < n; i++) curve.push(on(curve.at(-1), (way += bend / n), 11));
      // (Half of them with a straight piece on, as a ladle's.)
      if (r() < 0.6) curve.push(on(curve.at(-1), way - one() * between(0.6, 1.5), between(22, 38)));
      lines.push({ path: curve, ends: 3 });
    } else if (kind === 'path') {
      // (From one side to the other, or curling round: a hook, an open shape.)
      const curls = r() < 0.5, side = one();
      lines.push({ path: path([0, 0], 2 + Math.floor(r() * 3), (i) => (curls ? side : side * (i % 2 ? -1 : 1)) * between(0.55, 1.75)), ends: 3 });
    } else if (kind === 'branch') {
      const side = one(), main = path([0, 0], 2 + Math.floor(r() * 2), (i) => side * (i % 2 ? -1 : 1) * between(0.4, 1.3));
      lines.push({ path: main, ends: 3 });
      const at = 1 + Math.floor(r() * (main.length - 2)), [a, p, b] = [main[at - 1], main[at], main[at + 1]];
      // (Out on the side its bend leaves open.)
      const out = wayOf([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], p) + between(-0.5, 0.5), first = on(p, out, between(22, 38));
      lines.push({ path: r() < 0.3 ? [p, first, on(first, out + one() * between(0.7, 1.4), between(18, 28))] : [p, first], ends: 2 });
    } else if (kind === 'loop') {
      const n = r() < 0.55 ? 3 : 4, from = way, loop = Array.from({ length: n }, (_, i) => on([0, 0], from + ((i + between(-0.2, 0.2)) * 6.283) / n, between(22, 44)));
      lines.push({ path: loop, closed: true, ends: 0 });
      // (A bare triangle is one of the glyphs': always a tail.)
      if (n === 3 || r() < 0.75) { const c = Math.floor(r() * n), tail = wayOf([0, 0], loop[c]) + between(-0.7, 0.7), first = on(loop[c], tail, between(20, 36)); lines.push({ path: r() < 0.4 ? [loop[c], first, on(first, tail + one() * between(0.7, 1.5), between(18, 28))] : [loop[c], first], ends: 2 }); }
    } else if (kind === 'broken') {
      // (A long bent line, broken at one or two of its bends.)
      const n = 3 + Math.floor(r() * 3), side = one(), whole = path([0, 0], n, (i) => side * (i % 2 ? -1 : 1) * between(0.5, 1.5)), breaks = new Set([1 + Math.floor(r() * (n - 1)), r() < 0.55 ? 1 + Math.floor(r() * (n - 1)) : -1]);
      let from = [whole[0]], first = 1;
      for (let i = 1; i <= n; i++) {
        if (!breaks.has(i)) { from.push(whole[i]); continue; }
        lines.push({ path: [...from, on(whole[i], wayOf(whole[i], whole[i - 1]), 7)], ends: first });
        [from, first] = [[on(whole[i], wayOf(whole[i], whole[i + 1]), 7)], 0];
      }
      lines.push({ path: from, ends: first + 2 });
    } else if (kind === 'ring') {
      // (A long loop, rounded off by its many corners.)
      const n = 6 + Math.floor(r() * 3), [A, B] = [40, between(13, 21)];
      lines.push({ path: Array.from({ length: n }, (_, i) => { const t = ((i + between(-0.16, 0.16)) * 6.283) / n, k = between(0.86, 1.1); return on(on([0, 0], way, A * k * Math.cos(t)), way + 1.571, B * k * Math.sin(t)); }), closed: true, ends: 0 });
      if (r() < 0.3) lines.push({ path: [lines[0].path[0], on(lines[0].path[0], way + between(-0.5, 0.5), between(18, 28))], ends: 2 });
    } else if (kind === 'twin') {
      // (Two side by side, joined at an end or not.)
      const long = between(60, 78), off = between(20, 28) * one(), bend = between(-0.5, 0.5), a = [[0, 0], on([0, 0], way, long * between(0.4, 0.6))];
      a.push(on(a[1], way + bend, long * 0.5));
      const b = a.slice(r() < 0.5 ? 0 : 1).map((p) => on(on(p, way + 1.571, off * between(0.85, 1.15)), way, between(-5, 5)));
      const joined = r() < 0.5;
      if (joined) lines.push({ path: [...a, ...[...b].reverse()], ends: 3 });
      else lines.push({ path: a, ends: 3 }, { path: b, ends: 3 });
    } else if (kind === 'bone') {
      // (Two bowed at one another, held by bars or by what lies between.)
      const t = (x, y) => on(on([0, 0], way, x), way + 1.571, y), [w, mid] = [between(17, 24), between(7, 10)], bow = (k) => [t(-40, k * w * between(0.85, 1.1)), t(-13, k * mid), t(13, k * mid), t(40, k * w * between(0.85, 1.1))];
      const [a, b] = [bow(1), bow(-1)], held = r();
      if (held < 0.45) lines.push({ path: [...a, ...[...b].reverse()], closed: true, ends: 0 });
      else if (held < 0.75) lines.push({ path: [...a.slice(0, 2), b[1], b[0]], ends: 3 }, { path: [a[3], a[2], b[2], b[3]], ends: 3 });
      else lines.push({ path: a, ends: 3 }, { path: b, ends: 3 });
    } else if (kind === 'body') {
      // (A solid body on two legs, or with two arms.)
      const t = (x, y) => on(on([0, 0], way, x), way + 1.571, y), [a, b] = [between(13, 20), between(20, 28)], flat = [t(-a, between(-5, 5)), t(a, between(-5, 5)), t(b, -between(24, 32)), t(-b, -between(20, 30))];
      lines.push({ full: flat });
      for (const k of [-1, 1]) { const c = k < 0 ? flat[0] : flat[1], knee = on(c, way + 1.571 - k * between(0.1, 0.6), between(17, 24)); lines.push({ path: r() < 0.6 ? [c, knee, on(knee, way + 1.571 + k * between(-0.3, 0.8), between(17, 24))] : [c, knee], ends: 2 }); }
    } else if (kind === 'wedges') {
      const n = 2 + Math.floor(r() * 2), turn = between(0, 6.283);
      for (let i = 0; i < n; i++) { const c = on(on([0, 0], way, i * 34), way + 1.571, between(-9, 9)), big = between(11, 16); lines.push({ full: [0, 1, 2].map((k) => on(c, turn + k * 2.094 + between(-0.25, 0.25), big)) }); }
    } else if (kind === 'glass') {
      // (Two wedges point to point.)
      const t = (x, y) => on(on([0, 0], way, x), way + 1.571, y), lean = between(-10, 10);
      // (One piece, narrow at its waist.)
      const end = (k) => [1, -1].map((side) => t(k * between(26, 40), side * between(13, 24) + lean * k)), [l, m] = [end(-1), end(1)];
      lines.push({ full: [l[0], t(0, 3.5), m[0], m[1], t(0, -3.5), l[1]] });
      if (r() < 0.4) lines.push({ path: [l[0], on(l[0], way + between(2.2, 3), between(22, 32))], ends: 2 });
    } else {
      const base = between(26, 40), tip = on([0, 0], way, between(26, 40));
      lines.push({ full: [on([0, 0], way + 1.57, base / 2), on([0, 0], way - 1.57, base / 2), tip] });
      const out = r() < 0.5 ? way + 3.14 + between(-0.5, 0.5) : way + one() * between(1.1, 1.9), start = r() < 0.5 ? [0, 0] : tip;
      const first = on(start, start === tip ? way + between(-0.6, 0.6) : out, between(26, 46));
      lines.push({ path: r() < 0.6 ? [start, first, on(first, wayOf(start, first) + one() * between(0.6, 1.5), between(20, 36))] : [start, first], ends: 2 });
    }
    // (A stroke out of a solid piece starts well inside it, or it would touch it by a corner alone.)
    for (const l of lines)
      if (l.path) for (const { full } of lines) {
        if (!full || !full.some((p) => Math.hypot(p[0] - l.path[0][0], p[1] - l.path[0][1]) < 1e-6) && !(kind === 'wedge' && l.path[0][0] === 0 && l.path[0][1] === 0)) continue;
        const c = [0, 1].map((k) => full.reduce((t, p) => t + p[k], 0) / full.length), q = l.path[0];
        l.path = [[q[0] + (c[0] - q[0]) * 0.45, q[1] + (c[1] - q[1]) * 0.45], ...l.path.slice(1)];
        l.inside = true;
        break;
      }
    // Set in its square, as large as it goes.
    const all = lines.flatMap((l) => l.path ?? l.full), [x0, x1, y0, y1] = [Math.min(...all.map((p) => p[0])), Math.max(...all.map((p) => p[0])), Math.min(...all.map((p) => p[1])), Math.max(...all.map((p) => p[1]))];
    if (!['arc', 'twin', 'wedges'].includes(kind) && Math.min(x1 - x0, y1 - y0) < 0.3 * Math.max(x1 - x0, y1 - y0)) continue;
    const k = Math.min(kind === 'wedges' ? 1.1 : 9, 80 / Math.max(x1 - x0, y1 - y0)), set = (p) => [50 + (p[0] - (x0 + x1) / 2) * k, 50 + (p[1] - (y0 + y1) / 2) * k];
    for (const l of lines) { if (l.path) l.path = l.path.map(set); if (l.full) l.full = l.full.map(set); }
    // (No piece too near another it does not touch, nor too short, nor too sharp a bend: blots.)
    const bits = lines.flatMap((l) => (l.path && kind !== 'arc' ? pieces(l.closed ? [...l.path, l.path[0]] : l.path) : []));
    const touch = (a, b) => a.some((p) => b.some((q) => Math.hypot(p[0] - q[0], p[1] - q[1]) < 1e-6));
    const sharp = (a, b) => { const p = a.find((v) => b.some((q) => Math.hypot(v[0] - q[0], v[1] - q[1]) < 1e-6)), [c, d] = [a.find((v) => v !== p && Math.hypot(v[0] - p[0], v[1] - p[1]) > 1), b.find((v) => Math.hypot(v[0] - p[0], v[1] - p[1]) > 1)]; const w = Math.abs(wayOf(p, c) - wayOf(p, d)) % 6.283; return Math.min(w, 6.283 - w) < 0.78; };
    if (bits.some((a, i) => Math.hypot(a[0][0] - a[1][0], a[0][1] - a[1][1]) < SHORT || bits.slice(0, i).some((b) => (touch(a, b) ? sharp(a, b) : gap(a, b) < NEAR)))) continue;
    // As thick as it is at each star, uneven; its ends flared, some cut aslant.
    const parts = [], thick = between(9, 12) * ({ twin: 0.85, bone: 0.75, ring: 0.9, broken: 0.9 }[kind] ?? 1);
    for (const l of lines) {
      if (l.full) { parts.push({ area: l.full }); continue; }
      const n = l.path.length, [w0, w1_] = [thick * between(0.75, 1.3), thick * between(0.75, 1.3)],
        // (A curve from one thickness to another, smoothly; else each star its own.)
        wide = l.path.map((_, i) => (kind === 'arc' ? w0 + ((w1_ - w0) * i) / (n - 1) : thick * between(0.78, 1.3))), at = (i) => l.path[l.closed ? (i + n) % n : Math.min(n - 1, Math.max(0, i))];
      const sides = l.path.map((p, i) => {
        const [a, b] = [at(i - 1), at(i + 1)], w1 = a === p ? wayOf(p, b) : wayOf(a, p), w2 = b === p ? wayOf(a, p) : wayOf(p, b);
        const half = Math.atan2(Math.sin(w2 - w1), Math.cos(w2 - w1)) / 2, m = w1 + half + Math.PI / 2, long = wide[i] / 2 / Math.max(0.3, Math.cos(half));
        return [on(p, m, long), on(p, m, -long)];
      });
      for (let i = 0; i < (l.closed ? n : n - 1); i++) { const [a, b] = [sides[i], sides[(i + 1) % n]]; parts.push({ area: [a[0], b[0], b[1], a[1]] }); }
      for (const [end, p, q, w, v] of [[1, l.path[0], l.path[1], wide[0], wide[1]], [2, l.path.at(-1), l.path.at(-2), wide.at(-1), wide.at(-2)]]) {
        if (!(l.ends & end)) continue;
        const out = wayOf(q, p), back = on(p, out, -9), held = (w + ((v - w) * 9) / Math.max(9, Math.hypot(p[0] - q[0], p[1] - q[1]))) / 2 - 0.4, [big, lean] = [r() < 0.8 ? Math.max(w / 2, between(8, 10.5)) : w / 2, between(-3.5, 3.5)];
        parts.push({ area: [on(back, out + 1.57, held), on(on(p, out, 3 + lean), out + 1.57, big), on(on(p, out, 3 - lean), out - 1.57, big), on(back, out - 1.57, held)] });
      }
    }
    // One in six: a small wedge apart, where there is room.
    if (r() < 1 / 6 && !['wedges', 'broken', 'bone'].includes(kind)) {
      const far = (p) => Math.min(...parts.flatMap((q) => pieces([...q.area, q.area[0]]).map((b) => gap([p, p], b))));
      for (let t = 0; t < 30; t++) {
        const p = [between(12, 88), between(12, 88)], d = far(p);
        if (d < 15 || d > 24 || parts.some((q) => holds(q.area, p[0], p[1]))) continue;
        const w = between(0, 6.283);
        parts.push({ area: [0, 1, 2].map((i) => on(p, w + i * 2.094 + between(-0.25, 0.25), between(8, 11))) });
        break;
      }
    }
    return { kind, parts };
  }
  return null;
}
/** A flared end: its four corners, at p, the stroke coming from q. */
function flare(p, q, wide) {
  const d = Math.hypot(p[0] - q[0], p[1] - q[1]) || 1, u = [(p[0] - q[0]) / d, (p[1] - q[1]) / d], s = wide / WIDE;
  const at = (k, w) => [p[0] + u[0] * k - u[1] * w, p[1] + u[1] * k + u[0] * w];
  return [at(-12 * s, wide / 2 - 0.2), at(3 * s, 9 * s), at(3 * s, -9 * s), at(-12 * s, 0.2 - wide / 2)];
}
const flares = ({ line, ends, wide }) => [...(ends & 1 ? [flare(line[0], line[1], wide)] : []), ...(ends & 2 ? [flare(line.at(-1), line.at(-2), wide)] : [])];

/** How it looks at `SIDE` by `SIDE`, fitted to its square, 0 to 1 a cell, softened: what two symbols are compared by. */
export const SIDE = 20;
export function fitted(inside, box) {
  const out = new Float32Array(SIDE * SIDE), [x0, y0, x1, y1] = box, s = Math.max(x1 - x0, y1 - y0) / (SIDE - 4), [cx, cy] = [(x0 + x1) / 2, (y0 + y1) / 2];
  for (let j = 0; j < SIDE; j++) for (let i = 0; i < SIDE; i++) { let n = 0; for (const a of [0.25, 0.75]) for (const b of [0.25, 0.75]) if (inside(cx + (i + a - SIDE / 2) * s, cy + (j + b - SIDE / 2) * s)) n++; out[j * SIDE + i] = n / 4; }
  const soft = (from, step) => from.map((v, i) => { const x = step === 1 ? i % SIDE : Math.floor(i / SIDE); return 0.5 * v + 0.25 * (x > 0 ? from[i - step] : 0) + 0.25 * (x < SIDE - 1 ? from[i + step] : 0); });
  return soft(soft(soft(soft(out, 1), SIDE), 1), SIDE);
}
function holds(area, x, y) { let on = false; for (let i = 0, j = area.length - 1; i < area.length; j = i++) if (area[i][1] > y !== area[j][1] > y && x < ((area[j][0] - area[i][0]) * (y - area[i][1])) / (area[j][1] - area[i][1]) + area[i][0]) on = !on; return on; }
function seen(parts) {
  const areas = parts.flatMap((p) => (p.line ? flares(p) : p.area ? [p.area] : []));
  const bars = parts.flatMap((p) => (p.line ? p.line.slice(p.closed ? 0 : 1).map((b, i) => [p.closed ? p.line.at(i - 1) : p.line[i], b, p.wide / 2]) : []));
  const inside = (x, y) => areas.some((a) => holds(a, x, y)) || bars.some(([a, b, w]) => { const [u, v] = [b[0] - a[0], b[1] - a[1]]; const t = Math.min(1, Math.max(0, ((x - a[0]) * u + (y - a[1]) * v) / (u * u + v * v || 1))); return Math.hypot(x - a[0] - t * u, y - a[1] - t * v) < w; }) || parts.some((p) => (p.disc ? Math.hypot(x - p.disc[0], y - p.disc[1]) < p.disc[2] : p.ring ? Math.abs(Math.hypot(x - p.ring[0], y - p.ring[1]) - p.ring[2]) < p.ring[3] / 2 : false));
  let box = [1e9, 1e9, -1e9, -1e9];
  for (let y = -15; y <= 115; y += 1.5) for (let x = -15; x <= 115; x += 1.5) if (inside(x, y)) box = [Math.min(box[0], x), Math.min(box[1], y), Math.max(box[2], x), Math.max(box[3], y)];
  return fitted(inside, box);
}
/** How alike two are, 1 the same: their pictures' correlation. */
export function alike(a, b) {
  const mean = (v) => v.reduce((s, x) => s + x, 0) / v.length, [ma, mb] = [mean(a), mean(b)];
  let [ab, aa, bb] = [0, 0, 0];
  for (let i = 0; i < a.length; i++) { const [x, y] = [a[i] - ma, b[i] - mb]; ab += x * y; aa += x * x; bb += y * y; }
  return ab / Math.sqrt(aa * bb || 1);
}
/** Too like one of the glyphs past this, as it stands (the 40 are as like one another, up to 0.83) and turned any way round, as on the ring. */
export const TOO_LIKE = { upright: 0.7, any: 0.85 };
/**
 * A cross with its arms bent, either way round, at every lean: no gate's symbol may look like one, however it comes about. Told by its picture, and stricter than the glyphs.
 */
const NEVER = [1, -1].flatMap((way) => Array.from({ length: 9 }, (_, i) => {
  const [c, s] = [Math.cos((i * Math.PI) / 18), Math.sin((i * Math.PI) / 18)], at = (x, y) => [50 + x * c - y * s, 50 + x * s + y * c];
  return seen([0, 1, 2, 3].map((q) => { const t = (x, y) => [[x, y], [-y, x], [-x, -y], [y, -x]][q]; return { line: [[0, 0], [34, 0], [34, 34 * way]].map(([x, y]) => at(...t(x, y))), ends: 0, closed: false, wide: 10 }; }));
}));
/** Like one way round of it past this, and more so than the other by that: a star or a lattice is as like both, and is none. */
const NEVER_LIKE = { one: 0.56, more: 0.1 };
export function bent(look) {
  const way = (from) => Math.max(...NEVER.slice(from, from + 9).map((n) => alike(look, n)));
  const [left, right] = [way(0), way(9)];
  return { like: Math.max(left, right), more: Math.abs(left - right) };
}
export const isBent = (look) => ((b) => b.like > NEVER_LIKE.one && b.more > NEVER_LIKE.more)(bent(look));

/** Its draw so many tries on, whatever it looks like. */
export function firstOf(seed, tries = 0) {
  let a = Math.imul(seed ^ 0x5bd1e995 ^ Math.imul(tries, 0x27d4eb2f), 0x9e3779b1) >>> 0;
  const r = () => { a = (a + 0x6d2b79f5) >>> 0; let t = Math.imul(a ^ (a >>> 15), a | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  const { kind, parts } = (r() < 1 / 25 ? null : starsOf(r)) ?? partsOf(r);
  return { kind, parts, look: seen(parts) };
}
/** Its parts turned so far, radians, about its middle. */
const turned = (parts, by) => { const [c, s] = [Math.cos(by), Math.sin(by)], at = (p) => [50 + (p[0] - 50) * c - (p[1] - 50) * s, 50 + (p[0] - 50) * s + (p[1] - 50) * c]; return parts.map((p) => (p.line ? { ...p, line: p.line.map(at) } : p.area ? { area: p.area.map(at) } : p.disc ? { disc: [...at(p.disc), p.disc[2]] } : { ring: [...at(p.ring), p.ring[2], p.ring[3]] })); };
/** So many ways round it is compared with the glyphs: on the ring it is seen at any. */
const ROUND = 24;
/** The glyph it is most like, whichever way round, and how much: `upright`, as it stands; `any`, turned. */
export function nearest(parts, glyphs) {
  const out = { upright: 0, any: 0, glyph: -1, by: 0 };
  for (let i = 0; i < ROUND; i++) {
    const by = (i * 2 * Math.PI) / ROUND, look = seen(i ? turned(parts, by) : parts);
    glyphs.forEach((g, k) => { const v = alike(look, g); if (i === 0 && v > out.upright) out.upright = v; if (v > out.any) Object.assign(out, { any: v, glyph: k, by }); });
  }
  return out;
}
/** Its symbol: `glyphs`, the 40's own pictures (`fitted`), none of which it may look like. */
export function originOf(seed, glyphs = []) {
  for (let tries = 0; tries < 1000; tries++) {
    const o = firstOf(seed, tries);
    if (Math.max(0, ...glyphs.map((g) => alike(o.look, g))) > TOO_LIKE.upright || isBent(o.look)) continue;
    const like = glyphs.length ? nearest(o.parts, glyphs) : { any: 0 };
    if (like.any <= TOO_LIKE.any) return { ...o, like, tries };
  }
  throw new Error('no symbol for this seed');
}
/** It as SVG, in a square 100 wide. */
export function svgOf(parts) {
  const n = (v) => v.toFixed(1), path = (l) => `M${l.map((p) => p.map(n).join(' ')).join('L')}`;
  return `<g fill="currentColor">${parts.map((p) => (p.line ? `<path d="${path(p.line)}${p.closed ? 'Z' : ''}" fill="none" stroke="currentColor" stroke-width="${p.wide}" stroke-linejoin="miter"/>${flares(p).map((f) => `<path d="${path(f)}Z"/>`).join('')}` : p.area ? `<path d="${path(p.area)}Z" stroke="currentColor" stroke-width="1" stroke-linejoin="round"/>` : p.disc ? `<circle cx="${n(p.disc[0])}" cy="${n(p.disc[1])}" r="${p.disc[2]}"/>` : `<circle cx="${n(p.ring[0])}" cy="${n(p.ring[1])}" r="${p.ring[2]}" fill="none" stroke="currentColor" stroke-width="${p.ring[3]}"/>`)).join('')}</g>`;
}
