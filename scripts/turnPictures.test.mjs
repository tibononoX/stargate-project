import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import { MOST, handOver, pictures } from './turnPictures.mjs';

const dir = mkdtempSync(path.join(tmpdir(), 'turn-pictures-'));
afterAll(() => rmSync(dir, { recursive: true, force: true }));

describe('the pictures handed over with a finished piece', () => {
  const file = path.join(dir, 'the sea.PNG');
  writeFileSync(file, 'a picture');

  it('are told with or without what they show, and refused where they are none', () => {
    expect(pictures(['--who=plants', `--picture=${file}`, `--picture=${file}| The sea, at dusk `])).toEqual([{ file, words: '' }, { file, words: 'The sea, at dusk' }]);
    expect(pictures(['--who=plants'])).toEqual([]);
    expect(() => pictures([`--picture=${path.join(dir, 'none.png')}`])).toThrow('no such file');
    expect(() => pictures([`--picture=${path.join(dir, 'a.ppm')}`])).toThrow('a .png or a .jpg');
    expect(() => pictures(Array(MOST + 1).fill(`--picture=${file}`))).toThrow('at most');
  });

  it('are copied beside the turns, each with its own line, the first given the newest', () => {
    handOver(dir, 'plants', 'Plants: abc1234.', pictures([`--picture=${file}|One`, `--picture=${file}|Two`]), 5000);
    const names = readdirSync(path.join(dir, 'pictures')).sort();
    expect(names.map((n) => path.extname(n))).toEqual(['.json', '.png', '.json', '.png']);
    const told = names.filter((n) => n.endsWith('.json')).map((n) => JSON.parse(readFileSync(path.join(dir, 'pictures', n), 'utf8')));
    expect(told.map((t) => [t.at, t.who, t.words, t.note])).toEqual([[5000, 'plants', 'One', 'Plants: abc1234.'], [4999, 'plants', 'Two', 'Plants: abc1234.']]);
    expect(readFileSync(path.join(dir, 'pictures', told[0].files[0]), 'utf8')).toBe('a picture');
  });
});
