// Options > Debug > The jumper's flight (docs/jumper-plan/10-flying.md, phase 3; the owner, 2026-12-14: "I'll need to try and fine tune so you can build me a
// menu to edit those and save them as new defaults"): its mass, its limits with its pods in, how soon it reaches what is asked, how long its power takes;
// each changed at once in the jumper as it flies (jumperFly.ts FLIGHT), "Save as new defaults" writing them over the code's own (src/defaults/jumperFlight.ts).
import { useState } from 'react';
import { HelpTip } from '../../features/HelpTip.tsx';
import { SaveDefaults } from '../../features/SaveDefaults.tsx';
import { Section } from '../../features/Section.tsx';
import { rangeFill } from '../../features/rangeFill.ts';
import { FLIGHT, FLIGHT_DEFAULTS, type Flight } from './jumperFly.ts';

type Closed = keyof Flight['closed'];
type Open = keyof Flight['open'];
const OPEN: readonly [Open, string, number, number, string][] = [
  ['up', 'Up', 100, 1, 'm/s'],
  ['down', 'Down', 100, 1, 'm/s'],
  ['forward', 'Forward', 3000, 10, 'm/s'],
  ['least', 'On ahead at least', 300, 5, 'm/s'],
  ['side', 'Left and right', 100, 1, 'm/s'],
  ['yaw', 'Yaw', 180, 1, '°/s'],
  ['pitch', 'Pitch', 180, 1, '°/s'],
  ['roll', 'Roll', 360, 1, '°/s'],
  ['reach', 'Reaches a speed in', 30, 0.5, 's'],
  ['ease', 'Gathers way over', 8, 0.1, 's'],
];
const CLOSED: readonly [Closed, string, number, string][] = [
  ['up', 'Up', 20, 'm/s'],
  ['down', 'Down', 20, 'm/s'],
  ['forward', 'Forward', 60, 'm/s'],
  ['back', 'Back', 30, 'm/s'],
  ['side', 'Left and right', 20, 'm/s'],
  ['yaw', 'Yaw', 120, '°/s'],
  ['pitch', 'Pitch', 120, '°/s'],
  ['roll', 'Roll', 180, '°/s'],
];

export function JumperFlightTuner() {
  const [f, setF] = useState<Flight>(() => structuredClone(FLIGHT));
  const set = (next: Flight) => {
    Object.assign(FLIGHT, structuredClone(next));
    setF(next);
  };
  const row = (label: string, value: number, min: number, max: number, step: number, unit: string, change: (v: number) => void) => (
    <label key={label}>
      <span>
        {label}{' '}
        <output>
          {value} {unit}
        </output>
      </span>
      <input type="range" className="ui-range" min={min} max={max} step={step} value={value} style={rangeFill(value, min, max)} onChange={(e) => change(e.target.valueAsNumber)} />
    </label>
  );
  return (
    <Section
      id="camera:The jumper's flight"
      title="The jumper's flight"
      className="camera-trial-group"
      closed
      tip={
        <HelpTip label="The jumper's flight">
          The puddle jumper as it flies, changed at once: its mass; with its pods in, how fast it goes up, down, forward, back and to either side, and how fast
          it turns about each axis; its speeds growing with its height over the land under it (as its radio altimeter has it: none of that up to Faster
          from, then all of them once more every so many metres higher, to At most times); how soon it reaches a speed asked, and a turning; how long its push ahead takes to grow to all
          of it as it speeds up (gathering way gently: 0, at once); how soon it
          undoes what it drifts aside, up or down past what is asked (turned, its way follows its nose); how long its power takes to come up. In flight mode, its pods out (from Faster from up, and never under it): its speeds and turns, how fast it goes on ahead
          by itself (its throttle&apos;s setting at none), how soon it reaches a speed; its speeds growing with its altitude over the sea, alike on every
          world, twice as fast so high, slowly near the sea and faster and faster higher (as the altitude to some power: 1 in a straight line), never past
          what it could stop from where space begins: the top of its air, or as high over its highest land as its orbital speed goes in 10 s. That speed is
          its space mode&apos;s lowest: there its drive takes over, or hands it back coming in. Far out its speed is held against the stars, from six
          of the planet&apos;s radii in more and more against its turning ground, wholly within three. Pushes at most: how hard its drive speeds it up or brakes it along its way, in
          g (clearing the land ahead as hard as it must; its turns as they are); it never closes on the ground nor on a moon faster than it could stop
          from at part of that (how fast a body comes at it counted within 50 of its radii). Near a moon it is carried along with it, wholly within its
          sphere of influence, then flown by it as by its world, its speeds the moon&apos;s way of seeing them; and with its ground&apos;s turning,
          wholly within three of its radii of its middle (its HUD says MATCHING GROUND SPIN till then). A moon under 300 km of radius is a rock,
          landed on where its ground is, in its own pull (a thousandth of a g and less: its legs as stiff as on the Moon at least). Save as new defaults keeps them in
          the game&apos;s code.
        </HelpTip>
      }
    >
      {row('Mass', f.mass, 1000, 40000, 500, 'kg', (mass) => set({ ...f, mass }))}
      {CLOSED.map(([key, label, max, unit]) => row(`${label}, pods in`, f.closed[key], 0, max, unit === 'm/s' ? 0.5 : 1, unit, (v) => set({ ...f, closed: { ...f.closed, [key]: v } })))}
      {row('Faster from, and flight mode', f.high.from, 0, 50, 0.5, 'm over the land', (from) => set({ ...f, high: { ...f.high, from } }))}
      {row('Once more every', f.high.per, 1, 200, 1, 'm higher', (per) => set({ ...f, high: { ...f.high, per } }))}
      {row('At most', f.high.most, 1, 30, 0.5, 'times', (most) => set({ ...f, high: { ...f.high, most } }))}
      {row('Reaches a speed in', f.reach, 0.1, 6, 0.1, 's', (reach) => set({ ...f, reach }))}
      {row('Gathers way over', f.ease, 0, 3, 0.1, 's', (ease) => set({ ...f, ease }))}
      {OPEN.map(([key, label, max, step, unit]) => row(`${label}, flight mode`, f.open[key], 0, max, step, unit, (v) => set({ ...f, open: { ...f.open, [key]: v } })))}
      {row('Flight mode, twice as fast at', f.well.per, 1000, 100_000, 500, 'm over the sea', (per) => set({ ...f, well: { ...f.well, per } }))}
      {row('Flight mode, its speed rising as the altitude to the power', f.well.curve, 1, 4, 0.1, '', (curve) => set({ ...f, well: { ...f.well, curve } }))}
      {row('Reaches a turning in', f.turnReach, 0.1, 4, 0.1, 's', (turnReach) => set({ ...f, turnReach }))}
      {row('Undoes its drift in', f.grip, 0.05, 3, 0.05, 's', (grip) => set({ ...f, grip }))}
      {row('Power comes up in', f.powerUp, 0.1, 6, 0.1, 's', (powerUp) => set({ ...f, powerUp }))}
      {row('Pushes at most', f.bear, 1, 40, 0.5, 'g', (bear) => set({ ...f, bear }))}
      <div className="camera-menu-keep">
        <SaveDefaults editors={() => ({ jumperFlight: f })} onSaved={() => Object.assign(FLIGHT_DEFAULTS, structuredClone(f))} />
        <button type="button" onClick={() => set(structuredClone(FLIGHT_DEFAULTS))}>
          As they were
        </button>
      </div>
    </Section>
  );
}
