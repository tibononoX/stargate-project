// Put into the game's page before anything else runs (writeOut.mjs): it keeps what WebGL cannot be asked for later (each shader's text, each texture's
// size and kind), and, when asked, writes out one frame: for each draw of the land and the sky, all the card is given for it. It changes nothing of what is
// drawn, but that, while a frame is written out, what is not the land or the sky is left undrawn (`only`), so that both sides draw the same things.
(() => {
  navigator.getGamepads = () => [];
  const G = WebGL2RenderingContext.prototype;
  const was = {};
  const ids = new WeakMap();
  let last = 0;
  const idOf = (o) => (ids.has(o) || ids.set(o, ++last), ids.get(o));
  const texOf = new WeakMap();
  const textOf = new WeakMap();
  const shadersOf = new WeakMap();
  const bindingOf = { 0x0de1: 0x8069, 0x8c1a: 0x8c1d, 0x806f: 0x806a, 0x8513: 0x8514 };
  /** A cube's face is a part of its one texture. */
  const wholeOf = (target) => (target >= 0x8515 && target <= 0x851a ? 0x8513 : target);
  const over = (name, f) => {
    was[name] = G[name];
    G[name] = function (...a) {
      return f.call(this, (...b) => was[name].apply(this, b), ...a);
    };
  };
  const bound = (gl, target) => was.getParameter.call(gl, bindingOf[target]);
  was.getParameter = G.getParameter;
  // (The program that draws the air's picture for the eye (airTable.ts), drawn before the frame that is written out begins: its text alone.)
  let air = null;
  over('shaderSource', function (go, s, text) { textOf.set(s, text); if (text.includes('uniform vec4 u_farAir;') && !text.includes('u_farAirs')) air = text; go(s, text); });
  const programs = [];
  over('attachShader', function (go, p, s) { if (!shadersOf.has(p)) programs.push(new WeakRef(p)); shadersOf.set(p, [...(shadersOf.get(p) ?? []), textOf.get(s)]); go(p, s); });
  over('texStorage2D', function (go, t, levels, format, w, h) { go(t, levels, format, w, h); const b = bound(this, t); if (b) texOf.set(b, { target: t, levels, format, w, h, d: t === 0x8513 ? 6 : 1, fixed: true }); });
  over('texStorage3D', function (go, t, levels, format, w, h, d) { go(t, levels, format, w, h, d); const b = bound(this, t); if (b) texOf.set(b, { target: t, levels, format, w, h, d, fixed: true }); });
  over('texImage2D', function (go, ...a) {
    go(...a);
    const target = wholeOf(a[0]);
    const b = bindingOf[target] && bound(this, target);
    if (!b || a[1] !== 0) return;
    const [w, h] = a.length >= 9 ? [a[3], a[4]] : [a[5].width, a[5].height];
    texOf.set(b, { target, levels: texOf.get(b)?.levels ?? 1, format: a[2], w, h, d: target === 0x8513 ? 6 : 1 });
  });
  over('generateMipmap', function (go, t) { go(t); const b = bindingOf[t] && bound(this, t); const m = b && texOf.get(b); if (m && !m.fixed) m.levels = Math.max(m.levels, 1 + Math.floor(Math.log2(Math.max(m.w, m.h)))); });

  const cap = (globalThis.writeOut = { want: null, only: false, frame: null, programs: () => last, lastLand: 0 });
  /** Which of the land's passes a program is, by what only it has; null: not the land's nor the sky's. */
  const kinds = new WeakMap();
  const kindOfProgram = (p) => {
    if (kinds.has(p)) return kinds.get(p);
    const [v = '', f = ''] = shadersOf.get(p) ?? [];
    const both = `${v}\n${f}`;
    const terrain = v.includes('v_abk') && v.includes('u_lift');
    const full = v.includes('gl_VertexID << 1');
    let k = null;
    if (f.includes('layout(location = 4) out uint gw')) k = 'pack';
    else if (full && f.includes('u_nearGround') && f.includes('bool jump(')) k = 'classify';
    else if (full && f.includes('layout(location = 0) out uint o;') && f.includes('fromG()')) k = 'relief';
    else if (full && f.includes('fromG()')) k = 'colour';
    else if (f.includes('u_onceColor') && f.includes('RING2')) k = 'copy';
    else if (terrain && f.includes('out vec4 o') && both.includes('u_finer')) k = f.includes('finer') && f.includes('u_farAirs') ? 'far?' : 'land';
    // (The aurora laid over the land, from over it: glAurora.ts.)
    if (f.includes('u_toEye')) k = 'over';
    kinds.set(p, k);
    return k;
  };
  cap.kindOf = kindOfProgram;
  /** Whether a program draws the forest's trees (forest.ts): their corners packed (packed.ts `unpacked`), or their pictures and dots by the pool's balls. */
  const trees = new WeakMap();
  const isTree = (p) => {
    if (!trees.has(p)) trees.set(p, /uniform vec4 u_fit;|uniform vec4 u_spheres\[/.test((shadersOf.get(p) ?? []).join('\n')));
    return trees.get(p);
  };
  cap.sky = null;

  const post = (name, data) => fetch(`${cap.want.to}/${encodeURIComponent(name)}`, { method: 'POST', mode: 'no-cors', body: data });
  const pending = [];
  const put = (name, data) => void pending.push([name, data]);

  /** A texture's numbers, level by level, read by a framebuffer (a depth's by a program of a line, into a picture of floats). */
  const depthRead = { p: null };
  const FORMATS = {
    0x8058: [0x1908, 0x1401, Uint8Array, 4], 0x8c43: [0x1908, 0x1401, Uint8Array, 4], 0x8814: [0x1908, 0x1406, Float32Array, 4], 0x881a: [0x1908, 0x1406, Float32Array, 4],
    0x8229: [0x1903, 0x1401, Uint8Array, 1], 0x822b: [0x8227, 0x1401, Uint8Array, 2], 0x822e: [0x1903, 0x1406, Float32Array, 1], 0x822d: [0x1903, 0x1406, Float32Array, 1],
    0x8230: [0x8227, 0x1406, Float32Array, 2], 0x822f: [0x8227, 0x1406, Float32Array, 2],
    0x8d70: [0x8d99, 0x1405, Uint32Array, 4], 0x823c: [0x8d99, 0x1405, Uint32Array, 4, 2], 0x8236: [0x8d99, 0x1405, Uint32Array, 4, 1], 0x8d76: [0x8d99, 0x1405, Uint32Array, 4],
    0x8d7c: [0x8d99, 0x1405, Uint32Array, 4], 0x8232: [0x8d99, 0x1405, Uint32Array, 4, 1], 0x8234: [0x8d99, 0x1405, Uint32Array, 4, 1], 0x823a: [0x8d99, 0x1405, Uint32Array, 4, 2],
    0x8d82: [0x8d99, 0x1404, Int32Array, 4], 0x8235: [0x8d99, 0x1404, Int32Array, 4, 1], 0x8c3a: [0x1908, 0x1406, Float32Array, 4], 0x1908: [0x1908, 0x1401, Uint8Array, 4], 0x8059: [0x1908, 0x1401, Uint8Array, 4],
  };
  const DEPTHS = new Set([0x81a5, 0x81a6, 0x8cac, 0x88f0, 0x8cad]);
  const readTexture = (gl, tex) => {
    const m = texOf.get(tex);
    if (!m) return { error: 'unknown texture' };
    const read = was.getParameter.call(gl, 0x8caa);
    const draw = was.getParameter.call(gl, 0x8ca6);
    const pack = was.getParameter.call(gl, 0x88ed);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
    const fbo = gl.createFramebuffer();
    const out = { ...m, files: [] };
    const each = m.target === gl.TEXTURE_2D ? 1 : m.d;
    if (DEPTHS.has(m.format)) {
      out.depth = true;
      out.files.push(depthOf(gl, tex, m));
    } else {
      const how = FORMATS[m.format];
      if (!how) out.error = `format 0x${m.format.toString(16)}`;
      else
        for (let level = 0; level < m.levels; level++) {
          const [w, h] = [Math.max(1, m.w >> level), Math.max(1, m.h >> level)];
          const all = new how[2](w * h * how[3] * each);
          gl.bindFramebuffer(gl.READ_FRAMEBUFFER, fbo);
          for (let layer = 0; layer < each; layer++) {
            if (m.target === gl.TEXTURE_2D) gl.framebufferTexture2D(gl.READ_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, level);
            else if (m.target === 0x8513) gl.framebufferTexture2D(gl.READ_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, 0x8515 + layer, tex, level);
            else gl.framebufferTextureLayer(gl.READ_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, tex, level, layer);
            const s = gl.checkFramebufferStatus(gl.READ_FRAMEBUFFER);
            if (s !== gl.FRAMEBUFFER_COMPLETE) { out.error = `level ${level}: not readable (0x${s.toString(16)})`; break; }
            gl.readBuffer(gl.COLOR_ATTACHMENT0);
            gl.readPixels(0, 0, w, h, how[0], how[1], all.subarray(layer * w * h * how[3]));
            const e = gl.getError();
            if (e) { out.error = `read: 0x${e.toString(16)}`; break; }
          }
          if (out.error) break;
          const name = `tex${idOf(tex)}.${level}.bin`;
          const kept = how[4] ?? how[3];
          put(name, kept === how[3] ? all : all.filter((_, i) => i % how[3] < kept));
          out.files.push(name);
          out.kind = how[2] === Uint8Array ? 'u8' : how[2] === Float32Array ? 'f32' : how[2] === Uint32Array ? 'u32' : 'i32';
          out.channels = kept;
        }
    }
    gl.deleteFramebuffer(fbo);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, read);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, draw);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, pack);
    return out;
  };
  const depthOf = (gl, tex, m) => {
    const keep = { p: gl.getParameter(gl.CURRENT_PROGRAM), vao: gl.getParameter(gl.VERTEX_ARRAY_BINDING), unit: gl.getParameter(gl.ACTIVE_TEXTURE), view: gl.getParameter(gl.VIEWPORT), on: [gl.DEPTH_TEST, gl.BLEND, gl.STENCIL_TEST, gl.SCISSOR_TEST, gl.CULL_FACE].map((k) => [k, gl.isEnabled(k)]), mask: gl.getParameter(gl.COLOR_WRITEMASK) };
    if (!depthRead.p) {
      const p = gl.createProgram();
      for (const [type, text] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main() { gl_Position = vec4(vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0, 0.0, 1.0); }'], [gl.FRAGMENT_SHADER, '#version 300 es\nprecision highp float;\nuniform highp sampler2D t;\nout vec4 o;\nvoid main() { o = vec4(texelFetch(t, ivec2(gl_FragCoord.xy), 0).r); }']]) {
        const s = gl.createShader(type);
        was.shaderSource.call(gl, s, text);
        gl.compileShader(s);
        was.attachShader.call(gl, p, s);
      }
      gl.linkProgram(p);
      depthRead.p = p;
      depthRead.vao = gl.createVertexArray();
      depthRead.sampler = gl.createSampler();
      gl.samplerParameteri(depthRead.sampler, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.samplerParameteri(depthRead.sampler, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    }
    const into = gl.createTexture();
    gl.activeTexture(gl.TEXTURE31);
    const had = gl.getParameter(gl.TEXTURE_BINDING_2D);
    const hadSampler = gl.getParameter(gl.SAMPLER_BINDING);
    gl.bindTexture(gl.TEXTURE_2D, into);
    was.texStorage2D.call(gl, gl.TEXTURE_2D, 1, gl.R32F, m.w, m.h);
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, into, 0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.bindSampler(31, depthRead.sampler);
    for (const [k] of keep.on) gl.disable(k);
    gl.colorMask(true, true, true, true);
    gl.viewport(0, 0, m.w, m.h);
    gl.useProgram(depthRead.p);
    gl.uniform1i(gl.getUniformLocation(depthRead.p, 't'), 31);
    gl.bindVertexArray(depthRead.vao);
    was.drawArrays.call(gl, gl.TRIANGLES, 0, 3);
    const all = new Float32Array(m.w * m.h);
    gl.readPixels(0, 0, m.w, m.h, gl.RED, gl.FLOAT, all);
    gl.bindTexture(gl.TEXTURE_2D, had);
    gl.bindSampler(31, hadSampler);
    gl.activeTexture(keep.unit);
    gl.deleteTexture(into);
    gl.deleteFramebuffer(fbo);
    for (const [k, v] of keep.on) if (v) gl.enable(k);
    gl.colorMask(...keep.mask);
    gl.viewport(...keep.view);
    gl.useProgram(keep.p);
    gl.bindVertexArray(keep.vao);
    const name = `tex${idOf(tex)}.0.bin`;
    put(name, all);
    return name;
  };
  const readBuffer = (gl, target, b) => {
    const size = gl.getBufferParameter(target, gl.BUFFER_SIZE);
    const all = new Uint8Array(size);
    gl.getBufferSubData(target, 0, all);
    const name = `buf${idOf(b)}.${++cap.frame.reads}.bin`;
    put(name, all);
    return name;
  };
  const SAMPLERS = new Set([0x8b5e, 0x8b5f, 0x8b60, 0x8b62, 0x8dc1, 0x8dc4, 0x8dca, 0x8dcb, 0x8dcc, 0x8dcf, 0x8dd2, 0x8dd3, 0x8dd4, 0x8dd7]);
  /** All one draw is given. */
  const told = (gl, kind, call) => {
    const f = cap.frame;
    const p = was.getParameter.call(gl, gl.CURRENT_PROGRAM);
    const d = { kind, program: idOf(p), call, uniforms: {}, textures: {}, blocks: {}, attributes: [] };
    if (!f.programs[d.program]) {
      f.programs[d.program] = kind;
      const [v, fr] = shadersOf.get(p) ?? [];
      put(`program${d.program}.vert`, v);
      put(`program${d.program}.frag`, fr);
    }
    const unit = gl.getParameter(gl.ACTIVE_TEXTURE);
    const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < n; i++) {
      const a = gl.getActiveUniform(p, i);
      const at = gl.getUniformLocation(p, a.name);
      if (!at) continue;
      if (SAMPLERS.has(a.type)) {
        const u = gl.getUniform(p, at);
        const target = { 0x8dc1: 0x8c1a, 0x8dcf: 0x8c1a, 0x8dd7: 0x8c1a, 0x8dc4: 0x8c1a, 0x8b5f: 0x806f, 0x8b60: 0x8513, 0x8dc5: 0x8513, 0x8dd4: 0x8513, 0x8dcc: 0x8513 }[a.type] ?? gl.TEXTURE_2D;
        gl.activeTexture(gl.TEXTURE0 + u);
        const tex = was.getParameter.call(gl, bindingOf[target]);
        const sampler = gl.getParameter(gl.SAMPLER_BINDING);
        d.textures[a.name] = { unit: u, type: a.type, tex: tex ? idOf(tex) : 0, ...(tex ? Object.fromEntries([['min', gl.TEXTURE_MIN_FILTER], ['mag', gl.TEXTURE_MAG_FILTER], ['s', gl.TEXTURE_WRAP_S], ['t', gl.TEXTURE_WRAP_T], ['compare', gl.TEXTURE_COMPARE_MODE], ['aniso', 0x84fe]].map(([k, v]) => [k, sampler && v !== 0x84fe ? gl.getSamplerParameter(sampler, v) : gl.getTexParameter(target, v)])) : {}) };
        // (What a pass of this very frame writes is not read: the Rust program makes it itself.)
        if (tex && !f.textures[idOf(tex)] && !/^u_(once|g$|w$)/.test(a.name)) f.textures[idOf(tex)] = readTexture(gl, tex);
      } else {
        const v = [];
        if (a.size > 1) for (let k = 0; k < a.size; k++) v.push(...[].concat(...[gl.getUniform(p, gl.getUniformLocation(p, a.name.replace('[0]', `[${k}]`)))].map((x) => (x?.length ? [...x] : [x]))));
        else { const x = gl.getUniform(p, at); v.push(...(x?.length ? x : [x])); }
        d.uniforms[a.name.replace('[0]', '')] = { type: a.type, size: a.size, v: v.map(Number) };
      }
    }
    gl.activeTexture(unit);
    const blocks = gl.getProgramParameter(p, gl.ACTIVE_UNIFORM_BLOCKS);
    for (let i = 0; i < blocks; i++) {
      const name = gl.getActiveUniformBlockName(p, i);
      const at = gl.getActiveUniformBlockParameter(p, i, gl.UNIFORM_BLOCK_BINDING);
      const b = gl.getIndexedParameter(gl.UNIFORM_BUFFER_BINDING, at);
      if (!b) continue;
      const had = gl.getParameter(gl.UNIFORM_BUFFER_BINDING);
      gl.bindBuffer(gl.UNIFORM_BUFFER, b);
      d.blocks[name] = { file: (f.buffers[`u${idOf(b)}`] ??= readBuffer(gl, gl.UNIFORM_BUFFER, b)), members: [] };
      gl.bindBuffer(gl.UNIFORM_BUFFER, had);
      const which = gl.getActiveUniformBlockParameter(p, i, gl.UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES);
      const offsets = gl.getActiveUniforms(p, which, gl.UNIFORM_OFFSET);
      [...which].forEach((u, k) => { const a = gl.getActiveUniform(p, u); d.blocks[name].members.push([a.name, a.type, a.size, offsets[k]]); });
    }
    if (call.elements || call.instanced) {
      const e = gl.getParameter(gl.ELEMENT_ARRAY_BUFFER_BINDING);
      if (e) d.index = f.buffers[`e${idOf(e)}`] ??= readBuffer(gl, gl.ELEMENT_ARRAY_BUFFER, e);
      const had = gl.getParameter(gl.ARRAY_BUFFER_BINDING);
      const attributes = gl.getProgramParameter(p, gl.ACTIVE_ATTRIBUTES);
      for (let i = 0; i < attributes; i++) {
        const a = gl.getActiveAttrib(p, i);
        const at = gl.getAttribLocation(p, a.name);
        if (at < 0) continue;
        const b = gl.getVertexAttrib(at, gl.VERTEX_ATTRIB_ARRAY_BUFFER_BINDING);
        gl.bindBuffer(gl.ARRAY_BUFFER, b);
        // (The pieces' list is written again between draws: read at each.)
        d.attributes.push({ name: a.name, at, type: a.type, size: gl.getVertexAttrib(at, gl.VERTEX_ATTRIB_ARRAY_SIZE), of: gl.getVertexAttrib(at, gl.VERTEX_ATTRIB_ARRAY_TYPE), stride: gl.getVertexAttrib(at, gl.VERTEX_ATTRIB_ARRAY_STRIDE), offset: gl.getVertexAttribOffset(at, gl.VERTEX_ATTRIB_ARRAY_POINTER), divisor: gl.getVertexAttrib(at, gl.VERTEX_ATTRIB_ARRAY_DIVISOR), integer: gl.getVertexAttrib(at, gl.VERTEX_ATTRIB_ARRAY_INTEGER), file: b ? (d[`read${idOf(b)}`] ??= readBuffer(gl, gl.ARRAY_BUFFER, b)) : null });
      }
      for (const k of Object.keys(d)) if (/^read\d/.test(k)) delete d[k];
      gl.bindBuffer(gl.ARRAY_BUFFER, had);
    }
    d.state = { viewport: [...gl.getParameter(gl.VIEWPORT)], range: [...gl.getParameter(gl.DEPTH_RANGE)], depth: gl.isEnabled(gl.DEPTH_TEST), func: gl.getParameter(gl.DEPTH_FUNC), mask: gl.getParameter(gl.DEPTH_WRITEMASK), cull: gl.isEnabled(gl.CULL_FACE), blend: gl.isEnabled(gl.BLEND), stencil: gl.isEnabled(gl.STENCIL_TEST) ? [gl.getParameter(gl.STENCIL_FUNC), gl.getParameter(gl.STENCIL_REF)] : null, offset: gl.isEnabled(gl.POLYGON_OFFSET_FILL) ? [gl.getParameter(gl.POLYGON_OFFSET_FACTOR), gl.getParameter(gl.POLYGON_OFFSET_UNITS)] : null, fbo: !!was.getParameter.call(gl, gl.DRAW_FRAMEBUFFER_BINDING) };
    f.draws.push(d);
  };
  const isSky = (gl, p) => {
    // (The sky: one triangle or a square over the window, into the canvas, its depth LEQUAL, reading the way from the eye.)
    const [, f = ''] = shadersOf.get(p) ?? [];
    return !was.getParameter.call(gl, 0x8ca6) && f.includes('u_way') || (shadersOf.get(p)?.[0] ?? '').includes('u_way');
  };
  /** A program's numbers as they are: the aurora's, drawn before the frame begins. */
  const numbers = (gl, p) => {
    const out = {};
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) {
      const { name } = gl.getActiveUniform(p, i);
      const x = gl.getUniform(p, gl.getUniformLocation(p, name));
      out[name] = x?.length ? [...x] : [x];
    }
    return out;
  };
  const onDraw = (name) =>
    over(name, function (go, ...a) {
      if (!cap.only && !cap.frame) return go(...a);
      const p = was.getParameter.call(this, this.CURRENT_PROGRAM);
      if ((shadersOf.get(p)?.[1] ?? '').includes('uniform vec4 u_oval')) cap.aurora = numbers(this, p);
      const kind = p === depthRead.p ? null : kindOfProgram(p) ?? (isSky(this, p) ? 'sky' : null);
      const inView = !was.getParameter.call(this, this.DRAW_FRAMEBUFFER_BINDING);
      if (cap.only && inView && !kind && !(cap.with === 'trees' && isTree(p))) return;
      if (cap.frame && kind) told(this, kind, { name, args: a, elements: name.includes('Elements'), instanced: name.includes('Instanced') });
      go(...a);
    });
  for (const n of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced']) onDraw(n);

  /** A picture of the canvas as it stands (read at the end of a beat, before the page shows it), its rows from the bottom. */
  const picture = (gl, name) => {
    const [w, h] = [gl.drawingBufferWidth, gl.drawingBufferHeight];
    const all = new Uint8Array(w * h * 4);
    const read = was.getParameter.call(gl, 0x8caa);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    const pack = was.getParameter.call(gl, 0x88ed);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, all);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, pack);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, read);
    put(name, all);
    return [w, h];
  };
  // The frame's end: the clean beat after the page's own callback. The renderer clears its canvas at its first draw of a beat: a frame runs from one such clear to the next.
  over('clear', function (go, bits) {
    const gl = this;
    const main = !was.getParameter.call(gl, gl.DRAW_FRAMEBUFFER_BINDING) && bits & gl.COLOR_BUFFER_BIT && gl.drawingBufferWidth > 400;
    if (main && cap.shoot && !cap.arm) {
      const name = cap.shoot;
      cap.shoot = null;
      queueMicrotask(() => {
        picture(gl, name);
        cap.only = false;
        cap.with = null;
        (async () => {
          for (const [n, d] of pending.splice(0)) await post(n, d);
          cap.done = true;
        })();
      });
    }
    if (main && cap.arm) {
      cap.arm = false;
      cap.frame = { draws: [], programs: {}, textures: {}, buffers: {}, reads: 0 };
      queueMicrotask(() => {
        // (After the page's beat, its canvas still whole.)
        const f = cap.frame;
        cap.frame = null;
        f.size = picture(gl, 'picture.rgba');
        f.url = location.href;
        f.aurora = cap.aurora ?? null;
        put('frame.json', JSON.stringify(f));
        if (air) put('air.frag', air);
        cap.only = false;
        (async () => {
          for (const [n, d] of pending.splice(0)) await post(n, d);
          cap.done = true;
        })();
      });
    }
    go(bits);
  });
  /** The canvas alone, as the next beat leaves it, written as `name`: the land and the sky, and with them (`with_`: 'trees') the forest's trees; 'all': everything the game draws. */
  cap.shot = (to, name, with_) => {
    cap.want = { to };
    cap.done = false;
    cap.only = with_ !== 'all';
    cap.with = with_;
    cap.shoot = name;
  };
  /** The forest's programs' texts, each by what it draws: `forest-<which>.vert` and `.frag` (forest.ts: its trees in full, their pictures, their dots, those for the shadows, what makes the pictures). */
  cap.forest = async (to) => {
    cap.want = { to };
    const told = [];
    for (const ref of programs) {
      const [v = '', f = ''] = shadersOf.get(ref.deref()) ?? [];
      const depth = !f.includes('u_direct');
      const which = v.includes('gl_PointSize') && v.includes('u_spheres[') ? 'dot' : v.includes('v_squash') ? `impostor${depth ? '-depth' : ''}` : v.includes('uniform vec4 u_fit;') ? (v.includes('a_how2') ? `mesh${depth ? '-depth' : ''}` : 'baker') : v.includes('v_frame') && f.includes('u_surfaces') ? 'grouper' : null;
      if (!which || told.includes(which)) continue;
      told.push(which);
      await post(`forest-${which}.vert`, v);
      await post(`forest-${which}.frag`, f);
    }
    return told;
  };
  /** The programs' texts of what lies among the trees and of the grass, each by what it draws: `things-<which>.vert` and `.frag` (glThings.ts, glTrial.ts: a
   *  thing's model and its speck, what paints its pictures, a plant's model and its picture's, the grass's tufts, blades and cards; `-depth`: into the sun's maps). */
  cap.things = async (to) => {
    cap.want = { to };
    const told = [];
    for (const ref of programs) {
      const [v = '', f = ''] = shadersOf.get(ref.deref()) ?? [];
      const depth = f.includes('u_direct') ? '' : '-depth';
      const which = v.includes('in uvec4 a_thing;') ? 'speck'
        : (v + f).includes('uniform ivec2 u_pair;') ? 'painter'
        : (v + f).includes('uniform vec3 u_meanLeaf;') ? 'plant-picture'
        : v.includes('in vec3 a_mat;') && v.includes('in vec4 a_own;') ? `plant${depth}`
        : v.includes('in vec3 a_color;') && v.includes('in vec4 a_own;') ? `model${depth}`
        : v.includes('in vec4 a_tuft;') && v.includes('a_toGrid') ? 'tufts'
        : v.includes('in vec4 a_blade;') ? `blades${depth}`
        : v.includes('in vec2 a_corner;') && v.includes('a_tuftRoot') ? `cards${depth}`
        : null;
      if (!which || told.includes(which)) continue;
      told.push(which);
      await post(`things-${which}.vert`, v);
      await post(`things-${which}.frag`, f);
    }
    return told;
  };
  /** Every program's texts the page has made so far, by the order they were made: `every-<n>.vert` and `.frag` (programs.mjs tells them apart). */
  cap.every = async (to) => {
    cap.want = { to };
    let n = 0;
    for (const ref of programs) {
      const [v = '', f = ''] = shadersOf.get(ref.deref()) ?? [];
      if (!v && !f) continue;
      await post(`every-${n}.vert`, v);
      await post(`every-${n}.frag`, f);
      n++;
    }
    return n;
  };
  cap.take = (to, only = true) => {
    cap.want = { to };
    cap.done = false;
    cap.only = only;
    cap.arm = true;
  };
})();
