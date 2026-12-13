// The 3D world's rocks in the 3D model viewer (models/ModelViewer.tsx, ?model=rocks): a world's ten forms side by side, or one alone, on the ground and in the
// bedrock asked for (&rock=slate&on=tundra&seed=12&form=rock8&snow), as Play in 3D paints them.
import { ROCK_LABELS, ROCKS, type Rock } from '@stargate/shared';
import { useRef, type RefObject } from 'react';
import { HelpTip } from '../../features/HelpTip.tsx';
import { useGlCanvas } from '../../features/useGlCanvas.ts';
import { COVERS, type Cover } from '../camera/cover.ts';
import { eyeOf, focalOf, type Orbit, type Stage } from '../models/orbit.ts';
import { RockRenderer, type Laid } from './glRocks.ts';
import { BROKEN, FORMS, STONES, WORN, type Form } from './make.ts';

export type RockShow = { rock: Rock; seed: number; on: Cover; snow: boolean; form: Form | 'all' };
export const rockAsked = (asked: URLSearchParams): RockShow => ({
  rock: ROCKS.find((r) => r === asked.get('rock')) ?? 'granite',
  seed: Math.round(Number(asked.get('seed'))) || 3000,
  on: COVERS.find((c) => c === asked.get('on')) ?? 'meadows',
  snow: asked.has('snow'),
  form: FORMS.find((f) => f === asked.get('form')) ?? 'all',
});
const NAMES: Record<Form, string> = {
  rock: 'A boulder', rock2: 'A boulder on its end', rock3: 'A low one, mostly buried', rock4: 'Two boulders', rock5: 'A broken block', rock6: 'A slab', rock7: 'Tumbled blocks', rock8: 'The bedrock showing', stone: 'Worn stones', stone2: 'Broken stones',
};
/** Those as they broke behind, those worn round before them, the stones in front. */
const ALL: readonly Laid[] = [BROKEN, WORN, STONES].flatMap((row, j) => row.map((form, i): Laid => ({ form, at: [(i - (row.length - 1) / 2) * 2, (j - 1) * 2], size: j === 2 ? 0.9 : 1.35, turn: i * 1.7 + j })));

export function RockModel({ orbit, stage, from, show, told }: { orbit: RefObject<Orbit>; stage: Stage; from: (o: Orbit) => [number, number, number]; show: RockShow; told: (triangles: readonly number[]) => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const said = useRef('');
  useGlCanvas(
    holder,
    RockRenderer.create,
    (r) => {
      const o = orbit.current;
      const { eye, right, up, back } = eyeOf(o);
      r.draw(show.form === 'all' ? ALL : [{ form: show.form, at: [0, 0], size: 1.35, turn: 0.6 }], show, { eye, right, up, back, focal: focalOf(stage) }, stage, dprNow(), from(o));
      const key = `${show.rock} ${show.seed}`;
      if (said.current !== key) {
        said.current = key;
        told(r.trianglesOf(show));
      }
    },
    'model viewer',
  );
  return <div ref={holder} />;
}
const dprNow = () => window.devicePixelRatio || 1;

export function RockPanel({ show, set, triangles }: { show: RockShow; set: (show: RockShow) => void; triangles: readonly number[] }) {
  const pick = <T extends string>(label: string, value: T, all: readonly (readonly [T, string])[], on: (v: T) => void) => (
    <label>
      {label}
      <select value={value} onChange={(e) => on(e.target.value as T)}>
        {all.map(([id, name]) => (
          <option key={id} value={id}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
  const many = show.form === 'all' ? triangles.reduce((a, b) => a + b, 0) : triangles[FORMS.indexOf(show.form)];
  return (
    <fieldset>
      <legend>
        The rocks{' '}
        <HelpTip label="The rocks">A world’s rocks break as its bedrock does, and no two worlds have the same. Worn ones lie where it is warm and wet, broken ones where it freezes, is dry, bare or steep. What grows on them is by the ground they lie on.</HelpTip>
      </legend>
      {pick('Bedrock', show.rock, ROCKS.map((r) => [r, ROCK_LABELS[r]]), (rock) => set({ ...show, rock }))}
      {pick('On', show.on, COVERS.map((c) => [c, c[0]!.toUpperCase() + c.slice(1)]), (on) => set({ ...show, on }))}
      {pick('Shown', show.form, [['all', 'All of them'], ...FORMS.map((f) => [f, NAMES[f]] as const)], (form) => set({ ...show, form }))}
      <label>
        <input type="checkbox" checked={show.snow} onChange={(e) => set({ ...show, snow: e.target.checked })} /> Snow
      </label>
      <button type="button" onClick={() => set({ ...show, seed: show.seed + 1 })}>
        Another world’s
      </button>
      {many !== undefined && (
        <p className="models-facts">
          World {show.seed}: {Math.round(many).toLocaleString('en')} triangles.
        </p>
      )}
    </fieldset>
  );
}
