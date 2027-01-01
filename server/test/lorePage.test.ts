// The lore's page, /lore, and the docs' pages it is read from (docs/LORE.md): their one shape is held here, for the game will read them too.
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import request from 'supertest';
import { describe, expect, it } from 'vitest';
import { ago, loreOf, marks, readLore, shortNames, type Lore, type Part } from '../src/lore.js';
import { testApp } from './helpers.js';

const words = (f: Part[]) => f.map((p) => (typeof p === 'string' ? p : Array.isArray(p) ? p[1] : '')).join('');
const from = (f: Part[]) => f.flatMap((p) => (typeof p === 'object' && !Array.isArray(p) ? p.from : []));

describe('a line of the lore', () => {
  const lore = readLore(
    [
      {
        name: '01.md',
        text: '# The gods\n\n## Lords\n\n- **Ra** *(lord; Egypt; also Re)*: Ruled Earth (1.01). He fell (on Abydos) to our own (Film 1994, 1.01), at last. Nobody wept.\n  - *His end*: He fell by Jack Oak (1.02). Nobody came.\n- **The city** *(place)*: Of Ra (1.01).\n- **Oak, the tale** *(tale)*: Told (1.02).\n- **Seens** *(people)*: They see (1.02).\n- **Seen** *(tongue)*: A Seen word (1.02).\n- **Jack Oak** *(colonel)*: Killed Re, in the city (1.01).',
      },
      { name: '13.md', text: '# Every episode\n\n- **Children** *(1.01, 1.02)*: Ra is dead; the city too.\n- **Stargate** *(Film 1994)*: The Earth.' },
    ],
    '## Old\n\n| When | Who | What | From |\n|---|---|---|---|\n| 5,000 years ago | Goa\'uld (end), Jaffa (from Goa\'uld) | **The end.** Ra goes | 1.01, [V] |\n\n## Sources\n\n| The video | The show |\n|---|---|\n| a | b |',
    [{ name: 'Worlds', text: '## Milky Way (1)\n\n| Name | Address | PoO | Glyphs | Biome | Flags | Notes |\n|---|---|---|---|---|---|---|\n| [Abydos](https://x.y/A_(b)) | `aGOfLd` | 1 | 27-07 | desert |  | † Sand, and Ra. Same address as another. |\n\n## Other addresses\n\n| Name | Code | a | b | c | d | Notes |\n|---|---|---|---|---|---|---|\n| Far | 27-07 | | | | | 27-07 another |' }],
  );
  const of = (id: string) => lore.entries.find((e) => e.id === id)!;

  it('is cut into facts, each with its episodes', () => {
    const ra = of('ra');
    expect([ra.name, ra.kind, ra.also]).toEqual(['Ra', 'lord, Egypt', ['Re']]);
    expect(ra.facts.map(words)).toEqual(['Ruled Earth.', 'He fell (on Abydos) to our own, at last. Nobody wept.']);
    expect(ra.facts.map(from)).toEqual([['1.01'], ['Film 1994', '1.01']]);
  });
  it('tells more of it, subject by subject', () => {
    expect(of('ra').more).toEqual([{ name: 'His end', facts: [['He fell by ', ['jack-oak', 'Jack Oak'], '.', { from: ['1.02'] }], ['Nobody came.']] }]);
  });
  it('leads to what it names, and is known by it; a plain word in its own volume alone', () => {
    expect(of('jack-oak').facts[0]).toEqual(['Killed ', ['ra', 'Re'], ', in ', ['the-city', 'the city'], '.', { from: ['1.01'] }]);
    expect(of('1-01').facts[0]).toEqual([['ra', 'Ra'], ' is dead; the city too.']);
    expect(of('ra').by).toEqual(['the-city', 'jack-oak', '1-01', 'abydos']);
    expect(of('1-01').by).toEqual(['ra', 'the-city', 'oak-the-tale', 'seens', 'seen', 'jack-oak']);
    expect(of('jack-oak').by).toEqual(['ra']);
    expect(lore.episodes).toEqual({ '1.01': '1-01', '1.02': '1-01', 'Film 1994': 'film-1994' });
  });
  it('gives a word two may have to the one of that very name, and a tongue\'s to who speaks it', () => {
    expect(of('seen').facts[0]).toEqual(['A ', ['seens', 'Seen'], ' word.', { from: ['1.02'] }]);
  });
  it('gives no address of a world, and no word of our sources', () => {
    expect(of('abydos').facts.map(words)).toEqual(['Sand, and Ra.']);
    expect(JSON.stringify(lore)).not.toMatch(/aGOfLd|27-07|another/);
    expect(lore.times).toEqual([
      { name: 'Old', rows: [{ when: '5,000 years ago', ago: 5000, title: 'The end', on: [3, 4], ends: [3], out: [[4, 3]], what: [['ra', 'Ra'], ' goes', { from: ['1.01'] }] }] },
    ]);
  });
  it('knows how long ago a date is, where a number is told', () => {
    const all = ['50 to 30 million years ago', '5 to 10 million years ago', 'About a million years ago', 'Hundreds of thousands of years ago', '10,100 years ago', '800 to 100 years ago', '1997', '2011', 'Not dated', 'In that war'];
    expect(all.map(ago)).toEqual([50e6, 5e6, 1e6, 3e5, 10100, 800, 14, 0, null, null]);
  });
  it('has its marks read one after the other, a bare number being of the series before it', () => {
    expect(marks('Atl 1.01, 1.15, Uni 2.01, Ark')).toEqual(['Atl 1.01', 'Atl 1.15', 'Uni 2.01', 'Ark']);
    expect(marks('1.01, or so')).toEqual([]);
  });
});

