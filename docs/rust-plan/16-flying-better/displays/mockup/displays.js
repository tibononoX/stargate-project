// The jumper's three displays, third round (docs/rust-plan/16-flying-better/06-the-displays.md): over the land and the world the page flies (flown.js, land.js) or, hovering, a
// picture of the game's forest. Drawn by glass.js, their solids by solids.js; hovering's ground and the sky's bodies are samples.js's. For the owner to try: nothing of it is in the game.
(() => {
  'use strict';
  const { V, M } = SOLIDS, { mix, clamp } = LAND, { F, R } = FLOWN;
  const { W, H, GOLD, PALE, CYAN, BLUE, LIGHT, DANGER, GREEN, WHITE, INK, rgba, light, soft, PILLAR_LINE, SILL, pillarX, goSpine, shipSpine, onGlass, atEdge, alpha, path, line, fading, shape, ring, wide, word, mark, brackets, arrow, lit, title, ICONS } = GLASS;
  const num = (v, n = 0) => v.toLocaleString('en', { minimumFractionDigits: n, maximumFractionDigits: n });
  const far = (km) => (km < 0.995 ? `${Math.round(km * 1000)} m` : km < 9.95 ? `${num(km, 1)} km` : `${num(km)} km`), high = (km) => `${num(km * 1000)} m`;
  const time = (s) => { const t = Math.max(0, Math.round(s)); return t < 60 ? `${t} s` : t < 3600 ? `${Math.floor(t / 60)} min${t % 60 && t < 1200 ? ` ${t % 60} s` : ''}` : `${Math.floor(t / 3600)} h ${Math.round(t % 3600 / 60)} min`; };

  // ---------- What is so ----------
  const canvas = document.getElementById('view');
  let g = canvas.getContext('2d'), SCALE = 1; const main = g, layer = document.createElement('canvas'), small = document.createElement('canvas'), dark = document.createElement('canvas');
  const zero = () => ({ v: 0, to: 0, form: 0 });
  const S = {
    scene: 'flight', trouble: 0, now: 0, out: { go: zero(), ship: zero(), under: zero() }, order: ['go'], hand: 'go', back: ['go'], sel: 0, lit: 0, top: 0, topAt: 0, keep: 'all', picked: null, marks: [], tip: null, sorted: [],
    ship: { power: 1, lights: 0, ramp: 0 }, parts: { power: 1, lights: 0, ramp: 0, pods: 1 }, shipSel: 0, shipLit: 0, turn: { v: 0, to: 0 }, head: [0, 0], headTo: [0, 0],
    zoom: { flight: 1, hover: 1, space: 1 }, zoomAt: 1, look: { v: 0, to: 0 }, marked: -9, ring: { v: 0, to: 0, way: null, push: [0, 0], at: [0, 0], was: null },
    at: { x: 6, z: 1, h: 3.6, v: 0 }, spot: 0, guide: null, dial: null, cursor: null,
  };
  const DISPLAYS = ['go', 'ship', 'under'], isOut = (k) => S.out[k].to > 0;
  // (Kept for one frame: what several places of it ask.)
  let kept = {}; const once = (k, f) => (k in kept ? kept[k] : (kept[k] = f()));

  // ---------- Where to go: the gate, one's marks, the places, the sky's ----------
  const OVERHEAD = { 'Moon I': [0.62, 0.42], 'Moon II': [-2.2, 0.5], 'Moon III': [2.4, 0.3], 'Planet 3': [-0.12, 0.40], 'Planet 1': [1.4, 0.6], 'Planet 4': [-1.3, 0.7], 'Planet 5': [2.9, 0.2] }; // how far round and up, over the land
  const takes = (d) => { const v = Math.max(F.speed, 0.03); return S.scene === 'space' ? 150 + d / 11 : d < 20 ? d / v : Math.min(d / v, 125 + d / 11); };
  const landRow = (r) => once(`row ${r.n}`, () => {
    if (S.scene === 'hover') { const [dx, dz] = r.here ? [r.here[0] - S.at.x, r.here[1] - S.at.z] : r.kind === 'gate' ? [SAMPLES.GATE[0] - S.at.x, SAMPLES.GATE[1] - S.at.z] : [r.p[0] * 1000, r.p[1] * 1000], d = Math.hypot(dx, dz) / 1000; return { ...r, km: d, d: far(d), t: d < 0.3 ? '' : time(150 + d / 11), way: [dx, 0, dz] }; }
    const h = r.h ?? LAND.at(...r.p)[0]; let w;
    if (S.scene === 'space') { const e = V.unit(V.cross([0, 1, 0], F.gate)), n = V.cross(e, F.gate), p = V.mul(V.unit(V.add(F.gate, V.add(V.mul(e, r.p[0] / R), V.mul(n, r.p[1] / R)))), R); w = V.sub(p, F.r); const l = Math.hypot(...w), hid = V.dot(F.r, V.mul(w, -1 / l)) < Math.sqrt(Math.max(0, V.dot(F.r, F.r) - R * R)); return { ...r, km: l, d: far(l), t: time(takes(l)), way: w, hid }; }
    w = FLOWN.from(...r.p, h + (r.kind === 'gate' ? 0.004 : 0.02)); const l = Math.hypot(...w); return { ...r, h, km: l, d: far(l), t: time(takes(l)), way: w, hid: l < 90 && FLOWN.hidden(w) };
  });
  const skyRow = (r) => once(`row ${r.n}`, () => { if (S.scene === 'space') return { ...r, way: F.sky[r.n] || F.sky['Planet 3'] }; const [a, u] = OVERHEAD[r.n] || OVERHEAD['Planet 3']; return { ...r, way: [Math.sin(a) * Math.cos(u), Math.sin(u), -Math.cos(a) * Math.cos(u)] }; });
  // Where each is on the glass: `at` where it is seen, or `dock`, its arrow at the edge.
  const seen = (r) => once(`seen ${r.n}`, () => { if (!r.way) return r; if (S.scene === 'hover' && r.kind !== 'moon' && r.kind !== 'planet') { const a = Math.atan2(r.way[0], -r.way[2]), dock = r.km < 0.004 ? null : Math.abs(a) < 0.5 ? null : atEdge(Math.sin(a), Math.abs(a) > 1.9 ? 0.9 : 0.16); return Math.abs(a) < 0.5 ? { ...r, at: [792 + 771 * Math.tan(a), 400 + 90 / (1 + r.km * 100)] } : { ...r, dock }; }
    const q = FLOWN.project(r.way); if (q.ahead && onGlass(q.x, q.y)) return { ...r, at: [q.x, q.y] }; const [x, y] = q.ahead ? [q.x - 792, q.y - 380] : q.side, l = Math.hypot(x, y) || 1; return { ...r, dock: atEdge(x / l, y / l) }; });
  const gateRow = () => landRow(LAND.GATE), places = () => { const l = LAND.PLACES.map(landRow), k = (r) => { const i = S.sorted.indexOf(r.n); return i < 0 ? 99 : i; }; return l.sort((a, b) => k(a) - k(b)); }, sky = () => SAMPLES.SKY.map(skyRow), marks = () => S.marks.map(landRow);
  const sortNow = () => { S.sorted = LAND.PLACES.map(landRow).sort((a, b) => a.km - b.km).map((r) => r.n); };
  const rows = () => once(`rows ${S.keep}`, () => ({ all: () => [gateRow(), ...marks(), ...places(), ...sky()], land: () => [gateRow(), ...places()], sky, mark: marks }[S.keep]()));
  const FILTERS = [['all', 'all', 'All'], ['land', 'place', 'This world'], ['sky', 'planet', 'The sky'], ['mark', 'mark', 'Your marks']];
  const filters = () => FILTERS.filter(([k]) => k !== 'mark' || S.marks.length);
  // The gate as the jumper's own DHD, or anyone's, has it dialled: so many chevrons locked, then open for as long as it holds. No display dials (the owner, 2026-12-23).
  const EACH = 0.62, dialled = () => { if (!S.dial) return null; const t = S.now - S.dial.since, n = Math.min(7, Math.floor(t / EACH)); return { to: S.dial.to, n, open: t > EACH * 8, part: t / EACH - n, left: 2280 - Math.max(0, t - EACH * 8), t }; };

  // ---------- The jumper ----------
  const outside = () => (S.scene === 'space' ? 0 : 1013 * Math.exp(-(S.scene === 'hover' ? 0.576 : F.alt) / 8.4));
  const SHIP = [['power', 'Power', 'U', ['off', 'on'], () => (!S.ship.power ? 'pods folded' : S.scene === 'hover' ? 'pods folded · hovering' : `pods out · ${Math.round(F.thr * 100)} %`)], ['lights', 'Lights', 'T', ['off', 'on'], () => (S.scene === 'space' ? 'nothing near to light' : 'day outside')], ['ramp', 'Ramp', 'K', ['shut', 'open'], () => (S.scene === 'space' ? 'no air outside' : `air outside · ${num(outside())} hPa`)]];

  // ---------- What is under it, and ahead ----------
  const REACH = { flight: [5, 20, 60], hover: [14, 25, 60], space: [62, 150, 560] };
  const reach = () => { const r = REACH[S.scene], k = clamp(S.zoomAt, 0, 2), i = Math.min(1, Math.floor(k)); return r[i] * (r[i + 1] / r[i]) ** (k - i); };
  // The ground on the way ahead: where the way meets it, the highest it passes, by how much it clears it all.
  const strip = () => once('strip', () => { const long = reach(), v = Math.max(F.speed, 0.02), end = Math.max(long, v * 60), n = 170; let [hits, top, clear, need] = [null, [0, 0], 1e9, 0]; for (let i = 1; i <= n; i++) { const d = end * i / n, h = FLOWN.under(d), w = FLOWN.ahead(d); if (d <= long) { if (h > top[1]) top = [d, h]; clear = Math.min(clear, w - h); } if (d < 30) need = Math.max(need, h + 0.1 - w); if (!hits && h > w - 0.01) hits = { d, t: d / v }; } return { long, v, hits, top, clear, need }; });
  const round = () => once('round', () => FLOWN.path());
  const cover = (x, z) => { const [h, wet] = LAND.at(x, z); return wet ? (h > 0.2 ? 'Lake' : h > 0.01 ? 'River' : 'Sea') : h > 1.75 ? 'Snow' : h > 1.25 ? 'Bare rock' : h > 0.8 ? 'Mountain woods' : 'Temperate forest'; };
  // Hovering: the clear places near, the nearest first, each at least a jumper's length from the last.
  const spots = () => once('spots', () => { const l = [], c = 2.2; for (let i = -9; i <= 9; i++) for (let j = -9; j <= 9; j++) { const [x, z] = [(Math.floor(S.at.x / c) + i + 0.5) * c, (Math.floor(S.at.z / c) + j + 0.5) * c], d = Math.hypot(x - S.at.x, z - S.at.z); if (d < 20 && SAMPLES.fits(x, z)) l.push({ x, z, d }); } l.sort((a, b) => a.d - b.d); const few = []; for (const s of l) if (few.every((f) => Math.hypot(f.x - s.x, f.z - s.z) > 7.5)) { few.push(s); if (few.length > 4) break; } return few; });
  const here = () => once('here', () => SAMPLES.fits(S.at.x, S.at.z));

  // What is wrong, and which display tells of it: its icon at the display's place, and H brings it first.
  const alerts = () => once('alerts', () => { const h = S.scene === 'flight' && strip().hits, p = S.scene === 'space' && round(); return { ship: S.ship.ramp && S.scene !== 'hover' ? 'Ramp open' : null, under: h && h.t < 60 ? `The ground in ${time(h.t)}` : p && p.down ? `Comes down in ${time(p.down.t)}` : null }; });

  // ---------- Called, put away ----------
  const near = () => (S.scene === 'space' && round().down && round().down.a < 0.7 ? 2 : 1);
  // Two out at most: a third puts the oldest away.
  const call = (k, show = true) => {
    S.out[k].to = show ? 1 : 0;
    if (show) { if (S.out[k].v === 0) { S.out[k].form = 0; if (k === 'go') sortNow(); if (k === 'under') { S.zoom[S.scene] = near(); S.look.v = S.look.to = 0; } } S.order = [k, ...S.order.filter((o) => o !== k)]; S.hand = k; const out = S.order.filter(isOut); if (out[2]) S.out[out[2]].to = 0; }
    else if (S.hand === k) S.hand = S.order.find(isOut) || k; kept = {};
  };
  const putAway = () => { S.back = S.order.filter(isOut); for (const k of DISPLAYS) S.out[k].to = 0; };
  const tapped = () => { const wrong = DISPLAYS.find((k) => alerts()[k] && !isOut(k)); if (wrong) return call(wrong); if (DISPLAYS.some(isOut)) return putAway(); for (const k of [...S.back].reverse()) call(k); };

  const TOP = 216, PITCH = 32, SHOWN = 8, GO_WIDE = 238;
  const inSight = () => { const n = rows().length, last = Math.max(0, n - SHOWN); if (S.sel < S.top + 1) S.top = S.sel - 1; if (S.sel > S.top + SHOWN - 2) S.top = S.sel - SHOWN + 2; S.top = clamp(S.top, 0, last); };
  const goPlace = (i) => TOP + (i - S.topAt) * PITCH, goFar = (y) => goSpine(y) + GO_WIDE;
  const keepOnly = (k) => { const name = rows()[S.sel]?.n; S.keep = k; S.sel = Math.max(0, rows().findIndex((r) => r.n === name)); S.top = 0; inSight(); S.lit = S.sel; S.topAt = S.top; };
  const pick = () => { const r = rows()[S.sel]; if (!r) return; if (S.picked === r.n) { S.picked = null; return; } S.picked = r.n; S.since = S.now; S.shut = S.now + 0.45; };
  const flip = (i = S.shipSel) => { const k = SHIP[i][0]; S.ship[k] = 1 - S.ship[k]; };
  const markAt = (p, h, f) => { S.marks.push({ n: `Mark ${S.marks.length + 1}`, kind: 'mark', f, p, h }); S.marked = S.now; };
  // Enter in what is under it: hovering, set down at the place in hand; flying, this place kept.
  const downThere = () => { const s = spots()[S.spot]; if (S.guide) S.guide = null; else if (s) S.guide = { x: s.x, z: s.z }; };
  const keepPlace = () => { if (S.scene === 'hover') return downThere(); if (S.scene === 'flight') markAt([...F.p], LAND.at(...F.p)[0], cover(...F.p).toLowerCase()); };
  const lookOn = (by) => { if (S.scene === 'hover') { const n = spots().length; if (n && !S.guide) S.spot = clamp(S.spot + by, 0, n - 1); } else S.look.to = clamp(S.look.to + by * 0.08); };

  // ---------- The rail's figures ----------
  const railOf = { of: '', on: document.createElement('canvas') };
  const rail = () => {
    const of = `${SCALE} ${canvas.width}`; if (railOf.of !== of) { railOf.on.width = canvas.width; railOf.on.height = canvas.height; const c = railOf.on.getContext('2d'), was = GLASS.on(c, SCALE); c.setTransform(SCALE, 0, 0, SCALE, 0, 0); GLASS.railFrame(); GLASS.on(was, SCALE); railOf.of = of; }
    g.save(); g.globalAlpha = GLASS.strength(); g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(railOf.on, 0, 0); g.restore();
    const p = S.scene === 'space' && round(), f = { flight: () => ['FLIGHT', F.thr * 100, num(F.speed * 1000, 1), 'm/s', '', num(F.alt * 1000), 'm', `R ${high(F.alt - LAND.at(...F.p)[0])}`], hover: () => ['HOVER', 0, num(S.at.v, 1), 'm/s', 'R', num(S.at.h, 1), 'm', `alt ${num(572.4 + S.at.h)} m`], space: () => ['SPACE', F.thr * 100, num(Math.hypot(...F.v), 2), 'km/s', '', num(Math.hypot(...F.r) - R, 1), 'km', p.far > 0 ? `AP ${num(p.far, 1)} km` : 'leaving'] }[S.scene]();
    word(586, 671, f[0], { size: 11.5, c: LIGHT, ls: 2.6 }); let x = 718; x -= word(x, 671, '%', { size: 11, c: PALE, to: 'right' }) + 4; x -= word(x, 671, num(f[1]), { c: GOLD, to: 'right' }) + 5; word(x, 671, 'THR', { size: 11, c: PALE, to: 'right' });
    x = 832; x += word(x, 671, f[2], { size: 17, c: GOLD }) + 4; word(x, 671, f[3], { c: PALE }); x = 926; if (f[4]) x += word(x, 671, f[4], { c: CYAN }) + 4; x += word(x, 671, f[5], { size: 17, c: GOLD }) + 4; x += word(x, 671, f[6], { c: PALE }) + 12; word(x, 671, f[7], { size: 11, c: CYAN, op: 0.85 });
  };

  // ---------- Behind the words, darkened: soft, faint ----------
  const OVER = { flight: 0.36, hover: 0.5, space: 0.36 }; let panes = [];
  const pane = (pts, strong = 1, blur = 15) => { if (strong > 0.01) panes.push([pts, strong * OVER[S.scene], blur]); };
  const box = (x0, y0, x1, y1, ...o) => pane([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], ...o);
  const laidUnder = () => { const q = dark.getContext('2d'); dark.width = W / 4; dark.height = Math.ceil(H / 4); for (const [pts, a, blur] of panes) { q.save(); q.scale(0.25, 0.25); q.filter = `blur(${blur / 4}px)`; q.globalAlpha = a; q.fillStyle = INK; q.beginPath(); pts.forEach((p, i) => (i ? q.lineTo(p[0], p[1]) : q.moveTo(p[0], p[1]))); q.closePath(); q.fill(); q.restore(); } g.save(); g.imageSmoothingQuality = 'high'; g.drawImage(dark, 0, 0, W, dark.height * 4); g.restore(); };
  // Rows come one just after another, all of them within the display's 0.2 s.
  const come = (k, i, n) => soft(clamp(S.out[k].v * 2.6 - 1.2 * i / Math.max(1, n))), said = (k) => soft(S.out[k].v * 1.7), formed = (k, late = 0) => clamp(S.out[k].form * (1 + late) - late);
  const copied = (x, y, a = 1) => { g.save(); g.globalAlpha = GLASS.strength() * a; SOLIDS.copy(g, x, y); g.restore(); };

  // ---------- Left: where to go ----------
  const goPane = () => { const v = said('go'), foot = Math.min(TOP + SHOWN * PITCH - 12, goPlace(rows().length) - 12), [a, b] = [[], []]; for (let y = 200; y <= foot; y += 12) { a.push([goSpine(y) + 14, y]); b.unshift([goFar(y) + 10, y]); } pane([...a, ...b], v, 17); const y = goPlace(S.lit); if (S.hand === 'go') box(goFar(y) + 48, y - 52, goFar(y) + 150, y + 70, v * 1.1, 24); };
  const bounds = (r) => { if (bounds[r.n]) return bounds[r.n]; let [low, top] = [9, 0]; for (let i = -8; i <= 8; i++) for (let j = -8; j <= 8; j++) if (Math.hypot(i, j) <= 8) { const h = LAND.at(r.p[0] + i / 8 * r.wide, r.p[1] + j / 8 * r.wide)[0]; low = Math.min(low, h); top = Math.max(top, h); } return (bounds[r.n] = [low, top]); };
  SOLIDS.layLive('place', { nx: 110, nz: 42, box: [-1, 1, -1, 1], round: true }); SOLIDS.layLive('ahead', { nx: 44, nz: 170, box: [-0.62, 0.62, 0, -3.3] });
  const gateDrawn = (view, form, v, turn) => {
    const q = dialled(), pale = V.mul(light(CYAN), 0.55), k = [0.30, 0.62, 0.74]; if (q?.open) { const f = soft((q.t - EACH * 8) / 0.35); SOLIDS.blend(true); SOLIDS.drawStood(view, 'horizon', [[0, 0, 0, 1, 0.55 + 0.08 * Math.sin(S.now * 2.3), 1.05, 1.5, 0.92 * f]], { turn, body: 0.9, strong: v }); SOLIDS.blend(false); }
    SOLIDS.drawStood(view, 'ring', [[0, 0, 0, 1, ...pale, 1]], { turn, strong: v, formed: form }); SOLIDS.drawStood(view, 'rim', [[0, 0, 0, 1, ...light(CYAN), 1]], { turn, strong: v, formed: form, body: 1.2 });
    // (The seventh is the one at the top, as its machine has it: 1 2 3 on the right going down, 4 5 6 on the left going up.)
    [0, 1, 2, 3, 4, 5, 6, 7, 8].forEach((i) => { const nth = { 1: 1, 2: 2, 3: 3, 6: 4, 7: 5, 8: 6, 0: 7 }[i], on = q && nth && q.n >= nth, fresh = on ? Math.exp(-(q.t / EACH - nth) * 3) : 0; SOLIDS.drawStood(view, `chevron${i}`, [[0, 0, 0, 1, ...(on ? [1.25 + fresh, 0.42 + 0.7 * fresh, 0.08 + 0.6 * fresh] : k), 1]], { turn, strong: v, formed: form, body: on ? 1.5 : 1 }); });
  };
  // What the row in hand is, seen in small: a world as it is, the land itself there, the gate.
  const sight = (r, x, y) => {
    const form = formed('go', 0.3), t = S.now, [hx, hy] = S.head, q = dialled();
    if (r.kind === 'gate') { gateDrawn(SOLIDS.begin('sight', { eye: [hx * 1.6, 1.2 - hy, 15.5], at: [0, -0.35, 0], up: 0.68 }), form, 1, q ? 0.32 + 0.06 * Math.sin(t * 0.6) : 0.5 * Math.sin(t * 0.5)); copied(x - 90, y - 90); if (q) word(x, y + 80, q.open ? `open · ${Math.floor(q.left / 60)}:${String(Math.floor(q.left % 60)).padStart(2, '0')}` : `${q.n} of 7`, { size: 12.5, c: q.open ? WHITE : GOLD, to: 'center' }); return; }
    if (r.look) { SOLIDS.begin('sight'); SOLIDS.drawWorld(r.look, { at: [90, 90], r: r.kind === 'moon' ? 36 : 45, spin: t * 0.16, seed: r.n.length * 3.7 + r.n.charCodeAt(r.n.length - 1), lines: 0.5, sun: r.d === 'night' ? [0.7, 0.1, -0.7] : r.d === 'dusk' ? [-0.95, 0.2, 0.05] : [-0.55, 0.45, 0.7], formed: form }); }
    else if (r.p) { const wide_ = r.wide || 1.4, [low, top] = bounds({ ...r, wide: wide_ }), a = t * 0.13 + hx * 0.4, tall = Math.max(0.1, top - low), view = SOLIDS.begin('sight', { eye: [3.5 * Math.sin(a), 2.5 - hy * 0.6, 3.5 * Math.cos(a)], at: [0, 0.16, 0], up: 0.60 }); SOLIDS.drawLive(view, 'place', { from: r.p, spread: [wide_, wide_], up: Math.min(2.4 / wide_, 0.72 / tall), base: low - tall * 0.02, tall: tall * 1.05, foot: 0.1, lift: soft(form * 1.2), formed: form, fine: 8, thick: 0.94, low: [0.012, 0.13, 0.21], top: [0.95, 1.25, 1.3] }); }
    else return mark(x, y, r.kind, WHITE, 2.4);
    copied(x - 90, y - 90);
  };
  const iconsAt = () => { const x = pillarX(176) + 8 + wide('WHERE TO GO', 12, 2.2) + 40 + 26; return filters().map(([k, kind, name], i) => ({ k, kind, name, x: x + i * 30, y: 169 })); };
  const going = () => {
    const v = soft(S.out.go.v), all = said('go'), hand = S.hand === 'go', list = rows(), n = list.length; if (v <= 0.01) return;
    g.save(); g.translate((1 - v) * -18, 0);
    alpha(v, () => {
      title(pillarX(176) + 8, 176, 'WHERE TO GO');
      for (const { k, kind, name, x, y } of iconsAt()) { const on = S.keep === k; mark(x, y, kind, on ? WHITE : LIGHT, 1.3, { op: on ? 1 : 0.6 }); if (on) line([[x - 8, 181], [x + 8, 181]], GOLD, 1.4, { glow: 3 }); if (S.tip === k) word(x, 151, name, { size: 11, c: PALE, to: 'center' }); }
      const end = Math.min(TOP + SHOWN * PITCH - 8, goPlace(n - 1) + 14), p = []; for (let y = 182; y <= mix(190, end, v); y += 6) p.push([goSpine(y), y]); line(p, fading(BLUE, [0, 182], [0, end + 4], [[0, 1], [1 - 40 / Math.max(60, end - 182), 1], [1, 0]]), 1.8, { op: hand ? 1 : 0.6 });
    });
    alpha(all * (hand ? 1 : 0.72), () => {
      const y0 = goPlace(S.lit), s = [goSpine(y0 - 17), goSpine(y0 + 17)]; if (n) { shape([[s[0] + 2, y0 - 17], [s[0] + GO_WIDE + 12, y0 - 17], [s[1] + GO_WIDE + 12, y0 + 17], [s[1] + 2, y0 + 17]], fading(CYAN, [s[0], 0], [s[0] + GO_WIDE + 20, 0], [[0, 0.36], [0.55, 0.12], [1, 0]]), { glow: 0 }); for (const [x, y] of [[s[0], y0 - 17], [s[1], y0 + 17]]) line([[x + 2, y], [x + GO_WIDE, y]], fading(CYAN, [x, 0], [x + GO_WIDE, 0], [[0, 0.75], [1, 0]]), 1, { glow: 0 }); }
      list.forEach((r, i) => {
        const y = goPlace(i), more = clamp((TOP + (SHOWN - 0.45) * PITCH - y) / (S.topAt < n - SHOWN - 0.02 ? 44 : 6)), less = clamp((y - TOP + 14) / (S.topAt > 0.02 ? 40 : 6)), there = Math.min(more, less); if (there <= 0) return;
        const by = clamp(1 - Math.abs(i - S.lit)), x = goSpine(y), end = goFar(y), chosen = S.picked === r.n, t = r.t;
        const c = come('go', i - S.topAt, SHOWN); alpha(there * c, () => {
          g.save(); g.translate((1 - c) * -14, 0); mark(x, y, r.kind, chosen ? GOLD : by > 0.5 ? WHITE : CYAN, mix(0.95, 1.3, by));
          const up = r.f || t ? 5.5 * by : 0; word(x + 24, y + 4.5 - up, r.n, { size: mix(12.5, 16, by), c: chosen ? GOLD : WHITE });
          if (by < 1) alpha(1 - by, () => word(end, y + 4.5, r.d, { c: CYAN, to: 'right' }));
          if (by > 0) alpha(by, () => { if (r.f) word(x + 25, y + 13, r.f, { size: 11, c: PALE }); word(end, y - (t ? 1 : -4.5), t || r.d, { size: 14, c: chosen ? GOLD : WHITE, to: 'right' }); if (t) word(end, y + 13, r.d, { size: 11, c: CYAN, to: 'right' }); });
          g.restore();
        });
      });
    });
    g.restore();
    // Its picture beside it; from there on to its place on the glass, or its arrow at the glass's edge.
    const r0 = list[Math.round(S.lit)]; if (!r0 || !hand) return; const r = seen(r0);
    const y = goPlace(S.lit), x = goFar(y) + 92, c = S.picked === r.n ? GOLD : CYAN, k = all * clamp(1 - Math.abs(S.lit - Math.round(S.lit)) * 2.4), there = clamp((TOP + SHOWN * PITCH - y) / 30);
    alpha(k * there, () => sight(r0, x, y + 2));
    alpha(k * soft(S.out.go.v * 1.6 - 0.6), () => { if (!r.at) { if (r.dock) arrow(r.dock, r.kind === 'gate' ? GOLD : c, 11); return; } const [tx, ty] = r.at, a = [x + 58, y + 2], p = []; if (tx < a[0] + 20) { brackets(tx, ty, 13, c); return; } for (let i = 0; i <= 48; i++) { const t = i / 48; p.push([mix(a[0], tx, t), mix(a[1], ty, soft(t))]); }
      let run = []; const send = () => { line(run, c, 1.3, { op: 0.75, dash: [5, 6], glow: 2, off: -S.now * 14 }); run = []; }; for (const q of p) { if (Math.hypot(q[0] - tx, q[1] - ty) < 20) break; if (Math.hypot(q[0] - 792, q[1] - 300) < 40) send(); else run.push(q); } send(); brackets(tx, ty, 13, c); });
  };

  // ---------- Right: the jumper itself, turned as it is, its parts as they are; under it what can be turned on or off ----------
  const SHIP_WIDE = 196, shipRow = (i) => 510 + i * 34, SHIP_AT = [1150, 322];
  const shipPane = () => pane([[1210, 356], [shipSpine(356) - 14, 356], [shipSpine(470) - 12, 470], [shipSpine(590) - 12, 590], [shipSpine(590) - SHIP_WIDE + 2, 590], [shipSpine(480) - SHIP_WIDE, 480], [1180, 420]], said('ship'), 17);
  const shipOut = () => {
    const v = soft(S.out.ship.v), all = said('ship'), hand = S.hand === 'ship', P = S.parts, wrong = alerts().ship, form = formed('ship'); if (v <= 0.01) return;
    g.save(); g.translate(0, (1 - v) * 14);
    alpha(v, () => { title(shipSpine(336) + 8, 336, 'THE JUMPER', -1); const p = []; for (let y = 660; y >= mix(660, 342, v); y -= 6) p.push([shipSpine(y), y]); line(p, fading(BLUE, [0, 342], [0, 660], [[0, 1], [0.7, 1], [0.86, 0.45], [1, 0.45]]), 1.8, { op: hand ? 1 : 0.6 }); });
    // Its eye behind it and over it, turned about it by left and right; the jumper as it lies against the land.
    const a = 0.686 + S.turn.v + S.head[0] * 0.25, view = SOLIDS.begin('ship', { eye: [21.4 * Math.sin(a), 7.6 - S.head[1] * 2, -21.4 * Math.cos(a)], at: [0, 1.1, 0.1], up: 0.385 }), fly = S.scene !== 'hover', idle = fly ? 0.012 : 0.02, model = M.mul(M.turnZ(F.roll * (fly ? 1.15 : 0) + idle * Math.sin(S.now * 0.7)), M.turnX(-F.pitch * (fly ? 1.2 : 0) - idle * Math.sin(S.now * 0.53 + 1)));
    const on = mix(0.22, 1, P.power), hull = V.mul([0.07, 0.62, 0.82], on), handed = hand ? SHIP[S.shipSel][0] : null, more = 1 + 0.35 * Math.sin(S.now * 5), rampC = wrong ? V.mul(light(DANGER), 0.8 + 0.3 * more) : P.ramp > 0.04 ? light(GOLD) : V.mul(hull, handed === 'ramp' ? 1.7 : 1), push = fly ? 0.6 + 0.8 * F.thr : 0.5, podC = V.mul(V.add(V.mul(light(GOLD), P.pods * P.power * push), V.mul(hull, 1 - P.pods * P.power)), handed === 'power' ? 0.9 + 0.3 * more : 1);
    SOLIDS.drawShip(view, model, { ramp: P.ramp, pods: P.pods * P.power, colours: [hull, V.mul([0.35, 0.95, 1.1], mix(0.3, 1, P.power)), rampC, podC], formed: form });
    alpha(all, () => copied(...SHIP_AT));
    const at = (p) => { const q = view.point(M.put(model, p)); return [SHIP_AT[0] + q[0], SHIP_AT[1] + q[1]]; };
    const beam = (a, b, wide_, c, op) => { const [p, q, r] = [at(a), at([b[0] - wide_, b[1], b[2]]), at([b[0] + wide_, b[1], b[2]])]; shape([p, q, r], fading(c, p, [(q[0] + r[0]) / 2, (q[1] + r[1]) / 2], [[0, op], [1, 0]]), { glow: 0 }); };
    if (P.lights > 0.02 && form > 0.6) alpha(all * P.lights * P.power, () => { for (const x of [-1.05, 1.05]) { beam([x, 0.45, 4.2], [x, -0.1, 9.4], 1.1, GOLD, 0.75); ring(...at([x, 0.45, 4.2]), 1.6, WHITE, 0, { fill: 1, glow: 8 }); } });
    if (fly && P.pods * P.power > 0.5 && F.thr > 0.02 && form > 0.6) alpha(all, () => { for (const x of [-2.75, 2.75]) beam([x, 1.0, -2.7], [x, 1.0, -2.9 - 6.5 * F.thr * (1 + 0.05 * Math.sin(S.now * 31 + x))], 0.24, CYAN, 0.85); });
    alpha(all, () => {
      SHIP.forEach(([k, name, key, says, why], i) => {
        const y = shipRow(i), x = shipSpine(y), is = S.ship[k], by = hand ? clamp(1 - Math.abs(i - S.shipLit)) : 0, bad = k === 'ramp' && wrong, c = bad ? DANGER : is ? GOLD : LIGHT, w0 = come('ship', i, 3); if (w0 <= 0) return;
        alpha(w0, () => {
          if (by > 0.01) { shape([[x - SHIP_WIDE - 8, y - 17], [shipSpine(y - 17) - 2, y - 17], [shipSpine(y + 17) - 2, y + 17], [x - SHIP_WIDE - 8, y + 17]], fading(CYAN, [x, 0], [x - SHIP_WIDE - 8, 0], [[0, 0.36 * by], [0.55, 0.12 * by], [1, 0]]), { glow: 0 }); }
          ring(x, y, mix(4.6, 5.8, by), c, 1.6, { fill: is ? 1 : 0.12, glow: is ? 9 : 3 });
          word(x - SHIP_WIDE, y + 5 - 5.5 * by, name, { size: mix(12.5, 16, by), op: mix(0.88, 1, by) }); word(x - 20, y + 5, says[is], { size: mix(12, 14, by), c: bad ? DANGER : is ? GOLD : PALE, to: 'right' });
          if (by > 0.01) alpha(by, () => { word(x - SHIP_WIDE + wide(name, 16) + 12, y - 0.5, key, { size: 11, c: LIGHT }); word(x - SHIP_WIDE + 1, y + 13, why(), { size: 11, c: k === 'ramp' && S.scene === 'space' ? DANGER : PALE }); });
        });
      });
      // The part in hand, pointed at on the jumper.
      if (hand && form > 0.7) alpha(soft((form - 0.7) / 0.3), () => { const i = S.shipSel, k = SHIP[i][0], p = at(k === 'ramp' ? [0, mix(1.35, -0.15, P.ramp), mix(-3.35, -4.3, P.ramp)] : k === 'lights' ? [1.05, 0.45, 4.2] : [1.9, 1.3, -1.4]), y = shipRow(i), x = shipSpine(y) - SHIP_WIDE - 16, c = k === 'ramp' && wrong ? DANGER : WHITE; ring(...p, 4, c, 1.4); line([[p[0] - 4, p[1] + 1], [x, i ? Math.min(484, p[1] + 14) : Math.min(y - 20, p[1] + (x - p[0]) * -0.14)], [x, y], [x + 10, y]], c, 1, { op: 0.75, glow: 2 }); });
    });
    g.restore();
  };

  // ---------- Under the way ahead: what is under it, one piece of the world in every mode ----------
  const UNDER_AT = [552, 408], WORDS = 984, LONG = 3.3, TALL = 0.60;
  // The light it stands in: from the rail's own small tab up to its foot.
  const shaft = (y, half, v) => { const l = g.createLinearGradient(0, 668, 0, y); l.addColorStop(0, rgba(CYAN, 0.30 * v)); l.addColorStop(1, rgba(CYAN, 0)); g.save(); g.globalAlpha = GLASS.strength(); g.fillStyle = l; path([[782, 668], [802, 668], [792 + half, y], [792 - half, y]], true); g.fill(); g.restore(); };
  const crossed = (x, y, c) => { const beat = (S.now * 0.9) % 1; for (const k of [-1, 1]) line([[x - 6, y - 6 * k], [x + 6, y + 6 * k]], c, 2.4); ring(x, y, 8 + 14 * beat, c, 1.4, { op: 1 - beat }); };
  const flightLand = () => {
    const s = strip(), form = formed('under'), deep = Math.max(1.7, s.top[1] + 0.15, F.alt), up = TALL / deep, k = s.long / LONG, across = 4.2 * Math.sqrt(s.long / 20), climb = Math.tan(F.pitch), [hx, hy] = S.head;
    const view = SOLIDS.begin('under', { eye: [-0.62 + hx * 0.5, 1.04 - hy * 0.35, 2.35], at: [-0.03, 0.09, -0.95], up: 0.47, roll: F.roll * 0.5 }), lift = soft(form * 1.3);
    SOLIDS.drawLive(view, 'ahead', { from: F.p, on: [Math.sin(F.head), -Math.cos(F.head)], spread: [across, k], up, lift, tall: 2.0, foot: 0.05, line: [F.alt, climb, across * 0.22], cells: [2.42, 4 / LONG], ends: [-2.55, -LONG], formed: form, span: LONG });
    const put = (x, h, d) => [x / across, h * up * lift, -d / k], at = (x, h, d) => { const q = view.point(put(x, h, d)); return [UNDER_AT[0] + q[0], UNDER_AT[1] + q[1]]; }, ship = (d, c, big) => SOLIDS.drawShip(view, M.mul(M.move(...put(0, FLOWN.ahead(d), d + 0.05 * k)), M.mul(M.turnY(Math.PI), M.mul(M.turnZ(F.roll), M.mul(M.turnX(-F.pitch), M.scale(big))))), { pods: 1, colours: [c, light(WHITE), c, c], formed: form });
    ship(0, light(GOLD), 0.028); const met = s.hits && s.hits.d <= s.long, end = met ? s.hits.d : s.long, look = Math.min(S.look.v * s.long, end); if (look > 0.01 * s.long) ship(look, [0.8, 0.95, 1.05], 0.024); copied(...UNDER_AT); if (form < 0.55) return s;
    alpha(soft((form - 0.55) / 0.45), () => {
      const c = met ? DANGER : GOLD, way = [], foot = []; for (let i = 0; i <= 60; i++) { const d = mix(0.1 * k, end, i / 60); way.push(at(0, FLOWN.ahead(d), d)); foot.push(at(0, FLOWN.under(d) + 0.02, d)); }
      line(foot, fading(GOLD, foot[0], foot[60], [[0, 0.75], [1, 0.25]]), 1.2, { glow: 1 }); for (let i = 0; i <= 60; i += 10) line([way[i], foot[i]], GOLD, 0.8, { op: 0.3 * (1 - i / 80), glow: 0 });
      line(way, fading(GOLD, way[0], way[60], [[0, 1], [0.6, 0.9], [1, met ? 1 : 0.15]]), 1.7);
      if (met) crossed(...way[60], DANGER); else if (S.look.v < 0.02) { const [x, y] = at(0, s.top[1], s.top[0]); line([[x, y - 3], [x, y - 11]], PALE, 1, { glow: 1 }); word(x, y - 14, high(s.top[1]), { size: 11, c: PALE, to: 'center' }); }
      if (look > 0.01 * s.long) { const [p, q] = [at(0, FLOWN.ahead(look), look), at(0, FLOWN.under(look), look)]; line([p, q], WHITE, 1.2, { dash: [3, 3], glow: 2 }); ring(...q, 2.4, WHITE, 0, { fill: 1 }); }
      // (What lies near its way, by its mark.)
      for (const r of [gateRow(), ...marks(), ...places()]) { const [dx, dz] = [r.p[0] - F.p[0], r.p[1] - F.p[1]], d = dx * Math.sin(F.head) - dz * Math.cos(F.head), a = dx * Math.cos(F.head) + dz * Math.sin(F.head); if (d > 0.3 && d < s.long * 0.9 && Math.abs(a) < across * 0.6) { const [x, y] = at(a, r.h + 0.03, d); line([[x, y], [x, y - 9]], S.picked === r.n ? GOLD : CYAN, 1, { glow: 1 }); mark(x, y - 15, r.kind, S.picked === r.n ? GOLD : WHITE, 0.7); } }
      const q = view.point([0.62, -0.05, -LONG / 2]); word(UNDER_AT[0] + q[0] + 12, UNDER_AT[1] + q[1] + 6, `${num(s.long / 2, s.long < 10 ? 1 : 0)} km`, { size: 10.5, c: PALE, op: 0.9 });
    });
    return { ...s, look };
  };
  const hoverLand = () => {
    const reach_ = reach(), { x: cx, z: cz, h: high_ } = S.at, u = 1 / reach_, ground = SAMPLES.under(cx, cz), key = `${reach_.toFixed(1)} ${cx.toFixed(2)} ${cz.toFixed(2)}`, c = reach_ / 8;
    if (hoverLand.of !== key) { const known = new Map(), fit = (x, z) => { const i = Math.floor((cx + x * reach_) / c), j = Math.floor((cz + z * reach_) / c), k = i * 999 + j; if (!known.has(k)) known.set(k, SAMPLES.fits((i + 0.5) * c, (j + 0.5) * c) ? 1 : 0); return known.get(k); }; SOLIDS.makeSheet('under', { nx: 60, nz: 60, box: [-1, 1, 1, -1], high: 3.4 * u, foot: 3.2 * u + 0.05, over: (x, z) => [(SAMPLES.under(cx + x * reach_, cz + z * reach_) - ground) * u, fit(x, z), 0, 0] }); hoverLand.of = key; }
    const [hx, hy] = S.head, view = SOLIDS.begin('under', { eye: [hx * 0.9, 2.35 - hy * 0.6, 3.35], at: [0, -0.05, 0.07], up: 0.54 }), on = here() ? light(GREEN) : light(GOLD);
    SOLIDS.drawSheet(view, 'under', { cells: [4, 4] });
    SOLIDS.drawStood(view, 'ring', [[(SAMPLES.GATE[0] - cx) * u, (SAMPLES.under(...SAMPLES.GATE) - ground + 3.2) * u, (SAMPLES.GATE[1] - cz) * u, u, ...light(GOLD), 1]].filter((q) => Math.max(Math.abs(q[0]), Math.abs(q[2])) < 1), { turn: 0.5 });
    SOLIDS.drawShip(view, M.mul(M.move(0, (high_ + 0.1) * u, 0), M.mul(M.turnY(Math.PI), M.scale(u))), { ramp: S.parts.ramp, colours: [S.guide ? on : light(GOLD), light(WHITE), light(GOLD), light(GOLD)] });
    SOLIDS.blend(true); SOLIDS.drawStood(view, 'crown', SAMPLES.TREES.map(([x, z, t]) => [(x - cx) * u, (SAMPLES.under(x, z) - ground) * u, (z - cz) * u, t * u * 0.62, 0.30, 0.72, 0.80, 0.82]).filter((q) => Math.max(Math.abs(q[0]), Math.abs(q[2])) < 0.96).sort((a, b) => a[2] - b[2]), { body: 0.28 }); SOLIDS.blend(false); copied(...UNDER_AT);
    // The clear places near, one of them in hand; or the one it is guided to.
    const at = (x, z, h = 0.05) => { const q = view.point([(x - cx) * u, (SAMPLES.under(x, z) - ground + h) * u, (z - cz) * u]); return [UNDER_AT[0] + q[0], UNDER_AT[1] + q[1]]; }, print = (s, k = 1) => [[-1.9, 4.7], [1.9, 4.7], [1.9, -2.8], [0, -4.7], [-1.9, -2.8], [-1.9, 4.7]].map(([x, z]) => at(s.x + x * k, s.z + z * k)), l = spots(), told = S.out.under.v;
    const inside = (s) => Math.max(Math.abs(s.x - cx), Math.abs(s.z - cz)) < reach_ - 3;
    if (S.guide) { const s = S.guide, d = Math.hypot(s.x - cx, s.z - cz), ok = d < 0.7, c1 = ok ? GREEN : WHITE; if (inside(s)) line(print(s), c1, 1.8, { glow: 8 }); if (!ok) { const [a, b] = [at(cx, cz, 0.1), at(s.x, s.z, 0.1)]; line([a, b], WHITE, 1.4, { dash: [4, 4], glow: 2, off: -S.now * 12 }); } line([at(cx, cz, high_), at(cx, cz, 0)], ok ? GREEN : GOLD, 1, { glow: 1, op: 0.8 }); }
    else if (told > 0.3 || !here()) l.forEach((s, i) => { if (!inside(s) || (told <= 0.3 && i)) return; const by = S.spot === i; line(print(s, by ? 1 : 0.92), by ? WHITE : GREEN, by ? 1.7 : 1, { op: by ? 1 : 0.5, glow: by ? 6 : 1 }); if (told > 0.3 && l.length > 1) { const [x, y] = at(s.x, s.z); word(x, y + 4, `${i + 1}`, { size: by ? 12 : 10.5, c: by ? WHITE : GREEN, to: 'center' }); } });
  };
  // The world under it as a ball, its path over it, both to one scale.
  const globe = () => {
    const p = round(), short = p.down && p.down.a < 0.7, r1 = short ? Math.min(reach(), 300 / Math.max(0.3, p.down.a)) : reach(), form = formed('under'), at = [240, mix(mix(24, 60, clamp((r1 - 150) / 300)) + r1, 126, clamp((120 - r1) / 54))];
    const P = V.unit(short ? [-0.24, 0.95, 0.2] : [-0.42, 0.80, 0.43]), Q0 = short ? [1, 0.05, 0.12] : [0.93, 0.30, 0.02], Q = V.unit(V.sub(Q0, V.mul(P, V.dot(Q0, P)))), N = V.cross(P, Q), side = V.cross(p.up, p.way);
    // (The ball turned so that the land under it is the land seen outside; its sun the world's.)
    const turned = [0, 1, 2].flatMap((c) => V.add(V.add(V.mul(p.up, P[c]), V.mul(p.way, Q[c])), V.mul(side, N[c]))), inView = (w) => V.add(V.add(V.mul(P, V.dot(p.up, w)), V.mul(Q, V.dot(p.way, w))), V.mul(N, V.dot(side, w)));
    SOLIDS.begin('under'); SOLIDS.drawWorld('world', { at, r: r1, turned, sun: inView(F.sun), seed: 5.3, fade: [mix(0.14, 0.36, clamp((r1 - 156) / 300)), mix(0.16, 0.4, clamp((r1 - 156) / 300)), mix(0.05, 0.2, clamp((r1 - 156) / 300))], formed: form }); copied(...UNDER_AT); if (form < 0.5) return p;
    const put = (a, h) => { const q = V.mul(V.add(V.mul(P, Math.cos(a)), V.mul(Q, Math.sin(a))), r1 * (1 + h / R)); return [UNDER_AT[0] + at[0] + q[0], UNDER_AT[1] + at[1] - q[1], q[2] < 0 && Math.hypot(q[0], q[1]) < r1]; };
    g.save(); g.beginPath(); g.rect(UNDER_AT[0] + 4, UNDER_AT[1] - 40, 472, 288); g.clip();
    alpha(soft((form - 0.5) / 0.5), () => {
      const every = p.down && p.down.a < 0.5 ? 1 : 3, l = p.points.filter((_, i) => i % every === 0 || i === p.points.length - 1).map((q) => ({ p: put(q.a, q.h), q: put(q.a, 0), t: q.t, h: q.h })), runs = (f) => { let run = []; for (const w of l) if (!w.p[2]) run.push(w); else { f(run); run = []; } f(run); };
      runs((r) => { if (r.length > 1) { line(r.map((w) => w.q), GOLD, 1, { op: 0.3, glow: 0 }); shape([...r.map((w) => w.p), ...r.map((w) => w.q).reverse()], p.down ? DANGER : GOLD, { op: 0.13, glow: 0 }); } }); runs((r) => line(r.map((w) => w.p), GOLD, 1.9));
      const last = l[l.length - 1]; if (p.down) { runs((r) => { if (r[r.length - 1] === last) line(r.slice(-Math.ceil(l.length * 0.3)).map((w) => w.p), DANGER, 2.1); }); if (!last.p[2]) crossed(last.p[0], last.p[1], DANGER); }
      const dart = (i, c, big) => { const [a, b] = [l[i].p, l[Math.min(l.length - 1, i + 1)].p]; if (a[2]) return ring(a[0], a[1], 3, c, 1.4, { op: 0.6 }); const t = Math.atan2(b[1] - a[1], b[0] - a[0]), k = (x, y) => [a[0] + big * (x * Math.cos(t) - y * Math.sin(t)), a[1] + big * (x * Math.sin(t) + y * Math.cos(t))]; shape([k(10, 0), k(-6, 5), k(-3, 0), k(-6, -5)], c, { glow: 8 }); }; dart(0, GOLD, 1);
      if (S.look.v > 0.01) { const i = Math.min(l.length - 2, Math.round(S.look.v * (l.length - 1))); dart(i, WHITE, 1); line([l[i].p, l[i].q], WHITE, 1, { glow: 1 }); }
      const s = inView(F.gate); if (s[2] > 0) { const [x, y] = [UNDER_AT[0] + at[0] + s[0] * r1, UNDER_AT[1] + at[1] - s[1] * r1]; if (y < 660 && Math.hypot(x - l[0].p[0], y - l[0].p[1]) > 20) mark(x, y, 'gate', GOLD, 0.95); }
    });
    g.restore(); return p;
  };
  const facts = (name, lines, c = WHITE, y = 564) => { word(WORDS, y, name, { size: 16, c }); lines.forEach(([s, col], i) => word(WORDS, y + 18 + i * 16, s, { c: col || CYAN })); };
  const underPane = () => { const v = said('under'); box(WORDS - 4, 548, WORDS + 184, 604, v, 17); if (S.scene !== 'hover') pane(S.scene === 'flight' ? [[640, 520], [900, 480], [1000, 520], [950, 640], [640, 640]] : [[590, 560], [792, 470], [994, 560], [994, 640], [590, 640]], v * 0.7, 26); else { pane([[660, 540], [924, 540], [960, 640], [624, 640]], 0.5, 22); if (v < 0.5) box(WORDS - 4, 612, WORDS + 150, 646, 0.7, 13); } };
  const landing = () => {
    if (S.guide) { const [dx, dz] = [S.guide.x - S.at.x, S.guide.z - S.at.z], ok = Math.hypot(dx, dz) < 0.7, on = [Math.abs(dz) > 0.5 && `${num(Math.abs(dz), 1)} m ${dz < 0 ? 'ahead' : 'back'}`, Math.abs(dx) > 0.5 && `${num(Math.abs(dx), 1)} m ${dx < 0 ? 'left' : 'right'}`].filter(Boolean).join(' · '); return S.at.h < 0.05 && ok ? ['Down', [['the ramp may open', PALE]], GREEN] : ok ? ['Over it', [[`${num(S.at.h, 1)} m down`, GREEN]], GREEN] : ['Set down', [[on || 'here', WHITE], [`${num(S.at.h, 1)} m over the ground`, PALE]], WHITE]; }
    const s = spots()[S.spot]; return s ? [`Clear place ${S.spot + 1} of ${spots().length}`, [[s.d < 1.2 ? 'right under it' : `${num(s.d)} m ${Math.abs(s.x - S.at.x) > Math.abs(s.z - S.at.z) ? (s.x < S.at.x ? 'left' : 'right') : s.z < S.at.z ? 'ahead' : 'back'}`], ['jungle · 947 hPa · 30 °C', PALE]], WHITE] : ['No clear place', [['within 20 m', PALE]], DANGER];
  };
  const under = () => {
    const v = soft(S.out.under.v), all = said('under'), hand = S.hand === 'under' && v > 0.01; let told = null;
    if (S.scene === 'hover') { hoverLand(); if (v < 0.5) alpha(1 - v * 2, () => { const ok = here(), s = spots()[0]; word(WORDS, 640, ok ? 'CLEAR TO LAND' : 'A TRUNK IN THE WAY', { size: 11.5, c: ok ? CYAN : DANGER, ls: 1.4 }); if (!ok && s) word(WORDS, 624, `clear ${num(s.d)} m ${Math.abs(s.x - S.at.x) > Math.abs(s.z - S.at.z) ? (s.x < S.at.x ? 'left' : 'right') : s.z < S.at.z ? 'ahead' : 'back'}`, { size: 12 }); }); }
    if (v <= 0.01) return;
    if (S.scene !== 'hover') alpha(all, () => { shaft(S.scene === 'flight' ? 606 : 610, S.scene === 'flight' ? 118 : 90, formed('under')); told = S.scene === 'flight' ? flightLand() : globe(); });
    g.save(); g.translate(0, (1 - v) * 10);
    alpha(all * (hand ? 1 : 0.85), () => {
      if (S.scene === 'space') {
        const l = told.points, i = Math.round(S.look.v * (l.length - 1)), q = l[i];
        if (S.look.v > 0.01) { const n = V.add(V.mul(told.up, Math.cos(q.a)), V.mul(told.way, Math.sin(q.a))); facts(`In ${time(q.t)}`, [[`${num(q.h)} km high`], [V.dot(n, F.sun) < 0 ? 'in the night' : 'in the day', PALE]]); }
        else if (told.down) facts('Comes down', [[`in ${time(told.down.t)}`, PALE], [`${num(Math.max(1, told.need * 1000))} m/s more stays up`]], DANGER); else if (told.far < 0 || told.far > 4e4) facts('Leaves', [['this world behind for good', PALE]]); else facts('Stays up', [[`${num(told.low)} to ${num(told.far)} km high`], [`once round in ${time(told.once)}`, PALE]]);
      } else if (S.scene === 'hover') facts(...landing());
      else if (told.look > 0.01 * told.long) { const d = told.look, p = [F.p[0] + Math.sin(F.head) * d, F.p[1] - Math.cos(F.head) * d]; facts(`In ${time(d / told.v)}`, [[`${high(Math.max(0, FLOWN.ahead(d) - FLOWN.under(d)))} over it · ${far(d)}`], [cover(...p).toLowerCase(), PALE]]); }
      else if (told.hits && told.hits.d <= told.long) facts('The ground', [[`in ${time(told.hits.t)} · ${far(told.hits.d)}`, PALE], [`climb ${num(Math.ceil(told.need * 100) * 10)} m to clear it`]], DANGER);
      else facts(cover(...F.p), [[`clears it all by ${high(Math.floor(told.clear * 100) / 100)}`], [`${num(outside())} hPa · ${num(15 - 6.5 * F.alt)} °C`, PALE]]);
      // How far it is told: three steps, the wheel or up and down.
      const says = { flight: ['5 km', '20 km', '60 km'], hover: ['14 m', '25 m', '60 m'], space: ['all of it', 'nearer', 'its path'] }[S.scene]; if (hand) for (let i = 0; i < 3; i++) { const by = clamp(1 - Math.abs(S.zoomAt - i)); ring(WORDS + 4 + i * 13, 538, mix(2.2, 3.6, by), by > 0.5 ? GOLD : LIGHT, 0, { fill: 1, op: mix(0.55, 1, by) }); if (by > 0.5) word(WORDS + 46, 542, says[i], { size: 11, c: PALE }); }
    });
    g.restore();
  };

  // ---------- The world: the horizon, where it goes, its places, the target; no line on the ground, no path on the glass (the owner, 2026-12-23) ----------
  const inDisplay = ([x, y]) => Math.max(x > 1150 && x < shipSpine(y) + 20 && y > 316 && y < 610 ? S.out.ship.v : 0, x < goFar(y) + 40 && y > 150 && y < 470 ? S.out.go.v : 0, x > 640 && x < 1170 && y > 470 && y < 652 ? S.out.under.v : 0);
  const world = () => {
    let m = null; // where its heading is written
    if (S.scene === 'flight') {
      const dip = Math.sqrt(2 * F.alt / R), l = [[], []]; for (let i = -52; i <= 52; i++) { const a = F.head + i / 50, q = FLOWN.project([Math.sin(a) * Math.cos(dip), -Math.sin(dip), -Math.cos(a) * Math.cos(dip)]); if (!q.ahead || Math.abs(i) < 6 || !onGlass(q.x, q.y) || inDisplay([q.x, q.y]) > 0.3) continue; l[i < 0 ? 0 : 1].push([q.x, q.y]); }
      for (const p of l) line(p, CYAN, 1.2, { op: 0.55, glow: 2 }); m = FLOWN.project([Math.sin(F.head) * Math.cos(dip), -Math.sin(dip), -Math.cos(F.head) * Math.cos(dip)]); if (m.ahead) word(m.x, m.y + 30, `${Math.round(((F.head * 180 / Math.PI + 130) % 360 + 360) % 360)}`, { c: PALE, to: 'center' });
    }
    const go = S.scene === 'hover' ? { ahead: true, x: 792, y: 430 } : FLOWN.project(S.scene === 'space' ? V.unit(F.v) : FLOWN.body().f); if (go.ahead && onGlass(go.x, go.y)) { ring(go.x, go.y, 1.6, GOLD, 1.8, { fill: 1 }); for (const s of [-1, 1]) line([[go.x + s * 5, go.y - 4.5], [go.x + s * 8.5, go.y], [go.x + s * 5, go.y + 4.5]], GOLD, 1.3); }
    const all = [gateRow(), ...marks(), ...LAND.PLACES.map(landRow), ...sky()], inHand = S.out.go.v > 0.4 && S.hand === 'go' ? rows()[S.sel]?.n : null, named = all.filter((r) => S.scene === 'space' ? r.kind === 'moon' || r.kind === 'planet' : r.p && !r.hid).map(seen).filter((r) => r.at && !/ \d I/.test(r.n) && !(m && Math.abs(r.at[0] + 45 - m.x) < 62 && Math.abs(r.at[1] - 26 - m.y) < 22)).sort((a, b) => (a.km ?? 0) - (b.km ?? 0)).slice(0, 3).map((r) => r.n), q = dialled();
    for (const r0 of all) {
      const r = seen(r0), chosen = S.picked === r.n, body_ = r.kind === 'moon' || r.kind === 'planet', shown = S.scene === 'space' ? body_ || r.kind === 'gate' : S.scene === 'flight' ? !body_ : r.kind !== 'place' && !body_, says = r.kind === 'gate' && q ? (q.open ? `open to ${q.to}` : `${q.to} · ${q.n} of 7`) : null;
      if (r.at && (shown || chosen || inHand === r.n)) alpha((chosen || inHand === r.n ? 1 : 1 - 0.92 * inDisplay(r.at)) * (r.hid && !chosen && inHand !== r.n ? 0.4 : 1), () => { const [x, y] = r.at, fresh = chosen ? soft((S.now - S.since) / 0.35) : 1; if (S.scene === 'space' && body_) { ring(x, y, r.kind === 'moon' ? 3.4 : 2, '#dfe9f2', 0, { fill: 1, glow: 5 }); if (r.kind === 'moon') ring(x, y, 8, chosen ? GOLD : CYAN, 1.2, { op: 0.8 }); else mark(x, y, r.kind, chosen ? GOLD : CYAN, 0.95); } else mark(x, y, r.kind, chosen ? GOLD : r.kind === 'gate' ? GOLD : CYAN, 0.95);
        if (chosen) brackets(x, y, mix(34, 14, fresh), GOLD); if (chosen || inHand === r.n || named.includes(r.n) || r.kind === 'mark') word(x + 20, y - 3, r.n, { c: chosen ? GOLD : WHITE, size: chosen ? 13 : 12 }); if (chosen) { const w = word(x + 20, y + 13, r.t || r.d, { c: WHITE }); if (r.t) word(x + 28 + w, y + 13, r.d, { size: 11, c: PALE }); } if (says) word(x + 20, y + 28, says, { size: 11, c: q.open ? CYAN : GOLD }); });
      if (r.dock && (r.kind === 'gate' || chosen)) { const [x, y] = r.dock, say = says || (chosen && r.t ? `${r.t} · ${r.d}` : r.d), c = r.kind === 'gate' || chosen ? GOLD : CYAN; arrow(r.dock, c); alpha(1 - 0.9 * inDisplay([x + 40, y]), () => { if (y > 640) { const w = word(x + 16, y - 21, r.n, { c }); word(x + 23 + w, y - 21, say, { size: 11, c: PALE }); } else if (x > 1300) { word(x - 18, y + 2, r.n, { c, to: 'right' }); word(x - 18, y + 17, say, { size: 11, c: PALE, to: 'right' }); } else { word(x + 18, y + (y < 40 ? 16 : 2), r.n, { c }); word(x + 18, y + (y < 40 ? 31 : 17), say, { size: 11, c: PALE }); } }); }
    }
    // What the cursor rests on: how far, how high; a click marks it.
    if (S.cursor && !DISPLAYS.some((k) => S.out[k].v > 0.3 && k !== 'go')) { const m = once('meets', () => FLOWN.meets(...S.cursor)); if (m) { const [x, y] = S.cursor; g.save(); g.translate(x, y); g.scale(1, 0.42); ring(0, 0, 13, WHITE, 1.4, { op: 0.9 }); g.restore(); ring(x, y, 1.5, WHITE, 0, { fill: 1 }); word(x + 22, y + 1, far(m.d), { size: 13 }); word(x + 22, y + 15, `${m.wet ? (m.h > 0.01 ? 'water' : 'sea') : cover(...m.p).toLowerCase()} · ${high(m.h)}`, { size: 11, c: PALE }); } }
    if (S.now - S.marked < 1.4 && S.marks.length) { const r = seen(landRow(S.marks[S.marks.length - 1])), k = (S.now - S.marked) / 1.4, [x, y] = r.at || [792, 600]; ring(x, y, 6 + 46 * soft(k * 1.4), GOLD, 1.6, { op: 1 - soft(k * 1.3) }); }
  };

  // ---------- H held: the ring. Pushed towards one, it comes out at once; let go, it stays; back to the middle, it goes again ----------
  const NAMES = { go: 'Where to go', ship: 'The jumper', under: 'What is under it' }, WAYS = { go: [-1, 0], ship: [1, 0], under: [0, 1] }, RING = [792, 392], RING_R = 62;
  const ringOut = () => {
    const r = S.ring, v = soft(r.v), [x, y] = RING, r1 = mix(42, RING_R, v), wrong = alerts(); if (r.v <= 0.01) return;
    alpha(v, () => {
      for (const k of DISPLAYS) { const [a, b] = WAYS[k], on = r.way === k, mid = Math.atan2(b, a), [px, py] = [x + a * (r1 + 36), y + b * (r1 + 32)], c = wrong[k] ? DANGER : on ? WHITE : r.was?.[k] ? GOLD : CYAN;
        ring(x, y, r1, on ? WHITE : BLUE, on ? 3 : 1.7, { from: mid - 0.62, to: mid + 0.62, op: on ? 1 : 0.8, glow: on ? 10 : 4 }); if (on) shape([[x + a * (r1 - 7) - b * 5, y + b * (r1 - 7) - a * 5], [x + a * (r1 - 1), y + b * (r1 - 1)], [x + a * (r1 - 7) + b * 5, y + b * (r1 - 7) + a * 5]], WHITE); ICONS[k](px, py, c, on ? 1.18 : 1); if (on) k === 'under' ? word(px, py + 34, NAMES[k], { size: 13, to: 'center' }) : word(px + a * 28, py + 4.5, NAMES[k], { size: 13, to: a < 0 ? 'right' : 'left' }); }
      const l = Math.hypot(...r.at) || 1, m = Math.min(l, 44), q = [x + r.at[0] / l * m, y + r.at[1] / l * m]; if (m > 6) line([[x, y], q], GOLD, 1.2, { op: 0.5 }); ring(...q, 3.4, GOLD, 0, { fill: 1, glow: 9 });
    });
  };
  // What is wrong, at the place of the display that tells of it.
  const WARN = [['ship', 1310, 636], ['under', 792, 640]];
  const warnPane = () => { const wrong = alerts(); for (const [k, x, y] of WARN) if (wrong[k]) box(x - 18, y - 13, x + 34 + wide(wrong[k], 13), y + 11, 1.5 * (1 - S.out[k].v), 9); };
  const warn = () => { const wrong = alerts(), beat = 0.55 + 0.45 * Math.sin(S.now * 6); for (const [k, x, y] of WARN) if (wrong[k] && S.out[k].v < 0.6) alpha(1 - S.out[k].v / 0.6, () => { lit(k, 0.55, DANGER); alpha(beat, () => ICONS[k](x, y, DANGER, 0.95)); word(k === 'ship' ? x + 28 : x + 26, y + 5, wrong[k], { size: 13, c: DANGER }); }); };

  // ---------- The game's hints, bottom right ----------
  const hintsNow = () => {
    if (S.ring.to) return [['Push', '↔ ↓', 'Look at one'], ['Let go of', 'H', S.ring.way ? (S.ring.was[S.ring.way] ? 'Put it away' : 'Keep it out') : 'Leave it so']];
    const l = [], wrong = DISPLAYS.find((k) => alerts()[k] && !isOut(k)), r = rows()[S.sel];
    if (isOut(S.hand)) {
      if (S.hand === 'go') l.push(['Press', '↑ ↓', 'Another place'], ['Press', '← →', 'Which places'], ['Press', 'Enter', S.picked && S.picked === r?.n ? 'No more going there' : 'Go there']);
      if (S.hand === 'ship') l.push(['Press', '↑ ↓', 'Another part'], ['Press', '← →', 'Turn it about'], ['Press', 'Enter', { power: 'Power', lights: 'Lights', ramp: S.ship.ramp ? 'Shut the ramp' : 'Open the ramp' }[SHIP[S.shipSel][0]]]);
      if (S.hand === 'under') { l.push(['Press', '↑ ↓', 'Nearer, farther']); if (S.scene === 'hover') l.push(...(S.guide ? [] : [['Press', '← →', 'Another clear place']]), ['Press', 'Enter', S.guide ? 'No more landing there' : 'Set down there']); else l.push(['Press', '← →', 'Look ahead'], ...(S.scene === 'flight' ? [['Press', 'Enter', 'Mark this place']] : [])); }
    }
    if (wrong) l.push(['Press', 'H', NAMES[wrong]]); else if (DISPLAYS.some(isOut)) l.push(['Press', 'H', 'Put away']); else l.push(['Press', 'H', S.back.length > 1 ? 'The last ones back' : NAMES[S.back[0]]], ['Hold', 'H', 'The displays']); return l;
  };

  // ---------- One frame ----------
  const loaded = {}, cleaned = {};
  const cleanedOf = (img) => (cleaned[S.scene] ??= (() => { const c = document.createElement('canvas'); c.width = 424; c.height = 62; const q = c.getContext('2d'), f = img.naturalWidth / W, [dx, dy] = S.scene === 'hover' ? [0, -52] : [-400, 0]; q.drawImage(img, (580 + dx) * f, -dy * f, 424 * f, 62 * f, 0, 0, 424, 62); q.globalCompositeOperation = 'destination-in'; for (const [x0, y0, x1, y1] of [[0, 0, 60, 0], [424, 0, 364, 0], [0, 62, 0, 44]]) { const l = q.createLinearGradient(x0, y0, x1, y1); l.addColorStop(0, 'rgba(0,0,0,0)'); l.addColorStop(1, '#000'); q.fillStyle = l; q.fillRect(0, 0, 424, 62); } return c; })());
  const inGlass = () => { path([...PILLAR_LINE, ...SILL.slice(1), [W, 0]], true); g.clip(); };
  // The light a display throws on what is by it: the pillar, the sill.
  const thrown = () => { const spots_ = [['go', 170, 330, 270, 0.20], ['ship', 1330, 690, 250, 0.20], ['under', 792, 700, 260, 0.26]]; g.save(); g.beginPath(); g.rect(0, 0, W, H); [...PILLAR_LINE, ...SILL.slice(1), [W, 0]].forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); g.closePath(); g.clip('evenodd'); g.globalCompositeOperation = 'lighter'; for (const [k, x, y, r, a] of spots_) { const v = S.scene === 'hover' && k === 'under' ? 0.7 : S.out[k].form * S.out[k].v; if (v <= 0.01) continue; g.save(); g.translate(x, y); g.scale(1, k === 'go' ? 1.2 : 0.42); const l = g.createRadialGradient(0, 0, 0, 0, 0, r); l.addColorStop(0, rgba(CYAN, a * v)); l.addColorStop(1, rgba(CYAN, 0)); g.fillStyle = l; g.fillRect(-r, -r, 2 * r, 2 * r); g.restore(); } g.restore(); };
  const draw = () => {
    kept = {}; g = main; GLASS.on(g, SCALE); path([[0, 0]]); g.setTransform(SCALE, 0, 0, SCALE, 0, 0); SOLIDS.sized(clamp(SCALE * 1.25, 1.25, 2.5)); const img = loaded[S.scene]; if (img) { g.drawImage(img, 0, 0, W, H); if (S.scene === 'hover') g.drawImage(cleanedOf(img), 580, 0, 424, 62); }
    g.save(); inGlass(); if (S.scene !== 'hover') FLOWN.draw(g, Math.min(1.25, SCALE * 0.85)); if (F.hit > 0 && S.scene === 'flight') { g.fillStyle = rgba(DANGER, 0.25 * F.hit); g.fillRect(0, 0, W, H); }
    panes = []; box(576, 658, 728, 676, 1, 6); box(824, 658, 1100, 676, 1, 6); goPane(); shipPane(); underPane(); warnPane(); if (S.ring.v > 0.01) box(690, 330, 894, 510, 0.9 * S.ring.v, 40); laidUnder(); g.restore(); thrown();
    // The HUD on a picture of its own, laid over with a soft glow of itself.
    if (layer.width !== canvas.width || layer.height !== canvas.height) { layer.width = canvas.width; layer.height = canvas.height; } const h = layer.getContext('2d'); h.setTransform(1, 0, 0, 1, 0, 0); h.clearRect(0, 0, layer.width, layer.height); g = h; GLASS.on(h, SCALE); h.setTransform(SCALE, 0, 0, SCALE, 0, 0); h.save(); inGlass();
    alpha(1 - 0.45 * soft(S.ring.v), () => { world(); rail(); }); for (const k of DISPLAYS) if (S.out[k].v < 0.999 || S.out[k].to) lit(k, S.out[k].v); under(); going(); shipOut(); warn(); ringOut(); h.restore();
    small.width = Math.ceil(layer.width / 4); small.height = Math.ceil(layer.height / 4); const s = small.getContext('2d'); s.filter = `blur(${2.2 * SCALE}px)`; s.drawImage(layer, 0, 0, small.width, small.height);
    g = main; GLASS.on(g, SCALE); g.save(); g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(layer, 0, 0); g.globalCompositeOperation = 'lighter'; g.globalAlpha = 0.34; g.drawImage(small, 0, 0, layer.width, layer.height); g.restore(); GLASS.hints(hintsNow(), { flight: '#0a0c12', hover: '#1a1a1a', space: '#07080b' }[S.scene]);
  };
  // Each display's one value, from 0 to 1, goes to where it is asked from where it is, 0.2 s all the way; its solid is formed in 0.45 s, the words not waiting for it.
  const step = (dt) => {
    S.now += dt; kept = {}; const go = (o, s) => { o.v += clamp(o.to - o.v, -dt / s, dt / s); }, ease = (was, to, s) => (Math.abs(to - was) < 1e-3 ? to : was + (to - was) * (1 - Math.exp(-dt / s)));
    for (const k of DISPLAYS) { const o = S.out[k]; go(o, 0.2); o.form = o.to ? Math.min(1, o.form + dt / 0.45) : Math.min(o.form, o.v * 1.4); } go(S.ring, 0.1); S.lit = ease(S.lit, S.sel, 0.045); S.topAt = ease(S.topAt, S.top, 0.06); S.shipLit = ease(S.shipLit, S.shipSel, 0.045); S.zoomAt = ease(S.zoomAt, S.zoom[S.scene], 0.12); S.ring.at = S.ring.at.map((v, i) => ease(v, S.ring.push[i], 0.03)); S.look.v = ease(S.look.v, S.look.to, 0.09); S.turn.v = ease(S.turn.v, S.turn.to, 0.12); S.head = S.head.map((v, i) => ease(v, S.headTo[i], 0.18));
    if (Math.abs(S.turn.to) > Math.PI) { const w = Math.sign(S.turn.to) * Math.PI * 2; S.turn.to -= w; S.turn.v -= w; }
    for (const [k, s] of [['power', 0.15], ['lights', 0.06], ['ramp', 0.7]]) S.parts[k] = ease(S.parts[k], S.ship[k], s); S.parts.pods = ease(S.parts.pods, S.scene === 'hover' ? 0 : 1, 0.55); if (S.shut && S.now > S.shut) { S.shut = 0; call('go', false); }
    if (S.scene === 'hover') { const on = (a, b) => (F.keys[a] ? 1 : 0) - (F.keys[b] ? 1 : 0), [x, z] = [on('KeyD', 'KeyA'), on('KeyS', 'KeyW')], v = (x || z ? 2.4 : 0) * (S.at.h > 0.05 ? 1 : 0); S.at.v = ease(S.at.v, v, 0.12); if (v) { S.at.x += x * S.at.v * dt; S.at.z += z * S.at.v * dt; if (!S.guide) S.spot = Math.min(S.spot, Math.max(0, spots().length - 1)); } S.at.h = clamp(S.at.h + on('Space', 'KeyC') * 1.6 * dt, 0, 30); }
    else FLOWN.step(dt); if (S.dial && dialled().left <= 0) S.dial = null;
  };
  const TRUNK = [...SAMPLES.TREES].sort((a, b) => Math.hypot(a[0], a[1]) - Math.hypot(b[0], b[1]))[0];
  const go = (scene, trouble = S.trouble) => { kept = {}; S.scene = F.mode = scene; S.trouble = trouble; FLOWN.start(trouble); S.at = { ...(trouble ? { x: TRUNK[0] + 2.4, z: TRUNK[1] + 1.6 } : { x: 6, z: 1 }), h: 3.6, v: 0 }; S.guide = null; S.spot = 0; S.look.v = S.look.to = 0; S.cursor = null; S.ship.ramp = trouble && scene === 'flight' ? 1 : 0; sortNow(); S.zoomAt = S.zoom[scene] = near(); inSight(); };
  window.DISPLAYS_ = { S, F, W, H, canvas, loaded, rows, seen, goPlace, goSpine, goFar, shipSpine, shipRow, iconsAt, filters, SHIP, SHIP_WIDE, SHOWN, TOP, PITCH, DISPLAYS, isOut, call, tapped, inSight, keepOnly, pick, flip, keepPlace, lookOn, markAt, spots, strip, round, alerts, cover, go, draw, step, near, clamp, fresh: () => { kept = {}; }, scaled: (s) => { SCALE = s; } };
})();
