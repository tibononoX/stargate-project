// A fragment shader's integers are mediump unless it says otherwise (GLSL ES 3.00), and Vulkan on an NVIDIA card keeps them
// to 16 bits (Direct3D doesn't): the noise of whole cells hashed with uints (globeGlsl.ts one3) gave garbage there, the sky
// full of black dots (the Milky Way's, 2026-12-11). So every fragment shader that hashes with integers, itself or through
// the GLSL it takes in (${NAME}), says `precision highp int`. This test reads the sources: their template literals.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const SRC = fileURLToPath(new URL('../src/', import.meta.url));

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return name === 'dev' ? [] : files(path);
    return /\.ts$/.test(name) ? [path] : [];
  });
}

/** A template literal from its opening backtick: its text, the expressions in its ${...} (nested literals in them read through), and where it ends. */
function literal(src: string, start: number): { text: string; names: string[]; end: number } {
  let text = '';
  const names: string[] = [];
  let i = start + 1;
  while (i < src.length) {
    const c = src[i];
    if (c === '\\') {
      text += src.slice(i, i + 2);
      i += 2;
    } else if (c === '`') {
      return { text, names, end: i + 1 };
    } else if (c === '$' && src[i + 1] === '{') {
      // The expression, to its matching brace, its own literals read as part of it.
      let depth = 1;
      let j = i + 2;
      let expr = '';
      while (j < src.length && depth > 0) {
        const d = src[j];
        if (d === '`') {
          const inner = literal(src, j);
          text += inner.text;
          names.push(...inner.names);
          j = inner.end;
          continue;
        }
        if (d === "'" || d === '"') {
          j = quoted(src, j);
          continue;
        }
        if (d === '{') depth++;
        if (d === '}') depth--;
        if (depth > 0) expr += d;
        j++;
      }
      names.push(...(expr.match(/\b[A-Z][A-Z0-9_]*\b/g) ?? []));
      text += '${}';
      i = j;
    } else {
      text += c;
      i++;
    }
  }
  throw new Error(`a template literal not closed at ${start}`);
}

/** Past a '...' or "..." string from its opening quote. */
function quoted(src: string, start: number): number {
  let i = start + 1;
  while (i < src.length && src[i] !== src[start]) i += src[i] === '\\' ? 2 : 1;
  return i + 1;
}

type Lit = { text: string; names: string[]; file: string };
/** Each file's own GLSL constants, and where the names it imports come from (a name is the file's own first, as TypeScript has it). */
const local = new Map<string, Map<string, Lit>>();
const imported = new Map<string, Map<string, { file: string; name: string }>>();
const shaders: Lit[] = [];
for (const file of files(SRC)) {
  const src = readFileSync(file, 'utf8');
  const own = new Map<string, Lit>();
  local.set(file, own);
  const from = new Map<string, { file: string; name: string }>();
  imported.set(file, from);
  for (const m of src.matchAll(/import\s*(?:type\s*)?\{([^}]*)\}\s*from\s*'(\.[^']+)'/g)) {
    const path = resolve(dirname(file), m[2]!);
    for (const part of m[1]!.split(',')) {
      const [name, as] = part.trim().split(/\s+as\s+/);
      if (name) from.set(as ?? name, { file: path, name });
    }
  }
  // (Outside the literals: comments and quoted strings skipped, their backticks not literals.)
  for (let i = 0; i < src.length; ) {
    const c = src[i];
    if (c === '/' && src[i + 1] === '/') {
      i = src.indexOf('\n', i);
      if (i < 0) break;
      continue;
    }
    if (c === '/' && src[i + 1] === '*') {
      i = src.indexOf('*/', i) + 2;
      continue;
    }
    if (c === "'" || c === '"') {
      i = quoted(src, i);
      continue;
    }
    if (c !== '`') {
      i++;
      continue;
    }
    const lit = { ...literal(src, i), file };
    const name = src.slice(Math.max(0, i - 80), i).match(/\bconst\s+([A-Z][A-Z0-9_]*)\s*(?::\s*\w+\s*)?=\s*$/)?.[1];
    if (name) own.set(name, lit);
    if (lit.text.startsWith('#version 300 es')) shaders.push(lit);
    i = lit.end;
  }
}

/** The GLSL constant a name stands for in a file. */
function find(name: string, file: string, depth = 0): Lit | undefined {
  const own = local.get(file)?.get(name);
  if (own || depth > 5) return own;
  const from = imported.get(file)?.get(name);
  return from && find(from.name, from.file, depth + 1);
}

const HASHES = /\buint\b|\buvec[234]\b|\bone3\(/;
/** Whether a piece of GLSL hashes with integers, itself or through what it takes in. */
function hashes(lit: Lit, seen = new Set<Lit>()): boolean {
  if (HASHES.test(lit.text)) return true;
  return lit.names.some((n) => {
    const got = find(n, lit.file);
    if (!got || seen.has(got)) return false;
    seen.add(got);
    return hashes(got, seen);
  });
}

const fragment = (text: string) => !/\bgl_Position\b/.test(text) && /\bout\s+(highp\s+|mediump\s+)?u?vec[234]\b/.test(text);

describe("the shaders' integers", () => {
  it('finds the fragment shaders and the GLSL they take in', () => {
    expect(shaders.filter((s) => fragment(s.text)).length).toBeGreaterThan(50);
    const sky = join(SRC, 'tuner', 'camera', 'glSky360.ts');
    // (The sky takes the globe's GLSL in from globeGlsl.ts, which hashes its whole cells; the event horizon's NOISE isn't glMap.ts's.)
    expect(hashes(find('GLOBE_GLSL', sky)!)).toBe(true);
    expect(find('NOISE', join(SRC, 'lib', 'eventHorizon.ts'))?.file).toBe(join(SRC, 'lib', 'eventHorizon.ts'));
  });
  it('are highp in every fragment shader that hashes with them', () => {
    const low = shaders
      .filter((s) => fragment(s.text) && hashes(s) && !/precision\s+highp\s+int\s*;/.test(s.text))
      .map((s) => `${relative(SRC, s.file)}: ${s.text.split('\n').slice(0, 3).join(' | ')}`);
    expect(low).toEqual([]);
  });
});
