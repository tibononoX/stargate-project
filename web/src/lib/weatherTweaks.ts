// The weather set by hand (the scene viewer's weather editor; the owner's request, 2026-12-05): any of the numbers the
// weather and its clouds are made of, each set over what the planet's weather (or the kind picked) gives. In two
// steps, as the scene makes them: the weather's own parts and cloud layers (shared weather.ts), from which the decks
// and the clouds that rise are made (lib/skyDecks.ts decksOf); then any of those set too. One list says each
// number's name, its range and step (the viewer's sliders), and is what a preset or a link is checked against. Pure.
import type { Weather } from '@stargate/shared';
import type { Among } from './among.ts';
import type { Deck, Decks } from './skyDecks.ts';

export type TweakGroup = 'weather' | 'layers' | 'low' | 'mid' | 'high' | 'heaps' | 'lenses' | 'sky' | 'among' | 'ground';

/** A number that can be set: where it is (`group.key`), its name, its range and step, how it is shown. */
export type TweakDef = { group: TweakGroup; key: string; label: string; min: number; max: number; step: number; unit: '%' | 'km' | '×' | 'km/s' | '°C' | '' };

const part = (group: TweakGroup, key: string, label: string, unit: TweakDef['unit'] = '%', min = 0, max = 1, step = 0.01): TweakDef => ({ group, key, label, min, max, step, unit });

const deck = (group: 'low' | 'mid' | 'high', heights: [number, number], cells: [number, number]): TweakDef[] => [
  part(group, 'height', 'Height', 'km', heights[0], heights[1], 0.1),
  part(group, 'cover', 'Cover'),
  part(group, 'cell', 'Cell size', 'km', cells[0], cells[1], 0.1),
  part(group, 'stretch', 'Stretched along the wind', '×', 1, 20, 0.1),
  part(group, 'lumps', 'Lumps where whole'),
  part(group, 'soft', 'Soft edges', '', 0.01, 0.3, 0.005),
  part(group, 'dark', 'Dark base'),
  part(group, 'opacity', 'Opacity'),
  ...(group === 'low' ? [part(group, 'ragged', 'Ragged base (scud)')] : []),
];

/** Every number the weather editor sets, in the order it shows them. */
export const TWEAKS: readonly TweakDef[] = [
  part('weather', 'cover', 'Cloud cover'),
  part('weather', 'rain', 'Rain'),
  part('weather', 'snow', 'Snow'),
  part('weather', 'sleet', 'Sleet'),
  part('weather', 'hail', 'Hail'),
  part('weather', 'fog', 'Fog'),
  part('weather', 'dust', 'Blown dust'),
  part('weather', 'ash', 'Falling ash'),
  part('weather', 'wind', 'Wind'),
  part('weather', 'dark', 'Darkness'),
  part('weather', 'lightning', 'Lightning'),
  part('layers', 'high', 'High (cirrus, veils)'),
  part('layers', 'mid', 'Middle (altocumulus, altostratus)'),
  part('layers', 'low', 'Low (stratocumulus, stratus)'),
  part('layers', 'convective', 'Rising (cumulus to storms)'),
  ...deck('low', [0.2, 6], [0.2, 10]),
  ...deck('mid', [1, 15], [0.2, 20]),
  ...deck('high', [3, 30], [0.5, 40]),
  part('sky', 'halo', 'Halo round the sun'),
  part('sky', 'amber', 'Amber haze (a Titan’s)'),
  part('heaps', 'base', 'Cloud base', 'km', 0.2, 6, 0.05),
  part('heaps', 'share', 'How many form'),
  part('heaps', 'cell', 'Spacing (one a cell)', 'km', 0.5, 20, 0.1),
  part('heaps', 'top', 'Tallest, over its base', 'km', 0.2, 20, 0.1),
  part('heaps', 'cap', 'Tropopause', 'km', 2, 25, 0.1),
  part('heaps', 'anvil', 'Anvils'),
  part('heaps', 'dark', 'Dark bases'),
  part('lenses', 'share', 'How many'),
  part('lenses', 'height', 'Height', 'km', 1, 15, 0.1),
  // (From 1 km, as it always was: a preset or a link kept with a closer spacing stays valid.)
  part('lenses', 'cell', 'Spacing', 'km', 1, 40, 0.1),
  part('lenses', 'thick', 'Thickness', 'km', 0.05, 2, 0.01),
  part('lenses', 'iris', 'Iridescent', '', 0, 1, 1),
  // Newer numbers last, whatever their group: a link names each by its place in this list.
  part('mid', 'pouches', 'Pouches (mammatus, under a storm’s anvil)'),
  part('heaps', 'rain', 'Rain from the deepest'),
  part('heaps', 'virga', 'Gone before it lands (virga)'),
  part('among', 'bank', 'Cloud along the mountains'),
  part('among', 'cap', 'Caps on the summits'),
  part('among', 'ceiling', 'The overcast over the summits'),
  part('among', 'valley', 'Fog in the valleys'),
  part('among', 'shower', 'Showers far off'),
  part('among', 'snow', 'Of them, snow'),
  part('among', 'shadow', 'Cloud shadows'),
  part('among', 'shaded', 'Of the land, in shadow'),
  part('weather', 'power', 'How strong its weather is', '×', 0.4, 5, 0.1),
  part('ground', 'snow', 'Snow lying'),
  part('ground', 'hail', 'Hail lying'),
  part('weather', 'temperature', 'Temperature', '°C', -80, 60, 1),
  part('ground', 'ice', 'Ice on the puddles'),
];

