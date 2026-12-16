// The flora's trees on the 3D model viewer (models/ModelViewer.tsx, ?model=flora; kinds.ts): any kind in any of its ages and seasons, alone, its three
// ages side by side, Play in 3D's own tree of that name beside them, its whole family grown, or a wood of them as one of its biomes holds them, each tree
// of its own age, size and turn; a man for their size. &kind=larch&age=2&season=2&show=ages&drawn=impostor. Each tree grown in a worker the first time.
import { useEffect, useMemo, useRef, useState, type RefObject } from 'react';
import { useGlCanvas } from '../../features/useGlCanvas.ts';
import { eyeOf, focalOf, type Orbit, type Stage } from '../models/orbit.ts';
import { TreeRenderer, levelsAt, type Planted, type TreeLevel } from './glTrees.ts';
import { growKind, growTree } from './grow.ts';
import { AGES, EVEN, FAMILIES, KIND_NAMES, KINDS, SEASONS, type KindName, type Look } from './kinds.ts';
import { STRIDE, TREE_NAMES, type Tree, type TreeName } from './make.ts';

type V3 = [number, number, number];
const SHOWS = { alone: 'Alone', ages: 'Its three ages', today: "Beside Play in 3D's own", family: 'Its whole family, grown', wood: 'A wood of it' } as const;
type Shown = keyof typeof SHOWS;
const DRAWN = { full: 'In full', mid: 'Its middle level', impostor: 'Its impostor', distance: 'By how far it is' } as const;
export type FloraShow = { kind: KindName; age: number; season: number; show: Shown; drawn: TreeLevel | 'distance' };

/** What the address asks for, or the grown oak in summer, alone. */
export function floraAsked(asked: URLSearchParams): FloraShow {
  const kind = KIND_NAMES.find((k) => k === asked.get('kind')) ?? 'oak';
  const number = (key: string, most: number, or: number) => Math.min(most, Math.max(0, Math.round(Number(asked.get(key) ?? or)) || 0));
  const season = SEASONS.cold.findIndex((s) => s.toLowerCase() === (asked.get('season') ?? '').toLowerCase());
  return {
    kind,
    age: number('age', 2, 1),
    season: season >= 0 ? season : number('season', 3, 1),
    show: ((asked.get('show') ?? '') in SHOWS ? asked.get('show') : 'alone') as Shown,
    drawn: ((asked.get('drawn') ?? '') in DRAWN ? asked.get('drawn') : 'full') as FloraShow['drawn'],
  };
}

/**
 * The woods the families' trees stand in (docs/biomes-plan/08-what-grows-in-each.md): of every ten, so many of each; how many on the disc (62 if not
 * said: a wood; a savanna's few, far apart), so many times their size (thorn scrub's a third as tall), and the kinds it is shown for (else the first
 * that holds them).
 */
