// Which settings sections are open, kept in the browser (lib/sections.ts).
import { createElement as h } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { Section } from '../src/features/Section.tsx';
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

  it('starts with the main sections open but those marked closed, and those inside them closed', () => {
    const section = (id: string, ...children: React.ReactNode[]) => h(Section, { key: id, id, title: id, className: id, closed: id === 'five', children });
    const html = renderToStaticMarkup(h('div', null, section('one', section('two', section('three', 'x'))), section('four', 'y'), section('five', 'z')));
    expect([...html.matchAll(/<details class="(\w+)"( open="")?>/g)].map((m) => [m[1], !!m[2]])).toEqual([['one', true], ['two', false], ['three', false], ['four', true], ['five', false]]);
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
