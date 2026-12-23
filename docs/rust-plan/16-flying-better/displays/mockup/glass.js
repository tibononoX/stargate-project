// The jumper's edge on the glass and the HUD's hand: its lines, words, marks, arrows and lights, in the Rust HUD's colours and sizes, for the displays' mockup (displays.js).
(() => {
  'use strict';
  const { clamp, mix } = window.LAND, soft = (t) => { const k = clamp(t); return k * k * (3 - 2 * k); };
  const W = 1584, H = 861, GOLD = '#ffbe2e', PALE = '#9fe0ff', CYAN = '#16d8ff', BLUE = '#2a7dff', LIGHT = '#7cc4ff', DANGER = '#ff5a36', GREEN = '#4df0a0', WHITE = '#ffffff', INK = '#030a16';
  const rgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)), rgba = (c, a) => `rgba(${rgb(c)},${a})`, light = (c) => rgb(c).map((v) => (v / 255) ** 1.4);

  // ---------- The glass's edge, measured on the pictures ----------
  const PILLAR = [[68, 0], [100, 100], [140, 200], [191, 290], [249, 400], [322, 500], [391, 580], [450, 652]];
  const SILL = [[450, 652], [559, 681], [962, 682], [1008, 703], [1140, 703], [1281, 672], [1552, 672], [1560, 686], [1584, 686]];
  const bend = (p, n) => { const o = []; for (let i = 0; i < p.length - 1; i++) { const [a, b, c, d] = [p[Math.max(0, i - 1)], p[i], p[i + 1], p[Math.min(p.length - 1, i + 2)]];
    for (let k = 0; k < n; k++) { const u = k / n; o.push([0, 1].map((j) => 0.5 * (2 * b[j] + (c[j] - a[j]) * u + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * u * u + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * u ** 3))); } } return [...o, p[p.length - 1]]; };
  const PILLAR_LINE = bend(PILLAR, 12);
  const pillarX = (y) => { for (let i = 1; i < PILLAR_LINE.length; i++) { const [a, b] = [PILLAR_LINE[i - 1], PILLAR_LINE[i]]; if (b[1] >= y) return mix(a[0], b[0], (y - a[1]) / (b[1] - a[1] || 1)); } return 450; };
  const offPillar = (y, d) => { const dx = pillarX(y + 4) - pillarX(y - 4), l = Math.hypot(dx, 8); return [pillarX(y) + 8 / l * d, y - dx / l * d]; };
  // The list's spine, 64 points into the glass off the pillar; the jumper's, the pillar's slope turned about, up from the corner of the sill's shelf.
  const GO_SPINE = Array.from({ length: 660 }, (_, y) => { let [best, x] = [1e9, 0]; for (let v = y; v < y + 70 && v < 650; v++) { const p = offPillar(v, 64), d = Math.abs(p[1] - y); if (d < best) [best, x] = [d, p[0]]; } return x; });
  const goSpine = (y) => { const k = clamp(y, 0, 658), i = Math.floor(k); return mix(GO_SPINE[i], GO_SPINE[i + 1], k - i); };
  const shipSpine = (y) => 1281 + (450 - pillarX(clamp(y, 0, 652))) * 0.92;

  // Whether a spot is on the glass, and where a way off it meets its edge.
  const inset = [...PILLAR_LINE.filter((_, i) => i % 6 === 0).map(([x, y]) => [x + 11, y - 4]), [450, 640], [559, 668], [962, 668], [1012, 688], [1136, 688], [1284, 654], [1562, 654], [1562, 20], [96, 20]];
  const onGlass = (x, y) => { let odd = false; for (let i = 0, j = inset.length - 1; i < inset.length; j = i++) { const [a, b] = [inset[i], inset[j]]; if ((a[1] > y) !== (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]) odd = !odd; } return odd; };
  const atEdge = (dx, dy) => {
    const [cx, cy] = [792, 380]; let best = 1e9;
    for (let i = 0, j = inset.length - 1; i < inset.length; j = i++) { const [ax, ay] = inset[j], [ex, ey] = [inset[i][0] - ax, inset[i][1] - ay], k = dx * ey - dy * ex; if (Math.abs(k) < 1e-9) continue; const t = ((ax - cx) * ey - (ay - cy) * ex) / k, u = ((ax - cx) * dy - (ay - cy) * dx) / k; if (t > 0 && u >= 0 && u <= 1 && t < best) best = t; }
    let [x, y] = [cx + dx * best, cy + dy * best]; const deg = Math.atan2(dy, dx) * 180 / Math.PI; if (y > 640 && x > 520 && x < 1150) [x, y] = x < 700 ? [522, 654] : [1134, 684]; return [x, y, deg]; // (Off the sill's tabs.)
  };

  // ---------- The hand: what is drawn on, how strong, how many pixels a point ----------
  let g = null, A = 1, SCALE = 1;
  const alpha = (a, f) => { const was = A; A *= a; if (A > 0.004) f(); A = was; };
  const path = (pts, close) => { g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); if (close) g.closePath(); };
  const glowing = (c, glow) => { g.shadowColor = c; g.shadowBlur = glow * SCALE; };
  const line = (pts, c, w = 1.6, { op = 1, glow = 4, dash, off = 0 } = {}) => { if (pts.length < 2) return; g.save(); g.globalAlpha = A * op; g.strokeStyle = c; g.lineWidth = w; g.lineJoin = 'round'; g.lineCap = 'round'; if (glow) glowing(typeof c === 'string' ? c : CYAN, glow); if (dash) { g.setLineDash(dash); g.lineDashOffset = off; g.lineCap = 'butt'; } path(pts); g.stroke(); g.restore(); };
  // A colour that goes from so strong to so strong, by steps along a way.
  const fading = (c, a, b, stops) => { const f = g.createLinearGradient(...a, ...b); for (const [t, k] of stops) f.addColorStop(clamp(t), rgba(c, clamp(k))); return f; };
  const shape = (pts, c, { op = 1, glow = 4 } = {}) => { g.save(); g.globalAlpha = A * op; g.fillStyle = c; if (glow) glowing(typeof c === 'string' ? c : CYAN, glow); path(pts, true); g.fill(); g.restore(); };
  const ring = (x, y, r, c, w = 1.5, { op = 1, glow = 4, fill = 0, from = 0, to = Math.PI * 2 } = {}) => { g.save(); g.globalAlpha = A * op; g.strokeStyle = g.fillStyle = c; g.lineWidth = w; glowing(c, glow); g.beginPath(); g.arc(x, y, r, from, to); if (w) g.stroke(); if (fill) { g.globalAlpha = A * op * fill; g.fill(); } g.restore(); };
  const font = (size, weight = 600) => `${weight} ${size}px 'Chakra Petch', 'Segoe UI', sans-serif`;
  const wide = (s, size, ls = 0) => { g.save(); g.font = font(size); g.letterSpacing = `${ls}px`; const w = g.measureText(s).width; g.restore(); return w; };
  const word = (x, y, s, { size = 12, c = WHITE, op = 1, to = 'left', ls = 0, glow = 1.6, weight = 600 } = {}) => { g.save(); g.globalAlpha = A * op; g.font = font(size, weight); g.letterSpacing = `${ls}px`; g.textAlign = to; g.fillStyle = c; glowing(c, glow); g.fillText(s, x, y); const w = g.measureText(s).width; g.restore(); return w; };

  // The mark of each kind of thing: the same on the glass, on its row and over the list.
  const mark = (x, y, kind, c, k = 1, { op = 1, glow = 4 } = {}) => { const o = { op, glow }, p = (a, b) => [x + a * k, y + b * k];
    if (kind === 'gate') { ring(x, y, 5 * k, c, 1.7 * k, o); for (const a of [-90, 30, 150]) { const r = a * Math.PI / 180, v = (d, t) => [x + d * k * Math.cos(r + t), y + d * k * Math.sin(r + t)]; shape([v(7.6, 0), v(4.6, -0.42), v(4.6, 0.42)], c, o); } }
    else if (kind === 'place') line([p(0, -5), p(5, 0), p(0, 5), p(-5, 0), p(0, -5)], c, 1.5 * k, o);
    else if (kind === 'planet') { ring(x, y, 3.7 * k, c, 0, { ...o, fill: 1 }); line([p(-8, 2.7), p(-4.6, 1.6)], c, 1.3 * k, o); line([p(4.6, -1.6), p(8, -2.7)], c, 1.3 * k, o); }
    else if (kind === 'moon') ring(x, y, 3 * k, c, 1.5 * k, { ...o, fill: 0.35 });
    else if (kind === 'mark') { line([p(-3, 7), p(-3, -6)], c, 1.5 * k, o); shape([p(-3, -6.5), p(6, -3.2), p(-3, 0)], c, o); }
    else if (kind === 'all') for (const d of [-4, 0, 4]) line([p(-5.5, d), p(5.5, d)], c, 1.5 * k, o); };

  const brackets = (x, y, r, c, w = 1.7) => { for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) line([[x + a * r, y + b * (r - 6)], [x + a * r, y + b * r], [x + a * (r - 6), y + b * r]], c, w); };
  const arrow = ([x, y, deg], c, glow = 4) => { const [dx, dy] = [Math.cos(deg * Math.PI / 180), Math.sin(deg * Math.PI / 180)]; shape([[x + dx * 9, y + dy * 9], [x - dx * 5 - dy * 8, y - dy * 5 + dx * 8], [x - dx * 2, y - dy * 2], [x - dx * 5 + dy * 8, y - dy * 5 - dx * 8]], c, { glow }); };
  const iconsAt = () => { const x = pillarX(176) + 8 + wide('WHERE TO GO', 12, 2.2) + 40 + 26; return filters().map(([k, kind, name], i) => ({ k, kind, name, x: x + i * 30, y: 169 })); };
  // The light along the rail where a display leaves it: with its words, not before them.
  const lit = (k, v, c = LIGHT) => { const t = clamp(v); if (t <= 0) return; const o = { op: 0.35 + 0.65 * Math.sin(Math.PI * clamp(t * 1.05)), glow: 8 }, e = soft(t);
    if (k === 'go') { const half = mix(4, 60, e), p = []; for (let y = 176 - half; y <= 176 + half; y += 6) p.push(offPillar(y, 5)); line(p, c, 2.8, o); }
    if (k === 'ship') { const half = mix(4, 78, e); line([[1281 - half * 0.6, 667 + half * 0.13], [1281, 667], [1281 + half, 667]], c, 2.8, o); }
    if (k === 'under') line([[mix(792, 742, e), 676], [774, 676], [780, 669], [804, 669], [810, 676], [mix(792, 819, e), 676]], c, 2.8, o); };
  // Its title: a small tab, underlined gold. From where to where it is.
  const title = (x, y, s, to = 1) => { const w = wide(s, 12, 2.2) + 20, a = to > 0 ? x : x - w - 20; line([[a, y], [a + 10, y - 12], [a + 10 + w, y - 12], [a + 20 + w, y]], BLUE, 1.8); word(a + 20, y, s, { ls: 2.2 }); line([[a + 14, y + 5], [a + 14 + w, y + 5]], GOLD, 1, { op: 0.65, glow: 2 }); return [a, a + 20 + w]; };

  // The rail along the glass's edge and its two tabs' frames.
  const railFrame = () => {
    const out = []; for (let y = 30; y < 640; y += 6) out.push(offPillar(y, 5));
    const tabs = [[454, 647], [553, 673], [572, 655], [730, 655], [742, 676], [774, 676], [780, 669], [804, 669], [810, 676], [813, 676], [819, 655], [1104, 655], [1126, 698], [1139, 698], [1280, 667], [1551, 667], [1559, 681], [1584, 681]];
    line([...out, ...tabs], fading(BLUE, [0, 60], [0, 690], [[0, 0], [0.52, 0.82], [1, 0.85]]), 1.8);
    line([[458, 640], [548, 664]], LIGHT, 1, { op: 0.5, glow: 1 }); line([[1140, 690], [1281, 660], [1548, 660]], LIGHT, 1, { op: 0.45, glow: 1 });
    const inner = []; for (let y = 470; y < 638; y += 8) inner.push(offPillar(y, 12)); line(inner, fading(LIGHT, [0, 470], [0, 640], [[0, 0], [0.4, 0.5], [1, 0.5]]), 1, { glow: 1 });
    shape([[453, 640], [459, 646], [453, 652], [447, 646]], LIGHT, { glow: 6 });
  };

  const ICONS = {
    go: (x, y, c, k) => { brackets(x, y, 12 * k, c, 1.8); shape([[x, y - 4.5 * k], [x + 4.5 * k, y], [x, y + 4.5 * k], [x - 4.5 * k, y]], c); },
    // (Its own outline, from its side.)
    ship: (x, y, c, k) => { const p = (z, h) => [x + z * 3.5 * k, y - (h - 1.3) * 3.5 * k]; line([p(-4.14, 2.75), p(0.95, 2.75), p(4.55, 0), p(-2.6, 0), p(-4.14, 2.75)], c, 1.8); line([p(0.2, 2.75), p(2.6, 0.75), p(3.5, 0.75)], c, 1.2, { op: 0.8 }); line([p(-2.8, 1.1), p(0.4, 1.1)], c, 1.8); },
    under: (x, y, c, k) => { const p = (a, b) => [x + a * k, y + b * k]; line([p(-15, 5), p(-8, 0), p(-3, 3), p(4, -8), p(9, -1), p(15, 2)], c, 1.8); line([p(-15, 11), p(15, 11)], c, 1.3, { op: 0.7 }); },
  };

  const hints = (list, base) => { const l = g.createLinearGradient(1290, 0, 1420, 0); l.addColorStop(0, rgba(base, 0)); l.addColorStop(1, base); g.save(); g.globalAlpha = 0.88; g.fillStyle = l; g.fillRect(1290, 742, 294, 119); g.restore();
    list.forEach(([verb, key, what], i) => { const y = H - 18 - (list.length - 1 - i) * 26, put = (s, x, c, w = 500, size = 14) => { g.font = font(size, w); g.textAlign = 'right'; g.fillStyle = c; g.fillText(s, x, y); return g.measureText(s).width; }; g.save(); g.shadowColor = '#000'; g.shadowBlur = 4 * SCALE; const a = put(what, W - 22, '#eef6fb'); g.font = font(12.5); const kw = Math.max(19, g.measureText(key).width + 12), kx = W - 30 - a - kw; g.shadowBlur = 0; g.fillStyle = '#7fe9ff'; g.fillRect(kx, y - 15, kw, 19); g.fillStyle = '#02131c'; g.textAlign = 'center'; g.fillText(key, kx + kw / 2, y - 1); g.shadowBlur = 4 * SCALE; put(verb, kx - 7, '#8fb9cc'); g.restore(); }); };


  window.GLASS = { W, H, GOLD, PALE, CYAN, BLUE, LIGHT, DANGER, GREEN, WHITE, INK, rgb, rgba, light, soft, PILLAR_LINE, SILL, pillarX, offPillar, goSpine, shipSpine, onGlass, atEdge, alpha, path, line, fading, shape, ring, wide, word, mark, brackets, arrow, lit, title, railFrame, ICONS, hints,
    on: (to, scale) => { const was = g; g = to; SCALE = scale; return was; }, strength: () => A };
})();
