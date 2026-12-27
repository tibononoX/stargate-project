// The hand that draws the Tel'tak's HUD, for its mockup (../mockup.html): its gold, its dark red plates with cut corners, its chevrons, its signs, its words, and a small
// wire drawing in depth (the land, a world, the ship). Our own shapes, after the idea of the show's; nothing of it is in the game.
(() => {
  'use strict';
  const { clamp, mix } = window.LAND, { V } = window.SOLIDS, soft = (t) => { const k = clamp(t); return k * k * (3 - 2 * k); };
  const W = 1584, H = 861, GOLD = '#f6bd4a', CREAM = '#ffe7b4', IVORY = '#fff6e0', BRONZE = '#9a6a30', WINE = '#4d0c18', CORAL = '#ff7d52', RED = '#ff3b26', GREEN = '#a6e06a', VIOLET = '#a98cff', DARK = '#0b0405';
  const rgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)), rgba = (c, a) => `rgba(${rgb(c)},${clamp(a)})`;

  let g = null, A = 1;
  const alpha = (a, f) => { const was = A; A *= clamp(a); if (A > 0.004) f(); A = was; };
  const path = (pts, close) => { g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); if (close) g.closePath(); };
  const line = (pts, c, w = 1.4, { op = 1, glow = 3, dash, off = 0, close = false, cap = 'butt' } = {}) => {
    if (pts.length < 2) return; g.save(); g.globalAlpha = A * op; g.strokeStyle = c; g.lineWidth = w; g.lineJoin = 'miter'; g.lineCap = cap; if (glow) { g.shadowColor = typeof c === 'string' ? c : GOLD; g.shadowBlur = glow; }
    if (dash) { g.setLineDash(dash); g.lineDashOffset = off; } path(pts, close); g.stroke(); g.restore();
  };
  const fill = (pts, c, { op = 1, glow = 0 } = {}) => { g.save(); g.globalAlpha = A * op; g.fillStyle = c; if (glow) { g.shadowColor = typeof c === 'string' ? c : GOLD; g.shadowBlur = glow; } path(pts, true); g.fill(); g.restore(); };
  const ring = (x, y, r, c, w = 1.4, { op = 1, glow = 3, full = 0, from = 0, to = Math.PI * 2 } = {}) => { g.save(); g.globalAlpha = A * op; g.strokeStyle = g.fillStyle = c; g.lineWidth = w; g.shadowColor = c; g.shadowBlur = glow; g.beginPath(); g.arc(x, y, Math.max(0, r), from, to); if (w) g.stroke(); if (full) { g.globalAlpha = A * op * full; g.fill(); } g.restore(); };
  // Two hands of letters: the wide one for its titles and its great figures, the narrow one for all that is read.
  const font = (size, broad) => (broad ? `400 ${size}px Michroma, sans-serif` : `600 ${size}px 'Chakra Petch', 'Segoe UI', sans-serif`);
  const wide = (s, size = 12, { broad = false, ls = 0 } = {}) => { g.save(); g.font = font(size, broad); g.letterSpacing = `${ls}px`; const w = g.measureText(s).width; g.restore(); return w; };
  const word = (x, y, s, { size = 12.5, c = IVORY, op = 1, to = 'left', ls = 0, broad = false, glow = 2, most = 0 } = {}) => {
    g.save(); g.font = font(size, broad); g.letterSpacing = `${ls}px`; let w = g.measureText(s).width; if (most && w > most) { while (s.length > 2 && g.measureText(`${s}…`).width > most) s = s.slice(0, -1); s = `${s.trimEnd()}…`; w = g.measureText(s).width; }
    g.globalAlpha = A * op; g.textAlign = to; g.fillStyle = c; g.shadowColor = c; g.shadowBlur = glow; g.fillText(s, x, y); g.restore(); return w;
  };

  // ---------- Its plates ----------
  // A box with its corners cut: so much at each, from the top left one round.
  const cut = (x0, y0, x1, y1, c = 10) => { const [a, b, d, e] = Array.isArray(c) ? c : [c, c, c, c]; return [[x0 + a, y0], [x1 - b, y0], [x1, y0 + b], [x1, y1 - d], [x1 - d, y1], [x0 + e, y1], [x0, y1 - e], [x0, y0 + a]]; };
  // An outline (told clockwise) drawn in by so much.
  const within = (pts, d) => { const p = pts.filter((q, i) => Math.hypot(q[0] - pts[(i + 1) % pts.length][0], q[1] - pts[(i + 1) % pts.length][1]) > 0.01), n = p.length, s = p.map((q, i) => { const r = p[(i + 1) % n], l = Math.hypot(r[0] - q[0], r[1] - q[1]), m = [-(r[1] - q[1]) / l, (r[0] - q[0]) / l]; return [q[0] + m[0] * d, q[1] + m[1] * d, (r[0] - q[0]) / l, (r[1] - q[1]) / l]; });
    return p.map((_, i) => { const a = s[(i + n - 1) % n], b = s[i], k = a[2] * b[3] - a[3] * b[2]; if (Math.abs(k) < 1e-4) return [b[0], b[1]]; const t = ((b[0] - a[0]) * b[3] - (b[1] - a[1]) * b[2]) / k; return [a[0] + a[2] * t, a[1] + a[3] * t]; }); };
  const tall = (pts) => pts.reduce(([a, b], p) => [Math.min(a, p[1]), Math.max(b, p[1])], [1e9, -1e9]);
  const down = (pts, stops) => { const [a, b] = tall(pts), f = g.createLinearGradient(0, a, 0, b); for (const [t, c] of stops) f.addColorStop(t, c); return f; };
  // Dark red, see-through, its edge a double line of cream; gold, as a plate that catches the light; black, a screen in a thin gold frame.
  const wine = (pts, { op = 1, lines = 1, thick = 0.80 } = {}) => { fill(pts, down(pts, [[0, rgba('#7a1626', thick)], [0.5, rgba(WINE, thick)], [1, rgba('#2c060d', thick + 0.08)]]), { op }); if (lines) { line(pts, CREAM, 1.5, { op: op * 0.95, close: true, glow: 5 }); line(within(pts, 4), GOLD, 0.8, { op: op * 0.55, close: true, glow: 0 }); } };
  const gold = (pts, { op = 1, lit = 1 } = {}) => { fill(pts, down(pts, [[0, rgba('#ffe2a0', 0.95 * lit)], [0.18, rgba('#dc9f3e', 0.92 * lit)], [0.62, rgba('#a56c24', 0.9 * lit)], [1, rgba('#6d4214', 0.9 * lit)]]), { op }); line(pts, '#fff0c4', 0.9, { op: op * 0.8 * lit, close: true, glow: 3 }); };
  const brown = (pts, { op = 1 } = {}) => { fill(pts, rgba('#8a5a26', 0.34), { op }); line(pts, CREAM, 1.3, { op: op * 0.9, close: true, glow: 4 }); line(within(pts, 3.5), GOLD, 0.8, { op: op * 0.5, close: true, glow: 0 }); };
  const screen = (pts, { op = 1 } = {}) => { fill(pts, rgba(DARK, 0.88), { op }); line(pts, GOLD, 1.2, { op: op * 0.9, close: true, glow: 3 }); };
  // A chevron as a roof, its point up (or down, `h` under 0).
  const chevron = (x, y, w, h, t, c, o) => fill([[x - w, y], [x, y - h], [x + w, y], [x + w, y + t], [x, y - h + t], [x - w, y + t]], c, o);

  // ---------- Its signs: what a thing is, by its shape ----------
  const mark = (x, y, kind, c, k = 1, { op = 1, glow = 3 } = {}) => {
    const p = (a, b) => [x + a * k, y + b * k], o = { op, glow }, l = (pts, w = 1.5, more) => line(pts.map((q) => p(...q)), c, w * k, { ...o, ...more }), f = (pts) => fill(pts.map((q) => p(...q)), c, o), r = (a, b, s, w = 1.5, more) => ring(...p(a, b), s * k, c, w * k, { ...o, ...more });
    ({
      gate: () => { r(0, 0, 5.4, 1.8); for (const a of [-90, 30, 150]) { const t = a * Math.PI / 180, v = (d, e) => [d * Math.cos(t + e), d * Math.sin(t + e)]; f([v(8, 0), v(4.8, -0.42), v(4.8, 0.42)]); } },
      place: () => { l([[-6, 5], [0, -5], [6, 5]], 1.6, { close: true }); }, star: () => { r(0, 0, 3.6, 0, { full: 1 }); for (let i = 0; i < 8; i++) { const t = i * Math.PI / 4; l([[5.4 * Math.cos(t), 5.4 * Math.sin(t)], [8 * Math.cos(t), 8 * Math.sin(t)]], 1.4); } },
      planet: () => { r(0, 0, 4.4, 0, { full: 1 }); }, moon: () => r(0, 0, 3.2, 1.5, { full: 0.3 }), mark: () => { l([[-3, 7], [-3, -6]]); f([[-3, -7], [6, -3.4], [-3, 0]]); },
      all: () => { for (const d of [-4, 0, 4]) l([[-6, d], [6, d]], 1.6); }, world: () => { r(0, 0, 6, 1.5); l([[-6, 0], [6, 0]], 1.1); l([[0, -6], [0, 6]], 1.1); },
      screens: () => { l([[-8, -5], [-1, -5], [-1, 5], [-8, 5]], 1.5, { close: true }); l([[1, -5], [8, -5], [8, 5], [1, 5]], 1.5, { close: true }); },
      gear: () => { r(0, 0, 3.4, 1.6); for (let i = 0; i < 6; i++) { const t = i * Math.PI / 3; l([[4 * Math.cos(t), 4 * Math.sin(t)], [7 * Math.cos(t), 7 * Math.sin(t)]], 2.4); } },
      go: () => { l([[-9, 0], [0, -9], [9, 0], [0, 9]], 1.6, { close: true }); f([[-4, 0], [0, -4], [4, 0], [0, 4]]); }, ship: () => { l([[0, -10], [3, -5], [10, 6], [8, 10], [0, 3], [-8, 10], [-10, 6], [-3, -5]], 1.5, { close: true }); }, under: () => { l([[-11, 3], [-5, -3], [-1, 1], [5, -7], [11, 3]], 1.6); l([[-11, 8], [11, 8]], 1.6); },
      engine: () => { f([[-5, 4], [0, -7], [5, 4]]); l([[-5, 8], [5, 8]], 1.8); }, lights: () => { r(0, 2, 3.4, 0, { full: 1 }); for (const a of [-150, -120, -90, -60, -30]) { const t = a * Math.PI / 180; l([[5.6 * Math.cos(t), 2 + 5.6 * Math.sin(t)], [9 * Math.cos(t), 2 + 9 * Math.sin(t)]], 1.4); } }, hatch: () => { l([[-6, 8], [-6, -4], [-3, -8], [3, -8], [6, -4], [6, 8]], 1.6, { close: true }); l([[-6, 8], [6, -4]], 1.1); l([[6, 8], [-6, -4]], 1.1); },
      hover: () => { l([[-8, 6], [8, 6]], 1.6); f([[-5, 1], [0, -6], [5, 1]]); }, flight: () => { l([[-9, 3], [0, -5], [9, 3]], 1.8); l([[-5, 7], [0, 2.5], [5, 7]], 1.6); }, space: () => { f([[0, -9], [2, -2], [9, 0], [2, 2], [0, 9], [-2, 2], [-9, 0], [-2, -2]]); }, orbit: () => { r(0, 0, 3.4, 0, { full: 1 }); g.save(); g.globalAlpha = A * op; g.strokeStyle = c; g.lineWidth = 1.5 * k; g.beginPath(); g.ellipse(x, y, 9.5 * k, 4.4 * k, -0.4, 0, 7); g.stroke(); g.restore(); },
    })[kind]?.();
  };
  // The pyramid over it, stepped, its eye lit as far as `lit`.
  const pyramid = (x, y, k, c, lit = 1) => { const p = (a, b) => [x + a * k, y + b * k]; line([p(-13, 8), p(0, -10), p(13, 8)], c, 1.8 * k, { close: true, glow: 6 }); line([p(-8.4, 3.2), p(8.4, 3.2)], c, 1.1 * k, { op: 0.8 }); line([p(-5, -1.6), p(5, -1.6)], c, 1.1 * k, { op: 0.8 }); fill([p(-3.2, -3), p(0, -7.2), p(3.2, -3)], c, { op: 0.35 + 0.65 * lit, glow: 6 * lit }); };

  // ---------- Wire in depth: an eye, what it looks at, how wide; quads laid far first, each filled dark so that it hides what is behind it ----------
  const lens = (box, { eye, at, up = 0.62, roll = 0 }) => {
    const f = V.unit(V.sub(at, eye)); let r = V.unit(V.cross(f, [0, 1, 0])), u = V.cross(r, f); if (roll) { const [c, s] = [Math.cos(roll), Math.sin(roll)]; [r, u] = [V.add(V.mul(r, c), V.mul(u, s)), V.sub(V.mul(u, c), V.mul(r, s))]; }
    const [x, y, w, h] = box, k = h / 2 / Math.tan(up / 2); return (p) => { const d = V.sub(p, eye), z = Math.max(0.02, V.dot(d, f)); return [x + w / 2 + k * V.dot(d, r) / z, y + h / 2 - k * V.dot(d, u) / z, z]; };
  };
  const solid = (faces) => { for (const q of faces.sort((a, b) => b.z - a.z)) { g.globalAlpha = A * (q.op ?? 1); path(q.p, true); if (q.fill) { g.fillStyle = q.fill; g.fill(); } if (q.c) { g.strokeStyle = q.c; g.lineWidth = q.w ?? 0.9; g.stroke(); } } };
  const drawn = (f) => { g.save(); g.lineJoin = 'round'; f(); g.restore(); };
  const clipped = (pts, f) => { g.save(); path(pts, true); g.clip(); f(); g.restore(); };

  const hints = (list) => list.forEach(([verb, key, what], i) => {
    const y = H - 20 - (list.length - 1 - i) * 26, put = (s, x, c, size = 14) => { g.font = font(size); g.textAlign = 'right'; g.fillStyle = c; g.fillText(s, x, y); return g.measureText(s).width; }; g.save(); g.shadowColor = '#000'; g.shadowBlur = 5;
    const a = put(what, W - 22, '#f7efe2'); g.font = font(12.5); const kw = Math.max(20, g.measureText(key).width + 12), x = W - 32 - a; g.strokeStyle = '#ffffffb0'; g.lineWidth = 1; g.strokeRect(x - kw, y - 14, kw, 19); g.textAlign = 'center'; g.fillStyle = '#fff'; g.fillText(key, x - kw / 2, y); put(verb, x - kw - 8, '#d8ccba', 13); g.restore();
  });

  window.HAND = { W, H, soft, GOLD, CREAM, IVORY, BRONZE, WINE, CORAL, RED, GREEN, VIOLET, DARK, rgba, alpha, path, line, fill, ring, wide, word, cut, within, wine, gold, brown, screen, chevron, mark, pyramid, lens, solid, drawn, clipped, hints, on: (to) => { const was = g; g = to; return was; }, pen: () => g, strength: () => A };
})();
