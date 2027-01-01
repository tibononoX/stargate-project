// The engineering screen, a mockup (docs/rust-plan/16-flying-better/08-engineering.md): opened from a ship's own options, its lights by groups and its doors, on a wire map of its inside that is lit
// as its rooms are. One screen for every ship: what is a ship's own is told by inside.js; how it looks is that ship's HUD's hand (glass.js the jumper's, hand.js the Tel'tak's).
(() => {
  'use strict';
  const { clamp, mix } = window.LAND, soft = (t) => { const k = clamp(t); return k * k * (3 - 2 * k); };
  const W = 1584, H = 861, canvas = document.getElementById('view'), g = canvas.getContext('2d'); let scale = 1;
  const rgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)), rgba = (c, a) => `rgba(${rgb(c)},${clamp(a)})`;
  const STYLE = {
    jumper: { line: '#4aa8f0', hand: '#ffffff', pick: '#ffbe2e', open: '#4df0a0', wrong: '#ff5a36', dim: '#9fe0ff', word: '#ffffff', fact: '#16d8ff', warm: '#ffb45e', cool: '#6fe8ff', red: '#ff8a5c', blue: '#7fa4ff', plain: '#ffd48a' },
    teltak: { line: '#ff7d52', hand: '#fff6e0', pick: '#f6bd4a', open: '#a6e06a', wrong: '#ff3b26', dim: '#ffe7b4', word: '#fff6e0', fact: '#f6bd4a', warm: '#ffb45e', cool: '#9ff2ff', red: '#ff4a2c', blue: '#7d86ff', plain: '#ffdf9c' },
  };
  // The options as each ship's list has them now; the new one first (the Tel'tak's screens' place, its first, stays so).
  const OPTIONS = { jumper: [['Ship', '›'], ['Ground avoidance', 'On'], ['Auto-approach', 'On'], ['Night vision', 'On'], ['HUD brightness', '100 %'], ['World names', 'Looked at'], ['Orbit lines', 'Off'], ['Ground marks', 'All'], ['Outside HUD', 'On']] };
  OPTIONS.teltak = [OPTIONS.jumper[0], ['Screens', 'Centre'], ['Ground avoidance', 'Off'], ...OPTIONS.jumper.slice(2)];

  const own = (k) => { const s = INSIDE[k], levels = Object.fromEntries(s.order.map((n) => [n, 1])); return { levels, was: { ...levels }, now: Object.fromEntries(s.order.map((n) => [n, 0])), head: 0, headNow: 0, dims: true, power: 0, engine: 1, asked: {}, doors: Object.fromEntries(Object.entries(s.doors).map(([n, d]) => [n, { to: d.open, at: d.open }])), sel: 'power', lit: 0, top: 0, topAt: 0, open: {}, place: {} }; };
  const S = { ship: 'jumper', night: true, page: 'options', open: 0, now: 0, optSel: 0, optLit: 0, zoom: 0, zoomAt: 0, look: [0, 0], lookAt: [0, 0], own: { jumper: own('jumper'), teltak: own('teltak') } };
  const me = () => S.own[S.ship], ship = () => INSIDE[S.ship], style = () => STYLE[S.ship];
  // What there is to set: what is often used, always there (its power, its engine, its headlight); its lights and its doors, each a list that opens under its row.
  const POWER = ['Auto', 'On', 'Off'];
  const all = () => [{ k: 'power', kind: 'power', name: 'Power', icon: 'power', says: 'Auto: up with someone in a seat, down once all have left.' }, { k: 'engine', kind: 'engine', name: 'Engine', icon: 'engine', says: 'Off, the ship drifts, or falls.' }, { k: 'head', kind: 'head', name: 'Headlight', icon: 'head', says: 'Under the nose.' },
    { k: 'lights', kind: 'nest', name: 'Lights', icon: 'all', says: 'All of them at once.' }, { k: 'dims', in: 'lights', kind: 'dims', name: 'Night dimming', icon: 'moon', says: 'Off the ground by night, the cockpit goes dark.' }, ...ship().order.map((k) => ({ k, in: 'lights', kind: 'group', ...ship().groups[k] })),
    { k: 'doors', kind: 'nest', name: 'Doors', icon: 'door', says: 'The ways in, and between the rooms.' }, ...Object.entries(ship().doors).map(([k, d]) => ({ k, in: 'doors', kind: 'door', ...d }))];
  const rows = () => all().filter((r) => !r.in || me().open[r.in]), hand = () => all().find((r) => r.k === me().sel), powered = () => me().power !== 2;
  // How much of what it is set to a group gives now: the cockpit's, dimmed as the ship is off the ground by night.
  const share = (k) => (!powered() ? 0 : me().dims && S.night && ship().groups[k].out ? 1 - ship().groups[k].out : 1);

  // ---------- What the keys do ----------
  const SHOWN = () => 9;
  const move = (by) => { if (S.page === 'options') { S.optSel = clamp(S.optSel + by, 0, OPTIONS[S.ship].length - 1); return; } const o = me(), l = rows(); pick(l[clamp(l.findIndex((r) => r.k === o.sel) + by, 0, l.length - 1)].k); };
  const pick = (k) => { const o = me(), r = all().find((x) => x.k === k); if (r.in) o.open[r.in] = true; o.sel = k; const l = rows(), i = l.findIndex((x) => x.k === k), n = l.length; o.top = clamp(o.top, i - SHOWN() + 1 + (i < n - 1 ? 1 : 0), Math.max(0, i - (i ? 1 : 0))); o.top = clamp(o.top, 0, Math.max(0, n - SHOWN())); };
  // (Off the ground, what may cost the ship is asked for twice.)
  const twice = (k, f) => { const o = me(); if (S.now - (o.asked[k] ?? -9) > 4) o.asked[k] = S.now; else { delete o.asked[k]; f(); } }, asks = (k) => me().asked[k] != null;
  const power = (to) => { const o = me(), n = clamp(to, 0, 2); if (n === 2 && o.power !== 2) twice('power', () => { o.power = 2; o.engine = 0; }); else o.power = n; };
  const engine = (to) => { const o = me(); if (!to && o.engine) twice('engine', () => { o.engine = 0; }); else if (to && powered()) o.engine = 1; };
  const door = (k, to) => { const d = me().doors[k]; if (to === d.to) return; if (to && ship().doors[k].ask) twice(k, () => { d.to = 1; }); else d.to = to; };
  const opened = (k, on) => { me().open[k] = on; pick(k); };
  const level = (by) => { if (S.page === 'options') return by > 0 && enter(); const r = hand(), o = me(), set = (k, v) => { o.levels[k] = clamp(Math.round(v * 10) / 10); if (o.levels[k] > 0) o.was[k] = o.levels[k]; };
    if (r.kind === 'group') set(r.k, o.levels[r.k] + by * 0.1); else if (r.k === 'lights') { const l = Math.max(...ship().order.map((k) => o.levels[k])); for (const k of ship().order) set(k, l + by * 0.1); } else if (r.k === 'doors') opened('doors', by > 0); else if (r.kind === 'dims') o.dims = by > 0; else if (r.kind === 'head') o.head = by > 0 ? 1 : 0; else if (r.kind === 'power') power(o.power + by); else if (r.kind === 'engine') engine(by > 0 ? 1 : 0); else door(r.k, by > 0 ? 1 : 0); };
  const enter = () => { if (S.page === 'options') { if (OPTIONS[S.ship][S.optSel][0] === 'Ship') S.page = 'engineering'; return; } const r = hand(), o = me();
    if (r.kind === 'nest') opened(r.k, !o.open[r.k]); else if (r.kind === 'group') o.levels[r.k] = o.levels[r.k] ? 0 : o.was[r.k] || 1; else if (r.kind === 'dims') o.dims = !o.dims; else if (r.kind === 'head') o.head = o.head ? 0 : 1; else if (r.kind === 'power') power((o.power + 1) % 3); else if (r.kind === 'engine') engine(o.engine ? 0 : 1); else door(r.k, o.doors[r.k].to ? 0 : 1); };
  // (Out of an open list to its row, then of the screen.)
  const back = () => { const r = hand(); if (S.page === 'engineering' && r.in) opened(r.in, false); else S.page = 'options'; };
  const step = (dt) => {
    S.now += dt; const o = me(), to = (a, b, s) => b + (a - b) * Math.exp(-dt / s), go = (a, b, s) => a + clamp(b - a, -dt / s, dt / s);
    S.open = go(S.open, S.page === 'engineering' ? 1 : 0, 0.6); S.optLit = to(S.optLit, S.optSel, 0.05); { const l = rows(); for (const x of all()) { const i = l.findIndex((q) => q.k === x.k), there = i >= 0, goal = there ? i : l.findIndex((q) => q.k === x.in), p = (o.place[x.k] ??= { i: goal, a: there ? 1 : 0 }); p.i = to(p.i, goal, 0.06); p.a = to(p.a, there ? 1 : 0, there ? 0.07 : 0.03); } o.lit = to(o.lit, l.findIndex((q) => q.k === o.sel), 0.05); } o.topAt = to(o.topAt, o.top, 0.06); S.zoomAt = to(S.zoomAt, S.zoom, 0.12); S.lookAt = S.lookAt.map((v, i) => to(v, S.look[i], 0.12));
    for (const k of ship().order) o.now[k] = go(o.now[k], o.levels[k] * share(k), 0.5); o.headNow = go(o.headNow, powered() ? o.head : 0, 0.25);
    for (const [k, d] of Object.entries(o.doors)) { d.at = go(d.at, d.to, ship().doors[k].time); } for (const [k, at] of Object.entries(o.asked)) if (S.now - at > 4) delete o.asked[k]; S.whole = to(S.whole ?? 0, ['power', 'engine'].includes(o.sel) ? 1 : 0, 0.1);
  };

  // ---------- The map: the ship's own model from above (map.js) ----------
  const line = (pts, c, w = 1, { op = 1, glow = 0, close } = {}) => { if (op <= 0.004 || pts.length < 2) return; g.globalAlpha = clamp(op) * A; g.strokeStyle = c; g.lineWidth = w; g.lineJoin = g.lineCap = 'round'; g.shadowColor = c; g.shadowBlur = glow * scale; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); if (close) g.closePath(); g.stroke(); g.shadowBlur = 0; };
  const fill = (pts, c, op = 1, glow = 0) => { if (op <= 0.004) return; g.globalAlpha = clamp(op) * A; g.fillStyle = c; g.shadowColor = c; g.shadowBlur = glow * scale; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]))); g.closePath(); g.fill(); g.shadowBlur = 0; };
  let A = 1; const alpha = (a, f) => { const was = A; A *= clamp(a); if (A > 0.004) f(); A = was; };
  const word = (x, y, s, { size = 13, c = '#fff', op = 1, to = 'left', ls = 0 } = {}) => { g.globalAlpha = clamp(op) * A; g.font = `600 ${size}px 'Chakra Petch', 'Segoe UI', sans-serif`; g.letterSpacing = `${ls}px`; g.textAlign = to; g.fillStyle = c; g.shadowColor = '#000'; g.shadowBlur = 3 * scale; g.fillText(s, x, y); g.shadowBlur = 0; const w = g.measureText(s).width; g.letterSpacing = '0px'; return w; };

  let onMap = [];
  const map = (box, strong) => {
    const s = ship(), o = me(), st = style(), r = hand(), [x0, y0, x1, y1] = box, w = x1 - x0, h = y1 - y0, [lo, hi] = s.spans, colour = (c) => rgb(c).map((v) => v / 255), fits = Math.max(hi[1] - lo[1], (hi[0] - lo[0]) * w / h), sees = { mid: [(lo[1] + hi[1]) / 2 + S.lookAt[0], (lo[0] + hi[0]) / 2 + S.lookAt[1]], metres: fits / 1.25 ** S.zoomAt };
    const at = (p) => { const q = MAP.at(p, sees, w, h); return [x0 + q[0], y0 + q[1], q[2]]; }, tint = (k) => st[s.groups[k].tint ?? 'plain'], form = clamp((S.open - 0.25) / 0.75);
    const picture = MAP(S.ship, Math.round(w * scale), Math.round(h * scale), { ...sees, form, colours: Object.fromEntries([['line', 'line'], ['pick', 'pick'], ['open', 'open'], ['wrong', 'wrong'], ['lit', 'plain']].map(([k, n]) => [k, colour(st[n])])), head: o.headNow, doors: Object.keys(s.doors).map((k) => ({ at: o.doors[k].at, asked: asks(k), mine: r.k === k || r.k === 'doors' })), whole: S.whole, power: powered() ? 1 : 0.35, lamps: s.order.flatMap((k) => s.groups[k].lamps.map((l) => ({ ...l, on: o.now[k], colour: colour(tint(k)) }))) });
    g.save(); g.globalAlpha = strong; g.drawImage(picture, x0, y0, w, h); g.globalCompositeOperation = 'lighter'; g.beginPath(); g.rect(x0, y0, w, h); g.clip(); onMap = [];
    alpha(strong * soft(form * 4 - 3), () => {
      const round = (c, a, b, rr) => { const p = []; for (const [sx, sy, f] of [[1, 1, 0], [-1, 1, 1], [-1, -1, 2], [1, -1, 3]]) for (let i = 0; i <= 5; i++) { const t = (f + i / 5) * Math.PI / 2; p.push([c[0] + sx * (a - rr) + rr * Math.cos(t), c[1] + sy * (b - rr) + rr * Math.sin(t)]); } return p; };
      // Its headlight: the strip itself, across its nose (what it throws: map.js).
      { const c = '#fff6e2', mine = r.k === 'head', q = at(s.head.at), a = o.headNow, hw = Math.max(4, s.head.half * q[2]), p = round(q, 2.6, hw, 2.6); fill(p, c, 0.95 * a, 18 * a); line(p, mine ? st.pick : a > 0.1 ? c : st.line, mine ? 1.8 : 1.1, { op: 0.65 + 0.35 * a, glow: 3, close: true }); onMap.push(['head', q]); if (mine) brackets(q, 11, hw + 8); }
      // Its lamps: as bright as they give; out, their outline alone; the ones in hand in gold.
      for (const k of s.order) for (const [x, z, a, b] of s.groups[k].glows) { const v = o.now[k], c = tint(k), mine = r.k === k || r.k === 'lights', q = at([x, 1.3, z]), p = round(q, Math.max(3, b * q[2]), Math.max(3, a * q[2]), Math.min(4, Math.max(3, Math.min(a, b) * q[2]))); fill(p, c, (Math.min(a, b) > 0.15 ? 0.20 : 0.7) * v, 14 * v); line(p, mine ? st.pick : v > 0.02 ? c : st.line, mine ? 2 : 1, { op: mine ? 0.8 + 0.2 * Math.sin(S.now * 3.4) : 0.45 + 0.4 * v, glow: mine ? 8 : 2, close: true }); onMap.push([k, q]); }
      for (const [k, d] of Object.entries(s.doors)) { const v = soft(o.doors[k].at), mixed = (a, b) => a.map((u, i) => mix(u, (b ?? a)[i], v)), q = at(mixed(d.at, d.openAt)), [a, b] = mixed(d.half, d.openHalf); onMap.push([k, q]); if (r.k === k || r.k === 'doors') brackets(q, b * q[2] + 7, a * q[2] + 7); }
      { const q = at([s.you[0], 1, s.you[1]]); fill([[q[0] + 6, q[1]], [q[0] - 4, q[1] - 4.5], [q[0] - 1.5, q[1]], [q[0] - 4, q[1] + 4.5]], '#ffffff', 0.95, 6); }
    });
    g.restore(); g.globalAlpha = 1;
  };
  const brackets = (q, a, b) => { const beat = 0.8 + 0.2 * Math.sin(S.now * 3.4), n = Math.min(7, a * 0.6, b * 0.6); for (const u of [-1, 1]) for (const v of [-1, 1]) line([[q[0] + u * (a - n), q[1] + v * b], [q[0] + u * a, q[1] + v * b], [q[0] + u * a, q[1] + v * (b - n)]], style().pick, 1.8, { op: beat, glow: 5 }); };
  // A click on the map: the lamp or the door nearest to it in hand.
  const click = ([x, y]) => { if (S.page !== 'engineering') return; const near = onMap.map(([k, q]) => [Math.hypot(q[0] - x, q[1] - y), k]).sort((a, b) => a[0] - b[0])[0]; if (near && near[0] < 34) pick(near[1]); };

  // ---------- Its rows ----------
  const icon = (x, y, kind, c, k = 1, op = 1) => { const p = (a, b) => [x + a * k, y + b * k], l = (pts, w = 1.6, close) => line(pts.map((q) => p(...q)), c, w * k, { op, glow: 3, close }), rays = (list) => list.forEach((q) => l(q, 1.3)), ring = (a, b, r, w = 1.5, from = 0, to = 2 * Math.PI) => l(Array.from({ length: 19 }, (_, i) => [a + r * Math.cos(mix(from, to, i / 18)), b + r * Math.sin(mix(from, to, i / 18))]), w);
    ({ ship: () => { l([[-7, -4], [3, -4], [7, -1.6], [7, 1.6], [3, 4], [-7, 4]], 1.6, true); l([[-1, -4], [-1, 4]], 1.4); }, power: () => { ring(0, 1, 6, 1.7, -0.95, Math.PI + 0.95); l([[0, -7], [0, 0]], 1.9); }, engine: () => { l([[-7, -4], [-1, -4], [3, -2], [3, 2], [-1, 4], [-7, 4]], 1.6, true); rays([[[5, -2], [8, -3]], [[5, 0], [8.5, 0]], [[5, 2], [8, 3]]]); }, moon: () => { ring(0, 0, 6, 1.6, 0.6, 5.1); ring(3.4, -2.2, 5, 1.4, 1.9, 4.2); }, all: () => { ring(0, 0, 3); for (let i = 0; i < 8; i++) { const t = i * Math.PI / 4; l([[5.2 * Math.cos(t), 5.2 * Math.sin(t)], [7.6 * Math.cos(t), 7.6 * Math.sin(t)]], 1.4); } },
      overhead: () => { l([[-7, -5], [7, -5]], 2.2); rays([[[-4, -1], [-6, 6]], [[0, -1], [0, 6]], [[4, -1], [6, 6]]]); }, side: () => { l([[-5, -7], [-5, 7]], 2.2); rays([[[-1, -4], [6, -6]], [[-1, 0], [7, 0]], [[-1, 4], [6, 6]]]); }, desk: () => { l([[-7, 6], [7, 6], [5, 1], [-5, 1]], 1.7, true); rays([[[-4, -2], [-5, -6]], [[0, -2], [0, -7]], [[4, -2], [5, -6]]]); },
      pod: () => { l([[-3.5, 7], [-3.5, -4], [0, -7], [3.5, -4], [3.5, 7]], 1.6, true); l([[0, -3], [0, 4]], 1.3); }, head: () => { l([[-7, -4], [-3, -4], [-3, 4], [-7, 4]], 1.6, true); rays([[[0, -3], [7, -6]], [[0, 0], [8, 0]], [[0, 3], [7, 6]]]); },
      door: () => { l([[-6, -7], [-1, -7], [-1, 7], [-6, 7]], 1.5, true); l([[1, -7], [6, -7], [6, 7], [1, 7]], 1.5, true); }, ramp: () => { l([[-7, -5], [-2, -5], [7, 5]], 1.8); l([[-7, 5], [0, 5]], 1.2); }, hatch: () => { l([[-3, -7], [3, -7], [6, -2], [4, 7], [-4, 7], [-6, -2]], 1.5, true); l([[0, -7], [0, 7]], 1.2); }, gear: () => { ring(0, 0, 3); for (let i = 0; i < 6; i++) { const t = i * Math.PI / 3; l([[4.4 * Math.cos(t), 4.4 * Math.sin(t)], [6.8 * Math.cos(t), 6.8 * Math.sin(t)]], 2.2); } } })[kind]?.(); };
  // What a row is set to: ten notches, those it is set to outlined, those it gives now filled; or open, shut, on, off.
  const setTo = (x1, y, r, by) => { const o = me(), st = style(), notch = (v, now) => { for (let i = 0; i < 10; i++) { const x = x1 - 100 + i * 7, h = 5, q = [[x, y - h], [x + 4.4, y - h], [x + 4.4, y + h], [x, y + h]]; const on = clamp(v * 10 - i), lit = clamp(now * 10 - i); line(q, on > 0.5 ? st.fact : st.line, 0.9, { op: on > 0.5 ? 0.9 : 0.28, close: true }); fill(q, by > 0.5 ? st.hand : st.fact, lit * 0.95, 3 * lit); } word(x1, y + 4.6, v < 0.05 ? 'Off' : `${Math.round(v * 100)}`, { to: 'right', size: 12.5, c: by > 0.5 ? st.hand : v < 0.05 ? st.dim : st.fact, op: v < 0.05 ? 0.7 : 1 }); };
    if (r.kind === 'group') return notch(o.levels[r.k], o.now[r.k]); if (r.k === 'lights') { const l = ship().order.map((k) => o.levels[k]), same = l.every((v) => Math.abs(v - l[0]) < 0.01); if (same) return notch(l[0], Math.max(...ship().order.map((k) => o.now[k]))); return word(x1, y + 4.6, 'Mixed', { to: 'right', c: st.fact }); }
    const d = r.kind === 'door' && o.doors[r.k], n = Object.values(o.doors).filter((q) => q.to).length, on = r.kind === 'engine' ? o.engine : r.kind === 'head' ? o.head : r.kind === 'dims' ? o.dims : 0;
    const s = asks(r.k) ? (d ? 'Again to open' : 'Again, to turn off') : r.kind === 'power' ? POWER[o.power] : r.k === 'doors' ? (n ? `${n} open` : 'Shut') : d ? (d.at === d.to ? (d.to ? 'Open' : 'Shut') : d.to ? 'Opening' : 'Shutting') : on ? 'On' : 'Off', well = (d && d.to) || (r.k === 'doors' && n) || (r.kind === 'engine' && on);
    word(x1, y + 4.6, s, { to: 'right', c: asks(r.k) || (r.kind === 'power' && o.power === 2) ? st.wrong : well ? st.open : by > 0.5 ? st.hand : st.fact }); };
  // The mark of a row that opens: pointing on, then down as it is open.
  const nest = (x, y, k, c) => { const p = me().place[all().find((r) => r.in === k).k]?.a ?? 0, t = p * Math.PI / 2, q = (a, b) => [x + a * Math.cos(t) - b * Math.sin(t), y + a * Math.sin(t) + b * Math.cos(t)]; line([q(-2.5, -4), q(2, 0), q(-2.5, 4)], c, 1.8, { glow: 2 }); };
  const list = () => (S.page === 'options' && S.open < 0.02 || S.open < 0.4 ? OPTIONS[S.ship].map(([name, v]) => ({ name, v, icon: name === 'Ship' ? 'ship' : 'gear', option: 1 })) : all());
  const fades = () => { const t = S.open; return t < 0.4 ? soft(1 - t / 0.4) : soft((t - 0.4) / 0.4); };

  // The jumper's: down the glass's rim, its map on the glass at the right.
  const jumper = () => {
    const G = GLASS, TOP = 222, PITCH = 30, FAR = 268, o = me(), st = style(), all = list(), opt = all[0].option, many = opt ? all.length : rows().length, row = (r, i) => (opt ? { i, a: 1 } : o.place[r.k] ?? { i: 0, a: 0 }), sel = opt ? S.optLit : o.lit, topAt = opt ? 0 : o.topAt, SH = SHOWN(), y = (i) => TOP + (i - topAt) * PITCH, x = (v) => G.goSpine(v);
    const dark = (pts, a) => { g.save(); g.filter = `blur(${26 * scale}px)`; g.globalAlpha = a; g.fillStyle = G.INK; g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(...p) : g.moveTo(...p))); g.closePath(); g.fill(); g.restore(); };
    dark([[x(196) + 10, 196], [x(196) + FAR + 10, 196], [x(490) + FAR + 10, 490], [x(490) + 10, 490]], 0.5); const BOX = [650, 236, 1566, 578]; if (S.open > 0.2) dark([[BOX[0] + 60, BOX[1] + 10], [BOX[2] - 110, BOX[1] + 10], [BOX[2] - 60, BOX[3] + 20], [BOX[0] + 10, BOX[3] + 20]], 0.62 * S.open);
    if (S.open > 0.3) map(BOX, soft((S.open - 0.3) * 1.6));
    const [, tx] = G.title(G.pillarX(176) + 8, 176, opt ? 'OPTIONS' : 'SHIP'); if (opt) ['all', 'place', 'planet', 'gear'].forEach((k, i) => { const a = tx + 26 + i * 30, on = k === 'gear'; if (on) { icon(a, 169, 'gear', '#fff', 1.1); G.line([[a - 8, 181], [a + 8, 181]], G.GOLD, 1.4, { glow: 3 }); } else G.mark(a, 169, k, G.LIGHT, 1.2, { op: 0.6 }); });
    const end = Math.min(TOP + SH * PITCH - 6, y(opt ? many - 1 : Math.max(...all.map((r) => { const q = row(r); return q.a > 0.05 ? q.i : 0; }))) + 14), p = []; for (let v = 182; v <= end; v += 6) p.push([x(v), v]); G.line(p, G.fading(G.BLUE, [0, 182], [0, end + 4], [[0, 1], [0.86, 1], [1, 0]]), 1.8);
    alpha(fades(), () => {
      const v = y(sel), a = [x(v - 16), x(v + 16)]; g.globalAlpha = A; G.on(g, scale); G.shape([[a[0] + 2, v - 16], [a[0] + FAR + 12, v - 16], [a[1] + FAR + 12, v + 16], [a[1] + 2, v + 16]], G.fading(G.CYAN, [a[0], 0], [a[0] + FAR + 20, 0], [[0, 0.38 * A], [0.6, 0.14 * A], [1, 0]]), { glow: 0 });
      all.forEach((r, n) => { const { i, a: shown } = row(r, n), v = y(i), there = shown * Math.min(clamp((TOP + (SH - 0.4) * PITCH - v) / (topAt < many - SH - 0.02 ? 40 : 6)), clamp((v - TOP + 14) / (topAt > 0.02 ? 36 : 6))); if (there <= 0.01) return; const by = clamp(1 - Math.abs(i - sel)), deep = r.in ? 20 : 0; alpha(there, () => { if (r.in) line([[x(v) + 2, v], [x(v) + 9, v]], G.BLUE, 1.4); icon(x(v) + deep, v, r.icon, by > 0.5 ? '#ffffff' : G.CYAN, mix(r.in ? 0.78 : 0.92, r.in ? 1 : 1.1, by)); const w = word(x(v) + deep + 21, v + 4.6, r.name, { size: mix(r.in ? 12.5 : 13.5, 15, by) }); if (r.kind === 'nest') nest(x(v) + 34 + w, v, r.k, by > 0.5 ? '#ffffff' : G.CYAN); if (r.option) word(x(v) + FAR, v + 4.6, r.v, { to: 'right', c: by > 0.5 ? '#fff' : G.CYAN, size: r.v === '›' ? 18 : 12.5 }); else setTo(x(v) + FAR, v, r, by); }); });
    });
    if (S.open > 0.7) alpha(soft((S.open - 0.7) * 4), () => { const r = hand(); word(1506, BOX[3] + 14, r.says, { to: 'right', c: G.PALE, size: 13 }); });
  };
  // The Tel'tak's: its plates part on one black screen, wider than its two, the list on its left, the map on the rest.
  const teltak = () => {
    const h = HAND, o = me(), all = list(), opt = all[0].option, many = opt ? all.length : rows().length, row = (r, i) => (opt ? { i, a: 1 } : o.place[r.k] ?? { i: 0, a: 0 }), t = soft(S.open), SH = 9, foot = 720, w = mix(404, 1010, t), high = mix(244, 298, t), x0 = 792 - w / 2, x1 = 792 + w / 2, y0 = foot - high, L = mix(w, 380, t), PITCH = 27, FIRST = 43;
    h.on(g);
    for (const s of [-1, 1]) { const a = s < 0 ? x0 - 14 : x1 + 14; h.brown([[a, y0 + 26], [a + s * 12, y0 + 18], [a + s * 32, y0 + 18], [a + s * 32, y0 + high * 0.4], [a + s * 25, y0 + high * 0.46], [a + s * 25, y0 + high * 0.62], [a + s * 32, y0 + high * 0.68], [a + s * 32, foot + 18], [a, foot]], { op: 0.55 }); for (let i = 0; i < 4; i++) line([[a + s * 16 - 5, y0 + high * 0.52 + i * 8], [a + s * 16, y0 + high * 0.52 - 5 + i * 8], [a + s * 16 + 5, y0 + high * 0.52 + i * 8]], h.GOLD, 1.3, { op: 0.8 }); }
    h.gold([[734, y0 - 8], [758, y0 - 30], [780, y0 - 30], [792, y0 - 40], [804, y0 - 30], [826, y0 - 30], [850, y0 - 8]], { lit: 0.9 }); h.fill([[746, y0 - 11], [762, y0 - 26], [822, y0 - 26], [838, y0 - 11]], h.rgba('#3a0912', 0.92)); h.pyramid(792, y0 - 17, 0.7, h.GOLD);
    h.wine(h.cut(x0 - 12, y0 - 12, x1 + 12, foot + 10, 16)); for (const s of [-1, 1]) { const e = s < 0 ? x0 - 12 : x1 + 12; h.gold([[e, y0 + 14], [e - s * 7, y0 + 18], [e - s * 7, foot - 18], [e, foot - 14]]); }
    const plate = (a, b, name, on) => { h.screen(h.cut(a, y0, b, foot, 8)); h.fill([[a + 7, y0], [b - 7, y0], [b, y0 + 7], [b, y0 + 25], [a, y0 + 25], [a, y0 + 7]], h.rgba('#6e1424', 0.95)); h.line([[a, y0 + 25], [b, y0 + 25]], h.GOLD, 1.2); h.word(a + 13, y0 + 17, name, { size: 11, ls: 1.7, c: on ? h.IVORY : h.CREAM, op: on ? 1 : 0.7 }); };
    plate(x0, x0 + L - (t > 0.02 ? 6 : 0), opt ? 'OPTIONS' : 'SHIP', 1); if (opt) ['all', 'place', 'planet', 'gear'].forEach((k, i) => { const a = x0 + L - 110 + i * 30; h.mark(a, y0 + 12.5, k, k === 'gear' ? h.GOLD : h.CREAM, 0.95, { op: k === 'gear' ? 1 : 0.5 }); if (k === 'gear') h.line([[a - 9, y0 + 25], [a + 9, y0 + 25]], h.IVORY, 2.4); });
    if (x1 - x0 - L > 60) { plate(x0 + L + 6, x1, 'THE TEL\u2019TAK', 0); map([x0 + L + 40, y0 + 58, x1 - 34, foot - 44], soft((S.open - 0.3) * 1.6)); const r = hand(); alpha(soft((S.open - 0.7) * 4), () => word(x1 - 16, foot - 13, r.says, { to: 'right', c: h.CREAM, size: 12.5 })); }
    const sel = opt ? S.optLit : o.lit, topAt = opt ? clamp(S.optLit - 6, 0, many - 8) : o.topAt, shown = opt ? 8 : SH, y = (i) => y0 + FIRST + (i - topAt) * (opt ? 25 : PITCH), a = x0, b = x0 + L - 6, last = y0 + FIRST + (shown - 0.45) * (opt ? 25 : PITCH);
    alpha(fades(), () => {
      const v = y(sel), bar = h.cut(a + 8, v - 12, b - 8, v + 12, 6); g.save(); g.globalAlpha = A; h.alpha(A, () => { h.fill(bar, h.rgba('#8a6420', 0.55)); h.line(bar, h.GOLD, 1.3, { close: true }); h.line([[a + 14, v - 5], [a + 19, v], [a + 14, v + 5]], h.GOLD, 2); }); g.restore();
      all.forEach((r, n) => { const { i, a: seen } = row(r, n), v = y(i), there = seen * Math.min(clamp((last - v) / (topAt < many - shown - 0.02 ? 34 : 6)), clamp((v - y0 - FIRST + 13) / (topAt > 0.02 ? 32 : 6))); if (there <= 0.01) return; const by = clamp(1 - Math.abs(i - sel)), deep = r.in ? 20 : 0; alpha(there, () => { icon(a + 34 + deep, v, r.icon, by > 0.5 ? h.IVORY : h.CORAL, r.in ? 0.78 : 0.9); const w = word(a + 50 + deep, v + 4.6, r.name, { size: r.in ? 12.5 : 13.5, c: r.in ? h.CREAM : h.IVORY }); if (r.kind === 'nest') nest(a + 63 + w, v, r.k, by > 0.5 ? h.IVORY : h.GOLD); if (r.option) word(b - 16, v + 4.6, r.v, { to: 'right', c: h.GOLD, size: r.v === '›' ? 18 : 12 }); else setTo(b - 16, v, r, by); }); });
    });
  };

  const hints = (l) => l.forEach(([key, what], i) => { const y = H - 20 - (l.length - 1 - i) * 27; g.font = "600 14px 'Chakra Petch'"; const a = word(W - 24, y, what, { to: 'right', size: 14, c: '#eef6fb' }); g.font = "600 12.5px 'Chakra Petch'"; const kw = Math.max(21, g.measureText(key).width + 12), x = W - 34 - a; g.globalAlpha = 1; g.fillStyle = '#7fe9ff'; g.fillRect(x - kw, y - 15, kw, 20); g.shadowBlur = 0; g.fillStyle = '#04121c'; g.textAlign = 'center'; g.fillText(key, x - kw / 2, y - 0.5); word(x - kw - 7, y, 'Press', { to: 'right', size: 14, c: '#9fc3d4' }); });
  const PICTURES = {}; const load = (n) => new Promise((done) => { const i = new Image(); i.onload = () => { PICTURES[n] = i; done(); }; i.onerror = done; i.src = `engineering/pictures/${n}.jpg`; });
  const draw = () => {
    g.setTransform(scale, 0, 0, scale, 0, 0); g.globalAlpha = 1; g.globalCompositeOperation = 'source-over'; g.fillStyle = '#000'; g.fillRect(0, 0, W, H); const p = PICTURES[`${S.ship}-${S.night ? 'air' : 'ground'}`] ?? PICTURES[`${S.ship}-air`]; if (p) g.drawImage(p, 0, 0, W, H);
    GLASS.on(g, scale); (S.ship === 'jumper' ? jumper : teltak)();
    const r = hand(), o = me(); hints(S.page === 'options' ? [['Enter', S.optSel ? 'Change it' : 'Open it'], ['H', 'Put away']] : [...(r.kind === 'group' || r.k === 'lights' ? [['← →', 'Dimmer, brighter']] : []), ['Enter', r.kind === 'nest' ? (o.open[r.k] ? 'Close the list' : 'Open the list') : r.kind === 'door' ? (o.doors[r.k].to ? 'Shut it' : 'Open it') : r.kind === 'group' ? 'Out, or lit' : 'Change it'], ['Esc', 'Back']]);
  };
  const sized = () => { const w = Math.round(canvas.clientWidth * Math.min(2, devicePixelRatio || 1)); if (w && canvas.width !== w) { canvas.width = w; canvas.height = Math.round(w * H / W); } scale = canvas.width / W; };
  // (Its parts, for the reworked ship display's mockup: ../../ship-display/panel.js.)
  window.SCREEN = { parts: { map, icon, setTo, nest, rows, all, hand, line, fill, word, alpha, soft, mix, hints, style, g, scale: () => scale }, click, S, step, draw, sized, move, level, enter, back, pick, me, load, canvas, W, H, clamp, own };
})();
