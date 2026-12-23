import { expect, test } from 'vitest';
import { said } from './tell.mjs';

const of = (...args) => said(['--who=load', ...args], 1000);

test('each thing told is a line of its own, with who and when', () => {
  expect(of('--ask=Which one?')).toEqual([{ at: 1000, who: 'load', ask: 'Which one?', id: 'trs' }]);
  expect(of('--new=Fog=thick', '--settled=t1')).toEqual([
    { at: 1000, who: 'load', settled: 't1' },
    { at: 1000, who: 'load', new: 'Fog=thick' },
  ]);
  expect(of('--figure=The load', '--is=5.1', '--was=25', '--unit=s')[0]).toMatchObject({ figure: 'The load', is: 5.1, was: 25, unit: 's' });
});

test('what cannot be told is said, and nothing is written', () => {
  for (const [args, why] of [
    [['--figure=x', '--is=fast', '--unit=ms'], /--is: a figure/],
    [['--asks=x'], /not understood/],
    [[], /nothing to tell/],
  ]) expect(() => of(...args)).toThrow(why);
  expect(() => said(['--who=The Load', '--ask=x'], 1)).toThrow(/short name/);
});

test('a step of a plan is said in the plan\'s own page, not here', () => {
  for (const args of [['steps'], ['--step=p1-05', '--done'], ['--phase=2', '--add=more'], ['--phase=2', '--hours=4-8']])
    expect(() => of(...args)).toThrow(/own page/);
  expect(() => said(['steps'], 1)).toThrow(/own page/);
});
