// One light for everything in Play in 3D's world (docs/real-sky-plan/09; the owner, 2026-12-14: "Can't we have a common renderer for everything in the
// world?"): every program the scene asks for that lights what it draws by the scene's light takes the place's lamps (lamps.ts lampsOn: his flashlight,
// the gate's light, any lamp to come) and the air before it (glsl.ts round_ or airAt). A drawing that skips one fails here; a lamp added to lampsOn is
// in all of them at once.
import { afterAll, describe, expect, it, vi } from 'vitest';

/** A graphics card that answers everything and draws nothing. */
function card(): WebGL2RenderingContext {
  return new Proxy({} as Record<string, unknown>, {
    get: (_, k) => {
      if (typeof k === 'string' && /^[A-Z][A-Z0-9_]*$/.test(k)) return k;
      if (k === 'getParameter') return (what: string) => (what === 'VIEWPORT' ? new Int32Array(4) : null);
      return k === 'isEnabled' ? () => false : () => ({});
    },
  }) as unknown as WebGL2RenderingContext;
}

/** Every program Play in 3D's scene asks for, its vertex and fragment shaders (made once for both tests: some 20 s). */
let asked: Promise<[string, string][]> | null = null;
const programs = () => (asked ??= ask());
async function ask() {
  vi.stubGlobal('location', { search: '?seed=3000' });
  vi.stubGlobal('HTMLCanvasElement', class {});
  vi.stubGlobal('document', { fonts: { load: () => new Promise(() => {}) } });
  const { TrialRenderer } = await import('../src/tuner/camera/glTrial.ts');
  const gl = card();
  return new TrialRenderer({ getContext: () => gl } as unknown as HTMLCanvasElement).sources() as [string, string][];
}
/** A shader's own code: its main and what it calls of its own, without the comments. */
const code = (s: string) => s.replace(/\/\/[^\n]*/g, '');
/** Whether a program lights what it draws by the scene's light: what it reflects of it, or the star's and the sky's light read in its main. */
const lights = (vs: string, fs: string) => {
  const main = (s: string) => code(s.slice(s.lastIndexOf('void main')));
  return /reflects\(/.test(main(fs)) || /\bu_direct\b|\bu_ambient\b|LIGHT_DIRECT|litLight\(/.test(main(vs) + main(fs));
};

describe('one light for everything in the world (docs/real-sky-plan/09)', { timeout: 120_000 }, () => {
  afterAll(() => {
    vi.unstubAllGlobals();
    vi.resetModules();
  });

  it('every program that lights what it draws takes the place’s lamps and the air before it', async () => {
    const all = await programs();
    const lit = all.filter(([vs, fs]) => lights(vs, fs));
    // (The land near and far, from high up too; grass, tufts, rocks and plants near and far; him; the trees near and their dots far; the gate's stone and
    // lines, the DHD; the puddle jumper.)
    expect(lit.length).toBeGreaterThanOrEqual(15);
    for (const [vs, fs] of lit) {
      const both = code(vs) + code(fs);
      const name = (fs.match(/\/\/[^\n]{0,80}/) ?? [fs.slice(0, 80)])[0];
      expect(/lampsOn\(/.test(both), `the lamps: ${name}`).toBe(true);
      expect(/round_\(|airAt\(/.test(both), `the air: ${name}`).toBe(true);
    }
    // (The puddle jumper among them, asked for with the rest.)
    const { WORLD_FS } = await import('../src/tuner/ships/glShip.ts');
    expect(lit.some(([, fs]) => fs === WORLD_FS)).toBe(true);
  });

  it('the place’s lamps are one function, the gate’s light Play in 3D’s own: no program reads the 2D game’s spill', async () => {
    const all = await programs();
    for (const [vs, fs] of all) {
      // (lib/glSpill.ts SPILL_GLSL's own uniforms; the gate's stone's corners still have it, its switch off: gateWorld.ts u_own.)
      if (/uniform float u_own;/.test(vs)) continue;
      expect(code(vs) + code(fs)).not.toMatch(/\bu_disc\b|\bu_plumeLight\b|\bu_lampCount\b/);
    }
    const { GATE_LAMPS_GLSL } = await import('../src/tuner/camera/lamps.ts');
    expect(GATE_LAMPS_GLSL).toContain('vec3 lampsOn(vec3 rel, vec3 n, float wrap, vec3 gate) {');
    expect(GATE_LAMPS_GLSL).toContain('return torchOn(rel, n, wrap) + gate;');
    // (And what is molten round the eye, with them: lavaLight.ts; the land lights itself where it is, firePaint.ts.)
    expect(GATE_LAMPS_GLSL).toContain('return torchOn(rel, n, wrap) + gate + lavaLit(rel, n, wrap);');
  });
});
