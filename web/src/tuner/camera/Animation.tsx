// The trial's sliders for what the man is like (lib/character/anim/style.ts `Traits`), and folded, how he walks, jogs, sprints and stands in detail, changed live; what differs from the game's is copied with the page's settings.
import { useEffect } from 'react';
import { rangeFill } from '../../features/rangeFill.ts';
import { Section } from '../../features/Section.tsx';
import { HelpTip } from '../../features/HelpTip.tsx';
import { MANNERS, STAND_DEFAULTS, shortBy, stoodAs } from '../../lib/character/anim/holds.ts';
import { GAITS, STYLE, STYLE_DEFAULTS, TRAITS, TRAITS_DEFAULTS, type Style, type Styles, type Traits } from '../../lib/character/anim/style.ts';

type Stand = { feet: number; arms: number; knees: number };
/** `place`: he goes on the spot, at `speed`, m/s. */
export type Animation = Styles & { traits: Traits; stand: Stand; slow: number; place: boolean; speed: number };
const MAN = { ...STAND_DEFAULTS };
const manner = (stand: Stand) => ({ apart: stand.feet / 200, clear: stand.arms, bent: shortBy(stand.knees) });
/** His knees' bend, degrees, from how short of straight his legs are. */
const kneesOf = (bent: number) => Array.from({ length: 81 }, (_, i) => i / 2).reduce((a, b) => (Math.abs(shortBy(b) - bent) < Math.abs(shortBy(a) - bent) ? b : a));
export const ANIMATION: Animation = { traits: { ...TRAITS_DEFAULTS }, walk: { ...STYLE_DEFAULTS.walk }, jog: { ...STYLE_DEFAULTS.jog }, sprint: { ...STYLE_DEFAULTS.sprint }, stand: { feet: Math.round(MAN.apart * 200), arms: MAN.clear, knees: kneesOf(MAN.bent) }, slow: 1, place: false, speed: 1.5 };
/** As fast as he goes on the spot, m/s. */
export const FASTEST = 8.4;

const LIKE: readonly { key: keyof Traits; label: string; about: string; min: number; max: number; step: number; unit: string }[] = [
  { key: 'energy', label: 'Energy', about: 'How much of him moves: bounce, hips, shoulders, arms.', min: 0.3, max: 1.8, step: 0.05, unit: ' ×' },
  { key: 'stride', label: 'Step length', about: 'His arms, hips and bounce go with it.', min: 0.8, max: 1.2, step: 0.01, unit: ' ×' },
  { key: 'weight', label: 'Light / heavy', about: 'Heavy: lower, knees bent, feet close to the ground.', min: -1, max: 1, step: 0.05, unit: '' },
  { key: 'width', label: 'Narrow / broad', about: 'Feet, arms and elbows, standing too.', min: 0.5, max: 1.6, step: 0.05, unit: ' ×' },
  { key: 'lean', label: 'Lean', about: 'His hips go back to keep his balance.', min: -10, max: 15, step: 0.5, unit: '°' },
  { key: 'arms', label: 'Elbows bent', about: 'Over what each pace has.', min: -30, max: 40, step: 1, unit: '°' },
  { key: 'senses', label: 'Reacts by himself', about: 'To slopes, turns, speeding up, braking, and walking off a long run.', min: 0, max: 2, step: 0.05, unit: ' ×' },
];
const ROWS: readonly { key: keyof Style; label: string; min: number; max: number; step: number; unit: string }[] = [
  { key: 'apart', label: 'Feet apart', min: 0, max: 1.6, step: 0.05, unit: ' ×' },
  { key: 'stride', label: 'Step length', min: 0.6, max: 1.4, step: 0.02, unit: ' ×' },
  { key: 'lift', label: 'Feet lifted', min: 0.3, max: 1.8, step: 0.05, unit: ' ×' },
  { key: 'toes', label: 'Toes out', min: -20, max: 30, step: 1, unit: '°' },
  { key: 'bob', label: 'Up and down', min: 0, max: 2, step: 0.05, unit: ' ×' },
  { key: 'rise', label: 'Hips higher', min: -8, max: 4, step: 0.25, unit: ' cm' },
  { key: 'tip', label: 'Hips tipping', min: 0, max: 3, step: 0.05, unit: ' ×' },
  { key: 'twist', label: 'Hips turning', min: 0, max: 3, step: 0.05, unit: ' ×' },
  { key: 'balance', label: 'Balance: hips ahead of feet', min: -20, max: 20, step: 0.5, unit: ' cm' },
  { key: 'sway', label: 'Hips swing sideways', min: -10, max: 10, step: 0.25, unit: ' cm' },
  { key: 'tipping', label: 'Upper body swings sideways', min: 0, max: 5, step: 0.05, unit: ' ×' },
  { key: 'lean', label: 'Leaning forward', min: -15, max: 25, step: 0.5, unit: '°' },
  { key: 'shoulders', label: 'Shoulders turning', min: 0, max: 3, step: 0.05, unit: ' ×' },
  { key: 'head', label: 'Head up', min: -25, max: 25, step: 1, unit: '°' },
  { key: 'swing', label: 'Arm swing', min: 0, max: 2.5, step: 0.05, unit: ' ×' },
  { key: 'forearm', label: 'Forearm swing', min: 0, max: 4, step: 0.05, unit: ' ×' },
  { key: 'ahead', label: 'Arms further forward', min: -30, max: 40, step: 1, unit: '°' },
  { key: 'out', label: 'Arms out', min: -12, max: 25, step: 0.5, unit: '°' },
  { key: 'elbow', label: 'Elbows bent more', min: -60, max: 70, step: 1, unit: '°' },
  { key: 'elbowAhead', label: 'Elbow bent more, arm in front', min: -60, max: 70, step: 1, unit: '°' },
  { key: 'elbowBehind', label: 'Elbow bent more, arm behind', min: -60, max: 70, step: 1, unit: '°' },
  { key: 'elbowsOut', label: 'Elbows point in / out', min: -45, max: 60, step: 1, unit: '°' },
  { key: 'handsOut', label: 'Hands point in / out', min: -60, max: 60, step: 1, unit: '°' },
];

