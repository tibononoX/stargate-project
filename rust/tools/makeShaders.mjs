// The Rust program's shaders and data, from a view written out of today's game (writeOut.mjs; docs/WEBGPU_PLAN.md, phase 0):
//   node rust/tools/makeShaders.mjs [rust/worlds/1km ...: all there are]
// - rust/shaders/<kind of world>/: each pass in WGSL (toWgsl.mjs), what they share (`land.wgsl`, `sky.wgsl`: the blocks of numbers, the textures, what reads them),
//   and `land.txt`, `sky.txt`: what is bound where, for the program. Committed: they are its sources, to be read and changed.
// - <view>/card/: the numbers and pictures as the program gives them to the card, and `view.txt`, what they are. Never committed.
// Four groups, by how often they change: 0 the frame and the world, 1 the land's data, 2 the air and the light, 3 the pass's and the draw's own.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { blockText, helperText, isShadow, isWhole, laidOut, textureType, translated, wgslType } from './toWgsl.mjs';

const root = resolve(import.meta.dirname, '..');
const asked = process.argv.slice(2).filter((a) => !a.startsWith('--'));
const textures = process.argv.includes('--textures');
const views = asked.length ? asked.map((a) => resolve(a)) : readdirSync(join(root, 'worlds')).map((d) => join(root, 'worlds', d));
/** From high up no piece is near: the near land's program from a lower view of the same kind of world, for what is bound where to stay the same. */
const lower = {};
const nearIn = (dir) => existsSync(join(dir, 'frame.json')) && JSON.parse(readFileSync(join(dir, 'frame.json'), 'utf8')).draws.some((d) => d.kind === 'land' && 'u_ground' in d.textures);
views.sort((a, b) => Number(nearIn(b)) - Number(nearIn(a)));

/** What is numbers rather than pictures, as lists of numbers: its patches' heights and slopes, which tile is where (docs/WEBGPU_PLAN.md section 3). */
const BUFFERS = textures ? {} : {
  u_slopes: { of: 'vec4u', fetch: (t) => `fn fetch_u_slopes(p: vec2i, lod: i32) -> vec4u { return u_slopes[p.y * ${t.w} + p.x]; }` },
  u_atlas: { of: 'vec4u', fetch: (t) => `fn fetch_u_atlas(p: vec2i, lod: i32) -> vec4u { return u_atlas[p.y * ${t.w} + p.x]; }` },
  u_where: { of: 'u32', fetch: (t) => `// (A byte each, four by four.)\nfn fetch_u_where(p: vec3i, lod: i32) -> vec4u {\n  let i = u32((p.z * ${t.h} + p.y) * ${t.w} + p.x);\n  return vec4u((u_where[i / 4u] >> (8u * (i % 4u))) & 255u, 0u, 0u, 1u);\n}` },
};
const LAND = ['u_map', 'u_water', 'u_climate', 'u_tiles', 'u_where', 'u_slopes', 'u_atlas'];
const LIGHT = ['u_skyView', 'u_through', 'u_manyTimes', 'u_skyLight', 'u_farAirs', 'u_landMap', 'u_gateWaves'];
/** What a pass of the frame itself made, read by the next. */
const MADE = { u_w: 1, u_g: 2, u_onceN: 3, u_onceColor: 4, u_onceDepth: 5 };
const OWN = { ...MADE, u_sunMap: 6, u_sunMap2: 7, u_sunMap3: 8, u_ground: 9 };
const GL = { 0x2600: 'nearest', 0x2601: 'linear', 0x2700: 'nearest nearest', 0x2701: 'linear nearest', 0x2702: 'nearest linear', 0x2703: 'linear linear', 0x812f: 'clamp', 0x2901: 'repeat', 0x8370: 'mirror' };

/**
 * The tables of constants that are read by an index known only as a pixel is worked out, in one block of numbers: left in the shader's text, Direct3D's
 * new compiler had the card make them again at each read (the relief from 37 km up 14 ms, 4 by its old one: 2026-12-17).
 */
