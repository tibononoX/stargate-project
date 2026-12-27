// The Tel'tak's cockpit behind its HUD's mockup, from port's seat, its pilot leaning in a little, where the glass is best: the game's own new one (rust/forms/src/teltak/cockpit.rs, room.rs, shape.rs, in the pictures' unit), laid by its real
// places through the same eye as the land. Its picture taken in the game (`pictures/cockpit.webp`, its glass cut out) is put over it once there; till then, plain faces.
(() => {
  'use strict';
  const { W, H } = HAND, { V } = SOLIDS, PX = 771, EYE = [0.34, 0.52, 5.20], LOW = 0.167;
  // (Port is on the left: across is told to port.) How a place of the ship is seen: in the view, and how deep.
  const see = ([x, y, z]) => { const a = EYE[0] - x, u = y - EYE[1], d = z - EYE[2], c = Math.cos(LOW), s = Math.sin(LOW); return [a, u * c + d * s, d * c - u * s]; };
  const flat = ([a, u, d]) => [792 + PX * a / d, 430 - PX * u / d], NEAR = 0.05;
  const cutNear = (p) => { const o = []; p.forEach((a, i) => { const b = p[(i + 1) % p.length], ina = a[2] > NEAR, inb = b[2] > NEAR; if (ina) o.push(a); if (ina !== inb) { const t = (NEAR - a[2]) / (b[2] - a[2]); o.push(a.map((v, k) => v + (b[k] - v) * t)); } }); return o; };
  const shape = (p) => cutNear(p.map(see)).map(flat);
  // Port's pane, its corners: by the post at the top and at the foot, outward at the foot and at the top; and starboard's.
  const PANE = [[0.074, 0.70, 5.847], [0.078, 0.29, 6.683], [0.533, 0.166, 6.576], [0.82, 0.77, 5.114]], other = (p) => p.map(([x, y, z]) => [-x, y, z]);
  const less = (p, k) => { const c = p.reduce((a, q) => V.add(a, V.mul(q, 1 / p.length)), [0, 0, 0]); return p.map((q) => V.add(q, V.mul(V.unit(V.sub(c, q)), k))); };
  const GLASS = [less(PANE, 0.075), less(other(PANE), 0.075)], TOP = 0.154;
  const trace = (g, p) => { p.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.closePath(); }, face = (g, p, c) => { const q = shape(p); if (q.length < 3) return; g.fillStyle = c; g.beginPath(); trace(g, q); g.fill(); };
  const beam = (g, a, b, w) => { const [p, q] = [a, b].map(see); const m = [p, q]; if (p[2] < NEAR && q[2] < NEAR) return; for (const [i, j] of [[0, 1], [1, 0]]) if (m[i][2] < NEAR) { const t = (NEAR - m[i][2]) / (m[j][2] - m[i][2]); m[i] = m[i].map((v, k) => v + (m[j][k] - v) * t); }
    const [u, v] = m.map(flat), l = Math.hypot(v[0] - u[0], v[1] - u[1]) || 1, n = [-(v[1] - u[1]) / l, (v[0] - u[0]) / l], [r, s] = m.map((k) => Math.min(170, PX * w / 2 / k[2])), at = (k, e) => [k[0] + n[0] * e, k[1] + n[1] * e], f = g.createLinearGradient(...at(u, -r), ...at(u, r)); for (const [t, c] of [[0, '#2c1a0a'], [0.12, '#a77838'], [0.5, '#7a5122'], [0.88, '#5c3b17'], [1, '#1d1107']]) f.addColorStop(t, c); g.fillStyle = f; g.beginPath(); trace(g, [at(u, -r), at(v, -s), at(v, s), at(u, r)]); g.fill(); };
  const made = (dark) => {
    const c = document.createElement('canvas'); c.width = W * 1.5; c.height = H * 1.5; const g = c.getContext('2d'); g.scale(1.5, 1.5);
    const wall = g.createRadialGradient(840, 420, 120, 840, 420, 1100); wall.addColorStop(0, '#33343a'); wall.addColorStop(1, '#0c0c0f'); g.fillStyle = wall; g.beginPath(); g.rect(0, 0, W, H); for (const p of GLASS) trace(g, shape(p)); g.fill('evenodd');
    for (const p of [PANE, other(PANE)]) for (let k = 0; k < 4; k++) beam(g, p[k], p[(k + 1) % 4], 0.11);
    // The console: its shelf in under the glass, its edge, its face of dark works.
    const at = (x, y, z) => [x, y, z]; face(g, [at(0.585, TOP, 6.385), at(-0.585, TOP, 6.385), at(-0.565, TOP, 6.56), at(0, TOP, 6.65), at(0.565, TOP, 6.56)], '#2a2c31'); const f = [at(0.70, TOP - 0.03, 6.44), at(-0.70, TOP - 0.03, 6.44), at(-0.90, -0.6, 6.39), at(0.90, -0.6, 6.39)]; face(g, f, '#1b1712');
    for (let i = 0; i < 26; i++) for (let j = 0; j < 7; j++) { const x = (k) => 0.68 - k * 1.36 / 26, y = 0.10 - j * 0.1; face(g, [at(x(i + 0.12), y, 6.43), at(x(i + 0.88), y, 6.43), at(x(i + 0.88), y - 0.085, 6.42), at(x(i + 0.12), y - 0.085, 6.42)], ['#2b241b', '#231d16', '#332a1f'][(i * 7 + j * 3) % 3]); }
    face(g, [at(0.585, TOP, 6.38), at(-0.585, TOP, 6.38), at(-0.585, TOP - 0.032, 6.38), at(0.585, TOP - 0.032, 6.38)], '#3a3c42'); face(g, [at(0.15, TOP + 0.002, 6.445), at(-0.15, TOP + 0.002, 6.445), at(-0.145, TOP + 0.002, 6.455), at(0.145, TOP + 0.002, 6.455)], '#cfd6e2');
    // The grips: a dark post, a red ball.
    for (const x of [0.14, -0.33, 0.80]) { const [u, v] = flat(see([x, -0.05, 5.97])), r = 60; void v; if (v - r < H) { const b = g.createRadialGradient(u - 18, v - 20, 4, u, v, r); b.addColorStop(0, '#ff6a4a'); b.addColorStop(0.5, '#b3140c'); b.addColorStop(1, '#3a0503'); g.fillStyle = b; g.beginPath(); g.arc(u, v, r, 0, 7); g.fill(); } }
    if (dark) { g.globalCompositeOperation = 'source-atop'; g.fillStyle = 'rgba(3,2,4,.5)'; g.fillRect(0, 0, W, H); } return c;
  };
  let kept = null, on = null; const test = document.createElement('canvas').getContext('2d');
  window.COCKPIT = {
    draw: (g, scene) => { const dark = scene === 'space' || scene === 'orbit'; kept ??= [made(false), made(true)]; g.drawImage(kept[dark ? 1 : 0], 0, 0, W, H); },
    // What marks the world shows on the glass alone, not on its post; whether a place is on it; where its console's shelf begins.
    glass: (g) => { g.beginPath(); for (const p of GLASS) trace(g, shape(p)); g.clip(); }, on: (x, y) => { if (!on) { on = new Path2D(); for (const p of GLASS) { shape(p).forEach((q, i) => (i ? on.lineTo(q[0], q[1]) : on.moveTo(q[0], q[1]))); on.closePath(); } } return test.isPointInPath(on, x, y); }, from: (e) => { EYE.splice(0, 3, ...e); kept = on = null; }, see: (p) => flat(see(p)),
  };
})();
