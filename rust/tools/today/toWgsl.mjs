// GLSL ES 3.00, as the game's shaders are once put together, to WGSL: the same functions, names and words, so that a pass of the Rust program is the game's own
// and can be made again after the game's changes. Not a general translator: what our shaders use, and an error for the rest. It writes
//  - each pass, what it does not use left out (its functions, its uniforms, its textures);
//  - the uniforms of several passes in one block (`Frame`), with where each lies, for the program to fill;
//  - each texture read through a function of its own (`look_u_map`, `fetch_u_slopes`), so that what is a texture here may be a buffer there.
// What WGSL has not is written another way: overloaded functions get a number, `? :` is a `select`, or an `if` where a side of it calls something, `out`
// parameters are pointers, `v.xy = ` is told one by one. Tested: rust/tools/toWgsl.test.mjs (node --test).

import { tree } from './glsl.mjs';
import { MAT, SAMPLER, VEC, scalarOf, sizeOf, vecOf, wgslType } from './kinds.mjs';

const KEEP = new Set(['gl_FragCoord', 'gl_VertexID', 'gl_InstanceID', 'gl_Position', 'gl_FragDepth']);
/** Words WGSL keeps for itself, that our shaders use as names. */
const RESERVED = new Set(
  'alias break case const const_assert continue continuing default diagnostic discard else enable false fn for if let loop override requires return struct switch true var while NULL Self abstract active alignas alignof as asm asm_fragment async attribute auto await become cast catch class co_await co_return co_yield coherent column_major common compile compile_fragment concept const_cast consteval constexpr constinit crate debugger decltype delete demote demote_to_helper do dynamic_cast enum explicit export extends extern external fallthrough filter final finally friend from fxgroup get goto groupshared highp impl implements import inline instanceof interface layout lowp macro macro_rules match mediump meta mod module move mut mutable namespace new nil noexcept noinline nointerpolation noperspective null nullptr of operator package packoffset partition pass patch pixelfragment precise precision premerge priv protected pub public readonly ref regardless register reinterpret_cast require resource restrict self set shared sizeof smooth snorm static static_assert static_cast std subroutine super target template this thread_local throw trait try type typedef typeid typename typeof union unless unorm unsafe unsized use using varying virtual volatile wgsl where with writeonly yield array atomic bool f16 f32 i32 u32 ptr sampler'.split(' '),
);

// --- Written as WGSL ------------------------------------------------------------------------------------------------------------------------------------------

const SAME = new Set('radians degrees sin cos tan asin acos sinh cosh tanh asinh acosh atanh exp log exp2 log2 sqrt abs sign floor ceil trunc round fract length distance normalize cross dot reflect refract determinant transpose any all isnan'.split(' '));
const RENAMED = { inversesqrt: 'inverseSqrt', dFdx: 'dpdx', dFdy: 'dpdy', fwidth: 'fwidth', faceforward: 'faceForward', bitCount: 'countOneBits' };
const COMPARE = { lessThan: '<', lessThanEqual: '<=', greaterThan: '>', greaterThanEqual: '>=', equal: '==', notEqual: '!=' };
const PACK = { packSnorm2x16: ['pack2x16snorm', 'uint'], packUnorm2x16: ['pack2x16unorm', 'uint'], packHalf2x16: ['pack2x16float', 'uint'], unpackSnorm2x16: ['unpack2x16snorm', 'vec2'], unpackUnorm2x16: ['unpack2x16unorm', 'vec2'], unpackHalf2x16: ['unpack2x16float', 'vec2'] };
const BITS = { floatBitsToUint: 'uint', floatBitsToInt: 'int', uintBitsToFloat: 'float', intBitsToFloat: 'float' };
const DERIVED = new Set(['dFdx', 'dFdy', 'fwidth']);


/** A function given a texture: one of its own for each texture it is given (WGSL could pass it, but not our `look_` functions). */
function byTexture(functions) {
  const all = [...functions];
  const made = new Map();
  for (let i = 0; i < all.length; i++) {
    const f = all[i];
    if (f.params.some((p) => SAMPLER.test(p.type))) continue;
    const see = (n, names) => {
      if (!n || typeof n !== 'object') return;
      if (Array.isArray(n)) return void n.forEach((m) => see(m, names));
      if (n.kind === 'call') {
        const g = functions.find((h) => h.name === n.name && h.params.length === n.args.length && h.params.some((p) => SAMPLER.test(p.type)));
        if (g) {
          const given = g.params.map((p, k) => (SAMPLER.test(p.type) ? n.args[k].name : null));
          const name = [g.name, ...given.filter(Boolean).map((x) => x.replace(/^u_/, ''))].join('_');
          if (!made.has(name)) {
            const own = structuredClone({ ...g, name, params: g.params.filter((_, k) => !given[k]) });
            const swap = (m) => {
              if (!m || typeof m !== 'object') return;
              if (m.kind === 'name') m.name = given[g.params.findIndex((p) => p.name === m.name)] ?? m.name;
              Object.values(m).forEach(swap);
            };
            swap(own.body);
            made.set(name, own);
            all.splice(all.indexOf(f), 0, own);
            i++;
            see(own.body);
          }
          n.name = name;
          n.args = n.args.filter((_, k) => !given[k]);
        }
      }
      for (const [k, v] of Object.entries(n)) if (k !== 'notes' && k !== 'q' && typeof v === 'object') see(v);
    };
    see(f.body);
  }
  return all.filter((f) => !f.params.some((p) => SAMPLER.test(p.type)));
}

