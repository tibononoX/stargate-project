// What a module makes of the world as it loads, it makes again when another world is placed in its stead (docs/ONE_SYSTEM_PLAN.md phase 1, planet.ts
// onWorld; the owner, 2026-12-15: "Do 2 and 3"). Read with the bundler's own parser: every module-level declaration of Play in 3D whose value is made
// of the world's own values (planet.ts), at once, through another such declaration, or by calling a function that reads one (at any depth), here or
// imported, is set again in its file's onWorld (or onPlaced, which setWorld tells too); and kept with it (phase 4: onWorld's second function, what puts it
// back), as is all else an onWorld sets.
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
function reads(node: Node, names: ReadonlySet<string>, deep = false): boolean {
  let hit = false;
  const visit = (n: unknown, parent: Node | null, key: string | null) => {
    if (hit || !n || typeof n !== 'object' || typeof (n as Node).type !== 'string') return;
    const v = n as Node;
    if (v.type === 'Identifier' && names.has(v.name as string)) {
      const prop = parent && ((parent.type === 'MemberExpression' && key === 'property' && !parent.computed) || (parent.type === 'Property' && key === 'key' && !parent.computed && !parent.shorthand));
      if (!prop) hit = true;
    }
    if (FUNCTIONS.has(v.type) && !deep && v !== node) return;
    for (const [k, c] of Object.entries(v)) {
      if (k === 'type' || k === 'start' || k === 'end') continue;
      if (Array.isArray(c)) c.forEach((x) => visit(x, v, k));
      else if (c && typeof c === 'object') visit(c, v, k);
    }
  };
  visit(node, null, null);
  return hit;
}

/** Each file's module-level functions: a declared one, or a constant that is one. */
function functionsOf(f: string): [string, Node][] {
  const out: [string, Node][] = [];
  for (const st of statements(f)) {
    if (st.type === 'FunctionDeclaration' && st.id) out.push([(st.id as { name: string }).name, st]);
    if (st.type !== 'VariableDeclaration') continue;
    for (const d of st.declarations as Node[]) {
      const init = d.init as Node | null;
      if ((d.id as Node).type === 'Identifier' && init && (init.type === 'ArrowFunctionExpression' || init.type === 'FunctionExpression')) out.push([(d.id as { name: string }).name, init]);
    }
  }
  return out;
}

/** Whether `node` names one of `names` anywhere, in its functions too (what they read when they run). */
function names(node: Node, which: ReadonlySet<string>): boolean {
  return reads(node, which, true);
}

/** Every module-level declaration made of the world, by file. */
function worldBound(): Map<string, Set<string>> {
  const bound = new Map<string, Set<string>>([[PLANET, new Set(OWN)]]);
  /** And the functions that read the world when they run, by file. */
  const readers = new Map<string, Set<string>>();
  /** And the world's values a file only hands on (`export { ENV }`), by file. */
  const handed = new Map<string, Set<string>>();
  for (let grew = true; grew; ) {
    grew = false;
    for (const f of files) {
      const here = bound.get(f) ?? new Set<string>();
      const reading = readers.get(f) ?? new Set<string>();
      const seen = new Set([...here, ...reading]);
      for (const [local, [file, name]] of imports.get(f)!) if (bound.get(file)?.has(name) || readers.get(file)?.has(name) || handed.get(file)?.has(name)) seen.add(local);
      for (const st of parsed.get(f)!.body) {
        if (st.type !== 'ExportNamedDeclaration' || st.source) continue;
        for (const s of (st.specifiers as Node[]) ?? []) {
          const [local, out] = [(s.local as { name: string }).name, (s.exported as { name: string }).name];
          if (!seen.has(local) || handed.get(f)?.has(out)) continue;
          handed.set(f, (handed.get(f) ?? new Set()).add(out));
          grew = true;
        }
      }
      for (const [name, fn] of functionsOf(f))
        if (!reading.has(name) && names(fn, seen)) {
          reading.add(name);
          grew = true;
        }
      if (reading.size) readers.set(f, reading);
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

/** What a node sets, anywhere in it: each variable given a value (one of several at once too), each object whose fields are (`Object.assign`, a field's own). */
function setsOf(node: Node | undefined): Set<string> {
  const out = new Set<string>();
  const target = (t: Node | null) => {
    if (!t) return;
    if (t.type === 'Identifier') out.add(t.name as string);
    else if (t.type === 'MemberExpression') target(t.object as Node);
    else if (t.type === 'ArrayPattern') (t.elements as Node[]).forEach(target);
  };
  const visit = (n: unknown) => {
    if (!n || typeof n !== 'object') return;
    if (Array.isArray(n)) return n.forEach(visit);
    const v = n as Node;
    if (v.type === 'AssignmentExpression') target(v.left as Node);
    if (v.type === 'CallExpression') {
      const c = v.callee as Node;
      if (c.type === 'MemberExpression' && (c.object as Node).name === 'Object' && (c.property as Node).name === 'assign') target((v.arguments as Node[])[0]!);
    }
    for (const [k, c] of Object.entries(v)) if (k !== 'type' && typeof c === 'object') visit(c);
  };
  visit(node);
  return out;
}
/** A file's calls of onWorld or onPlaced as it loads: what each's functions are. */
const callsOf = (f: string, name: 'onWorld' | 'onPlaced'): Node[][] =>
  statements(f).flatMap((st) => {
    const call = st.type === 'ExpressionStatement' ? (st.expression as Node) : null;
    return call?.type === 'CallExpression' && (call.callee as Node).name === name ? [call.arguments as Node[]] : [];
  });
const all = (sets: Set<string>[]) => new Set(sets.flatMap((s) => [...s]));
/** What a file sets again for another world; what it puts back of one kept. */
const remade = (f: string) => all([...callsOf(f, 'onWorld'), ...callsOf(f, 'onPlaced')].map((args) => setsOf(args[0])));
const putBack = (f: string) => all(callsOf(f, 'onWorld').map((args) => setsOf(args[1])));
/** What an onWorld sets that is no world's own, by file: how many worlds were placed (globe.ts). */
const NOT_KEPT: Record<string, readonly string[]> = { 'globe.ts': ['placings'] };

describe("what a module makes of the world as it loads (planet.ts onWorld)", () => {
  it('is made again when another world is placed in its stead', () => {
    const missing: string[] = [];
    let found = 0;
    for (const [f, names] of worldBound()) {
      if (f === PLANET) continue;
      const [again, back] = [remade(f), putBack(f)];
      for (const n of names) {
        found++;
        if (!again.has(n)) missing.push(`${f.slice(TUNER.length)}: ${n}`);
        else if (!back.has(n)) missing.push(`${f.slice(TUNER.length)}: ${n}, not kept`);
      }
    }
    // (Some there are: the radius, the trees' cells, the air, the ground's bulges, the land's summer colours, a moon's dust...)
    expect(found).toBeGreaterThanOrEqual(11);
    expect(missing).toEqual([]);
  });
  it('and all an onWorld lets go of is kept with a world kept (planet.ts keepWorld), put back with it', () => {
    const missing: string[] = [];
    let found = 0;
    for (const f of files) {
      const back = putBack(f);
      for (const n of remade(f)) {
        found++;
        if (!back.has(n) && !NOT_KEPT[f.split(/[\\/]/).pop()!]?.includes(n)) missing.push(`${f.slice(TUNER.length)}: ${n}`);
      }
    }
    expect(found).toBeGreaterThan(40);
    expect(missing).toEqual([]);
  });
});
