// The lore as the game has it: what the site's page is given (server/src/lore.ts), with what a browser works out for itself done beforehand: where each entry stands on the net map and whose it is, and
// the drawings as lines of points. Written in docs/lore/in-the-game.json by scripts/loreInGame.mjs; scripts/loreInGame.test.mjs holds it to the docs; the game's pages: rust/ui/src/lore/.
import { ICONS, drawingOf } from './page/icons.js';
import { placed } from './page/tied.js';

const two = (n) => Math.round(n * 100) / 100;
/** An arc as SVG writes it, in points after its first (its ends' own sum: svgwg.org/svg2-draft/implnote.html, B.2.4). */
function arc([x1, y1], [rx, ry, , large, sweep, x2, y2]) {
  const [dx, dy] = [(x1 - x2) / 2, (y1 - y2) / 2];
  const grown = Math.max(1, Math.sqrt((dx / rx) ** 2 + (dy / ry) ** 2));
  [rx, ry] = [rx * grown, ry * grown];
  const c = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, (rx * rx * ry * ry) / (rx * rx * dy * dy + ry * ry * dx * dx) - 1));
  const [cx, cy] = [(c * rx * dy) / ry, (-c * ry * dx) / rx];
  const from = Math.atan2((dy - cy) / ry, (dx - cx) / rx);
  let by = Math.atan2((-dy - cy) / ry, (-dx - cx) / rx) - from;
  if (sweep && by < 0) by += 2 * Math.PI;
  if (!sweep && by > 0) by -= 2 * Math.PI;
  const n = Math.max(2, Math.ceil(Math.abs(by) / 0.28));
  return Array.from({ length: n }, (_, i) => from + (by * (i + 1)) / n).map((t) => [cx + (x1 + x2) / 2 + rx * Math.cos(t), cy + (y1 + y2) / 2 + ry * Math.sin(t)]);
}
/** A drawing's lines, each its points one after the other: x, y, x, y. */
export function lines(d) {
  const all = [];
  let [at, line, begun, held] = [[0, 0], null, [0, 0], null];
  const to = (p) => {
    line ??= (all.push([at]), all.at(-1));
    line.push((at = p));
  };
  for (const [, c, rest] of d.matchAll(/([a-zA-Z])([^a-zA-Z]*)/g)) {
    const n = (rest.match(/-?(?:\d+\.?\d*|\.\d+)/g) ?? []).map(Number);
    const own = c === c.toLowerCase();
    const from = () => (own ? at : [0, 0]);
    const many = { m: 2, l: 2, h: 1, v: 1, c: 6, s: 4, a: 7, z: 0 }[c.toLowerCase()];
    if (many === undefined || (many ? n.length % many || !n.length : n.length)) throw new Error(`a drawing's "${c}${rest}"`);
    if (!many) to(begun), (line = null);
    for (let i = 0; many && i < n.length; i += many) {
      const v = n.slice(i, i + many);
      if (!/[cs]/i.test(c)) held = null;
      const [x, y] = from();
      const p = (k) => [v[k] + x, v[k + 1] + y];
      if (many === 2 && c.toLowerCase() === 'm' && !i) (at = begun = p(0)), (line = null);
      else if (many === 2) to(p(0));
      else if (many === 1) to(c.toLowerCase() === 'h' ? [v[0] + x, at[1]] : [at[0], v[0] + y]);
      else if (many === 7) arc(at, [...v.slice(0, 5), ...p(5)]).forEach(to);
      else {
        // (An "s" begins as the curve before it ended.)
        const [a, b, e, f] = many === 6 ? [at, p(0), p(2), p(4)] : [at, held ? [2 * at[0] - held[0], 2 * at[1] - held[1]] : at, p(0), p(2)];
        held = e;
        for (let k = 1; k <= 10; k++) {
          const [t, s] = [k / 10, 1 - k / 10];
          to([0, 1].map((w) => s ** 3 * a[w] + 3 * s * s * t * b[w] + 3 * s * t * t * e[w] + t ** 3 * f[w]));
        }
      }
    }
  }
  return all.map((l) => l.flat().map(two));
}

/** The whole of it as the game's file, an entry to a line, so that a change of the docs is seen in it. */
export function gameLore(lore) {
  const byId = new Map(lore.entries.map((e) => [e.id, e]));
  const episodes = new Set(Object.values(lore.episodes));
  const { nodes } = placed(lore, byId, (e) => episodes.has(e.id), 1.75);
  const all = (name, of) => `"${name}":[\n${of.map((o) => JSON.stringify(o)).join(',\n')}\n]`;
  // (What speaks of an entry is read again from the others' own lines: it is not written.)
  const entries = lore.entries.map(({ by: _, whose: __, more, also, same, ...e }) => ({ ...e, ...(also.length ? { also } : {}), ...(same.length ? { same } : {}), ...(more.length ? { more } : {}) }));
  const parts = [
    all('volumes', lore.volumes),
    all('entries', entries),
    `"episodes":${JSON.stringify(lore.episodes)}`,
    all('lines', lore.lines),
    all('times', lore.times.flatMap((t, age) => t.rows.map((r) => ({ age, ...r })))),
    `"ages":${JSON.stringify(lore.times.map((t) => t.name))}`,
    all('races', lore.peoples.map((p) => [p.name, p.colour])),
    `"map":${JSON.stringify(Object.fromEntries(nodes.map((o) => [o.e.id, [Math.round(o.x), Math.round(o.y), o.race]])))}`,
    // (A volume with no drawing of its own has the common one under its own name: the game looks for nothing else.)
    all('drawings', Object.entries({ ...Object.fromEntries(lore.volumes.filter((v) => !v.key.startsWith('episodes')).map((v) => [v.key, drawingOf(v.key)])), ...ICONS }).map(([name, d]) => ({ name, lines: lines(d) }))),
  ];
  return `{\n${parts.join(',\n')}\n}\n`;
}
