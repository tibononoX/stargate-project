// GLSL ES 3.00 read: its words, its `#` lines carried out, its tree.
import { MAT, SAMPLER, SCALAR, VEC } from './kinds.mjs';

// --- Words ---------------------------------------------------------------------------------------------------------------------------------------------------

function words(text) {
  const out = [];
  const re = /\/\/[^\n]*|\/\*[\s\S]*?\*\/|\n[ \t]*#[^\n]*|[^\S\n]+|\n|[A-Za-z_]\w*|0[xX][0-9a-fA-F]+u?|(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?[uf]?|<<=|>>=|\+\+|--|<<|>>|<=|>=|==|!=|&&|\|\||\^\^|[-+*/%&|^]=|[-+*/%&|^~!<>=?:;,.(){}[\]]/y;
  let at = 0;
  let notes = [];
  while (at < text.length) {
    re.lastIndex = at;
    const m = re.exec(text);
    if (!m) throw new Error(`toWgsl: what is this: ${text.slice(at, at + 40)}`);
    at = re.lastIndex;
    const t = m[0];
    if (/^\n[ \t]*#/.test(t)) out.push({ t: t.trim(), hash: true });
    else if (t.startsWith('//')) notes.push(t);
    else if (t.startsWith('/*')) notes.push(`// ${t.slice(2, -2).replace(/\s*\n\s*\*?\s*/g, ' ').trim()}`);
    else if (!/^\s/.test(t)) {
      out.push(notes.length ? { t, notes } : { t });
      notes = [];
    }
  }
  return out;
}

/** Its `#` lines carried out. */
function prepared(text) {
  const all = words(`\n${text}`);
  const defines = new Map();
  const out = [];
  const on = [];
  const live = () => on.every((v) => v.now);
  const truth = (line) => {
    const js = line.replace(/defined\s*\(?\s*(\w+)\s*\)?/g, (_, n) => String(defines.has(n)));
    if (!/^[\s()!&|truefals0-9]*$/.test(js)) throw new Error(`toWgsl: #if ${line}`);
    return !!Function(`return (${js});`)();
  };
  const expanded = (list, busy = new Set()) => {
    const done = [];
    for (let i = 0; i < list.length; i++) {
      const w = list[i];
      const d = defines.get(w.t);
      if (!d || busy.has(w.t)) {
        done.push(w);
        continue;
      }
      if (!d.args) {
        const put = expanded(d.body, new Set([...busy, w.t]));
        done.push(...put.map((p, k) => (k ? p : { ...p, notes: w.notes })));
        continue;
      }
      if (list[i + 1]?.t !== '(') {
        done.push(w);
        continue;
      }
      let depth = 0;
      const args = [[]];
      for (i++; i < list.length; i++) {
        const { t } = list[i];
        if (t === '(' && depth++ === 0) continue;
        if (t === ')' && --depth === 0) break;
        if (t === ',' && depth === 1) args.push([]);
        else args.at(-1).push(list[i]);
      }
      done.push(...expanded(d.body.flatMap((b) => (d.args.includes(b.t) ? args[d.args.indexOf(b.t)] : [b])), new Set([...busy, w.t])));
    }
    return done;
  };
  let run = [];
  const flush = () => {
    out.push(...expanded(run));
    run = [];
  };
  for (const w of all) {
    if (!w.hash) {
      if (live()) run.push(w);
      continue;
    }
    flush();
    const [, what, rest = ''] = /^#\s*(\w+)\s*(.*)$/.exec(w.t.replace(/\/\/.*$/, '')) ?? [];
    if (what === 'ifdef') on.push({ now: defines.has(rest.trim()), had: defines.has(rest.trim()) });
    else if (what === 'ifndef') on.push({ now: !defines.has(rest.trim()), had: !defines.has(rest.trim()) });
    else if (what === 'if') on.push(((v) => ({ now: v, had: v }))(live() && truth(rest)));
    else if (what === 'elif') Object.assign(on.at(-1), ((l) => ({ now: l, had: l || on.at(-1).had }))(!on.at(-1).had && truth(rest)));
    else if (what === 'else') Object.assign(on.at(-1), { now: !on.at(-1).had });
    else if (what === 'endif') on.pop();
    else if (!live() || what === 'version' || what === 'extension' || what === 'pragma') continue;
    else if (what === 'define') {
      const [, name, args, body] = /^(\w+)(\([^)]*\))?\s*(.*)$/.exec(rest);
      defines.set(name, { args: args ? args.slice(1, -1).split(',').map((a) => a.trim()) : null, body: words(body) });
    } else if (what === 'undef') defines.delete(rest.trim());
    else throw new Error(`toWgsl: ${w.t}`);
  }
  flush();
  return out;
}