const WOODS: readonly { label: string; mix: readonly (readonly [KindName, number, number?])[]; count?: number; scale?: number; shows?: readonly KindName[] }[] = [
  { label: 'Woods, mild', mix: [['oak', 3], ['beech', 5], ['birch', 2]] },
  { label: 'Woods, cold', mix: [['spruce', 5], ['pine', 2], ['beech', 2], ['birch', 1]] },
  { label: 'Taiga', mix: [['spruce', 8], ['pine', 1], ['birch', 1]] },
  { label: 'Taiga, larch', mix: [['larch', 8], ['pine', 1], ['birch', 1]] },
  { label: 'The tree line', mix: [['dwarfPine', 7], ['larch', 2], ['pine', 1]] },
  { label: "A wood's edge", mix: [['blossom', 4], ['oak', 3], ['birch', 3]] },
  { label: 'Woods, mild, their floor', mix: [['beech', 5], ['oak', 3], ['bush', 6], ['fern', 8], ['log', 2], ['stump', 2], ['mushroom', 3], ['springCarpet', 3]], count: 90, shows: ['bush', 'fern', 'log', 'stump', 'mushroom', 'springCarpet'] },
  { label: 'A meadow in flower', mix: [['flowerCup', 8], ['flowerSpike', 3], ['flowerUmbel', 4], ['flowerGlobe', 5], ['bush', 1]], count: 80, shows: ['flowerCup', 'flowerSpike', 'flowerUmbel', 'flowerGlobe'] },
  { label: 'An alpine meadow', mix: [['cushion', 8], ['flowerCup', 4, 0.5], ['flowerGlobe', 3, 0.5], ['dwarfShrub', 4], ['dwarfPine', 1]], count: 70, shows: ['cushion', 'dwarfShrub'] },
  { label: 'Taiga, its floor', mix: [['spruce', 5], ['pine', 2], ['dwarfShrub', 6], ['palePuff', 6], ['log', 2], ['snag', 1], ['mushroom', 2]], count: 80, shows: ['palePuff'] },
  { label: 'A burn', mix: [['snag', 6], ['flowerSpike', 10], ['log', 3], ['stump', 3], ['birch', 1, 0.5]], count: 60, shows: ['snag'] },
  { label: 'Savanna, its dry half', mix: [['acacia', 9], ['bushTree', 1], ['thornBush', 4], ['termiteMound', 1], ['savannaGrass', 14]], count: 40, shows: ['acacia', 'termiteMound', 'savannaGrass'] },
  { label: 'Savanna, its wet half', mix: [['bushTree', 7], ['acacia', 3], ['thornBush', 2], ['savannaGrass', 8]], count: 50, shows: ['bushTree'] },
  { label: 'Savanna, a baobab in it', mix: [['acacia', 8], ['baobab', 2]], count: 10, shows: ['baobab'] },
  { label: 'Thorn scrub', mix: [['thornBush', 10], ['tussock', 16], ['acacia', 4, 0.45]], count: 90, shows: ['thornBush', 'tussock'] },
  { label: 'Stony desert', mix: [['greyShrub', 14], ['columnCactus', 3], ['barrelCactus', 2], ['padCactus', 2], ['spikyRosette', 2], ['wandShrub', 2]], count: 50, shows: ['greyShrub', 'columnCactus', 'barrelCactus', 'padCactus', 'spikyRosette', 'wandShrub'] },
  { label: 'Cold desert, its sand', mix: [['saxaul', 5], ['greyShrub', 4], ['tussock', 6]], count: 40, shows: ['saxaul'] },
  { label: 'Jungle', mix: [['canopyTree', 12], ['palm', 6], ['treeFern', 2], ['giant', 1]], count: 70, shows: ['canopyTree', 'giant'] },
  { label: 'Jungle, a gap in it', mix: [['umbrellaLeaf', 6], ['palm', 2], ['treeFern', 2], ['bigPaddle', 4], ['bigHeart', 4]], count: 34, shows: ['umbrellaLeaf', 'bigPaddle', 'bigHeart'] },
  { label: 'Monsoon forest', mix: [['canopyTree', 9], ['fanPalm', 1], ['bamboo', 4]], count: 60, shows: ['bamboo', 'fanPalm'] },
  { label: 'Cloud forest', mix: [['mossyTree', 8], ['treeFern', 3]], count: 60, shows: ['mossyTree', 'treeFern'] },
  { label: 'Beach, warm', mix: [['palm', 10], ['beachCreeper', 6], ['driftwood', 3], ['weedLine', 4]], count: 30, shows: ['palm', 'beachCreeper', 'driftwood', 'weedLine'] },
  { label: "A salt flat's rim", mix: [['glasswort', 10]], count: 70, shows: ['glasswort'] },
  { label: 'Tundra, wet', mix: [['cottonGrass', 10], ['dwarfShrub', 4], ['cushion', 2]], count: 80, shows: ['cottonGrass'] },
  { label: 'Steppe', mix: [['featherGrass', 12], ['tussock', 4], ['tumbleweed', 1]], count: 90, shows: ['featherGrass', 'tumbleweed'] },
  { label: 'High moor of the hot belt', mix: [['giantRosette', 8], ['tussock', 6], ['cushion', 2]], count: 50, shows: ['giantRosette'] },
  { label: 'Mediterranean', mix: [['olive', 5], ['stonePine', 2], ['cypress', 2], ['gorse', 4], ['laurel', 1]], count: 40, shows: ['olive', 'stonePine', 'cypress'] },
  { label: 'Evergreen forest', mix: [['laurel', 6], ['gum', 3], ['flowerBush', 3], ['bracken', 3]], count: 50, shows: ['laurel', 'gum', 'flowerBush'] },
  { label: 'Heath', mix: [['heather', 12], ['gorse', 3], ['bracken', 3], ['birch', 1, 0.6]], count: 80, shows: ['heather', 'gorse', 'bracken'] },
  { label: 'Temperate rainforest', mix: [['giantFir', 5], ['mossMaple', 3], ['fern', 6], ['log', 2]], count: 50, shows: ['giantFir', 'mossMaple'] },
  { label: 'Marsh', mix: [['reed', 10], ['cattail', 6], ['iris', 3], ['willow', 1]], count: 70, shows: ['reed', 'cattail', 'iris'] },
  { label: 'Swamp forest', mix: [['swampCypress', 6], ['lilyPad', 4], ['iris', 2]], count: 40, shows: ['swampCypress', 'lilyPad'] },
  { label: 'Mangrove', mix: [['mangrove', 8], ['pencilRoots', 4]], count: 40, shows: ['mangrove', 'pencilRoots'] },
  { label: "A river's ribbon", mix: [['poplar', 4], ['willow', 3], ['tamarisk', 3]], count: 40, shows: ['poplar', 'willow', 'tamarisk'] },
  { label: 'Hot marsh', mix: [['papyrus', 8], ['lilyPad', 3]], count: 50, shows: ['papyrus'] },
  { label: 'Salty shallows, microbes alone', mix: [['matStone', 10]], count: 40, shows: ['matStone'] },
  { label: 'A meadow', mix: [['meadowGrass', 14], ['flowerCup', 3], ['flowerUmbel', 2], ['flowerGlobe', 1]], count: 70, shows: ['meadowGrass'] },
  { label: 'An alpine meadow', mix: [['alpineTurf', 14], ['cushion', 3], ['flowerGlobe', 2]], count: 70, shows: ['alpineTurf'] },
  { label: 'A salt marsh', mix: [['saltGrass', 12], ['glasswort', 4]], count: 60, shows: ['saltGrass'] },
];
const woodOf = (kind: KindName) => WOODS.find((w) => w.shows?.includes(kind)) ?? WOODS.find((w) => w.mix.some(([k]) => k === kind))!;

