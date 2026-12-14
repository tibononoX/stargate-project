// The 3D planet viewer's panel (docs/PLANET_VIEWER_PLAN.md phase 2; the owner's request, 2026-12-09: "following the 2D viewer's visuals and UI, but
// only modifiable the information relevant to our current planet generation system ... like tilt, rotation speed etc, so I can test the generation
// algorithm with manual parameters"): each number its 3D map is made from (camera/tuning.ts), its seed's until set by hand, in the 2D scene viewer's
// controls (features/world/controls.tsx). Nothing is made of a change until Apply (the owner's request, 2026-12-09: "Don't make the edits from the
// right panel live, only when pressing a new Apply button"): the planet is made again then, its ground from space baked again with it.
import { surfaceTemperature, waterLayer, yearOf, type Regime } from '@stargate/shared';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { Group, Pick, Slider } from '../../features/world/controls.tsx';
import { orbitOf } from '../camera/climate.ts';
import { ICE_AGES, LIVES, LONG_SEAS, REGIMES, setOnly, tunedWorld, type Tuning, type TuningKey } from '../camera/tuning.ts';
import type { Made } from '../system/made.ts';

/** How many of the numbers differ between two sets of them (each as its seed's where it is not set). */
export function changesOf(a: Tuning, b: Tuning): number {
  const [x, y] = [setOnly(a) as Record<string, unknown>, setOnly(b) as Record<string, unknown>];
  return new Set([...Object.keys(x), ...Object.keys(y)].filter((k) => x[k] !== y[k])).size;
}
const NUMBERS = ['radius', 'dayHours', 'tilt', 'eccentricity', 'insolation', 'pressure', 'warmth', 'water', 'age'] as const satisfies readonly TuningKey[];
const WORDS = { life: LIVES, regime: REGIMES, iceAges: ICE_AGES, longSea: LONG_SEAS } as const;

/** What the address sets by hand (unknown or out of place values left out). */
export function tuningFrom(q: URLSearchParams): Tuning {
  const t: Record<string, unknown> = {};
  for (const k of NUMBERS) {
    const v = q.get(k);
    if (v !== null && v !== '' && Number.isFinite(Number(v))) t[k] = Number(v);
  }
  for (const [k, list] of Object.entries(WORDS)) {
    const v = q.get(k);
    if (v && (list as readonly string[]).includes(v)) t[k] = v;
  }
  const r = q.get('retrograde');
  if (r === '1' || r === '0') t.retrograde = r === '1';
  return t as Tuning;
}
/** What is set by hand, for the address. */
export function tuningQuery(t: Tuning): Record<string, string> {
  return Object.fromEntries(Object.entries(setOnly(t)).map(([k, v]) => [k, typeof v === 'boolean' ? (v ? '1' : '0') : String(v)]));
}

/** Each number as its seed has it, the others as they are set: what a control shows while it is not set, and goes back to. */
export function ownOf(seed: number, tuning: Tuning, made: Made | null) {
  const without = (k: TuningKey) => {
    const t = { ...tuning };
    delete t[k];
    return tunedWorld(seed, t);
  };
  const watered = without('water');
  const history = made?.map.history;
  return {
    radius: without('radius').body.radius,
    life: without('life').body.life,
    regime: without('regime').body.regime,
    dayHours: without('dayHours').body.dayHours,
    retrograde: without('retrograde').body.retrograde,
    tilt: yearOf(without('tilt').env, seed).tilt,
    eccentricity: orbitOf(seed).eccentricity,
    insolation: without('insolation').env.star.insolation,
    pressure: without('pressure').env.atmosphere.pressure,
    warmth: surfaceTemperature(without('warmth').env),
    water: waterLayer(watered.env, seed, watered.body.regime, watered.body.gravity),
    age: without('age').age,
    // (Its history's, as the map last made has it: known only once made without them set.)
    iceAges: tuning.iceAges === undefined ? history?.iceAges : undefined,
    longSea: tuning.longSea === undefined && history ? ((history.longSea > 0 ? 'high' : history.longSea < 0 ? 'low' : 'level') as (typeof LONG_SEAS)[number]) : undefined,
  };
}

