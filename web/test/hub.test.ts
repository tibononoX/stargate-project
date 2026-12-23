// The hub (the site's home page): every tool on it, each at an address the server keeps for admins (shared tools.ts).
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { isToolPath } from '@stargate/shared';
import { ABOUT, TOOLS, toolAt } from '../src/hub/tools.ts';

const tools = TOOLS.flatMap((group) => group.tools);

describe('the hub', () => {
  it("leads to the game's own pages and to tools the server keeps for admins, each once", () => {
    expect(tools.filter((t) => !isToolPath(t.path)).map((t) => t.path)).toEqual(['/play', '/planet']);
    expect(new Set(tools.map((t) => t.path)).size).toBe(tools.length);
    for (const t of tools) expect(!!t.open, t.path).toBe(t.path.startsWith('/tools/'));
  });

  it('says what each tool is in two lines at most', () => {
    for (const t of tools) expect(t.about.length, t.name).toBeLessThanOrEqual(ABOUT);
  });

  it('has "Stargate Galaxy" next to Play', () => {
    expect(TOOLS[0]!.tools.slice(0, 2).map((t) => t.name)).toEqual(['Play', 'Stargate Galaxy']);
  });

  it("starts nothing of the 3D game that was at Stargate Galaxy's address", () => {
    expect(readFileSync(new URL('../src/hub/tools.ts', import.meta.url), 'utf8')).not.toContain('cameraMain');
  });

  it('opens the tool at an address, however it is typed, and none at another', () => {
    expect(toolAt('/Tools/Sound/')?.name).toBe('Sound tester');
    for (const path of ['/tools', '/tools/nothing', '/viewer']) expect(toolAt(path), path).toBeUndefined();
  });

  // (Not camera.html: the 3D game before Stargate Galaxy, no longer on the site; its page stays for the benches and the Rust game's comparisons.)
  it('has every development page (web/*.html; not the two kept on one machine)', () => {
    const registry = readFileSync(new URL('../src/hub/tools.ts', import.meta.url), 'utf8');
    const pages = readdirSync(new URL('..', import.meta.url)).filter((f) => f.endsWith('.html') && !['index.html', 'bench.html', 'compare.html', 'camera.html'].includes(f));
    expect(pages.length).toBeGreaterThan(8);
    for (const page of pages) {
      const entry = /src="[/]src[/]([^"]+)"/.exec(readFileSync(new URL('../' + page, import.meta.url), 'utf8'))![1]!;
      expect(existsSync(new URL('../src/' + entry, import.meta.url)), page).toBe(true);
      expect(registry, page).toContain(`import('../${entry}')`);
    }
  });
});
