// The character's page (web/character.html via characterMain.tsx; on the hub at /tools/character): the experimental character
// on the test planet (character/course.ts: something for everything he does) and a few real grounds, in slow motion if
// asked, with a slider for each number of how he moves (lib/character/moves.ts MOVES), changed live as he is played. The
// values are kept in this browser and can be copied out, to become MOVES_DEFAULTS.
import { biomeColors, seededPlanet, starSystem, type Biome, type Figure } from '@stargate/shared';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import '../app.css';
import { SceneStage } from '../features/SceneStage.tsx';
import { RECORDED } from '../lib/character/anim/body.ts';
import { SaveDefaults } from '../features/SaveDefaults.tsx';
import { CLOCK, G, MOVES, MOVES_DEFAULTS, type Moves } from '../lib/character/moves.ts';
import { useStore } from '../lib/store.ts';
import { timeAt } from '../viewer/conditions.ts';
import { courseProps, farGate } from './character/course.ts';
import { CourseLayer } from './character/CourseLayer.tsx';

const STORE = 'stargate-character-tuner';
const PANEL = 340;
const round = (v: number) => Math.round(v * 1000) / 1000;

type Slider = { key: keyof Moves; label: string; min: number; max: number; step: number; unit: string; hint?: string };
const GROUPS: { title: string; sliders: Slider[] }[] = [
  {
    title: 'Speeds',
    sliders: [
      { key: 'walk', label: 'Walk', min: 0.8, max: 3, step: 0.05, unit: 'm/s', hint: 'people walk at 1.4; from 2 they run' },
      { key: 'run', label: 'Run', min: 2, max: 6, step: 0.1, unit: 'm/s', hint: 'jogging is 3 to 4' },
      { key: 'sprint', label: 'Sprint', min: 3.5, max: 9, step: 0.1, unit: 'm/s', hint: 'a fit person over a short way: 6 to 7' },
      { key: 'crouch', label: 'Crouched', min: 0.3, max: 2, step: 0.05, unit: 'm/s' },
      { key: 'stepsWalk', label: 'Walking on steps', min: 0.2, max: 1, step: 0.01, unit: 'of it' },
      { key: 'stepsRun', label: 'Running on steps', min: 0.2, max: 1, step: 0.01, unit: 'of it' },
      { key: 'stepsSprint', label: 'Sprinting on steps', min: 0.2, max: 1, step: 0.01, unit: 'of it' },
    ],
  },
  {
    title: 'How he answers',
    sliders: [
      { key: 'start', label: 'Getting going', min: 3, max: 40, step: 0.5, unit: 'm/s²', hint: 'higher: at full speed sooner' },
      { key: 'stop', label: 'Stopping', min: 3, max: 60, step: 0.5, unit: 'm/s²', hint: 'lower: he slides on' },
      { key: 'back', label: 'Turning back', min: 5, max: 80, step: 1, unit: 'm/s²' },
      { key: 'turn', label: 'Turning round', min: 3, max: 30, step: 0.5, unit: 'rad/s' },
    ],
  },
  {
    title: 'Jump',
    sliders: [
      { key: 'jump', label: 'Off the ground at', min: 2.5, max: 8, step: 0.05, unit: 'm/s', hint: 'the platforms are 1.02 m high' },
      { key: 'wind', label: 'Knees bend first', min: 0, max: 0.2, step: 0.005, unit: 's', hint: '0: off the ground at once' },
      { key: 'cut', label: 'Let go: pulled down', min: 1, max: 6, step: 0.1, unit: '×', hint: '1: a tap jumps as high as holding it' },
      { key: 'air', label: 'Steering in the air', min: 0, max: 30, step: 0.5, unit: 'm/s²' },
    ],
  },
];

/** The test planet (a bare one, its obstacles round the platform); Earth's ramp, a platform, the ring in the ground; a light world and a heavy one. */
type World = { label: string; seed: number | null; course?: true };
function worlds(): World[] {
  const found: World[] = [{ label: "Earth: the SGC's ramp", seed: null }];
  const want: { label: string; course?: true; ok: (g: number, mount: string, biome: Biome) => boolean }[] = [
    { label: 'Test planet: the obstacle course', course: true, ok: (g, mount, biome) => mount === 'ramp' && biome === 'saltflat' && Math.abs(g - 1) < 0.12 },
    { label: 'A platform', ok: (g: number, mount: string) => mount === 'ramp' && Math.abs(g - 1) < 0.12 },
    { label: 'The ring in the ground', ok: (g: number, mount: string) => mount === 'buried' && Math.abs(g - 1) < 0.12 },
    { label: 'A light world, a platform', ok: (g: number, mount: string) => mount === 'ramp' && g < 0.5 },
    { label: 'A heavy world, a platform', ok: (g: number, mount: string) => mount === 'ramp' && g > 1.5 },
  ];
  for (const { label, ok, course } of want)
    for (let seed = 1; seed < 6000; seed++) {
      const env = seededPlanet(seed);
      if (env.biome === 'undersea' || env.biome === 'cavern' || env.biome === 'icecave') continue;
      const { gravity } = starSystem(env, seed).planet;
      if (!ok(gravity, env.mount, env.biome)) continue;
      found.push({ label: `${label} (${gravity.toFixed(2)} g)`, seed, ...(course ? { course } : {}) });
      break;
    }
  return found.sort((a, b) => Number(!!b.course) - Number(!!a.course));
}

