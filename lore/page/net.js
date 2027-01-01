// The net map: every entry another one's words lead to, and every such link, drawn at once. Point at one and its own links light up; press it and the rest goes dark; press a people or a subject and it stands alone.
// Its colour tells whose it is, its drawing what it is. Near, it shows more names; far, those most is tied to alone.
import { lay } from './lay.js';
import { byId, drawingOf, icon, iconOf, link, lore, made, words } from './make.js';
import { RACES, raceOf } from './races.js';
import { knots } from './ties.js';

/** The peoples in the order they stand round the map, those who met side by side. */
const ROUND = ["Goa'uld", "Tok'ra", 'Human worlds', 'Earth', 'Asgard', 'Replicators', 'Other beings', 'Pegasus', 'Wraith', 'Ancients', 'Ori', 'Jaffa'].map((n) => RACES.findIndex(([name]) => name === n));

let made1 = null;
/** The map's own, worked out once: its nodes with where each stands, its links, and for each node those it is tied to, the closest first. */
export function map() {
  if (made1) return made1;
  const ties = knots();
  const ids = [...new Set(ties.flatMap(([a, b]) => [a, b]))];
  const at = new Map(ids.map((id, i) => [id, i]));
  const near = ids.map(() => []);
  const links = ties.map(([a, b, much]) => [at.get(a), at.get(b), much]);
  for (const [a, b, much] of links) near[a].push([b, much]), near[b].push([a, much]);
  const volumes = [...new Set(ids.map((id) => byId.get(id).volume))].sort((a, b) => a - b);
  const nodes = ids.map((id, i) => {
    const e = byId.get(id);
    return { e, r: 3.5 + 2.3 * Math.sqrt(near[i].length), volume: e.volume, race: raceOf(lore.volumes[e.volume].key, lore.volumes[e.volume].sections[e.section], e.name), near: near[i].sort((a, b) => b[1] - a[1]).map(([j]) => j) };
  });
  // (Each people keeps to a side of its own; what is no one people's goes where its links take it.)
  for (const o of nodes) o.group = ROUND.indexOf(o.race);
  // (As wide for its height as the screen it is drawn on.)
  lay(nodes, links, ROUND.length, innerWidth < innerHeight ? 0.75 : 1.75).forEach(([x, y], i) => Object.assign(nodes[i], { x, y }));
  // (Those most is tied to are named first.)
  const first = nodes.map((_, i) => i).sort((a, b) => nodes[b].near.length - nodes[a].near.length);
  return (made1 = { nodes, links, at, first, volumes });
}
const box = (of) => [Math.min(...of.map((o) => o.x - o.r)), Math.min(...of.map((o) => o.y - o.r)), Math.max(...of.map((o) => o.x + o.r)), Math.max(...of.map((o) => o.y + o.r))];
/** The view that holds these, in a place of this size. */
function holds(of, w, h, edge, most = 2.6) {
  const [l, t, r, b] = box(of);
  const k = Math.min(most, (w - 2 * edge) / (r - l), (h - 2 * edge) / (b - t));
  return { k, x: (l + r) / 2, y: (t + b) / 2 };
}
const short = (t) => (t.length > 26 ? `${t.slice(0, 25).trimEnd()}…` : t);

/** The map small, for the door: its shape alone. */
export function small(canvas) {
  const { nodes, links } = map();
  const [w, h] = [canvas.clientWidth, canvas.clientHeight];
  const on = sized(canvas, w, h);
  const v = holds(nodes, w, h, 4, 9);
  const at = (o) => [(o.x - v.x) * v.k + w / 2, (o.y - v.y) * v.k + h / 2];
  on.strokeStyle = '#2aa9cf40';
  on.lineWidth = 0.7;
  on.beginPath();
  for (const [a, b] of links) on.moveTo(...at(nodes[a])), on.lineTo(...at(nodes[b]));
  on.stroke();
  for (const o of nodes) {
    on.fillStyle = RACES[o.race][1];
    on.beginPath();
    on.arc(...at(o), Math.max(0.8, o.r * v.k), 0, 7);
    on.fill();
  }
}
function sized(canvas, w, h) {
  const fine = Math.min(2, devicePixelRatio || 1);
  canvas.width = Math.round(w * fine);
  canvas.height = Math.round(h * fine);
  const on = canvas.getContext('2d');
  on.setTransform(fine, 0, 0, fine, 0, 0);
  return on;
}

/** Whether it is worked out already: the first time takes the better part of a second. */
export const ready = () => made1 !== null;

