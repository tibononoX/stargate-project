// The tree maker (web/trees.html; on the hub at /tools/trees), docs/SEEDED_TREES_PLAN.md: trees grown from a seed (species.ts, growth.ts), drawn by the
// game's own tree renderer. A species of a climate, or one as our oak or our poplar; alone, in its three ages, twelve of its trees, twelve species of the
// place, or beside our hand-made one, which they are to replace; any season, any level of detail; its numbers by hand. Everything is in its address.
import { useDeferredValue, useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from 'react';
import '../../app.css';
import { HelpTip } from '../../features/HelpTip.tsx';
import { rangeFill } from '../../features/rangeFill.ts';
import { useGlCanvas } from '../../features/useGlCanvas.ts';
import '../models/models.css';
import { eyeOf, focalOf, lightFrom, type Orbit, type Stage } from '../models/orbit.ts';
import { useHands } from '../models/useHands.ts';
import { TreeRenderer, levelsAt, type Planted, type TreeLevel } from './glTrees.ts';
import type { Genes } from './growth.ts';
import { growKind, growSpecies } from './grow.ts';
import { aMan, sizeOf } from './KindModel.tsx';
import { AGES, EVEN, KINDS, SEASONS, type Look } from './kinds.ts';
import type { Tree } from './make.ts';
import { CLIMATES, LIKE, speciesOf, type Climate, type ClimateName, type Grown, type Species } from './species.ts';
import './treeMaker.css';

type V3 = [number, number, number];
const SHOWS = { one: 'One tree', ages: 'Its three ages', trees: 'Twelve trees of it', species: 'Twelve species of the place', ours: 'Beside our hand-made one' } as const;
const DRAWN = { full: 'In full', mid: 'Its middle level', impostor: 'From afar (its pictures)', distance: 'By how far it is' } as const;
const WHAT = { seed: 'A species from its seed', oak: 'One as our oak', poplar: 'One as our poplar' } as const;
type Show = keyof typeof SHOWS;
type Kept = { what: keyof typeof WHAT; seed: number; tree: number; place: ClimateName | 'own'; climate: Climate; show: Show; age: number; season: number; drawn: TreeLevel | 'distance'; genes: Partial<Genes> };

/** The numbers one can set by hand: each one's name, its least, most and step, and what it does. */
const GENES: readonly (readonly [keyof Genes, string, number, number, number, string])[] = [
  ['tall', 'Height, m', 2, 45, 0.5, 'How high it aims to grow. Its thickness does not follow: that is the trunk below.'],
  ['wide', 'Crown, m across', 1, 40, 0.5, 'How far across its crown may spread.'],
  ['base', 'Bare trunk', 0, 0.8, 0.01, 'How much of its height is bare, under its crown.'],
  ['foot', 'Trunk at its foot, m', 0.03, 2.5, 0.01, "Its trunk's radius at the ground; its boughs follow, each as thick as what it bears."],
  ['widest', 'Widest at', 0.05, 0.9, 0.01, 'How far up its crown is widest.'],
  ['under', 'Fullness, below', 0.6, 4, 0.1, 'How full its crown is under its widest: 1 a cone, 4 nearly a box.'],
  ['over', 'Fullness, above', 0.6, 4, 0.1, 'The same, over its widest: 1 pointed, 4 flat.'],
  ['flat', 'Umbrella', 0, 1, 0.01, 'Widens to a flat top, as the thorn trees of dry lands.'],
  ['lead', 'Leader', 0.45, 0.62, 0.002, 'How much its middle shoot wins over its side ones. Over 0.52 it keeps one straight stem; under, it divides into limbs, the sooner the lower.'],
  ['angle', "Shoots' angle", 0.2, 1.5, 0.01, 'How far out from its bough each new shoot leaves.'],
  ['space', 'Turns to the light', 0, 1, 0.01, 'How much a shoot turns towards the room left free.'],
  ['rise', 'Stem rises', -0.2, 0.6, 0.01, 'How much its stem turns up.'],
  ['riseSide', 'Boughs rise', -0.35, 0.5, 0.01, 'How much its boughs turn up; under 0 they weep.'],
  ['shed', 'Drops shaded boughs', 0, 0.6, 0.01, 'How much light a bough needs to stay: higher, a cleaner and more open crown.'],
  ['wander', 'Gnarled', 0, 0.8, 0.01, 'How much each shoot goes its own way.'],
  ['crook', 'Bent trunk', 0, 0.5, 0.01, 'How bent its trunk is.'],
  ['lop', 'Lopsided', 0, 2, 0.05, 'How uneven its crown is, round it.'],
  ['years', 'Years', 4, 40, 1, 'How many years it grows. Too few, and its crown is left unfilled.'],
  ['vigour', 'Vigour', 1, 4, 0.05, 'How much it has to give each year.'],
];
const LEANS: readonly (readonly [keyof Climate, string])[] = [['wet', 'Wet'], ['warm', 'Warm'], ['wind', 'Windy'], ['open', 'Trees far apart']];

function asked(): Kept {
  const a = new URLSearchParams(location.search);
  const one = <T extends string>(key: string, all: object, or: T) => ((a.get(key) ?? '') in all ? a.get(key) : or) as T;
  const n = (key: string, or: number, most: number) => Math.min(most, Math.max(0, Number(a.get(key) ?? or) || 0));
  const place = one<Kept['place']>('place', { ...CLIMATES, own: 1 }, 'mild');
  const of = CLIMATES[place === 'own' ? 'mild' : place];
  const genes: Partial<Genes> = {};
  for (const [key] of GENES) if (a.has(key) && Number.isFinite(Number(a.get(key)))) genes[key] = Number(a.get(key));
  return { what: one('what', WHAT, 'seed'), seed: Math.round(n('seed', 1, 1e9)), tree: Math.round(n('tree', 0, 1e6)), place, climate: { wet: n('wet', of.wet, 1), warm: n('warm', of.warm, 1), wind: n('wind', of.wind, 1), open: n('open', of.open, 1) }, show: one('show', SHOWS, 'species'), age: Math.round(n('age', 1, 2)), season: Math.round(n('season', 1, 3)), drawn: one('drawn', DRAWN, 'full'), genes };
}
function address(k: Kept): string {
  const q = new URLSearchParams({ what: k.what, seed: String(k.seed), tree: String(k.tree), place: k.place, show: k.show, age: String(k.age), season: String(k.season), drawn: k.drawn });
  if (k.place === 'own') for (const [key] of LEANS) q.set(key, String(k.climate[key]));
  for (const [key, v] of Object.entries(k.genes)) q.set(key, String(v));
  return `?${q}`;
}

/** A tree of the sheet: its species, which of its trees, its age; or our own, hand-made. */
type Item = { species: Species; tree: number; age: number; ours?: 'oak' | 'poplar'; label: string };
/** What is shown of it: a grown one with how it went. */
type Made = { tree: Tree; facts?: Grown['facts'] };
const FORM = { broad: 'broad', column: 'column', flat: 'umbrella' } as const;
const shed = (s: Species) => (s.year[3].leaves > 0.5 ? 'keeps its leaves' : s.calendar === 'rain' ? 'bare in the dry' : 'bare in winter');
function speciesNow(k: Kept, seed = k.seed): Species {
  const s: Species = k.what === 'seed' ? speciesOf(seed, k.climate) : (LIKE[k.what] as Species);
  return { ...s, genes: { ...s.genes, ...k.genes } };
}
function itemsOf(k: Kept): Item[] {
  const species = speciesNow(k);
  const twelve = Array.from({ length: 12 }, (_, i) => i);
  if (k.show === 'ages') return AGES.map((label, age) => ({ species, tree: k.tree, age, label }));
  if (k.show === 'trees') return twelve.map((i) => ({ species, tree: i, age: k.age, label: `Tree ${i}` }));
  if (k.show === 'species') return twelve.map((i) => ({ species: speciesNow({ ...k, what: 'seed', genes: {} }, k.seed + i), tree: 0, age: k.age, label: `Seed ${k.seed + i}` }));
  if (k.show === 'ours') {
    const ours = k.what === 'poplar' ? 'poplar' : 'oak';
    return [{ species, tree: 0, age: k.age, ours, label: `Our ${ours}` }, ...[0, 1, 2].map((i) => ({ species, tree: k.tree + i, age: k.age, label: `Grown, tree ${k.tree + i}` }))];
  }
  return [{ species, tree: k.tree, age: k.age, label: 'The tree' }];
}

/** Where each stands: in a row, or in two rows of six, the taller ones behind. */
function places(wide: readonly number[]): [number, number][] {
  const rows = wide.length > 6 ? [wide.slice(0, 6), wide.slice(6)] : [wide];
  const apart = rows.length > 1 ? Math.max(...wide) * 1.25 + 8 : 0;
  return rows.flatMap((row, r) => {
    let x = -row.reduce((s, w) => s + w + 2, 0) / 2;
    return row.map((w): [number, number] => {
      x += w + 2;
      return [x - (w + 2) / 2, rows.length > 1 ? (r ? -apart / 2 : apart / 2) : 0];
    });
  });
}
const MAN = aMan();

function Scene({ items, trees, season, drawn, orbit, stage }: { items: readonly Item[]; trees: readonly (Tree | null)[]; season: number; drawn: Kept['drawn']; orbit: RefObject<Orbit>; stage: Stage }) {
  const holder = useRef<HTMLDivElement>(null);
  const at = useMemo(() => places(items.map((it, i) => (trees[i] ? 2 * sizeOf(trees[i]).reach : it.species.genes.wide))), [items, trees]);
  useGlCanvas(
    holder,
    (target) => TreeRenderer.create(target, true, true),
    (r) => {
      const o = orbit.current, { eye, right, up, back } = eyeOf(o);
      const all: Planted[] = [];
      items.forEach((it, i) => {
        const tree = trees[i];
        if (!tree) return;
        const look: Look = it.ours ? (KINDS[it.ours].year[season] as Look) : it.species.year[season]!;
        const levels = drawn === 'distance' ? levelsAt(Math.hypot(eye[0] - at[i]![0], eye[1] - tree.centre[1], eye[2] - at[i]![1])) : [{ level: drawn, shown: [0, 1] as const }];
        for (const { level, shown } of levels) all.push({ tree, level, shown, at: at[i]!, look });
      });
      const front = Math.max(...at.map(([, z]) => z));
      all.push({ tree: MAN, level: 'full', at: [at[0]![0] - 1.5, front + 3], look: EVEN });
      r.keep(all.map((p) => p.tree));
      r.draw(all, { eye: eye as V3, right: right as V3, up: up as V3, back: back as V3, focal: focalOf(stage) }, stage, window.devicePixelRatio || 1, lightFrom(-35, 48, o) as V3);
    },
    'tree maker',
  );
  return <div ref={holder} />;
}

/** Far enough to see them all. */
function viewOf(k: Kept): Orbit {
  const items = itemsOf(k);
  const tall = Math.max(...items.map((it) => it.species.genes.tall * [0.45, 1, 1.15][it.age]!));
  const wide = items.slice(0, 6).reduce((s, it) => s + it.species.genes.wide * [0.5, 1.2, 1.6][it.age]! + 3, 0);
  const two = items.length > 6;
  return { round: 0, lift: two ? 0.26 : 0.1, far: Math.max(6, tall * 2, wide * (two ? 0.85 : 0.9) + (two ? tall * 0.9 : 0)), at: [0, tall * (two ? 0.15 : 0.46), 0] };
}

export function TreeMaker() {
  const [k, set] = useState(asked);
  const orbit = useRef<Orbit>(LOOK ?? viewOf(k));
  const box = useRef<HTMLDivElement>(null);
  const [stage, setStage] = useState<Stage | null>(null);
  useLayoutEffect(() => {
    const el = box.current!;
    const measure = () => setStage({ width: Math.max(1, el.clientWidth), height: Math.max(1, el.clientHeight) });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const change = (next: Partial<Kept>, whole = false) => {
    const to = { ...k, ...next };
    if (whole) orbit.current = viewOf(to);
    set(to);
  };
  useEffect(() => history.replaceState(null, '', address(k)), [k]);

  // Grown as they are asked for; a slider on the move asks once it rests.
  const items = useMemo(() => itemsOf(k), [k.what, k.seed, k.tree, k.climate, k.show, k.age, k.genes]); // eslint-disable-line react-hooks/exhaustive-deps
  const [made, setMade] = useState<{ items: readonly Item[]; grown: readonly (Made | null)[] }>({ items: [], grown: [] });
  useEffect(() => {
    let gone = false;
    const wait = setTimeout(() => {
      const grown: (Made | null)[] = items.map(() => null);
      items.forEach((it, i) => {
        const one: Promise<Made> = it.ours ? growKind(it.ours, it.age).then((tree) => ({ tree })) : growSpecies(it.species, it.tree, it.age);
        void one.then((g) => {
          if (gone) return;
          grown[i] = g;
          // (A single tree replaced whole; a sheet filled as they come.)
          setMade({ items, grown: [...grown] });
        });
      });
    }, 180);
    return () => {
      gone = true;
      clearTimeout(wait);
    };
  }, [items]);
  const trees = useMemo(() => made.grown.map((g) => g?.tree ?? null), [made]);
  const shownItems = useDeferredValue(made.items);
  const growing = made.items !== items || made.grown.some((g) => !g);

  const pick = (i: number) => {
    const it = made.items[i];
    if (!it || it.ours || k.show === 'one') return;
    change({ show: 'one', age: it.age, tree: it.tree, seed: k.show === 'species' ? it.species.seed : k.seed, what: k.show === 'species' ? 'seed' : k.what, genes: k.show === 'species' ? {} : k.genes }, true);
  };
  const hands = useHands(box, orbit, stage, REACH, -0.02, (x, y) => {
    // The tree whose middle is nearest the click.
    if (!stage || made.items.length < 2) return;
    const { eye, right, up, back } = eyeOf(orbit.current), f = focalOf(stage);
    const at = places(made.items.map((it, i) => (trees[i] ? 2 * sizeOf(trees[i]!).reach : it.species.genes.wide)));
    let [best, far] = [-1, 90];
    at.forEach(([tx, tz], i) => {
      const t = trees[i];
      if (!t) return;
      const d = [tx - eye[0], t.centre[1] - eye[1], tz - eye[2]];
      const along = (v: readonly [number, number, number]) => d[0]! * v[0] + d[1]! * v[1] + d[2]! * v[2];
      const depth = -along(back);
      const off = Math.hypot(stage.width / 2 + (f * along(right)) / depth - x, stage.height / 2 - (f * along(up)) / depth - y);
      if (depth > 0 && off < far) [best, far] = [i, off];
    });
    if (best >= 0) pick(best);
  });

  const species = speciesNow(k);
  const choose = <T extends string | number>(label: string, value: T, all: readonly (readonly [T, string])[], on: (v: T) => void, tip?: string) => (
    <div className="maker-row">
      <label>
        {label}
        <select value={value} onChange={(e) => on((typeof value === 'number' ? Number(e.target.value) : e.target.value) as T)}>
          {all.map(([id, name]) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
      </label>
      {tip && <HelpTip label={label}>{tip}</HelpTip>}
    </div>
  );
  const slide = (label: string, value: number, [min, max, step]: readonly [number, number, number], on: (v: number) => void, tip?: string, mine = false) => (
    <div className="maker-row" data-mine={mine || undefined}>
      <label>
        <span>
          {label} <output>{Number(value.toFixed(3))}</output>
        </span>
        <input type="range" className="ui-range" min={min} max={max} step={step} value={value} style={rangeFill(value, min, max)} onChange={(e) => on(Number(e.target.value))} />
      </label>
      {tip && <HelpTip label={label}>{tip}</HelpTip>}
    </div>
  );
  const entries = <T extends string>(o: Record<T, string>) => Object.entries(o) as [T, string][];
  const step = (by: number) => change({ seed: Math.max(0, k.seed + by), genes: {} }, true);

  return (
    <div className="models maker">
      <div className="models-stage" ref={box} tabIndex={0} role="application" aria-label="The trees, in 3D: the arrows turn them, + and - come nearer and go back" {...hands}>
        {stage && shownItems.length > 0 && shownItems === made.items && <Scene items={made.items} trees={trees} season={k.season} drawn={k.drawn} orbit={orbit} stage={stage} />}
        {growing && <p className="models-growing">Growing…</p>}
      </div>
      <form className="models-panel maker-panel" onSubmit={(e) => e.preventDefault()}>
        <h1>Tree maker</h1>
        {choose('What grows', k.what, entries(WHAT), (what) => change({ what, genes: {}, show: what === 'seed' ? (k.show === 'ours' ? 'one' : k.show) : k.show === 'species' ? 'ours' : k.show }, true))}
        {k.what === 'seed' && (
          <>
            <div className="maker-seed">
              <label>
                Its seed
                <input type="number" min={0} value={k.seed} onChange={(e) => change({ seed: Math.max(0, Math.round(Number(e.target.value)) || 0), genes: {} }, true)} />
              </label>
              <button type="button" onClick={() => step(k.show === 'species' ? -12 : -1)} aria-label="The seed before">
                ‹
              </button>
              <button type="button" onClick={() => step(k.show === 'species' ? 12 : 1)} aria-label="The next seed">
                ›
              </button>
            </div>
            {choose('Where it grows', k.place, [...(Object.entries(CLIMATES).map(([id, c]) => [id, c.label]) as [ClimateName, string][]), ['own', 'A climate of your own'] as const], (place) => change({ place, climate: place === 'own' ? k.climate : CLIMATES[place], genes: {} }, true), 'The climate leans every number of a species: its height, its leaves, its shape. The same seed elsewhere is another species.')}
            {k.place === 'own' && LEANS.map(([key, label]) => <div key={key}>{slide(label, k.climate[key], [0, 1, 0.01], (v) => change({ climate: { ...k.climate, [key]: v }, genes: {} }))}</div>)}
          </>
        )}
        {choose('Shown', k.show, entries(SHOWS).filter(([id]) => (id === 'ours' ? k.what !== 'seed' : id === 'species' ? k.what === 'seed' : true)), (show) => change({ show }, true), 'On a sheet of twelve, click a tree to have it alone.')}
        {k.show !== 'ages' && choose('Age', k.age, AGES.map((a, i) => [i, a] as const), (age) => change({ age }, true))}
        {choose('Season', k.season, SEASONS[species.calendar].map((s, i) => [i, s] as const), (season) => change({ season }))}
        {choose('Level of detail', k.drawn, entries(DRAWN), (drawn) => change({ drawn }), 'In the game a tree is drawn in full up to 18 m away, at its middle level to 60 m, then as pictures of it. All are made from the one grown tree.')}
        {(k.show === 'one' || k.show === 'trees') && (
          <div className="maker-seed">
            <label>
              Which of its trees
              <input type="number" min={0} value={k.tree} onChange={(e) => change({ tree: Math.max(0, Math.round(Number(e.target.value)) || 0) })} />
            </label>
            <button type="button" onClick={() => change({ tree: Math.max(0, k.tree - 1) })} aria-label="The tree before">
              ‹
            </button>
            <button type="button" onClick={() => change({ tree: k.tree + 1 })} aria-label="The next tree">
              ›
            </button>
          </div>
        )}
        <ul className="maker-facts">
          {made.items.map((it, i) => {
            const g = made.grown[i];
            const t = g?.tree, size = t && sizeOf(t), facts = g?.facts;
            return (
              <li key={i} data-bad={(facts && facts.wrong.length >= facts.tries) || undefined}>
                <button type="button" disabled={k.show === 'one' || !!it.ours} onClick={() => pick(i)}>
                  <b>{it.label}</b> {!it.ours && `${FORM[it.species.form]}, ${shed(it.species)}`}
                  {t && size && (
                    <span>
                      {size.high.toFixed(1)} m high, {(2 * size.reach).toFixed(1)} across · {Math.round(t.full.length / 36).toLocaleString('en')} triangles, {Math.round(t.mid.length / 36).toLocaleString('en')} mid
                      {facts && ` · ${((facts.grew + facts.meshed) / 1000).toFixed(1)} s`}
                      {facts && (facts.wrong.length === 0 ? ' · good' : facts.wrong.length < facts.tries ? ` · good at try ${facts.tries} (${facts.wrong.join('; ')})` : ` · not good: ${facts.wrong.at(-1)}`)}
                    </span>
                  )}
                </button>
              </li>
            );
          })}
        </ul>
        {k.show !== 'species' && (
          <details className="maker-genes">
            <summary>Its numbers, by hand</summary>
            {Object.keys(k.genes).length > 0 && (
              <button type="button" onClick={() => change({ genes: {} })}>
                Back to its own
              </button>
            )}
            {GENES.map(([key, label, min, max, by, tip]) => (
              <div key={key}>{slide(label, species.genes[key], [min, max, by], (v) => change({ genes: { ...k.genes, [key]: v } }), tip, key in k.genes)}</div>
            ))}
          </details>
        )}
      </form>
    </div>
  );
}
const REACH = [1.5, 260] as const;
/** Where the address says to look from, if it does: ?eye=round,lift,far,x,y,z, degrees and m, as the model viewer's. */
const LOOK = ((): Orbit | null => {
  const v = new URLSearchParams(location.search).get('eye')?.split(',').map(Number);
  return v?.length === 6 && v.every(Number.isFinite) ? { round: (v[0]! * Math.PI) / 180, lift: (v[1]! * Math.PI) / 180, far: v[2]!, at: [v[3]!, v[4]!, v[5]!] } : null;
})();
