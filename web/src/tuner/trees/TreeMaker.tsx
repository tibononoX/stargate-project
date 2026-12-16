// The tree maker (web/trees.html; on the hub at /tools/trees), docs/SEEDED_TREES_PLAN.md: trees grown from a seed (species.ts, growth.ts), drawn by the
// game's own tree renderer. A species of a place on the Earth, on a real world or on one's own (WorldPanel.tsx); alone, in its seven ages, twelve of its trees, twelve species of the
// place, or a patch of forest of them; any day of its year, any level of detail; its numbers by hand. Everything is in its address.
import { useDeferredValue, useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from 'react';
import '../../app.css';
import { HelpTip } from '../../features/HelpTip.tsx';
import { rangeFill } from '../../features/rangeFill.ts';
import { useGlCanvas } from '../../features/useGlCanvas.ts';
import '../models/models.css';
import { eyeOf, focalOf, lightFrom, rayAt, type Orbit, type Stage } from '../models/orbit.ts';
import { useHands } from '../models/useHands.ts';
import { TreeRenderer, levelsAt, type Planted, type TreeLevel } from './glTrees.ts';
import type { Genes } from './growth.ts';
import { growSpecies } from './grow.ts';
import { landAt, LANDS, leanOf, metAt, slopeAt, type Land } from './lay.ts';
import { aMan, sizeOf } from './KindModel.tsx';
import { EVEN, type Look } from './kinds.ts';
import type { Tree } from './make.ts';
import { namesOf, type Name } from './names.ts';
import { CLIMATES, lookOf, seedIn, speciesOf, type Grown, type Species } from './species.ts';
import './treeMaker.css';
import { grassIn } from './pigment.ts';
import { EARTH, moistOf, type TreeWorld } from './world.ts';
import { ANCIENT, CROWN_AT, DEAD, GROWN, GROWN_AGES, HALF, OLD, RELIC, YOUNG } from './ageing.ts';
import { castOf, eldersOf } from './cast.ts';
import type { PatchAsk } from './patch.ts';
import { measuresOf } from './standMeasures.ts';
import { ownFrom, PLACE_ROWS, usePatch, useRealWorld, whereNow, WORLD_ROWS, WorldPanel, WORLDS, type Here, type OwnPlace, type Where } from './WorldPanel.tsx';
import { seasonWord, YearChart } from './YearChart.tsx';
import { atPhase, yearOf } from './year.ts';

type V3 = [number, number, number];
const SHOWS = { one: 'One tree', ages: 'Its seven ages', trees: 'Twelve trees of it', species: 'Twelve species of the place', patch: 'A patch of forest' } as const;
const DRAWN = { full: 'In full', mid: 'Its middle level', impostor: 'From afar (its pictures)', distance: 'By how far it is' } as const;
type Show = keyof typeof SHOWS;
/** `when`: the time of its year, 0 its spring's equinox, a quarter its summer's middle. */
type Kept = { rule: 'now' | 'new'; ground: Land; seed: number; tree: number; where: Where; show: Show; age: number; when: number; drawn: TreeLevel | 'distance'; genes: Partial<Genes> };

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
  ['stems', 'Trunks', 1, 4, 1, 'How many trunks leave its foot. They share one crown, and it costs no more than any tree.'],
  ['bottle', 'Swollen trunk', 0, 1, 0.05, 'How far its trunk is swollen with water, as a baobab keeps some for the dry months.'],
  ['stilts', 'Props', 0, 1, 0.05, 'How high the props start that hold it up in soft ground.'],
  ['planks', 'Plank roots', 0, 1, 0.05, 'How high the walls of root climb that hold a tall one up.'],
  ['years', 'Years', 4, 40, 1, 'How many years it grows. Too few, and its crown is left unfilled.'],
  ['vigour', 'Vigour', 1, 4, 0.05, 'How much it has to give each year.'],
];

