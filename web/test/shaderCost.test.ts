// What keeps the scene's shaders cheap to compile (the owner's request, 2026-12-06: the first load waits for them). No
// WebGL in the tests: this reads the sources, as glAurora.test.ts does.
import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const lib = new URL('../src/lib/', import.meta.url);
/** Play in 3D's own shaders too (docs/LAND_UP_CLOSE_PLAN.md phase 0): its GLSL files and its programs. */
const camera = new URL('../src/tuner/camera/', import.meta.url);
const read = (dir: URL, name: RegExp, as = '') =>
  readdirSync(dir)
    .filter((f) => name.test(f))
    .map((file) => ({ file: `${as}${file}`, text: readFileSync(new URL(file, dir), 'utf8').replace(/\r\n/g, '\n') }));
const sources = [...read(lib, /^gl\w+\.ts$/), ...read(camera, /^(gl\w+|\w+Glsl)\.ts$/, 'camera/')];

/** Every GLSL loop: what its counter stops at, and what it holds. */
const loops = sources.flatMap(({ file, text }) =>
  [...text.matchAll(/for \(int \w+ = [^;]+; \w+ <=? ([^;]+); [^)]*\)\s*/g)].map((m) => {
    const from = m.index + m[0].length;
    let end = from;
    if (text[from] === '{') {
      let depth = 0;
      do depth += text[end] === '{' ? 1 : text[end] === '}' ? -1 : 0;
      while (depth > 0 && ++end < text.length);
    } else end = text.indexOf(';', from);
    return { at: `${file}: ${m[0].trim()}`, bound: m[1]!, body: text.slice(from, end + 1) };
  }),
);
/** Taken in a loop, these change with how the loop is compiled. */
const derived = (body: string) => /\b(fwidth|dFdx|dFdy|texture)\(/.test(body);

describe("the shaders' loops", () => {
  it("are found (the clouds', the smoke's, the springs', the aurora's, the sky's)", () => {
    expect(loops.length).toBeGreaterThan(30);
    expect(loops.filter((l) => l.bound.includes('u_zero')).length).toBeGreaterThanOrEqual(4);
  });

  it("over a noise's octaves have a bound the compiler can't know (it would copy them out: a second more in Floorp)", () => {
    const noisy = loops.filter((l) => /\b(gnoise|vnoise|fbm)\(/.test(l.body) && !derived(l.body));
    expect(noisy.length).toBeGreaterThanOrEqual(4);
    for (const l of noisy) expect(l.bound, l.at).not.toMatch(/^[\d.]+$|^[A-Z_]+$/);
  });

  it('that take a derivative or read a texture by its size on the screen keep their fixed bound', () => {
    for (const l of loops.filter((l) => derived(l.body))) expect(l.bound, l.at).not.toContain('u_zero');
  });

  it('count to u_zero as 0: nothing ever sets it', () => {
    // (But the tiles' maker, which gives it its 0 itself: a worker's program has no one else to, tileLists.test.ts.)
    for (const { file, text } of sources.filter((s) => s.file !== 'camera/glTiles.ts')) expect(text, file).not.toMatch(/\bu\.u_zero\b|['"`]u_zero['"`]/);
  });
});

describe("the clouds' decks", () => {
  const main = sources.find((s) => s.file === 'glDecks.ts')!.text.split('void main() {')[2]!;

  it("take a pixel's width at the top, used there too (the lenses alone using it, Windows' compiler took it inside their branch: lenses where there were none)", () => {
    const at = main.indexOf('fwidth(dir)');
    expect(at).toBeGreaterThan(0);
    expect(main.slice(at)).toMatch(/^fwidth\(dir\)\), 1e-5\);\n {2}if \(min\(dir\.y, 10\.0 - pixA\) <= 0\.0005\) discard;/);
  });

  it("work the lenses out before the decks' loop, not in it (inside, the compile was half as long again)", () => {
    expect(main.indexOf('lensed(')).toBeGreaterThan(0);
    expect(main.indexOf('lensed(')).toBeLessThan(main.indexOf('for (int'));
    expect(main.split('lensed(')).toHaveLength(2);
  });
});
