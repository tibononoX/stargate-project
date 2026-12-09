// Development page (web/horizon.html via main.tsx, /tools/horizon on the hub): the gate, its wormhole opened and closed with
// their sounds (gateSound.ts; lib/vortex.ts), paused (the space bar), replayed slower, stepped frame by frame, or moved along a timeline, the sound's spectrum on it and when
// each thing happens as keys to drag (SoundTimeline.tsx, the owner's request, 2026-12-07); the opening's
// sliders, folded by phase, each as it looks and as it behaves (the owner's request), each phase played alone if wanted; folded away, a slider or a colour for each setting of the calm surface
// (lib/eventHorizon.ts), and the rest: where the gate stands, its size. The values are kept in this browser and can be copied
// out, to become the defaults. "In 3D" (?3d): the same wormhole, the same sliders, on our gate in the free camera's world, seen from any side (camera/Kawoosh.tsx).
import { memo, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { EventHorizon, OPEN, horizonResolution, type HorizonHandle } from '../features/gate/EventHorizon.tsx';
import { GateArt } from '../features/gate/GateArt.tsx';
import { GateVortex } from '../features/gate/GateVortex.tsx';
import { SaveDefaults } from '../features/SaveDefaults.tsx';
import { HORIZON_COLORS, HORIZON_DEFAULTS, HORIZON_GROUPS, HORIZON_SLIDERS, type Color, type HorizonParams } from '../lib/eventHorizon.ts';
import type { Footing } from '../lib/character/ground.ts';
import { gateLights } from '../lib/gateLight.ts';
import { DEEP, PHASES, VORTEX_DEFAULTS, SHUTS, deepAt, VORTEX_SLIDERS, WHEN, inStep, moveMoments, type Passage, type Phase, type VortexParams, type VortexSlider } from '../lib/vortex.ts';
import { BEHIND, Kawoosh } from './camera/Kawoosh.tsx';
import { GateSound } from './gateSound.ts';
import { SoundTimeline } from './SoundTimeline.tsx';
import { DEFAULT_MOMENTS, KEYS, SPAN, keysOf, moveKey, readKeys, soundAt, withKeys, type Moments } from './timeline.ts';

/** (Its thousands of paths are not gone through again each time the page shows another moment.) */
const StillGate = memo(({ size }: { size: number }) => <GateArt size={size} still />);

const STORE = 'stargate-horizon-tuner';
/** How the wormhole opens and closes: only what is changed from the defaults; and its keys (`opening`, `closing`), when moved. */
const VORTEX_STORE = 'stargate-wormhole-tuner';

/** Where the gate stands: how its vortex is seen. */
const PLACES: Record<string, { footing: Footing; sea: boolean }> = {
  'The SGC (over its ramp)': { footing: 'sgc', sea: false },
  'On a platform': { footing: 'ramp', sea: false },
  'In the ground': { footing: 'buried', sea: false },
  'Under the sea': { footing: 'buried', sea: true },
};
/** A frame of the game's, ms. */
const FRAME = 1000 / 60;
/** The slowest it is replayed, of its own pace. */
const SLOWEST = 0.1;

const BACKDROPS: Record<string, string> = {
  Studio: 'radial-gradient(ellipse at 50% 40%, #b8bcc4 0%, #8a8e96 60%, #5d6168 100%)',
  Dark: '#16181c',
  Sky: 'linear-gradient(#7fb2e5, #cfe3f5 70%, #c9b48a 70%, #a98f62)',
  Night: 'linear-gradient(#05070f, #141c33 70%, #1d1a16 70%, #0d0c0a)',
};

const toHex = (c: Color) => `#${c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, '0')).join('')}`;
const fromHex = (hex: string): Color => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as Color;
const round = (v: number) => Math.round(v * 1000) / 1000;

/** RGB (0-1) to hue (0-360), saturation and lightness (0-100), and back. */
function toHsl([r, g, b]: Color): [number, number, number] {
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return [0, 0, l * 100];
  const s = d / (1 - Math.abs(2 * l - 1));
  const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, s * 100, l * 100];
}
function fromHsl([h, s, l]: [number, number, number]): Color {
  const S = s / 100;
  const L = l / 100;
  const k = (n: number) => (n + h / 30) % 12;
  const a = S * Math.min(L, 1 - L);
  const f = (n: number) => L - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return [f(0), f(8), f(4)];
}

/** Hues from cyan to deep blue only: the event horizon is blue. */
const HUE_MIN = 180;
const HUE_MAX = 240;

const HSL_SLIDERS = [
  { label: 'Hue', min: HUE_MIN, max: HUE_MAX, step: 0.1, unit: '°' },
  { label: 'Saturation', min: 0, max: 100, step: 0.25, unit: '%' },
  { label: 'Lightness', min: 0, max: 100, step: 0.1, unit: '%' },
] as const;

