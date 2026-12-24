import { expect, test } from 'vitest';
import { said, until } from './tell.mjs';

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

test('how much of the plan is used is told with when it starts again', () => {
  expect(said(['--who=sea', '--plan=45', '--resets=2026-12-27T04:00:00.000Z'], 7)).toEqual([{ at: 7, who: 'sea', plan: 45, resets: Date.UTC(2026, 11, 27, 4), of: '' }]);
  expect(said(['--who=sea', '--plan=11', '--resets=2026-12-27T04:00:00.000Z', '--of=Fable'], 7)[0].of).toBe('Fable');
  for (const wrong of [['--plan=45'], ['--plan=450', '--resets=2026-12-27T04:00:00.000Z'], ['--plan=45', '--resets=Sunday']]) expect(() => said(['--who=sea', ...wrong], 7)).toThrow('--plan');
});

test('a notice has a few words, and may open a page or a folder, never a program', () => {
  expect(said(['--who=sea', '--alert=The boat is in', '--text=Pier 4', '--open=https://example.com/a?b=c&d=1,2', '--until=45m'], 1000)).toEqual([
    { at: 1000, who: 'sea', alert: 'The boat is in', text: 'Pier 4', open: 'https://example.com/a?b=c&d=1,2', until: 1000 + 45 * 60_000, id: 'nrs' },
  ]);
  expect(said(['--who=sea', '--alert=x', `--open=${import.meta.dirname}`], 1)[0].open).toBe(import.meta.dirname);
  for (const open of ['http://example.com', 'file:///c:/x', 'C:/Windows/notepad.exe', 'scripts', 'claude://x']) expect(() => said(['--who=sea', '--alert=x', `--open=${open}`], 1)).toThrow('--open');
  expect(() => said(['--who=sea', `--alert=${'x'.repeat(61)}`], 1)).toThrow('60 letters');
  expect(() => said(['--who=sea', '--new=x', '--text=y'], 1)).toThrow('with --alert');
});

test('until when a notice matters: so long, an hour of the day, or a date', () => {
  const at = new Date(2026, 11, 24, 18, 0).getTime();
  expect(until('2h', at)).toBe(at + 7_200_000);
  expect(until('18:30', at)).toBe(at + 1_800_000);
  expect(until('09:00', at)).toBe(new Date(2026, 11, 25, 9, 0).getTime());
  for (const wrong of ['soon', '2020-01-01']) expect(() => until(wrong, at)).toThrow('--until');
});