const LIFE_WORDS: Record<(typeof LIVES)[number], string> = { none: 'None', microbial: 'Microbes only', complex: 'Complex: plants on its land' };
const REGIME_WORDS: Record<Regime, string> = {
  plates: 'Plates (Earth)',
  stagnant: 'One lid (Mars)',
  episodic: 'A lid that floods over (Venus)',
  heatpipe: 'Lava everywhere (Io)',
  ice: 'A crust of ice (a Titan)',
  dead: 'Dead, cold inside (the Moon)',
};
const ICE_WORDS: Record<(typeof ICE_AGES)[number], string> = { none: 'None', mild: 'Mild', strong: 'Strong' };
const SEA_WORDS: Record<(typeof LONG_SEAS)[number], string> = { high: 'High (shallow seas on its continents)', level: 'Level', low: 'Low (their shelves partly bare)' };
const hours = (h: number) => (h < 48 ? `${h.toFixed(1)} h` : `${(h / 24).toFixed(h < 240 ? 1 : 0)} days`);
const bar = (p: number) => `${p < 0.1 ? p.toFixed(3) : p < 10 ? p.toFixed(2) : p.toFixed(0)} bar`;

export function TuningPanel({ seed, made, tuning, onTuning }: { seed: number; made: Made | null; tuning: Tuning; onTuning: (t: Tuning) => void }) {
  // What the controls show; the planet is made from them on Apply.
  const [draft, setDraft] = useState<Tuning>(tuning);
  useEffect(() => setDraft(tuning), [tuning]);
  const set = (patch: Partial<Record<TuningKey, Tuning[TuningKey] | undefined>>) => setDraft(setOnly({ ...draft, ...patch } as Tuning));
  const pending = changesOf(draft, tuning);
  const own = useMemo(() => ownOf(seed, draft, made), [seed, draft, made]);
  const id = (name: string) => `planet3d:${name}`;
  const count = Object.keys(draft).length;

  /** A number's slider: its seed's greyed until moved, back to it by its ↺. On a log scale for what spans powers of ten. */
  const number = (k: (typeof NUMBERS)[number], label: string, min: number, max: number, step: number, words: (v: number) => string, log = false) => {
    const value = (draft[k] as number | undefined) ?? (own[k] as number);
    return (
      <Slider
        label={label}
        value={log ? Math.log10(Math.max(1e-9, value)) : value}
        min={log ? Math.log10(min) : min}
        max={log ? Math.log10(max) : max}
        step={step}
        shown={words(value)}
        changed={draft[k] !== undefined}
        own={draft[k] === undefined}
        onReset={() => set({ [k]: undefined })}
        onChange={(v) => set({ [k]: Number((log ? 10 ** v : v).toPrecision(4)) })}
      />
    );
  };
  /** A choice, "as drawn" first (its seed's, named). */
  const choice = <T extends string>(k: TuningKey, label: string, value: T | undefined, options: readonly (readonly [T, string])[], drawn: string | undefined, tip: ReactNode, to: (v: T) => Tuning[TuningKey] = (v) => v as Tuning[TuningKey]) => (
    <Pick
      label={label}
      value={(value ?? '') as T | ''}
      options={[['', drawn ? `As drawn: ${drawn}` : 'As drawn'] as const, ...options]}
      changed={value !== undefined}
      tip={tip}
      onChange={(v) => set({ [k]: v === '' ? undefined : to(v as T) })}
    />
  );

  return (
    <div className="pv-tuning">
      <div className="pv-tuning-head">
        <h2>Its numbers</h2>
        <button type="button" className="link" disabled={!count} onClick={() => set(Object.fromEntries(Object.keys(draft).map((k) => [k, undefined])))} title="Every number back to its seed's">
          Back to its seed's
        </button>
      </div>
      <p className="pv-tuning-note">{count ? `${count} set by hand: the planet is made from them, the rest from its seed.` : 'All as its seed has them: move one, then Apply, to see what it does to the planet.'}</p>
      <div className="pv-apply">
        <button type="button" disabled={!pending} onClick={() => onTuning(draft)} title="Makes the planet again from these numbers, and bakes its ground from space again">
          Apply
        </button>
        <button type="button" className="link" disabled={!pending} onClick={() => setDraft(tuning)} title="The numbers back to those the planet is made from">
          Undo
        </button>
        <span>{pending ? `${pending} change${pending === 1 ? '' : 's'} not applied yet` : 'The planet is made from these.'}</span>
      </div>
      <Group
        id={id('body')}
        title="Its body"
        changed={draft.radius !== undefined || draft.life !== undefined || draft.regime !== undefined}
        tip="Its size sets its gravity: how high its rock can stand (its ranges' and volcanoes' heights), how fast its air thins and cools with height, how much of its water fills its basins. Its life: plants hold its rivers' banks (they meander) and breathe out the rain they get, carrying it further inland. How its crust moves: plates raise ranges where they meet and part in rifts; a lid has broad swells and basins."
      >
        {number('radius', 'Its size, Earth’s radii', 0.3, 2.5, 0.01, (v) => `${v.toFixed(2)} × Earth’s`)}
        {choice('life', 'Its life', draft.life, LIVES.map((l) => [l, LIFE_WORDS[l]] as const), own.life && LIFE_WORDS[own.life], 'What lives on it: plants (complex life) hold its banks and carry its rain inland.')}
        {choice('regime', 'How its crust moves', draft.regime, REGIMES.map((r) => [r, REGIME_WORDS[r]] as const), own.regime && REGIME_WORDS[own.regime], 'Plates raise ranges where they meet and open rifts and oceans where they part, a line of volcanoes along each edge where one dives and its hot spots carried off in chains; a still lid builds its giant volcanoes in one place (Mars), a lid that floods over great low shields (Venus), lava everywhere flat calderas (Io), a crust of ice none.')}
      </Group>
      <Group
        id={id('spin')}
        title="Its spin and orbit"
        changed={draft.dayHours !== undefined || draft.retrograde !== undefined || draft.tilt !== undefined || draft.eccentricity !== undefined}
        tip="Its spin sets its winds: a fast spinner has narrower belts and more storm belts (jets) a hemisphere, a slow one a single great cell, its tropics reaching far towards its poles; backwards, its winds and its coasts' climates swap sides. Its tilt sets its seasons and how far its rain belt follows the sun: a wet season under it, a dry one where it has left; how long its year is sets how deep they go: a year of weeks has hardly any. An eccentric orbit makes one hemisphere's summers short and hot, and its year a little warmer."
      >
        {number('dayHours', 'Its day (one turn)', 2, 6000, 0.01, hours, true)}
        {choice('retrograde', 'Its spin', draft.retrograde === undefined ? undefined : draft.retrograde ? 'back' : 'forward', [['forward', 'Forwards'], ['back', 'Backwards']] as const, own.retrograde ? 'backwards' : 'forwards', 'Backwards, its trade winds blow from the west and its westerlies from the east: its deserts and wet coasts change sides.', (v) => v === 'back')}
        {number('tilt', 'Its axis’s tilt', 0, 90, 0.5, (v) => `${v.toFixed(1)}°`)}
        {number('eccentricity', 'Its orbit’s eccentricity', 0, 0.6, 0.005, (v) => v.toFixed(3))}
      </Group>
      <Group
        id={id('warmth')}
        title="Its warmth and air"
        changed={draft.insolation !== undefined || draft.pressure !== undefined || draft.warmth !== undefined}
        tip="Its sunlight and its air make its warmth (and whether its water is liquid); its mean warmth can be set over them, every latitude as much warmer or colder. Its air's pressure: thicker air carries more heat to its poles (a smaller contrast), damps its seasons, and evaporates a little less."
      >
        {number('insolation', 'Its sunlight, Earth’s', 0.1, 4, 0.01, (v) => `${v.toFixed(2)} × Earth’s`)}
        {number('pressure', 'Its air’s pressure', 0.01, 100, 0.01, bar, true)}
        {number('warmth', 'Its mean warmth', -60, 80, 0.5, (v) => `${v.toFixed(1)} °C`)}
      </Group>
      <Group
        id={id('water')}
        title="Its water and its age"
        changed={draft.water !== undefined || draft.age !== undefined || draft.iceAges !== undefined || draft.longSea !== undefined}
        tip="Its water, as one even layer over it (Earth's some 2.6 km), fills the basins between its continents: how much of it is sea, how deep; with less its land is wider, hardly higher, its rivers wearing it down towards its sea, its ocean floors shallower. Its star's age: how much continent its plates have grown, and how hot it still is inside. Its ice ages wear its ranges down and leave lake districts, fjords and drowned river mouths, and set how deep its shelves end; its seas' long phase floods its continents' low middles, or bares the inner part of its shelves."
      >
        {number('water', 'Its water', 0, 15, 0.05, (v) => `${v.toFixed(2)} km`)}
        {number('age', 'Its star’s age', 0.1, 13, 0.1, (v) => `${v.toFixed(1)} billion years`)}
        {choice('iceAges', 'Its ice ages', draft.iceAges, ICE_AGES.map((k) => [k, ICE_WORDS[k]] as const), own.iceAges && ICE_WORDS[own.iceAges], 'Set by hand, it has them whatever its climate would be.')}
        {choice('longSea', 'Its seas’ long phase', draft.longSea, LONG_SEAS.map((k) => [k, SEA_WORDS[k]] as const), own.longSea && SEA_WORDS[own.longSea], 'Only a world with plates has it.')}
      </Group>
    </div>
  );
}
