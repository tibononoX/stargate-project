import { expect, test } from 'vitest';
import { said, steps } from './tell.mjs';

const known = [{ id: 'p1-05', phase: 1, name: 'five', state: 'now' }];
const of = (...args) => said(['--who=load', ...args], 1000, known);

test('each thing told is a line of its own, with who and when', () => {
  expect(of('--step=p1-05', '--done')).toEqual([{ at: 1000, who: 'load', step: 'p1-05', state: 'done', note: '' }]);
  expect(of('--ask=Which one?')).toEqual([{ at: 1000, who: 'load', ask: 'Which one?', id: 'trs' }]);
  expect(of('--new=Fog=thick', '--phase=2', '--hours=4-8')).toEqual([
    { at: 1000, who: 'load', phase: 2, lo: 4, hi: 8 },
    { at: 1000, who: 'load', new: 'Fog=thick' },
  ]);
  expect(of('--figure=The load', '--is=5.1', '--was=25', '--unit=s')[0]).toMatchObject({ figure: 'The load', is: 5.1, was: 25, unit: 's' });
});

test('what cannot be told is said, and nothing is written', () => {
  for (const [args, why] of [
    [['--step=p1-05'], /--now, --done/],
    [['--step=p9-99', '--done'], /no step p9-99/],
    [['--figure=x', '--is=fast', '--unit=ms'], /--is: a figure/],
    [['--phase=2', '--hours=8-4'], /from and to/],
    [['--asks=x'], /not understood/],
    [[], /nothing to tell/],
  ]) expect(() => of(...args)).toThrow(why);
  expect(() => said(['--who=The Load', '--ask=x'], 1)).toThrow(/short name/);
});

test('the steps listed are the plan\'s and those added, as they stand now', () => {
  const plan = { dials: [{ phases: [{ n: 1, steps: [{ id: 'p1-01', name: 'one', state: 'todo' }] }, { n: 2, steps: [{ id: 'p2-01', name: 'two', state: 'todo' }] }] }] };
  const told = [{ phase: 1, add: 'more', id: 'p1-t1' }, { step: 'p1-t1', state: 'now' }, { step: 'p1-01', state: 'done' }];
  expect(steps(plan, told).map((s) => `${s.id} ${s.state}`)).toEqual(['p1-01 done', 'p1-t1 now', 'p2-01 todo']);
});