export function net(into, back, press) {
  const { nodes, links, at, first, volumes } = map();
  const canvas = made('canvas');
  canvas.tabIndex = 0;
  canvas.setAttribute('role', 'img');
  canvas.setAttribute('aria-label', `The net map: ${nodes.length} entries and the ${links.length} links between them. The same links are on each entry's own page.`);
  const card = made('div', 'card');
  card.hidden = true;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  const drawings = new Map(volumes.map((v) => [v, new Path2D(drawingOf(lore.volumes[v].key))]));
  let [w, h] = [0, 0];
  let on = null;
  let view = { k: 1, x: 0, y: 0 };
  let least = 0.1;
  let chosen = null;
  let over = null;
  let only = null;
  let asked = 0;
  // Not an animation: the map is drawn again once, before the next picture, when something on it changed.
  const again = () => (asked ||= requestAnimationFrame(() => ((asked = 0), draw())));
  const toX = (x) => (x - view.x) * view.k + w / 2;
  const toY = (y) => (y - view.y) * view.k + h / 2;

  function draw() {
    if (!on) return;
    on.clearRect(0, 0, w, h);
    const lit = over ?? chosen;
    const ring = lit === null ? null : new Set([lit, ...nodes[lit].near]);
    const shown = (i) => (ring ? ring.has(i) : only === null || only.has(nodes[i]));
    const seen = (o, edge = 60) => Math.abs(toX(o.x) - w / 2) < w / 2 + edge && Math.abs(toY(o.y) - h / 2) < h / 2 + edge;
    // (From afar a long link is fainter than a short one, or they hide all that lies under them.)
    for (const [bright, long] of [[false, true], [false, false], [true, false]]) {
      on.beginPath();
      for (const [a, b] of links) {
        const is = lit === null ? only !== null && (only.has(nodes[a]) || only.has(nodes[b])) : a === lit || b === lit;
        if (is !== bright || (!is && Math.hypot(nodes[a].x - nodes[b].x, nodes[a].y - nodes[b].y) > 260 !== long)) continue;
        on.moveTo(toX(nodes[a].x), toY(nodes[a].y));
        on.lineTo(toX(nodes[b].x), toY(nodes[b].y));
      }
      on.strokeStyle = bright ? (ring ? '#7fe9ffb0' : '#7fe9ff50') : ring || only !== null ? '#2aa9cf10' : long ? '#2aa9cf1c' : '#2aa9cf59';
      on.lineWidth = bright ? 1.4 : 1;
      on.stroke();
    }
    const beside = only !== null && !ring ? new Set(nodes.flatMap((o) => (only.has(o) ? o.near : []))) : null;
    const size = (o) => Math.max(1.6, o.r * view.k);
    nodes.forEach((o, i) => {
      if (!seen(o)) return;
      const r = size(o);
      const [x, y] = [toX(o.x), toY(o.y)];
      on.globalAlpha = shown(i) ? 1 : beside?.has(i) ? 0.45 : 0.13;
      on.beginPath();
      on.arc(x, y, r, 0, 7);
      if (r < 6.5) {
        on.fillStyle = RACES[o.race][1];
        on.fill();
      } else {
        on.fillStyle = '#041421';
        on.fill();
        on.fillStyle = `${RACES[o.race][1]}40`;
        on.fill();
        on.strokeStyle = RACES[o.race][1];
        on.lineWidth = 2;
        on.stroke();
        const k = Math.min(r * 1.15, 30) / 24;
        on.save();
        on.translate(x - 12 * k, y - 12 * k);
        on.scale(k, k);
        on.strokeStyle = '#d3f4ff';
        on.lineWidth = 1.5 / Math.max(k, 0.6);
        on.stroke(drawings.get(o.e.volume));
        on.restore();
      }
      if (i === lit || i === chosen) {
        on.beginPath();
        on.arc(x, y, r + 4, 0, 7);
        on.strokeStyle = '#fff';
        on.lineWidth = 2;
        on.stroke();
      }
    });
    on.globalAlpha = 1;
    // The names, each where no other one is already; those of the one that is lit first.
    // (Nor on a drawing; and from afar only those of some weight.)
    const taken = nodes.flatMap((o, i) => {
      const r = size(o) * 0.8;
      return r > 6.5 && shown(i) && seen(o) ? [[toX(o.x) - r, toY(o.y) - r, toX(o.x) + r, toY(o.y) + r]] : [];
    });
    on.textAlign = 'center';
    on.lineJoin = 'round';
    for (const i of ring ? [lit, ...nodes[lit].near] : first) {
      const o = nodes[i];
      if (!shown(i) || !seen(o, 0) || (!ring && only === null && size(o) < 5.2)) continue;
      const high = i === lit ? 17 : Math.max(12, Math.min(17, 10 + o.r * 0.28));
      on.font = `${i === lit ? 600 : 500} ${high}px Chakra, sans-serif`;
      const t = short(o.e.name);
      const wide = on.measureText(t).width / 2 + 3;
      // (Under it; else over it, or beside it.)
      const [x0, y0, r] = [toX(o.x), toY(o.y), size(o)];
      const places = [[x0, y0 + r + high], [x0, y0 - r - 5], [x0 + r + wide + 2, y0 + high * 0.35], [x0 - r - wide - 2, y0 + high * 0.35]];
      const free = ([x, y]) => !taken.some((b) => b[0] < x + wide && x - wide < b[2] && b[1] < y + 3 && y - high < b[3]);
      const place = places.find(free) ?? (i === lit ? places[0] : null);
      if (!place) continue;
      const [x, y] = place;
      taken.push([x - wide, y - high, x + wide, y + 3]);
      on.strokeStyle = '#041421e6';
      on.lineWidth = 4;
      on.strokeText(t, x, y);
      on.fillStyle = i === lit ? '#fff' : '#d3f4ff';
      on.fillText(t, x, y);
    }
  }

  let way = 0;
  /** To another view, in a quarter of a second, or at once for those who want nothing to move. */
  function to(next) {
    cancelAnimationFrame(way);
    if (still.matches) return (view = next), again();
    const from = view;
    const begun = performance.now();
    const step = (now) => {
      const t = Math.min(1, (now - begun) / 260);
      const s = t * (2 - t);
      view = { k: from.k * (next.k / from.k) ** s, x: from.x + (next.x - from.x) * s, y: from.y + (next.y - from.y) * s };
      draw();
      if (t < 1) way = requestAnimationFrame(step);
    };
    way = requestAnimationFrame(step);
  }
  const whole = () => holds(nodes, w, h, 34);
  /** Nearer or farther, what is under this point staying there. */
  function zoom(by, px = w / 2, py = h / 2, slow = false) {
    const k = Math.max(least, Math.min(5, view.k * by));
    const next = { k, x: view.x + (px - w / 2) * (1 / view.k - 1 / k), y: view.y + (py - h / 2) * (1 / view.k - 1 / k) };
    if (slow) return to(next);
    cancelAnimationFrame(way);
    view = next;
    again();
  }

  function choose(id, slow = true) {
    chosen = at.get(id) ?? null;
    over = null;
    card.hidden = chosen === null;
    if (chosen !== null) {
      const { e, near } = nodes[chosen];
      const open = link(e.id, '', 'open');
      open.append(iconOf(e), e.name);
      card.replaceChildren(open, made('small', '', `${e.kind}${e.kind ? ' · ' : ''}${near.length} ${near.length > 1 ? 'links' : 'link'}`), made('p', '', words(e.facts[0] ?? [])), link(e.id, 'Read it', 'read'));
      // (Beside the card, or over it where there is no room beside.)
      const [cw, ch] = w > 700 ? [card.offsetWidth, 0] : [0, card.offsetHeight];
      const next = holds([nodes[chosen], ...near.map((j) => nodes[j])], w - cw, h - ch, w > 700 ? 60 : 30, 1.8);
      next.x -= cw / 2 / next.k;
      next.y += ch / 2 / next.k;
      slow ? to(next) : ((view = next), again());
    } else if (!slow) (view = whole()), again();
    else again();
  }

  // What is under the pointer; a finger is given more room.
  function under(px, py, room) {
    let best = null;
    let least1 = room;
    nodes.forEach((o, i) => {
      if (only !== null && chosen === null && !only.has(o) && !o.near.some((j) => only.has(nodes[j]))) return;
      const d = Math.hypot(toX(o.x) - px, toY(o.y) - py) - Math.max(2, o.r * view.k);
      if (d < least1) (least1 = d), (best = i);
    });
    return best;
  }
  const down = new Map();
  let moved = 0;
  const spot = (ev) => {
    const r = canvas.getBoundingClientRect();
    return [ev.clientX - r.left, ev.clientY - r.top];
  };
  canvas.addEventListener('pointerdown', (ev) => {
    canvas.setPointerCapture(ev.pointerId);
    if (!down.size) moved = 0;
    down.set(ev.pointerId, spot(ev));
    cancelAnimationFrame(way);
  });
  canvas.addEventListener('pointermove', (ev) => {
    const now = spot(ev);
    const was = down.get(ev.pointerId);
    if (!was) {
      const i = ev.pointerType === 'mouse' ? under(...now, 6) : null;
      canvas.classList.toggle('on', i !== null);
      if (i !== over) (over = i), again();
      return;
    }
    const other = [...down].find(([id]) => id !== ev.pointerId)?.[1];
    down.set(ev.pointerId, now);
    moved += Math.hypot(now[0] - was[0], now[1] - was[1]);
    if (moved < 5) return;
    over = null;
    if (other) {
      // (Two fingers: what was between them stays between them, as far apart as they are.)
      const apart = (p) => Math.hypot(p[0] - other[0], p[1] - other[1]) || 1;
      view = { ...view, x: view.x - (now[0] - was[0]) / 2 / view.k, y: view.y - (now[1] - was[1]) / 2 / view.k };
      zoom(apart(now) / apart(was), (now[0] + other[0]) / 2, (now[1] + other[1]) / 2);
    } else view = { ...view, x: view.x - (now[0] - was[0]) / view.k, y: view.y - (now[1] - was[1]) / view.k };
    again();
  });
  const up = (ev) => {
    const one = down.size === 1;
    if (!down.delete(ev.pointerId) || !one || ev.type === 'pointercancel' || moved >= 5) return;
    const i = under(...spot(ev), ev.pointerType === 'mouse' ? 6 : 16);
    const open = i !== null && i === chosen;
    location.hash = i === null ? 'net' : open ? nodes[i].e.id : `net/${nodes[i].e.id}`;
  };
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('pointerleave', () => over !== null && ((over = null), again()));
  canvas.addEventListener('wheel', (ev) => {
    ev.preventDefault();
    zoom(Math.exp(-ev.deltaY * (ev.deltaMode ? 0.05 : 0.0016)), ...spot(ev));
  }, { passive: false });
  const nearer = () => zoom(1.5, w / 2, h / 2, true);
  const farther = () => zoom(1 / 1.5, w / 2, h / 2, true);
  const all = () => (chosen === null ? to(whole()) : (location.hash = 'net'));
  canvas.addEventListener('keydown', (ev) => {
    const by = 60 / view.k;
    const does = { '+': nearer, '=': nearer, '-': farther, 0: all, ArrowLeft: () => to({ ...view, x: view.x - by }), ArrowRight: () => to({ ...view, x: view.x + by }), ArrowUp: () => to({ ...view, y: view.y - by }), ArrowDown: () => to({ ...view, y: view.y + by }) }[ev.key];
    if (!does || ev.ctrlKey || ev.metaKey || ev.altKey) return;
    ev.preventDefault();
    does();
  });

  // The peoples by their colours, then the subjects by their drawings: pressed, one stands alone.
  const picks = made('div', 'picks');
  const pick = (name, is, ...inside) => {
    const own = new Set(nodes.filter(is));
    if (!own.size) return [];
    const b = made('button', '', ...inside);
    Object.assign(b, { type: 'button', title: `${name}: ${own.size}` });
    b.setAttribute('aria-label', name);
    b.addEventListener('click', () => {
      const off = b.getAttribute('aria-pressed') === 'true';
      for (const o of picks.querySelectorAll('button')) o.setAttribute('aria-pressed', String(o === b && !off));
      only = off ? null : own;
      if (chosen !== null) location.hash = 'net';
      to(off ? whole() : holds([...own], w, h, 60, 2));
    });
    return [b];
  };
  picks.append(
    made('div', 'races', ...RACES.flatMap(([name, colour], r) => {
      const dot = made('i');
      dot.style.setProperty('background', colour);
      return pick(name, (o) => o.race === r, dot, name);
    })),
    made('div', 'kinds', ...volumes.flatMap((v) => pick(lore.volumes[v].name, (o) => o.volume === v, icon(lore.volumes[v].key)))),
  );
  const count = made('small', '', `${nodes.length.toLocaleString('en')} entries, ${links.length.toLocaleString('en')} links`);
  into.replaceChildren(made('div', 'net', made('p', 'path', back, made('b', '', 'Net map'), count, made('span', 'tools', press('nearer', 'Nearer', nearer), press('farther', 'Farther', farther), press('whole', 'The whole map', all))), picks, made('div', 'sea', canvas, card)));

  let id0 = null;
  new ResizeObserver(() => {
    const [a, b] = [canvas.clientWidth, canvas.clientHeight];
    if (!a || !b || (a === w && b === h)) return;
    const begun = !w;
    [w, h] = [a, b];
    on = sized(canvas, w, h);
    least = whole().k * 0.7;
    if (begun) choose(id0, false);
    draw();
  }).observe(canvas);
  document.fonts.ready.then(again);
  return { choose: (id) => (w ? choose(id) : (id0 = id)) };
}