/** A colour's HSL, its hue held to the blues (a grey's hue means nothing, so it starts in the middle). */
function blueHsl(c: Color): [number, number, number] {
  const [h, s, l] = toHsl(c);
  return [s < 0.5 ? (HUE_MIN + HUE_MAX) / 2 : Math.min(HUE_MAX, Math.max(HUE_MIN, h)), s, l];
}

function hueStrip([, sat, light]: [number, number, number]): string {
  const s = Math.max(sat, 35);
  const l = Math.min(70, Math.max(30, light));
  return `linear-gradient(to right, hsl(${HUE_MIN} ${s}% ${l}%), hsl(${(HUE_MIN + HUE_MAX) / 2} ${s}% ${l}%), hsl(${HUE_MAX} ${s}% ${l}%))`;
}

/** A colour: its picker, and a hue, saturation and lightness slider each, for fine changes. */
function ColorControl(props: { label: string; value: Color; changed: boolean; onChange: (c: Color) => void; onReset: () => void }) {
  // The sliders keep their own HSL, so a grey's hue (or a black's saturation) does not jump while moving another.
  const [hsl, setHsl] = useState(() => blueHsl(props.value));
  const shown = fromHsl(hsl);
  useEffect(() => {
    if (props.value.some((v, i) => Math.abs(v - shown[i]!) > 0.002)) setHsl(blueHsl(props.value));
  }, [props.value]);
  const move = (i: number, v: number) => {
    const next = [...hsl] as [number, number, number];
    next[i] = v;
    setHsl(next);
    props.onChange(fromHsl(next));
  };
  return (
    <div style={{ margin: '0 0 12px', padding: '6px 8px', background: '#2a2e34', borderRadius: 4 }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
        <span>
          {props.label} {props.changed && '•'}
        </span>
        <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          {props.changed && (
            <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={props.onReset}>
              ↺
            </button>
          )}
          <input
            type="color"
            value={toHex(props.value)}
            onChange={(e) => {
              // A colour picked outside the blues comes back with its hue brought into them.
              const next = blueHsl(fromHex(e.target.value));
              setHsl(next);
              props.onChange(fromHsl(next));
            }}
          />
        </span>
      </div>
      {HSL_SLIDERS.map(({ label, min, max, step, unit }, i) => (
        <label key={label} style={{ display: 'grid', gridTemplateColumns: '72px 1fr 48px', alignItems: 'center', gap: 6, fontSize: 12 }}>
          <span style={{ color: '#9aa0aa' }}>{label}</span>
          <span style={{ display: 'flex', flexDirection: 'column' }}>
            <input type="range" min={min} max={max} step={step} value={hsl[i]} onChange={(e) => move(i, e.target.valueAsNumber)} />
            {i === 0 && (
              // The hues the slider covers, at this colour's saturation (its lightness held readable).
              <span style={{ height: 4, margin: '0 7px', borderRadius: 2, background: hueStrip(hsl) }} />
            )}
          </span>
          <output style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
            {hsl[i]!.toFixed(1)}
            {unit}
          </output>
        </label>
      ))}
    </div>
  );
}

function load<P extends object>(key: string, defaults: P): P {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? 'null') as Record<string, unknown> | null;
    // Only the settings that still exist (older saves hold some that were since fixed in the shader).
    // (A surface saved before it was water is of no use to it.)
    if (saved && 'water' in defaults && 'deep' in defaults && !('water' in saved)) return defaults;
    const known = Object.entries(saved ?? {}).filter(([k]) => k in defaults);
    return { ...defaults, ...(Object.fromEntries(known) as Partial<P>) };
  } catch {
    return defaults;
  }
}

const kindOf = (phase: Phase): Passage['kind'] => ((PHASES.closing as readonly Phase[]).includes(phase) ? 'closing' : 'opening');
/** When each phase is, ms from the opening, or the closing: from, to, and the moment that shows it best. */
const spanOf = (phase: Phase): [from: number, to: number, best: number] => {
  const w = WHEN;
  switch (phase) {
    case 'Flecks': return [w.flecks, w.flare + 60, w.flecks + 0.7 * (w.flare - w.flecks)];
    case 'Flare': return [w.flare - 80, w.white, (w.flare + w.white) / 2];
    case 'White disc': return [w.white - 100, w.burst + 350, w.burst + 130];
    case 'Bubbles on its body':
    case 'Foam and spray':
    case 'Spikes on its sides':
    case 'Supergate spikes':
    case 'Its length and width': return [w.burst - 50, w.flat + 50, w.full + 250];
    case 'Kawoosh': return [w.burst - 50, w.back + 100, w.full + 150];
    case 'Behind the kawoosh': return [w.burst, w.back + 100, w.full - 200];
    case 'Bending': return [w.burst - 50, w.flat + 2400, w.full + 100];
    case 'Sucked back in': return [w.back - 150, w.flat + 100, w.flat - 100];
    case 'Wave': return [w.flat - 350, w.flat + 2400, w.flat + 500];
    case 'Settling': return [w.flat - 200, w.calm, w.flat + 350];
    case 'Flakes on the disc': return [w.flat - 350, w.clear, w.flat];
    case 'Blur': return [w.flare, w.flat + 100, w.flat - 300];
    case 'Turns white': return [SHUTS.pale - 400, SHUTS.tear, (SHUTS.pale + SHUTS.white) / 2];
    case 'Tears': return [SHUTS.white, SHUTS.torn + 80, (SHUTS.tear + SHUTS.torn) / 2];
    case 'Last sparks': return [SHUTS.tear, SHUTS.gone, SHUTS.torn];
  }
};