/** The numbers set by hand, by `group.key` (absent: the weather's own). */
export type WeatherTweaks = Partial<Record<string, number>>;

export const tweakPath = (d: TweakDef) => `${d.group}.${d.key}`;
const BY_PATH = new Map(TWEAKS.map((d) => [tweakPath(d), d]));

/** Whether stored or linked tweaks are ones to draw (anything can be in a browser's storage or a link). */
export function validTweaks(v: unknown): v is WeatherTweaks {
  if (v === undefined) return true;
  if (!v || typeof v !== 'object' || Array.isArray(v)) return false;
  return Object.entries(v).every(([path, n]) => {
    const d = BY_PATH.get(path);
    return d !== undefined && typeof n === 'number' && Number.isFinite(n) && n >= d.min && n <= d.max;
  });
}

/** The tweaks with one number set (a value) or given back to the weather (undefined). */
export function withTweak(t: WeatherTweaks | undefined, d: TweakDef, value: number | undefined): WeatherTweaks {
  const next = { ...t };
  if (value === undefined) delete next[tweakPath(d)];
  else next[tweakPath(d)] = Math.min(d.max, Math.max(d.min, value));
  return next;
}

/** The tweaks with one number given back to the weather. */
export function withoutTweak(t: WeatherTweaks | undefined, d: TweakDef): WeatherTweaks {
  const { [tweakPath(d)]: _gone, ...rest } = t ?? {};
  return rest;
}

/** The tweaks with a whole group given back to the weather. */
export function withoutGroup(t: WeatherTweaks | undefined, group: TweakGroup): WeatherTweaks {
  return Object.fromEntries(Object.entries(t ?? {}).filter(([path]) => !path.startsWith(`${group}.`)));
}

/** Whether any number of these groups is set. */
export const groupSet = (t: WeatherTweaks | undefined, ...groups: TweakGroup[]) => Object.keys(t ?? {}).some((p) => groups.some((g) => p.startsWith(`${g}.`)));

const pick = (t: WeatherTweaks, group: TweakGroup): Record<string, number> => {
  const out: Record<string, number> = {};
  for (const [path, v] of Object.entries(t)) if (v !== undefined && path.startsWith(`${group}.`)) out[path.slice(group.length + 1)] = v;
  return out;
};

/** The weather with its own parts and cloud layers as set (the decks are then made from them). */
export function tweakWeather(w: Weather, t: WeatherTweaks | undefined): Weather {
  if (!t || Object.keys(t).length === 0) return w;
  return { ...w, ...pick(t, 'weather'), layers: { ...w.layers, ...pick(t, 'layers') } };
}

