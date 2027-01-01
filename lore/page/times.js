// The timeline, drawn: a line for each people, which leaves another's where it came out of it, meets the others at what they lived together, and stops where they ended. Time goes down. An event is as
// far from the next as its words need, never to scale: where much time goes by, the lines are broken and it is said.
import { lore, made, said, svg } from './make.js';

/** What goes by between two dated events, as far as the dates are sure: in words, or nothing where it is little. */
function goesBy(years) {
  for (const [from, words] of [
    [1e7, 'Tens of millions of years'],
    [1e6, 'Millions of years'],
    [1e5, 'Hundreds of thousands of years'],
    [1e4, 'Tens of thousands of years'],
    [2e3, 'Thousands of years'],
    [900, 'A thousand years'],
    [300, 'Centuries'],
  ])
    if (years >= from) return words;
  return '';
}

/** One line's path, from `a` down to `b`, in pieces: whole, or broken where much time goes by. */
function pieces(a, b, gaps) {
  const all = [];
  let y = a;
  for (const [from, to] of gaps) {
    if (to <= a || from >= b) continue;
    all.push([y, Math.max(y, from), false], [Math.max(y, from), Math.min(b, to), true]);
    y = Math.min(b, to);
  }
  all.push([y, b, false]);
  return all.filter(([p, q]) => q > p);
}

/** A line's colour, on what is drawn of it. */
const own = (l, e) => (e.style.setProperty('--own', lore.lines[l].colour), e);
document.documentElement.style.setProperty('--lines', lore.lines.length);

const flat = lore.times.flatMap((t, era) => t.rows.map((r) => ({ ...r, era })));

/** The whole of it on one line from left to right, for the page one comes in by. */
export function strip() {
  const [w, h] = [1000, 150];
  const [x, y] = [(i) => 12 + (i * (w - 24)) / (flat.length - 1), (l) => 12 + (l * (h - 24)) / (lore.lines.length - 1)];
  const out = svg('svg', { viewBox: `0 0 ${w} ${h}`, class: 'strip', preserveAspectRatio: 'none', 'aria-hidden': 'true' });
  lore.lines.forEach((_, l) => {
    const first = flat.findIndex((r) => r.on.includes(l));
    const end = flat.findIndex((r) => r.ends.includes(l));
    const from = flat[first].out.find(([n]) => n === l)?.[1];
    const a = from === undefined ? `M${x(first)} ${y(l)}` : `M${x(first) - 14} ${y(from)}C${x(first) - 4} ${y(from)} ${x(first) - 8} ${y(l)} ${x(first) + 4} ${y(l)}`;
    out.append(own(l, svg('path', { d: `${a}H${end < 0 ? w : x(end)}` })));
  });
  flat.forEach((r, i) => {
    if (r.on.length > 1) out.append(svg('path', { class: 'meets', d: `M${x(i)} ${y(Math.min(...r.on))}V${y(Math.max(...r.on))}` }));
  });
  return out;
}

