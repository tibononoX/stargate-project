// What every part of the lore's page is made with: the lore itself, links, episodes' marks, icons, and the card that shows what a link leads to.
export const lore = await (await fetch('/lore/all.json')).json();
export const byId = new Map(lore.entries.map((e) => [e.id, e]));
/** An episode's marks, by its entry: one that is told in two parts on the same evening has two. */
export const marksOf = new Map();
for (const [m, id] of Object.entries(lore.episodes)) marksOf.set(id, [...(marksOf.get(id) ?? []), m]);
export const isEpisode = (e) => marksOf.has(e.id);

export function made(what, cls, ...inside) {
  const e = document.createElement(what);
  if (cls) e.className = cls;
  e.append(...inside.filter((x) => x !== null));
  return e;
}
export function link(to, text, cls) {
  const a = made('a', cls, text);
  a.href = `#${to}`;
  return a;
}
const mark = (m) => link(lore.episodes[m] ?? '', m, 'mark');
/** A fact's parts, as they are shown. */
export const said = (parts) => parts.flatMap((p) => (typeof p === 'string' ? [p] : Array.isArray(p) ? [link(p[0], p[1])] : p.from.map(mark)));
/** And its words alone. */
export const words = (parts) => parts.map((p) => (typeof p === 'string' ? p : Array.isArray(p) ? p[1] : '')).join('');

export function svg(what, has, ...inside) {
  const e = document.createElementNS('http://www.w3.org/2000/svg', what);
  for (const [k, v] of Object.entries(has)) e.setAttribute(k, v);
  e.append(...inside);
  return e;
}
/** One drawing for each volume, by its file's name; and for the page's own buttons. */
const ICONS = {
  'ancients-and-ori': 'M12 8.5a3.5 3.5 0 1 0 .01 0M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2',
  goauld: 'M12 4L2.5 20h19zM12 4v16M7.3 12h9.4',
  'jaffa-tokra-unas': 'M12 22V9M12 9c-3-2-3-5 0-7.5C15 4 15 7 12 9M9.5 20h5M10 14h4',
  'other-peoples': 'M12 3c-5 0-7.5 3.5-7 7.5S9 21 12 21s6.5-6.5 7-10.5S17 3 12 3M8 10.5l2.8 2.5M16 10.5L13.2 13',
  earth: 'M12 3a9 9 0 1 0 .01 0M3 12h18M12 3c-5 5-5 13 0 18M12 3c5 5 5 13 0 18',
  'human-worlds': 'M3 20v-8l5-4 5 4v8zM13 20v-5l4-3.5 4 3.5v5zM8 20v-4',
  pegasus: 'M12 2v20M3.3 7l17.4 10M20.7 7L3.3 17M12 8.5l3 1.8v3.4l-3 1.8-3-1.8v-3.4z',
  destiny: 'M12 2L4 19l8-4 8 4zM12 2v13',
  devices: 'M12 2.5l8 4.7v9.6l-8 4.7-8-4.7V7.2zM12 8.5a3.5 3.5 0 1 0 .01 0',
  'ships-and-weapons': 'M13.5 2L5 13.5h6L9.5 22 19 9.5h-6.5z',
  'words-and-customs': 'M4 4h16v12h-9l-5 4.5V16H4zM8 8.5h8M8 12h5',
  'the-gate': 'M12 2.5a9.5 9.5 0 1 0 .01 0M12 6a6 6 0 1 0 .01 0M10.5 2l1.5 3 1.5-3M3 8.5L6 9.5M21 8.5l-3 1M6 19.5l1.8-2.6M18 19.5l-1.8-2.6',
  episodes: 'M3 5h18v14H3zM10 9v6l5-3z',
  'what-is-not-sure': 'M12 3a9 9 0 1 0 .01 0M9.3 9.5c.3-3.5 5.7-3.3 5.4 0-.2 2-2.7 2-2.7 4.2M12 16.8v.2',
  worlds: 'M12 6.5a5.5 5.5 0 1 0 .01 0M7 14.5c-4 2.5-5.5 4.5-4.5 5.3 2.5 1.7 20-9.5 19-13.3-.6-1.5-3.5-.5-6 .7',
  time: 'M7 2v20M7 7c0 4 9 2 9 7v8M7 5.5v.01M16 15.5v.01M7 17.5v.01',
  all: 'M8 6h13M8 12h13M8 18h13M3.5 6v.01M3.5 12v.01M3.5 18v.01',
  before: 'M15 5l-7 7 7 7',
  after: 'M9 5l7 7-7 7',
  net: 'M6 3.5a2.5 2.5 0 1 0 .01 0M18.5 5.5a2.5 2.5 0 1 0 .01 0M11.5 15.5a2.5 2.5 0 1 0 .01 0M8.5 6.4l7.5 1.2M7 8.3l3.5 7.4M17.4 10.2l-4.4 6',
  nearer: 'M12 5v14M5 12h14',
  farther: 'M5 12h14',
  whole: 'M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5',
  back: 'M20 12H4M11 5l-7 7 7 7',
};
export const drawingOf = (key) => ICONS[key.startsWith('episodes') ? 'episodes' : key];
export const icon = (key) => svg('svg', { viewBox: '0 0 24 24', 'aria-hidden': 'true' }, svg('path', { d: drawingOf(key) }));
export const iconOf = (e) => icon(lore.volumes[e.volume].key);

// What a link leads to, seen by pointing at it: its name, what it is, its first sentence.
const peek = document.getElementById('peek');
const points = matchMedia('(hover: hover) and (pointer: fine)');
let soon = 0;
const shut = () => {
  clearTimeout(soon);
  peek.hidden = true;
};
function show(a, e) {
  const own = marksOf.get(e.id);
  peek.replaceChildren(iconOf(e), made('b', '', e.name), made('small', '', own ? own.join(', ') : e.kind), made('p', '', words(e.facts[0] ?? [])));
  peek.hidden = false;
  const r = a.getBoundingClientRect();
  const { offsetWidth: w, offsetHeight: h } = peek;
  peek.style.setProperty('left', `${Math.max(8, Math.min(r.left, innerWidth - w - 8))}px`);
  peek.style.setProperty('top', `${r.bottom + h + 14 > innerHeight ? Math.max(8, r.top - h - 8) : r.bottom + 8}px`);
}
document.addEventListener('pointerover', (ev) => {
  const a = points.matches && ev.target.closest?.('a[href^="#"]:not(#list a)');
  const e = a && byId.get(decodeURIComponent(a.getAttribute('href').slice(1)));
  shut();
  if (e) soon = setTimeout(() => a.isConnected && show(a, e), 180);
});
for (const over of ['hashchange', 'scroll', 'pointerdown', 'keydown']) addEventListener(over, shut, { capture: true, passive: true });
