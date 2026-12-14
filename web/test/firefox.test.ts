// Play in 3D in Chromium browsers only (the owner, 2026-12-14): Firefox and the browsers made from it get a page saying so (tuner/camera/firefox.tsx).
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { isFirefox } from '../src/tuner/camera/firefox.tsx';

const AGENTS = {
  chrome: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
  edge: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0',
  electron: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) stargate-desktop/0.1.0 Chrome/130.0.6723.191 Electron/33.4.0 Safari/537.36',
  firefox: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0',
  floorp: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:128.0) Gecko/20100101 Firefox/128.0 Floorp/11.20.0',
  firefoxIos: 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) FxiOS/133.0 Mobile/15E148 Safari/605.1.15',
};

describe('Play in 3D and Firefox', () => {
  it('tells Firefox and its forks from the Chromium browsers', () => {
    expect(isFirefox(AGENTS.firefox)).toBe(true);
    expect(isFirefox(AGENTS.floorp)).toBe(true);
    for (const a of [AGENTS.chrome, AGENTS.edge, AGENTS.electron, AGENTS.firefoxIos]) expect(isFirefox(a)).toBe(false);
  });
  it('shows the page before anything of the planet is made', () => {
    const main = readFileSync(new URL('../src/tuner/cameraMain.tsx', import.meta.url), 'utf8');
    expect(main).toMatch(/if \(isFirefox\(navigator\.userAgent\)\) root\.render\(<NoFirefox \/>\);\s*else start\(\);/);
    expect(main.indexOf('isFirefox(navigator')).toBeLessThan(main.indexOf('planetReady('));
  });
});
