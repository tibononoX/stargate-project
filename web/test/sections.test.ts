// Which settings sections are open, kept in the browser (lib/sections.ts).
import { describe, expect, it } from 'vitest';
import { readSections, SECTIONS_KEY, writeSection } from '../src/lib/sections.ts';

const memory = () => {
  const kept = new Map<string, string>();
  return { getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => void kept.set(k, v), kept };
};

describe('the settings sections kept open or closed', () => {
  it('keeps each section by its id, under one key', () => {
    const store = memory();
    expect(readSections(store)).toEqual({});
    writeSection(store, 'viewer:sky', false);
    writeSection(store, 'editor:world', true);
    writeSection(store, 'viewer:sky', true);
    expect(readSections(store)).toEqual({ 'viewer:sky': true, 'editor:world': true });
    expect([...store.kept.keys()]).toEqual([SECTIONS_KEY]);
  });

  it('ignores what it did not write (a broken or foreign value)', () => {
    const store = memory();
    store.setItem(SECTIONS_KEY, '{oops');
    expect(readSections(store)).toEqual({});
    store.setItem(SECTIONS_KEY, '[true]');
    expect(readSections(store)).toEqual({});
    store.setItem(SECTIONS_KEY, JSON.stringify({ a: true, b: 'yes', c: 3 }));
    expect(readSections(store)).toEqual({ a: true });
  });
});
