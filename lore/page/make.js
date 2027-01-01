// What every part of the lore's page is made with: the lore itself, links, episodes' marks, icons, and the card that shows what a link leads to.
import { drawingOf } from './icons.js';

export { drawingOf };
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