const KINDS = ['opening', 'closing'] as const;
/** A moment's keys by name, ms from the sound's start. */
const keyed = (kind: Passage['kind'], m: Moments) => Object.fromEntries(keysOf(kind, m).map(({ key, ms }) => [key, ms]));
/** The moments with the keys saved or pasted, where they can be. */
const withSaved = (m: Moments, saved: Partial<Record<Passage['kind'], unknown>>): Moments =>
  KINDS.reduce((all, kind) => {
    const keys = readKeys(kind, saved[kind]);
    return keys ? withKeys(kind, all, keys) : all;
  }, m);
function loadMoments(): Moments {
  try {
    return withSaved(DEFAULT_MOMENTS, (JSON.parse(localStorage.getItem(VORTEX_STORE) ?? 'null') ?? {}) as object);
  } catch {
    return DEFAULT_MOMENTS;
  }
}

/** The values as code for lib/eventHorizon.ts and lib/vortex.ts, rounded; when each thing happens, in ms from the sound's start. */
function asCode(p: HorizonParams, v: VortexParams, m: Moments): string {
  const lines = (o: object) => Object.entries(o).map(([k, v]: [string, number | Color]) => `  ${k}: ${Array.isArray(v) ? `[${v.map(round).join(', ')}]` : round(v)},`).join('\n');
  return `export const HORIZON_DEFAULTS: HorizonParams = {\n${lines(p)}\n};\nexport const VORTEX_DEFAULTS: VortexParams = {\n${lines(v)}\n};\n// ms from the start of the sound\n${KINDS.map((kind) => `const ${kind} = {\n${lines(keyed(kind, m))}\n};`).join('\n')}`;
}

/**
 * The opening or the closing as played here: `at`, when it began by its own clock, which runs at `pace` (0: held). Read by
 * the drawing at each beat; the page shows its moment ten times a second.
 */
type Run = { passage: Passage; from: number; since: number; pace: number };
const momentOf = (run: Run) => run.from + (performance.now() - run.since) * run.pace;

/** A moment from the sound's start, in seconds. */
const seconds = (ms: number) => `${ms < -4 ? '−' : ''}${Math.abs(ms / 1000).toFixed(2)} s`;

const HEAD = { fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 } as const;

/** A number and its slider. */
function Slide(props: { label: string; value: number; min: number; max: number; step: number; hint: string; changed: boolean; onChange: (v: number) => void; onReset: () => void }) {
  return (
    <label style={{ display: 'block', margin: '0 0 10px' }}>
      <span style={{ display: 'flex', justifyContent: 'space-between' }}>
        <span>
          {props.label} {props.changed && '•'}
        </span>
        <span style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          <output style={{ fontVariantNumeric: 'tabular-nums' }}>{round(props.value)}</output>
          {props.changed && (
            <button type="button" title="Back to the default" style={{ padding: '0 5px' }} onClick={(e) => (e.preventDefault(), props.onReset())}>
              ↺
            </button>
          )}
        </span>
      </span>
      <input type="range" min={props.min} max={props.max} step={props.step} value={props.value} onChange={(e) => props.onChange(e.target.valueAsNumber)} style={{ width: '100%' }} />
      <span style={{ color: '#7d838d', fontSize: 11 }}>{props.hint}</span>
    </label>
  );
}