/** A man, 1.8 m, for the trees' size: drawn as the grass is, in red. */
export function aMan(): Tree {
  const out: number[] = [];
  const corner = (p: V3, n: V3) => out.push(...p, ...n, 0.72, 0.2, 0.16, 10, 0, 0);
  const ring = (y0: number, y1: number, r0: number, r1: number, sides = 12) => {
    for (let i = 0; i < sides; i++) {
      const [a, b] = [(i / sides) * 2 * Math.PI, ((i + 1) / sides) * 2 * Math.PI];
      const at = (a: number, y: number, r: number): V3 => [Math.cos(a) * r, y, Math.sin(a) * r];
      const n = (a: number): V3 => [Math.cos(a), 0, Math.sin(a)];
      for (const [p, q] of [[at(a, y0, r0), n(a)], [at(b, y0, r0), n(b)], [at(b, y1, r1), n(b)], [at(a, y0, r0), n(a)], [at(b, y1, r1), n(b)], [at(a, y1, r1), n(a)]] as [V3, V3][]) corner(p, q);
    }
  };
  ring(0, 0.85, 0.13, 0.17);
  ring(0.85, 1.45, 0.17, 0.2);
  ring(1.45, 1.5, 0.2, 0.06);
  ring(1.5, 1.62, 0.1, 0.12);
  ring(1.62, 1.8, 0.12, 0.02);
  const full = new Float32Array(out);
  return { full, mid: full, bark: [0.5, 0.2, 0.15], crown: [0, 1, 0], crownSize: [0.3, 0.9, 0.3], centre: [0, 0.9, 0], radius: 1, limbs: [] };
}
const MAN = aMan();

