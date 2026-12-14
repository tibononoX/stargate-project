// Play in 3D's pause menu (src/tuner/camera/pause.ts; the owner's request, 2026-12-11): Esc steps back one page at a time.
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { DEV_APP, SAME_PRESS, SERVER_LIST, TABS, escaped, escapedAt, inDevApp, mouseGiven } from '../src/tuner/camera/pause.ts';

describe("Play in 3D's pause menu", () => {
  it('opens on Esc, and Esc goes back a step: from the options to the menu, from the menu to the game', () => {
    expect(escaped(null)).toBe('main');
    expect(escaped('main')).toBeNull();
    for (const tab of TABS) expect(escaped(tab)).toBe('main');
    expect(TABS).toEqual(['game', 'controls', 'graphics', 'sound', 'debug']);
  });

  it('opens when the browser gives the mouse back (its own Esc), never over itself, nor while the view is prepared', () => {
    expect(mouseGiven(null, false)).toBe('main');
    expect(mouseGiven('sound', false)).toBe('sound');
    expect(mouseGiven(null, true)).toBeNull();
  });

  it('takes the Esc some browsers send just after giving the mouse back as that same press', () => {
    expect(escapedAt('main', 1000 + SAME_PRESS - 1, 1000)).toBe('main');
    expect(escapedAt('main', 1000 + SAME_PRESS + 1, 1000)).toBeNull();
    expect(escapedAt(null, 5000, -Infinity)).toBe('main');
  });

  it('has the server list only in the desktop app’s dev build, which catches the address it goes to', () => {
    const chrome = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.0.0 Safari/537.36';
    expect(inDevApp(chrome)).toBe(false);
    expect(inDevApp(`${chrome.replace(' Safari', ' stargate-desktop/0.1.0 Electron/45.7.0 Safari')}`)).toBe(false);
    expect(inDevApp(`${chrome} ${DEV_APP}`)).toBe(true);
    // (desktop/dev.js is plain JavaScript outside the workspaces: the same two words there.)
    const dev = readFileSync(new URL('../../desktop/dev.js', import.meta.url), 'utf8');
    expect(dev).toContain(`const DEV_APP = '${DEV_APP}';`);
    expect(dev).toContain(`const SERVER_LIST = '${SERVER_LIST}';`);
    expect(dev).toMatch(/wc\.setUserAgent\(`\$\{wc\.getUserAgent\(\)\} \$\{DEV_APP\}`\)/);
    expect(readFileSync(new URL('../../desktop/site.js', import.meta.url), 'utf8')).not.toContain(DEV_APP);
  });

  it('has no "?" by its title: "Paused" alone (the owner, 2026-12-14)', () => {
    const menu = readFileSync(new URL('../src/tuner/camera/PauseMenu.tsx', import.meta.url), 'utf8');
    expect(menu).toContain('<h1>Paused</h1>');
    expect(menu).not.toContain('HelpTip');
    expect(readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8')).not.toContain('<HelpTip label="How to play">');
  });
});
