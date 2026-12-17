// A gate's own point of origin from its seed: a main shape in flared strokes, then one or two marks where it leaves room. In a square 100 wide.
function originSymbol(seed) {
  let a = Math.imul(seed ^ 0x5bd1e995, 0x9e3779b1) >>> 0;
  const r = () => { a = (a + 0x6d2b79f5) >>> 0; let t = Math.imul(a ^ (a >>> 15), a | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  const pick = (l) => l[Math.floor(r() * l.length)], near = (v, by) => v + (r() - 0.5) * 2 * by, n = (v) => v.toFixed(1);
  let out = ''; const W = 9.5;
  const flare = (p, q) => { const d = Math.hypot(p[0] - q[0], p[1] - q[1]), u = [(p[0] - q[0]) / d, (p[1] - q[1]) / d], v = [-u[1], u[0]]; const at = (k, s) => n(p[0] + u[0] * k + v[0] * s) + ' ' + n(p[1] + u[1] * k + v[1] * s); out += `<path d="M${at(-12, W / 2 - 0.2)}L${at(3, 9)}L${at(3, -9)}L${at(-12, 0.2 - W / 2)}Z"/>`; };
  const line = (pts, ends = 3) => { out += `<path d="M${pts.map((p) => p.map(n).join(' ')).join('L')}${ends === 4 ? 'Z' : ''}" fill="none" stroke="currentColor" stroke-width="${W}" stroke-linejoin="miter"/>`; if (ends & 1) flare(pts[0], pts[1]); if (ends & 2) flare(pts.at(-1), pts.at(-2)); };
  const marks = { sun: (x, y) => (out += `<circle cx="${n(x)}" cy="${n(y)}" r="9"/>`), ring: (x, y) => (out += `<circle cx="${n(x)}" cy="${n(y)}" r="8" fill="none" stroke="currentColor" stroke-width="5.5"/>`), moon: (x, y) => (out += `<path d="M${n(x - 10)} ${n(y - 5)}A10.5 10.5 0 1 0 ${n(x + 10)} ${n(y - 5)}A12 12 0 0 1 ${n(x - 10)} ${n(y - 5)}Z"/>`), wedge: (x, y) => (out += `<path d="M${n(x - 9)} ${n(y - 7)}L${n(x + 9)} ${n(y - 7)}L${n(x)} ${n(y + 10)}Z"/>`), gem: (x, y) => (out += `<path d="M${n(x)} ${n(y - 10)}L${n(x + 8)} ${n(y)}L${n(x)} ${n(y + 10)}L${n(x - 8)} ${n(y)}Z"/>`) };
  const j = near(0, 6), k = near(0, 5);
  // Each: its strokes, then the places it leaves free (one mark in a pair's, the same both sides).
  const shapes = [
    () => (line([[18, 88], [50 + j, 36 + k], [82, 88]]), [[[50 + j, 13]], [[50 + j * 0.5, 76]]]),
    () => (line([[50, 90], [50, 52]], 1), line([[20, 22 + k], [50, 54], [80, 22 - k]]), [[[50, 20]], [[24, 72], [76, 72]]]),
    () => (line([[20, 88], [26, 44], [50, 26 + k], [74, 44], [80, 88]]), [[[50, 60]], [[50, 84]]]),
    () => (line([[16, 34 + k], [32, 84], [68, 84], [84, 34 - k]]), [[[50, 54]], [[50, 26]]]),
    () => (line([[30 + j, 12], [30, 88]]), line([[70 - j, 12], [70, 88]]), line([[30, 50 + k], [70, 50 - k]], 0), [[[50, 24]], [[50, 76]]]),
    () => (line([[14, 78], [86, 78]]), [[[50, 46]], [[20, 54], [80, 54]], [[50, 18]]]),
    () => (line([[50, 12], [84, 50 + k], [50, 88], [16, 50 - k]], 4), [[[50, 50]]]),
    () => (line([[22, 20], [60 + j, 34], [38 + j, 62], [80, 84]]), [[[80, 46]], [[18, 62]]]),
    () => (line([[26, 14], [26, 86], [82, 86]]), line([[26, 50 + k], [58, 38 + k]], 2), [[[66, 64]], [[74, 18]]]),
    () => (line([[14, 30 + k], [50, 52], [86, 30 - k]]), line([[26, 74], [50, 88], [74, 74]]), [[[50, 22]]]),
  ];
  const free = pick(shapes)(); const many = 1 + (r() < 0.45 ? 1 : 0);
  for (let i = 0; i < many && free.length; i++) { const kind = pick(Object.keys(marks)); for (const p of free.splice(Math.floor(r() * free.length), 1)[0]) marks[kind](p[0], p[1]); }
  const turn = pick([0, 0, 0, 180, -12, 10]);
  return `<g fill="currentColor" transform="rotate(${turn} 50 50)">${out}</g>`;
}