function tabled(parts) {
  const found = new Map();
  const floats = (text, consts) => {
    // (Its numbers, its own names' and its constructors' taken apart.)
    const out = [];
    for (const [w] of text.matchAll(/[A-Za-z_]\w*|-?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/g)) {
      if (/^[A-Za-z_]/.test(w)) {
        if (consts.has(w)) out.push(...floats(consts.get(w), consts));
        else if (!/^(array|vec[234][fiu]?|mat3x3f|f32|i32|u32|f|i)$/.test(w)) throw new Error(`a table's ${w}`);
      } else out.push(Number(w));
    }
    return out;
  };
  for (const p of parts) {
    const consts = new Map([...p.t.code.matchAll(/^const (\w+): (?!array)[^=]+ = (.*);$/gm)].map((m) => [m[1], m[2]]));
    for (const [line, name, type, n, value] of p.t.code.matchAll(/^const (\w+): array<(\w+), (\d+)> = array<\w+, \d+>\((.*)\);$/gm)) {
      const had = found.get(name);
      const v = floats(value, consts);
      if (had && JSON.stringify(had.v) !== JSON.stringify(v)) throw new Error(`two tables of one name: ${name}`);
      found.set(name, { type, n: Number(n), v });
      p.t.code = p.t.code.replace(`${line}\n`, '');
      p.t.code = p.t.code.replace(new RegExp(`\\b${name}\\[([^\\]]+)\\]`, 'g'), `tables.${name}[$1]${{ f32: '.x', i32: '.x', u32: '.x', vec2f: '.xy', vec2i: '.xy', vec3f: '.xyz' }[type] ?? ''}`);
      if (new RegExp(`(?<!tables\\.)\\b${name}\\b`).test(p.t.code)) throw new Error(`${name} is read another way`);
    }
  }
  if (!found.size) return null;
  const list = [...found].sort((a, b) => a[0].localeCompare(b[0]));
  const bytes = [];
  for (const [name, { type, n, v }] of list) {
    const each = type === 'mat3x3f' ? 3 : 1;
    const wide = v.length / n / each;
    if (!Number.isInteger(wide)) throw new Error(`${name}: ${v.length} numbers in ${n}`);
    const row = Buffer.alloc(16 * n * each);
    for (let i = 0; i < n * each; i++) for (let k = 0; k < wide; k++) if (/^[iu]|[iu]$/.test(type)) row.writeInt32LE(v[i * wide + k], 16 * i + 4 * k); else row.writeFloatLE(v[i * wide + k], 16 * i + 4 * k);
    bytes.push(row);
  }
  return { data: Buffer.concat(bytes), text: `// The tables of constants read by an index: in a block, not in the shaders' text.\nstruct Tables {\n${list.map(([name, { type, n }]) => `  ${name}: array<${type === 'mat3x3f' ? type : `vec4${{ i32: 'i', u32: 'u', vec2i: 'i' }[type] ?? 'f'}`}, ${n}>,`).join('\n')}\n}` };
}

/** The land's colours, with what a tile may not need left out of the text by two words told as each kind's program is made. */
function lessened(code) {
  const out = code.replace('if (planet > 0.0) {', 'if (PLANET && planet > 0.0) {').replaceAll('(fr.u_fireCount > 0 && fireMask_ != 0)', '(FIRES && fr.u_fireCount > 0 && fireMask_ != 0)');
  if (!out.includes('PLANET &&')) throw new Error('colour: no planet to leave out');
  return out;
}

