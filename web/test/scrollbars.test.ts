// The owner's rule: every scrollbar of the site looks the same, in every browser. The style is global (not set
// panel by panel), for Chrome, Edge and Safari (the ::-webkit-scrollbar parts) and for Firefox (the standard
// properties, where those parts are missing); no other stylesheet sets scrollbars of its own.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const SRC = fileURLToPath(new URL('../src/', import.meta.url));
const css = readFileSync(join(SRC, 'app.css'), 'utf8');

function stylesheets(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return stylesheets(path);
    return name.endsWith('.css') ? [path] : [];
  });
}

describe('scrollbars', () => {
  it('are styled for everything that scrolls, in WebKit browsers and in Firefox', () => {
    const lines = css.split(/\r?\n/);
    // At the start of a line: for every element, not one panel's.
    for (const rule of ['::-webkit-scrollbar {', '::-webkit-scrollbar-thumb {', '::-webkit-scrollbar-thumb:hover {']) expect(lines).toContain(rule);
    const firefox = css.match(/@supports not selector\(::-webkit-scrollbar\) \{([\s\S]*?)\n\}/)?.[1] ?? '';
    expect(firefox).toContain('* {');
    expect(firefox).toContain('scrollbar-width: thin;');
    expect(firefox).toContain('scrollbar-color: rgb(61, 45, 37) rgb(83, 81, 81);');
  });

  it('are not styled anywhere else (one look everywhere)', () => {
    for (const file of stylesheets(SRC)) if (!file.endsWith('app.css')) expect(readFileSync(file, 'utf8'), file).not.toMatch(/scrollbar/);
    expect(css.match(/scrollbar-color/g)).toHaveLength(1);
  });
});
