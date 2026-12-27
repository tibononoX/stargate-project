// What the Tel'tak's HUD tells of in its mockup: a star, its planets, their moons, this world's places, the options; the ground under a hover. Samples, but laid out as the game
// has them (rust/desk/src/displays/go/tree.rs, options.rs); the land and the way it flies are the jumper's mockup's (land.js, flown.js).
(() => {
  'use strict';
  const { V } = window.SOLIDS, { clamp } = window.LAND, { soft } = window.HAND, { F, R } = window.FLOWN, L = window.LAND;
  const num = (v, n = 0) => v.toLocaleString('en', { minimumFractionDigits: n, maximumFractionDigits: n });
  const far = (km) => (km < 0.995 ? `${Math.round(km * 1000)} m` : km < 9.95 ? `${num(km, 1)} km` : km < 299792 ? `${num(km)} km` : `${num(km / 299792.458)} ls`), high = (km) => `${num(Math.round(km * 1000))} m`;
  const time = (s) => { const t = Math.max(0, Math.round(s)); return t < 60 ? `${t} s` : t < 3600 ? `${Math.floor(t / 60)} min${t % 60 && t < 1200 ? ` ${t % 60} s` : ''}` : `${Math.floor(t / 3600)} h ${Math.round(t % 3600 / 60)} min`; };
  const STAR = 'Sco 214306', LS = 299792.458;
  // (`sky`: which of the flown world's bodies it is; `up`: how far round and how high it stands seen from the ground.)
  const SKY = [
    { n: STAR, kind: 'star', deep: 0, f: ['A star, K2', '4,900 K'], km: 498 * LS, look: 'star' }, { n: `${STAR} 1`, kind: 'planet', deep: 1, f: ['Bare rock, no air', '0.4 g'], km: 510 * LS, sky: 'Planet 1', up: [1.4, 0.6] },
    { n: `${STAR} 2`, kind: 'planet', deep: 1, f: ['Ice, thin air', '0.7 g'], km: 406 * LS, sky: 'Planet 3', up: [-0.12, 0.40] }, { n: `${STAR} 2a`, kind: 'moon', deep: 2, f: ['Bare rock, no air', '0.1 g'], km: 406 * LS, sky: 'Planet 3', up: [-0.13, 0.41] },
    { n: `${STAR} 3`, kind: 'world', deep: 1, f: ['The world you are on', '1.0 g, air to breathe'], km: 0, here: true }, { n: `${STAR} 3a`, kind: 'moon', deep: 2, f: ['Bare rock, no air', '0.16 g'], km: 99301, sky: 'Moon I', up: [0.32, 0.30] }, { n: `${STAR} 3b`, kind: 'moon', deep: 2, f: ['Ice, no air', '0.09 g'], km: 198107, sky: 'Moon II', up: [-2.2, 0.5] },
    { n: `${STAR} 3c`, kind: 'moon', deep: 2, f: ['Bare rock, no air', '0.05 g'], km: 244170, sky: 'Moon III', up: [2.4, 0.3] }, { n: `${STAR} 4`, kind: 'planet', deep: 1, f: ['Gas, 9 moons', '1.1 g'], km: 1204 * LS, sky: 'Planet 4', up: [-1.3, 0.7], look: 'gas' }, { n: `${STAR} 5`, kind: 'planet', deep: 1, f: ['Gas, 31 moons', '2.3 g'], km: 2360 * LS, sky: 'Planet 5', up: [2.9, 0.2], look: 'gas' },
  ];
  const OPTIONS = [
    ['Screens', ['centre', 'sides'], ['Both over the middle, or one at', 'each side and the middle free.']],
    ['Ground avoidance', ['on', 'off'], ['In flight, climbs over hills and', 'treetops ahead by itself.']], ['Auto-approach', ['on', 'off'], ['With a place picked, let go of the', 'stick: it flies there and stops.']], ['HUD brightness', ['100 %', '125 %', '50 %', '75 %'], ['Less for the night, more for snow', 'and bright skies.']],
    ['World names', ['all', 'looked at', 'off'], ['The name over planets, moons', 'and stars.']], ['Orbit lines', ['on', 'off'], ['In space, a thin line for the way', 'each body goes round.']], ['Ground marks', ['all', 'landing', 'off'], ['The landing outline, ridges and', 'names, laid on the land itself.']], ['Outside HUD', ['on', 'off'], ['The same tablet in the view from', 'outside, smaller.']],
  ];

  // ---------- The ground under a hover, metres round where it began; what stands there ----------
  const ground = (x, z) => 1.7 * Math.sin(x / 23 + 0.6) * Math.cos(z / 19 - 0.4) + 0.5 * Math.sin(x / 7.1 + z / 9.3) + 4.6 * soft(clamp((Math.hypot(x + 46, z + 34) < 46 ? 46 - Math.hypot(x + 46, z + 34) : 0) / 40));
  const ROCKS = [[-17, -7, 2.6, 4.2], [19, -19, 3.2, 6.4], [24, 9, 2.2, 3], [-9, 26, 2.8, 5], [9, -34, 2.4, 3.6], [-31, 14, 3.4, 6.8], [36, -4, 2.6, 5.2], [31, 30, 3, 4.6], [-22, -31, 2.4, 4], [4, 41, 2.2, 3.4]], GATE = [-14, -27];
  const inside = (p, x, z) => { let odd = false; for (let i = 0, j = p.length - 1; i < p.length; j = i++) if ((p[i][1] > z) !== (p[j][1] > z) && x < (p[j][0] - p[i][0]) * (z - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0]) odd = !odd; return odd; };
  const off = (p, x, z) => { let best = 1e9; for (let i = 0, j = p.length - 1; i < p.length; j = i++) { const [a, b] = [p[j], p[i]], [dx, dz] = [b[0] - a[0], b[1] - a[1]], t = clamp(((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)); best = Math.min(best, Math.hypot(x - a[0] - dx * t, z - a[1] - dz * t)); } return inside(p, x, z) ? -best : best; };
  const PRINT = window.TELTAK.PRINT;
  // Why it may not be set down there, or nothing: what stands in its room, or a slope of over 15°.
  const why = (x, z) => { if (ROCKS.some(([a, b, r]) => off(PRINT, a - x, b - z) < r + 0.5) || off(PRINT, GATE[0] - x, GATE[1] - z) < 4) return 'A rock in the way'; const h = [[0, -10], [5, 0], [-5, 0], [6, 8], [-6, 8]].map(([a, b]) => ground(x + a, z + b)); return Math.max(...h) - Math.min(...h) > 3.4 ? 'Too steep' : null; };
  const spots = (x, z) => { const l = [], c = 5; for (let i = -7; i <= 7; i++) for (let j = -7; j <= 7; j++) { const p = [Math.round(x / c + i) * c, Math.round(z / c + j) * c], d = Math.hypot(p[0] - x, p[1] - z); if (d < 36 && !why(...p)) l.push({ x: p[0], z: p[1], d }); } l.sort((a, b) => a.d - b.d); const o = []; for (const s of l) if (o.length < 4 && o.every((q) => Math.hypot(q.x - s.x, q.z - s.z) > 14)) o.push(s); return o; };

  window.PLACES = { STAR, SKY, OPTIONS, ground, ROCKS, GATE, why, spots, num, far, high, time };
})();
