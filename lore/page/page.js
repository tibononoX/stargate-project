// The lore's page: every volume, its entries, and the one that is read; or what is searched for, in all of them. Where one is stands in the address, after its #: an entry's name, "v3" for a
// volume, "time" for the timeline; so the browser's own "back" works and an entry can be sent to somebody. Words are only ever written as words, never read as a page's.
const at = (id) => document.getElementById(id);
const [words, pick, volumes, list, entry, help] = ['words', 'pick', 'volumes', 'list', 'entry', 'help'].map(at);
const wide = matchMedia('(min-width: 62rem) and (min-height: 30rem)');
const lore = await (await fetch('/lore/all.json')).json();
const byId = new Map(lore.entries.map((e) => [e.id, e]));
const marksOf = new Map();
for (const [m, id] of Object.entries(lore.episodes)) marksOf.set(id, [...(marksOf.get(id) ?? []), m]);
/** Shown with nothing chosen yet, where there is room for it. */
const FIRST = 'stargate';
let volume = null;
let read = null;

function made(what, cls, ...inside) {
  const e = document.createElement(what);
  if (cls) e.className = cls;
  e.append(...inside.filter((x) => x !== null));
  return e;
}
function link(to, text, cls) {
  const a = made('a', cls, text);
  a.href = `#${to}`;
  return a;
}
const mark = (m) => {
  const id = lore.episodes[m];
  const a = link(id ?? '', m, 'mark');
  a.title = byId.get(id)?.name ?? '';
  return a;
};
const said = (parts) => parts.flatMap((p) => (typeof p === 'string' ? [p] : Array.isArray(p) ? [link(p[0], p[1])] : p.from.map(mark)));
const isEpisode = (e) => marksOf.has(e.id);