it('has its volumes named by the index, however its lines end', () => {
  const index = ['[no](lore/17.md)', '', '| 1 | [The gods](lore/01.md) | Lords |', '| 13 | In a line: [A](lore/13.md), [B](lore/14.md) | |'];
  for (const end of ['\n', '\r\n'])
    expect([...shortNames(index.join(end))]).toEqual([
      ['01.md', { short: 'The gods', holds: 'Lords' }],
      ['13.md', { short: 'A', holds: '' }],
      ['14.md', { short: 'B', holds: '' }],
    ]);
});

describe('our lore', () => {
  const lore = loreOf() as Lore;
  const docs = (f: string) => readFileSync(fileURLToPath(new URL(`../../docs/${f}`, import.meta.url)), 'utf8');

  it('has every line of its volumes read, each in the one shape', () => {
    const index = docs('LORE.md');
    const files = [...shortNames(index).keys()];
    // (Each page of the folder is in the index, and none twice; a long volume is two pages of one name.)
    expect([...files].sort()).toEqual(readdirSync(new URL('../../docs/lore', import.meta.url)).filter((f) => f.endsWith('.md')).sort());
    expect(new Set(lore.volumes.map((v) => v.name)).size).toBe(lore.volumes.length);
    const lines = files.flatMap((f) => docs(`lore/${f}`).split(/\r?\n/).filter((l) => /^\s*[-*] /.test(l)));
    const own = lore.entries.filter((e) => lore.volumes[e.volume]!.key !== 'worlds');
    expect(own.length + own.reduce((n, e) => n + e.more.length, 0)).toBe(lines.length);
    expect(own.flatMap((e) => e.more).filter((m) => !m.facts.length || m.name.length > 40).map((m) => m.name)).toEqual([]);
    expect(lore.entries.filter((e) => !e.facts.length || !e.kind).map((e) => e.name)).toEqual([]);
    // (Each fact in words, with no mark left among them, nor our sign for a doubt.)
    const facts = lore.entries.flatMap((e) => [...e.facts, ...e.more.flatMap((m) => m.facts)].map(words));
    expect(facts.filter((f) => !/\p{L}{2}/u.test(f) || /†|\((Atl |Uni )?\d+\.\d\d/.test(f))).toEqual([]);
    expect(lore.volumes.filter((v) => v.key.startsWith('episodes')).map((v) => v.name)).toEqual(['SG-1', 'Atlantis', 'Universe']);
  });
  it('names a thing once in the volumes, the one of what is not sure left out', () => {
    const names = lore.entries.filter((e) => e.volume < 12).map((e) => e.name.toLowerCase());
    expect(names.filter((n, i) => names.indexOf(n) !== i)).toEqual([]);
    expect(lore.entries.filter((e) => /-2$/.test(e.id)).map((e) => e.name)).toEqual([]);
  });
  it('rests on episodes it knows: 214 of SG-1, 100 of Atlantis, 40 of Universe, three films', () => {
    const all = Object.keys(lore.episodes);
    const many = (r: RegExp) => all.filter((m) => r.test(m)).length;
    expect([many(/^\d/), many(/^Atl/), many(/^Uni/), many(/^[FAC][^t]/)]).toEqual([214, 100, 40, 3]);
    const said = [...lore.entries.flatMap((e) => [...e.facts, ...e.more.flatMap((m) => m.facts)]), ...lore.times.flatMap((t) => t.rows.map((r) => r.what))].flatMap(from);
    expect([...new Set(said)].filter((m) => !lore.episodes[m])).toEqual([]);
  });
  it('has a timeline that can be drawn: each event titled, on lines there are, in the order of time, no line begun twice or gone on after its end', () => {
    expect(lore.lines.filter((l) => !lore.entries.some((e) => e.id === l.id))).toEqual([]);
    const all = lore.times.flatMap((t) => t.rows);
    expect(all.length).toBeGreaterThan(45);
    expect(all.filter((r) => !r.title || !r.on.length || r.on.includes(-1) || !r.what.length).map((r) => r.when)).toEqual([]);
    const dates = all.flatMap((r) => r.ago ?? []);
    expect(dates).toEqual([...dates].sort((a, b) => b - a));
    lore.lines.forEach((l, i) => {
      const at = all.flatMap((r, k) => (r.on.includes(i) ? [k] : []));
      expect(at.length, l.name).toBeGreaterThan(1);
      const end = all.findIndex((r) => r.ends.includes(i));
      if (end >= 0) expect(end, l.name).toBe(at.at(-1));
      for (const [k, r] of all.entries()) if (r.out.some(([n]) => n === i)) expect(k, l.name).toBe(at[0]);
    });
  });
  it('tells no gate address', () => {
    expect(JSON.stringify(lore)).not.toMatch(/\b\d\d(-\d\d){5}\b|canon address|Sources differ|`/);
  });
});

it('has a net map that is the same each time, none of its entries over another', async () => {
  // (The page's own file, which the browser runs as it is.)
  const { lay } = (await import(new URL('../../lore/page/lay.js', import.meta.url).href)) as { lay: (n: { r: number; group: number }[], l: number[][], g: number) => [number, number][] };
  const nodes = Array.from({ length: 90 }, (_, i) => ({ r: 4 + (i % 9) * 2, group: i % 5 }));
  const links = nodes.slice(1).map((_, i) => [i + 1, i % 7, 1 + (i % 3)]);
  const at = lay(nodes, links, 5);
  expect(lay(nodes, links, 5)).toEqual(at);
  expect(at.flat().every(Number.isFinite)).toBe(true);
  for (const [i, [x, y]] of at.entries()) for (let j = 0; j < i; j++) expect(Math.hypot(x - at[j]![0], y - at[j]![1])).toBeGreaterThan(nodes[i]!.r + nodes[j]!.r);
});

it('colours the net map by whose each entry is: every people found, nobody of a volume of peoples left out', async () => {
  const { RACES, raceOf } = (await import(new URL('../../lore/page/races.js', import.meta.url).href)) as { RACES: [string, string][]; raceOf: (volume: string, section: string, name: string) => number };
  const lore = loreOf()!;
  const all = lore.entries.map((e) => ({ e, v: lore.volumes[e.volume]! })).filter(({ v }) => !v.key.startsWith('episodes'));
  const whose = all.map(({ e, v }) => RACES[raceOf(v.key, v.sections[e.section]!, e.name)]![0]);
  for (const [name] of RACES) expect(whose.filter((w) => w === name).length, name).toBeGreaterThan(9);
  expect(new Set(RACES.map(([, colour]) => colour)).size).toBe(RACES.length);
  const css = readFileSync(new URL('../../lore/page/page.css', import.meta.url), 'utf8');
  for (const [i, { name }] of lore.lines.entries()) expect(new RegExp(`\\.l${i} \\{ --own: (#\\w+)`).exec(css)?.[1], name).toBe(RACES.find(([n]) => n === name)?.[1]);
  const peoples = /^(ancients|goauld|jaffa|other-peoples|earth|human)/;
  expect(all.filter(({ v }, i) => peoples.test(v.key) && whose[i] === 'No one people').map(({ e }) => e.name)).toEqual([]);
  for (const [name, people] of [['Thor', 'Asgard'], ['Anubis', "Goa'uld"], ['Todd', 'Wraith'], ['Asurans', 'Replicators'], ['Ronon Dex', 'Pegasus'], ['Selmak', "Tok'ra"]])
    expect(whose[all.findIndex(({ e }) => e.name === name)], name).toBe(people);
});

it('is given by the site at /lore, with all it loads, and kept by no search engine', async () => {
  const { app } = testApp();
  const page = await request(app).get('/lore');
  expect([page.status, page.headers['x-robots-tag']]).toEqual([200, 'noindex, nofollow, noarchive']);
  for (const [, file] of page.text.matchAll(/"(\/lore\/still\/[^"]+)"/g)) expect((await request(app).get(file!)).status, file).toBe(200);
  for (const file of ['page.js', 'times.js', 'ties.js', 'net.js', 'races.js']) {
    const code = await request(app).get(`/lore/still/${file}`);
    for (const [, other] of code.text.matchAll(/from '\.\/([^']+)'/g)) expect((await request(app).get(`/lore/still/${other}`)).status, other).toBe(200);
  }
  expect((await request(app).get('/lore/still/gate.svg')).headers['content-type']).toMatch(/svg/);
  const css = await request(app).get('/lore/still/page.css');
  for (const [, font] of css.text.matchAll(/url\((\w[^)]+)\)/g)) expect((await request(app).get(`/lore/still/${font}`)).status, font).toBe(200);
  const all = await request(app).get('/lore/all.json');
  expect(all.headers['content-encoding']).toBe('gzip');
  expect(all.body.entries.length).toBeGreaterThan(1100);
  for (const wrong of ['index.html', '..%2fpage%2findex.html', 'OFL-Michroma.txt', 'nothing.css']) expect((await request(app).get(`/lore/still/${wrong}`)).status, wrong).toBe(404);
});
