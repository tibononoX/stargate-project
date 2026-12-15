// What a module makes of the world as it loads, it makes again when another world is placed in its stead (docs/ONE_SYSTEM_PLAN.md phase 1, planet.ts
// onWorld; the owner, 2026-12-15: "Do 2 and 3"). Read with the bundler's own parser: every module-level declaration of Play in 3D whose value is made
// of the world's own values (planet.ts), at once or through another such declaration, here or imported, is set again in its file's onWorld.
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseAst } from 'rolldown/parseAst';
import { describe, expect, it } from 'vitest';

type Node = { type: string; [key: string]: unknown };
const TUNER = fileURLToPath(new URL('../src/tuner/', import.meta.url));
const PLANET = join(TUNER, 'camera', 'planet.ts');
/** The world's own values at their source. */
const OWN = ['INDEX', 'MOON', 'WHICH', 'GATED', 'SEED', 'SEEDED', 'BODY', 'ORBIT', 'MOON_OF', 'HOME_INDEX', 'LAND', 'ENV'];
const FUNCTIONS = new Set(['ArrowFunctionExpression', 'FunctionExpression', 'FunctionDeclaration', 'ClassDeclaration', 'ClassExpression']);

const files = [TUNER, ...readdirSync(TUNER, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => join(TUNER, d.name))].flatMap((d) =>
  readdirSync(d)
    .filter((f) => /\.tsx?$/.test(f))
    .map((f) => join(d, f)),
);
const text = new Map(files.map((f) => [f, readFileSync(f, 'utf8')]));
const parsed = new Map(files.map((f) => [f, parseAst(text.get(f)!, { lang: f.endsWith('x') ? 'tsx' : 'ts' }) as unknown as { body: Node[] }]));
const statements = (f: string) => parsed.get(f)!.body.map((s) => (s.type === 'ExportNamedDeclaration' && s.declaration ? (s.declaration as Node) : s));
/** Each file's imports of other modules' values: its name for one, and whose and which it is. */
const imports = new Map(
  files.map((f) => {
    const out = new Map<string, [string, string]>();
    for (const st of parsed.get(f)!.body) {
      const source = (st.source as { value?: string } | undefined)?.value;
      if (st.type !== 'ImportDeclaration' || st.importKind === 'type' || !source?.startsWith('.')) continue;
      for (const s of st.specifiers as Node[])
        if (s.type === 'ImportSpecifier' && s.importKind !== 'type') out.set((s.local as { name: string }).name, [resolve(dirname(f), source), ((s.imported as { name?: string; value?: string }).name ?? (s.imported as { value: string }).value)!]);
    }
    return [f, out] as const;
  }),
);

/** Whether a value read as the module loads reads one of `names` (not in a function, which reads it each time it runs). */
function reads(node: Node, names: ReadonlySet<string>): boolean {
  let hit = false;
  const visit = (n: unknown, parent: Node | null, key: string | null) => {
    if (hit || !n || typeof n !== 'object' || typeof (n as Node).type !== 'string') return;
    const v = n as Node;
    if (v.type === 'Identifier' && names.has(v.name as string)) {
      const prop = parent && ((parent.type === 'MemberExpression' && key === 'property' && !parent.computed) || (parent.type === 'Property' && key === 'key' && !parent.computed && !parent.shorthand));
      if (!prop) hit = true;
    }
    if (FUNCTIONS.has(v.type)) return;
    for (const [k, c] of Object.entries(v)) {
      if (k === 'type' || k === 'start' || k === 'end') continue;
      if (Array.isArray(c)) c.forEach((x) => visit(x, v, k));
      else if (c && typeof c === 'object') visit(c, v, k);
    }
  };
  visit(node, null, null);
  return hit;
}

/** Every module-level declaration made of the world, by file. */
function worldBound(): Map<string, Set<string>> {
  const bound = new Map<string, Set<string>>([[PLANET, new Set(OWN)]]);
  for (let grew = true; grew; ) {
    grew = false;
    for (const f of files) {
      const here = bound.get(f) ?? new Set<string>();
      const seen = new Set(here);
      for (const [local, [file, name]] of imports.get(f)!) if (bound.get(file)?.has(name)) seen.add(local);
      for (const st of statements(f)) {
        if (st.type !== 'VariableDeclaration') continue;
        for (const d of st.declarations as Node[]) {
          const id = d.id as Node;
          const init = d.init as Node | null;
          if (id.type !== 'Identifier' || !init || here.has(id.name as string) || FUNCTIONS.has(init.type)) continue;
          if (reads(init, seen)) {
            here.add(id.name as string);
            grew = true;
          }
        }
      }
      if (here.size) bound.set(f, here);
    }
  }
  return bound;
}

/** What a file's onWorld calls set again: each from `onWorld(` to its line's end, or to its block's close, its comments aside. */
function remade(f: string): string {
  const src = text.get(f)!;
  return [...src.matchAll(/^onWorld\(/gm)]
    .map((m) => {
      const line = src.slice(m.index, src.indexOf('\n', m.index));
      if (line.trimEnd().endsWith(');')) return line;
      const close = src.indexOf('\n});', m.index);
      return src.slice(m.index, close < 0 ? undefined : close);
    })
    .join('\n')
    .replace(/\/\/[^\n]*/g, '');
}

describe("what a module makes of the world as it loads (planet.ts onWorld)", () => {
  it('is made again when another world is placed in its stead', () => {
    const missing: string[] = [];
    let found = 0;
    for (const [f, names] of worldBound()) {
      if (f === PLANET) continue;
      const again = remade(f);
      for (const n of names) {
        found++;
        if (!new RegExp(`(^|[^.\\w])${n}\\s*=[^=]|\\(${n}\\s*=[^=]`).test(again)) missing.push(`${f.slice(TUNER.length)}: ${n}`);
      }
    }
    // (Some there are: the radius, the trees' cells, the air, the ground's bulges...)
    expect(found).toBeGreaterThanOrEqual(9);
    expect(missing).toEqual([]);
  });
});
