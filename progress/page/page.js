// The friends' page: the cards of what came into the game, asked for again every minute while it is looked at. On a phone the days go down from the newest; where there is
// room they go from left to right, now at the right, as in the owner's overview. Words are only ever written as words, never read as a page's.
const EVERY = 60_000;
const wide = matchMedia('(min-width: 900px) and (min-height: 560px)');
const at = (id) => document.getElementById(id);
const [line, last, area, large, film] = ['line', 'last', 'area', 'large', 'film'].map(at);
let list = null;
let tag = '';
let drawn = '';

function made(what, words, cls) {
  const e = document.createElement(what);
  if (words) e.textContent = words;
  if (cls) e.className = cls;
  return e;
}
const day = (t) => new Date(t).toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' });
const hour = (t) => new Date(t).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
const small = (words) => words.replace(/^(To|Yes)/, (w) => w.toLowerCase());
const told = (t) => (day(t) === day(Date.now()) ? 'Today' : day(t) === day(Date.now() - 86_400_000) ? 'Yesterday' : day(t));

/** Whether it is in the release everybody has: nothing is said while none is known. */
const stands = (live) => made('i', live ? 'Live' : 'To come', live ? 'live' : 'come');

function card(c) {
  const e = made('article');
  const [first] = c.pictures;
  if (first) {
    const b = made('button', '', 'shows');
    b.type = 'button';
    b.setAttribute('aria-label', `Pictures: ${c.names.join(', ')}`);
    // (A strip is no line, a tower no wall.)
    b.style.aspectRatio = String(Math.min(4.2, Math.max(1.5, first.size[0] / first.size[1])));
    const img = made('img');
    Object.assign(img, { loading: 'lazy', decoding: 'async', alt: '', src: `/progress/p/${first.small}` });
    b.append(img);
    if (c.pictures.length > 1) b.append(made('span', `+${c.pictures.length - 1}`, 'more'));
    b.addEventListener('click', () => open(c));
    e.append(b);
  }
  const tells = made('div', '', 'tells');
  const top = made('div');
  const when = made('time', hour(c.at));
  when.dateTime = new Date(c.at).toISOString();
  top.append(made('span', c.area || 'The game'), ...(list.live ? [stands(c.live)] : []), when);
  tells.append(top, ...c.names.map((n) => made('h3', n)));
  if (c.says) tells.append(made('p', c.says));
  e.append(tells);
  return e;
}

function draw() {
  const picked = list.areas.includes(area.value) ? area.value : '';
  const all = list.cards.filter((c) => !picked || c.area === picked);
  const ended = line.scrollWidth - line.clientWidth - line.scrollLeft < 4;
  const [first, stood, down] = [!line.childElementCount, line.scrollWidth - line.scrollLeft, scrollY];
  drawn = day(Date.now());
  line.replaceChildren();
  if (!all.length) line.append(made('p', 'Nothing yet.', 'none'));
  const days = [];
  // (The newest first, as they are told; from left to right, the oldest.)
  for (const c of wide.matches ? all.toReversed() : all) {
    // (A release ends in the middle of a day: that one is told on both sides of it.)
    const version = c.version ?? '';
    if (days.at(-1)?.name !== day(c.at) || days.at(-1).live !== c.live || days.at(-1).version !== version) days.push({ name: day(c.at), at: c.at, live: c.live, version, cards: [] });
    days.at(-1).cards.push(c);
  }
  // Where it ends: after the last that is live, from left to right; over it on a phone, where all of it is to come at the foot.
  const after = days.findIndex((d) => d.live !== wide.matches);
  const ends = made('div', '', 'ends');
  if (list.live) {
    const [now] = list.live.all ?? [];
    const build = `${now ? `${now.version}, ` : ''}${small(told(list.live.at))}`;
    ends.append(made('b', wide.matches ? `Live: ${build}` : after < 0 ? `Live: ${build}. All of the above is to come` : `Live from here down: ${build}`));
  }
  // (One before it: its number where it ends, the same way.)
  const older = (version) => {
    const e = made('div', '', 'ends older');
    const out = list.live.all?.find((v) => v.version === version);
    e.append(made('b', out ? `${version}, ${small(told(out.at))}` : version));
    return e;
  };
  days.forEach((d, k) => {
    if (list.live && k === after) line.append(ends);
    else if (list.live && k && d.version !== days[k - 1].version) line.append(older(wide.matches ? days[k - 1].version : d.version));
    const e = made('section', '', 'day');
    const head = made('h2');
    head.append(made('b', told(d.at)), made('span', `${d.cards.length} new`));
    e.append(head);
    line.append(e);
    if (!wide.matches) return e.append(...d.cards.map(card));
    // One under the other while there is room, then a column more.
    const columns = made('div', '', 'columns');
    e.append(columns);
    let column = null;
    for (const c of d.cards) {
      const one = card(c);
      if (!column) columns.append((column = made('div', '', 'column')));
      column.append(one);
      if (column.childElementCount > 1 && column.offsetHeight > columns.clientHeight) {
        columns.append((column = made('div', '', 'column')));
        column.append(one);
      }
    }
  });
  if (list.live && after < 0 && all.length) line.append(ends);
  // (Now, or left where it is being read.)
  if (wide.matches) line.scrollLeft = first || ended ? line.scrollWidth : line.scrollWidth - stood;
  else if (!first) scrollTo(0, down);
}