export function Tuner() {
  const [params, setParams] = useState<HorizonParams>(() => load(STORE, HORIZON_DEFAULTS));
  const [vortex, setVortex] = useState<VortexParams>(() => load(VORTEX_STORE, VORTEX_DEFAULTS));
  // When each thing happens: the drawing reads it in lib/vortex.ts, put there as it is moved.
  const [moments, setMoments] = useState<Moments>(loadMoments);
  const putMoments = (m: Moments) => {
    moveMoments(m.opens, m.shuts);
    setMoments(m);
  };
  // The saved ones from the start; another page of the site, opened from here without a reload, has the game's own. (One effect: apart,
  // React's second mount in development put the game's back here, until a key was moved.)
  useLayoutEffect(() => {
    moveMoments(moments.opens, moments.shuts);
    return () => moveMoments(DEFAULT_MOMENTS.opens, DEFAULT_MOMENTS.shuts);
  }, [moments]);
  const [picked, setPicked] = useState<string | null>(null);
  // Where the playbar was last put, ms from the sound's start (null: the start of it all): it plays from there, and a pause puts it back there (the owner's request).
  const [mark, setMark] = useState<number | null>(null);
  const [rest, setRest] = useState(false);
  // The phase played again and again.
  const [loop, setLoop] = useState<Phase | null>(null);
  const again = useRef<() => void>(() => undefined);
  const [place, setPlace] = useState(Object.keys(PLACES)[0]!);
  // How fast it is replayed, picture and sound, of its own pace.
  const [pace, setPace] = useState(1);
  const [sound, setSound] = useState(true);
  // (?3d: in 3D; ?spikes: five of them side by side there.)
  const [compare, setCompare] = useState(() => new URLSearchParams(location.search).has('spikes'));
  const [solid, setSolid] = useState(() => compare || new URLSearchParams(location.search).has('3d'));
  const [run, setRun] = useState<Run | null>(null);
  const [moment, setMoment] = useState(0);
  // Which of the two the timeline is of.
  const [kind, setKind] = useState<Passage['kind']>('opening');
  // The sound's start, and the timeline's end, ms into it.
  const starts = soundAt(kind, moments);
  const end = starts + SPAN[kind][1];
  const [size, setSize] = useState(620);
  // The gate, no bigger than the room over the timeline.
  const stage = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState(Infinity);
  useEffect(() => {
    const watch = new ResizeObserver(([entry]) => setRoom(Math.max(200, Math.floor(Math.min(entry!.contentRect.width, entry!.contentRect.height) - 24))));
    watch.observe(stage.current!);
    return () => watch.disconnect();
  }, []);
  const shownSize = Math.min(size, room);
  const [backdrop, setBackdrop] = useState('Studio');
  // In 3D, its own: in the forest, its gate in the ground, to begin with.
  const [place3d, setPlace3d] = useState('In the ground');
  const [behind, setBehind] = useState(compare ? 'Dark' : 'The forest');
  const [resolution, setResolution] = useState(0);
  const horizon = useRef<HorizonHandle>(null);
  const [copied, setCopied] = useState('');
  const [paste, setPaste] = useState('');
  // The opening shown last: held or moved, it stays the same one.
  const kept = useRef(1);
  const [heard] = useState(() => new GateSound());
  useEffect(() => () => heard.close(), [heard]);
  const shown = run?.passage ?? OPEN;
  const clock = () => (run ? run.passage.at + momentOf(run) : 0);
  useEffect(() => {
    if (!run) return;
    setMoment(momentOf(run));
    if (run.pace === 0) return;
    const timer = setInterval(() => {
      const ms = momentOf(run);
      setMoment(Math.min(end, ms));
      if (loop && ms >= spanOf(loop)[1]) again.current();
      else if (ms > end) setRun(null);
    }, 50);
    return () => clearInterval(timer);
  }, [run, end, loop]);
  /** Plays one on from a moment of it, its sound with it. */
  const playFrom = (kind: Passage['kind'], ms: number, at = pace) => {
    setKind(kind);
    setRun({ passage: { kind, at: kept.current }, from: ms, since: performance.now(), pace: at });
    // (The opening's comes a little after its first flecks.)
    if (sound) void heard.play(kind, ms - soundAt(kind, moments), at);
    else heard.stop();
  };
  /** From its start, another one each time, as in the game. */
  const play = (next: Passage['kind']) => {
    setLoop(null);
    if (next !== kind) setMark(null);
    kept.current = Math.floor(Math.random() * 1e9);
    playFrom(next, 0);
  };
  const hold = (kind: Passage['kind'], ms: number, m = moments) => {
    heard.stop();
    setLoop(null);
    setKind(kind);
    setRun({ passage: { kind, at: kept.current }, from: Math.min(soundAt(kind, m) + SPAN[kind][1], Math.max(0, ms)), since: performance.now(), pace: 0 });
  };
  /** The playbar put somewhere, ms from the sound's start. */
  const put = (ms: number, m = moments) => {
    const at = Math.min(SPAN[kind][1], Math.max(-soundAt(kind, m), ms));
    setMark(at);
    hold(kind, soundAt(kind, m) + at, m);
  };
  /** A key picked or moved: the gate as it is then. */
  const showKey = (key: string, m: Moments) => put(keysOf(kind, m).find((k) => k.key === key)!.ms, m);
  const move = (key: string, ms: number) => {
    const m = withKeys(kind, moments, moveKey(kind, keysOf(kind, moments), key, ms, rest));
    putMoments(m);
    setPicked(key);
    showKey(key, m);
  };
  const keys = keysOf(kind, moments);
  // The deep water's moments: its sliders, on the timeline too.
  const deepSliders = VORTEX_SLIDERS['Behind the kawoosh'].behaves.filter((s): s is VortexSlider & { key: keyof typeof DEEP } => s.key in DEEP);
  const deep = kind === 'closing' ? [] : deepSliders.map(({ key, label, hint }) => ({ key, name: `Deep: ${label[0]!.toLowerCase()}${label.slice(1)}`, about: hint, ms: deepAt(key, vortex) - starts, moved: vortex[key] !== VORTEX_DEFAULTS[key] }));
  const moveDeep = (key: string, ms: number) => {
    const { key: one, min, max } = deepSliders.find((s) => s.key === key)!;
    const after = Math.min(max, Math.max(min, Math.round((ms + starts - WHEN[DEEP[one]]) / 10) / 100));
    setVortex((v) => ({ ...v, [one]: after }));
    put(WHEN[DEEP[one]] + 1000 * after - starts);
  };
  const defaults = keysOf(kind, DEFAULT_MOMENTS);
  const movedKeys = keys.some((k, i) => k.ms !== defaults[i]!.ms);
  const pickedKey = keys.findIndex((k) => k.key === picked);
  const playing = !!run && run.pace > 0;
  /** Where it is now; the page's own number lags a little as it plays. */
  const now = () => (run ? momentOf(run) : moment);
  /** Plays it from where the playbar was last put, or puts it back there. */
  const marked = mark === null ? 0 : Math.max(0, starts + mark);
  const toggle = () => (playing ? hold(kind, marked) : playFrom(kind, marked));
  // The space bar does it, wherever the page was last pressed, but in what takes text or a choice of its own.
  const latest = useRef(toggle);
  latest.current = toggle;
  useEffect(() => {
    const press = (e: KeyboardEvent) => {
      const on = e.target as HTMLElement | null;
      if (e.code !== 'Space' || e.ctrlKey || e.altKey || e.metaKey || on?.closest?.('textarea, select, input[type=color]')) return;
      // (Both ways: a button pressed last would be pressed again as the key comes up.)
      e.preventDefault();
      if (e.type === 'keydown' && !e.repeat) latest.current();
    };
    window.addEventListener('keydown', press);
    window.addEventListener('keyup', press);
    return () => {
      window.removeEventListener('keydown', press);
      window.removeEventListener('keyup', press);
    };
  }, []);
  /** Only this part of the opening or the closing, again and again, until paused. */
  const playPhase = (phase: Phase) => {
    setLoop(phase);
    if (kindOf(phase) !== kind) setMark(null);
    playFrom(kindOf(phase), spanOf(phase)[0]);
  };
  again.current = () => loop && playPhase(loop);
  /** The gate as it is in this phase, unless it plays, or (`there` not asked for) is in it already. */
  const goTo = (phase: Phase, there: boolean) => {
    if (playing) return;
    const [from, to, best] = spanOf(phase);
    const of = kindOf(phase);
    if (of !== kind) setMark(null);
    if (there || !run || run.passage.kind !== of || run.from < from || run.from > to) hold(of, best);
  };
  /** Another speed: what plays goes on at it. */
  const changePace = (to: number) => {
    setPace(to);
    if (playing) playFrom(kind, now(), to);
  };

  // Only what is changed is kept: a default changed later is not hidden by an old save.
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(params)), [params]);
  const vortexChanged = (key: keyof VortexParams) => round(vortex[key]) !== round(VORTEX_DEFAULTS[key]);
  useEffect(() => {
    const changed = Object.entries(vortex).filter(([k]) => vortexChanged(k as keyof VortexParams));
    const movedOnes = KINDS.map((kind) => [kind, keyed(kind, moments)] as const).filter(([kind, at]) => JSON.stringify(at) !== JSON.stringify(keyed(kind, DEFAULT_MOMENTS)));
    localStorage.setItem(VORTEX_STORE, JSON.stringify(Object.fromEntries([...changed, ...movedOnes])));
  }, [vortex, moments]);
  // A slider moved while nothing plays shows the vortex fully out, or its flecks.
  const moveVortex = (key: keyof VortexParams, value: number) => {
    setVortex((v) => ({ ...v, [key]: value }));
    if (run && run.pace > 0) return;
    const phase = KINDS.flatMap((k): readonly Phase[] => PHASES[k]).find((p) => Object.values(VORTEX_SLIDERS[p]).some((list) => list.some((x) => x.key === key)))!;
    goTo(phase, false);
  };
  const set = <K extends keyof HorizonParams>(key: K, value: HorizonParams[K]) => setParams((p) => ({ ...p, [key]: value }));
  // Compared as "Copy settings" writes them (3 decimals), so a value copied into the defaults is not marked.
  const rounded = (v: HorizonParams[keyof HorizonParams]) => JSON.stringify(Array.isArray(v) ? v.map(round) : round(v));
  const changed = (key: keyof HorizonParams) => rounded(params[key]) !== rounded(HORIZON_DEFAULTS[key]);

  const copy = async () => {
    const text = asCode(params, vortex, moments);
    try {
      await navigator.clipboard.writeText(text);
      setCopied('Copied: paste it to Claude.');
    } catch {
      setCopied('The browser refused the clipboard: copy the text from the box under "More".');
      setPaste(text);
    }
  };
  const apply = () => {
    // Accepts the copied code or plain JSON: the surface's settings, the opening's, its keys, or all of them.
    const bodies = [...paste.matchAll(/(?:(opening|closing)\W*)?(\{[^{}]*\})/g)].map(([, kind, b]) => [kind, b!.replace(/"?(\w+)"?:/g, '"$1":').replace(/,(\s*})/g, '$1')] as const);
    try {
      const read = bodies.map(([kind, b]) => [kind, JSON.parse(b) as Record<string, unknown>] as const);
      const pasted = read.flatMap(([kind, values]) => (kind ? [] : Object.entries(values)));
      const at = Object.fromEntries(read.filter(([kind]) => kind)) as Partial<Record<Passage['kind'], unknown>>;
      const timed = KINDS.filter((kind) => readKeys(kind, at[kind])).length;
      if (timed > 0) putMoments(withSaved(moments, at));
      const of = <P extends object>(defaults: P, put: (p: P) => void) => {
        const known = pasted.filter(([k]) => k in defaults);
        if (known.length > 0) put({ ...defaults, ...(Object.fromEntries(known) as Partial<P>) });
        return known.length;
      };
      setCopied(of(VORTEX_DEFAULTS, setVortex) + of(HORIZON_DEFAULTS, setParams) + timed > 0 ? 'Applied.' : 'Could not read that.');
    } catch {
      setCopied('Could not read that.');
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', overflow: 'hidden', fontFamily: 'system-ui, sans-serif', fontSize: 13, color: '#e6e8ec', background: '#202328' }}>
     <div style={{ flex: 1, minHeight: 0, display: 'flex' }}>
      <div ref={stage} style={{ flex: 1, minWidth: 0, display: 'flex', alignItems: 'center', justifyContent: 'center', background: BACKDROPS[backdrop], overflow: 'hidden' }}>
        {solid && <Kawoosh key={`${compare}`} compare={compare} params={params} vortex={vortex} passage={shown} clock={clock} place={PLACES[place3d]!} behind={behind} />}
        {/* A press on the surface ripples it, as on the gate page. */}
        {!solid && <div style={{ position: 'relative', flexShrink: 0, width: shownSize, height: shownSize, cursor: 'pointer' }} onPointerDown={(e) => horizon.current?.ripple(e.clientX, e.clientY)}>
          <EventHorizon ref={horizon} size={shownSize} params={params} vortex={vortex} passage={shown} clock={clock} {...(resolution ? { resolution } : {})} />
          <div style={{ position: 'absolute', left: 0, top: 0 }}>
            <StillGate size={shownSize} />
          </div>
          {/* (Room for it round the gate: it gets bigger than the ring.) */}
          <div style={{ position: 'absolute', left: -shownSize * 0.5, top: -shownSize * 0.5, width: shownSize * 2, height: shownSize * 2, pointerEvents: 'none' }}>
            <GateVortex
              gate={{ cx: shownSize, top: shownSize * 0.5, size: shownSize }}
              footing={PLACES[place]!.footing}
              view={{ width: shownSize * 2, height: shownSize * 2 }}
              lights={gateLights(7, true, true, run?.passage.kind === 'opening' ? { at: run.passage.at, clear: true } : null)}
              sea={PLACES[place]!.sea}
              params={vortex}
              clock={clock}
            />
          </div>
        </div>}
      </div>
      <div style={{ width: 360, padding: '14px 16px', overflowY: 'auto', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 10px' }}>The wormhole</h1>
        <div style={{ display: 'flex', gap: 8, marginBottom: 10 }}>
          <button type="button" style={{ flex: 1, padding: '8px 0' }} onClick={() => play('opening')}>
            Open
          </button>
          <button type="button" style={{ flex: 1, padding: '8px 0' }} onClick={() => play('closing')}>
            Close
          </button>
        </div>
        <div style={{ display: 'flex', gap: 16, marginBottom: 14 }}>
          <label style={{ display: 'flex', gap: 6 }}>
            <input type="checkbox" checked={sound} onChange={(e) => setSound(e.target.checked)} />
            Sound
          </label>
          <label style={{ display: 'flex', gap: 6 }} title="The same wormhole and the same sliders, on our gate in the 3D world: drag to turn round it, the wheel to come nearer">
            <input type="checkbox" checked={solid} onChange={(e) => setSolid(e.target.checked)} />
            In 3D
          </label>
          <label style={{ display: 'flex', gap: 6 }} title="In 3D: the same opening five times, in step, from no spikes to all that is set below. Every slider moves them all">
            <input
              type="checkbox"
              checked={solid && compare}
              onChange={(e) => {
                setCompare(e.target.checked);
                setSolid(true);
                // (The forest five times over is a lot for the graphics card; it can be picked again.)
                setBehind(e.target.checked ? 'Dark' : 'The forest');
              }}
            />
            Spikes side by side
          </label>
        </div>
        {KINDS.map((of) => (
        <section key={of}>
        <h2 style={HEAD}>{of === 'opening' ? 'Opening' : 'Closing'}</h2>
        {PHASES[of].map((phase: Phase) => {
          const { looks, behaves } = VORTEX_SLIDERS[phase];
          const slides = (list: VortexSlider[]) =>
            list.map(({ key, ...slider }) => (
              <Slide key={key} {...slider} value={vortex[key]} changed={vortexChanged(key)} onChange={(v) => moveVortex(key, v)} onReset={() => setVortex((v) => ({ ...v, [key]: VORTEX_DEFAULTS[key] }))} />
            ));
          return (
            <details key={phase} style={{ borderTop: '1px solid #33373e' }}>
              <summary style={{ padding: '8px 0', cursor: 'pointer', fontWeight: 600 }} onClick={(e) => (e.currentTarget.parentElement as HTMLDetailsElement).open || goTo(phase, true)}>
                {phase} {[...looks, ...behaves].some(({ key }) => vortexChanged(key)) && '•'}
                <button type="button" title={loop === phase ? 'Stop' : 'Only this part, again and again'} aria-pressed={loop === phase} style={{ float: 'right', padding: '1px 8px', fontSize: 11, ...(loop === phase ? { outline: '2px solid #f08a24' } : {}) }} onClick={(e) => (e.preventDefault(), e.stopPropagation(), loop === phase ? hold('opening', spanOf(phase)[2]) : playPhase(phase))}>
                  {loop === phase ? 'Stop' : 'Loop'}
                </button>
              </summary>
              <div style={{ padding: '0 0 6px 12px' }}>
                {behaves.length === 0
                  ? slides(looks)
                  : ([['What it looks like', looks], ['How it behaves', behaves]] as const).map(([title, list]) => (
                      <details key={title} open>
                        <summary style={{ padding: '2px 0 6px', cursor: 'pointer', color: '#9aa0aa' }}>{title}</summary>
                        <div style={{ paddingLeft: 12 }}>{slides(list)}</div>
                      </details>
                    ))}
              </div>
            </details>
          );
        })}
        </section>
        ))}
        <div style={{ display: 'flex', gap: 6, margin: '4px 0 10px' }}>
          <button type="button" onClick={() => void copy()}>
            Copy settings
          </button>
          <SaveDefaults
            editors={() => ({ horizon: { surface: params, vortex, ...inStep(moments.opens, moments.shuts) } })}
            onSaved={() => {
              const m = inStep(moments.opens, moments.shuts);
              for (const [was, now] of [[HORIZON_DEFAULTS, params], [VORTEX_DEFAULTS, vortex], [DEFAULT_MOMENTS.opens, m.opens], [DEFAULT_MOMENTS.shuts, m.shuts]]) Object.assign(was!, now);
              putMoments(m);
              setVortex({ ...vortex });
              setParams({ ...params });
            }}
          />
          <button type="button" title="The sliders; the times have their own" onClick={() => setVortex(VORTEX_DEFAULTS)}>
            Reset
          </button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f' }}>{copied}</p>}

        <details>
          <summary style={{ ...HEAD, cursor: 'pointer' }}>The calm surface</summary>
          <button type="button" style={{ margin: '4px 0 10px' }} onClick={() => setParams(HORIZON_DEFAULTS)}>
            Reset
          </button>
          {HORIZON_COLORS.map(({ key, label }) => (
            <ColorControl key={key} label={label} value={params[key]} changed={changed(key)} onChange={(c) => set(key, c)} onReset={() => set(key, HORIZON_DEFAULTS[key])} />
          ))}
          {HORIZON_GROUPS.map((group) => (
            <section key={group}>
              <h2 style={HEAD}>{group}</h2>
              {HORIZON_SLIDERS.filter((x) => x.group === group).map(({ key, label, min, max, step, hint }) => (
                <Slide key={key} label={label} min={min} max={max} step={step} hint={hint} value={params[key]} changed={changed(key)} onChange={(v) => set(key, v)} onReset={() => set(key, HORIZON_DEFAULTS[key])} />
              ))}
            </section>
          ))}
        </details>

        <details>
          <summary style={{ ...HEAD, cursor: 'pointer' }}>More</summary>
          {(
            [
              ['Where the gate stands', solid ? place3d : place, solid ? setPlace3d : setPlace, Object.keys(PLACES)],
              ['Background', solid ? behind : backdrop, solid ? setBehind : setBackdrop, Object.keys(solid ? BEHIND : BACKDROPS)],
            ] as const
          ).map(([label, value, put, all]) => (
            <label key={label} style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 8px' }}>
              <span>{label}</span>
              <select value={value} onChange={(e) => put(e.target.value)}>
                {all.map((x) => (
                  <option key={x}>{x}</option>
                ))}
              </select>
            </label>
          ))}
          {!solid && <><label style={{ display: 'block', margin: '0 0 10px' }}>
            <span style={{ display: 'flex', justifyContent: 'space-between' }}>
              <span>Gate size</span>
              <output>{size} px</output>
            </span>
            <input type="range" min={250} max={1000} step={10} value={size} onChange={(e) => setSize(e.target.valueAsNumber)} style={{ width: '100%' }} />
          </label>
          <label style={{ display: 'flex', justifyContent: 'space-between', margin: '0 0 8px' }}>
            <span>Resolution (pixels drawn per screen pixel)</span>
            <select value={resolution} onChange={(e) => setResolution(Number(e.target.value))}>
              <option value={0}>As in the game ({horizonResolution()}×)</option>
              {[1, 1.5, 2, 3, 4].map((r) => (
                <option key={r} value={r}>
                  {r}×
                </option>
              ))}
            </select>
          </label></>}
          <textarea value={paste} onChange={(e) => setPaste(e.target.value)} rows={4} style={{ width: '100%', boxSizing: 'border-box', fontFamily: 'monospace', fontSize: 11 }} placeholder="Paste copied settings here" />
          <button type="button" onClick={apply} disabled={!paste.trim()}>
            Apply
          </button>
        </details>
      </div>
     </div>
      <div style={{ borderTop: '1px solid #33373e', paddingTop: 8 }}>
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6, alignItems: 'center', padding: '0 14px 8px' }}>
          <button type="button" title="Or the space bar. Pausing puts the playbar back where you last put it" style={{ width: 64, padding: '4px 0' }} onClick={toggle}>
            {playing ? 'Pause' : 'Play'}
          </button>
          <button type="button" title="The same one again" style={{ padding: '4px 9px' }} onClick={() => (setLoop(null), playFrom(kind, 0))}>
            From the start
          </button>
          <button type="button" title="A frame back" style={{ padding: '4px 9px' }} onClick={() => put(now() - FRAME - starts)}>
            ‹
          </button>
          <button type="button" title="A frame on" style={{ padding: '4px 9px' }} onClick={() => put(now() + FRAME - starts)}>
            ›
          </button>
          <output title="From the start of the sound" style={{ width: 58, textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
            {seconds(moment - starts)}
          </output>
          {KINDS.map((k) => (
            <label key={k} style={{ display: 'flex', gap: 4, marginLeft: k === 'opening' ? 10 : 0 }}>
              <input type="radio" name="kind" checked={kind === k} onChange={() => (setPicked(null), setMark(null), hold(k, 0))} />
              {k === 'opening' ? 'Opening' : 'Closing'}
            </label>
          ))}
          <label style={{ display: 'flex', gap: 5, marginLeft: 10 }}>
            <input type="checkbox" checked={rest} onChange={(e) => setRest(e.target.checked)} />
            Move what follows too
          </label>
          <label title="How fast it is replayed here, picture and sound together; the game's own pace never changes" style={{ display: 'flex', gap: 6, alignItems: 'center', marginLeft: 10 }}>
            Replay speed
            <input type="range" min={100 * SLOWEST} max={100} step={5} value={Math.round(100 * pace)} onChange={(e) => changePace(e.target.valueAsNumber / 100)} style={{ width: 110 }} />
            <output style={{ width: 38, fontVariantNumeric: 'tabular-nums', color: pace < 1 ? '#7fc4ff' : undefined }}>{Math.round(100 * pace)} %</output>
          </label>
          <span style={{ color: '#9aa0aa', marginLeft: 10 }}>
            {pickedKey < 0 ? (
              'Drag a name to move it; press the spectrum to go there.'
            ) : (
              <>
                <b style={{ color: '#f08a24' }}>{KEYS[kind][pickedKey]!.name}</b> {seconds(keys[pickedKey]!.ms)}
                {keys[pickedKey]!.ms !== defaults[pickedKey]!.ms && ` (was ${seconds(defaults[pickedKey]!.ms)})`}: {KEYS[kind][pickedKey]!.about}
              </>
            )}
          </span>
          {movedKeys && (
            <button type="button" style={{ marginLeft: 'auto' }} onClick={() => (putMoments(withKeys(kind, moments, defaults)), setPicked(null), setMark(null), hold(kind, 0))}>
              Reset times
            </button>
          )}
        </div>
        <SoundTimeline kind={kind} keys={keys} defaults={defaults} picked={picked} now={() => (run ? momentOf(run) - starts : null)} onPick={(key) => (setPicked(key), showKey(key, moments))} onMove={move} more={deep} onMore={moveDeep} onSeek={put} mark={marked - starts} />
      </div>
    </div>
  );
}
