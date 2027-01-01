import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { clock, elements, keptFiles, keptOr, marksOf, meant, srt, subtitles, told, unsrt, videos, vint } from './showSubs.mjs';

let root;
beforeEach(() => { root = mkdtempSync(path.join(os.tmpdir(), 'showsubs-')); });
afterEach(() => rmSync(root, { recursive: true, force: true }));

// A video of a few hundred bytes, made here: no line of the show is in our tests.
const bytes = (n) => { const out = []; do { out.unshift(n & 255); n = Math.floor(n / 256); } while (n); return Buffer.from(out); };
const el = (id, body, size8 = false) => {
  const b = Buffer.isBuffer(body) ? body : typeof body === 'number' ? bytes(body) : Array.isArray(body) ? Buffer.concat(body) : Buffer.from(body);
  const size = Buffer.alloc(8);
  size.writeBigUInt64BE(BigInt(b.length) | (1n << 56n));
  return Buffer.concat([bytes(id), size8 ? size : Buffer.from([0x40 | (b.length >> 8), b.length & 255]), b]);
};
const block = (track, text) => el(0xa1, [Buffer.from([0x80 | track, 0, 0, 0]), Buffer.from(text)]);
const track = (number, type, codec, lang) => el(0xae, [el(0xd7, number), el(0x83, type), el(0x86, codec), el(0x22b59c, lang)]);

function video({ size8 = false, lang = 'eng' } = {}) {
  const said = [[1000, 1500, 'First line.'], [4000, 900, 'Deuxième, é and all.']];
  const info = el(0x1549a966, el(0x2ad7b1, 1_000_000));
  const tracks = el(0x1654ae6b, [track(1, 1, 'V_TEST', 'und'), track(2, 17, 'S_TEXT/UTF8', 'fre'), track(3, 17, 'S_TEXT/UTF8', lang)]);
  const picture = el(0xa3, [Buffer.from([0x81, 0, 0, 0]), Buffer.alloc(300, 7)]);
  const clusters = said.map(([, lasts, text]) => el(0x1f43b675, [picture, el(0xa0, [block(3, text), el(0x9b, lasts)])], size8));
  const seek = (at) => { const where = Buffer.alloc(3); where.writeUIntBE(at, 0, 3); return el(0x114d9b74, el(0x4dbb, [el(0x53ab, 0x1c53bb6b), el(0x53ac, where)])); };
  let at = seek(0).length + info.length + tracks.length;
  const cues = el(0x1c53bb6b, said.map(([ms], i) => {
    const place = el(0xb7, [el(0xf7, 3), el(0xf1, at), el(0xf0, picture.length)]);
    at += clusters[i].length;
    return el(0xbb, [el(0xb3, ms), place]);
  }));
  const file = path.join(root, 'v.mkv');
  writeFileSync(file, Buffer.concat([el(0x1a45dfa3, 'head'), el(0x18538067, [seek(at), info, tracks, ...clusters, cues], true)]));
  return file;
}

test('a number tells its own length', () => {
  expect(vint(Buffer.from([0x81]), 0, false)).toEqual({ value: 1, n: 1 });
  expect(vint(Buffer.from([0x40, 0x02]), 0, false)).toEqual({ value: 2, n: 2 });
  expect(vint(Buffer.from([0x1a, 0x45, 0xdf, 0xa3]), 0, true)).toEqual({ value: 0x1a45dfa3, n: 4 });
  expect(vint(Buffer.from([0xff]), 0, false).value).toBe(Infinity);
  expect([...elements(Buffer.from([0xd7, 0x81, 5, 0x83, 0x81, 17]))].map((e) => e.id)).toEqual([0xd7, 0x83]);
});

test('the lines are read by the index, whatever the size a cluster is written with', async () => {
  for (const size8 of [false, true]) {
    expect(await subtitles(video({ size8 }))).toEqual({ how: 'index', all: [{ from: 1000, to: 2500, text: 'First line.' }, { from: 4000, to: 4900, text: 'Deuxième, é and all.' }] });
  }
});

test('a video with none in that tongue says what it has', async () => {
  expect(await subtitles(video({ lang: 'spa' }))).toEqual({ how: 'none', has: ['fre S_TEXT/UTF8', 'spa S_TEXT/UTF8'], all: [] });
});

