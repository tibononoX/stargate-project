// The land coloured once a pixel from high up (docs/land-up-close-plan/08-each-pixel-once.md; glLandOnce.ts): when each way is drawn, its buffers'
// size, its normals packed, and B filling every input the far land's shader reads. No WebGL here: its sources are read.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { RADIUS } from '../src/tuner/camera/globe.ts';
import { FROM_G_GLSL, FS_CLASSIFY, FS_COPY, FS_PACK, FS_SMOOTH, G_INPUTS_GLSL, G_LAYERS, ONCE_BYTES, ONCE_ROUND, octOf, octTo, onceSize, onceWay, reliefPass } from '../src/tuner/camera/glLandOnce.ts';

const flying = { once: 2, edges: 0, bare: true, close: false, plain: false, holes: false, grid: false, trial: 0, has1: true, has2: true, hasSmooth: true };

describe('the land coloured once a pixel', () => {
  it('is drawn only from 3 km up, flying, with its programs', () => {
    expect(onceWay(flying)).toEqual({ once: 2, smooth: false });
    expect(onceWay({ ...flying, edges: 1 })).toEqual({ once: 2, smooth: true });
    expect(onceWay({ ...flying, once: 1 })).toEqual({ once: 1, smooth: false });
    for (const off of [{ once: 0 }, { bare: false }, { close: true }, { plain: true }, { holes: true }, { has1: false }]) expect(onceWay({ ...flying, ...off }).once, JSON.stringify(off)).toBe(0);
    // (Step 2 falls back to step 1: with the grid shown, a trial program, or without its own programs.)
    for (const one of [{ grid: true }, { trial: 3 }, { has2: false }]) expect(onceWay({ ...flying, ...one }).once, JSON.stringify(one)).toBe(1);
    expect(onceWay({ ...flying, edges: 1, hasSmooth: false }).smooth).toBe(false);
  });

  it("makes its buffers a little larger than the window, and keeps them as it shrinks", () => {
    expect(onceSize(1920, 1080, [0, 0])).toEqual([1920, 1088]);
    expect(onceSize(1000, 700, [1920, 1088])).toEqual([1920, 1088]);
    expect(onceSize(2000, 1100, [1920, 1088])).toEqual([2048, 1152]);
    for (const v of onceSize(1, 1, [0, 0])) expect(v % ONCE_ROUND).toBe(0);
    expect(ONCE_BYTES.once).toBe(8 + 16 * G_LAYERS + 4 + 4);
  });

  it("packs a normal in 32 bits within 8e-5 of a radian (16 bits a side), never wrapped", () => {
    let worst = 0;
    for (let i = 0; i < 10_000; i++) {
      const z = 1 - (2 * (i + 0.5)) / 10_000;
      const a = i * 2.399963;
      const r = Math.sqrt(1 - z * z);
      const n: [number, number, number] = [r * Math.cos(a), r * Math.sin(a), z];
      const m = octTo(octOf(n));
      worst = Math.max(worst, Math.acos(Math.min(1, n[0] * m[0] + n[1] * m[1] + n[2] * m[2])));
    }
    expect(worst).toBeLessThan(8e-5);
    for (const n of [[0, 0, 1], [0, 0, -1], [1, 0, 0], [0, -1, 0]] as [number, number, number][]) expect(octTo(octOf(n)).map((v) => Math.round(v * 1e6) / 1e6)).toEqual(n.map((v) => v + 0));
  });

  it("fills in B every input the far land's shader reads (glTrial.ts fs), from G's layers or as its vertex shader works it out", () => {
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
    // (Its declarations in JavaScript strings too: their line ends written out. Not those the other kinds alone read: v_ground the grass's, v_snow and v_shown the rocks' and plants'.)
    const far = trial.slice(trial.indexOf('const fs = (kind: number'), trial.indexOf('const BARE =')).replace(/\\n/g, '\n');
    const inputs = [...far.matchAll(/\bin (?:vec[234]|float|ivec4) (v_\w+);/g)].map((m) => m[1]!).filter((v) => !['v_paint', 'v_look', 'v_thin', 'v_air', 'v_shine', 'v_blue', 'v_orange', 'v_choice', 'v_ground', 'v_snow', 'v_shown'].includes(v));
    expect(inputs.length).toBeGreaterThan(12);
    // (Its slopes worked out in G, from its patch's: v_slots a constant, v_abk and v_along read nowhere else; the grid not drawn by B.)
    for (const v of inputs.filter((v) => !['v_slots', 'v_abk', 'v_along'].includes(v))) {
      expect(G_INPUTS_GLSL, v).toMatch(new RegExp(`^(vec[234]|float) ${v};$`, 'm'));
      expect(FROM_G_GLSL, v).toMatch(new RegExp(`\\b${v}(\\.\\w+)? = `));
    }
  });

  it("has its air to the ground itself from space: to the sea's surface where a coarse piece's points lie under it, to the sphere, not to its flat triangles (their net showed in the air before the sea, 2026-12-12)", () => {
    // (The shader's own lines, run here: how far along its way its point is put from its triangle's.)
    const along = FROM_G_GLSL.match(/v_rel = \(v_q - u_lift \+ \((\(h < u_land\.x - dips_ - 0\.01 \? h : max\(h, u_land\.x\)\)[^;]*)\) \* v_way\) \* u_eyeFrame;/)![1]!;
    const lines = FROM_G_GLSL.slice(FROM_G_GLSL.indexOf('float bent ='), FROM_G_GLSL.indexOf('v_rel =')).replace(/\bfloat /g, 'const ');
    const added = new Function('dot', 'sqrt', 'max', 'R_', 'u_up', 'v_q', 'h', 'u_land', 'exp2', 'spacing_', 'v_depth', `${lines} return ${along};`) as (...a: unknown[]) => number;
    const dot = (a: number[], b: number[]) => a.reduce((s, v, k) => s + v * b[k]!, 0);
    const up = [0, 1, 0];
    // (Two of its points so far apart, m, the middle of their triangle's side between them, all over the half of the planet one sees.)
    for (const apart of [60, 7_000, 110_000, 400_000])
      for (const off of [0, 0.02, 0.4, 1.2]) {
        const [a, b] = [off, off + apart / RADIUS].map((t) => [RADIUS * Math.sin(t), RADIUS * Math.cos(t), 0]);
        const middle = a!.map((v, k) => (v + b![k]!) / 2);
        // (The last two: a fine piece's ground in a hollow lower than the sea stays where it lies, docs/biomes-plan/12; a coarse one's at its sea's.)
        for (const [h, stands, depth] of [[-1400, -320, 0], [-320, -320, 0], [2500, 2500, 0], [-1400, -1400, 14], [-321, -321, 16]] as const) {
          const x = added(dot, Math.sqrt, Math.max, RADIUS, up, middle.map((v, k) => v - RADIUS * up[k]!), h, { x: -320 }, (v: number) => 2 ** v, (2 * RADIUS) / 3 / 32, depth);
          expect(Math.hypot(...middle) * (1 + x / RADIUS) - RADIUS, `${apart}, ${off}, ${h}, ${depth}`).toBeCloseTo(stands * (Math.hypot(...middle) / RADIUS), 3);
        }
      }
  });

  it("writes G's layers and its 1/w, and B reads the same layers", () => {
    for (let i = 0; i <= G_LAYERS; i++) expect(FS_PACK).toContain(`layout(location = ${i}) out`);
    for (let i = 0; i < G_LAYERS; i++) expect(FROM_G_GLSL).toContain(`ivec3(p, ${i})`);
    expect(FS_PACK).toContain('gl_FragCoord.w');
    expect(FS_CLASSIFY).toContain('discard');
  });

  it("takes its plane's derivatives before any branch or loop, and skips nothing in its loops (laid into the view: nested loops with continue hung the card)", () => {
    const main = FS_COPY.slice(FS_COPY.indexOf('void main()'));
    expect(main.indexOf('dFdx(z_)')).toBeGreaterThan(0);
    expect(main.indexOf('dFdx(z_)')).toBeLessThan(main.indexOf('if ('));
    expect(main.indexOf('dFdx(z_)')).toBeLessThan(main.indexOf('for ('));
    for (const glsl of [FS_COPY, FS_SMOOTH]) expect(glsl).not.toMatch(/\bcontinue\b|for \([^;]*;[^;]*&&/);
  });

  it("takes no colour from where no land was drawn, however flat the land is seen: at the horizon the empty depth, 1, is on its triangle's plane too (dark dashes there, 2026-12-12)", () => {
    // (The shader's own lines, run here: what it makes of its own pixel, then of one round it. 0: on its plane; 1e9: never taken.)
    const lines = FS_COPY.slice(FS_COPY.indexOf('at_ = p_;') + 9, FS_COPY.indexOf('if (best_ > 0.0)')).replace(/\/\/.*/g, '').replace(/\bfloat (?=\w+ =)/g, 'let ');
    const own = new Function('depth', 'z_', 'tol', `const abs = Math.abs, texelFetch = () => ({ r: depth }); let u_onceDepth, p_, best_; ${lines} return best_;`) as (depth: number, z: number, tol: number) => number;
    const beside = new Function('d', 'z_', 'dz', `const abs = Math.abs, float = Number, o = { x: 0, y: 1 }, dz_ = { x: 0, y: dz }; return ${FS_COPY.match(/float e = ([^;]*);/)![1]};`) as (depth: number, z: number, dz: number) => number;
    // (The land near the far end, its depth changing by so much from one pixel to the next.)
    for (const change of [1e-4, 0.01, 0.1]) {
      const z = 1 - change / 4;
      expect([own(1, z, change / 2), beside(1, z, change / 4)], `empty, ${change}`).toEqual([1e9, 1e9]);
      expect([own(z - change / 4, z, change / 2), own(z - change, z, change / 2)], `land, ${change}`).toEqual([0, 1e9]);
      expect(beside(z - change, z, -change), `land beside it, ${change}`).toBeLessThan(1e-12);
    }
  });
});

describe('from 700 m up, where things still stand on the land', () => {
  it('leaves what is near enough for the ground\'s own detail and the sun\'s maps to the land\'s own programs', () => {
    // (1/w is one over how deep it is, never farther than it is from the eye: marked within the reach of glTrial.ts ground_.)
    expect(FS_CLASSIFY).toContain('max(max(w00, w10), max(w01, w11)) * u_nearGround.y * 1.25 > 1.0;');
    const scene = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
    expect(scene).toContain('float ground_ = 1.0 - smoothstep(u_nearGround.y, u_nearGround.y * 1.25, off);');
    expect(scene).toContain('const onceHigh = !!aloft && aloft.high > (this.kind.dry ? BARE : ONCE_FROM);');
    // (Its edges smoothed by a filter only where nothing else is drawn.)
    expect(scene).toContain('edges: bare ? detail.edges : 0, bare: onceHigh,');
  });
});

describe('its relief finer than its slopes, a step of its own', () => {
  it('has the colour\'s inputs and its relief alone, its normal from G written for the colour to read', () => {
    const source = `out vec4 o;\n${G_INPUTS_GLSL}\nfloat helper() { return 1.0; }\n${FROM_G_GLSL}\nvoid main() {\n  fromG();\n  o = vec4(COLOURS);\n}`;
    const relief = reliefPass(source, '  n = FINER;');
    expect(relief).toContain('layout(location = 0) out uint o;');
    expect(relief).toContain('  g_n = octTo(d.x);');
    expect(relief).toContain('  n = FINER;\n  o = octOf(n);');
    expect(relief).not.toContain('COLOURS');
    expect(relief.match(/void main\(\)/g)).toHaveLength(1);
    expect(FROM_G_GLSL).toContain('  g_n = octTo(texelFetch(u_onceN, p, 0).r);');
    expect(() => reliefPass('void main() {', '')).toThrow();
  });

  it('is drawn before it, given the map\'s numbers it needs, and how its corners read the map', () => {
    const scene = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
    expect(scene.indexOf('gl.useProgram(made.relief.p);')).toBeGreaterThan(0);
    expect(scene.indexOf('gl.useProgram(made.relief.p);')).toBeLessThan(scene.indexOf('gl.useProgram(made.colour.p);'));
    expect(scene).toContain('if (made === this.onceMade?.pack || made === this.onceMade?.relief) this.sky.setLand(made);');
    expect(FS_PACK).toContain('uvec4(packHalf2x16(v_k.xy), packHalf2x16(vec2(v_k.z, v_lie.z)), packHalf2x16(v_lie.xy), octOf(mesh))');
    expect(FROM_G_GLSL).toContain('  g_lie = vec3(unpackHalf2x16(c.z), kz_.y);');
  });
});

describe("the land coloured once a pixel, Graphics' presets", () => {
  it('colour it once a pixel by default and in Medium, High and Ultra, at one sample in Low, the edges the card\'s (the owner\'s choice, 2026-12-11)', async () => {
    const { DETAIL_DEFAULTS, DETAIL_RANGES, PRESETS } = await import('../src/tuner/camera/detail.ts');
    expect([DETAIL_DEFAULTS.once, DETAIL_DEFAULTS.edges]).toEqual([2, 0]);
    expect(Object.fromEntries(Object.entries(PRESETS).map(([k, p]) => [k, [p.once, p.edges]]))).toEqual({ Low: [1, 0], Medium: [2, 0], High: [2, 0], Ultra: [2, 0] });
    expect(DETAIL_RANGES.once).toEqual([0, 2, 1]);
    expect(DETAIL_RANGES.edges).toEqual([0, 1, 1]);
  });
});

describe('the beat that colours it once', () => {
  it('is said anew each beat, before the view in three thirds of the depth, which never does: never the land of a beat before (the owner, 2026-12-17: the ground gone as the jumper came down low)', () => {
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    const off = trial.indexOf('this.onceNow = { once: 0, smooth: false };');
    const close = trial.indexOf('if (v.close) {');
    expect(off).toBeGreaterThan(0);
    expect(close).toBeGreaterThan(off);
    expect(trial.indexOf('this.onceNow = onceWay(')).toBeGreaterThan(close);
  });
});
