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

const SPOTS = [[1, 0], [1, 2], [0, 1], [2, 1], [0, 0], [2, 2], [2, 0], [0, 2]];
const short = (t) => (t.length > 17 ? `${t.slice(0, 16).trimEnd()}…` : t);
/** Its eight closest, round it. */
export function web(e, near) {
  const [w, h] = [330, 270];
  const at = ([c, r]) => [55 + c * 110, 30 + r * 95];
  const out = svg('svg', { viewBox: `0 0 ${w} ${h}`, class: 'web', role: 'group', 'aria-label': `What ${e.name} is tied to` });
  const [x, y] = at([1, 1]);
  const here = near.slice(0, SPOTS.length);
  here.forEach((_, i) => {
    const [a, b] = at(SPOTS[i]);
    out.append(svg('path', { class: i < 4 ? 'tie near' : 'tie', d: `M${x} ${y}L${a} ${b}` }));
  });
  const node = (o, [a, b], self) => {
    const g = svg(self ? 'g' : 'a', self ? { class: 'self' } : { href: `#${o.id}` }, svg('circle', { cx: a, cy: b, r: self ? 24 : 18 }));
    const i = iconOf(o);
    for (const [k, v] of Object.entries({ x: a - 11, y: b - 11, width: 22, height: 22 })) i.setAttribute(k, v);
    g.append(i);
    if (!self) {
      const t = svg('text', { x: a, y: b + 33, 'text-anchor': 'middle' });
      t.textContent = short(o.name);
      g.append(t);
    }
    return g;
  };
  here.forEach((o, i) => out.append(node(o, at(SPOTS[i]))));
  out.append(node(e, [x, y], true));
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
