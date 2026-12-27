// The Tel'tak as a wire model, for its HUD's mockup: the curves of our own model (rust/forms/src/teltak/shape.rs), in its unit (1.32 m), its nose along +z, seen turned any way.
(() => {
  'use strict';
  const { V } = window.SOLIDS, { mix } = window.LAND, { lens, solid, drawn, rgba, CORAL, GOLD, IVORY } = window.HAND;
  const FRONT = [[0, 2.9, 1.98], [0.454, 2.795, 1.318], [0.88, 2.389, 0.832], [1.309, 1.75, 0.443], [1.75, 1.031, 0.077], [2.287, 0.269, -0.405], [2.856, -0.355, -0.972], [3.58, -1.03, -1.7]];
  const RIDGE = [[0, 5.6, -3.88], [0.846, 4.475, -4.539], [1.547, 3.514, -5.096], [2.072, 2.779, -5.518], [2.816, 1.711, -6.127], [3.561, 0.609, -6.747], [4.178, -0.328, -7.271], [4.63, -1.03, -7.66]];
  const BROW = [[0, 1.72, 4.5], [0.425, 1.494, 4.144], [1.069, 0.936, 3.522], [1.645, 0.331, 2.981], [2.287, -0.308, 2.464], [2.675, -0.654, 2.184], [3.1405, -1.034, 1.855], [3.83, -1.57, 1.3]];
  const LIP = [[4.1, -1.6, -2.07], [4.343, -1.621, -2.998], [4.614, -1.63, -4.027], [4.85, -1.628, -5.076], [4.998, -1.623, -6.101], [5.027, -1.619, -7.094], [4.92, -1.62, -8.03]];
  const BAND = [[3.58, -1.03, -1.7], [3.883, -1.039, -2.612], [4.181, -1.042, -3.614], [4.437, -1.04, -4.684], [4.6, -1.037, -5.699], [4.667, -1.033, -6.695], [4.63, -1.03, -7.66]];
  const NOSE = [[8, 0, -0.485, -0.485, -0.485], [7.6, 0.95, -0.715, -0.165, -0.828], [6.7, 1.32, -0.8, 0.025, -0.955], [5.6, 1.691, -0.96, 0.736, -1.04], [5, 1.878, -1.033, 1.412, -1.113], [4.4, 2.054, -1.113, 1.251, -1.193], [3.6, 2.28, -1.213, 1.0, -1.293]];
  const WING_FORE = [[[3.86, -1.83, 1.57], [4.708, -2.278, 0.992], [5.417, -2.674, 0.851], [5.8, -3.05, 1.07]], [[4.1, -1.62, -2.1], [4.996, -2.173, -2.687], [5.429, -2.566, -2.903], [5.85, -3.28, -2.98]]];
  const WING_AFT = [[[4.1, -1.62, -2.1], [4.996, -2.173, -2.687], [5.429, -2.566, -2.903], [5.85, -3.28, -3.04]], [[4.92, -1.65, -7.85], [5.249, -2.102, -7.009], [5.6, -2.76, -5.9], [5.84, -3.097, -3.908]]];
  const FOOT = -3.3;
  // What it is made of: strips of faces, each by its part; the wings' told apart as they go in.
  const faces = []; const strip = (a, b, part, n = 1) => { for (let k = 0; k < n; k++) { const at = (i, t) => a[i].map((v, j) => mix(v, b[i][j], t)); for (let i = 0; i + 1 < a.length; i++) for (const s of [1, -1]) faces.push({ part, s, p: [at(i, k / n), at(i + 1, k / n), at(i + 1, (k + 1) / n), at(i, (k + 1) / n)].map(([x, y, z]) => [x * s, y, z]) }); } };
  { const by = (k) => FRONT.map((p, i) => p.map((v, j) => mix(v, RIDGE[i][j], k))); strip(FRONT, by(0.84), 'shell', 4); strip(by(0.84), RIDGE, 'tail'); } strip(BROW, FRONT, 'brow', 2); strip(BAND, LIP, 'gold'); strip(LIP.map(([x, y, z]) => [x, y, z]), LIP.map(([x, , z]) => [x * 0.55, -2.0, z]), 'belly');
  { const ring = ([z, w, rim, top, foot]) => [[0, top, z], [w * 0.55, mix(top, rim, 0.42), z], [w, rim, z], [w * 0.8, foot, z], [0, foot, z]]; for (let i = 0; i + 1 < NOSE.length; i++) strip(ring(NOSE[i]), ring(NOSE[i + 1]), i > 2 ? 'glass' : 'nose'); }
  strip([[0, -1.3, 3.6], [2.28, -1.3, 3.6]], [[0, -2.0, -2.0], [2.4, -2.0, -2.0]], 'belly'); strip([[0, -2.0, -2.0], [2.4, -2.0, -2.0]], [[0, -2.0, -6.4], [2.7, -2.0, -8.0]], 'belly'); strip(WING_FORE[0], WING_FORE[1], 'fore', 2); strip(WING_AFT[0], WING_AFT[1], 'aft', 2);
  const HATCH = [[2.28, -2.9, 1.5], [2.28, -2.9, 0.5], [2.28, -1.5, 0.65], [2.28, -1.5, 1.35]];

  // `turned` puts a place of its own frame where it is seen in the picture's; `wings` out, 0 to 1; `hatch` open, 0 to 1; `glow` its engine's, along its tail, 0 to 1.
  const draw = (see, turned, { wings = 1, hatch = 0, glow = 0, lit = 0, c = CORAL, op = 1, skin = 'rgba(14,4,4,0.86)', w = 0.9, pen } = {}) => drawn(() => {
    const list = []; for (const f of faces) {
      const wing = f.part === 'fore' || f.part === 'aft', k = wing ? wings : 1; if (k < 0.04) continue; const q = f.p.map(([x, y, z]) => (wing ? [f.s * mix(3.6, Math.abs(x), k), mix(-1.3, y, k), z - (f.part === 'fore' ? 2 : 1) * (1 - k)] : [x, y, z])), p = q.map((v) => see(turned(v)));
      const tail = f.part === 'tail' && glow > 0.02, gild = f.part === 'gold' || f.part === 'glass' || tail, z = p.reduce((a, b) => a + b[2], 0) / 4; list.push({ p, z, c: gild ? GOLD : c, w, op, fill: tail ? rgba('#e07a22', 0.35 + 0.6 * glow) : skin });
    }
    solid(list);
    if (hatch > 0.02) { const p = HATCH.map(([x, y, z]) => see(turned([-(x + 0.7 * hatch), y, z]))); solid([{ p, z: 0, c: IVORY, w: 1.6, fill: rgba(GOLD, 0.25 + 0.4 * hatch), op }]); }
    if (lit > 0.02 && pen) { const a = see(turned([0, -0.6, 7.8])), b = see(turned([-3.2, -2.2, 17])), d = see(turned([3.2, -2.2, 17])); const f = pen.createLinearGradient(a[0], a[1], (b[0] + d[0]) / 2, (b[1] + d[1]) / 2); f.addColorStop(0, rgba(IVORY, 0.5 * lit)); f.addColorStop(1, rgba(IVORY, 0)); solid([{ p: [a, b, d], z: 0, fill: f, op }]); }
  });
  // Its outline from above as it stands, wings in, m, its nose along -z on the map: what it needs clear.
  const PRINT = [[0, -12.1], [1.3, -11.5], [2.2, -8.9], [3, -6.2], [5.1, -3.2], [5.4, 1.2], [6.6, 7.8], [6.5, 9.1], [0, 3.6], [-6.5, 9.1], [-6.6, 7.8], [-5.4, 1.2], [-5.1, -3.2], [-3, -6.2], [-2.2, -8.9], [-1.3, -11.5]];
  window.TELTAK = { draw, PRINT, UNIT: 1.32, FOOT, lens };
})();
