import { expect, test } from 'vitest';
import { call, plain, queue, stepped, stopped, usual } from './turnBoard.mjs';

test('a command is told in plain words, the session\'s own first', () => {
  expect(plain({ what: 'bash x.sh', purpose: 'The bushes up close' })).toBe('The bushes up close');
  expect(plain({ what: 'cargo test -j 4 --profile live -p world --test saved' })).toBe('Tests of the land');
  expect(plain({ what: 'bash -c time cargo build --profile live -p desk -p tools 2>&1' })).toBe('Building the game, the docs tool');
  expect(plain({ what: 'target/live/desk.exe --world=3000 --shot=out/a.rgba' })).toBe('Pictures');
  expect(plain({ what: 'npm run check' })).toBe('The full check');
  expect(plain({ what: 'bash C:/Users/x/q/a.sh n3i' })).toBe('A script of its own, a.sh');
});

test('the line is shown in the order it is to start', () => {
  const t = (id, who, asked, more) => ({ id, who, asked, ...more });
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'main', 2), t('c', 'load', 3, { timing: true }), t('d', 'plants', 4)];
  expect(queue(all, 10).map((x) => x.id)).toEqual(['c', 'd', 'b']);
  // (It waits for an open copy that holds no turn: the others go on.)
  expect(queue(all.map((o) => (o.timing ? { ...o, copies: ['editor'], loose: true } : o)), 10).map((x) => x.id)).toEqual(['d', 'b', 'c']);
});

test('how long a turn usually takes comes from those before it, or is not told', () => {
  const d = (ms, code = 0) => ({ who: 'main', what: 'cargo test -p world', started: 0, ended: ms, code });
  const t = { who: 'main', what: 'cargo test -p world --test sea' };
  expect(usual([d(10), d(30), d(20), d(1, 1)], t)).toBe(20);
  expect(usual([], t)).toBeUndefined();
});

test('a task list follows the calls that change it', () => {
  const items = [{ content: 'one', status: 'in_progress' }, { content: 'two', status: 'pending' }, { content: 'three', status: 'pending' }];
  const states = (p) => p.map((i) => i.state[0]).join('');
  const a = stepped([], { items });
  expect(states(a)).toBe('ipp');
  expect(states(stepped(a, { advance: true }))).toBe('cip');
  expect(states(stepped(a, { done: [1], start: 3 }))).toBe('cpi');
  expect(states(stepped(a, { ended: true }))).toBe('cpp');
});

test('only a session\'s own calls count, not the same words elsewhere', () => {
  const says = (name, more = {}) => JSON.stringify({ type: 'assistant', timestamp: '2026-12-23T05:00:00Z', message: { content: [{ type: 'tool_use', name, input: { advance: true } }] }, ...more });
  expect(call(says('mcp__ccd_turn__update_plan')).input).toEqual({ advance: true });
  expect(call(says('mcp__ccd_turn__wrap_up')).input).toEqual({ ended: true });
  expect(call(says('mcp__ccd_turn__update_plan', { isSidechain: true }))).toBeUndefined();
  expect(call(says('Bash'))).toBeUndefined();
  expect(call('{"type":"user","text":"__update_plan\\""}')).toBeUndefined();
});

test('a session whose turn has ended is told as stopped, until it is spoken to', () => {
  const said = '{"type":"assistant"}\n';
  const end = '{"type":"system","subtype":"stop_hook_summary"}\n';
  expect(stopped(said + end)).toBe(true);
  expect(stopped(said + end + '{"type":"user"}\n')).toBe(false);
  expect(stopped(said)).toBe(false);
});