/** What differs from the game's, to copy. */
export function changed({ traits, walk, jog, sprint, stand }: Animation): Record<string, object> {
  const of = (now: object, was: object) => Object.fromEntries(Object.entries(now).filter(([k, v]) => v !== (was as Record<string, unknown>)[k]));
  return Object.fromEntries(Object.entries({ traits: of(traits, ANIMATION.traits), walk: of(walk, ANIMATION.walk), jog: of(jog, ANIMATION.jog), sprint: of(sprint, ANIMATION.sprint), stand: of(stand, ANIMATION.stand) }).filter(([, v]) => Object.keys(v).length));
}

/** What is saved of it as the game's (src/defaults/style.ts); and saved, what the page starts from. */
export const toSave = ({ traits, walk, jog, sprint, stand }: Animation) => ({ traits, walk, jog, sprint, stand: manner(stand) });
export function nowSaved(now: Animation) {
  for (const gait of GAITS) for (const was of [STYLE_DEFAULTS[gait], ANIMATION[gait]]) Object.assign(was, now[gait]);
  for (const was of [TRAITS_DEFAULTS, ANIMATION.traits]) Object.assign(was, now.traits);
  Object.assign(ANIMATION.stand, now.stand);
  Object.assign(MAN, manner(now.stand));
}

export function AnimationSliders({ value, onChange }: { value: Animation; onChange(next: Animation): void }) {
  useEffect(() => {
    for (const gait of GAITS) Object.assign(STYLE[gait], value[gait]);
    Object.assign(TRAITS, value.traits);
    Object.assign(MANNERS.man!, stoodAs(manner(value.stand), value.traits));
  }, [value]);
  useEffect(
    () => () => {
      for (const gait of GAITS) Object.assign(STYLE[gait], STYLE_DEFAULTS[gait]);
      Object.assign(TRAITS, TRAITS_DEFAULTS);
      Object.assign(MANNERS.man!, stoodAs(MAN, TRAITS_DEFAULTS));
    },
    [],
  );
  const slider = (label: string, v: number, min: number, max: number, step: number, unit: string, set: (v: number) => void, about?: string) => (
    <label key={label} title={about}>
      <span>
        {label} <output>{v + unit}</output>
      </span>
      <input type="range" className="ui-range" min={min} max={max} step={step} value={v} style={rangeFill(v, min, max)} onChange={(e) => set(e.target.valueAsNumber)} />
    </label>
  );
  return (
    <>
      <label>
        <input type="checkbox" checked={value.place} onChange={(e) => onChange({ ...value, place: e.target.checked })} /> Move in place
        <HelpTip label="Move in place">Steer him as usual; let go, and he goes on that way at this speed (0: he stops).</HelpTip>
      </label>
      {value.place && slider('Speed in place', value.speed, 0, FASTEST, 0.1, ' m/s', (speed) => onChange({ ...value, speed }))}
      {slider('Slow motion', value.slow, 0.1, 1, 0.05, ' ×', (slow) => onChange({ ...value, slow }))}
      {LIKE.map(({ key, label, about, min, max, step, unit }) => slider(label, value.traits[key], min, max, step, unit, (v) => onChange({ ...value, traits: { ...value.traits, [key]: v } }), about))}
      <Section id="camera:animation:details" title="Details, pace by pace" className="camera-trial-group" closed>
      {GAITS.map((gait) => (
        <Section key={gait} id={`camera:animation:${gait}`} title={`Animation: ${{ walk: 'walking', jog: 'jogging', sprint: 'sprinting' }[gait]}`} className="camera-trial-group" closed>
          {ROWS.map(({ key, label, min, max, step, unit }) => slider(label, value[gait][key], min, max, step, unit, (v) => onChange({ ...value, [gait]: { ...value[gait], [key]: v } })))}
        </Section>
      ))}
      <Section id="camera:animation:stand" title="Animation: standing" className="camera-trial-group" closed>
        {slider('Feet apart', value.stand.feet, 12, 50, 1, ' cm', (feet) => onChange({ ...value, stand: { ...value.stand, feet } }))}
        {slider('Knees bent', value.stand.knees, 0, 40, 0.5, '°', (knees) => onChange({ ...value, stand: { ...value.stand, knees } }))}
        {slider('Arms out', value.stand.arms, -6, 20, 0.5, '°', (arms) => onChange({ ...value, stand: { ...value.stand, arms } }))}
      </Section>
      </Section>
    </>
  );
}
