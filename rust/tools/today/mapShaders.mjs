// Today's star map programs (web/src/tuner/camera/maps/glMap.ts, Play in 3D's copy) put into WGSL (toWgsl.mjs), as the game has them: the space behind,
// the lines, the stars, the black holes, the worlds. Each program's two stages a module each, the uniforms of both in one block (`mp`), laid out as
// std140 (blocks.mjs), and where each lies written for the program to fill (draw/src/map/blocks.rs). Its points (gl_PointSize) are our own (points.wgsl).
// From rust/: node tools/today/mapShaders.mjs. Writes draw/shaders/map/made/ and draw/src/map/blocks.rs.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { laidOut } from './blocks.mjs';
import { translated } from './toWgsl.mjs';
import { MAT, sizeOf, wgslType } from './kinds.mjs';

const root = resolve(import.meta.dirname, '../..');
const web = resolve(root, '../web/src');
const made = join(root, 'draw/shaders/map/made');
mkdirSync(made, { recursive: true });

/** The texts of a file's GLSL, by their names: its numbers and its texts, each put together as the file does (what it works out in them too). */
function textsOf(file, given = {}) {
  const src = readFileSync(file, 'utf8');
  const out = { ...given };
  for (const m of src.matchAll(/^const (\w+) = (\d+);/gm)) out[m[1]] = Number(m[2]);
  const worked = (expr) => Function(...Object.keys(out), `return (${expr});`)(...Object.values(out));
  for (const m of src.matchAll(/^const (\w+) = `([\s\S]*?)`;/gm)) out[m[1]] = m[2].replace(/\$\{([^}]*)\}/g, (_, e) => String(worked(e)));
  return out;
}
const ZERO_GLSL = readFileSync(join(web, 'lib/glProgram.ts'), 'utf8').match(/export const ZERO_GLSL = '(.*)';/)[1].replace(/\\n/g, '\n');
const map = textsOf(join(web, 'tuner/camera/maps/glMap.ts'), { ZERO_GLSL });
// (Its radius, as lib/galaxy/system.ts has it.)
const GALAXY_RADIUS = Number(readFileSync(join(web, 'lib/galaxy/system.ts'), 'utf8').match(/export const GALAXY_RADIUS = ([\d_]+);/)[1].replace(/_/g, ''));
const galaxy = textsOf(join(web, 'lib/glGalaxy.ts'), { ZERO_GLSL, GALAXY_RADIUS, WIDE: GALAXY_RADIUS * 1.06 });

/** Each program: its name, its texts, its corners' and its pixels'. The galaxy's stars and marks are points: our own (galaxy.wgsl). */
const PROGRAMS = [
  ['space', map, 'VS_FULL', 'FS_SPACE'],
  ['line', map, 'VS_LINE', 'FS_LINE'],
  ['star', map, 'VS_BODY', 'FS_STAR'],
  ['hole', map, 'VS_BODY', 'FS_HOLE'],
  ['world', map, 'VS_BODY', 'FS_WORLD'],
  ['glow', galaxy, 'VS_UNIT', 'FS_PICTURE'],
  ['disc', galaxy, 'VS_DISC', 'FS_DISC'],
];
/** The textures read for real: the galaxy's glow, drawn once, upside down, as WebGL's rows go up; the gate's world's ground; Earth's land. */
const READ = {
  u_picture: 'fn lookHere_u_picture(p: vec2f) -> vec4f { return textureSample(picture, read, vec2f(p.x, 1.0 - p.y)); }\n@group(1) @binding(0) var picture: texture_2d<f32>;\n@group(1) @binding(1) var read: sampler;',
  // (The gate's world's ground from afar, baked on the card's cube: draw/src/globed.rs. Read at its finest, where the pixel's own way is not uniform.)
  u_cube: 'fn lookHere_u_cube(p: vec3f) -> vec4f { return textureSampleLevel(cube, read, p, 0.0); }\n@group(1) @binding(0) var cube: texture_cube<f32>;\n@group(1) @binding(1) var read: sampler;',
  // (Earth's land, its picture put as WebGL has it, its first row the south pole's: draw/src/map/earth.rs. Round the world east and west, held at the poles.)
  u_map: 'fn look_u_map(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(earth, wraps, p, lod); }\n@group(1) @binding(2) var earth: texture_2d<f32>;\n@group(1) @binding(3) var wraps: sampler;',
};

