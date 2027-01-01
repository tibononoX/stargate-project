// The lore's page: the door one comes in by, every volume, its entries, and the one that is read; or what is searched for, in all of them. Where one is stands in the address, after its #: an entry's
// name, "v3" for a volume, "find/thor" for what is searched for, "all", "time" for the timeline ("time-2" for its second age), "net" for the net map ("net/thor" with Thor chosen on it), nothing for the door; so the browser's own "back" works and an entry can be sent to somebody. Words are only
// ever written as words, never read as a page's.
import { byId, icon, iconOf, isEpisode, link, lore, made, marksOf, said, words as wordsOf } from './make.js';
import { net, ready, small } from './net.js';
import { ties, told, web } from './ties.js';
import { strip, times } from './times.js';

const at = (id) => document.getElementById(id);
const [words, pick, volumes, list, entry, help, home] = ['words', 'pick', 'volumes', 'list', 'entry', 'help', 'home'].map(at);
const wide = matchMedia('(min-width: 62rem) and (min-height: 30rem)');
/** The volume that is open, by its number; null for all of them. */
let volume = null;
let read = null;
/** The entries the list shows, in its order. */
let listed = [];
let timed = null;
let netted = null;

// What is searched for: accents, capitals and the many ways to write Goa'uld's stroke count for nothing.
const bare = (t) => t.normalize('NFD').replace(/[\u0300-\u036f'’.-]/g, '').toLowerCase();
const held = lore.entries.map((e) => {
  const lines = [...e.facts, ...e.more.flatMap((m) => m.facts)].map(wordsOf);
  // (Its words one by one, those of "half-ascended" too: a word asked for is the start of one, or "Ra" would be found in "during".)
  const told = [...lines, ...e.more.map((m) => m.name)].join(' ');
  return { e, name: bare(e.name), also: [...e.also, ...(marksOf.get(e.id) ?? [])].map(bare), lines, all: ` ${bare(`${told} ${told.replace(/-/g, ' ')}`).replace(/[^\p{L}\p{N}]+/gu, ' ')}` };
});
const asked = () => bare(words.value).split(/\s+/).filter(Boolean);
/** What answers, the best first: its name, the start of its name, a part of it, its other names, what is told of it; then, of two alike, the one more is told of. */
function found() {
  const all = asked();
  const whole = all.join(' ');
  if (!whole) return [];
  const rank = (h) => {
    if (h.name === whole || h.also.includes(whole)) return 0;
    if (h.name.replace(/^the /, '').startsWith(whole)) return 1;
    if (all.every((w) => ` ${h.name}`.includes(` ${w}`))) return 2;
    if (h.also.some((a) => a.includes(whole)) || h.name.includes(whole)) return 3;
    return all.every((w) => h.all.includes(` ${w}`) || h.name.includes(w) || h.also.some((a) => a.includes(w))) ? 4 : 9;
  };
  return held.map((h) => [rank(h), h]).filter(([r]) => r < 9).sort((a, b) => a[0] - b[0] || b[1].e.by.length - a[1].e.by.length).map(([, h]) => h);
}
/** The first of its lines that holds a word asked for, cut round it, the word marked. */
function where(h, all) {
  for (const l of h.lines)
    for (const m of l.matchAll(/[\p{L}\p{N}'’.-]+/gu))
      if (all.some((w) => [m[0], ...m[0].split('-')].some((t) => bare(t).startsWith(w)))) {
        const from = m.index < 46 ? 0 : l.indexOf(' ', m.index - 40) + 1;
        return made('small', 'where', `${from ? '… ' : ''}${l.slice(from, m.index)}`, made('mark', '', m[0]), l.slice(m.index + m[0].length, m.index + 90));
      }
  return null;
}

const row = (e, beside, under, drawing) => {
  const a = link(e.id, '');
  a.append(...[drawing, made('span', '', e.name), beside && made('small', '', beside), under].filter(Boolean));
  return made('li', '', a);
};
const initial = (e) => bare(e.name.replace(/^The /, ''))[0].toUpperCase().replace(/\d/, '0–9');
let drawn = '';
/** How far down the list one was, where the page itself is scrolled (on a phone): one comes back to it there. */
let down = 0;
function drawList() {
  const what = words.value.trim();
  const now = `${what}|${volume}`;
  if (now !== drawn) {
    drawn = now;
    down = 0;
    if (what) {
      const all = found();
      const by = asked();
      listed = all.map((h) => h.e);
      const most = all.slice(0, 200);
      list.replaceChildren(
        made('p', 'count', all.length ? `${all.length} found${all.length > most.length ? `, the first ${most.length} here` : ''}` : 'Nothing by these words'),
        made('ul', '', ...most.map((h) => row(h.e, marksOf.get(h.e.id)?.[0] ?? h.e.kind, where(h, by), iconOf(h.e)))),
      );
    } else if (volume === null) {
      listed = lore.entries.filter((e) => !isEpisode(e)).sort((a, b) => a.name.replace(/^The /, '').localeCompare(b.name.replace(/^The /, ''), 'en'));
      const letters = Map.groupBy(listed, initial);
      list.replaceChildren(
        made('div', 'letters', ...[...letters.keys()].map((l) => {
          const b = made('button', '', l);
          b.type = 'button';
          b.addEventListener('click', () => at(`at-${l}`).scrollIntoView({ block: 'start' }));
          return b;
        })),
        ...[...letters].flatMap(([l, of]) => [Object.assign(made('h3', '', l), { id: `at-${l}` }), made('ul', '', ...of.map((e) => row(e, e.kind)))]),
      );
    } else {
      const { sections, holds } = lore.volumes[volume];
      listed = lore.entries.filter((e) => e.volume === volume);
      list.replaceChildren(
        ...(holds ? [made('p', 'count', holds)] : []),
        ...sections.flatMap((s, i) => {
          const all = listed.filter((e) => e.section === i);
          return all.length ? [...(s ? [made('h3', '', s)] : []), made('ul', '', ...all.map((e) => row(e, marksOf.get(e.id)?.[0] ?? (e.kind === 'world' ? '' : e.kind))))] : [];
        }),
      );
      listed.sort((a, b) => a.section - b.section);
    }
    list.scrollTop = 0;
  }
  for (const a of list.querySelectorAll('[aria-current]')) a.removeAttribute('aria-current');
  const own = read && list.querySelector(`a[href="#${CSS.escape(read.id)}"]`);
  if (own) {
    own.setAttribute('aria-current', 'true');
    if (wide.matches && byId.has(location.hash.slice(1))) own.scrollIntoView({ block: 'nearest' });
  }
  fade(list);
}

const button = (key, name, does) => {
  const b = made('button', '', icon(key));
  Object.assign(b, { type: 'button', title: name });
  b.setAttribute('aria-label', name);
  b.addEventListener('click', does);
  return b;
};
const back = () => Object.assign(button('back', 'Back', () => (history.length > 1 ? history.back() : (location.hash = ''))), { id: 'back' });
/** The one before and the one after, in the list as it stands. */
function beside(way) {
  const i = listed.indexOf(read);
  return i < 0 ? undefined : listed[i + way];
}
const turn = (way) => {
  const o = beside(way);
  if (!o) return made('span', 'turn');
  const a = link(o.id, '', 'turn');
  a.append(icon(way < 0 ? 'before' : 'after'));
  a.setAttribute('aria-label', `${way < 0 ? 'Before' : 'After'}: ${o.name}`);
  return a;
};
const listOf = (facts) => made('ul', 'facts', ...facts.map((f) => made('li', '', ...said(f))));
function drawEntry(e) {
  const [first, ...rest] = e.facts;
  const own = marksOf.get(e.id);
  const v = lore.volumes[e.volume];
  const near = ties(e);
  const drawnWeb = near.length > 2;
  const far = drawnWeb ? near.slice(8) : [];
  const onMap = near.length && !own ? link(`net/${e.id}`, '', 'onmap') : null;
  if (onMap) onMap.append(icon('net')), (onMap.title = 'On the net map'), onMap.setAttribute('aria-label', 'On the net map');
  const path = made('p', 'path', back(), link(`v${e.volume + 1}`, ''), v.sections[e.section] ? made('span', '', v.sections[e.section]) : null, turn(-1), turn(1));
  path.children[1].append(icon(v.key), v.name);
  // (A people, its world, the episode of that name: one word, several entries.)
  const same = e.same.map((id) => {
    const o = byId.get(id);
    const a = link(id, '');
    a.append(iconOf(o), o.name, made('small', '', marksOf.get(id)?.join(', ') ?? o.kind));
    return a;
  });
  entry.replaceChildren(
    path,
    made('h2', '', e.name),
    made('p', 'kind', own ? own.join(', ') : e.kind, e.also.length ? made('span', '', ` · also ${e.also.join(', ')}`) : null),
    ...(same.length ? [made('p', 'same', 'See also', ...same)] : []),
    made(
      'div',
      'both',
      made('div', 'tale', made('p', 'first', ...(first ? said(first) : [])), ...(rest.length ? [listOf(rest)] : []), ...e.more.flatMap((m) => [made('h3', '', m.name), listOf(m.facts)])),
      made('aside', '', ...(near.length ? [made('h3', '', own ? 'Who and what is in it' : 'Tied to', made('small', '', String(near.length)), onMap), drawnWeb ? web(e, near) : made('p', 'by', ...near.map((o) => link(o.id, o.name)))] : []), ...told(e)),
      ...(far.length ? [made('div', 'far', made('h3', '', 'And with'), made('p', 'by', ...far.map((o) => link(o.id, o.name))))] : []),
    ),
  );
}

/** A list fades to nothing at the end where there is more, little by little as it is scrolled. */
function fade(e) {
  const most = 2 * parseFloat(getComputedStyle(document.documentElement).fontSize);
  e.style.setProperty('--over', `${Math.min(most, e.scrollTop)}px`);
  e.style.setProperty('--under', `${Math.min(most, Math.max(0, e.scrollHeight - e.clientHeight - e.scrollTop - 1))}px`);
}

/** Where the address leads, read; nowhere where it cannot be. */
function led() {
  try {
    return decodeURIComponent(location.hash.slice(1));
  } catch {
    return '';
  }
}
function go() {
  const to = led();
  const find = /^find\/(.*\S)/.exec(to)?.[1];
  const v = /^v(\d+)$/.exec(to);
  const age = /^time(?:-(\d))?$/.exec(to);
  const map = /^net(?:\/(.+))?$/.exec(to);
  const chosen = byId.get(to);
  const door = !chosen && !age && !map && !find && to !== 'all' && !(v && lore.volumes[v[1] - 1]);
  if (v && !door) volume = v[1] - 1;
  else if (!chosen && !age && !map && !find) volume = null;
  if (find ? words.value.trim() !== find : !chosen) words.value = find ?? '';
  // (Come to by a link, what was searched for is over unless it is one of those found; then its own volume is opened beside it, all but an episode being in "Everything" too.)
  if (chosen && words.value.trim() && !listed.includes(chosen)) words.value = '';
  if (chosen && !words.value.trim() && (volume === null ? isEpisode(chosen) || !drawn : chosen.volume !== volume)) volume = chosen.volume;
  const { classList } = document.body;
  const opens = timed === null || !age;
  classList.toggle('door', door);
  classList.toggle('reads', Boolean(chosen || age || map));
  classList.toggle('timed', Boolean(age));
  classList.toggle('netted', Boolean(map));
  read = chosen ?? null;
  if (!age) timed = null;
  if (!map) netted = null;
  if (map && !netted && !ready()) {
    // (The screen has opened first; then the map is worked out.)
    entry.replaceChildren();
    setTimeout(() => (small(made('canvas')), go()), 350);
  } else if (map) {
    netted ??= net(entry, back(), button);
    netted.choose(map[1] ?? null);
  } else if (!door && !age) {
    drawList();
    if (!read && wide.matches) read = listed[0] ?? null;
    read ? (drawEntry(read), drawList()) : entry.replaceChildren();
  }
  if (age && opens) timed = times(entry, back());
  timed?.to(age[1]);
  const on = map ? 'net' : age ? 'time' : door || find ? '' : chosen && words.value.trim() ? `v${chosen.volume + 1}` : volume === null ? 'all' : `v${volume + 1}`;
  for (const a of volumes.querySelectorAll('a')) a.hash.slice(1) === on ? a.setAttribute('aria-current', 'true') : a.removeAttribute('aria-current');
  pick.value = find ? 'find' : on;
  document.title = map ? 'Net map, Stargate lore' : age ? 'Timeline, Stargate lore' : chosen ? `${chosen.name}, Stargate lore` : find ? `“${find}”, Stargate lore` : 'Stargate lore';
  if (!age) entry.scrollTop = 0;
  if (!wide.matches && !age?.[1] && !map?.[1]) scrollTo(0, door || read || age || map ? 0 : down);
  [entry, volumes, home].forEach(fade);
}

// The volumes, three times: on the door with what they hold, in a column where there is room, in a menu where there is not.
const many = (i) => lore.entries.reduce((n, e) => n + (e.volume === i), 0);
const all = [
  { to: 'time', key: 'time', name: 'Timeline', holds: 'Who was where, and how long ago', n: lore.times.reduce((n, t) => n + t.rows.length, 0) },
  { to: 'net', key: 'net', name: 'Net map', holds: 'Every entry and all that ties them together', n: '' },
  { to: 'all', key: 'all', name: 'Everything, A to Z', holds: 'Every entry but the episodes', n: lore.entries.filter((e) => !isEpisode(e)).length },
  ...lore.volumes.map((v, i) => ({ to: `v${i + 1}`, key: v.key, name: v.name, holds: v.holds, n: many(i) })),
];
const told4 = (v) => v.key.startsWith('episodes');
const groups = [['', all.slice(0, 3)], ['By subject', all.slice(3).filter((v) => !told4(v))], ['Every episode', all.filter(told4)]];
const tile = (v, holds) => {
  const a = link(v.to, '');
  a.append(icon(v.key), made('span', '', v.name), made('small', '', String(v.n)), ...(holds && v.holds ? [Object.assign(made('em', '', v.holds), { title: v.holds })] : []));
  return a;
};
// (While one searches it says so, and each volume can be chosen.)
pick.append(Object.assign(made('option', '', 'What is found'), { value: 'find', hidden: true }), Object.assign(made('option', '', 'Contents'), { value: '' }));
for (const [name, of] of groups) {
  if (name) volumes.append(made('h3', '', name));
  volumes.append(...of.map((v) => Object.assign(tile(v), { title: v.holds })));
  const options = of.map((v) => Object.assign(made('option', '', v.name), { value: v.to }));
  pick.append(...(name ? [Object.assign(made('optgroup', '', ...options), { label: name })] : options));
}
const chance = () => (location.hash = lore.entries[Math.floor(Math.random() * lore.entries.length)].id);
{
  const subjects = groups[1][1];
  const half = Math.ceil(subjects.length / 2);
  const through = Object.assign(made('button', 'through', made('b', '', lore.entries.length.toLocaleString('en')), made('span', '', 'entries'), made('small', '', 'Go through')), { type: 'button', title: 'An entry by chance' });
  through.addEventListener('click', chance);
  const ages = link('time', '', 'ages');
  ages.append(made('b', '', icon('time'), 'Timeline'), strip(), made('span', '', ...lore.times.map((t) => {
    const s = made('small', '', t.name);
    s.style.setProperty('flex', `${t.rows.length} 1 0`);
    return s;
  })));
  ages.setAttribute('aria-label', 'Timeline');
  const woven = link('net', '', 'woven');
  woven.append(made('b', '', icon('net'), 'Net map'), made('canvas'));
  woven.setAttribute('aria-label', 'Net map');
  home.append(
    made('div', 'gate', made('div', 'ring', Object.assign(made('img'), { src: '/lore/still/gate.svg', alt: '' }), through)),
    made('div', 'side', ...subjects.slice(0, half).map((v) => tile(v, true))),
    made('div', 'side', ...subjects.slice(half).map((v) => tile(v, true))),
    made('div', 'shows', tile(all[2]), ...groups[2][1].map((v) => tile(v))),
    made('div', 'maps', ages, woven),
  );
  // (Worked out once the door itself is there.)
  const weave = () => home.clientWidth && small(woven.querySelector('canvas'));
  (window.requestIdleCallback ?? setTimeout)(weave, { timeout: 1500 });
  new ResizeObserver(weave).observe(woven);
}
pick.addEventListener('change', () => (location.hash = pick.value));
at('any').addEventListener('click', chance);
// What is searched for stands in the address too, in one step however many letters it took: "back" leads to what was found, then to where one was.
let before = '';
words.addEventListener('input', () => {
  const what = words.value.trim();
  const finds = location.hash.startsWith('#find/');
  if (what && !finds) before = location.hash;
  if (what) history[finds ? 'replaceState' : 'pushState'](null, '', `#find/${encodeURIComponent(what)}`);
  else if (finds) history.replaceState(null, '', before || location.pathname + location.search);
  go();
});
words.addEventListener('keydown', (ev) => {
  const first = list.querySelector('ul a');
  if (ev.key === 'Enter' && first && words.value.trim()) location.hash = first.hash;
  if (ev.key === 'ArrowDown' && first && words.value.trim()) first.focus(), ev.preventDefault();
});
list.addEventListener('keydown', (ev) => {
  const way = { ArrowDown: 1, ArrowUp: -1 }[ev.key];
  if (!way) return;
  const links = [...list.querySelectorAll('ul a')];
  const i = links.indexOf(document.activeElement) + way;
  (i < 0 ? words : links[Math.min(i, links.length - 1)]).focus();
  ev.preventDefault();
});
addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape') help.open = false;
  if (ev.target.closest?.('input, select') || ev.altKey || ev.ctrlKey || ev.metaKey) return;
  if (ev.key === '/') words.focus(), words.select(), ev.preventDefault();
  const way = { ArrowLeft: -1, ArrowRight: 1 }[ev.key];
  const to = way && read && !timed && beside(way);
  if (to) location.hash = to.id;
});
addEventListener('click', (ev) => help.contains(ev.target) || (help.open = false));
// (A link to where one is already changes no address: it goes there all the same, to its top.)
addEventListener('click', (ev) => ev.target.closest?.('a[href^="#"]')?.getAttribute('href') === (location.hash || '#') && go());
addEventListener('scroll', () => !wide.matches && !/reads|door/.test(document.body.className) && (down = scrollY), { passive: true });
for (const e of [volumes, list, entry, home]) e.addEventListener('scroll', () => fade(e), { passive: true });
for (const e of [entry, window]) e.addEventListener('scroll', () => timed?.scrolls(), { passive: true });
addEventListener('resize', () => [volumes, list, entry, home].forEach(fade));
addEventListener('hashchange', go);
wide.addEventListener('change', go);
go();
