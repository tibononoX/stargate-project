import { describe, expect, it } from 'vitest';
import { GAME_PATH, isToolPath } from '../src/tools.js';

describe('the tools (the owner\'s rule, 2026-12-07: admins only)', () => {
  it('are the home page, the viewer, the galaxy explorer and everything under /tools', () => {
    for (const path of ['/', '/viewer', '/Viewer/', '/galaxyexplorer', '/tools', '/tools/', '/tools/sound', '/TOOLS/sun/x']) expect(isToolPath(path), path).toBe(true);
  });

  it('are not the game, its pages, or an address that only looks like one', () => {
    for (const path of [GAME_PATH, '/login', '/signup', '/planet', '/legal', '/reset', '/toolshed', '/viewers', '/anything/else']) expect(isToolPath(path), path).toBe(false);
  });
});