function news() {
  const newest = list.cards[0];
  last.textContent = newest ? `Last news: ${told(newest.at)}, ${hour(newest.at)}` : '';
  const [come, live] = [false, true].map((l) => list.cards.filter((c) => c.live === l).length);
  at('state').hidden = !list.live;
  at('come').textContent = `${come} to come`;
  at('live').textContent = `${live} live`;
  at('build').textContent = list.live ? `Live: ${list.live.all?.[0] ? `${list.live.all[0].version}, ` : ''}${small(told(list.live.at))}, ${hour(list.live.at)}${list.live.next ? '. A newer one is on its way.' : ''}` : '';
  const was = area.value;
  area.replaceChildren(new Option('Every part of the game', ''), ...list.areas.map((a) => new Option(`${a}, ${list.cards.filter((c) => c.area === a).length}`, a)));
  area.value = list.areas.includes(was) ? was : '';
  at('pick').hidden = list.areas.length < 2;
}

async function look() {
  if (document.hidden) return;
  try {
    const r = await fetch('/progress/list.json', { cache: 'no-cache' });
    if (!r.ok) throw new Error(String(r.status));
    // (The same list, but for "Today", which is another day's once midnight is past.)
    if (list && r.headers.get('ETag') === tag && drawn === day(Date.now())) return;
    tag = r.headers.get('ETag');
    list = await r.json();
    news();
    draw();
  } catch {
    // (What is there stays, and it is asked again.)
    if (!list) last.textContent = 'Nothing could be read: trying again soon.';
  }
}

// One card's pictures, as large as the screen: swiped, or by the arrows; the phone's own way back shuts them.
function open(c) {
  film.replaceChildren(
    ...c.pictures.map((p) => {
      const img = made('img');
      Object.assign(img, { alt: c.names.join(', '), decoding: 'async', loading: 'lazy', width: p.size[0], height: p.size[1], src: `/progress/p/${p.large}` });
      return img;
    }),
  );
  at('words').textContent = c.names.join(', ');
  large.showModal();
  film.scrollLeft = 0;
  ends();
  history.pushState({ large: true }, '');
}
const step = (way) => film.scrollBy({ left: way * film.clientWidth, behavior: 'smooth' });
function ends() {
  at('before').hidden = film.scrollLeft < 8;
  at('after').hidden = film.scrollLeft > (film.childElementCount - 1) * film.clientWidth - 8;
}
const shut = () => (history.state?.large ? history.back() : large.close());
film.addEventListener('scroll', ends);
film.addEventListener('click', (e) => e.target === film && shut());
at('shut').addEventListener('click', shut);
at('before').addEventListener('click', () => step(-1));
at('after').addEventListener('click', () => step(1));
large.addEventListener('cancel', (e) => {
  e.preventDefault();
  shut();
});
large.addEventListener('keydown', (e) => {
  const way = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
  if (!way) return;
  e.preventDefault();
  step(way);
});
addEventListener('popstate', () => large.open && large.close());

line.addEventListener(
  'wheel',
  (e) => {
    if (!wide.matches || e.ctrlKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
    e.preventDefault();
    line.scrollLeft += e.deltaY * (e.deltaMode === 1 ? 32 : 1);
  },
  { passive: false },
);
// The newest to come, or the newest that is live.
for (const which of ['come', 'live']) {
  at(which).addEventListener('click', () => {
    const [ends, still] = [line.querySelector('.ends'), matchMedia('(prefers-reduced-motion: reduce)').matches];
    const behavior = still ? 'auto' : 'smooth';
    if (!wide.matches) return which === 'come' ? scrollTo({ top: 0, behavior }) : ends?.scrollIntoView({ behavior });
    line.scrollTo({ left: which === 'come' || !ends ? line.scrollWidth : ends.offsetLeft - line.clientWidth + 60, behavior });
  });
}
area.addEventListener('change', () => {
  line.replaceChildren();
  draw();
  if (!wide.matches) scrollTo(0, 0);
});
let size = '';
let soon = 0;
addEventListener('resize', () => {
  clearTimeout(soon);
  // (A phone's bars come and go as it is scrolled: only what changes the cards' places draws them again.)
  soon = setTimeout(() => {
    const now = wide.matches ? `${innerHeight}` : 'one column';
    if (list && now !== size) draw();
    size = now;
  }, 150);
});
size = wide.matches ? `${innerHeight}` : 'one column';
document.addEventListener('visibilitychange', look);
setInterval(look, EVERY);
// (The letters first: the columns are made by how high they are.)
Promise.allSettled([500, 600].map((w) => document.fonts.load(`${w} 1rem Chakra`))).then(look);
