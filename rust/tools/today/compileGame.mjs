// The game's own eight programs of a view (the land's and the sky's) compiled by its Chromium, their texts changed first so that nothing has kept them:
// all at once, then each alone; then the same again, now kept (docs/WEBGPU_PLAN.md, phase 0: against the Rust program's `--salt` and `--one-by-one`). Each
// is drawn with once and waited for, as a card's driver compiles at the first draw. From rust/:
//   $env:STARGATE_DEV_APP = '<the Dev app>'; node tools/today/compileGame.mjs http://localhost:5191 [1km] [rounds: 2] [--vulkan]
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { openGame, wait } from './game.mjs';

const [at = 'http://localhost:5191', view = '1km', rounds = '2'] = process.argv.slice(2).filter((a) => !a.startsWith('--'));
const dir = resolve(import.meta.dirname, '../../worlds', view);
const { programs } = JSON.parse(readFileSync(join(dir, 'frame.json'), 'utf8'));
let lands = 0;
const all = Object.entries(programs).map(([id, kind]) => ({ name: kind === 'land' ? ['near', 'far'][lands++] : kind, v: readFileSync(join(dir, `program${id}.vert`), 'utf8'), f: readFileSync(join(dir, `program${id}.frag`), 'utf8') }));
const game = await openGame({ at, who: 'Rust trial, timing', inject: false, flags: process.argv.slice(2).filter((a) => a === '--vulkan') });

/** Run in the page. */
async function compiled(all, salt, atOnce) {
  const gl = document.createElement('canvas').getContext('webgl2', { powerPreference: 'high-performance' });
  gl.getExtension('EXT_color_buffer_float');
  const done = gl.getExtension('KHR_parallel_shader_compile');
  const draw = (p, name) => {
    gl.useProgram(p);
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORM_BLOCKS); i++) {
      const b = gl.createBuffer();
      gl.uniformBlockBinding(p, i, i);
      gl.bindBuffer(gl.UNIFORM_BUFFER, b);
      gl.bufferData(gl.UNIFORM_BUFFER, 65536, gl.STATIC_DRAW);
      gl.bindBufferBase(gl.UNIFORM_BUFFER, i, b);
    }
    // (Each texture of its own kind on a unit of its own.)
    let unit = 0;
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) {
      const u = gl.getActiveUniform(p, i);
      if ([0x8b5e, 0x8b60, 0x8b62, 0x8dc1, 0x8dd2, 0x8dd7].includes(u.type)) gl.uniform1i(gl.getUniformLocation(p, u.name), unit++);
    }
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    const to = { pack: [gl.RGBA32UI, gl.RGBA32UI, gl.RGBA32UI, gl.RGBA32UI, gl.R32UI], relief: [gl.R32UI] }[name] ?? [gl.RGBA8];
    to.forEach((format, k) => {
      const t = gl.createTexture();
      gl.activeTexture(gl.TEXTURE31);
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, format, 16, 16);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + k, gl.TEXTURE_2D, t, 0);
    });
    gl.drawBuffers(to.map((_, k) => gl.COLOR_ATTACHMENT0 + k));
    gl.viewport(0, 0, 16, 16);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const e = gl.getError();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.finish();
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    return e;
  };
  const begin = ({ v, f }) => {
    const p = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) {
      const s = gl.createShader(type);
      gl.shaderSource(s, text);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    return p;
  };
  const ready = async (p) => {
    while (done && !gl.getProgramParameter(p, done.COMPLETION_STATUS_KHR)) await new Promise((r) => setTimeout(r, 4));
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? 'not linked');
  };
  const n = (salt % 1_000_000) + 7;
  const texts = all.map(({ name, v, f }) => ({ name, v, f: f.replace(/(\n\s*)(o = vec4\([^;]*\);)(\s*\}\s*)$/, (_, a, b, c) => `${a}${b} o.r += ${(n * 1e-12).toFixed(12)};${c}`).replace('void fromG() {', `void fromG() { if (gl_FragCoord.x < -${n}.0) return;`).replace('float wAt(ivec2 p) {', `float wAt(ivec2 p) { if (p.x == -${n}) return 0.5;`).replace('vec4 slopesAt(int slot, vec2 t) {', `vec4 slopesAt(int slot, vec2 t) { if (t.x < -${n}.0) return vec4(0.0);`) }));
  const same = texts.filter((t, k) => t.f === all[k].f).map((t) => t.name);
  const from = performance.now();
  const each = {};
  const errors = [];
  let linked = 0;
  if (atOnce) {
    const programs = texts.map(begin);
    for (const p of programs) await ready(p);
    linked = performance.now() - from;
    programs.forEach((p, k) => { const e = draw(p, texts[k].name); if (e) errors.push(`${texts[k].name} 0x${e.toString(16)}`); });
  } else
    for (const t of texts) {
      const t0 = performance.now();
      const p = begin(t);
      await ready(p);
      const e = draw(p, t.name);
      if (e) errors.push(`${t.name} 0x${e.toString(16)}`);
      each[t.name] = Math.round(performance.now() - t0);
    }
  return { all: Math.round(performance.now() - from), linked: Math.round(linked), each, errors, same };
}

try {
  for (let round = 0; round < Number(rounds); round++) {
    const salt = Math.floor(Math.random() * 1e6);
    for (const [atOnce, s] of [[true, salt], [false, salt + 1]])
      for (const what of ['never compiled before', 'again, kept']) {
        await game.send('Page.navigate', { url: `${at}/robots.txt?${Math.random()}` });
        await wait(1500);
        console.log(`${atOnce ? 'all at once' : 'one by one'}, ${what}: ${JSON.stringify(await game.evaluate(`(${compiled})(${JSON.stringify(all)}, ${s}, ${atOnce})`))}`);
      }
  }
} finally {
  await game.close();
}