/** The land's colours by tiles, each kind's by its own program, a triangle over the window let through only where its tiles marked the stencil. */
function tiled(p, shared) {
  return `// The land's colour once a pixel (glTrial.ts fs, \`once\`), by tiles of one kind (sort.comp.wgsl): their squares first, drawn into the stencil alone
// (\`mark\`), then a triangle over the window, let through there (squares coloured themselves have each their diagonal's pixels worked out twice).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: ${shared}.wgsl.

${p.head.join('\n\n')}

@group(3) @binding(33) var<storage, read> tiles: array<vec2u>;
@group(3) @binding(36) var<storage, read> burning: array<u32>;

override PLANET: bool = true;
override FIRES: bool = true;
override KIND: u32 = 3u;

var<private> gl_FragCoord: vec4f;

${lessened(p.t.code)}

@vertex
fn mark(@builtin(vertex_index) corner: u32, @builtin(instance_index) n: u32) -> @builtin(position) vec4f {
  let tile = tiles[KIND * (arrayLength(&tiles) / 4u) + n];
  let c = vec2u(corner & 1u, (corner >> 1u) & 1u);
  let p = 8.0 * vec2f(vec2u(tile.x & 65535u, tile.x >> 16u) + c);
  // (Its pixels' places told back into the window's, its rows from the lowest.)
  let size = vec2f(textureDimensions(u_g));
  return vec4f(p.x / size.x * 2.0 - 1.0, 1.0 - p.y / size.y * 2.0, 0.0, 1.0);
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
  gl_FragCoord = at;
  if (FIRES) { fireMask_ = i32(burning[(u32(at.y) / 8u) * ((textureDimensions(u_g).x + 7u) / 8u) + u32(at.x) / 8u]); }
  main_();
  return o;
}
`;
}

/** A pass once a pixel worked out in tiles of eight pixels, its squares of four four lanes one after another, so that each has its neighbours' values. */
function computed(p, shared) {
  const colour = p.name === 'colour';
  const code = colour ? lessened(p.t.code) : p.t.code;
  return `// ${colour ? "The land's colour once a pixel (glTrial.ts fs, `once`), by tiles of one kind (sort.comp.wgsl)" : 'The relief finer than the mesh, its own step (glLandOnce.ts reliefPass)'}, in a compute pass.
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: ${shared}.wgsl.

${p.head.join('\n\n')}

// (Which pixels are the land's and cross no edge: 1.)
@group(3) @binding(30) var marks: texture_2d<u32>;
@group(3) @binding(31) var into: texture_storage_2d<${colour ? 'rgba8unorm' : 'r32uint'}, write>;
${colour ? `@group(3) @binding(33) var<storage, read> tiles: array<vec2u>;
@group(3) @binding(34) var<storage, read> counts: array<u32, 4>;

override PLANET: bool = true;
override FIRES: bool = true;
override KIND: u32 = 3u;

// How fast a number changes over its square of four, as the card has it for a triangle's pixels: told by the square's first, its right and its upper one.
fn fwidth_f32(v: f32) -> f32 {
  let a = quadBroadcast(v, 0u);
  return abs(quadBroadcast(v, 1u) - a) + abs(quadBroadcast(v, 2u) - a);
}
` : ''}
${p.t.builtins.map((b) => `var<private> ${b}: vec4f;`).join('\n')}

${code}

// (The tile's squares of four one after another, each its lower left, lower right, upper left and upper right pixel.)
fn pixelOf(i: u32) -> vec2u { return vec2u(2u * ((i >> 2u) & 3u) + (i & 1u), 2u * (i >> 4u) + ((i >> 1u) & 1u)); }

@compute @workgroup_size(64)
${colour ? `fn cs(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) i: u32) {
  let n = group.y * 256u + group.x;
  if (n >= counts[KIND]) { return; }
  let tile = tiles[KIND * (arrayLength(&tiles) / 4u) + n];
  let p = 8u * vec2u(tile.x & 65535u, tile.x >> 16u) + pixelOf(i);
  fireMask_ = i32(tile.y);` : `fn cs(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) i: u32) {
  let p = 8u * group.xy + pixelOf(i);`}
  if (any(p >= textureDimensions(marks)) || textureLoad(marks, p, 0).x != 1u) { return; }
  gl_FragCoord = vec4f(vec2f(p) + 0.5, 0.0, 1.0);
  main_();
  textureStore(into, p, ${colour ? 'o' : 'vec4u(o, 0u, 0u, 0u)'});
}
`;
}