const camel = (s) => s[0].toUpperCase() + s.slice(1);
const rust = [];
for (const [name, texts, vs, fs] of PROGRAMS) {
  const v = translated(texts[vs], { stage: 'vertex', frame: 'mp' });
  const f = translated(texts[fs], { stage: 'fragment', frame: 'mp' });
  const uniforms = [...v.uniforms, ...f.uniforms.filter((u) => !v.uniforms.some((w) => w.name === u.name))];
  const block = laidOut(`Map${camel(name)}`, uniforms);
  const head = `// Made by rust/tools/today/mapShaders.mjs from today's ${texts === map ? 'glMap.ts' : 'glGalaxy.ts'} (${vs}, ${fs}): not to be changed by hand.\n${block.text}\n@group(0) @binding(0) var<uniform> mp: Map${camel(name)};\n`;
  // (Its textures: those READ has; the rest none, what reads them never asked.)
  const looks = (code) => [...new Set([...code.matchAll(/\b(look\w*?_u_\w+)\(/g)].map((m) => m[1]))].map((n) => READ[n.replace(/^look\w*?_/, '')] ?? `fn ${n}(p: ${n.endsWith('cube') ? 'vec3f' : 'vec2f'}${n.startsWith('look_') ? ', lod: f32' : ''}) -> vec4f { return vec4f(0.0); }`).join('\n');
  const between = v.outputs.filter((o) => o.written);
  const shared = `struct Between {\n  @builtin(position) at: vec4f,\n${between.map((o, k) => `  @location(${k}) ${o.name}: ${wgslType(o.type)},`).join('\n')}\n}\n`;
  const inputs = v.inputs.map((i) => `@location(${i.at}) ${i.name}_in: ${wgslType(i.type)}`).join(', ');
  const corners = `${head}${shared}var<private> gl_Position: vec4f;\n${v.code}\n\n@vertex\nfn corners(${inputs}) -> Between {\n${v.inputs.map((i) => `  ${i.name} = ${i.name}_in;`).join('\n')}\n  main_();\n  // (Depth as WebGL has it, -1 to 1, as ours: 0 to 1.)\n  return Between(vec4f(gl_Position.xy, (gl_Position.z + gl_Position.w) * 0.5, gl_Position.w)${between.map((o) => `, ${o.name}`).join('')});\n}\n`;
  const pixels = `${head}${shared}var<private> gl_FragCoord: vec4f;\n${looks(f.code)}\n${f.code}\n\n@fragment\nfn pixels(b: Between) -> @location(0) vec4f {\n  gl_FragCoord = b.at;\n${f.inputs.map((i) => `  ${i.name} = b.${i.name};`).join('\n')}\n  main_();\n  return o;\n}\n`;
  writeFileSync(join(made, `${name}_corners.wgsl`), corners);
  // (The galaxy's glow is taken over by hand, for its colours, the stars, for their ovals, and the black holes, for the path of their light: draw/shaders/map/glow.wgsl, star.wgsl, hole.wgsl.)
  if (!['glow', 'star', 'hole'].includes(name)) writeFileSync(join(made, `${name}.wgsl`), pixels);
  // (A star's block is with its own text: draw/src/map/mod.rs.)
  if (name !== 'star') rust.push(`/// ${camel(name)}: its block's bytes, each uniform's place (bytes) and how many it holds.\npub const ${name.toUpperCase()}: Block = Block { bytes: ${block.bytes}, rows: &[${block.rows.map((r) => `("${r.name}", ${r.at}, ${r.type in MAT ? MAT[r.type] * MAT[r.type] : sizeOf(r.type)}, ${r.n})`).join(', ')}] };`);
}
writeFileSync(
  join(root, 'draw/src/map/blocks.rs'),
  `//! Where each uniform of today's star map programs lies in its block (made by rust/tools/today/mapShaders.mjs: not to be changed by hand).\n\n/// A program's block: its size, bytes; its uniforms, by name: where each begins, its floats (9: a 3 by 3 matrix, by columns of four), how many\n/// (a list's each begins a four of floats on).\npub struct Block {\n    pub bytes: usize,\n    pub rows: &'static [(&'static str, usize, usize, usize)],\n}\n\n${rust.join('\n')}\n`,
);
console.log(`${PROGRAMS.length} programs written`);
