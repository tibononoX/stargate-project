// No world's shaders differ from another's (src/tuner/camera/worldGlsl.ts): the browser keeps the programs it has compiled by their sources, so any world opens
// in a few seconds once one has been drawn (that is what a trip through the gate waits for: docs/WORMHOLE_PLAN.md). What is a world's own is handed over
// in one block that they all read.
import { afterEach, describe, expect, it, vi } from 'vitest';
import { WORLD_GLSL, WORLD_NUMBERS } from '../src/tuner/camera/worldGlsl.ts';

/** A graphics card that answers everything and draws nothing, what is put in its buffers kept. */
function card(kept: { target: unknown; data: unknown }[] = []): WebGL2RenderingContext {
  return new Proxy({} as Record<string, unknown>, {
    get: (_, k) => {
      if (typeof k === 'string' && /^[A-Z][A-Z0-9_]*$/.test(k)) return k;
      if (k === 'getParameter') return (what: string) => (what === 'VIEWPORT' ? new Int32Array(4) : null);
      if (k === 'bufferData') return (target: unknown, data: unknown) => void kept.push({ target, data });
      return k === 'isEnabled' ? () => false : () => ({});
    },
  }) as unknown as WebGL2RenderingContext;
}

/** Play in 3D's page of a seed: every program it asks for, the numbers it gives them. */
async function pageOf(seed: number) {
  vi.resetModules();
  vi.stubGlobal('location', { search: `?seed=${seed}` });
  // (No page here: the gate's symbols wait for their font for ever.)
  vi.stubGlobal('HTMLCanvasElement', class {});
  // (Nor its trees: handed to a worker that never answers, trees/grow.ts. With no worker they were all grown here, 15 s a page, none of it in a program.)
  vi.stubGlobal('Worker', class {
    postMessage() {}
    terminate() {}
    addEventListener() {}
  });
  vi.stubGlobal('document', { fonts: { load: () => new Promise(() => {}) } });
  const { TrialRenderer } = await import('../src/tuner/camera/glTrial.ts');
  const { BODY, SEED, SEEDED } = await import('../src/tuner/camera/planet.ts');
  expect(SEED).toBe(seed);
  const kept: { target: unknown; data: unknown }[] = [];
  const gl = card(kept);
  const sources = new TrialRenderer({ getContext: () => gl } as unknown as HTMLCanvasElement).sources();
  // (The world's numbers, then his flashlight's, the near rocks' lips and the gate's lamps, the same for every world: tuner/camera/torch.ts, mounds.ts,
  // lamps.ts.)
  const blocks = kept.filter((b) => b.target === 'UNIFORM_BUFFER');
  expect(blocks).toHaveLength(4);
  return { sources, radius: BODY.radiusKm * 1000, locked: SEEDED.day.locked !== undefined, block: blocks[0]!.data as ArrayBuffer };
}

describe("the worlds' shaders", { timeout: 60_000 }, () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.resetModules();
  });

  it('are the same for all, whatever their size and their days; their numbers are not', async () => {
    // (Abydos, and the Land of Light, which has one face for ever to its sun.)
    const [abydos, light] = [await pageOf(1700001231), await pageOf(1700011830)];
    expect([abydos.locked, light.locked]).toEqual([false, true]);
    expect(abydos.radius).not.toBe(light.radius);
    expect(abydos.sources.length).toBeGreaterThan(30);
    expect(light.sources.length).toBe(abydos.sources.length);
    light.sources.forEach((s, i) => expect(s[0] === abydos.sources[i]![0] && s[1] === abydos.sources[i]![1], `program ${i}`).toBe(true));
    // (Nowhere is a radius written.)
    for (const { radius } of [abydos, light]) for (const all of abydos.sources) expect(all.some((s) => s.includes(radius.toFixed(1)))).toBe(false);
    expect(new Float32Array(abydos.block)[0]).toBe(Math.fround(abydos.radius));
    expect(new Float32Array(light.block)[0]).toBe(Math.fround(light.radius));
  });

  it('read their numbers where they are laid (std140)', async () => {
    const { laidOut } = await import('../src/tuner/camera/worldBlock.ts');
    const numbers = Object.fromEntries(WORLD_NUMBERS.map(([name, kind, rows], i) => [name, rows ? Array.from({ length: 4 * rows }, (_, k) => 1000 * i + k) : kind === 'vec3' ? [100 + i, 200 + i, 300 + i] : kind === 'vec4' ? [100 + i, 200 + i, 300 + i, 400 + i] : i + 1])) as Parameters<typeof laidOut>[0];
    const block = laidOut(numbers);
    const [floats, ints] = [new Float32Array(block), new Int32Array(block)];
    expect(block.byteLength % 16).toBe(0);
    let at = 0;
    for (const [name, kind, rows] of WORLD_NUMBERS) {
      // (A vec3 begins a row of four, and what comes next may take the row's last place; a vec4 takes a whole row.)
      if (kind === 'vec3' || kind === 'vec4') while (at % 4) at++;
      const of = numbers[name] as number & number[];
      if (kind === 'vec3' || kind === 'vec4') expect([...floats.slice(at, at + of.length)], name).toEqual(of);
      else expect((kind === 'int' ? ints : floats)[at], name).toBe(of);
      at += kind === 'vec3' ? 3 : kind === 'vec4' ? 4 * (rows ?? 1) : 1;
    }
    expect(at).toBeLessThanOrEqual(block.byteLength / 4);
    // (And once in a shader however many of its parts take it in, each number at full precision in both shaders, or they would not link.)
    expect(WORLD_GLSL).toMatch(/#ifndef WORLD_ONCE[\s\S]*#define WORLD_ONCE[\s\S]*#endif/);
    expect(WORLD_GLSL.match(/highp (float|vec3|vec4|int) \w+_(\[\d+\])?;/g)).toHaveLength(WORLD_NUMBERS.length);
  });
});