test('a video is read once, then from the folder of those kept', async () => {
  const v = video(), kept = path.join(root, 'kept');
  const first = await keptOr(v, 'eng', kept), again = await keptOr(v, 'eng', kept);
  expect([first.how, again.how]).toEqual(['index', 'kept']);
  expect(again.all).toEqual(first.all);
});

test('an .srt written is read back the same, a line of two rows with it', () => {
  const all = [{ from: 3_723_004, to: 3_724_000, text: 'One\ntwo' }, { from: 3_725_000, to: 3_726_500, text: '1999' }];
  expect(unsrt(srt(all))).toEqual(all);
  expect(clock(3_723_004)).toBe('01:02:03,004');
});

test('Stargate Origins is not canon: never read', () => {
  for (const d of ['1 - SG-1', '4 - Stargate Origins']) { mkdirSync(path.join(root, d)); writeFileSync(path.join(root, d, 'a.mkv'), ''); }
  expect(videos(root)).toEqual([path.join(root, '1 - SG-1', 'a.mkv')]);
});

test('an episode is found by the mark our docs give it, by its season and by its show', () => {
  const at = (show, season, name) => marksOf(path.join('eng', show, season, name));
  expect(at('1 - Stargate SG-1', 'Saison 4', "S04E05 - L'Épreuve (Divide and Conquer).srt")).toEqual(['4.05']);
  expect(at('2 - Stargate Atlantis', 'Saison 1', 'S01E01 & E02 - Une nouvelle ère (Rising).srt')).toEqual(['Atl 1.01', 'Atl 1.02']);
  expect(at('3 - Stargate Universe', 'Saison 2', 'S02E12 - Twin Destinies.srt')).toEqual(['Uni 2.12']);
  const all = ['1.04', '10.04', '4.05', 'Atl 1.01', 'Uni 1.01'];
  const by = (b) => all.filter((m) => meant(m, b));
  expect([by('1'), by('4.05'), by('Atl'), by('Atl 1'), by('SG-1'), by(undefined)]).toEqual([['1.04'], ['4.05'], ['Atl 1.01'], ['Atl 1.01'], ['1.04', '10.04', '4.05'], all]);
});

test('what is kept is listed season by season, the tenth after the ninth, and never Origins', () => {
  const kept = mkdtempSync(path.join(os.tmpdir(), 'subs-'));
  for (const d of ['1 - Stargate SG-1/Saison 10', '1 - Stargate SG-1/Saison 9', 'Stargate Origins/Saison 1']) {
    mkdirSync(path.join(kept, 'eng', d), { recursive: true });
    writeFileSync(path.join(kept, 'eng', d, 'S01E01 - x.srt'), '');
  }
  expect(keptFiles(kept, 'eng').map((n) => path.basename(path.dirname(n)))).toEqual(['Saison 9', 'Saison 10']);
  expect(keptFiles(kept, 'fre')).toEqual([]);
  rmSync(kept, { recursive: true });
});

test('what is found is told in few lines: an episode named once, places that touch as one, a common word cut short with where it is said most', () => {
  const ep = (mark, ...said) => ({ mark, all: said.map((text, i) => ({ s: i * 61, text })) });
  const two = [ep('1.01', 'a gate', 'no', 'the gate', 'x', 'y', 'z', 'Gate'), ep('4.05', 'none')];
  expect(told(two, { find: 'gate' })).toEqual(['1.01\n 0:00 a gate', ' 2:02 the gate', ' 6:06 Gate', '3 found']);
  expect(told(two, { find: 'gate', around: 1 })).toEqual(['1.01\n>0:00 a gate', ' 1:01 no', '>2:02 the gate', ' 3:03 x', ' ..\n 5:05 z', '>6:06 Gate', '3 found']);
  expect(told(two, { at: '00:02:02' })).toEqual(['1.01\n 2:02 the gate']);
  const many = told([ep('1.01', 'gate', 'gate'), ep('1.03', ...Array(60).fill('gate'))], { find: 'gate' });
  expect(many.length).toBe(41);
  expect(many.at(-1)).toMatch(/^The first 40 lines of 62 found, in 2 episodes; most in 1\.03 \(60\), 1\.01 \(2\)\./);
  expect(told([ep('1.03', ...Array(60).fill('gate'))], { find: 'gate', most: Infinity }).length).toBe(61);
});
