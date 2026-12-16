// The tree maker's world and place (docs/SEEDED_TREES_PLAN.md, phase 2): the Earth, a real world by its seed (its own lands to choose from), or one's own by its numbers,
// each number with what it did to its trees under it (world.ts saidOf).
import { useEffect, useState, type ReactNode } from 'react';
import type { Cover } from '../camera/cover.ts';
import { coverFor, standingShare } from './cast.ts';
import type { PatchAsk, Stands } from './patch.ts';
import type { RealWorld } from './realWorld.ts';
import { CLIMATES, type ClimateName } from './species.ts';
import { EARTH, meanOf, saidOf, type Four, type TreePlace, type TreeWorld } from './world.ts';

export const WORLDS = { earth: 'The Earth', real: 'A real world, by its seed', own: 'A world of your own' } as const;
/** A place by six numbers: °C at its summer's middle and its winter's, its rain then (a year's rate, m), its wind, how far apart its trees stand. */
export type OwnPlace = { summer: number; winter: number; wetSummer: number; wetWinter: number; wind: number; open: number };
export type Where = { world: keyof typeof WORLDS; of: number; land: string; numbers: TreeWorld; place: ClimateName | 'own'; own: OwnPlace };

const mid = (a: number, b: number) => (a + b) / 2;
export const placeFrom = (o: OwnPlace): TreePlace => {
  const warmth: Four = [o.summer, mid(o.summer, o.winter) + 0.5, o.winter, mid(o.summer, o.winter) - 0.5];
  // (What the air could dry up, by its warmth: 0.5 m a year at 5 °C, 1.4 at 26.)
  return { warmth, rain: [o.wetSummer, mid(o.wetSummer, o.wetWinter), o.wetWinter, mid(o.wetSummer, o.wetWinter)], drying: Math.min(1.9, Math.max(0.2, 0.3 + 0.042 * meanOf(warmth))), wind: o.wind, open: o.open };
};
export const ownFrom = (p: TreePlace): OwnPlace => ({ summer: p.warmth[0], winter: p.warmth[2], wetSummer: p.rain[0], wetWinter: p.rain[2], wind: p.wind, open: p.open });

type Row = readonly [label: string, min: number, max: number, step: number, tip: string];
export const WORLD_ROWS: Record<Exclude<keyof TreeWorld, 'mass'>, Row> = {
  gravity: ['Gravity, g', 0.4, 2.5, 0.01, 'What it pulls. Heavy: stout trunks, short steep boughs, narrow crowns. Light: wide airy crowns, and the tallest giants where it is wet and calm.'],
  oxygen: ['Oxygen, share of the air', 0.1, 0.33, 0.005, 'More makes trees lower, not bigger: it gets in the way of growing, and wood burns more easily. Under 0.18 nothing burns, and woods grow old and mossy.'],
  co2: ['Carbon dioxide, parts in a million', 150, 6000, 50, 'More of it grows them faster, hardly taller. Ours is 420.'],
  pressure: ['Air, bar', 0.4, 3, 0.05, 'Thick air pushes harder in the wind: lower, stouter trees.'],
  star: ['Its star, K', 2600, 9000, 50, 'It sets the colour of every leaf of the world: violet under a red dwarf, wine under an orange star, green near our Sun, olive and brown under hotter ones. Red stars give less light that leaves can use.'],
  sun: ['Its sunlight, times ours', 0.3, 1.7, 0.01, 'Dim: open woods, dark thin leaves. Strong: deep crowns, small thick leaves, paler.'],
  harsh: ['Flares reaching its ground', 0, 1, 0.05, 'From an unquiet star, with little field or air to stop them: more species waxy, silver-haired or red-leaved.'],
};
export const PLACE_ROWS: Record<keyof OwnPlace, Row> = {
  summer: ['Summer, °C', -5, 40, 0.5, "The warmth at its summer's middle."],
  winter: ['Winter, °C', -40, 35, 0.5, "The warmth at its winter's middle. Under 5 °C for long, most species shed their leaves for it."],
  wetSummer: ['Rain in summer, m a year', 0, 4, 0.05, 'How hard it rains then, as a whole year of it would make.'],
  wetWinter: ['Rain in winter, m a year', 0, 4, 0.05, 'The same in winter. A long dry season, and many species shed their leaves for it.'],
  wind: ['Wind, m/s', 0, 12, 0.5, 'Hard wind keeps trees low and stout, their leaves small.'],
  open: ['Trees far apart', 0, 1, 0.01, 'Close, they grow tall and slim with high crowns; alone, low and broad.'],
};