function asked(): Kept {
  const a = new URLSearchParams(location.search);
  const one = <T extends string>(key: string, all: object, or: T) => ((a.get(key) ?? '') in all ? a.get(key) : or) as T;
  const n = (key: string, or: number, most: number) => Math.min(most, Math.max(0, Number(a.get(key) ?? or) || 0));
  const place = one<Where['place']>('place', { ...CLIMATES, own: 1 }, 'mild');
  const numbers = <T extends object>(rows: Record<string, readonly [string, number, number, ...unknown[]]>, or: T): T => Object.fromEntries(Object.entries(or).map(([key, v]) => [key, rows[key] && a.has(key) ? Math.min(rows[key][2], Math.max(rows[key][1], Number(a.get(key)) || 0)) : v])) as T;
  const where: Where = { world: one('world', WORLDS, 'earth'), of: Math.round(n('of', 3000, 2 ** 31)), land: a.get('land') ?? '', numbers: numbers(WORLD_ROWS, EARTH), place, own: numbers(PLACE_ROWS, ownFrom(CLIMATES[place === 'own' ? 'mild' : place])) };
  const genes: Partial<Genes> = {};
  for (const [key] of GENES) if (a.has(key) && Number.isFinite(Number(a.get(key)))) genes[key] = Number(a.get(key));
  return { rule: one('rule', { now: 1, new: 1 }, 'new'), ground: one('ground', LANDS, 'hills'), seed: Math.round(n('seed', 1, 1e9)), tree: Math.round(n('tree', 0, 1e6)), where, show: one('show', SHOWS, 'species'), age: Math.round(n('age', GROWN, RELIC)), when: n('when', 0.25, 1), drawn: one('drawn', DRAWN, 'full'), genes };
}
/** Its ground is of its own choosing but where trees are lined up to be compared. */
const onHills = (k: Kept) => k.show === 'patch' || k.show === 'one';
const landOf = (k: Kept): Land => (onHills(k) ? k.ground : 'flat');
function address(k: Kept): string {
  const q = new URLSearchParams({ seed: String(k.seed), tree: String(k.tree), show: k.show, age: String(k.age), when: String(k.when), drawn: k.drawn, world: k.where.world });
  if (k.show === 'patch') q.set('rule', k.rule);
  if (onHills(k)) q.set('ground', k.ground);
  const w = k.where, all = (o: object) => Object.entries(o).forEach(([key, v]) => q.set(key, String(v)));
  if (w.world === 'real') all({ of: w.of, ...(w.land ? { land: w.land } : {}) });
  else q.set('place', w.place);
  if (w.world === 'own') all(w.numbers);
  if (w.world !== 'real' && w.place === 'own') all(w.own);
  for (const [key, v] of Object.entries(k.genes)) q.set(key, String(v));
  return `?${q}`;
}

