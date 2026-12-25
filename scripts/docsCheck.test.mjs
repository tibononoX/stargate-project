import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test, vi } from 'vitest';
import { check, faults, gameList, headings, links, slug } from './docsCheck.mjs';

// (Two of these start git, which takes seconds beside builds.)
vi.setConfig({ testTimeout: 60_000 });

const held = (pages, days, more = []) => {
  const all = new Map(Object.entries({ 'CLAUDE.md': '[k](docs/KNOWLEDGE.md)', 'docs/KNOWLEDGE.md': '# Known', ...pages }));
  return faults(all, (p) => all.has(p) || more.includes(p), days);
};

test('a heading is named as GitHub names it, a second of the same name counted', () => {
  expect(slug('The `owner`\'s **choices**, 2026-12-24')).toBe('the-owners-choices-2026-12-24');
  expect([...headings('# A b\n## A b\n```\n# Not one\n```\n<a id="own"></a>')]).toEqual(['a-b', 'a-b-1', 'own']);
});

test('links are read, but not the web\'s nor what is shown as code', () => {
  expect(links('[a](b.md#c) [w](https://x.y) `[n](o.md)`\n```\n[n](o.md)\n```\n[s](<d.md>)')).toEqual(['b.md#c', 'd.md']);
});

test('the list of what is in the game keeps to what the overview has room for', () => {
  const lines = (n) => Array.from({ length: n }, (_, i) => `- **Line ${i}**: ${'more of it '.repeat(9)}`).join('\n');
  const plans = '# Plans\n| The land | here |\n';
  const page = (body) => `# In the game\n\n- **${'A rule of the page itself, long. '.repeat(3)}** More.\n\n## 1. The land\n\n${body}\n\n## 2. Plants\n\n- **Trees**: many\n`;
  expect(gameList(page(`${lines(7)}\n- **${'é'.repeat(40)}**: x`.replace('- **Line 0**', 'Line 0')), plans)).toEqual([]);
  expect(gameList(page(lines(8)), plans)).toEqual([expect.stringContaining('8 lines under "1. The land", 7 at most')]);
  expect(gameList(page(`- **${'a'.repeat(41)}**: x`), plans)).toEqual([expect.stringContaining('41 letters, 40 at most')]);
  expect(gameList(page('- To come: frost (The land); animals').replaceAll('\n', '\r\n'), plans)).toEqual([]);
  expect(gameList(page(`- To come: frost (The lands); ${'b'.repeat(41)}`), plans)).toEqual([expect.stringContaining('does not have, The lands'), expect.stringContaining('41 letters')]);
  // (And it is one of the docs' faults.)
  expect(held({ 'docs/KNOWLEDGE.md': '[a](IN_THE_GAME.md)', 'docs/IN_THE_GAME.md': page(lines(8)) })).toHaveLength(1);
});

test('docs in order have nothing wrong', () => {
  expect(held({ 'docs/KNOWLEDGE.md': '[a](A.md#one) [code](../web/a.ts#L3) [folder](a/)', 'docs/A.md': '# One\n[up](#one)' }, [], ['web/a.ts', 'docs/a'])).toEqual([]);
});

test('a link to nothing and to a heading that is gone are told', () => {
  const said = held({ 'docs/KNOWLEDGE.md': '[a](A.md#two) [b](B.md)', 'docs/A.md': '# One' });
  expect(said).toHaveLength(2);
  expect(said[0]).toMatch(/KNOWLEDGE\.md: a link to a heading that is not there, A\.md#two/);
  expect(said[1]).toMatch(/a link leads nowhere, B\.md/);
});

test('a page no link leads to is told, two that lead to each other alone too; not one outside the docs', () => {
  const said = held({ 'docs/A.md': '[b](B.md)', 'docs/B.md': '[a](A.md)', 'web/README.md': 'x' });
  expect(said.map((s) => s.split(':')[0])).toEqual(['docs/A.md', 'docs/B.md']);
});

test('a page too long is told, but for the journal\'s and those left so', () => {
  const long = 'x\n'.repeat(300);
  const all = '[a](A.md) [w](W.md) [j](journal/2026-12-12.md) [s](terrain/sources.md)';
  const said = held({ 'docs/KNOWLEDGE.md': all, 'docs/A.md': long, 'docs/W.md': 'x'.repeat(50_000), 'docs/journal/2026-12-12.md': long, 'docs/terrain/sources.md': long });
  expect(said).toHaveLength(2);
  expect(said[0]).toMatch(/docs\/A\.md: too long to be read, 300 lines/);
  expect(said[1]).toMatch(/docs\/W\.md: too long to be read, 1 lines, 50 KB/);
});

test('a past day with commits and no page is told; in a folder and as a branch has it', () => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'docs-check-'));
  const git = (...a) => execFileSync('git', ['-C', dir, '-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { env: { ...process.env, GIT_COMMITTER_DATE: '2026-12-20T12:00:00', GIT_AUTHOR_DATE: '2026-12-20T12:00:00' }, stdio: 'pipe' });
  try {
    mkdirSync(path.join(dir, 'docs'));
    writeFileSync(path.join(dir, 'CLAUDE.md'), '[k](docs/KNOWLEDGE.md)\r\n');
    writeFileSync(path.join(dir, 'docs', 'KNOWLEDGE.md'), '# Été known\r\n[here](#été-known)\r\n');
    git('init', '-q', '-b', 'trunk');
    git('add', '.');
    git('commit', '-q', '-m', 'x');
    const missing = ['docs/journal/2026-12-20.md: that day has commits and no page in the journal'];
    expect(check(dir, 'trunk', new Date(2026, 11, 21))).toEqual({ pages: 2, faults: missing });
    expect(check(dir, undefined, new Date(2026, 11, 21)).faults).toEqual(missing);
    // (Not on the day itself, which is written at its end.)
    expect(check(dir, 'trunk', new Date(2026, 11, 20)).faults).toEqual([]);
    // (What the folder has and the branch has not.)
    writeFileSync(path.join(dir, 'docs', 'KNOWLEDGE.md'), '[gone](gone.md)');
    expect(check(dir, undefined, new Date(2026, 11, 20)).faults).toHaveLength(1);
    expect(check(dir, 'trunk', new Date(2026, 11, 20)).faults).toEqual([]);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