export function times(into, back) {
  let only = null;
  const eras = made('nav', 'eras', ...lore.times.map((t, i) => Object.assign(made('a', '', t.name), { href: `#time-${i + 1}` })));
  eras.setAttribute('aria-label', 'Ages');
  const heads = made(
    'div',
    'heads',
    ...lore.lines.map((l, i) => {
      const b = own(i, made('button', '', made('span', '', l.name)));
      b.type = 'button';
      b.title = `${l.name} alone`;
      b.setAttribute('aria-pressed', 'false');
      b.addEventListener('click', () => pick(i));
      return b;
    }),
  );
  const drawing = svg('svg', { class: 'lines', 'aria-hidden': 'true' });
  const rows = [];
  const flow = made('ol', 'flow');
  flow.append(made('li', 'drawing', drawing));
  let last = null;
  flat.forEach((r, i) => {
    const gone = last !== null && r.ago !== null ? goesBy(last - r.ago) : '';
    if (gone) flow.append(made('li', 'gone', made('span', '', gone)));
    if (r.ago !== null) last = r.ago;
    if (r.era !== flat[i - 1]?.era) flow.append(Object.assign(made('li', 'era', made('h3', '', lore.times[r.era].name)), { id: `era-${r.era + 1}` }));
    const row = made('li', 'event', made('b', 'when', r.when), made('div', 'told', made('h4', '', r.title), made('p', '', ...said(r.what))));
    row.tabIndex = 0;
    row.addEventListener('pointerenter', () => over(i));
    row.addEventListener('focus', () => over(i));
    rows.push(row);
    flow.append(row);
  });
  into.replaceChildren(back, made('h2', '', 'Timeline'), made('div', 'bar', eras, heads), flow);

  const marks = [];
  function over(i) {
    marks.forEach((m, k) => m.classList.toggle('on', k === i));
  }
  function pick(i) {
    only = only === i ? null : i;
    flow.classList.toggle('only', only !== null);
    [...heads.children].forEach((b, k) => b.setAttribute('aria-pressed', String(k === only)));
    flat.forEach((r, k) => rows[k].classList.toggle('off', only !== null && !r.on.includes(only)));
    draw();
    if (only !== null) rows.find((r) => !r.classList.contains('off'))?.scrollIntoView({ block: 'center' });
  }
  function draw() {
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const lane = heads.clientWidth / lore.lines.length;
    const [wide, tall] = [heads.clientWidth, flow.clientHeight];
    const x = (l) => (l + 0.5) * lane;
    const y = rows.map((r) => r.offsetTop + 1.25 * rem);
    const gaps = [...flow.querySelectorAll('.gone')].map((g) => [g.offsetTop, g.offsetTop + g.offsetHeight]);
    for (const [k, v] of Object.entries({ viewBox: `0 0 ${wide} ${tall}`, width: wide, height: tall })) drawing.setAttribute(k, v);
    drawing.replaceChildren();
    marks.length = 0;
    const off = (l) => (only !== null && only !== l ? ' off' : '');
    const line = (l, cls, d) => drawing.append(own(l, svg('path', { class: `${cls}${off(l)}`, d })));
    lore.lines.forEach((_, l) => {
      const first = flat.findIndex((r) => r.on.includes(l));
      const end = flat.findIndex((r) => r.ends.includes(l));
      const from = flat[first].out.find(([n]) => n === l)?.[1];
      const to = end < 0 ? tall : y[end];
      if (from !== undefined) line(l, '', `M${x(from)} ${y[first]}C${x(from)} ${y[first] + 1.6 * rem} ${x(l)} ${y[first] + 0.6 * rem} ${x(l)} ${y[first] + 2.4 * rem}`);
      for (const [a, b, broken] of pieces(from === undefined ? y[first] : y[first] + 2.4 * rem, to, gaps))
        line(l, broken ? 'broken' : '', `M${x(l)} ${a}V${b}`);
      if (end >= 0) line(l, 'end', `M${x(l) - 0.5 * rem} ${to + 0.75 * rem}h${rem}M${x(l)} ${to}v${0.75 * rem}`);
    });
    flat.forEach((r, i) => {
      // (A line that comes out of another here has its own first point where it leaves it.)
      const at = r.on.map((l) => r.out.find(([n]) => n === l)?.[1] ?? l);
      const g = svg('g', { class: `meet${only !== null && !r.on.includes(only) ? ' off' : ''}` });
      if (new Set(at).size > 1) g.append(svg('path', { class: 'meets', d: `M${x(Math.min(...at))} ${y[i]}H${x(Math.max(...at))}` }));
      // (And to the words, a thread so thin that it is only followed when looked for.)
      g.append(svg('path', { class: 'thread', d: `M${x(Math.max(...at))} ${y[i]}H${wide}` }));
      for (const l of new Set(at)) g.append(own(l, svg('circle', { cx: x(l), cy: y[i], r: 0.42 * rem })));
      marks.push(g);
      drawing.append(g);
    });
  }
  /** The age one is in, in the bar. */
  const scrolls = () => {
    const from = heads.getBoundingClientRect().bottom + 40;
    const now = flat[rows.findIndex((r) => r.getBoundingClientRect().bottom > from)]?.era ?? 0;
    [...eras.children].forEach((a, i) => (i === now ? a.setAttribute('aria-current', 'true') : a.removeAttribute('aria-current')));
  };
  flow.addEventListener('keydown', (ev) => {
    const way = { ArrowDown: 1, ArrowUp: -1 }[ev.key];
    const i = rows.indexOf(document.activeElement);
    if (!way || i < 0) return;
    rows[Math.max(0, Math.min(rows.length - 1, i + way))].focus();
    ev.preventDefault();
  });
  new ResizeObserver(() => flow.isConnected && draw()).observe(flow);
  draw();
  return {
    scrolls,
    /** To one of its ages, or to its beginning; whoever stands alone still does. */
    to: (era) => {
      era ? document.getElementById(`era-${era}`)?.scrollIntoView({ block: 'start' }) : into.scrollTo(0, 0);
      scrolls();
    },
  };
}
