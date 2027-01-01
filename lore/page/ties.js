// Beside an entry: what it is most tied to, drawn round it; and where it is told, every episode of the three shows a small square, those that speak of it lit.
import { byId, iconOf, isEpisode, link, lore, made, marksOf, svg } from './make.js';

const factsOf = (e) => [...e.facts, ...e.more.flatMap((m) => m.facts)];
/** The entries most tied to it, the closest first: how often its own lines name them, and whether theirs name it. */
export function ties(e) {
  const much = new Map();
  const more = (id, n) => id !== e.id && much.set(id, (much.get(id) ?? 0) + n);
  for (const f of factsOf(e)) for (const p of f) if (Array.isArray(p)) more(p[0], 2);
  for (const id of e.by) more(id, 1.5);
  return [...much].map(([id, n]) => [byId.get(id), n]).filter(([o]) => !isEpisode(o)).sort((a, b) => b[1] - a[1]).map(([o]) => o);
}

/** Every link between two entries, once: the one, the other, how often their lines name each other. */
export function knots() {
  const all = new Map();
  for (const e of lore.entries) {
    if (isEpisode(e)) continue;
    for (const f of factsOf(e))
      for (const p of f) {
        if (!Array.isArray(p) || p[0] === e.id || isEpisode(byId.get(p[0]))) continue;
        const two = [e.id, p[0]].sort();
        const key = two.join(' ');
        all.set(key, [...two, (all.get(key)?.[2] ?? 0) + 1]);
      }
  }
  return [...all.values()];
}

const SPOTS = [[1, 0], [1, 2], [0, 1], [2, 1], [0, 0], [2, 2], [2, 0], [0, 2]];
const short = (t) => (t.length > 17 ? `${t.slice(0, 16).trimEnd()}…` : t);
const APART = 25;
/** Where the others stand, in frames round the eight closest, as many frames as they need: each one's place, and how far the last one reaches. */
export function frames(n) {
  const all = [];
  let [w, h] = [165, 135];
  for (let left = n; left > 0; w += 27, h += 27) {
    const round = 4 * (w + h);
    const here = Math.min(left, Math.floor(round / APART));
    for (let i = 0; i < here; i++) {
      // (Begun in the middle of its top, so that a few are spread as evenly as many.)
      let d = ((i + 0.5) * round) / here;
      const at = d < w ? [d, -h] : (d -= w) < 2 * h ? [w, d - h] : (d -= 2 * h) < 2 * w ? [w - d, h] : (d -= 2 * w) < 2 * h ? [-w, h - d] : [d - 2 * h - w, -h];
      all.push(at);
    }
    left -= here;
  }
  return { all, w: n ? w - 27 : 0, h: n ? h - 27 : 0 };
}
/** All it is tied to, round it: the eight closest with their names, then every other one, smaller, its name told by pointing at it. */
export function web(e, near) {
  const here = near.slice(0, SPOTS.length);
  // (Those of one volume side by side, so that their icons make groups.)
  const rest = near.slice(SPOTS.length).sort((a, b) => a.volume - b.volume);
  const round = frames(rest.length);
  const [w, h] = [Math.max(165, round.w + 14), Math.max(135, round.h + 14)];
  const at = ([c, r]) => [(c - 1) * 106, (r - 1) * 92 - 6];
  const out = svg('svg', { viewBox: `${-w} ${-h} ${2 * w} ${2 * h}`, class: 'web', role: 'group', 'aria-label': `What ${e.name} is tied to` });
  const tie = (cls, [a, b]) => out.append(svg('path', { class: cls, d: `M0 -6L${a} ${b}` }));
  const node = (o, [a, b], r, cls) => {
    const g = svg(cls === 'self' ? 'g' : 'a', { class: cls, ...(cls === 'self' ? {} : { href: `#${o.id}`, 'aria-label': o.name }) }, svg('circle', { cx: a, cy: b, r }));
    const i = iconOf(o);
    const s = r * 1.22;
    for (const [k, v] of Object.entries({ x: a - s / 2, y: b - s / 2, width: s, height: s })) i.setAttribute(k, v);
    g.append(i);
    if (cls === 'close') {
      const t = svg('text', { x: a, y: b + 33, 'text-anchor': 'middle' });
      t.textContent = short(o.name);
      g.append(t);
    }
    return g;
  };
  rest.forEach((_, i) => tie('tie', round.all[i]));
  here.forEach((_, i) => tie('tie near', at(SPOTS[i])));
  out.append(...rest.map((o, i) => node(o, round.all[i], 10.5, 'more')), ...here.map((o, i) => node(o, at(SPOTS[i]), 18, 'close')), node(e, [0, -6], 24, 'self'));
  return out;
}

// Every episode there is, by show and season, in order.
const SHOWS = [['SG-1', /^\d/, ''], ['Atlantis', /^Atl/, 'Atl '], ['Universe', /^Uni/, 'Uni ']];
const all = Object.keys(lore.episodes);
const seasons = SHOWS.map(([name, r, pre]) => {
  const own = all.filter((m) => r.test(m));
  const of = [...new Set(own.map((m) => parseInt(m.slice(pre.length), 10)))].sort((a, b) => a - b);
  return { name, of: of.map((n) => [n, own.filter((m) => parseInt(m.slice(pre.length), 10) === n).sort()]) };
});
const films = all.filter((m) => /^(Film|Ark|Cont)/.test(m));

export function told(e) {
  const own = new Set([...factsOf(e).flatMap((f) => f.flatMap((p) => p.from ?? [])), ...(marksOf.get(e.id) ?? [])]);
  const named = new Set(e.by.flatMap((id) => marksOf.get(id) ?? []));
  const lit = (m) => own.has(m) || named.has(m);
  const cell = (m) => {
    if (!lit(m)) return made('i');
    const a = link(lore.episodes[m], '', own.has(m) ? 'own' : '');
    a.setAttribute('aria-label', `${m}, ${byId.get(lore.episodes[m]).name}`);
    return a;
  };
  // (The three films are SG-1's: the first before its first season, the two others after its last.)
  const filmed = (ms) => (ms.some(lit) ? [made('div', 'season films', made('small', '', 'Film'), ...ms.map((m) => (lit(m) ? made('span', '', cell(m), link(lore.episodes[m], byId.get(lore.episodes[m]).name)) : null)).filter(Boolean))] : []);
  const ofFilms = (s, before) => (s.name === 'SG-1' ? filmed(films.filter((m) => m.startsWith('Film') === before)) : []);
  const shows = seasons.filter((s) => s.of.some(([, ms]) => ms.some(lit)) || (s.name === 'SG-1' && films.some(lit)));
  const names = [...new Set([...own, ...named].map((m) => lore.episodes[m]))].filter((id) => id && id !== e.id).map((id) => byId.get(id));
  if (!names.length) return [];
  return [
    made('h3', '', 'Where it is told'),
    made(
      'div',
      'told-map',
      ...shows.map((s) => made('div', 'show', made('b', '', s.name), ...ofFilms(s, true), ...s.of.map(([n, ms]) => made('div', 'season', made('small', '', String(n)), ...ms.map(cell))), ...ofFilms(s, false))),
      made('p', 'key', made('i', 'own'), ' a fact of this page', made('i', 'named'), ' named there'),
    ),
    made('p', 'by names', ...names.map((o) => link(o.id, o.name))),
  ];
}