/** A tree of the sheet: its species, which of its trees, its age. */
type Item = { species: Species; tree: number; age: number; nth: number; name: Name; label: string; /** In a patch: which of its cast, of a hundred trees how many. */ part?: { who: number; share: number; giant: boolean } };
/** What is shown of it, with how it went. */
type Made = { tree: Tree; facts?: Grown['facts'] };
const FORM = { broad: 'broad', column: 'column', flat: 'umbrella', giant: 'a giant', small: 'small', spire: 'a spire', palm: 'a palm', fern: 'a tree fern', forked: 'forked, tufts of swords' } as const;
const NEEDLES = { comb: 'needles, ', tuft: 'brushes of needles, ', knot: 'soft needles in tufts, ', cord: 'scales, ' } as const;
const BARKS = { ridged: 'ridged', plated: 'plated', corky: 'corky', paper: 'papery', shedding: 'shedding', smooth: 'smooth', ringed: 'ringed', shaggy: 'shaggy' } as const;
const SHED = { keeps: 'keeps its leaves', cold: 'bare in winter', dry: 'bare in the dry' } as const;
function speciesNow(k: Kept, here: Here, nth = k.seed): Species {
  const s = speciesOf(seedIn(here.number, nth), here.place, here.world);
  return { ...s, genes: { ...s.genes, ...k.genes } };
}
/** A sheet's twelve: the dozen of the place's species the one asked for is of, so that each keeps its name. */
const dozen = (nth: number) => Array.from({ length: 12 }, (_, i) => 12 * Math.floor(nth / 12) + i);
function itemsOf(k: Kept, here: Here | null): Item[] {
  if (!here) return [];
  const species = speciesNow(k, here);
  const sheet = dozen(k.seed).map((nth) => speciesNow({ ...k, genes: {} }, here, nth));
  const names = namesOf(sheet, here.number), name = names[k.seed % 12]!;
  if (k.show === 'species') return sheet.map((s, i) => ({ species: s, tree: 0, age: k.age, nth: dozen(k.seed)[i]!, name: names[i]!, label: `Species ${dozen(k.seed)[i]}` }));
  // (A patch's: each of its cast at each of its ages, as the game has its kinds.)
  if (k.show === 'patch')
    return castOf(sheet, here.cover).flatMap(({ nth, share, giant }, who) => [GROWN, HALF, YOUNG, OLD, ANCIENT, DEAD, RELIC].map((age) => ({ species: sheet[nth]!, tree: 0, age, nth: dozen(k.seed)[nth]!, name: names[nth]!, label: names[nth]!.plain, part: { who, share, giant } })));
  const one = { species, nth: k.seed, name };
  if (k.show === 'ages') return GROWN_AGES.map((label, age) => ({ ...one, tree: k.tree, age, label }));
  if (k.show === 'trees') return Array.from({ length: 12 }, (_, i) => ({ ...one, tree: i, age: k.age, label: `Tree ${i}` }));
  return [{ ...one, tree: k.tree, age: k.age, label: name.plain }];
}
/** Where each stands: in a row (its ages), or in two rows of six. */
function places(wide: readonly number[]): [number, number][] {
  const rows = wide.length > 7 ? [wide.slice(0, 6), wide.slice(6)] : [wide];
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
/** The patch's side, m (patch.ts ACROSS cells of CELL m: not read from there, its lands would come with it). */
const ACROSS_M = 250;

/** Its grass, in its world's colour, straw where it is dry. */
const grassOf = ({ world, place }: Here): V3 => grassIn(world, Math.min(1, Math.max(0, (0.9 - moistOf(place)) / 0.6)));

/** One that stands: which of the items, where, its size and turn. */
type Stood = { i: number; at: readonly [number, number]; /** Its foot's height; the slope it meets, whether it lies (lay.ts). */ high?: number; lean?: readonly [number, number]; lies?: boolean; size?: number; turn?: number };
/** Each of a sheet's where it stands. */
const inRows = (items: readonly Item[], trees: readonly (Tree | null)[]): Stood[] => places(items.map((it, i) => (trees[i] ? 2 * sizeOf(trees[i]).reach : it.species.genes.wide))).map((at, i) => ({ i, at }));
/** In a patch, the man stands clear of every trunk, near its middle. */
function clearOf(stood: readonly Stood[]): [number, number] {
  const near = ([x, z]: readonly [number, number]) => Math.min(...stood.map(({ at }) => Math.hypot(at[0] - x, at[1] - z)), 9);
  return Array.from({ length: 24 }, (_, k): [number, number] => [(1 + (k % 4) * 1.5) * Math.cos(k * 2.4), (1 + (k % 4) * 1.5) * Math.sin(k * 2.4)]).reduce((a, b) => (near(b) > near(a) + 0.3 ? b : a));
}
/** The way round a patch's middle from which the view is clearest: no trunk close by, none close ahead. */
function clearWay(o: Orbit, stood: readonly Stood[]): number {
  const clear = (round: number) => {
    const [s, c] = [Math.sin(round), Math.cos(round)], [x, z] = [o.at[0] + s * o.far, o.at[2] + c * o.far];
    let least = 16;
    for (const { at } of stood) {
      const [dx, dz] = [at[0] - x, at[1] - z], ahead = -(dx * s + dz * c), aside = Math.abs(dx * c - dz * s), far = Math.hypot(dx, dz);
      least = Math.min(least, ahead > 0 && aside < 0.3 * ahead + 0.5 ? far : 3 * far);
    }
    return least;
  };
  return Array.from({ length: 48 }, (_, k) => (k * Math.PI) / 24).reduce((a, b) => (clear(b) > clear(a) ? b : a));
}
/** The lowest the eye goes over the ground, m: one standing. */
const EYE = 1.6;
function standing(o: Orbit, land: Land): Orbit {
  let to = o;
  // (Higher, it is over other ground: twice is near enough.)
  for (let k = 0; k < 3; k++) {
    const { eye } = eyeOf(to), low = landAt(land, eye[0], eye[2]) + EYE;
    if (eye[1] < low - 0.01) to = { ...to, lift: Math.asin(Math.max(-1, Math.min(1, (low - to.at[1]) / to.far))) };
  }
  return to;
}

function Scene({ items, trees, stood, patch, land, grass, when, drawn, orbit, stage }: { items: readonly Item[]; trees: readonly (Tree | null)[]; stood: readonly Stood[]; patch: boolean; land: Land; grass: V3 | null; when: number; drawn: Kept['drawn']; orbit: RefObject<Orbit>; stage: Stage }) {
  const holder = useRef<HTMLDivElement>(null);
  // (A wood's far pictures are made again for each moment of the year, some 40 ms a tree: while its slider moves, the middle level stands in for them.)
  const [calm, setCalm] = useState(when);
  useEffect(() => {
    const wait = setTimeout(() => setCalm(when), 400);
    return () => clearTimeout(wait);
  }, [when]);
  const man = useMemo((): [number, number] => (patch ? clearOf(stood) : [(stood[0]?.at[0] ?? 0) - 1.5, Math.max(0, ...stood.map(({ at }) => at[1])) + 3]), [patch, stood]);
  const reach = useMemo(() => Math.max(70, 30 + 1.4 * Math.max(0, ...stood.map(({ at }) => Math.hypot(...at)))), [stood]);
  useGlCanvas(
    holder,
    (target) => TreeRenderer.create(target, true, true),
    (r) => {
      const o = patch || land !== 'flat' ? standing(orbit.current, land) : orbit.current, { eye, right, up, back } = eyeOf(o), f = focalOf(stage);
      const looks = items.map((it): Look => lookOf(it.species, when, it.age));
      const all: Planted[] = [];
      for (const { i, at, high = 0, lean, lies, size = 1, turn = 0 } of stood) {
        const tree = trees[i];
        if (!tree) continue;
        const d = [at[0] - eye[0], high + tree.centre[1] * size - eye[1], at[1] - eye[2]], along = (v: readonly [number, number, number]) => d[0]! * v[0] + d[1]! * v[1] + d[2]! * v[2];
        // (Not those out of the view, their shadows with them: as far round as one is high.)
        const [depth, round] = [-along(back), 2.4 * tree.centre[1] * size + tree.radius * size];
        if (patch && (depth < -round || Math.abs(along(right)) > ((stage.width / 2) * Math.max(0, depth)) / f + round * 1.4)) continue;
        const levels = drawn === 'distance' ? levelsAt(Math.hypot(d[0]!, d[1]!, d[2]!)) : [{ level: drawn, shown: [0, 1] as const }];
        for (const { level, shown } of levels) all.push({ tree, level: patch && level === 'impostor' && calm !== when ? 'mid' : level, shown, at, high, lean, lies, size, turn, look: looks[i]! });
      }
      // (The nearest first: what they hide is hardly worked out.)
      if (patch) all.sort((a, b) => Math.hypot(a.at[0] - eye[0], a.at[1] - eye[2]) - Math.hypot(b.at[0] - eye[0], b.at[1] - eye[2]));
      all.push({ tree: MAN, level: 'full', at: man, high: landAt(land, ...man), lean: slopeAt(land, ...man), look: EVEN });
      // (Past the outermost, their shadows with them.)
      r.setGrass(grass ?? undefined, reach, land);
      r.keep(all.map((p) => p.tree));
      r.draw(all, { eye: eye as V3, right: right as V3, up: up as V3, back: back as V3, focal: f }, stage, window.devicePixelRatio || 1, lightFrom(-35, 48, o) as V3);
    },
    'tree maker',
  );
  return <div ref={holder} />;
}

/** Far enough to see them all. */
function viewOf(k: Kept, here: Here | null): Orbit {
  const items = itemsOf(k, here);
  if (!items.length) return { round: 0, lift: 0.26, far: 90, at: [0, 3, 0] };
  // (A patch's from within it, standing: across a glade, or an open land.)
  if (k.show === 'patch') return { round: 0.7, lift: here?.cover === 'savanna' ? -0.06 : -0.12, far: here?.cover === 'savanna' ? 58 : 30, at: [0, 5.2, 0] };
  const tall = Math.max(...items.map((it) => it.species.genes.tall * (it.species.matter.frond ? [0.1, 0.5, 1, 1.2, 1.4, 1, 1.1] : [0.45, 0.72, 1, 1.16, 1.35, 1, 1.1])[it.age]! + 0.5 * (it.species.matter.frond?.long ?? 0)));
  const wide = items.slice(0, items.length > 7 ? 6 : 7).reduce((s, it) => s + it.species.genes.wide * 1.22 * CROWN_AT[it.age]! + 3, 0) * (k.show === 'ages' ? 1.15 : 1);
  const two = items.length > 7;
  return { round: 0, lift: two ? 0.26 : 0.1, far: Math.max(6, tall * 2, wide * (two ? 0.85 : 0.9) + (two ? tall * 0.9 : 0)), at: [0, tall * (two ? 0.15 : 0.46), 0] };
}

export function TreeMaker() {
  const [k, set] = useState(asked);
  const real = useRealWorld(k.where.world === 'real' ? k.where.of : null);
  const here = useMemo(() => whereNow(k.where, real), [k.where, real]);
  const orbit = useRef<Orbit>(LOOK ?? viewOf(k, here));
  // (A real world's species are known once its map is made: seen whole then.)
  const framed = useRef(here !== null || LOOK !== null);
  if (here && !framed.current) [framed.current, orbit.current] = [true, viewOf(k, here)];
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
    const there = whereNow(to.where, to.where.world === 'real' && real?.seed === to.where.of ? real : null);
    if (whole && there) orbit.current = viewOf(to, there);
    if (!there) framed.current = false;
    set(to);
  };
  const go = (next: Partial<Where>) => change({ where: { ...k.where, ...next }, genes: {} }, !('numbers' in next || 'own' in next) || 'place' in next);
  useEffect(() => history.replaceState(null, '', address(k)), [k]);

  // Grown as they are asked for; a slider on the move asks once it rests.
  const items = useMemo(() => itemsOf(k, here), [k.seed, k.tree, here, k.show, k.age, k.genes]); // eslint-disable-line react-hooks/exhaustive-deps
  const [made, setMade] = useState<{ items: readonly Item[]; grown: readonly (Made | null)[] }>({ items: [], grown: [] });
  useEffect(() => {
    let gone = false;
    const wait = setTimeout(() => {
      const grown: (Made | null)[] = items.map(() => null);
      items.forEach((it, i) => {
        void growSpecies(it.species, it.tree, it.age).then((g) => {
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
  const grass = useMemo(() => here && grassOf(here), [here]);
  const trees = useMemo(() => made.grown.map((g) => g?.tree ?? null), [made]);
  // A patch's trees, where the game's rule stands them (patch.ts).
  const ask = useMemo((): PatchAsk | null => {
    if (!here || !items[0]?.part) return null;
    const cast = items.filter((it) => it.age === GROWN).map(({ species: s, part }) => ({ share: part!.share, reach: s.genes.wide / 2, ...s.ways }));
    return { cover: here.cover, share: here.share, spot: k.tree, world: here.number, cast, giants: items.some((it) => it.part!.giant), ...eldersOf(here.world, here.place, here.cover), rule: k.rule };
  }, [items, here, k.tree, k.rule]);
  const stands = usePatch(ask), measured = useMemo(() => stands && measuresOf(stands, ACROSS_M), [stands]);
  const land = landOf(k);
  const stood = useMemo((): Stood[] => {
    const [c, s] = [Math.cos, Math.sin];
    /** On its ground: a dead one whose trunk lies, along it. */
    const onIt = (t: Stood): Stood => {
      const [x, z] = t.at, end = made.grown[t.i]?.facts?.end, size = t.size ?? 1, a = t.turn ?? 0;
      return { ...t, high: landAt(land, x, z), lean: leanOf(land, x, z, end && [size * (c(a) * end[0] + s(a) * end[2]), size * (c(a) * end[2] - s(a) * end[0])]), lies: !!end };
    };
    if (!made.items[0]?.part) return inRows(made.items, trees).map(onIt);
    const nth = (who: number, age: number) => made.items.findIndex((it) => it.part!.who === who && it.age === age);
    return (stands ?? []).flatMap(({ who, age, at, size, turn, on }, k): Stood[] => {
      const i = nth(who, age), bears = on ? stands?.[k - 1] : undefined;
      if (!bears) return [onIt({ i, at, size, turn })];
      // (On the dead one just before it, where that one is broken or lies; a whole one bears none.)
      const on_ = nth(bears.who, bears.age), perch = made.grown[on_]?.facts?.perch, a = bears.turn;
      if (!perch) return [];
      const [dx, dz] = [bears.size * (c(a) * perch[0] + s(a) * perch[2]), bears.size * (c(a) * perch[2] - s(a) * perch[0])], its = onIt({ i: on_, at, size: bears.size, turn: a });
      return [{ i, at: [at[0] + dx, at[1] + dz], high: its.high! + bears.size * perch[1] + its.lean![0] * dx + its.lean![1] * dz, size, turn }];
    });
  }, [made, trees, stands, land]);
  const shownItems = useDeferredValue(made.items);
  const growing = made.items !== items || made.grown.some((g) => !g);

  const pick = (i: number) => {
    const it = made.items[i];
    if (!it || k.show === 'one') return;
    change({ show: 'one', age: it.age, tree: it.tree, seed: it.nth, genes: k.show === 'species' || k.show === 'patch' ? {} : k.genes }, true);
  };
  // (Come to a patch, one looks where it is clear.)
  useEffect(() => {
    if (stands && !LOOK) orbit.current = { ...orbit.current, round: clearWay(orbit.current, stands.map(({ at }) => ({ i: 0, at }))) };
  }, [stands]);
  const hands = useHands(box, orbit, stage, REACH, k.show === 'patch' ? -0.5 : -0.02, (x, y) => {
    if (!stage || made.items.length < 2) return;
    if (k.show === 'patch') {
      // (A patch: the ground clicked is gone to.)
      const o = orbit.current, { from, way } = rayAt(standing(o, land), stage, x, y), to = metAt(land, from, way);
      if (to) orbit.current = { ...o, at: [to[0], o.at[1] - landAt(land, o.at[0], o.at[2]) + landAt(land, ...to), to[1]] };
      return;
    }
    // The tree whose middle is nearest the click.
    const { eye, right, up, back } = eyeOf(orbit.current), f = focalOf(stage);
    const at = stood.map((t) => t.at);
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

  const species = here && speciesNow(k, here);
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
  const words = here && seasonWord(here.place, k.when), year = useMemo(() => here && yearOf(here.place), [here]);

  return (
    <div className="models maker">
      <div className="models-stage" ref={box} tabIndex={0} role="application" aria-label="The trees, in 3D: the arrows turn them, + and - come nearer and go back" {...hands}>
        {stage && shownItems.length > 0 && shownItems === made.items && <Scene items={made.items} trees={trees} stood={stood} patch={!!made.items[0]?.part} land={land} grass={grass} when={k.when} drawn={k.drawn} orbit={orbit} stage={stage} />}
        {growing && !real?.none && <p className="models-growing">Growing…</p>}
      </div>
      <form className="models-panel maker-panel" onSubmit={(e) => e.preventDefault()}>
        <h1>Tree maker</h1>
        <WorldPanel w={k.where} real={real} set={go} choose={choose} slide={slide} />
        {k.show !== 'patch' && (
          <>
            <div className="maker-seed">
              <label>
                Which of its species
                <input type="number" min={0} value={k.seed} onChange={(e) => change({ seed: Math.max(0, Math.round(Number(e.target.value)) || 0), genes: {} }, true)} />
              </label>
              <button type="button" onClick={() => step(k.show === 'species' ? -12 : -1)} aria-label="The species before">
                ‹
              </button>
              <button type="button" onClick={() => step(k.show === 'species' ? 12 : 1)} aria-label="The next species">
                ›
              </button>
            </div>
          </>
        )}
        {choose('Shown', k.show, entries(SHOWS), (show) => change({ show, ...(show === 'patch' ? { drawn: 'distance' as const } : {}) }, true), 'On a sheet of twelve, click a tree to have it alone. In a patch of forest, click the ground to go there.')}
        {onHills(k) && choose('Ground', k.ground, entries({ flat: 'Flat', hills: 'Hills', steep: 'A mountain side' }), (ground) => change({ ground }), 'What they stand on. A fallen trunk lies along the slope; a standing tree stays upright, its roots bent to it.')}
        {k.show === 'patch' && (
          <div className="maker-stand">
            {choose('How they stand', k.rule, entries({ now: "Today's rule", new: 'The new one' }), (rule) => change({ rule }), "Today's is the game's: every tree as far from the next as its crown asks. The new one, being tried, has stands of one age, each kind thicker round some of its trees, and young ones under the others.")}
            {measured && (
              <table>
                <tbody>
                  {(
                    [
                      ['Trees a hectare', measured.many.toFixed(0)],
                      ['of them under others', measured.under.toFixed(0)],
                      ['ancient, dead', `${measured.ancient.toFixed(1)}, ${measured.dead.toFixed(0)}`],
                      ['Evenness, 1 by chance', measured.R.toFixed(2)],
                      ['Crowns mostly in another', `${measured.stacked.toFixed(0)} %`],
                      ['Beside their own kind', `${measured.kin.toFixed(0)} % (by chance ${measured.chance.toFixed(0)})`],
                    ] as const
                  ).map(([what, is]) => (
                    <tr key={what}>
                      <th>{what}</th>
                      <td>{is}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        )}
        {k.show !== 'ages' && k.show !== 'patch' && choose('Age', k.age, GROWN_AGES.map((a, i) => [i, a] as const), (age) => change({ age }, true))}
        {here && species && year && (
          <div className="maker-year">
            {slide('Time of its year', k.when, [0, 1, 0.005], (when) => change({ when }), 'From one spring to the next. Each species opens, turns and sheds its leaves by the warmth and the water where it stands, not by a date; a few keep them all year.')}
            <p>
              {words}: {atPhase(year.warmth, k.when).toFixed(0)} °C, rain {atPhase(year.rain, k.when).toFixed(1)} m a year
            </p>
            <YearChart place={here.place} species={items[0]?.part ? items[0].species : species} when={k.when} />
          </div>
        )}
        {choose('Level of detail', k.drawn, entries(DRAWN), (drawn) => change({ drawn }), 'In the game a tree is drawn in full up to 18 m away, at its middle level to 60 m, then as pictures of it. All are made from the one grown tree.')}
        {(k.show === 'one' || k.show === 'trees' || k.show === 'patch') && (
          <div className="maker-seed">
            <label>
              {k.show === 'patch' ? 'Which spot of it' : 'Which of its trees'}
              <input type="number" min={0} value={k.tree} onChange={(e) => change({ tree: Math.max(0, Math.round(Number(e.target.value)) || 0) })} />
            </label>
            <button type="button" onClick={() => change({ tree: Math.max(0, k.tree - 1) })} aria-label={k.show === 'patch' ? 'The spot before' : 'The tree before'}>
              ‹
            </button>
            <button type="button" onClick={() => change({ tree: k.tree + 1 })} aria-label={k.show === 'patch' ? 'The next spot' : 'The next tree'}>
              ›
            </button>
          </div>
        )}
        <ul className="maker-facts">
          {made.items.map((it, i) => {
            // (A patch's species, not each of its ages.)
            if (it.part && it.age !== GROWN) return null;
            const g = made.grown[i], kin = it.part && stood.filter((t) => made.items[t.i]?.part?.who === it.part!.who).map((t) => made.items[t.i]!.age), of = (age: number) => kin?.filter((a) => a === age).length ?? 0;
            const t = g?.tree, size = t && sizeOf(t), facts = g?.facts;
            return (
              <li key={i} data-bad={(facts && facts.wrong.length >= facts.tries) || undefined}>
                <button type="button" disabled={k.show === 'one'} onClick={() => pick(i)}>
                  <b>{k.show === 'species' ? it.name.plain : it.label}</b> {(k.show === 'species' || k.show === 'one' || k.show === 'patch') && <i>{it.name.latin}</i>}
                  {kin && <span>{`${kin.length} of the ${stood.length} trees here${of(ANCIENT) ? `, ${of(ANCIENT)} ancient` : ''}${of(DEAD) ? `, ${of(DEAD)} dead` : ''}${of(RELIC) ? `, ${of(RELIC)} ancient dead` : ''}`}</span>}
                  <span>{`${FORM[it.species.form]}, ${it.species.genes.bottle ? 'its trunk swollen, ' : ''}${it.species.genes.stilts ? 'on props, ' : ''}${it.species.genes.planks ? 'plank roots, ' : ''}${it.species.genes.stems > 1 ? `${it.species.genes.stems} trunks, ` : ''}${it.species.matter.leaf.needles ? NEEDLES[it.species.matter.leaf.needles.make] : ''}${SHED[it.species.habit]}, ${BARKS[it.species.matter.bark.kind]} bark`}</span>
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
        {k.show !== 'species' && k.show !== 'patch' && species && (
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
