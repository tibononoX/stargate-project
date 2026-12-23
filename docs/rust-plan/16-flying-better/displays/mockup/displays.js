// The jumper's three displays, second round (docs/rust-plan/16-flying-better/06-the-displays.md): drawn over pictures of the web game from the pilot's seat, in the Rust
// HUD's colours and sizes; the jumper, the land and the worlds by solids.js, all it shows from samples.js. Illustrations only: nothing of it is in the game.
(() => {
  'use strict';
  const { V, M } = SOLIDS, { clamp, mix, soft } = SAMPLES;
  const W = 1584, H = 861, GOLD = '#ffbe2e', PALE = '#9fe0ff', CYAN = '#16d8ff', BLUE = '#2a7dff', LIGHT = '#7cc4ff', DANGER = '#ff5a36', WHITE = '#ffffff', INK = '#030a16';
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

  // ---------- Drawing ----------
  const canvas = document.getElementById('view');
  let g = canvas.getContext('2d'), A = 1, SCALE = 1; // A: how strong what is drawn now is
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

  // What is behind the words, darkened: all of it drawn small and blurred, laid under everything. Over sky the owner's 22 %, over land up to 2.3 times that (the ninth mend).
  const dark = document.createElement('canvas'), dg = dark.getContext('2d');
  const OVER = { flight: 0.27, hover: 0.5, space: 0.3 };
  let panes = [];
  const pane = (pts, strong = 1, blur = 15) => { if (strong > 0.01) panes.push([pts, strong * OVER[S.scene], blur]); };
  const laidUnder = () => {
    dark.width = W / 4; dark.height = Math.ceil(H / 4);
    for (const [pts, a, blur] of panes) { dg.save(); dg.scale(0.25, 0.25); dg.filter = `blur(${blur / 4}px)`; dg.globalAlpha = a; dg.fillStyle = INK; dg.beginPath(); pts.forEach((p, i) => (i ? dg.lineTo(p[0], p[1]) : dg.moveTo(p[0], p[1]))); dg.closePath(); dg.fill(); dg.restore(); }
    g.save(); g.imageSmoothingQuality = 'high'; g.drawImage(dark, 0, 0, W, dark.height * 4); g.restore();
  };

  // The mark of each kind of thing: the same on the glass, on its row and over the list.
  const mark = (x, y, kind, c, k = 1, { op = 1, glow = 4 } = {}) => { const o = { op, glow }, p = (a, b) => [x + a * k, y + b * k];
    if (kind === 'gate') { ring(x, y, 5 * k, c, 1.7 * k, o); for (const a of [-90, 30, 150]) { const r = a * Math.PI / 180, v = (d, t) => [x + d * k * Math.cos(r + t), y + d * k * Math.sin(r + t)]; shape([v(7.6, 0), v(4.6, -0.42), v(4.6, 0.42)], c, o); } }
    else if (kind === 'place') line([p(0, -5), p(5, 0), p(0, 5), p(-5, 0), p(0, -5)], c, 1.5 * k, o);
    else if (kind === 'planet') { ring(x, y, 3.7 * k, c, 0, { ...o, fill: 1 }); line([p(-8, 2.7), p(-4.6, 1.6)], c, 1.3 * k, o); line([p(4.6, -1.6), p(8, -2.7)], c, 1.3 * k, o); }
    else if (kind === 'moon') ring(x, y, 3 * k, c, 1.5 * k, { ...o, fill: 0.35 });
    else if (kind === 'mark') { line([p(-3, 7), p(-3, -6)], c, 1.5 * k, o); shape([p(-3, -6.5), p(6, -3.2), p(-3, 0)], c, o); }
    else if (kind === 'all') for (const d of [-4, 0, 4]) line([p(-5.5, d), p(5.5, d)], c, 1.5 * k, o); };

  // ---------- What is so ----------
  const S = {
    scene: 'flight', trouble: 0, now: 0, out: { go: { v: 0, to: 0 }, ship: { v: 0, to: 0 }, under: { v: 0, to: 0 } }, order: ['go'], hand: 'go', back: ['go'],
    sel: 0, lit: 0, top: 0, topAt: 0, keep: 'all', picked: null, marks: [], tip: null,
    ship: { power: 1, lights: 0, ramp: 0 }, parts: { power: 1, lights: 0, ramp: 0, pods: 1 }, shipSel: 0, shipLit: 0,
    zoom: { flight: 1, hover: 1, space: 1 }, zoomAt: 1, marked: -9, ring: { v: 0, to: 0, way: null, push: [0, 0], at: [0, 0], was: null },
  };
  const DISPLAYS = ['go', 'ship', 'under'], isOut = (k) => S.out[k].to > 0;
  const rows = () => {
    const [far, soon] = SAMPLES.GATE_FAR[S.scene], [gate, ...places] = SAMPLES.LAND, near = { ...gate, d: far, t: soon, ...(S.scene === 'hover' ? { dock: [313, 486, 190] } : {}) };
    const [land, sky] = [[near, ...places], SAMPLES.SKY]; return { all: [near, ...S.marks, ...places, ...sky], land, sky, mark: S.marks }[S.keep];
  };
  const FILTERS = [['all', 'all', 'All'], ['land', 'place', 'This world'], ['sky', 'planet', 'The sky'], ['mark', 'mark', 'Your marks']];
  const filters = () => FILTERS.filter(([k]) => k !== 'mark' || S.marks.length);
  const SHIP = [['power', 'Power', 'U', ['off', 'on']], ['lights', 'Lights', 'T', ['off', 'on']], ['ramp', 'Ramp', 'K', ['shut', 'open']]];

  // What is wrong, and which display tells of it: its icon at the display's place, and H brings it first.
  const alerts = () => ({ ship: S.ship.ramp && S.scene !== 'hover' ? 'Ramp open' : null, under: !S.trouble ? null : S.scene === 'flight' ? `The ground in ${strip().hits.t}` : S.scene === 'space' ? 'Comes down in 2 min 50 s' : null });

  // Two out at most: a third puts the oldest away.
  const call = (k, show = true) => {
    S.out[k].to = show ? 1 : 0;
    if (show) { S.order = [k, ...S.order.filter((o) => o !== k)]; S.hand = k; if (k === 'under') S.zoom[S.scene] = near(); const out = S.order.filter(isOut); if (out[2]) S.out[out[2]].to = 0; }
    else if (S.hand === k) S.hand = S.order.find(isOut) || k;
  };
  const putAway = () => { S.back = S.order.filter(isOut); for (const k of DISPLAYS) S.out[k].to = 0; };
  const tapped = () => { const wrong = DISPLAYS.find((k) => alerts()[k] && !isOut(k)); if (wrong) return call(wrong); if (DISPLAYS.some(isOut)) return putAway(); for (const k of [...S.back].reverse()) call(k); };
  const near = () => (S.scene === 'space' && S.trouble ? 2 : S.scene === 'flight' ? 1 : S.scene === 'space' ? 1 : 1);

  const TOP = 216, PITCH = 32, SHOWN = 8, GO_WIDE = 238;
  const inSight = () => { const n = rows().length, last = Math.max(0, n - SHOWN); if (S.sel < S.top + 1) S.top = S.sel - 1; if (S.sel > S.top + SHOWN - 2) S.top = S.sel - SHOWN + 2; S.top = clamp(S.top, 0, last); };
  const goPlace = (i) => TOP + (i - S.topAt) * PITCH, goFar = (y) => goSpine(y) + GO_WIDE;
  const keepOnly = (k) => { const name = rows()[S.sel]?.n; S.keep = k; S.sel = Math.max(0, rows().findIndex((r) => r.n === name)); S.top = 0; inSight(); S.lit = S.sel; S.topAt = S.top; };
  const pick = () => { const r = rows()[S.sel]; if (!r) return; if (S.picked === r.n) { S.picked = null; return; } S.picked = r.n; S.since = S.now; S.shut = S.now + 0.45; };
  const flip = (i = S.shipSel) => { const k = SHIP[i][0]; S.ship[k] = 1 - S.ship[k]; };
  // The place under it kept as one's own: it joins the list.
  const keepPlace = () => { if (S.scene === 'space') return; const n = `Mark ${S.marks.length + 1}`; S.marks.push({ n, kind: 'mark', f: S.scene === 'hover' ? 'jungle' : 'temperate forest', d: '0 m', t: '', dock: [792, 648, 90] }); S.marked = S.now; };

  // ---------- The view, the rail and its two tabs, as they are now ----------
  const loaded = {}, tapes = {};
  const tape = (img, dx, dy) => (tapes[S.scene] ??= (() => { const c = document.createElement('canvas'); c.width = 424; c.height = 62; const q = c.getContext('2d'), f = img.naturalWidth / W; q.drawImage(img, (580 + dx) * f, -dy * f, 424 * f, 62 * f, 0, 0, 424, 62); q.globalCompositeOperation = 'destination-in';
    for (const [x0, y0, x1, y1] of [[0, 0, 60, 0], [424, 0, 364, 0], [0, 62, 0, 44]]) { const l = q.createLinearGradient(x0, y0, x1, y1); l.addColorStop(0, 'rgba(0,0,0,0)'); l.addColorStop(1, '#000'); q.fillStyle = l; q.fillRect(0, 0, 424, 62); } return c; })());
  const background = () => { const img = loaded[S.scene]; if (!img) { g.fillStyle = '#000'; g.fillRect(0, 0, W, H); return; } g.drawImage(img, 0, 0, W, H); g.drawImage(tape(img, ...(S.scene === 'hover' ? [0, -52] : [-400, 0])), 580, 0, 424, 62); };
  const glass = () => path([...PILLAR_LINE, ...SILL.slice(1), [W, 0]], true);
  const FIGURES = {
    flight: [['FLIGHT', '30', '30.4', 'm/s', '', '2,394', 'm', 'R 616 m'], ['FLIGHT', '90', '88.2', 'm/s', '', '1,310', 'm', 'R 341 m']],
    hover: [['HOVER', '0', '0.0', 'm/s', 'R', '3.6', 'm', 'alt 576 m'], ['HOVER', '0', '0.0', 'm/s', 'R', '3.6', 'm', 'alt 576 m']],
    space: [['SPACE', '100', '7.41', 'km/s', '', '390.2', 'km', 'AP 663.5 km'], ['SPACE', '60', '6.02', 'km/s', '', '118.4', 'km', 'AP 121.7 km']],
  };
  const rail = () => {
    const out = []; for (let y = 30; y < 640; y += 6) out.push(offPillar(y, 5));
    const tabs = [[454, 647], [553, 673], [572, 655], [730, 655], [742, 676], [774, 676], [780, 669], [804, 669], [810, 676], [813, 676], [819, 655], [1104, 655], [1126, 698], [1139, 698], [1280, 667], [1551, 667], [1559, 681], [1584, 681]];
    line([...out, ...tabs], fading(BLUE, [0, 60], [0, 690], [[0, 0], [0.52, 0.82], [1, 0.85]]), 1.8);
    line([[458, 640], [548, 664]], LIGHT, 1, { op: 0.5, glow: 1 }); line([[1140, 690], [1281, 660], [1548, 660]], LIGHT, 1, { op: 0.45, glow: 1 });
    const inner = []; for (let y = 470; y < 638; y += 8) inner.push(offPillar(y, 12)); line(inner, fading(LIGHT, [0, 470], [0, 640], [[0, 0], [0.4, 0.5], [1, 0.5]]), 1, { glow: 1 });
    shape([[453, 640], [459, 646], [453, 652], [447, 646]], LIGHT, { glow: 6 });
    const F = FIGURES[S.scene][S.trouble]; word(586, 671, F[0], { size: 11.5, c: LIGHT, ls: 2.6 }); let x = 718; x -= word(x, 671, '%', { size: 11, c: PALE, to: 'right' }) + 4; x -= word(x, 671, F[1], { c: GOLD, to: 'right' }) + 5; word(x, 671, 'THR', { size: 11, c: PALE, to: 'right' });
    x = 832; x += word(x, 671, F[2], { size: 17, c: GOLD }) + 4; word(x, 671, F[3], { c: PALE }); x = 926; if (F[4]) x += word(x, 671, F[4], { c: CYAN }) + 4; x += word(x, 671, F[5], { size: 17, c: GOLD }) + 4; x += word(x, 671, F[6], { c: PALE }) + 12; word(x, 671, F[7], { size: 11, c: CYAN, op: 0.85 });
  };
  const kept = { of: '', on: document.createElement('canvas') };
  const railKept = () => { const of = `${S.scene} ${S.trouble} ${SCALE} ${canvas.width}`; if (kept.of !== of) { kept.on.width = canvas.width; kept.on.height = canvas.height; const was = [g, A]; g = kept.on.getContext('2d'); A = 1; g.setTransform(SCALE, 0, 0, SCALE, 0, 0); rail(); [g, A] = was; kept.of = of; } g.save(); g.globalAlpha = A; g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(kept.on, 0, 0); g.restore(); };
  // The light along the rail where a display leaves it: with its words, not before them.
  const lit = (k, v, c = LIGHT) => { const t = clamp(v); if (t <= 0) return; const o = { op: 0.35 + 0.65 * Math.sin(Math.PI * clamp(t * 1.05)), glow: 8 }, e = soft(t);
    if (k === 'go') { const half = mix(4, 60, e), p = []; for (let y = 176 - half; y <= 176 + half; y += 6) p.push(offPillar(y, 5)); line(p, c, 2.8, o); }
    if (k === 'ship') { const half = mix(4, 78, e); line([[1281 - half * 0.6, 667 + half * 0.13], [1281, 667], [1281 + half, 667]], c, 2.8, o); }
    if (k === 'under') line([[mix(792, 742, e), 676], [774, 676], [780, 669], [804, 669], [810, 676], [mix(792, 819, e), 676]], c, 2.8, o); };
  // Its title: a small tab, underlined gold. From where to where it is.
  const title = (x, y, s, to = 1) => { const w = wide(s, 12, 2.2) + 20, a = to > 0 ? x : x - w - 20; line([[a, y], [a + 10, y - 12], [a + 10 + w, y - 12], [a + 20 + w, y]], BLUE, 1.8); word(a + 20, y, s, { ls: 2.2 }); line([[a + 14, y + 5], [a + 14 + w, y + 5]], GOLD, 1, { op: 0.65, glow: 2 }); return [a, a + 20 + w]; };

  // Rows come one just after another, the whole of them within the display's 0.2 s.
  const come = (k, i, n) => soft(clamp(S.out[k].v * 2.6 - 1.2 * i / Math.max(1, n)));

  // ---------- Left: where to go ----------
  const goPane = () => { const v = soft(S.out.go.v * 1.7), foot = Math.min(TOP + SHOWN * PITCH - 12, goPlace(rows().length) - 12), [a, b] = [[], []]; for (let y = 200; y <= foot; y += 12) { a.push([goSpine(y) + 14, y]); b.unshift([goFar(y) + 10, y]); } pane([...a, ...b], v, 17);
    const y = goPlace(S.lit); pane([[goFar(y) + 48, y - 36], [goFar(y) + 120, y - 36], [goFar(y) + 120, y + 40], [goFar(y) + 48, y + 40]], v * 0.8, 20); };
  // What the row in hand is, seen in small: a world as it is, a piece of its land, the gate.
  const sight = (r, x, y, v) => {
    const spin = S.now * 0.18;
    if (r.kind === 'moon' || r.kind === 'planet') { SOLIDS.begin('sight'); SOLIDS.drawWorld(r.look, { at: [65, 65], r: r.kind === 'moon' ? 31 : 38, spin, seed: r.n.length * 3.7 + r.n.charCodeAt(r.n.length - 1), strong: v, lines: 0.5 }); }
    else if (r.kind === 'gate') { const view = SOLIDS.begin('sight', { eye: [0, 1.2, 14.5], at: [0, 0, 0], up: 0.62 }), t = 0.5 * Math.sin(S.now * 0.5); SOLIDS.drawStood(view, 'ring', [[0, 0, 0, 1.12, ...light(GOLD), 1]], { turn: t, strong: v }); }
    else if (SAMPLES.SMALL[r.n]) { const over = SAMPLES.SMALL[r.n]; if (sight.of !== r.n) { SOLIDS.makeSheet('small', { nx: 72, nz: 26, box: [-1, 1, -1, 1], round: true, high: 0.9, foot: 0.12, over }); sight.of = r.n; } const a = spin * 0.8, view = SOLIDS.begin('sight', { eye: [3.5 * Math.sin(a), 2.7, 3.5 * Math.cos(a)], at: [0, 0.14, 0], up: 0.56 }); SOLIDS.drawSheet(view, 'small', { cells: [0, 0], strong: v, low: [0.02, 0.24, 0.40], top: [0.36, 0.86, 0.98] }); }
    else return mark(x, y, r.kind, WHITE, 2.4);
    g.save(); g.globalAlpha = A; SOLIDS.copy(g, x - 65, y - 65); g.restore();
  };
  const VECTOR = { flight: 300, hover: 430, space: 330 };
  const brackets = (x, y, r, c, w = 1.7) => { for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) line([[x + a * r, y + b * (r - 6)], [x + a * r, y + b * r], [x + a * (r - 6), y + b * r]], c, w); };
  const arrow = ([x, y, deg], c, glow = 4) => { const [dx, dy] = [Math.cos(deg * Math.PI / 180), Math.sin(deg * Math.PI / 180)]; shape([[x + dx * 9, y + dy * 9], [x - dx * 5 - dy * 8, y - dy * 5 + dx * 8], [x - dx * 2, y - dy * 2], [x - dx * 5 + dy * 8, y - dy * 5 - dx * 8]], c, { glow }); };
  const iconsAt = () => { const x = pillarX(176) + 8 + wide('WHERE TO GO', 12, 2.2) + 40 + 26; return filters().map(([k, kind, name], i) => ({ k, kind, name, x: x + i * 30, y: 169 })); };
  const going = () => {
    const v = soft(S.out.go.v), said = soft(S.out.go.v * 1.7), hand = S.hand === 'go', list = rows(), n = list.length; if (v <= 0.01) return;
    g.save(); g.translate((1 - v) * -18, 0);
    alpha(v, () => {
      title(pillarX(176) + 8, 176, 'WHERE TO GO');
      for (const { k, kind, name, x, y } of iconsAt()) { const on = S.keep === k; mark(x, y, kind, on ? WHITE : LIGHT, 1.35, { op: on ? 1 : 0.6 }); if (on) line([[x - 8, 181], [x + 8, 181]], GOLD, 1.4, { glow: 3 }); if (S.tip === k) word(x, 151, name, { size: 11, c: PALE, to: 'center' }); }
      const end = Math.min(TOP + SHOWN * PITCH - 8, goPlace(n - 1) + 14), p = []; for (let y = 182; y <= mix(190, end, v); y += 6) p.push([goSpine(y), y]); line(p, fading(BLUE, [0, 182], [0, end + 4], [[0, 1], [1 - 40 / (end - 182), 1], [1, 0]]), 1.8, { op: hand ? 1 : 0.6 });
    });
    alpha(said * (hand ? 1 : 0.72), () => {
      // (The row in hand: a band of light off the spine.)
      const y0 = goPlace(S.lit), s = [goSpine(y0 - 17), goSpine(y0 + 17)]; if (n) { shape([[s[0] + 2, y0 - 17], [s[0] + GO_WIDE + 12, y0 - 17], [s[1] + GO_WIDE + 12, y0 + 17], [s[1] + 2, y0 + 17]], fading(CYAN, [s[0], 0], [s[0] + GO_WIDE + 20, 0], [[0, 0.36], [0.55, 0.12], [1, 0]]), { glow: 0 }); for (const [x, y] of [[s[0], y0 - 17], [s[1], y0 + 17]]) line([[x + 2, y], [x + GO_WIDE, y]], fading(CYAN, [x, 0], [x + GO_WIDE, 0], [[0, 0.75], [1, 0]]), 1, { glow: 0 }); }
      list.forEach((r, i) => {
        const y = goPlace(i), more = clamp((TOP + (SHOWN - 0.45) * PITCH - y) / (S.topAt < n - SHOWN - 0.02 ? 44 : 6)), less = clamp((y - TOP + 14) / (S.topAt > 0.02 ? 40 : 6)), seen = Math.min(more, less); if (seen <= 0) return;
        const near = clamp(1 - Math.abs(i - S.lit)), x = goSpine(y), end = goFar(y), chosen = S.picked === r.n;
        const c = come('go', i - S.topAt, SHOWN); alpha(seen * c, () => {
          g.save(); g.translate((1 - c) * -14, 0); mark(x, y, r.kind, chosen ? GOLD : near > 0.5 ? WHITE : CYAN, mix(0.95, 1.3, near));
          const up = r.f || r.t ? 5.5 * near : 0; word(x + 24, y + 4.5 - up, r.n, { size: mix(12.5, 16, near), c: chosen ? GOLD : WHITE });
          if (near < 1) alpha(1 - near, () => word(end, y + 4.5, r.d, { c: CYAN, to: 'right' }));
          if (near > 0) alpha(near, () => { if (r.f) word(x + 25, y + 13, r.f, { size: 11, c: PALE }); word(end, y - (r.t ? 1 : -4.5), r.t || r.d, { size: 14, c: chosen ? GOLD : WHITE, to: 'right' }); if (r.t) word(end, y + 13, r.d, { size: 11, c: CYAN, to: 'right' }); });
          g.restore();
        });
      });
    });
    g.restore();
    // Its picture beside it; from there on to its place on the glass, or its arrow at the glass's edge.
    const r = list[Math.round(S.lit)]; if (!r || !hand) return;
    const y = goPlace(S.lit), x = goFar(y) + 84, c = S.picked === r.n ? GOLD : CYAN, k = said * clamp(1 - Math.abs(S.lit - Math.round(S.lit)) * 2.4), seen = clamp((TOP + SHOWN * PITCH - y) / 30);
    alpha(k * seen, () => { sight(r, x, y + 2, 1); });
    alpha(k * soft(S.out.go.v * 1.6 - 0.6), () => { if (!r.at) { arrow(r.dock, c, 11); return; } const [tx, ty] = r.at, from = [x + 48, y + 2], p = []; for (let i = 0; i <= 48; i++) { const t = i / 48; p.push([mix(from[0], tx, t), mix(from[1], ty, soft(t))]); }
      let run = []; const far = p.filter((q) => Math.hypot(q[0] - tx, q[1] - ty) > 20), send = () => { line(run, c, 1.3, { op: 0.75, dash: [5, 6], glow: 2, off: -S.now * 14 }); run = []; }; for (const q of far) if (Math.hypot(q[0] - 792, q[1] - VECTOR[S.scene]) < 44) send(); else run.push(q); send(); brackets(tx, ty, 13, c); });
  };

  // ---------- Right: the jumper itself, turned as it is, its parts lit as they are; under it what can be turned on or off ----------
  const SHIP_WIDE = 196, shipRow = (i) => 508 + i * 32, SHIP_AT = [1150, 322];
  const shipPane = () => { const v = soft(S.out.ship.v * 1.7); pane([[1210, 356], [shipSpine(356) - 14, 356], [shipSpine(470) - 12, 470], [shipSpine(584) - 12, 584], [shipSpine(584) - SHIP_WIDE + 2, 584], [shipSpine(480) - SHIP_WIDE, 480], [1180, 420]], v, 17); };
  const shipOut = () => {
    const v = soft(S.out.ship.v), said = soft(S.out.ship.v * 1.7), hand = S.hand === 'ship', P = S.parts, wrong = alerts().ship; if (v <= 0.01) return;
    g.save(); g.translate(0, (1 - v) * 14);
    alpha(v, () => { title(shipSpine(336) + 8, 336, 'THE JUMPER', -1); const p = []; for (let y = 660; y >= mix(660, 342, v); y -= 6) p.push([shipSpine(y), y]); line(p, fading(BLUE, [0, 342], [0, 660], [[0, 1], [0.7, 1], [0.86, 0.45], [1, 0.45]]), 1.8, { op: hand ? 1 : 0.6 }); });
    // It turns as the jumper does; seen from behind and over it, its nose the way one looks.
    const view = SOLIDS.begin('ship', { eye: [13.6, 7.6, -16.6], at: [0, 1.1, 0.1], up: 0.385 }), sway = Math.sin(S.now * 0.7), fly = S.scene !== 'hover', model = M.mul(M.turnZ(0.09 * sway * (fly ? 1 : 0.25)), M.turnX(-0.05 * Math.sin(S.now * 0.53 + 1) * (fly ? 1 : 0.4) - (fly ? 0.04 : 0)));
    const on = mix(0.22, 1, P.power), hull = V.mul([0.07, 0.62, 0.82], on), handed = hand ? SHIP[S.shipSel][0] : null, more = 1 + 0.35 * Math.sin(S.now * 5), rampC = wrong ? light(DANGER) : P.ramp > 0.04 ? light(GOLD) : V.mul(hull, handed === 'ramp' ? 1.7 : 1), podC = V.mul(V.add(V.mul(light(GOLD), P.pods * P.power), V.mul(hull, 1 - P.pods * P.power)), handed === 'power' ? 0.9 + 0.3 * more : 1);
    SOLIDS.drawShip(view, model, { ramp: P.ramp, pods: P.pods * P.power, colours: [hull, V.mul([0.35, 0.95, 1.1], mix(0.3, 1, P.power)), rampC, podC], strong: 1 });
    alpha(said, () => { g.save(); g.globalAlpha = A; SOLIDS.copy(g, ...SHIP_AT); g.restore(); });
    const at = (p) => { const q = view.point(M.put(model, p)); return [SHIP_AT[0] + q[0], SHIP_AT[1] + q[1]]; };
    if (P.lights > 0.02) alpha(said * P.lights * P.power, () => { for (const x of [-1.05, 1.05]) { const [a, b, c] = [at([x, 0.45, 4.2]), at([x - 1.1, -0.1, 9.4]), at([x + 1.1, -0.1, 9.4])]; shape([a, b, c], fading(GOLD, a, [(b[0] + c[0]) / 2, (b[1] + c[1]) / 2], [[0, 0.75], [1, 0]]), { glow: 0 }); ring(...a, 1.6, WHITE, 0, { fill: 1, glow: 8 }); } });
    alpha(said, () => {
      SHIP.forEach(([k, name, key, says], i) => {
        const y = shipRow(i), x = shipSpine(y), is = S.ship[k], near = hand ? clamp(1 - Math.abs(i - S.shipLit)) : 0, bad = k === 'ramp' && wrong, c = bad ? DANGER : is ? GOLD : LIGHT;
        if (near > 0.01) { shape([[x - SHIP_WIDE - 8, y - 14], [shipSpine(y - 14) - 2, y - 14], [shipSpine(y + 14) - 2, y + 14], [x - SHIP_WIDE - 8, y + 14]], fading(CYAN, [x, 0], [x - SHIP_WIDE - 8, 0], [[0, 0.36 * near], [0.55, 0.12 * near], [1, 0]]), { glow: 0 }); }
        ring(x, y, mix(4.6, 5.8, near), c, 1.6, { fill: is ? 1 : 0.12, glow: is ? 9 : 3 });
        word(x - SHIP_WIDE, y + 5, name, { size: mix(12.5, 16, near), op: mix(0.88, 1, near) }); word(x - 20, y + 5, says[is], { size: mix(12, 14, near), c: bad ? DANGER : is ? GOLD : PALE, to: 'right' });
        if (near > 0.01) { const w = wide(name, 16); word(x - SHIP_WIDE + w + 12, y + 5, key, { size: 11, c: LIGHT, op: near }); }
      });
      // The part in hand, pointed at on the jumper.
      if (hand) { const i = S.shipSel, k = SHIP[i][0], p = at(k === 'ramp' ? [0, mix(1.35, -0.15, P.ramp), mix(-3.35, -4.3, P.ramp)] : k === 'lights' ? [1.05, 0.45, 4.2] : [1.9, 1.3, -1.4]), y = shipRow(i), x = shipSpine(y) - SHIP_WIDE - 16, c = k === 'ramp' && wrong ? DANGER : WHITE; ring(...p, 4, c, 1.4); line([[p[0] - 4, p[1] + 1], [x, p[1] + (x - p[0]) * -0.14], [x, y], [x + 10, y]], c, 1, { op: 0.75, glow: 2 }); }
    });
    g.restore();
  };

  // ---------- Under the way ahead: what is under it, one piece of the world in every mode ----------
  const UNDER_AT = [572, 428], WORDS = 984;
  const REACH = { flight: [5, 20, 60], hover: [14, 25, 60], space: [62, 156, 620] };
  const reach = () => { const r = REACH[S.scene], k = clamp(S.zoomAt, 0, 2), i = Math.min(1, Math.floor(k)); return r[i] * (r[i + 1] / r[i]) ** (k - i); };
  // The ground ahead: how far it is told, the jumper's height and how fast, where its way meets the ground, the highest it passes over.
  const strip = () => { const long = S.scene === 'flight' ? reach() : 20, [high, speed] = S.trouble ? [1.31, 88.2] : [2.394, 30.4]; let [hits, top] = [null, [0, 0]]; for (let d = 0.2; d <= Math.max(20, long); d += 0.1) { const h = SAMPLES.ahead(d); if (d <= long && h > top[1]) top = [d, h]; if (!hits && h > high - 0.03) { const s = Math.round(d * 1000 / speed); hits = { d, t: s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, '0')} s` }; } } return { long, high, speed, hits, top }; };
  const LONG = 3.3, TALL = 0.62;
  const flightLand = (v) => {
    const s = strip(), up = TALL / Math.max(2.4, s.high), along = LONG / s.long, key = `${s.long.toFixed(2)} ${S.trouble}`;
    if (flightLand.of !== key) { SOLIDS.makeSheet('ahead', { nx: 34, nz: 110, box: [-0.62, 0.62, 0, -LONG], high: 1.72 * up, foot: 0.05, over: (x, z) => { const d = Math.max(0, -z) / along, a = x * 4.2 * Math.sqrt(s.long / 20), h = SAMPLES.ahead(d, a), near = soft((h - s.high + 0.10) / 0.12) * soft(1.5 - Math.abs(x) / 0.2); return [h * up, 0, near, 0]; } }); flightLand.of = key; }
    const view = SOLIDS.begin('under', { eye: [-0.62, 1.02, 2.3], at: [-0.03, 0.1, -0.95], up: 0.46 }); view.seen = M.mul(view.seen, M.scale(1, Math.max(0.02, v), 1));
    SOLIDS.drawSheet(view, 'ahead', { cells: [2.42, 4 / LONG], ends: [-2.5, -LONG] });
    SOLIDS.drawShip(view, M.mul(M.move(0, s.high * up, 0.05), M.mul(M.turnY(Math.PI), M.scale(0.028))), { pods: 1, colours: [light(GOLD), light(WHITE), light(GOLD), light(GOLD)] });
    SOLIDS.copy(g, ...UNDER_AT);
    const at = (x, h, d) => { const q = M.put(view.seen, [x, h * up, -d * along]); return [UNDER_AT[0] + (q[0] + 1) * 220, UNDER_AT[1] + (1 - q[1]) * 115]; };
    // Its way over the land at its height, its foot on the land; where the two meet.
    const end = s.hits && s.hits.d <= s.long ? s.hits.d : s.long, c = s.hits && s.hits.d <= s.long ? DANGER : GOLD, way = [], foot = []; for (let i = 0; i <= 60; i++) { const d = mix(0.4 / along * 0.3, end, i / 60); way.push(at(0, s.high, d)); foot.push(at(0, SAMPLES.ahead(d) + 0.02, d)); }
    line(foot, fading(GOLD, foot[0], foot[60], [[0, 0.75], [1, 0.25]]), 1.2, { glow: 1 }); for (let i = 0; i <= 60; i += 10) line([way[i], foot[i]], GOLD, 0.8, { op: 0.3 * (1 - i / 80), glow: 0 });
    line(way, fading(GOLD, way[0], way[60], [[0, 1], [0.6, 0.9], [1, c === DANGER ? 1 : 0.15]]), 1.7);
    if (c === DANGER) { const [x, y] = way[60], beat = (S.now * 0.9) % 1; for (const k of [-1, 1]) line([[x - 6, y - 6 * k], [x + 6, y + 6 * k]], DANGER, 2.4); ring(x, y, 8 + 14 * beat, DANGER, 1.4, { op: 1 - beat }); }
    else if (s.top[1] > 0) { const [x, y] = at(0, s.top[1], s.top[0]); line([[x, y - 3], [x, y - 11]], PALE, 1, { glow: 1 }); word(x, y - 14, `${Math.round(s.top[1] * 1000).toLocaleString('en')} m`, { size: 11, c: PALE, to: 'center' }); }
    for (const k of [0.25, 0.5, 0.75]) { const [x, y] = at(0.62 / 1, 0, s.long * k), q = view.point([0.62, -0.05, -LONG * k]); word(UNDER_AT[0] + q[0] + 8, UNDER_AT[1] + q[1] + 6, k === 0.5 ? `${Math.round(s.long / 2 * 10) / 10} km` : '', { size: 10.5, c: PALE, op: 0.9 }); void x; void y; }
    return s;
  };
  // (Where it hovers; in trouble, with a trunk beside its middle.)
  const TRUNK = [...SAMPLES.TREES].sort((a, b) => Math.hypot(a[0], a[1]) - Math.hypot(b[0], b[1]))[0], spotOf = () => (S.trouble ? [TRUNK[0] + 2.4, TRUNK[1] + 1.6] : [6, 1]);
  const hoverLand = () => {
    const R = reach(), [cx, cz] = spotOf(), u = 1 / R, ground = SAMPLES.under(cx, cz), key = `${R.toFixed(1)} ${S.trouble}`, cell = (v) => (Math.floor(v * 8) + 0.5) / 8;
    if (hoverLand.of !== key) { const known = new Map(), fit = (x, z) => { const k = `${x} ${z}`; if (!known.has(k)) known.set(k, SAMPLES.fits(cx + x * R, cz + z * R) ? 1 : 0); return known.get(k); }; SOLIDS.makeSheet('under', { nx: 64, nz: 64, box: [-1, 1, 1, -1], high: 3.4 * u, foot: 3.2 * u + 0.05, over: (x, z) => [(SAMPLES.under(cx + x * R, cz + z * R) - ground) * u, fit(cell(clamp(x, -0.999, 0.999)), cell(clamp(z, -0.999, 0.999))), 0, 0] }); hoverLand.of = key;
      let best = null; for (let i = -8; i < 8; i++) for (let j = -8; j < 8; j++) { const [x, z] = [(i + 0.5) / 8, (j + 0.5) / 8], d = Math.hypot(x, z) * R; if (fit(x, z) && (!best || d < best.d)) best = { x, z, d }; } hoverLand.best = best; hoverLand.here = SAMPLES.fits(cx, cz); }
    const view = SOLIDS.begin('under', { eye: [0, 2.35, 3.35], at: [0, -0.07, 0.07], up: 0.52 });
    SOLIDS.drawSheet(view, 'under', { cells: [4, 4] });
    SOLIDS.drawStood(view, 'ring', [[(SAMPLES.GATE[0] - cx) * u, (SAMPLES.under(...SAMPLES.GATE) - ground + 3.2) * u, (SAMPLES.GATE[1] - cz) * u, u, ...light(GOLD), 1]].filter((q) => Math.max(Math.abs(q[0]), Math.abs(q[2])) < 1), { turn: 0.5 });
    SOLIDS.drawShip(view, M.mul(M.move(0, 3.6 * u, 0), M.mul(M.turnY(Math.PI), M.scale(u))), { ramp: S.parts.ramp, colours: [light(GOLD), light(WHITE), light(GOLD), light(GOLD)] });
    SOLIDS.blend(true); SOLIDS.drawStood(view, 'crown', SAMPLES.TREES.map(([x, z, t]) => [(x - cx) * u, (SAMPLES.under(x, z) - ground) * u, (z - cz) * u, t * u * 0.62, 0.30, 0.72, 0.80, 0.82]).filter((q) => Math.max(Math.abs(q[0]), Math.abs(q[2])) < 0.96).sort((a, b) => a[2] - b[2]), { body: 0.28 }); SOLIDS.blend(false);
    SOLIDS.copy(g, ...UNDER_AT);
    // Where it stands: clear, or the nearest place that is.
    const at = (x, z, h = 0.01) => { const q = view.point([x, (SAMPLES.under(cx + x * R, cz + z * R) - ground) * u + h, z]); return [UNDER_AT[0] + q[0], UNDER_AT[1] + q[1]]; }, b = hoverLand.best;
    if (!hoverLand.here && b) { const [w, l] = [1.9 * u, 4.7 * u], box = [[-w, l], [w, l], [w, -l * 0.6], [0, -l], [-w, -l * 0.6], [-w, l]].map(([x, z]) => at(b.x + x, b.z + z)); line(box, WHITE, 1.6, { glow: 6 }); const d = Math.hypot(b.x, b.z), from = Math.min(0.4, 5 * u / d); line([at(b.x * from, b.z * from), at(b.x * (1 - from), b.z * (1 - from))], WHITE, 1.3, { dash: [4, 4], glow: 2, off: -S.now * 10 }); }
    return { R, b, here: hoverLand.here };
  };
  // The world under it as a ball, its path over it, both to one scale; `R`: the ball's half-width, points.
  const globe = (v) => {
    const R = reach(), at = [mix(220, 220, 1), mix(mix(22, 50, clamp((R - 156) / 300)) + R, 118, clamp((120 - R) / 54))];
    SOLIDS.begin('under'); SOLIDS.drawWorld('world', { at, r: R, spin: 0.9 + S.now * 0.004, lean: 0.62, sun: [-0.75, 0.62, 0.35], seed: 5.3, strong: soft(v), fade: [mix(0.16, 0.36, clamp((R - 156) / 300)), mix(0.16, 0.4, clamp((R - 156) / 300)), mix(0.05, 0.2, clamp((R - 156) / 300))] }); SOLIDS.copy(g, ...UNDER_AT);
    // (Its plane: through the ball's middle; from where it is, on ahead to the right and away.)
    const P = V.unit(S.trouble ? [-0.09, 0.985, 0.2] : [-0.42, 0.80, 0.43]), Q0 = S.trouble ? [1, 0.05, 0.12] : [0.93, 0.30, 0.02], Q = V.unit(V.sub(Q0, V.mul(P, V.dot(Q0, P)))), [first, last, low, high] = S.trouble ? [118.4, 9.2, 0, 121.7] : [390.2, 360, 390.2, 663.5];
    const km = (a) => (S.trouble ? Math.max(0, first + 9 * Math.sin(a / 2.4) - (first + 9 * Math.sin(last / 2.4)) * (a / last) ** 2.2) : mix(low, high, (1 - Math.cos((a + 14) * Math.PI / 180)) / 2)), put = (a, h) => { const t = a * Math.PI / 180, r = R * (1 + h / 6371), p = V.mul(V.add(V.mul(P, Math.cos(t)), V.mul(Q, Math.sin(t))), r); return [UNDER_AT[0] + at[0] + p[0], UNDER_AT[1] + at[1] - p[1], p[2] < 0 && Math.hypot(p[0], p[1]) < R]; };
    const N = 180, way = Array.from({ length: N + 1 }, (_, i) => { const a = last * i / N; return { p: put(a, km(a)), q: put(a, 0) }; }), c = S.trouble ? DANGER : GOLD;
    g.save(); g.beginPath(); g.rect(UNDER_AT[0] + 24, UNDER_AT[1] - 30, 392, 248); g.clip();
    const runs = (hid, f) => { let run = []; for (const w of way) if (w.p[2] === hid) run.push(w); else { f(run); run = []; } f(run); };
    runs(false, (r) => { if (r.length > 1) { line(r.map((w) => w.q), GOLD, 1, { op: 0.3, glow: 0 }); shape([...r.map((w) => w.p), ...r.map((w) => w.q).reverse()], c, { op: 0.13, glow: 0 }); } });
    runs(false, (r) => line(r.map((w) => w.p), GOLD, 1.9)); 
    if (S.trouble) { const [x, y] = way[N].p, beat = (S.now * 0.9) % 1; line(way.slice(N * 0.7).map((w) => w.p), DANGER, 2.1); for (const k of [-1, 1]) line([[x - 6, y - 6 * k], [x + 6, y + 6 * k]], DANGER, 2.4); ring(x, y, 8 + 14 * beat, DANGER, 1.4, { op: 1 - beat }); }
    const [jx, jy] = way[0].p, [kx, ky] = way[2].p, t = Math.atan2(ky - jy, kx - jx), v2 = (a, b) => [jx + a * Math.cos(t) - b * Math.sin(t), jy + a * Math.sin(t) + b * Math.cos(t)]; shape([v2(10, 0), v2(-6, 5), v2(-3, 0), v2(-6, -5)], GOLD, { glow: 8 });
    const gate = V.unit([0.36, 0.86, 0.37]), gx = UNDER_AT[0] + at[0] + gate[0] * R, gy = UNDER_AT[1] + at[1] - gate[1] * R; if (!S.trouble) { mark(gx, gy, 'gate', GOLD, 0.95); }
    g.restore();
  };
  const facts = (x, y, name, lines, c = WHITE) => { word(x, y, name, { size: 16, c }); lines.forEach(([s, col], i) => word(x, y + 18 + i * 16, s, { c: col || CYAN })); };
  const underPane = () => { const v = soft(S.out.under.v * 1.7); pane([[WORDS - 4, 548], [WORDS + 178, 548], [WORDS + 178, 604], [WORDS - 4, 604]], v, 17); if (S.scene !== 'hover') pane(S.scene === 'flight' ? [[640, 520], [900, 480], [1000, 520], [950, 640], [640, 640]] : [[590, 560], [792, 470], [994, 560], [994, 640], [590, 640]], v * 0.7, 26); else pane([[660, 540], [924, 540], [960, 640], [624, 640]], 0.5, 22); };
  const under = () => {
    const v = soft(S.out.under.v), said = soft(S.out.under.v * 1.7), hand = S.hand === 'under' && v > 0.01, y = 564; let told = null;
    if (S.scene === 'hover') { const h = hoverLand(); told = h; const [c, s] = h.here ? [CYAN, 'CLEAR TO LAND'] : [DANGER, 'A TRUNK IN THE WAY']; word(WORDS, 640, s, { size: 11.5, c, ls: 1.4 }); if (!h.here && h.b) word(WORDS, 656 - 32, `clear ${Math.round(h.b.d)} m ${Math.abs(h.b.x) > Math.abs(h.b.z) ? (h.b.x < 0 ? 'to the left' : 'to the right') : h.b.z < 0 ? 'ahead' : 'behind'}`, { size: 12, c: WHITE }); }
    if (v <= 0.01) return;
    if (S.scene !== 'hover') { alpha(said, () => { g.save(); g.globalAlpha = A; if (S.scene === 'flight') told = flightLand(v); else globe(v); g.restore(); }); alpha(v * 0.4, () => { line([[780, 668], [768, 650]], CYAN, 1); line([[804, 668], [816, 650]], CYAN, 1); }); }
    g.save(); g.translate(0, (1 - v) * 10);
    alpha(said * (hand ? 1 : 0.85), () => {
      if (S.scene === 'space') S.trouble ? facts(WORDS, y, 'Comes down', [['in 2 min 50 s · at 7.9 km/s', PALE], ['nose up, full throttle: clear', CYAN]], DANGER) : facts(WORDS, y, 'Stays up', [['390 to 663 km high', CYAN], ['once round in 1 h 35 min', PALE]]);
      else if (S.scene === 'hover') facts(WORDS, y, 'Jungle', [['947 hPa · 1.14 g · light haze'], ['limestone · rain 2.2 m · 30 °C', PALE]]);
      else if (told.hits && told.hits.d <= told.long) facts(WORDS, y, 'The ground', [[`in ${told.hits.t} · ${told.hits.d.toFixed(1)} km`, PALE], [`climb ${Math.ceil((1.62 - told.high) * 100) * 10} m to clear it`, CYAN]], DANGER);
      else facts(WORDS, y, 'Temperate forest', [[`clears it all by ${Math.round((told.high - told.top[1]) * 1000).toLocaleString('en')} m`], ['741 hPa · 1.1 g · 12 °C', PALE]]);
      // How far it is told: three steps, the wheel or up and down.
      const says = { flight: ['5 km', '20 km', '60 km'], hover: ['14 m', '25 m', '60 m'], space: ['all of it', 'nearer', 'its path'] }[S.scene]; if (hand) for (let i = 0; i < 3; i++) { const near = clamp(1 - Math.abs(S.zoomAt - i)); ring(WORDS + 4 + i * 13, y - 26, mix(2.2, 3.6, near), near > 0.5 ? GOLD : LIGHT, 0, { fill: 1, op: mix(0.55, 1, near) }); if (near > 0.5) word(WORDS + 46, y - 22, says[i], { size: 11, c: PALE }); }
    });
    if (S.now - S.marked < 1.6 && S.marks.length) { const k = (S.now - S.marked) / 1.6; alpha(1 - soft(k * 1.4 - 0.4), () => { mark(792, 540 - 26 * soft(k * 2), 'mark', GOLD, 2.2); word(812, 540 - 26 * soft(k * 2), S.marks[S.marks.length - 1].n, { size: 14, c: GOLD }); }); }
    g.restore();
  };

  // ---------- The world: where it goes, its places, the target; no line on the ground, no path on the glass (the owner, 2026-12-23) ----------
  const inDisplay = ([x, y]) => Math.max(x > 1150 && x < shipSpine(y) + 20 && y > 316 && y < 610 ? S.out.ship.v : 0, x < goFar(y) + 40 && y > 150 && y < 470 ? S.out.go.v : 0, x > 640 && x < 1170 && y > 470 && y < 652 ? S.out.under.v : 0);
  const world = () => {
    const vy = VECTOR[S.scene];
    if (S.scene === 'flight') { for (const [a, b] of [[560, 700], [884, 1584]]) line([[a, 300], [b, 300]], CYAN, 1.2, { op: 0.55, glow: 2 }); word(792, 330, '130', { c: PALE, to: 'center' }); }
    ring(792, vy, 1.6, GOLD, 1.8, { fill: 1 }); for (const s of [-1, 1]) line([[792 + s * 5, vy - 4.5], [792 + s * 8.5, vy], [792 + s * 5, vy + 4.5]], GOLD, 1.3);
    const was = S.keep; S.keep = 'all'; const all = rows(); S.keep = was; const inHand = S.out.go.v > 0.4 && S.hand === 'go' ? rows()[S.sel]?.n : null;
    for (const r of all) { const chosen = S.picked === r.n, free = 1 - 0.92 * inDisplay(r.at || [0, 0]), sky = r.kind === 'moon' || r.kind === 'planet', here = S.scene === 'space' ? sky : S.scene === 'flight' ? !sky : false;
      if (r.at && (here || chosen || inHand === r.n)) alpha(chosen || inHand === r.n ? 1 : free, () => { const [x, y] = r.at, fresh = chosen ? soft((S.now - S.since) / 0.35) : 1; mark(x, y, r.kind, chosen ? GOLD : CYAN, 0.95); if (chosen) brackets(x, y, mix(34, 14, fresh), GOLD); if (chosen || inHand === r.n || ['River', 'Ridge', 'Moon I'].includes(r.n)) word(x + 20, y - 3, r.n, { c: chosen ? GOLD : WHITE, size: chosen ? 13 : 12 }); if (chosen) { const w = word(x + 20, y + 13, r.t, { c: WHITE }); word(x + 28 + w, y + 13, r.d, { size: 11, c: PALE }); } });
      if (r.dock && (r.kind === 'gate' || chosen)) { const [x, y] = r.dock, c = GOLD, low = y > 600; arrow(r.dock, c); if (low) { const w = word(1150, 663, r.n, { c }); word(1150 + w + 7, 663, chosen && r.t ? `${r.t} · ${r.d}` : r.d, { size: 11, c: PALE }); } else { word(x + 18, y + 2, r.n, { c }); word(x + 18, y + 17, chosen && r.t ? `${r.t} · ${r.d}` : r.d, { size: 11, c: PALE }); } } }
  };

  // ---------- H held: the ring. Pushed towards one, it comes out at once; let go, it stays; back to the middle, it goes again ----------
  const ICONS = {
    go: (x, y, c, k) => { brackets(x, y, 12 * k, c, 1.8); shape([[x, y - 4.5 * k], [x + 4.5 * k, y], [x, y + 4.5 * k], [x - 4.5 * k, y]], c); },
    // (Its own outline, from its side.)
    ship: (x, y, c, k) => { const p = (z, h) => [x + z * 3.5 * k, y - (h - 1.3) * 3.5 * k]; line([p(-4.14, 2.75), p(0.95, 2.75), p(4.55, 0), p(-2.6, 0), p(-4.14, 2.75)], c, 1.8); line([p(0.2, 2.75), p(2.6, 0.75), p(3.5, 0.75)], c, 1.2, { op: 0.8 }); line([p(-2.8, 1.1), p(0.4, 1.1)], c, 1.8); },
    under: (x, y, c, k) => { const p = (a, b) => [x + a * k, y + b * k]; line([p(-15, 5), p(-8, 0), p(-3, 3), p(4, -8), p(9, -1), p(15, 2)], c, 1.8); line([p(-15, 11), p(15, 11)], c, 1.3, { op: 0.7 }); },
  };
  const NAMES = { go: 'Where to go', ship: 'The jumper', under: 'What is under it' }, WAYS = { go: [-1, 0], ship: [1, 0], under: [0, 1] }, RING = [792, 392], RING_R = 62;
  const ringOut = () => {
    const r = S.ring, v = soft(r.v), [x, y] = RING, R = mix(42, RING_R, v), wrong = alerts(); if (r.v <= 0.01) return;
    alpha(v, () => {
      for (const k of DISPLAYS) { const [a, b] = WAYS[k], on = r.way === k, mid = Math.atan2(b, a), [px, py] = [x + a * (R + 36), y + b * (R + 32)], c = wrong[k] ? DANGER : on ? WHITE : r.was?.[k] ? GOLD : CYAN;
        ring(x, y, R, on ? WHITE : BLUE, on ? 3 : 1.7, { from: mid - 0.62, to: mid + 0.62, op: on ? 1 : 0.8, glow: on ? 10 : 4 }); if (on) shape([[x + a * (R - 7) - b * 5, y + b * (R - 7) - a * 5], [x + a * (R - 1), y + b * (R - 1)], [x + a * (R - 7) + b * 5, y + b * (R - 7) + a * 5]], WHITE); ICONS[k](px, py, c, on ? 1.18 : 1); if (on) k === 'under' ? word(px, py + 34, NAMES[k], { size: 13, to: 'center' }) : word(px + a * 28, py + 4.5, NAMES[k], { size: 13, to: a < 0 ? 'right' : 'left' }); }
      const l = Math.hypot(...r.at) || 1, m = Math.min(l, 44), q = [x + r.at[0] / l * m, y + r.at[1] / l * m]; if (m > 6) line([[x, y], q], GOLD, 1.2, { op: 0.5 }); ring(...q, 3.4, GOLD, 0, { fill: 1, glow: 9 });
    });
  };
  // What is wrong, at the place of the display that tells of it.
  const warnPane = () => { const wrong = alerts(); for (const [k, x, y] of [['ship', 1310, 636], ['under', 792, 640]]) if (wrong[k]) { const w = 34 + wide(wrong[k], 13); pane([[x - 18, y - 13], [x + w, y - 13], [x + w, y + 11], [x - 18, y + 11]], 1.5 * (1 - S.out[k].v), 9); } };
  const warn = () => { const wrong = alerts(), beat = 0.55 + 0.45 * Math.sin(S.now * 6); for (const [k, x, y] of [['ship', 1310, 636], ['under', 792, 640]]) if (wrong[k] && S.out[k].v < 0.6) alpha(1 - S.out[k].v / 0.6, () => { lit(k, 0.55, DANGER); alpha(beat, () => ICONS[k](x, y, DANGER, 0.95)); word(k === 'ship' ? x + 28 : x + 26, y + 5, wrong[k], { size: 13, c: DANGER }); }); };

  // ---------- The game's hints, bottom right ----------
  const hintsNow = () => {
    if (S.ring.to) return [['Push', '↔ ↓', 'Look at one'], ['Let go of', 'H', S.ring.way ? (S.ring.was[S.ring.way] ? 'Put it away' : 'Keep it out') : 'Leave it so']];
    const l = [], wrong = DISPLAYS.find((k) => alerts()[k] && !isOut(k)), r = rows()[S.sel];
    if (isOut(S.hand)) { if (S.hand === 'go') l.push(['Press', '↑ ↓', 'Another place'], ['Press', '← →', 'Which places'], ['Press', 'Enter', S.picked && S.picked === r?.n ? 'No more going there' : 'Go there']); if (S.hand === 'ship') l.push(['Press', '↑ ↓', 'Another part'], ['Press', 'Enter', { power: 'Power', lights: 'Lights', ramp: S.ship.ramp ? 'Shut the ramp' : 'Open the ramp' }[SHIP[S.shipSel][0]]]); if (S.hand === 'under') { l.push(['Press', '↑ ↓', 'Nearer, farther']); if (S.scene !== 'space') l.push(['Press', 'Enter', 'Mark this place']); } }
    if (wrong) l.push(['Press', 'H', NAMES[wrong]]); else if (DISPLAYS.some(isOut)) l.push(['Press', 'H', 'Put away']); else l.push(['Press', 'H', S.back.length > 1 ? 'The last ones back' : NAMES[S.back[0]]], ['Hold', 'H', 'The displays']); return l;
  };
  const hints = () => { const l = g.createLinearGradient(1290, 0, 1420, 0), base = { flight: '#0a0c12', hover: '#1a1a1a', space: '#07080b' }[S.scene]; l.addColorStop(0, rgba(base, 0)); l.addColorStop(1, base); g.save(); g.globalAlpha = 0.88; g.fillStyle = l; g.fillRect(1290, 742, 294, 119); g.restore();
    const list = hintsNow(); list.forEach(([verb, key, what], i) => { const y = H - 18 - (list.length - 1 - i) * 26, put = (s, x, c, w = 500, size = 14) => { g.font = font(size, w); g.textAlign = 'right'; g.fillStyle = c; g.fillText(s, x, y); return g.measureText(s).width; }; g.save(); g.shadowColor = '#000'; g.shadowBlur = 4 * SCALE; const a = put(what, W - 22, '#eef6fb'); g.font = font(12.5); const kw = Math.max(19, g.measureText(key).width + 12), kx = W - 30 - a - kw; g.shadowBlur = 0; g.fillStyle = '#7fe9ff'; g.fillRect(kx, y - 15, kw, 19); g.fillStyle = '#02131c'; g.textAlign = 'center'; g.fillText(key, kx + kw / 2, y - 1); g.shadowBlur = 4 * SCALE; put(verb, kx - 7, '#8fb9cc'); g.restore(); }); };

  // ---------- One frame, and the clock ----------
  const draw = () => {
    g.setTransform(SCALE, 0, 0, SCALE, 0, 0); A = 1; SOLIDS.sized(clamp(SCALE * 1.25, 1.25, 2.5)); background(); g.save(); glass(); g.clip();
    panes = []; pane([[576, 658], [728, 658], [728, 676], [576, 676]], 1, 6); pane([[824, 658], [1100, 658], [1100, 676], [824, 676]], 1, 6); goPane(); shipPane(); underPane(); warnPane(); if (S.ring.v > 0.01) pane([[690, 330], [894, 330], [894, 510], [690, 510]], 0.9 * S.ring.v, 40); laidUnder();
    alpha(1 - 0.45 * soft(S.ring.v), () => { world(); railKept(); }); for (const k of DISPLAYS) if (S.out[k].v < 0.999 || S.out[k].to) lit(k, S.out[k].v); under(); going(); shipOut(); warn(); ringOut(); g.restore(); hints();
  };
  // Each display's one value, from 0 to 1, goes to where it is asked from where it is, 0.2 s all the way.
  const step = (dt) => {
    S.now += dt; const go = (o, s) => { o.v += clamp(o.to - o.v, -dt / s, dt / s); }, ease = (was, to, s) => (Math.abs(to - was) < 1e-3 ? to : was + (to - was) * (1 - Math.exp(-dt / s)));
    for (const k of DISPLAYS) go(S.out[k], 0.2); go(S.ring, 0.1); S.lit = ease(S.lit, S.sel, 0.045); S.topAt = ease(S.topAt, S.top, 0.06); S.shipLit = ease(S.shipLit, S.shipSel, 0.045); S.zoomAt = ease(S.zoomAt, S.zoom[S.scene], 0.12); S.ring.at = S.ring.at.map((v, i) => ease(v, S.ring.push[i], 0.03));
    for (const [k, s] of [['power', 0.15], ['lights', 0.06], ['ramp', 0.7]]) S.parts[k] = ease(S.parts[k], S.ship[k], s); S.parts.pods = ease(S.parts.pods, S.scene === 'hover' ? 0 : 1, 0.55); if (S.shut && S.now > S.shut) { S.shut = 0; call('go', false); }
  };
  const go = (scene) => { S.scene = scene; S.zoomAt = S.zoom[scene] = near(); S.picked = null; if (scene === 'hover') S.sel = S.lit = S.top = S.topAt = 0; };
  window.DISPLAYS_ = { S, W, H, canvas, loaded, rows, goPlace, goSpine, goFar, shipSpine, shipRow, iconsAt, filters, SHIP, SHIP_WIDE, SHOWN, TOP, PITCH, DISPLAYS, WAYS, isOut, call, tapped, inSight, keepOnly, pick, flip, keepPlace, go, draw, step, putAway, near, clamp, scaled: (s) => { SCALE = s; } };
})();
