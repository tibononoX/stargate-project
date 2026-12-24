// Samples of the displays' mockup: the sky's bodies, and the ground under a hover with what stands on it (its picture is the game's own, its relief is not). The land one flies over
// is land.js's. In the game the HUD knows all of it already but the marks one sets oneself (hud_places.rs, hud_land.rs, hud_relief.rs, hud_orbit.rs).
(() => {
  'use strict';
  const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t, soft = (t) => { const k = clamp(t); return k * k * (3 - 2 * k); };
  const hash = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); };
  const noise = (x, y) => { const [i, j] = [Math.floor(x), Math.floor(y)], [u, v] = [soft(x - i), soft(y - j)]; return mix(mix(hash(i, j), hash(i + 1, j), u), mix(hash(i, j + 1), hash(i + 1, j + 1), u), v); };

  // ---------- The sky's bodies ----------
  const SKY = [
    { n: 'Moon I', kind: 'moon', look: 'rock', f: 'no air · 0.16 g', d: '99,301 km', t: '4 min' },
    { n: 'Moon II', kind: 'moon', look: 'ice', f: 'no air · 0.09 g', d: '198,107 km', t: '4 min 10 s' },
    { n: 'Moon III', kind: 'moon', look: 'rock', f: 'no air · 0.05 g', d: '244,170 km', t: '4 min 15 s' },
    { n: 'Planet 3', kind: 'planet', look: 'ice', f: 'ice · thin air', d: '406 ls', t: '5 min 20 s' },
    { n: 'Planet 3 I', kind: 'moon', look: 'rock', f: 'no air', d: '406 ls', t: '5 min 20 s' },
    { n: 'Planet 1', kind: 'planet', look: 'rock', f: 'rock · no air', d: '510 ls', t: '5 min 35 s' },
    { n: 'Planet 4', kind: 'planet', look: 'gas', f: 'gas · 9 moons', d: '1,204 ls', t: '6 min 10 s' },
    { n: 'Planet 5', kind: 'planet', look: 'gas', f: 'gas · 31 moons', d: '2,360 ls', t: '6 min 40 s' },
  ];
  // ---------- The ground under it, hovering: metres round the jumper; what stands there ----------
  const under = (x, z) => 2.6 * (noise(x / 15 + 4.2, z / 15 + 1.7) - 0.5) + 0.9 * (noise(x / 5.5, z / 5.5) - 0.5) + 5.2 * soft((Math.hypot(x + 30, z + 26) < 40 ? 40 - Math.hypot(x + 30, z + 26) : 0) / 34);
  const TREES = []; for (let i = -14; i <= 14; i++) for (let j = -14; j <= 14; j++) { const [a, b] = [hash(i, j), hash(j + 31, i + 7)], x = (i + a * 0.9) * 7.5, z = (j + b * 0.9) * 7.5; if (hash(i + 3, j + 9) < 0.5 && Math.hypot(x - 6, z - 1) > 6.5 && Math.hypot(x + 9, z + 6) > 7 && Math.hypot(x, z) > 4.6) TREES.push([x, z, 7 + 9 * hash(i + 11, j)]); }
  const GATE = [-9, -6.5];
  const fits = (x, z) => { const s = 1.2, slope = Math.hypot(under(x + s, z) - under(x - s, z), under(x, z + s) - under(x, z - s)) / (2 * s); return slope < 0.268 && Math.hypot(x - GATE[0], z - GATE[1]) > 6 && TREES.every(([a, b]) => Math.hypot(x - a, z - b) > 4.9); };

  window.SAMPLES = { SKY, TREES, GATE, under, fits };
})();