for (const dir of views) {
  if (!existsSync(join(dir, 'frame.json'))) continue;
  const frame = JSON.parse(readFileSync(join(dir, 'frame.json'), 'utf8'));
  const card = join(dir, 'card');
  mkdirSync(card, { recursive: true });
  const drawsOf = (kind) => frame.draws.filter((d) => d.kind === kind);
  const text = (d, end) => readFileSync(d.file ?? join(d.from ?? dir, `program${d.program}.${end}`), 'utf8');
  const [near, far] = [true, false].map((n) => drawsOf('land').filter((d) => 'u_ground' in d.textures === n));
  const firsts = { pack: drawsOf('pack')[0], classify: drawsOf('classify')[0], relief: drawsOf('relief')[0], colour: drawsOf('colour')[0], near: near[0], far: far[0], copy: drawsOf('copy')[0] };
  // (What a kind of world has not is written into its colours' text: landParts.ts.)
  const skies = drawsOf('sky');
  const colour = text(firsts.colour, 'frag');
  const kind = colour.includes('= airLight(') || colour.includes('airLight(u_frame[1]') ? 'living' : 'airless';
  const to = join(root, 'shaders', kind);
  if (firsts.near) lower[kind] ??= { ...firsts.near, from: dir };
  else firsts.near = lower[kind];
  if (!firsts.near) delete firsts.near;
  for (const [k, d] of Object.entries(firsts)) if (!d) throw new Error(`${dir}: no draw of ${k}`);
  mkdirSync(to, { recursive: true });
  const viewLines = [`size ${frame.size.join(' ')}`, `kind ${kind}`];
  const written = new Set();
  const put = (name, data) => void writeFileSync(join(card, name), data);

  set('land', Object.entries(firsts).flatMap(([name, d]) => [...(['pack', 'far', 'copy'].includes(name) ? [{ name: name === 'far' ? 'land' : name, stage: 'vertex', d, end: 'vert', readBy: name }] : []), { name, stage: 'fragment', d, end: 'frag' }, ...(['relief', 'colour'].includes(name) ? [{ name, stage: 'compute', d, end: 'comp' }] : [])]));
  if (skies.length) set('sky', skies.flatMap((d, k) => [{ name: `sky${k || ''}`, stage: 'vertex', d, end: 'vert', readBy: `sky${k || ''}` }, { name: `sky${k || ''}`, stage: 'fragment', d, end: 'frag' }]));

  // (The air's picture for an eye that climbs, where there is air: given what the colours are.)
  const air = [dir, ...views].map((d) => join(d, 'air.frag')).find((f) => existsSync(f));
  if (air && kind === 'living') set('air', [{ name: 'air', stage: 'fragment', d: { ...firsts.colour, file: air }, end: 'frag' }]);

  /** A set of passes that share their blocks: its files, and this view's numbers for it. */
  function set(name, parts) {
    const sky = name !== 'land';
    for (const p of parts) p.t = translated(text(p.d, p.end === 'comp' ? 'frag' : p.end), { stage: p.stage, frame: 'fr', perDraw: ['u_see'], computed: p.stage === 'compute' });
    const tables = tabled(parts);
    // Their numbers, in one block.
    const uniforms = new Map();
    for (const p of parts)
      for (const u of p.t.uniforms) {
        if (u.name === 'u_see') continue;
        const given = p.d.uniforms[u.name];
        const had = uniforms.get(u.name);
        if (p.d.from && had?.v) continue;
        if (had && given && had.v && JSON.stringify(had.v) !== JSON.stringify(given.v)) console.log(`${dir}: ${u.name} is not the same in ${p.name} as in ${had.by}`);
        if (!had?.v) uniforms.set(u.name, { ...u, v: given?.v ?? null, by: p.name });
      }
    const list = [...uniforms.values()].sort((a, b) => a.name.localeCompare(b.name));
    const { text: struct, rows, bytes } = laidOut('Frame', list);
    const numbers = new DataView(new ArrayBuffer(bytes));
    rows.forEach((row, k) => {
      const { v, n, type } = list[k];
      if (!v) return void console.log(`${dir}: ${row.name} was not given (its pass does not use it): 0`);
      const whole = /^[iu]/.test(type);
      const each = type.startsWith('mat') ? Number(type[3]) ** 2 : Number(/\d$/.exec(type)?.[0] ?? 1);
      const columns = type.startsWith('mat') ? Number(type[3]) : 1;
      for (let i = 0; i < (n ?? 1); i++)
        for (let c = 0; c < columns; c++)
          for (let r = 0; r < each / columns; r++) {
            const value = v[i * each + c * (each / columns) + r] ?? 0;
            const at = row.at + (i * columns + c) * 16 + 4 * r;
            if (whole) numbers.setInt32(at, value, true);
            else numbers.setFloat32(at, value, true);
          }
    });
    put(`${name}.frame.bin`, Buffer.from(numbers.buffer));
    viewLines.push(`frame ${name} ${name}.frame.bin`);

    // What is bound where.
    const lines = [`block ${bytes}`, ...rows.map((r) => `at ${r.name} ${r.type} ${r.n} ${r.at}`)];
    const head = [`// What every pass of the ${name} reads: made from the game's own shaders by rust/tools/makeShaders.mjs.`, 'diagnostic(off, derivative_uniformity);', struct, '@group(0) @binding(0) var<uniform> fr: Frame;'];
    lines.push('bind 0 0 uniform frame');
    const blocks = new Map(parts.flatMap((p) => p.t.blocks.map((b) => [b.name, { b, d: p.d }])));
    [...blocks.values()].forEach(({ b, d }, k) => {
      head.push(blockText(b), `@group(0) @binding(${k + 1}) var<uniform> ${b.name.toLowerCase()}: ${b.name};`);
      lines.push(`bind 0 ${k + 1} uniform ${b.name}`);
      put(`${b.name}.bin`, readFileSync(join(d.from ?? dir, d.blocks[b.name].file)));
      if (!written.has(b.name)) viewLines.push(`numbers ${b.name} ${b.name}.bin`);
      written.add(b.name);
    });
    // (Its tables of constants, the same whatever the view.)
    if (tables) {
      head.push(tables.text, `@group(0) @binding(10) var<uniform> tables: Tables;`);
      lines.push('bind 0 10 uniform Tables');
      put(`${name}.tables.bin`, tables.data);
      viewLines.push(`numbers ${name}.Tables ${name}.tables.bin`);
    }
    const samplers = new Map();
    const told = new Map();
    for (const p of parts) for (const s of p.t.samplers) if (!told.has(s.name) || (told.get(s.name).from && !p.d.from)) told.set(s.name, { ...s, given: p.d.textures[s.name], from: p.d.from, helpers: new Map() });
    for (const p of parts) for (const h of p.t.helpers) told.get(h.tex).helpers.set(h.how, h);
    /** A texture's lines: its own, its sampler's, what reads it. */
    const declared = (s, group, binding) => {
      const { given } = s;
      const t = frame.textures[given.tex];
      const b = BUFFERS[s.name];
      const out = [];
      if (b) {
        out.push(`@group(${group}) @binding(${binding}) var<storage, read> ${s.name}: array<${b.of}>;`);
        lines.push(`bind ${group} ${binding} list ${s.name}`);
      } else {
        const type = s.name === 'u_onceDepth' ? 'texture_depth_2d' : textureType(s.type);
        out.push(`@group(${group}) @binding(${binding}) var ${s.name}: ${type};`);
        const filter = [given.min, given.mag].every((f) => f === 0x2600 || f === 0x2700) || isWhole(s.type) ? 'plain' : 'smooth';
        lines.push(`bind ${group} ${binding} texture ${s.name} ${type.replace('texture_', '').replace(/[<>]/g, ' ').trim()} ${filter}`);
        if ([...s.helpers.keys()].some((h) => h.startsWith('look') || h === 'shade')) {
          const key = [GL[given.min], GL[given.mag], GL[given.s], GL[given.t], isShadow(s.type) ? 'shadow' : 'plain', given.aniso > 1 ? given.aniso : 1].join(' ');
          if (!samplers.has(`${group} ${key}`)) samplers.set(`${group} ${key}`, { name: `s${group}_${[...samplers.keys()].filter((k) => k.startsWith(`${group} `)).length}`, group, key, shadow: isShadow(s.type), filter });
          s.sampler = samplers.get(`${group} ${key}`).name;
        }
      }
      for (const h of s.helpers.values()) {
        let f = s.name === 'u_onceDepth' && h.how === 'fetch' ? 'fn fetch_u_onceDepth(p: vec2i, lod: i32) -> vec4f { return vec4f(textureLoad(u_onceDepth, p, lod)); }' : helperText(h, b ? { [s.name]: { fetch: b.fetch(t) } } : {});
        if (s.sampler) f = f.replaceAll(`${s.name}_s`, s.sampler);
        out.push(f);
      }
      return out;
    };
    const pictures = [];
    const bodyOf = { 1: sky ? [...told.keys()] : LAND.filter((n) => told.has(n)), 2: sky ? [] : LIGHT.filter((n) => told.has(n)) };
    for (const group of [1, 2]) {
      bodyOf[group].forEach((n, k) => head.push(...declared(told.get(n), group, k)));
      pictures.push(...bodyOf[group]);
    }
    const passes = new Map();
    for (const p of parts) {
      const own = sky ? [] : p.t.samplers.filter((s) => s.name in OWN).map((s) => s.name);
      const dr = p.t.uniforms.some((u) => u.name === 'u_see');
      const out = [];
      const before = lines.length;
      if (dr) {
        out.push('struct Draw { u_see: mat4x4f }', '@group(3) @binding(0) var<uniform> dr: Draw;');
        lines.push('bind 3 0 draw');
      }
      for (const n of own) {
        out.push(...declared(told.get(n), 3, OWN[n]));
        if (!(n in MADE)) pictures.push(n);
      }
      if (p.stage === 'compute') lines.push('bind 3 30 texture marks 2d u32 plain', `bind 3 31 into ${p.name === 'colour' ? 'u_onceColor rgba8unorm' : 'u_onceN r32uint'}`, ...(p.name === 'colour' ? ['bind 3 33 list tiles', 'bind 3 34 list counts'] : []));
      const mine = lines.splice(before);
      const key = p.name;
      passes.set(`${key}.${p.end}`, mine);
      p.head = out;
    }
    let free = { 1: 20, 2: 20, 3: 20 };
    for (const s of samplers.values()) {
      const line = `@group(${s.group}) @binding(${free[s.group]}) var ${s.name}: ${s.shadow ? 'sampler_comparison' : 'sampler'};`;
      const told = `bind ${s.group} ${free[s.group]++} sampler ${s.filter} ${s.key}`;
      if (s.group < 3) {
        head.push(line);
        lines.push(told);
      } else
        for (const p of parts)
          if (p.head.some((h) => new RegExp(`\\b${s.name}\\b`).test(h))) {
            p.head.push(line);
            passes.get(`${p.name}.${p.end}`).push(told);
          }
    }
    if (passes.has('colour.frag')) passes.set('colour.tile', [...passes.get('colour.frag'), 'bind 3 33 list tiles', 'bind 3 36 list burning']);
    for (const [file, mine] of passes) lines.push(`pass ${file}`, ...mine);
    writeFileSync(join(to, `${name}.wgsl`), `${head.join('\n\n')}\n`);
    writeFileSync(join(to, `${name}.txt`), `${lines.join('\n')}\n`);

    // Each pass: its way in and out.
    for (const p of parts) {
      const { t } = p;
      if (p.stage === 'compute') {
        writeFileSync(join(to, `${p.name}.comp.wgsl`), computed(p, name));
        continue;
      }
      const reads = p.stage === 'vertex' ? parts.filter((q) => q.stage === 'fragment' && (q.name === p.readBy || (p.name === 'land' && q.name === 'near'))) : [p];
      const varyings = [...new Set(reads.flatMap((q) => q.t.inputs.map((i) => i.name)))].sort();
      // (One vertex shader, the near land's and the far land's: the same places for both.)
      const between = p.stage === 'fragment' && ['near', 'far'].includes(p.name) ? [...new Set(parts.filter((q) => ['near', 'far'].includes(q.name) && q.stage === 'fragment').flatMap((q) => q.t.inputs.map((i) => i.name)))].sort() : varyings;
      const typed = (x) => `${x.flat || /^[iu]/.test(x.type) ? '@interpolate(flat) ' : ''}${x.name}: ${wgslType(x.type)}`;
      const out = [`// ${{ pack: 'The land\'s pieces into the buffer: what its colour needs at each pixel (glLandOnce.ts FS_PACK)', classify: 'Which squares of four cross an edge of the land (glLandOnce.ts FS_CLASSIFY)', relief: 'The relief finer than the mesh, its own step (glLandOnce.ts reliefPass)', colour: 'The land\'s colour once a pixel (glTrial.ts fs, `once`)', near: 'The near land on its own triangles: here, its edges (glTrial.ts)', far: 'The far land on its own triangles: here, its edges (glTrial.ts)', land: 'The land\'s pieces (terrainGlsl.ts TERRAIN_VS)', copy: 'The land laid into the view by its pieces (glLandOnce.ts FS_COPY)', air: 'The air between the eye and the land, for which the land\'s colours read it (airTable.ts AIR_FAR_FS)' }[p.name] ?? 'The sky (glSky360.ts)'}.\n// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: ${name}.wgsl.`, ...p.head];
      for (const b of t.builtins.filter((n) => !t.inputs.some((i) => i.name === n))) out.push(`var<private> ${b}: ${{ gl_FragCoord: 'vec4f', gl_Position: 'vec4f', gl_VertexID: 'i32', gl_InstanceID: 'i32', gl_FragDepth: 'f32' }[b]};`);
      out.push(t.code);
      if (p.stage === 'vertex') {
        const outs = t.outputs.filter((o) => varyings.includes(o.name));
        out.push(`struct In {\n  @builtin(vertex_index) vertex: u32,\n${sky ? '' : t.inputs.map((i) => `  @location(${i.at ?? 0}) ${i.name}: ${wgslType(i.type)},`).join('\n')}\n}`);
        out.push(`struct Out {\n  @invariant @builtin(position) at: vec4f,\n${outs.map((o) => `  @location(${varyings.indexOf(o.name)}) ${typed(o)},`).join('\n')}\n}`);
        out.push(`@vertex\nfn vs(in: In) -> Out {\n${t.builtins.includes('gl_VertexID') ? '  gl_VertexID = i32(in.vertex);\n' : ''}${sky ? '  // (The window\'s four corners.)\n  a_at = vec2f(f32(in.vertex & 1u), f32(in.vertex >> 1u)) * 2.0 - 1.0;\n' : t.inputs.map((i) => `  ${i.name} = in.${i.name};\n`).join('')}  main_();\n  // (The picture's first row is its lowest, as in WebGL: turned over when it is shown. Its depth from 0, not from -1.)\n  return Out(vec4f(gl_Position.x, -gl_Position.y, 0.5 * (gl_Position.z + gl_Position.w), gl_Position.w)${outs.map((o) => `, ${o.name}`).join('')});\n}`);
      } else {
        const outs = t.outputs.filter((o) => o.written);
        const coord = t.builtins.includes('gl_FragCoord');
        out.push(`struct In {\n  @builtin(position) at: vec4f,\n${t.inputs.map((i) => `  @location(${between.indexOf(i.name)}) ${typed(i)},`).join('\n')}\n}`);
        if (outs.length) out.push(`struct Out {\n${outs.map((o, k) => `  @location(${o.at ?? k}) ${o.name}: ${wgslType(o.type)},`).join('\n')}\n}`);
        out.push(`@fragment\nfn fs(in: In)${outs.length ? ' -> Out' : ''} {\n${coord ? '  gl_FragCoord = in.at;\n' : ''}${t.inputs.map((i) => `  ${i.name} = in.${i.name};\n`).join('')}  main_();\n${outs.length ? `  return Out(${outs.map((o) => o.name).join(', ')});\n` : ''}}`);
      }
      writeFileSync(join(to, `${p.name}.${p.end}.wgsl`), `${out.join('\n\n')}\n`);
      if (p.name === 'colour') writeFileSync(join(to, 'colour.tile.wgsl'), tiled(p, name));
    }

    // Its pictures, as the card takes them.
    for (const n of new Set(pictures)) {
      if (written.has(n) || told.get(n).from || name === 'air') continue;
      written.add(n);
      const t = frame.textures[told.get(n).given.tex];
      const type = told.get(n).type;
      if (!t || t.error && !t.files.length) {
        // (Not given: never read, as the game has nothing there either.)
        console.log(`${dir}: ${n} has nothing (${t?.error ?? 'no texture'}): a pixel of 0`);
        viewLines.push(`texture ${n} ${isShadow(type) ? 'depth' : 'rgba8unorm'} 1 1 ${type === 'samplerCube' ? 6 : 1} -`);
        continue;
      }
      if (BUFFERS[n]) {
        const raw = readFileSync(join(dir, t.files[0]));
        // (A byte each, kept as 32 bits when it was read back.)
        put(`${n}.bin`, n === 'u_where' ? Buffer.from(Uint8Array.from(new Uint32Array(raw.buffer, raw.byteOffset, raw.byteLength / 4))) : raw);
        viewLines.push(`numbers ${n} ${n}.bin`);
        continue;
      }
      const format = t.depth ? 'depth' : { 0x8814: 'rgba32float', 0x881a: 'rgba16float', 0x8058: 'rgba8unorm', 0x8c43: 'rgba8unorm-srgb', 0x822e: 'r32float', 0x8d70: 'rgba32uint', 0x8232: 'r8uint' }[t.format];
      if (!format) throw new Error(`${dir}: ${n}: format 0x${t.format.toString(16)}`);
      const files = t.files.map((f, level) => {
        const raw = readFileSync(join(dir, f));
        const name = `${n}.${level}.bin`;
        put(name, format === 'rgba16float' ? Buffer.from(Float16Array.from(new Float32Array(raw.buffer, raw.byteOffset, raw.byteLength / 4)).buffer) : format === 'r8uint' ? Buffer.from(Uint8Array.from(new Uint32Array(raw.buffer, raw.byteOffset, raw.byteLength / 4))) : raw);
        return name;
      });
      viewLines.push(`texture ${n} ${format} ${t.w} ${t.h} ${t.d} ${files.join(' ')}`);
    }
  }

  // Its pieces: the same list, in one or two parts of the depth.
  const hash = (b) => createHash('sha1').update(b).digest('hex');
  const packs = drawsOf('pack');
  put('index.bin', readFileSync(join(dir, packs[0].index)));
  put('grid.bin', readFileSync(join(dir, packs[0].attributes.find((a) => a.name === 'a_grid').file)));
  viewLines.push(`mesh grid.bin index.bin ${packs[0].call.args[1]}`);
  const halves = [...new Set(packs.map((d) => d.state.range.join(' ')))];
  const kept = new Map();
  for (const range of halves) {
    const [a, b] = packs.filter((d) => d.state.range.join(' ') === range);
    const middle = (d) => d.attributes.find((x) => x.name === 'a_middle');
    const data = readFileSync(join(dir, middle(a).file));
    const name = kept.get(hash(data)) ?? `pieces${kept.size}.bin`;
    if (!kept.has(hash(data))) put(name, data);
    kept.set(hash(data), name);
    const nears = near.some((d) => d.state.range.join(' ') === range) ? near.find((d) => d.state.range.join(' ') === range).call.args[4] : 0;
    viewLines.push(`half ${range} ${name} ${middle(a).offset / 64} ${nears} ${packs.filter((d) => d.state.range.join(' ') === range).reduce((n, d) => n + d.call.args[4], 0)} ${a.uniforms.u_see.v.join(' ')}`);
    if (b && middle(b).offset !== middle(a).offset + 64 * a.call.args[4]) throw new Error(`${dir}: its pieces are not one list`);
  }
  viewLines.push(`skies ${skies.length}`);
  put('view.txt', `${viewLines.join('\n')}\n`);
  console.log(`${dir}: ${kind}, ${halves.length} parts of the depth, ${packs.map((d) => d.call.args[4]).join(' + ')} quarters`);
}
