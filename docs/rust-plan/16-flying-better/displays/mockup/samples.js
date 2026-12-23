// What the displays' mockup shows: a world's places, its sky, the ground under and ahead. Samples: in the game the HUD knows all of it already but the
// marks one sets oneself (hud_places.rs, hud_land.rs, hud_relief.rs, hud_orbit.rs).
(() => {
  'use strict';
  const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t, soft = (t) => { const k = clamp(t); return k * k * (3 - 2 * k); };
  const hash = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); };
  const noise = (x, y) => { const [i, j] = [Math.floor(x), Math.floor(y)], [u, v] = [soft(x - i), soft(y - j)]; return mix(mix(hash(i, j), hash(i + 1, j), u), mix(hash(i, j + 1), hash(i + 1, j + 1), u), v); };
  const rough = (x, y, n = 4) => { let [s, a] = [0, 0.5]; for (let k = 0; k < n; k++) { s += a * noise(x, y); [x, y] = [x * 2.03 + 17.3, y * 2.03 + 5.1]; a *= 0.5; } return s; };
  const crest = (x, y) => 1 - Math.abs(2 * rough(x, y) - 0.94) * 1.6;

  // ---------- Where to go ----------
  // Nearest first, the Stargate always the first. `at`: where on the glass; `dock`: at its edge, and which way it points; `s`: how long it takes, s.
  const LAND = [
    { n: 'Stargate', kind: 'gate', f: '', d: '2.6 km', t: '1 min 25 s', dock: [1134, 686, 90] },
    { n: 'River', kind: 'place', f: 'flows north-east', d: '5 km', t: '2 min 45 s', at: [1004, 470] },
    { n: 'Ridge', kind: 'place', f: 'granite · 1,620 m', d: '14 km', t: '7 min 40 s', at: [1336, 384] },
    { n: 'Waterfall', kind: 'place', f: '64 m high', d: '31 km', t: '2 min 10 s', dock: [1134, 686, 90] },
    { n: 'Lake', kind: 'place', f: '18 km long', d: '46 km', t: '2 min 20 s', at: [640, 340] },
    { n: 'Coast', kind: 'place', f: 'cliffs', d: '112 km', t: '2 min 40 s', at: [1490, 318] },
    { n: 'Crater', kind: 'place', f: '41 km wide', d: '390 km', t: '3 min', dock: [196, 306, 200] },
    { n: 'Volcano', kind: 'place', f: 'active · 3,141 m', d: '1,189 km', t: '3 min 50 s', at: [1180, 306] },
    { n: 'Basin', kind: 'place', f: '620 km wide', d: '1,840 km', t: '4 min', dock: [160, 246, 200] },
  ];
  const SKY = [
    { n: 'Moon I', kind: 'moon', look: 'rock', f: 'no air · 0.16 g', d: '99,301 km', t: '4 min', at: [1010, 92] },
    { n: 'Moon II', kind: 'moon', look: 'ice', f: 'no air · 0.09 g', d: '198,107 km', t: '4 min 10 s', dock: [208, 318, 200] },
    { n: 'Moon III', kind: 'moon', look: 'rock', f: 'no air · 0.05 g', d: '244,170 km', t: '4 min 15 s', dock: [330, 508, 170] },
    { n: 'Planet 3', kind: 'planet', look: 'ice', f: 'ice · thin air', d: '406 ls', t: '5 min 20 s', at: [1262, 60] },
    { n: 'Planet 3 I', kind: 'moon', look: 'rock', f: 'no air', d: '406 ls', t: '5 min 20 s', at: [1276, 72] },
    { n: 'Planet 1', kind: 'planet', look: 'rock', f: 'rock · no air', d: '510 ls', t: '5 min 35 s', at: [620, 48] },
    { n: 'Planet 4', kind: 'planet', look: 'gas', f: 'gas · 9 moons', d: '1,204 ls', t: '6 min 10 s', dock: [792, 26, -90] },
    { n: 'Planet 5', kind: 'planet', look: 'gas', f: 'gas · 31 moons', d: '2,360 ls', t: '6 min 40 s', dock: [1450, 640, 60] },
  ];
  const GATE_FAR = { flight: ['2.6 km', '1 min 25 s'], hover: ['11 m', ''], space: ['398 km', '3 min 5 s'] };

  // A place in small, on a round of its land (x and z within 1): its height, 0, 0, whether it is water.
  const SMALL = {
    River: (x, z) => { const m = 0.26 * Math.sin(z * 3.1) + 0.1 * Math.sin(z * 7.3), d = Math.abs(x - m); return d < 0.085 ? [0.09, 0, 0, 1] : [0.1 + 0.36 * soft((d - 0.08) / 0.7) + 0.17 * rough(x * 3, z * 3), 0, 0, 0]; },
    Ridge: (x, z) => [0.06 + 0.86 * soft(1 - Math.abs(x + 0.25 * z - 0.12 * Math.sin(z * 5)) * 1.35) * (0.5 + 0.62 * crest(x * 2.4 + 3, z * 2.4)), 0, 0, 0],
    Waterfall: (x, z) => { const cliff = soft((-z + 0.02) / 0.12), m = Math.abs(x - 0.06 * Math.sin(z * 6)), pool = Math.hypot(x, (z - 0.26) * 1.2) < 0.3; return m < 0.09 || (pool && z > 0) ? [0.1 + 0.56 * cliff, 0, 0, 1] : [0.13 + 0.58 * cliff + 0.14 * rough(x * 4, z * 4), 0, 0, 0]; },
    Lake: (x, z) => { const d = Math.hypot(x * 0.8, z * 1.25) + 0.22 * (rough(x * 2.4 + 9, z * 2.4) - 0.47); return d < 0.52 ? [0.13, 0, 0, 1] : [0.14 + 0.62 * soft((d - 0.52) / 0.7) * (0.5 + crest(x * 2 + 1, z * 2) * 0.6), 0, 0, 0]; },
    Coast: (x, z) => { const s = x + 0.3 * (rough(z * 2.2 + 4, x) - 0.47) * 2; return s > 0.04 ? [0.07, 0, 0, 1] : [0.22 + 0.24 * soft(-s) + 0.18 * rough(x * 3, z * 3), 0, 0, 0]; },
    Crater: (x, z) => { const d = Math.hypot(x, z); return [0.1 + 0.52 * Math.exp(-(((d - 0.62) / 0.12) ** 2)) + (d > 0.62 ? 0.16 * soft(1.4 - d) : 0) + 0.2 * Math.exp(-((d / 0.11) ** 2)) + 0.1 * rough(x * 5, z * 5), 0, 0, 0]; },
    Volcano: (x, z) => { const d = Math.hypot(x, z), a = Math.atan2(z, x), cone = 0.06 + 0.98 * Math.exp(-((d / 0.52) ** 1.15)), gully = 1 - 0.10 * soft((d - 0.12) / 0.2) * rough(Math.cos(a) * 4 + 5, Math.sin(a) * 4 + 5) * 2; return [d < 0.17 ? 0.79 - 0.30 * soft((0.17 - d) / 0.1) : cone * gully, 0, 0, 0]; },
    Basin: (x, z) => { const d = Math.hypot(x, z); return [0.08 + 0.4 * soft((d - 0.35) / 0.5) + 0.12 * rough(x * 3 + 2, z * 3), 0, 0, 0]; },
  };

  // ---------- The ground ahead, in flight: so far along one's way (km) and aside (km), its height (km) ----------
  const AHEAD = [0.3, 0.32, 0.34, 0.4, 0.42, 0.38, 0.45, 0.52, 0.6, 0.58, 0.56, 0.5, 0.47, 0.55, 0.66, 0.74, 0.7, 0.6, 0.52, 0.47, 0.44, 0.4, 0.37, 0.35, 0.36, 0.33];
  const ahead = (d, x = 0) => {
    const k = clamp(d / 20, 0, 1) * 25, i = Math.min(24, Math.floor(k)), along = d <= 20 ? mix(AHEAD[i], AHEAD[i + 1], soft(k - i)) : mix(0.33, 0.28 + 0.62 * crest(d * 0.07, 2.2), soft((d - 20) / 6));
    const aside = soft(Math.abs(x) / 1.6), wild = 0.42 * (crest(d * 0.34 + 5, x * 0.42 + 9) - 0.62) + 0.22 * (rough(d * 1.3, x * 1.3) - 0.47);
    return 2.19 * Math.max(0.08, along + aside * wild + 0.05 * (rough(d * 2.2, x * 2.2) - 0.47));
  };

  // ---------- The ground under it, hovering: metres round the jumper; what stands there ----------
  const under = (x, z) => 2.6 * (noise(x / 15 + 4.2, z / 15 + 1.7) - 0.5) + 0.9 * (noise(x / 5.5, z / 5.5) - 0.5) + 5.2 * soft((Math.hypot(x + 30, z + 26) < 40 ? 40 - Math.hypot(x + 30, z + 26) : 0) / 34);
  const TREES = []; for (let i = -14; i <= 14; i++) for (let j = -14; j <= 14; j++) { const [a, b] = [hash(i, j), hash(j + 31, i + 7)], x = (i + a * 0.9) * 7.5, z = (j + b * 0.9) * 7.5; if (hash(i + 3, j + 9) < 0.5 && Math.hypot(x - 6, z - 1) > 6.5 && Math.hypot(x + 9, z + 6) > 7 && Math.hypot(x, z) > 4.6) TREES.push([x, z, 7 + 9 * hash(i + 11, j)]); }
  const GATE = [-9, -6.5];
  const fits = (x, z) => { const s = 1.2, slope = Math.hypot(under(x + s, z) - under(x - s, z), under(x, z + s) - under(x, z - s)) / (2 * s); return slope < 0.268 && Math.hypot(x - GATE[0], z - GATE[1]) > 6 && TREES.every(([a, b]) => Math.hypot(x - a, z - b) > 4.9); };

  window.SAMPLES = { LAND, SKY, GATE_FAR, SMALL, TREES, GATE, ahead, under, fits, hash, rough, clamp, mix, soft };
})();
