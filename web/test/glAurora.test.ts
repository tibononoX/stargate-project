// The aurora's renderer (lib/glAurora.ts) must never stall the page: its shader once took seconds to compile, the
// page frozen while the aurora came up (its fixed loops unrolled by Windows' shader compiler into hundreds of copies).
// No WebGL in the tests: this reads the source, as hooks.test.ts does.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const src = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), 'utf8');

describe("the aurora's renderer", () => {
  const renderer = src('lib/glAurora.ts');
  const fs = renderer.slice(renderer.indexOf('const FS'), renderer.indexOf('export class AuroraRenderer'));

  it('loops a number of times known only when drawing (no fixed bound for a compiler to unroll)', () => {
    for (const loop of fs.matchAll(/for \(int \w+ = 0; \w+ < ([\w.]+);/g)) expect(loop[1], loop[0]).not.toMatch(/^\d+$|^[A-Z_]+$/);
    expect(fs).not.toMatch(/const int/);
  });

  it('compiles without waiting for it (lib/glProgram.ts: aside where the browser can, else in waves), and draws once it is ready', () => {
    expect(renderer).toContain('requestProgram(');
    expect(renderer).not.toContain('COMPILE_STATUS');
    expect(renderer).not.toContain('LINK_STATUS');
    const helper = src('lib/glProgram.ts');
    expect(helper).toContain('KHR_parallel_shader_compile');
    expect(helper).toContain('COMPLETION_STATUS_KHR');
    expect(helper).not.toContain('COMPILE_STATUS');
  });

  it('stays on the page through the day on a planet with aurorae, hidden, so it compiles once', () => {
    const scene = src('features/PlanetScene.tsx');
    expect(scene).toMatch(/\{auroraOf && auroraNear && card && \(\s*<GlAurora/);
  });
});