/**
 * A pass: `text` its GLSL, `stage` 'vertex' or 'fragment'. `computed`: its pixels worked out in a compute pass: no inputs, its output by `out`, and its
 * derivatives asked of functions written beside it (`dpdx_`, `dpdy_`, `fwidth_`, by type).
 * Answers its parts: what it uses of the uniforms, the blocks and the textures, its code, its inputs and outputs.
 */
export function translated(text, { stage, frame = 'fr', perDraw = [], computed = false } = {}) {
  // (Numbers told once a draw: in the draws' block, `dr`; or each in the block named for it, `{ u_fit: 'tr' }`.)
  const ownOf = Array.isArray(perDraw) ? Object.fromEntries(perDraw.map((n) => [n, 'dr'])) : perDraw;
  const top = tree(text);
  const warned = [];
  top.functions = byTexture(top.functions);
  const byName = new Map();
  for (const f of top.functions) byName.set(f.name, [...(byName.get(f.name) ?? []), f]);
  for (const [name, all] of byName) all.forEach((f, k) => (f.as = `${RESERVED.has(name) || (SAME.has(name) && name !== 'main') ? `${name}_` : name}${all.length > 1 ? `_${k + 1}` : ''}`));
  const globals = new Map();
  for (const b of top.blocks) for (const g of b.fields) globals.set(g.name, { ...g, role: 'block', block: b });
  for (const g of top.globals) {
    const role = g.q.words.has('uniform') ? (SAMPLER.test(g.type) ? 'sampler' : 'uniform') : g.q.words.has('in') ? 'in' : g.q.words.has('out') ? 'out' : g.const ? 'const' : 'private';
    globals.set(g.name, { ...g, role });
  }
  for (const [name, type] of [['gl_FragCoord', 'vec4'], ['gl_VertexID', 'int'], ['gl_InstanceID', 'int'], ['gl_Position', 'vec4'], ['gl_FragDepth', 'float']]) globals.set(name, { name, type, n: null, role: 'builtin' });

  const used = { globals: new Set(), functions: new Set(), helpers: new Map(), structs: new Set() };
  const safe = (n) => (RESERVED.has(n) || SAME.has(n) ? `${n}_` : n);
  const isConst = (e) => e.kind === 'number' || (e.kind === 'unary' && isConst(e.e)) || (e.kind === 'group' && isConst(e.e)) || (e.kind === 'name' && globals.get(e.name)?.role === 'const');

  /** One function written. */
  function written(f) {
    const scopes = [new Map()];
    let pre = [];
    let post = [];
    let temps = 0;
    const find = (name) => {
      for (let k = scopes.length - 1; k >= 0; k--) if (scopes[k].has(name)) return scopes[k].get(name);
      return null;
    };
    // Which names are written to (by name alone: more than need be, never fewer).
    const changed = new Set();
    const rootOf = (e) => (e.kind === 'name' ? e.name : e.kind === 'field' || e.kind === 'index' || e.kind === 'group' ? rootOf(e.e) : null);
    const walk = (n, see) => {
      if (!n || typeof n !== 'object') return;
      if (Array.isArray(n)) return void n.forEach((m) => walk(m, see));
      see(n);
      for (const [k, v] of Object.entries(n)) if (k !== 'notes' && k !== 'q' && k !== 'end' && typeof v === 'object') walk(v, see);
    };
    walk(f.body, (n) => {
      if (n.kind === 'assign') changed.add(rootOf(n.to));
      if (n.kind === 'step') changed.add(rootOf(n.e));
      if (n.kind === 'call') for (const g of byName.get(n.name) ?? []) g.params.forEach((p, k) => p.way !== 'in' && n.args[k] && changed.add(rootOf(n.args[k])));
    });
    const temp = () => `t${++temps}_`;

    const typeOfCall = (e, types) => {
      const all = byName.get(e.name);
      if (!all) return null;
      const g = all.length === 1 ? all[0] : all.find((h) => h.params.length === types.length && h.params.every((p, k) => p.type === types[k].type));
      if (!g) throw new Error(`toWgsl: ${f.name}: which ${e.name}(${types.map((t) => t.type)})?`);
      return g;
    };
    /** Whether working it out calls something worth an `if` round it. */
    const costly = (e) => {
      let found = false;
      walk(e, (n) => {
        if (n.kind === 'call' && (byName.has(n.name) || /^texture|^texelFetch/.test(n.name))) found = true;
      });
      return found;
    };
    const splat = (x, type, to) => (type === to ? x : sizeOf(to) > 1 && sizeOf(type) === 1 ? `${wgslType(to)}(${x})` : x);
    const r = (type, s, n = null, tight = false, level = tight ? 9 : 0) => ({ type, s, n, tight, level });
    /** A side of an operator: in brackets unless it holds tighter (WGSL asks for them where `&&` meets `||`, and round what is shifted or masked). */
    const side = (x, level) => (x.level >= level ? x.s : `(${x.s})`);
    const wrap = (x) => (x.tight ? x.s : `(${x.s})`);
    const held = (x, type) => {
      const t = temp();
      pre.push(`let ${t}: ${wgslType(type)} = ${x};`);
      return t;
    };
    const arrayType = (type, n) => (n === null || n === undefined ? wgslType(type) : `array<${wgslType(type)}, ${n}>`);
    const countOf = (n) => {
      if (n === null || n === undefined) return null;
      if (typeof n === 'number') return n;
      if (n.kind === 'number') return Number(n.text.replace('u', ''));
      const e = ex(n);
      return e.s;
    };

    function ex(e) {
      switch (e.kind) {
        case 'number': {
          const t = e.text;
          if (/^0[xX]|^\d+u?$/.test(t)) return r(t.endsWith('u') ? 'uint' : 'int', t, null, true);
          return r('float', `${t.replace(/f$/, '').replace(/^\./, '0.').replace(/\.(?=$|e)/i, '.0')}`, null, true);
        }
        case 'truth': return r('bool', e.text, null, true);
        case 'group': {
          const x = ex(e.e);
          return x.tight ? x : { ...x, s: `(${x.s})`, tight: true, level: 9, op: undefined };
        }
        case 'name': return named(e.name);
        case 'index': {
          const a = ex(e.e);
          const at = ex(e.at);
          if (a.n !== null) {
            // (A uniform's small numbers lie four by four in its block.)
            if (a.padded) return r(a.type, `${a.s}[${at.s}]${{ float: '.x', int: '.x', uint: '.x', vec2: '.xy', ivec2: '.xy' }[a.type]}`, null, true);
            return r(a.type, `${wrap(a)}[${at.s}]`, null, true);
          }
          if (a.type in MAT) return r(`vec${MAT[a.type]}`, `${wrap(a)}[${at.s}]`, null, true);
          return r(scalarOf(a.type), `${wrap(a)}[${at.s}]`, null, true);
        }
        case 'field': {
          const a = ex(e.e);
          if (top.structOf.has(a.type) && a.n === null) {
            const g = top.structOf.get(a.type).find((h) => h.name === e.name);
            return r(g.type, `${wrap(a)}.${safe(e.name)}`, countOf(g.n), true);
          }
          const xyzw = e.name.replace(/[rstp]/g, (c) => ({ r: 'x', s: 'x', t: 'y', p: 'z' })[c]).replace(/g/g, 'y').replace(/b/g, 'z').replace(/a/g, 'w').replace(/q/g, 'w');
          if (!/^[xyzw]+$/.test(xyzw) || !(a.type in VEC)) throw new Error(`toWgsl: ${f.name}: .${e.name} of ${a.type}`);
          return r(vecOf(scalarOf(a.type), xyzw.length), `${wrap(a)}.${xyzw}`, null, true);
        }
        case 'length': {
          const a = ex(e.e);
          return r('int', String(a.n), null, true);
        }
        case 'unary': {
          const a = ex(e.e);
          return r(a.type, `${e.op === '+' ? '' : e.op}${wrap(a)}`, null, false, 7);
        }
        case 'binary': return binary(e);
        case 'choose': return choose(e);
        case 'make': return make(e);
        case 'call': return call(e);
        case 'assign': {
          // (`a = b = c`: the inner one first.)
          assigned(e);
          return ex(e.to);
        }
        default: throw new Error(`toWgsl: ${f.name}: ${e.kind} in an expression`);
      }
    }

    function named(name) {
      const l = find(name);
      if (l) return { ...r(l.type, l.ptr ? `(*${l.as})` : l.as, l.n, true) };
      const g = globals.get(name);
      if (!g) throw new Error(`toWgsl: ${f.name}: ${name} is not known`);
      used.globals.add(name);
      if (top.structOf.has(g.type)) used.structs.add(g.type);
      const n = countOf(g.n);
      if (g.role === 'uniform') return { ...r(g.type, `${ownOf[name] ?? frame}.${name}`, n, true), padded: n !== null && sizeOf(g.type) < 3 && !(g.type in MAT) };
      if (g.role === 'block') return r(g.type, `${g.block.name.toLowerCase()}.${name}`, n, true);
      return r(g.type, safe(name), n, true);
    }

    function binary(e) {
      if (e.op === '&&' || e.op === '||') {
        const a = ex(e.a);
        const keep = pre;
        pre = [];
        const b = ex(e.b);
        const inner = pre;
        pre = keep;
        if (!inner.length) return Object.assign(r('bool', `${a.op === e.op ? a.s : side(a, 3)} ${e.op} ${side(b, 3)}`, null, false, 1), { op: e.op });
        const t = temp();
        pre.push(`var ${t}: bool = ${a.s};`, `if (${e.op === '&&' ? t : `!${t}`}) {`, ...inner.map((l) => `  ${l}`), `  ${t} = ${b.s};`, '}');
        return r('bool', t, null, true);
      }
      let a = ex(e.a);
      let b = ex(e.b);
      const { op } = e;
      if (op === '==' || op === '!=') {
        if (sizeOf(a.type) > 1) return r('bool', `${op === '==' ? 'all' : 'any'}(${a.s} ${op} ${b.s})`, null, true);
        return r('bool', `${side(a, 5)} ${op} ${side(b, 5)}`, null, false, 3);
      }
      if (op === '^^') return r('bool', `${wrap(a)} != ${wrap(b)}`);
      if (['<', '>', '<=', '>='].includes(op)) return r('bool', `${side(a, 5)} ${op} ${side(b, 5)}`, null, false, 3);
      if (op === '<<' || op === '>>') {
        const to = vecOf('uint', sizeOf(a.type));
        const by = e.b.kind === 'number' && sizeOf(a.type) === 1 ? (b.s.endsWith('u') ? b.s : `${b.s}u`) : b.type === to ? wrap(b) : `${wgslType(to)}(${sizeOf(a.type) > 1 && sizeOf(b.type) === 1 && b.type !== 'uint' ? `u32(${b.s})` : b.s})`;
        return r(a.type, `${wrap(a)} ${op} ${by}`);
      }
      if (['&', '|', '^'].includes(op) && sizeOf(a.type) !== sizeOf(b.type)) {
        const to = sizeOf(a.type) > 1 ? a.type : b.type;
        a = { ...a, s: splat(a.s, a.type, to), tight: a.type !== to || a.tight };
        b = { ...b, s: splat(b.s, b.type, to), tight: b.type !== to || b.tight };
      }
      let type;
      if (a.type in MAT && b.type in VEC) type = b.type;
      else if (b.type in MAT && a.type in VEC) type = a.type;
      else if (a.type in MAT) type = a.type;
      else if (b.type in MAT) type = b.type;
      else type = sizeOf(a.type) >= sizeOf(b.type) ? a.type : b.type;
      const level = { '+': 5, '-': 5, '*': 6, '/': 6, '%': 6 }[op];
      if (!level) return r(type, `${side(a, 9)} ${op} ${side(b, 9)}`);
      return r(type, `${side(a, level)} ${op} ${side(b, level + 1)}`, null, false, level);
    }

    function choose(e) {
      const c = ex(e.c);
      const sides = [e.a, e.b].map((side) => {
        const keep = pre;
        pre = [];
        const x = ex(side);
        const inner = pre;
        pre = keep;
        return { x, inner };
      });
      const { type, n } = sides[0].x;
      if (n === null && !costly(e.a) && !costly(e.b) && !sides[0].inner.length && !sides[1].inner.length) return r(type, `select(${sides[1].x.s}, ${sides[0].x.s}, ${c.s})`, null, true);
      const t = temp();
      pre.push(`var ${t}: ${arrayType(type, n)};`, `if (${c.s}) {`, ...sides[0].inner.map((l) => `  ${l}`), `  ${t} = ${sides[0].x.s};`, '} else {', ...sides[1].inner.map((l) => `  ${l}`), `  ${t} = ${sides[1].x.s};`, '}');
      return r(type, t, n, true);
    }

    function make(e) {
      const all = e.args.map(ex);
      if (e.array) {
        const n = e.n.kind === 'none' ? all.length : countOf(e.n);
        return r(e.of, `array<${wgslType(e.of)}, ${n}>(${all.map((a) => a.s).join(', ')})`, n, true);
      }
      const w = wgslType(e.of);
      if (top.structOf.has(e.of)) {
        used.structs.add(e.of);
        return r(e.of, `${e.of}(${all.map((a) => a.s).join(', ')})`, null, true);
      }
      if (e.of in MAT) {
        const k = MAT[e.of];
        if (all.length === 1 && all[0].type in MAT) {
          const m = all[0].tight ? all[0].s : held(all[0].s, all[0].type);
          if (MAT[all[0].type] === k) return all[0];
          if (MAT[all[0].type] < k) throw new Error('toWgsl: a matrix from a smaller one');
          return r(e.of, `${w}(${[...Array(k)].map((_, c) => `${m}[${c}].${'xyzw'.slice(0, k)}`).join(', ')})`, null, true);
        }
        if (all.length === 1) {
          const v = all[0].tight ? all[0].s : held(all[0].s, 'float');
          return r(e.of, `${w}(${[...Array(k * k)].map((_, c) => (c % (k + 1) === 0 ? v : '0.0')).join(', ')})`, null, true);
        }
        return r(e.of, `${w}(${all.map((a) => (a.type === 'int' ? `f32(${a.s})` : a.s)).join(', ')})`, null, true);
      }
      const [to, n] = e.of in VEC ? VEC[e.of] : [e.of, 1];
      if (n === 1) {
        const a = all[0];
        const s = sizeOf(a.type) > 1 ? `${wrap(a)}.x` : a.s;
        return r(e.of, scalarOf(a.type) === to ? `(${s})` : `${w}(${s})`, null, true);
      }
      // (A wider vector given: its first ones.)
      if (all.length === 1 && sizeOf(all[0].type) > n) {
        const s = `${wrap(all[0])}.${'xyzw'.slice(0, n)}`;
        return r(e.of, scalarOf(all[0].type) === to ? s : `${w}(${s})`, null, true);
      }
      let left = n;
      const parts = all.map((a) => {
        let k = sizeOf(a.type);
        let { s } = a;
        if (all.length > 1 && k > left) {
          s = `${wrap(a)}.${'xyzw'.slice(0, left)}`;
          k = left;
        }
        left -= k;
        if (scalarOf(a.type) === to) return s;
        return all.length === 1 && k > 1 ? s : `${wgslType(vecOf(to, k))}(${s})`;
      });
      return r(e.of, `${w}(${parts.join(', ')})`, null, true);
    }

    function call(e) {
      const { name } = e;
      if (/^texture|^texelFetch/.test(name)) return texture(e);
      const all = byName.get(name);
      if (all) return own(e);
      const args = e.args.map(ex);
      const t0 = args[0]?.type;
      const out = (type, s) => r(type, s, null, true);
      const list = (to) => args.map((a) => splat(a.s, a.type, to)).join(', ');
      const widest = args.reduce((w, a) => (sizeOf(a.type) > sizeOf(w) ? a.type : w), t0);
      if (DERIVED.has(name) && computed) return out(t0, `${RENAMED[name]}_${wgslType(t0)}(${args[0].s})`);
      if (RENAMED[name]) return out(t0, `${RENAMED[name]}(${args[0].s})`);
      if (['min', 'max', 'clamp', 'pow', 'step', 'smoothstep'].includes(name)) return out(widest, `${name}(${list(widest)})`);
      if (name === 'mix') {
        if (scalarOf(args[2].type) === 'bool') return out(t0, `select(${args[0].s}, ${args[1].s}, ${args[2].s})`);
        return out(widest, `mix(${splat(args[0].s, args[0].type, widest)}, ${splat(args[1].s, args[1].type, widest)}, ${args[2].s})`);
      }
      if (name === 'mod') {
        const a = args[0].tight ? args[0].s : held(args[0].s, t0);
        const b = args[1].tight ? args[1].s : held(args[1].s, args[1].type);
        return r(t0, `${a} - ${b} * floor(${a} / ${b})`);
      }
      if (name === 'atan') return out(t0, args.length === 2 ? `atan2(${args[0].s}, ${args[1].s})` : `atan(${args[0].s})`);
      if (name in COMPARE) return out(vecOf('bool', sizeOf(t0)), `(${wrap(args[0])} ${COMPARE[name]} ${wrap(args[1])})`);
      if (name === 'not') return out(t0, `(!${wrap(args[0])})`);
      if (name in PACK) return out(PACK[name][1], `${PACK[name][0]}(${args[0].s})`);
      if (name in BITS) return out(vecOf(BITS[name], sizeOf(t0)), `bitcast<${wgslType(vecOf(BITS[name], sizeOf(t0)))}>(${args[0].s})`);
      if (name === 'inverse') throw new Error('toWgsl: inverse');
      if (SAME.has(name)) {
        const type = ['length', 'distance', 'dot', 'determinant'].includes(name) ? scalarOf(t0) : name === 'any' || name === 'all' ? 'bool' : t0;
        if (name === 'normalize' && sizeOf(t0) === 1) throw new Error('toWgsl: normalize a number');
        return out(type, `${name}(${args.map((a) => a.s).join(', ')})`);
      }
      throw new Error(`toWgsl: ${f.name}: ${name}() is not known`);
    }

    /** One of the shader's own functions; what it writes into its arguments, by pointer, or by a copy where the argument is not a whole variable. */
    function own(e) {
      const types = e.args.map((a) => {
        const keep = [pre, post, temps];
        pre = [];
        post = [];
        const x = ex(a);
        [pre, post, temps] = keep;
        return x;
      });
      const g = typeOfCall(e, types);
      used.functions.add(g);
      const list = e.args.map((a, k) => {
        const p = g.params[k];
        if (p.way === 'in') return ex(a).s;
        if (a.kind === 'name') {
          const l = find(a.name);
          if (l) return l.ptr ? l.as : `&${l.as}`;
        }
        const t = temp();
        const x = ex(a);
        pre.push(`var ${t}: ${arrayType(p.type, countOf(p.n))}${p.way === 'inout' ? ` = ${x.s}` : ''};`);
        post.push({ to: a, from: t, type: p.type });
        return `&${t}`;
      });
      const s = `${g.as}(${list.join(', ')})`;
      const n = countOf(g.typeSize);
      return { ...r(g.type, s, n, true), own: true };
    }

    function texture(e) {
      const tex = e.args[0].name;
      const g = globals.get(tex);
      if (g?.role !== 'sampler') throw new Error(`toWgsl: ${f.name}: ${e.name} of ${tex}`);
      used.globals.add(tex);
      const [, shape, shadow] = SAMPLER.exec(g.type);
      const whole = g.type.startsWith('u') ? 'uint' : g.type.startsWith('i') ? 'int' : 'float';
      const rest = e.args.slice(1).map(ex);
      const four = vecOf(whole, 4);
      const how = e.name === 'textureSize' ? 'size' : e.name === 'texelFetch' ? 'fetch' : shadow ? 'shade' : e.name === 'textureLod' ? 'look' : e.name === 'textureGrad' ? 'lookBy' : 'lookHere';
      used.helpers.set(`${how}_${tex}`, { how, tex, shape, whole });
      if (how === 'size') return r(shape === '2DArray' || shape === '3D' ? 'ivec3' : 'ivec2', `size_${tex}()`, null, true);
      if (how === 'shade') return r('float', `shade_${tex}(${rest[0].s})`, null, true);
      if (how === 'lookHere' && computed) throw new Error(`toWgsl: ${f.name}: texture() in a compute pass`);
      return r(four, `${how}_${tex}(${rest.map((x) => x.s).join(', ')})`, null, true);
    }

    /** A statement's lines, with what had to be worked out before it and put back after it. */
    const lines = (make) => {
      const keep = [pre, post];
      pre = [];
      post = [];
      const mine = make();
      const back = post.flatMap((p) => {
        const inner = pre;
        pre = [];
        const l = put(p.to, '=', r(p.type, p.from, null, true));
        const all = [...pre, ...l];
        pre = inner;
        return all;
      });
      const out = [...pre, ...mine, ...back];
      [pre, post] = keep;
      return out;
    };
    /** `to op x`, its lines. */
    function put(to, op, x) {
      while (to.kind === 'group') to = to.e;
      if (to.kind === 'field') {
        const base = ex(to.e);
        if (base.type in VEC && to.name.length > 1) {
          const t = temp();
          const k = to.name.length;
          const type = vecOf(scalarOf(base.type), k);
          const out = [`let ${t}: ${wgslType(type)} = ${splat(x.s, x.type, type)};`];
          const names = to.name.replace(/r/g, 'x').replace(/g/g, 'y').replace(/b/g, 'z').replace(/a/g, 'w');
          [...names].forEach((c, n) => out.push(`${base.s}.${c} ${op} ${t}.${'xyzw'[n]};`));
          return out;
        }
      }
      const a = ex(to);
      if (op === '<<=' || op === '>>=') return [`${a.s} ${op} u32(${x.s});`];
      // (`m *= n`, and a number laid into all of a vector: only by the long way.)
      if (op !== '=' && a.type in MAT) return [`${a.s} = ${a.s} ${op[0]} ${wrap(x)};`];
      return [`${a.s.replace(/^\((\*\w+)\)$/, '$1')} ${op} ${['&=', '|=', '^='].includes(op) ? splat(x.s, x.type, a.type) : x.s};`];
    }
    function assigned(e) {
      const x = ex(e.e);
      pre.push(...put(e.to, e.op, x));
    }

    const declare = (d) => {
      const scope = scopes.at(-1);
      const n = countOf(d.n) ?? null;
      const out = lines(() => {
        const x = d.init ? ex(d.init) : null;
        const whole = d.n?.kind === 'none' ? x.n : n;
        let as = safe(d.name);
        // (A name of this very scope, or a parameter's, cannot be told again.)
        while (scope.taken?.has(as)) as += '_';
        (scope.taken ??= new Set()).add(as);
        const fixed = x && !changed.has(d.name) && whole === null;
        if (top.structOf.has(d.type)) used.structs.add(d.type);
        const s = x ? x.s : '';
        d.told = { type: d.type, n: whole, as };
        return [`${fixed ? 'let' : 'var'} ${as}: ${arrayType(d.type, whole)}${x ? ` = ${s}` : ''};`];
      });
      scope.set(d.name, d.told);
      return out;
    };
    const block = (b) => {
      scopes.push(new Map());
      const out = b.all.flatMap(statement);
      scopes.pop();
      return [...out, ...(b.end ?? [])].map((l) => `  ${l}`);
    };
    const simple = (e) => {
      if (e.kind === 'comma') return e.all.flatMap(simple);
      if (e.kind === 'assign') return lines(() => (assigned(e), []));
      if (e.kind === 'step') return lines(() => [`${ex(e.e).s}${e.op};`]);
      if (e.kind === 'group') return simple(e.e);
      return lines(() => {
        const x = ex(e);
        const g = e.kind === 'call' && byName.get(e.name)?.[0];
        return [g && g.type === 'void' ? `${x.s};` : `_ = ${x.s};`];
      });
    };
    function statement(s) {
      const notes = s.notes ?? [];
      const out = (() => {
        switch (s.kind) {
          case 'declare': return declare(s);
          case 'do': return simple(s.e);
          case 'block': return ['{', ...block(s), '}'];
          case 'return': return lines(() => [s.e ? `return ${ex(s.e).s};` : 'return;']);
          case 'break': case 'continue': case 'discard': return [`${s.kind};`];
          case 'if': return lines(() => {
            const c = ex(s.c);
            const a = block(s.a);
            let b = [];
            if (s.b) {
              const only = s.b.all.length === 1 && s.b.all[0].kind === 'if' && !s.b.all[0].notes ? statement(s.b.all[0]) : null;
              // (An `else if` whose test needs lines of its own goes in the else.)
              if (only && only[0].startsWith('if (')) {
                return [`if (${c.s}) {`, ...a, `} else ${only[0]}`, ...only.slice(1)];
              }
              b = ['} else {', ...block(s.b)];
            }
            return [`if (${c.s}) {`, ...a, ...b, '}'];
          });
          case 'for': {
            scopes.push(new Map());
            const first = s.init.flatMap((d) => (d.kind === 'declare' ? declare(d) : simple(d.e)));
            const test = s.c ? lines(() => [`@${ex(s.c).s}`]) : ['@true'];
            const by = s.by ? simple(s.by) : [];
            const body = block(s.body);
            scopes.pop();
            // (Its plain form where it has one.)
            if (first.length <= 1 && test.length === 1 && by.length <= 1) return [`for (${first[0] ?? ';'} ${test[0].slice(1)}; ${by[0]?.slice(0, -1) ?? ''}) {`, ...body, '}'];
            return ['{', ...first.map((l) => `  ${l}`), '  loop {', ...test.slice(0, -1).map((l) => `    ${l}`), `    if (!(${test.at(-1).slice(1)})) { break; }`, ...body.map((l) => `  ${l}`), '    continuing {', ...by.map((l) => `      ${l}`), '    }', '  }', '}'];
          }
          default: throw new Error(`toWgsl: ${f.name}: ${s.kind}`);
        }
      })();
      return [...notes, ...out];
    }

    const scope = scopes[0];
    scope.taken = new Set();
    const first = [];
    const params = f.params.map((p) => {
      const n = countOf(p.n);
      const as = safe(p.name);
      if (top.structOf.has(p.type)) used.structs.add(p.type);
      scope.taken.add(as);
      if (p.way !== 'in') {
        scope.set(p.name, { type: p.type, n, as, ptr: true });
        return `${as}: ptr<function, ${arrayType(p.type, n)}>`;
      }
      scope.set(p.name, { type: p.type, n, as });
      if (changed.has(p.name)) {
        scope.taken.add(`${as}_in`);
        first.push(`  var ${as} = ${as}_in;`);
        return `${as}_in: ${arrayType(p.type, n)}`;
      }
      return `${as}: ${arrayType(p.type, n)}`;
    });
    // (Its body is the parameters' own scope in WGSL, not in GLSL: a name told again there is another.)
    const body = f.body.all.flatMap(statement).map((l) => `  ${l}`);
    const back = f.type === 'void' ? '' : ` -> ${arrayType(f.type, countOf(f.typeSize))}`;
    if (top.structOf.has(f.type)) used.structs.add(f.type);
    return [...(f.notes ?? []), `fn ${f.as}(${params.join(', ')})${back} {`, ...first, ...body, ...(f.body.end ?? []).map((l) => `  ${l}`), '}'].join('\n');
  }

  // From its main on, only what is called.
  const main = byName.get('main')?.[0];
  if (!main) throw new Error('toWgsl: no main');
  main.as = 'main_';
  const texts = new Map();
  const todo = [main];
  while (todo.length) {
    const f = todo.pop();
    if (texts.has(f)) continue;
    texts.set(f, written(f));
    for (const g of used.functions) if (!texts.has(g)) todo.push(g);
  }
  // Its own variables and constants, those they are made from too.
  const own = new Map();
  for (let more = true; more; ) {
    more = false;
    for (const name of [...used.globals]) {
      const g = globals.get(name);
      if (own.has(name) || !['const', 'private', 'in', 'out'].includes(g.role)) continue;
      more = true;
      const fake = { name: `(${name})`, type: 'void', typeSize: null, params: [], body: { all: g.init ? [{ kind: 'declare', name: 'it', type: g.type, n: g.n, init: g.init, q: g.q }] : [] }, as: 'x' };
      const line = written(fake).split('\n').slice(1, -1);
      if (g.init && line.length !== 1) throw new Error(`toWgsl: ${name} is not made in one line`);
      const n = g.n === null ? null : g.n.kind === 'number' ? g.n.text : g.n.kind === 'none' ? /array<.*?, (\d+)>/.exec(line[0])[1] : g.n.name;
      const type = n === null ? wgslType(g.type) : `array<${wgslType(g.type)}, ${n}>`;
      const value = g.init ? ` = ${line[0].replace(/^\s*(let|var) it: .*? = /s, '').replace(/;$/, '')}` : '';
      own.set(name, [...(g.notes ?? []), g.role === 'const' ? `const ${RESERVED.has(name) ? `${name}_` : name}: ${type}${value};` : `var<private> ${RESERVED.has(name) || SAME.has(name) ? `${name}_` : name}: ${type}${value};`].join('\n'));
    }
  }
  const structs = top.structs.filter((s) => used.structs.has(s.name)).map((s) => `struct ${s.name} { ${s.fields.map((g) => `${g.name}: ${g.n === null ? wgslType(g.type) : `array<${wgslType(g.type)}, ${g.n.text}>`}`).join(', ')} }`);
  const order = top.globals.map((g) => g.name);
  const uniforms = top.globals.filter((g) => globals.get(g.name).role === 'uniform' && used.globals.has(g.name)).map((g) => ({ name: g.name, type: g.type, n: g.n === null ? null : Number(g.n.text) }));
  return {
    uniforms,
    samplers: top.globals.filter((g) => globals.get(g.name).role === 'sampler' && used.globals.has(g.name)).map((g) => ({ name: g.name, type: g.type })),
    helpers: [...used.helpers.values()],
    blocks: top.blocks.filter((b) => b.fields.some((g) => used.globals.has(g.name))),
    inputs: top.globals.filter((g) => globals.get(g.name).role === 'in' && used.globals.has(g.name)).map((g) => ({ name: g.name, type: g.type, flat: g.q.words.has('flat'), at: /location=(\d+)/.exec(g.q.layout ?? '')?.[1] })),
    allInputs: top.globals.filter((g) => globals.get(g.name).role === 'in').map((g) => g.name),
    outputs: top.globals.filter((g) => globals.get(g.name).role === 'out').map((g) => ({ name: g.name, type: g.type, flat: g.q.words.has('flat'), at: /location=(\d+)/.exec(g.q.layout ?? '')?.[1], written: used.globals.has(g.name) })),
    builtins: [...used.globals].filter((n) => KEEP.has(n)),
    code: [...structs, ...[...own.entries()].sort((a, b) => order.indexOf(a[0]) - order.indexOf(b[0])).map(([, t]) => t), ...top.functions.filter((f) => texts.has(f)).map((f) => texts.get(f))].join('\n\n'),
    functions: top.functions.filter((f) => texts.has(f)).map((f) => ({ name: f.as, text: texts.get(f) })),
    stage,
    warned,
  };
}