/** What a show needs grown: its trees by their keys. */
type Want = { key: string; grow: () => Promise<Tree> };
const kindWant = (kind: KindName, age: number): Want => ({ key: `${kind} ${age}`, grow: () => growKind(kind, age) });
function wanted(show: FloraShow): Want[] {
  const { kind, age } = show;
  if (show.show === 'alone') return [kindWant(kind, age)];
  if (show.show === 'ages' || show.show === 'today') {
    const ages = [0, 1, 2].map((a) => kindWant(kind, a));
    return show.show === 'today' && (TREE_NAMES as readonly string[]).includes(kind) ? [{ key: `today ${kind}`, grow: () => growTree(kind as TreeName, 0) }, ...ages] : ages;
  }
  if (show.show === 'family') return KIND_NAMES.filter((k) => KINDS[k].family === KINDS[kind].family).map((k) => kindWant(k, 1));
  return woodOf(kind).mix.flatMap(([k]) => [0, 1, 2].map((a) => kindWant(k, a)));
}

/** A wood's trees on a disc of 34 m (62 of them, some 170 a hectare, unless it says), none nearer another than half their crowns, each of its kind by the mix, its age, size and turn. */
type InWood = { kind: KindName; age: number; at: [number, number]; size: number; turn: number };
const woods = new Map<string, readonly InWood[]>();
function aWood(kind: KindName): readonly InWood[] {
  const wood = woodOf(kind);
  let made = woods.get(wood.label);
  if (!made) woods.set(wood.label, (made = plant(wood.mix, wood.count ?? 62, wood.scale ?? 1)));
  return made;
}
function plant(mix: (typeof WOODS)[number]['mix'], count: number, scale: number): InWood[] {
  let s = 7;
  const r = () => (s = (s * 16807) % 2147483647) / 2147483647;
  const all = mix.reduce((n, [, k]) => n + k, 0);
  const out: InWood[] = [];
  for (let tries = 0; tries < 6000 && out.length < count; tries++) {
    const a = r() * 2 * Math.PI, d = 34 * Math.sqrt(r());
    const at: [number, number] = [Math.cos(a) * d, Math.sin(a) * d];
    let pick = r() * all, which = mix[0]![0], kindScale = mix[0]![2] ?? 1;
    for (const [k, n, s] of mix) if ((pick -= n) < 0) { which = k; kindScale = s ?? 1; break; }
    const roll = r();
    const age = roll < 0.3 ? 0 : roll < 0.82 ? 1 : 2;
    const size = (0.75 + 0.45 * r()) * scale * kindScale;
    const reach = (KINDS[which].wide / 2) * size * (age === 0 ? 0.45 : 1);
    if (out.every((o) => Math.hypot(o.at[0] - at[0], o.at[1] - at[1]) > 0.5 * (reach + (KINDS[o.kind].wide / 2) * o.size * (o.age === 0 ? 0.45 : 1)))) out.push({ kind: which, age, at, size, turn: r() * 6.28 });
  }
  return out;
}

const lookOf = (kind: KindName, season: number): Look => KINDS[kind].year[season] ?? EVEN;
/** How high a tree is and how far its crown reaches out from its trunk, m (worked out once). */
const sizes = new WeakMap<Tree, { high: number; reach: number }>();
export function sizeOf(t: Tree) {
  let size = sizes.get(t);
  if (!size) {
    size = { high: 0, reach: 0 };
    for (let i = 0; i < t.full.length; i += STRIDE) {
      size.high = Math.max(size.high, t.full[i + 1]!);
      size.reach = Math.max(size.reach, Math.hypot(t.full[i]!, t.full[i + 2]!));
    }
    sizes.set(t, size);
  }
  return size;
}

