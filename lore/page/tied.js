// What is tied to what, and where each stands on the net map: of the lore alone, with no page, for the game's own encyclopedia is made with it too (lore/game.js).
import { lay } from './lay.js';
import { RACES, raceOf } from './races.js';

export const factsOf = (e) => [...e.facts, ...e.more.flatMap((m) => m.facts)];
/** The entries most tied to it, the closest first: how often its own lines name them, and whether theirs name it. */
export function tied(e, byId, isEpisode) {
  const much = new Map();
  const more = (id, n) => id !== e.id && much.set(id, (much.get(id) ?? 0) + n);
  for (const f of factsOf(e)) for (const p of f) if (Array.isArray(p)) more(p[0], 2);
  for (const id of e.by) more(id, 1.5);
  return [...much].map(([id, n]) => [byId.get(id), n]).filter(([o]) => !isEpisode(o)).sort((a, b) => b[1] - a[1]).map(([o]) => o);
}

/** Every link between two entries, once: the one, the other, how often their lines name each other. */
export function knots(lore, byId, isEpisode) {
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

/** The peoples in the order they stand round the map, those who met side by side. */
const ROUND = ["Goa'uld", "Tok'ra", 'Human worlds', 'Earth', 'Asgard', 'Replicators', 'Other beings', 'Pegasus', 'Wraith', 'Ancients', 'Ori', 'Jaffa'].map((n) => RACES.findIndex(([name]) => name === n));

/** The net map's nodes with where each stands, its links, and for each node those it is tied to, the closest first; `wide` for its height. */
export function placed(lore, byId, isEpisode, wide) {
  const ties = knots(lore, byId, isEpisode);
  const ids = [...new Set(ties.flatMap(([a, b]) => [a, b]))];
  const at = new Map(ids.map((id, i) => [id, i]));
  const near = ids.map(() => []);
  const links = ties.map(([a, b, much]) => [at.get(a), at.get(b), much]);
  for (const [a, b, much] of links) near[a].push([b, much]), near[b].push([a, much]);
  const nodes = ids.map((id, i) => {
    const e = byId.get(id);
    return { e, r: 3.5 + 2.3 * Math.sqrt(near[i].length), volume: e.volume, race: raceOf(lore.volumes[e.volume].key, lore.volumes[e.volume].sections[e.section], e.name), near: near[i].sort((a, b) => b[1] - a[1]).map(([j]) => j) };
  });
  // (Each people keeps to a side of its own; what is no one people's goes where its links take it.)
  for (const o of nodes) o.group = ROUND.indexOf(o.race);
  lay(nodes, links, ROUND.length, wide).forEach(([x, y], i) => Object.assign(nodes[i], { x, y }));
  return { nodes, links, at };
}