/** What the game's numbers were before. */
const OLD: Partial<Record<keyof Moves, number[]>> = { walk: [1.7], start: [10, 6, 18], stop: [13, 6, 18], back: [22, 6, 30], turn: [10, 8] };
function load(): Moves {
  try {
    const saved = JSON.parse(localStorage.getItem(STORE) ?? 'null') as Record<string, unknown> | null;
    // (Kept before there was a sprint: its run was one.)
    if (saved && !('sprint' in saved)) for (const k of ['run', 'stepsRun']) delete saved[k];
    // (The game's older ones, never changed by hand: its new ones.)
    if (saved) for (const [k, old] of Object.entries(OLD)) if (old.includes(saved[k] as number)) delete saved[k];
    return { ...MOVES_DEFAULTS, ...(Object.fromEntries(Object.entries(saved ?? {}).filter(([k, v]) => k in MOVES_DEFAULTS && typeof v === 'number')) as Partial<Moves>) };
  } catch {
    return { ...MOVES_DEFAULTS };
  }
}

const asCode = (m: Moves) => `export const MOVES_DEFAULTS = { ${Object.entries(m).map(([k, v]) => `${k}: ${round(v)}`).join(', ')} };`;

function Row({ label, value, hint, children }: { label: string; value?: string; hint?: string | undefined; children: ReactNode }) {
  return (
    <label style={{ display: 'block', margin: '0 0 9px' }}>
      <span style={{ display: 'flex', justifyContent: 'space-between' }}>
        <span>{label}</span>
        {value !== undefined && <output style={{ fontVariantNumeric: 'tabular-nums' }}>{value}</output>}
      </span>
      {children}
      {hint && <span style={{ color: '#9aa0aa', fontSize: 11 }}>{hint}</span>}
    </label>
  );
}