// What is searched for: accents, capitals and the many ways to write Goa'uld's stroke count for nothing.
const bare = (t) => t.normalize('NFD').replace(/[\u0300-\u036f'’.-]/g, '').toLowerCase();
const held = lore.entries.map((e) => ({
  e,
  name: bare(e.name),
  also: [...e.also, ...(marksOf.get(e.id) ?? [])].map(bare),
  all: bare(e.facts.map((f) => f.map((p) => (typeof p === 'string' ? p : Array.isArray(p) ? p[1] : ' ')).join('')).join(' ')),
}));
function found(what) {
  const all = bare(what).split(/\s+/).filter(Boolean);
  const whole = all.join(' ');
  const rank = (h) => {
    if (h.name === whole || h.also.includes(whole)) return 0;
    if (h.name.replace(/^the /, '').startsWith(whole)) return 1;
    if (all.every((w) => ` ${h.name}`.includes(` ${w}`))) return 2;
    if (h.also.some((a) => a.includes(whole)) || h.name.includes(whole)) return 3;
    return all.every((w) => h.all.includes(w) || h.name.includes(w) || h.also.some((a) => a.includes(w))) ? 4 : 9;
  };
  return held.map((h) => [rank(h), h.e]).filter(([r]) => r < 9).sort((a, b) => a[0] - b[0]).map(([, e]) => e);
}

const row = (e, beside) => {
  const a = link(e.id, e.name);
  if (beside) a.append(made('small', '', beside));
  if (e === read) a.setAttribute('aria-current', 'true');
  return made('li', '', a);
};
let drawn = '';
function drawList() {
  const what = words.value.trim();
  const now = `${what}|${volume}`;
  if (now !== drawn) {
    drawn = now;
    if (what) {
      const all = found(what);
      list.replaceChildren(all.length ? made('ul', '', ...all.map((e) => row(e, marksOf.get(e.id)?.[0] ?? e.kind))) : made('p', 'none', 'Nothing by these words'));
    } else if (volume === null) {
      const all = lore.entries.filter((e) => !isEpisode(e)).sort((a, b) => a.name.replace(/^The /, '').localeCompare(b.name.replace(/^The /, ''), 'en'));
      list.replaceChildren(made('ul', '', ...all.map((e) => row(e, e.kind))));
    } else {
      const { sections } = lore.volumes[volume];
      list.replaceChildren(
        ...sections.flatMap((s, i) => {
          const all = lore.entries.filter((e) => e.volume === volume && e.section === i);
          return all.length ? [...(s ? [made('h3', '', s)] : []), made('ul', '', ...all.map((e) => row(e, marksOf.get(e.id)?.[0] ?? (e.kind === 'world' ? '' : e.kind))))] : [];
        }),
      );
    }
    list.scrollTop = 0;
  }
  for (const a of list.querySelectorAll('[aria-current]')) a.removeAttribute('aria-current');
  const own = read && list.querySelector(`a[href="#${CSS.escape(read.id)}"]`);
  if (own) {
    own.setAttribute('aria-current', 'true');
    if (wide.matches && location.hash) own.scrollIntoView({ block: 'nearest' });
  }
  fade(list);
}

const back = () => {
  const b = made('button', '', 'Back');
  const icon = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const line = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  icon.setAttribute('viewBox', '0 0 24 24');
  line.setAttribute('d', 'M20 12H4M11 5l-7 7 7 7');
  icon.append(line);
  b.replaceChildren(icon);
  Object.assign(b, { id: 'back', type: 'button', title: 'Back' });
  b.setAttribute('aria-label', 'Back');
  b.addEventListener('click', () => (history.length > 1 ? history.back() : (location.hash = '')));
  return b;
};
function drawEntry(e) {
  const [first, ...more] = e.facts;
  const own = marksOf.get(e.id);
  const by = e.by.map((id) => byId.get(id));
  const [episodes, others] = [by.filter(isEpisode), by.filter((o) => !isEpisode(o))];
  const where = lore.volumes[e.volume];
  const kind = made('p', 'kind', own ? own.join(', ') : e.kind, e.also.length ? made('span', '', ` · also ${e.also.join(', ')}`) : null);
  entry.replaceChildren(
    back(),
    made('h2', '', e.name),
    kind,
    made('p', 'first', ...(first ? said(first) : [])),
    ...(more.length ? [made('ul', 'facts', ...more.map((f) => made('li', '', ...said(f))))] : []),
    ...(others.length ? [made('h3', '', own ? 'What rests on it' : 'Also spoken of in'), made('p', 'by', ...others.map((o) => link(o.id, o.name)))] : []),
    ...(episodes.length ? [made('h3', '', 'Episodes that name it'), made('p', 'by', ...episodes.map((o) => link(o.id, o.name)))] : []),
    made('h3', '', 'In the volume'),
    made('p', 'by', link(`v${e.volume + 1}`, where.name)),
  );
}
function drawTimes() {
  entry.replaceChildren(back(), made('h2', '', 'Timeline'), ...lore.times.flatMap((t) => [made('h3', '', t.name), made('ul', 'times', ...t.rows.map((r) => made('li', '', made('b', '', r.when), made('span', '', ...said(r.what)))))]));
}

/** A list fades to nothing at the end where there is more, little by little as it is scrolled. */
function fade(e) {
  const most = 2 * parseFloat(getComputedStyle(document.documentElement).fontSize);
  e.style.setProperty('--over', `${Math.min(most, e.scrollTop)}px`);
  e.style.setProperty('--under', `${Math.min(most, Math.max(0, e.scrollHeight - e.clientHeight - e.scrollTop - 1))}px`);
}

function go() {
  const to = decodeURIComponent(location.hash.slice(1));
  const v = /^v(\d+)$/.exec(to);
  const time = to === 'time';
  const chosen = byId.get(to);
  if (v && lore.volumes[v[1] - 1]) volume = v[1] - 1;
  else if (!to) volume = null;
  if (v || !to) words.value = '';
  // (Come to by a link, what was searched for is over unless it is one of those found; then its own volume is opened beside it, all but an episode being in "Everything" too.)
  if (chosen && words.value.trim() && !found(words.value).includes(chosen)) words.value = '';
  if (chosen && !words.value.trim() && (volume === null ? isEpisode(chosen) : chosen.volume !== volume)) volume = chosen.volume;
  read = time ? null : (chosen ?? (wide.matches ? (volume === null ? byId.get(FIRST) : lore.entries.find((e) => e.volume === volume)) : null));
  document.body.classList.toggle('reads', Boolean(chosen || time));
  document.body.classList.toggle('timed', time);
  if (time) drawTimes();
  else if (read) drawEntry(read);
  const on = time ? 'time' : volume === null ? '' : `v${volume + 1}`;
  for (const a of volumes.querySelectorAll('a')) a.hash.slice(1) === on ? a.setAttribute('aria-current', 'true') : a.removeAttribute('aria-current');
  pick.value = on;
  document.title = time ? 'Timeline, Stargate lore' : chosen ? `${chosen.name}, Stargate lore` : 'Stargate lore';
  drawList();
  entry.scrollTop = 0;
  if (!wide.matches) scrollTo(0, 0);
  fade(entry);
  fade(volumes);
}

// The volumes, twice: a column where there is room, a menu where there is not.
const all = [['', 'Everything, A to Z', ''], ['time', 'Timeline', ''], ...lore.volumes.map((v, i) => [`v${i + 1}`, v.name, v.holds])];
const groups = [['', all.filter(([, n]) => !/^SG-1, |^Atlantis$|^Universe/.test(n))], ['Every episode', all.filter(([, n]) => /^SG-1, |^Atlantis$|^Universe/.test(n))]];
for (const [name, of] of groups) {
  if (name) volumes.append(made('h3', '', name));
  for (const [to, n, holds] of of) {
    const a = link(to, n);
    a.title = holds;
    volumes.append(a);
  }
  const options = of.map(([to, n]) => Object.assign(made('option', '', n), { value: to }));
  if (name) {
    const g = made('optgroup', '', ...options);
    g.label = name;
    pick.append(g);
  } else pick.append(...options);
}
pick.addEventListener('change', () => (location.hash = pick.value));
at('any').addEventListener('click', () => (location.hash = lore.entries[Math.floor(Math.random() * lore.entries.length)].id));
words.addEventListener('input', () => {
  document.body.classList.remove('reads', 'timed');
  drawList();
});
words.addEventListener('keydown', (ev) => {
  const first = list.querySelector('a');
  if (ev.key === 'Enter' && first && words.value.trim()) location.hash = first.hash;
  if (ev.key === 'ArrowDown' && first) first.focus(), ev.preventDefault();
});
list.addEventListener('keydown', (ev) => {
  const way = { ArrowDown: 1, ArrowUp: -1 }[ev.key];
  if (!way) return;
  const links = [...list.querySelectorAll('a')];
  const i = links.indexOf(document.activeElement) + way;
  (i < 0 ? words : links[Math.min(i, links.length - 1)]).focus();
  ev.preventDefault();
});
addEventListener('keydown', (ev) => {
  if (ev.key === '/' && document.activeElement !== words) words.focus(), words.select(), ev.preventDefault();
  if (ev.key === 'Escape') help.open = false;
});
addEventListener('click', (ev) => help.contains(ev.target) || (help.open = false));
for (const e of [volumes, list, entry]) e.addEventListener('scroll', () => fade(e), { passive: true });
addEventListener('resize', () => [volumes, list, entry].forEach(fade));
addEventListener('hashchange', go);
wide.addEventListener('change', go);
go();