// --- Its tree ------------------------------------------------------------------------------------------------------------------------------------------------

const QUALIFIERS = new Set(['const', 'in', 'out', 'inout', 'uniform', 'flat', 'smooth', 'highp', 'mediump', 'lowp', 'precise', 'invariant', 'centroid']);

export function tree(text) {
  const list = prepared(text);
  let i = 0;
  const structs = new Map();
  const peek = (k = 0) => list[i + k]?.t;
  const take = (t) => {
    const w = list[i++];
    if (t !== undefined && w?.t !== t) throw new Error(`toWgsl: ${t} wanted, ${w?.t} found: ${list.slice(Math.max(0, i - 12), i + 8).map((x) => x.t).join(' ')}`);
    return w;
  };
  const isType = (t) => SCALAR.has(t) || t === 'void' || t in VEC || t in MAT || SAMPLER.test(t ?? '') || structs.has(t);
  const size = () => {
    if (peek() !== '[') return null;
    take('[');
    const n = peek() === ']' ? { kind: 'none' } : expr();
    take(']');
    return n;
  };
  // Expressions, by how tightly each holds.
  const LEVELS = [['||'], ['^^'], ['&&'], ['|'], ['^'], ['&'], ['==', '!='], ['<', '>', '<=', '>='], ['<<', '>>'], ['+', '-'], ['*', '/', '%']];
  const args = () => {
    take('(');
    const out = [];
    while (peek() !== ')') {
      out.push(assign());
      if (peek() === ',') take(',');
    }
    take(')');
    return out;
  };
  const primary = () => {
    const t = peek();
    if (t === '(') {
      take('(');
      const e = expr();
      take(')');
      return { kind: 'group', e };
    }
    if (/^[\d.]/.test(t)) return { kind: 'number', text: take().t };
    if (t === 'true' || t === 'false') return { kind: 'truth', text: take().t };
    if (isType(t)) {
      const name = take().t;
      const n = size();
      return { kind: 'make', of: name, n, array: n !== null, args: args() };
    }
    const name = take().t;
    if (!/^[A-Za-z_]/.test(name)) throw new Error(`toWgsl: ${name}? ${list.slice(Math.max(0, i - 12), i + 8).map((x) => x.t).join(' ')}`);
    return peek() === '(' ? { kind: 'call', name, args: args() } : { kind: 'name', name };
  };
  const postfix = () => {
    let e = primary();
    for (;;) {
      const t = peek();
      if (t === '[') {
        take('[');
        const at = expr();
        take(']');
        e = { kind: 'index', e, at };
      } else if (t === '.') {
        take('.');
        const name = take().t;
        if (peek() === '(') {
          args();
          e = { kind: 'length', e };
        } else e = { kind: 'field', e, name };
      } else if (t === '++' || t === '--') e = { kind: 'step', op: take().t, e };
      else return e;
    }
  };
  const unary = () => {
    const t = peek();
    if (t === '++' || t === '--') {
      take();
      return { kind: 'step', op: t, e: unary() };
    }
    if (t === '-' || t === '!' || t === '~' || t === '+') {
      take();
      return { kind: 'unary', op: t, e: unary() };
    }
    return postfix();
  };
  const binary = (level) => {
    if (level === LEVELS.length) return unary();
    let a = binary(level + 1);
    while (LEVELS[level].includes(peek())) {
      const op = take().t;
      a = { kind: 'binary', op, a, b: binary(level + 1) };
    }
    return a;
  };
  const assign = () => {
    const c = binary(0);
    if (peek() === '?') {
      take('?');
      const a = assign();
      take(':');
      return { kind: 'choose', c, a, b: assign() };
    }
    if (/^([-+*/%&|^]|<<|>>)?=$/.test(peek() ?? '')) {
      const op = take().t;
      return { kind: 'assign', op, to: c, e: assign() };
    }
    return c;
  };
  const expr = () => {
    const e = assign();
    if (peek() !== ',') return e;
    const all = [e];
    while (peek() === ',') {
      take(',');
      all.push(assign());
    }
    return { kind: 'comma', all };
  };
  const qualifiers = () => {
    const q = { layout: null, words: new Set() };
    for (;;) {
      if (peek() === 'layout') {
        take();
        take('(');
        q.layout = '';
        while (peek() !== ')') q.layout += take().t;
        take(')');
      } else if (QUALIFIERS.has(peek())) q.words.add(take().t);
      else return q;
    }
  };
  /** `float a = 1.0, b[3];`, its type read. */
  const declared = (q, type, typeSize, notes) => {
    const out = [];
    do {
      if (peek() === ',') take(',');
      const name = take().t;
      const n = size() ?? typeSize;
      let init = null;
      if (peek() === '=') {
        take('=');
        init = assign();
      }
      out.push({ kind: 'declare', name, type, n, init, const: q.words.has('const'), q, notes: out.length ? undefined : notes });
    } while (peek() === ',');
    take(';');
    return out;
  };
  const block = () => {
    take('{');
    const all = [];
    while (peek() !== '}') all.push(...statement());
    const end = take('}');
    return { kind: 'block', all, end: end.notes };
  };
  const one = () => (peek() === '{' ? block() : { kind: 'block', all: statement() });
  const statement = () => {
    const t = peek();
    const { notes } = list[i];
    if (t === '{') return [{ ...block(), notes }];
    if (t === ';') {
      take();
      return [];
    }
    if (t === 'if') {
      take();
      take('(');
      const c = expr();
      take(')');
      const a = one();
      let b = null;
      if (peek() === 'else') {
        take();
        b = one();
      }
      return [{ kind: 'if', c, a, b, notes }];
    }
    if (t === 'for') {
      take();
      take('(');
      let init = [];
      if (peek() === ';') take();
      else if (isType(peek()) || QUALIFIERS.has(peek())) {
        const q = qualifiers();
        init = declared(q, take().t, size());
      } else {
        init = [{ kind: 'do', e: expr() }];
        take(';');
      }
      const c = peek() === ';' ? null : expr();
      take(';');
      const by = peek() === ')' ? null : expr();
      take(')');
      return [{ kind: 'for', init, c, by, body: one(), notes }];
    }
    if (t === 'while') {
      take();
      take('(');
      const c = expr();
      take(')');
      return [{ kind: 'for', init: [], c, by: null, body: one(), notes }];
    }
    if (t === 'return') {
      take();
      const e = peek() === ';' ? null : expr();
      take(';');
      return [{ kind: 'return', e, notes }];
    }
    if (t === 'break' || t === 'continue' || t === 'discard') {
      take();
      take(';');
      return [{ kind: t, notes }];
    }
    if (QUALIFIERS.has(t) || (isType(t) && peek(1) !== '(' && !(peek(1) === '[' && peek(2) === ']' && peek(3) === '('))) {
      const q = qualifiers();
      return declared(q, take().t, size(), notes);
    }
    const e = expr();
    take(';');
    return [{ kind: 'do', e, notes }];
  };

  const top = { globals: [], functions: [], blocks: [], structs: [] };
  while (i < list.length) {
    if (peek() === ';') {
      take();
      continue;
    }
    const { notes } = list[i];
    if (peek() === 'precision') {
      while (take().t !== ';');
      continue;
    }
    if (peek() === 'struct') {
      take();
      const name = take().t;
      structs.set(name, []);
      take('{');
      const fields = [];
      while (peek() !== '}') {
        const q = qualifiers();
        fields.push(...declared(q, take().t, size()));
      }
      take('}');
      take(';');
      structs.set(name, fields);
      top.structs.push({ name, fields, notes });
      continue;
    }
    const q = qualifiers();
    if (peek() === ';') {
      take();
      continue;
    }
    // (`invariant gl_Position;`)
    if (q.words.has('invariant') && peek(1) === ';') {
      take();
      take();
      continue;
    }
    if (q.words.has('uniform') && peek(1) === '{') {
      const name = take().t;
      take('{');
      const fields = [];
      while (peek() !== '}') {
        const fq = qualifiers();
        fields.push(...declared(fq, take().t, size(), undefined));
      }
      take('}');
      take(';');
      top.blocks.push({ name, fields, notes });
      continue;
    }
    const type = take().t;
    if (!isType(type)) throw new Error(`toWgsl: a type? ${type} ${list.slice(Math.max(0, i - 20), i + 8).map((x) => x.t).join(' ')}`);
    const typeSize = size();
    if (peek(1) !== '(') {
      top.globals.push(...declared(q, type, typeSize, notes));
      continue;
    }
    const name = take().t;
    take('(');
    const params = [];
    while (peek() !== ')') {
      const pq = qualifiers();
      const pt = take().t;
      if (pt === 'void') continue;
      const before = size();
      const pn = peek() === ',' || peek() === ')' ? `unused_${params.length}` : take().t;
      params.push({ name: pn, type: pt, n: size() ?? before, way: pq.words.has('inout') ? 'inout' : pq.words.has('out') ? 'out' : 'in' });
      if (peek() === ',') take(',');
    }
    take(')');
    if (peek() === ';') {
      take();
      continue;
    }
    top.functions.push({ name, type, typeSize, params, body: block(), notes });
  }
  return { ...top, structOf: structs };
}