/** Where the show's trees stand, each as it is to be drawn. */
function planted(show: FloraShow, trees: ReadonlyMap<string, Tree>, eye: readonly number[]): Planted[] {
  const get = (key: string) => trees.get(key);
  const out: Planted[] = [];
  const place = (tree: Tree | undefined, at: [number, number], look: Look, extra: Partial<Planted> = {}) => {
    if (!tree) return;
    const size = extra.size ?? 1;
        const levels = show.drawn === 'distance' ? levelsAt(Math.hypot(eye[0]! - at[0], eye[1]! - tree.centre[1] * size, eye[2]! - at[1]) / size) : [{ level: show.drawn, shown: [0, 1] as const }];
    for (const { level, shown } of levels) out.push({ tree, level, shown, at, look, ...extra });
  };
  const row = (all: { tree: Tree | undefined; look: Look }[]) => {
        const widths = all.map(({ tree }) => (tree ? sizeOf(tree).reach + 1 : 0));
    let x = -widths.reduce((s, w) => s + w, 0);
    all.forEach(({ tree, look }, i) => {
      x += widths[i]!;
      place(tree, [x, 0], look);
      x += widths[i]!;
    });
    return x;
  };
  const look = lookOf(show.kind, show.season);
  if (show.show === 'alone') place(get(`${show.kind} ${show.age}`), [0, 0], look);
  else if (show.show === 'ages' || show.show === 'today') row([...(show.show === 'today' ? [{ tree: get(`today ${show.kind}`), look: EVEN }] : []), ...[0, 1, 2].map((a) => ({ tree: get(`${show.kind} ${a}`), look }))]);
  else if (show.show === 'family') row(KIND_NAMES.filter((k) => KINDS[k].family === KINDS[show.kind].family).map((k) => ({ tree: get(`${k} 1`), look: lookOf(k, show.season) })));
  else for (const t of aWood(show.kind)) place(get(`${t.kind} ${t.age}`), t.at, lookOf(t.kind, show.season), { size: t.size, turn: t.turn });
  out.push({ tree: MAN, level: 'full', at: show.show === 'wood' ? [0, 36] : [-2, (show.show === 'alone' ? KINDS[show.kind].wide * 0.55 : 6) + 1], look: EVEN });
  return out;
}