/** The decks and the clouds that rise with what is set of them. */
export function tweakDecks(d: Decks, t: WeatherTweaks | undefined): Decks {
  if (!t || Object.keys(t).length === 0) return d;
  const deckOf = (k: 'low' | 'mid' | 'high'): Deck => ({ ...d[k], ...pick(t, k) });
  const sky = pick(t, 'sky');
  const lenses = pick(t, 'lenses');
  const { iris, ...lensNumbers } = lenses;
  return {
    ...d,
    low: deckOf('low'),
    mid: deckOf('mid'),
    high: deckOf('high'),
    halo: sky.halo ?? d.halo,
    amber: sky.amber ?? d.amber,
    convection: { ...d.convection, ...pick(t, 'heaps') },
    lenses: { ...d.lenses, ...lensNumbers, ...(iris === undefined ? {} : { iris: iris >= 0.5 }) },
  };
}

/** What hangs among the mountains (lib/among.ts) with what is set of it. */
export function tweakAmong(a: Among, t: WeatherTweaks | undefined): Among {
  return t && groupSet(t, 'among') ? { ...a, ...pick(t, 'among') } : a;
}

/** What lies on the ground (shared ground.ts) with what is set of it. */
export function tweakGround<S extends { snow: number; hail: number; ice: number }>(soil: S, t: WeatherTweaks | undefined): S {
  return t && groupSet(t, 'ground') ? { ...soil, ...pick(t, 'ground') } : soil;
}

/** What a number is now, set or the weather's own: from the weather (its parts and layers), the decks, what hangs among the mountains or what lies on the ground. */
export function tweakValueIn(d: TweakDef, w: Weather, decks: Decks, among: Among, ground: { snow: number; hail: number; ice: number }): number {
  switch (d.group) {
    case 'ground':
      return ground[d.key as keyof typeof ground];
    case 'among':
      return among[d.key as keyof Among];
    case 'weather':
      return w[d.key as keyof Weather] as number;
    case 'layers':
      return w.layers[d.key as keyof Weather['layers']];
    case 'low':
    case 'mid':
    case 'high':
      return decks[d.group][d.key as keyof Deck] as number;
    case 'sky':
      return d.key === 'halo' ? decks.halo : decks.amber;
    case 'heaps':
      return decks.convection[d.key as keyof Decks['convection']] as number;
    case 'lenses':
      return d.key === 'iris' ? (decks.lenses.iris ? 1 : 0) : (decks.lenses[d.key as keyof Decks['lenses']] as number);
  }
}

/** A number as its slider shows it. */
export function tweakShown(d: TweakDef, v: number): string {
  if (d.unit === '%') return `${Math.round(v * 100)} %`;
  if (d.unit === 'km') return `${v < 1 ? +v.toFixed(2) : +v.toFixed(1)} km`;
  if (d.unit === '×') return `× ${+v.toFixed(1)}`;
  if (d.unit === '°C') return `${Math.round(v)} °C`;
  return d.key === 'iris' ? (v >= 0.5 ? 'yes' : 'no') : String(+v.toFixed(3));
}

/** The tweaks in a short link (`#` part, the scene viewer's): `t`, then each as its index in TWEAKS, `p`, its value. */
export function tweakFields(t: WeatherTweaks | undefined): string[] {
  const items = TWEAKS.flatMap((d, i) => {
    const v = t?.[tweakPath(d)];
    return v === undefined ? [] : [`${i}p${+v.toPrecision(4)}`];
  });
  return items.length ? ['t', ...items] : [];
}

/** A short link's tweaks back from its fields (each `NpV`), or null if one isn't a tweak to draw. */
export function tweaksOfFields(fields: readonly string[]): WeatherTweaks | null {
  const out: WeatherTweaks = {};
  for (const f of fields) {
    const m = /^(\d+)p(-?[0-9.]+(?:e-?[0-9]+)?)$/.exec(f);
    const d = m ? TWEAKS[Number(m[1])] : undefined;
    if (!m || !d) return null;
    out[tweakPath(d)] = Number(m[2]);
  }
  return validTweaks(out) ? out : null;
}