export function CharacterTuner() {
  const all = useMemo(worlds, []);
  const [moves, setMoves] = useState(load);
  const [world, setWorld] = useState(0);
  const [hour, setHour] = useState(10);
  const [open, setOpen] = useState(false);
  const [speed, setSpeed] = useState(1);
  const [recorded, setRecorded] = useState(true);
  const [far, setFar] = useState(true);
  const [copied, setCopied] = useState('');
  const figure = useStore((s) => s.settings.figure);
  const setSettings = useStore((s) => s.setSettings);
  const [size, setSize] = useState({ w: window.innerWidth - PANEL, h: window.innerHeight });
  useEffect(() => {
    const resized = () => setSize({ w: window.innerWidth - PANEL, h: window.innerHeight });
    window.addEventListener('resize', resized);
    return () => window.removeEventListener('resize', resized);
  }, []);
  useEffect(() => {
    Object.assign(MOVES, moves);
    localStorage.setItem(STORE, JSON.stringify(moves));
  }, [moves]);
  useEffect(() => {
    RECORDED.on = recorded;
    return () => void (RECORDED.on = true);
  }, [recorded]);

  useEffect(() => {
    CLOCK.speed = speed;
    return () => void (CLOCK.speed = 1);
  }, [speed]);

  const { seed, course } = all[world]!;
  const env = useMemo(() => seededPlanet(seed ?? 1), [seed]);
  const planet = useMemo(() => ({ seed: seed ?? 1, alarm: seed === null, colors: { sky: '#87ceeb', ...biomeColors(env, seed ?? 1) } }), [env, seed]);
  const time = useMemo(() => timeAt(env, hour, 0, Date.now()), [env, hour]);
  // (The whole course needs some twenty metres across; further off, he is smaller.)
  const gate = useMemo(() => (far ? farGate(size.w, size.h) : { cx: size.w / 2, top: Math.round(size.h * 0.06), size: Math.min(650, size.w) }), [size, far]);
  const frame = useMemo(() => ({ width: Math.max(1920, size.w), height: Math.max(1080, size.h), viewportWidth: size.w, viewportHeight: size.h }), [size]);
  const obstacles = useMemo(() => (course ? { props: courseProps, layer: (at: Parameters<typeof CourseLayer>[0]) => <CourseLayer {...at} /> } : null), [course]);
  const height = (g: number) => `${(moves.jump ** 2 / (2 * G * g)).toFixed(2)} m`;

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(asCode(moves));
      setCopied('Copied: paste it to Claude.');
    } catch {
      setCopied(asCode(moves));
    }
  };
  return (
    <div style={{ display: 'flex', height: '100vh', overflow: 'hidden', fontFamily: 'system-ui, sans-serif', fontSize: 13, color: '#e6e8ec', background: '#202328' }}>
      <div style={{ position: 'relative', width: size.w, height: size.h, overflow: 'hidden', background: 'rgb(121, 110, 103)' }}>
        <SceneStage
          away={false}
          time={time}
          planet={planet}
          environment={env}
          frame={frame}
          gate={gate}
          gl
          weather="clear"
          course={obstacles}
          show={{ chevrons: open ? 7 : 0, lock: open, open }}
          character={{ filled: open, open, empty: !open, deadly: open, bursts: false, enter: (behind) => Promise.resolve(behind ? 'lost' : 'back') }}
        />
      </div>
      <div style={{ width: PANEL, padding: '14px 16px', overflowY: 'auto', boxSizing: 'border-box', borderLeft: '1px solid #33373e' }}>
        <h1 style={{ fontSize: 16, margin: '0 0 4px' }}>How the character moves</h1>
        <p style={{ margin: '0 0 12px', color: '#9aa0aa' }}>Play while you tune: WASD, Left Alt, Shift, Space, C, or a controller. Changes show live and are kept in this browser; one changed from the game&apos;s is marked •.</p>
        <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', marginBottom: 12 }}>
          <button type="button" onClick={() => void copy()}>
            Copy settings
          </button>
          <SaveDefaults editors={() => ({ moves })} onSaved={() => (Object.assign(MOVES_DEFAULTS, moves), setMoves({ ...moves }))} />
          <button type="button" onClick={() => setMoves({ ...MOVES_DEFAULTS })}>
            Reset all
          </button>
        </div>
        {copied && <p style={{ margin: '0 0 10px', color: '#9fd39f', wordBreak: 'break-word' }}>{copied}</p>}
        <Row label="World">
          <select value={world} onChange={(e) => setWorld(Number(e.target.value))} style={{ width: '100%' }}>
            {all.map((w, i) => (
              <option key={w.label} value={i}>
                {w.label}
              </option>
            ))}
          </select>
        </Row>
        <Row label="Time">
          <select value={speed} onChange={(e) => setSpeed(Number(e.target.value))} style={{ width: '100%' }}>
            <option value={1}>Real time</option>
            <option value={0.5}>Half speed</option>
            <option value={0.25}>Quarter speed</option>
            <option value={0.1}>A tenth</option>
          </select>
        </Row>
        <label style={{ display: 'flex', gap: 6, margin: '0 0 8px' }}>
          <input type="checkbox" checked={recorded} onChange={(e) => setRecorded(e.target.checked)} />
          Walks and runs as people were recorded to (off: as before, by formulas)
        </label>
        <label style={{ display: 'flex', gap: 6, margin: '0 0 8px' }}>
          <input type="checkbox" checked={far} onChange={(e) => setFar(e.target.checked)} />
          Seen from further off (the whole course)
        </label>
        <Row label="Hour" value={`${hour} h`}>
          <input type="range" min={0} max={24} step={0.5} value={hour} disabled={seed === null} onChange={(e) => setHour(e.target.valueAsNumber)} style={{ width: '100%' }} />
        </Row>
        <label style={{ display: 'flex', gap: 6, margin: '0 0 8px' }}>
          <input type="checkbox" checked={open} onChange={(e) => setOpen(e.target.checked)} />
          The gate open (through it, he comes back out of it; from behind, it kills him)
        </label>
        <Row label="Character">
          <select value={figure} onChange={(e) => setSettings({ figure: e.target.value as Figure })} style={{ width: '100%' }}>
            <option value="man">Man</option>
            <option value="woman">Woman</option>
          </select>
        </Row>
        {GROUPS.map((g) => (
          <section key={g.title}>
            <h2 style={{ fontSize: 13, margin: '14px 0 6px', color: '#9aa0aa', textTransform: 'uppercase', letterSpacing: 0.5 }}>{g.title}</h2>
            {g.sliders.map((s) => (
              <Row key={s.key} label={`${s.label}${round(moves[s.key]) === MOVES_DEFAULTS[s.key] ? '' : ' •'}`} value={`${round(moves[s.key])} ${s.unit}`} hint={s.hint}>
                <input type="range" min={s.min} max={s.max} step={s.step} value={moves[s.key]} onChange={(e) => setMoves((m) => ({ ...m, [s.key]: e.target.valueAsNumber }))} onDoubleClick={() => setMoves((m) => ({ ...m, [s.key]: MOVES_DEFAULTS[s.key] }))} style={{ width: '100%' }} />
              </Row>
            ))}
            {g.title === 'Jump' && (
              <p style={{ margin: 0, color: '#9aa0aa' }}>
                Held, he jumps {height(1)} high on Earth, {height(0.4)} at 0.4 g, {height(1.6)} at 1.6 g.
              </p>
            )}
          </section>
        ))}
      </div>
    </div>
  );
}