/** What the lands' worker answers (worldWorker.ts), made in one of its own; none while it is made. `key`: what tells one ask from another. */
function useAnswer<A, T>(ask: A | null, key: string): T | null {
  const [made, setMade] = useState<{ key: string; is: T } | null>(null);
  useEffect(() => {
    if (ask === null) return;
    const worker = new Worker(new URL('./worldWorker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = ({ data }: MessageEvent<T>) => {
      setMade({ key, is: data });
      worker.terminate();
    };
    const wait = setTimeout(() => worker.postMessage(ask), 150);
    return () => {
      clearTimeout(wait);
      worker.terminate();
    };
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  return ask !== null && made?.key === key ? made.is : null;
}
/** A real world's numbers and lands. */
export const useRealWorld = (seed: number | null) => useAnswer<number, RealWorld>(seed, String(seed));
/** Where a patch's trees stand. */
export const usePatch = (ask: PatchAsk | null) => useAnswer<PatchAsk, Stands[]>(ask, JSON.stringify(ask));

/** Where they grow: the world, the place, the world's number (its own species); the land it is in the game, how many of that land's trees stand. */
export type Here = { world: TreeWorld; place: TreePlace; number: number; cover: Cover; share: number };
export const hereOn = (world: TreeWorld, place: TreePlace, number: number, cover?: Cover): Here => ({ world, place, number, cover: cover ?? coverFor(place), share: standingShare(world, place, !!cover) });
/** The world and the place asked for; none while a real world is made, or where it has no trees. */
export function whereNow(w: Where, real: RealWorld | null): Here | null {
  if (w.world === 'real') {
    const land = real?.lands.find((l) => l.cover === w.land) ?? real?.lands[0];
    return real && land ? hereOn(real.world, land.place, w.of, land.cover) : null;
  }
  return hereOn(w.world === 'own' ? w.numbers : EARTH, w.place === 'own' ? placeFrom(w.own) : CLIMATES[w.place], 0);
}

type Choose = <T extends string | number>(label: string, value: T, all: readonly (readonly [T, string])[], on: (v: T) => void, tip?: string) => ReactNode;
type Slide = (label: string, value: number, range: readonly [number, number, number], on: (v: number) => void, tip?: string, mine?: boolean) => ReactNode;
export function WorldPanel({ w, real, set, choose, slide }: { w: Where; real: RealWorld | null; set: (next: Partial<Where>) => void; choose: Choose; slide: Slide }) {
  const here = whereNow(w, real), said = here ? saidOf(here.world, here.place) : [];
  const step = (by: number) => set({ of: Math.max(0, w.of + by), land: '' });
  return (
    <>
      {choose('World', w.world, Object.entries(WORLDS) as [keyof typeof WORLDS, string][], (world) => set({ world }), "A world's gravity, air and star change every species on it: how high, how stout, how wide, the colour of its leaves.")}
      {w.world === 'real' && (
        <>
          <div className="maker-seed">
            <label>
              Its seed
              <input type="number" min={0} value={w.of} onChange={(e) => set({ of: Math.max(0, Math.round(Number(e.target.value)) || 0), land: '' })} />
            </label>
            <button type="button" onClick={() => step(-1)} aria-label="The world before">
              ‹
            </button>
            <button type="button" onClick={() => step(1)} aria-label="The next world">
              ›
            </button>
          </div>
          {!real && <p className="maker-none">Making its map…</p>}
          {real?.none && <p className="maker-none">{real.none}.</p>}
          {real && real.lands.length > 0 && choose('Its land', real.lands.some((l) => l.cover === w.land) ? w.land : real.lands[0]!.cover, real.lands.map((l) => [l.cover as string, `${l.cover[0]!.toUpperCase()}${l.cover.slice(1)}, ${(100 * l.share).toFixed(0)} % of it`] as const), (land) => set({ land }), 'The lands of this world where trees stand, each at its usual climate, read off its map.')}
          {said.length > 0 && (
            <ul className="maker-said">
              {said.map((s) => (
                <li key={s.key}>
                  <b>{s.what}</b> <span>{s.did}</span>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
      {w.world === 'own' &&
        (Object.entries(WORLD_ROWS) as [keyof typeof WORLD_ROWS, Row][]).map(([key, [label, min, max, by, tip]]) => {
          const did = said.find((s) => s.key === key)?.did;
          return (
            <div key={key} className="maker-number">
              {slide(label, w.numbers[key], [min, max, by], (v) => set({ numbers: { ...w.numbers, [key]: v } }), tip)}
              {did && <span className="maker-did">{did}</span>}
            </div>
          );
        })}
      {w.world !== 'real' && choose('Where it grows', w.place, [...(Object.entries(CLIMATES).map(([id, c]) => [id, c.label]) as [ClimateName, string][]), ['own', 'A climate of your own'] as const], (place) => set({ place, own: w.place === 'own' || place !== 'own' ? w.own : ownFrom(CLIMATES[w.place]) }), 'The climate leans every number of a species: its height, its leaves, its shape. The same seed elsewhere is another species.')}
      {w.world !== 'real' && w.place === 'own' && (Object.entries(PLACE_ROWS) as [keyof OwnPlace, Row][]).map(([key, [label, min, max, by, tip]]) => <div key={key}>{slide(label, w.own[key], [min, max, by], (v) => set({ own: { ...w.own, [key]: v } }), tip)}</div>)}
    </>
  );
}