export function KindModel({ orbit, stage, from, show, told }: { orbit: RefObject<Orbit>; stage: Stage; from: (o: Orbit) => V3; show: FloraShow; told: (facts: string) => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const [trees, setTrees] = useState<ReadonlyMap<string, Tree>>(new Map());
  const wants = useMemo(() => wanted(show), [show]);
  useEffect(() => {
    let gone = false;
    for (const w of wants) void w.grow().then((t) => !gone && setTrees((m) => (m.get(w.key) === t ? m : new Map(m).set(w.key, t))));
    return () => {
      gone = true;
    };
  }, [wants]);
  const missing = wants.filter((w) => !trees.has(w.key)).length;
  useEffect(() => {
    if (missing) return told(`Growing ${missing === 1 ? 'the tree' : `${missing} trees`}…`);
    const line = (key: string, label: string) => {
            const t = trees.get(key);
      if (!t) return '';
      const { high, reach } = sizeOf(t);
      return `${label}: ${high.toFixed(1)} m high, ${(2 * reach).toFixed(1)} m wide; ${(t.full.length / 36).toLocaleString('en')} triangles in full, ${(t.mid.length / 36).toLocaleString('en')} at its middle level.`;
    };
    if (show.show === 'alone') told(line(`${show.kind} ${show.age}`, AGES[show.age]!));
    else if (show.show === 'ages' || show.show === 'today') told([show.show === 'today' ? line(`today ${show.kind}`, "Play in 3D's today") : '', ...[0, 1, 2].map((a) => line(`${show.kind} ${a}`, AGES[a]!))].filter(Boolean).join(' '));
    else if (show.show === 'family') told(KIND_NAMES.filter((k) => KINDS[k].family === KINDS[show.kind].family).map((k) => line(`${k} 1`, KINDS[k].label)).join(' '));
    else told(`${woodOf(show.kind).label}: ${aWood(show.kind).length} trees on a disc of 34 m, some ${Math.round(aWood(show.kind).length / 0.363)} a hectare, of every ten 3 young, 5 grown and 2 old, each 0.75 to 1.2 times its shape's size.`);
  }, [trees, missing, show, told]);
  useGlCanvas(
    holder,
    (target) => TreeRenderer.create(target, true),
    (r) => {
      const o = orbit.current;
      const { eye, right, up, back } = eyeOf(o);
      r.draw(planted(show, trees, eye), { eye, right, up, back, focal: focalOf(stage) }, stage, window.devicePixelRatio || 1, from(o));
    },
    'model viewer',
  );
  return (
    <>
      <div ref={holder} />
      {missing > 0 && <p className="models-growing">Growing the trees…</p>}
    </>
  );
}

/** Where to look from for a show: far enough to see it all. */
export function floraView(show: FloraShow): Orbit {
    const high = KINDS[show.kind].high[show.show === 'alone' ? show.age : 2] ?? 20;
  if (show.show === 'family') return { round: 0, lift: 0.1, far: 115, at: [0, 9, 0] };
  if (show.show === 'wood') return { round: 0.4, lift: 0.18, far: 105, at: [0, 6, 0] };
  if (show.show === 'alone') return { round: 0.55, lift: 0.1, far: Math.max(6, high * 1.9), at: [0, high * 0.48, 0] };
      // (Its three ages in a row, some 2.8 times its grown crown wide, and Play in 3D's beside them: far enough for all.)
  const row = KINDS[show.kind].wide * (show.show === 'today' ? 3.6 : 2.8) + 8;
  return { round: 0, lift: 0.08, far: Math.max(9, high * 2.4, row * 1.25), at: [0, high * 0.45, 0] };
}

/** Its choices. A new tree, age or way of showing them seen whole (`orbit`); in a row of the family or in a wood, the eye stays where it is. */
export function KindPanel({ show, set: setShow, orbit, facts }: { show: FloraShow; set: (show: FloraShow) => void; orbit: RefObject<Orbit>; facts: string }) {
  const set = (next: FloraShow) => {
    const whole = next.show === 'family' || next.show === 'wood';
        if (next.show !== show.show || (!whole && (next.kind !== show.kind || next.age !== show.age))) orbit.current = floraView(next);
    // (In the address as well: the page opened again, or reloaded as its code changes, shows the same.)
    history.replaceState(null, '', `?${new URLSearchParams({ model: 'flora', kind: next.kind, age: String(next.age), season: String(next.season), show: next.show, drawn: next.drawn })}`);
    setShow(next);
  };
  const calendar = SEASONS[KINDS[show.kind].calendar];
  const pick = (label: string, value: string | number, all: readonly (readonly [string | number, string])[], on: (v: string) => void) => (
    <label>
      {label}
      <select value={value} onChange={(e) => on(e.target.value)}>
        {all.map(([id, name]) => (
          <option key={id} value={id}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
  return (
    <fieldset>
      <legend>The flora's trees</legend>
      <label>
        Which
        <select value={show.kind} onChange={(e) => set({ ...show, kind: e.target.value as KindName })}>
          {FAMILIES.map((family, f) => (
            <optgroup key={family} label={family}>
              {KIND_NAMES.filter((k) => KINDS[k].family === f).map((k) => (
                <option key={k} value={k}>
                  {KINDS[k].label}
                </option>
              ))}
            </optgroup>
          ))}
        </select>
      </label>
      {pick('Its age', show.age, AGES.map((a, i) => [i, a] as const), (v) => set({ ...show, age: Number(v) }))}
      {pick('Its season', show.season, calendar.map((s, i) => [i, s] as const), (v) => set({ ...show, season: Number(v) }))}
      {pick('Shown', show.show, (Object.entries(SHOWS) as [Shown, string][]).filter(([id]) => id !== 'today' || (TREE_NAMES as readonly string[]).includes(show.kind)), (v) => set({ ...show, show: v as Shown }))}
      {pick('Drawn', show.drawn, Object.entries(DRAWN), (v) => set({ ...show, drawn: v as FloraShow['drawn'] }))}
      <p className="models-facts">{facts}</p>
    </fieldset>
  );
}
