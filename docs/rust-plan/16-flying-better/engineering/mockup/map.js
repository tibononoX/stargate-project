// The engineering screen's map (a mockup, 08-engineering.md): a ship's own model seen straight from above, its nose to the right, cut open at a man's shoulders: what looks down (its ceilings,
// the wall's upper parts) is left out, so that nothing before hides what is behind. First where each point of it is and how it is turned, then drawn as light from that: its edges as lines, its faces
// faint, as bright as its lamps light them.
(() => {
  'use strict';
  const HIGH = 17, SHOW = `#version 300 es
precision highp float; precision highp int;
uniform sampler2D uAt, uWay, uHull; uniform vec2 uPx; uniform vec3 uLine, uPick, uOpen, uWrong; uniform vec4 uLamp[16], uTint[16]; uniform vec4 uWall; uniform float uForm, uWhole, uPower; uniform vec4 uSpan; uniform vec3 uDoors[2]; uniform vec4 uHead, uFrame; uniform vec3 uHeadLit;
in vec2 vUv; out vec4 o;
vec4 at(vec2 d) { return texture(uAt, vUv + d * uPx); }
void main() {
  vec4 a = at(vec2(0.0)), w = texture(uWay, vUv); float id = floor(a.w + 0.5);
  // Its hull's outline, from its shade.
  float h = 0.0, hin = texture(uHull, vUv).r; for (int i = 0; i < 8; i++) { float t = float(i) * 0.7854; h += texture(uHull, vUv + vec2(cos(t), sin(t)) * uPx * 2.0).r; } h = h / 8.0; float rim = smoothstep(0.02, 0.3, h) * (1.0 - smoothstep(0.7, 0.98, h));
  // Its edges: where what is beside it is higher or lower, or turned another way.
  float edge = 0.0, soft_ = 0.0; vec2 to[4] = vec2[4](vec2(1, 0), vec2(0, 1), vec2(1, 1), vec2(1, -1));
  for (int i = 0; i < 4; i++) { vec4 p = at(to[i]), q = at(-to[i]); vec3 n = texture(uWay, vUv + to[i] * uPx).xyz, m = texture(uWay, vUv - to[i] * uPx).xyz;
    float gap = abs(p.y + q.y - 2.0 * a.y), turn = 1.0 - dot(n, m); if ((p.w > 0.5) != (q.w > 0.5)) gap = 1.0; if (p.w < 0.5 && q.w < 0.5) turn = 0.0;
    edge = max(edge, smoothstep(0.05, 0.22, gap)); soft_ = max(soft_, smoothstep(0.12, 0.7, turn)); }
  vec3 col = mix(uLine, uPick, uWhole) * rim * mix(0.22, 0.75, uWhole) + uLine * 0.04 * hin; float cover = 0.35 * hin + 0.2 * rim;
  if (id > 0.5 || edge > 0.01) {
    vec3 n = normalize(w.xyz + vec3(0.0, 1e-4, 0.0)); float lum = w.w, high = clamp(a.y / 1.4, 0.0, 1.0);
    vec3 e = vec3(0.0); float s = 0.0;
    for (int i = 0; i < 16; i++) { float k = uLamp[i].w; if (k <= 0.0) continue; vec3 l = uLamp[i].xyz, d = l - a.xyz;
      // (Each room's own light, and what goes through its door.)
      if ((l.z - uWall.x) * (a.z - uWall.x) < 0.0) { float x = mix(l.x, a.x, (uWall.x - l.z) / (a.z - l.z)); k *= (1.0 - smoothstep(uWall.y * uWall.z - 0.06, uWall.y * uWall.z + 0.02, abs(x))) * step(0.02, uWall.z); }
      float far = dot(d, d), g = k * (0.3 + 0.7 * max(0.0, dot(normalize(d), n))) / (uTint[i].w + abs(uTint[i].w) * 0.0 + far * 1.0 ); e += uTint[i].rgb * g; s += g; }
    float lit = 1.0 - exp(-2.2 * s); vec3 tone = s > 1e-4 ? e / s : vec3(0.0);
    float face = 0.35 + 0.65 * max(0.0, dot(n, normalize(vec3(0.45, 0.8, -0.35))));
    float fill = id > 0.5 ? (0.055 + 0.075 * high) * face + 0.06 * lum * face : 0.0;
    vec3 body = uLine * fill + mix(uLine, tone, 0.82) * lit * (id > 0.5 ? (0.30 + 0.70 * lum) * (0.45 + 0.55 * face) : 0.0);
    float line = max(0.95 * edge, 0.42 * soft_); vec3 stroke = mix(uLine, mix(uLine, tone, 0.45), lit) * line * (0.55 + 0.55 * lit) * uPower;
    if (id > 1.5) { vec3 door = uDoors[int(id) - 2]; vec3 c = door.x > 0.5 ? uWrong : mix(vec3(0.9), uOpen, door.y); body = body * 0.35 + c * (0.07 + 0.10 * door.z + 0.10 * face); stroke = c * line * (0.8 + 0.4 * door.z); }
    col = max(col * (id > 0.5 ? 0.0 : 1.0), body + stroke); cover = max(cover, id > 0.5 ? 0.82 : 0.6 * line);
  }
  // Its headlight, a strip in its nose: what it throws, by the game's own beam (HEADLAMP: its core 8 degrees either way, its spill 30, a quarter as bright).
  { vec2 here = uFrame.xy + (vUv * 2.0 - 1.0) * uFrame.zw; float out_ = here.x - uHead.x; if (uHead.z > 0.0 && out_ > 0.0) { float turn = degrees(atan(max(0.0, abs(here.y) - uHead.y), out_ + 0.05)), soft2 = smoothstep(0.0, 0.10, uHead.y - abs(here.y) + 0.10 + out_ * 0.6);
    float beam = (0.62 * exp(-pow(turn / 8.0, 2.0)) + 0.34 * exp(-pow(turn / 22.0, 2.0))) * soft2 * exp(-out_ * 0.55) * (1.0 - smoothstep(0.55, 1.0, out_ / (uFrame.x + uFrame.z - uHead.x))) * uHead.z; col += uHeadLit * beam; cover = max(cover, 0.5 * beam); } }
  // (It forms from its tail to its nose, a bright line where it has come to.)
  float z = mix(uSpan.x, uSpan.y, vUv.x), come = mix(uSpan.x - 0.4, uSpan.y + 0.4, uForm), there = 1.0 - smoothstep(come - 0.35, come + 0.05, z); float front = uForm < 0.999 ? exp(-abs(z - come) * 9.0) * cover : 0.0;
  o = vec4(col * there + uLine * front * 0.8, cover * there);
}`;
  const MADE = `#version 300 es
precision highp float; layout(location = 0) in vec3 aP; layout(location = 1) in vec3 aQ; layout(location = 2) in vec3 aN; layout(location = 3) in float aMat; layout(location = 4) in vec3 aC;
uniform vec4 uSee; uniform float uFloor, uBy, uTall; out vec3 vP, vN, vC; out float vM;
void main() { vP = mix(aP, aQ, uBy) * 32.767 - vec3(0.0, uFloor, 0.0); vN = aN; vC = aC; vM = aMat; float w = ${HIGH}.0 - vP.y * uTall; gl_Position = vec4((vP.z - uSee.x) * uSee.z * ${HIGH}.0, (vP.x - uSee.y) * uSee.w * ${HIGH}.0, (w - ${HIGH}.0) * 0.1 * w, w); }`;
  const PUT = `#version 300 es
precision highp float; in vec3 vP, vN, vC; in float vM; uniform float uCut, uId, uWide; layout(location = 0) out vec4 o0; layout(location = 1) out vec4 o1;
void main() { if (vP.y > uCut || (uId < 1.5 && abs(vP.x) > uWide)) discard; o0 = vec4(vP, uId); o1 = vec4(normalize(vN), clamp(dot(vC * vC, vec3(0.3, 0.55, 0.15)) * 1.6, 0.05, 1.0)); }`;
  const canvas = document.createElement('canvas'), gl = canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: true }); gl.getExtension('EXT_color_buffer_float');
  const program = (v, f) => { const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); gl.attachShader(p, x); } gl.linkProgram(p); return { p, u: (n) => gl.getUniformLocation(p, n) }; };
  const put = program(MADE, PUT), ALL = '#version 300 es\nout vec2 vUv; void main() { vUv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0; gl_Position = vec4(vUv * 2.0 - 1.0, 0.0, 1.0); }', show = program(ALL, SHOW), none = gl.createVertexArray();
  // Its model (rooms.js): a corner's place in mm, its way, its stuff, its colour.
  const parts = {}; const ready = new Response(new Blob([Uint8Array.from(atob(ROOMS.data), (c) => c.charCodeAt(0))]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer().then((b) => { const buffer = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, buffer); gl.bufferData(gl.ARRAY_BUFFER, b, gl.STATIC_DRAW);
    const from = {}; for (const [ship, name, first, count] of ROOMS.list) { const l = (from[`${ship} ${name}`] ??= []); l.push([first, count]); }
    const vao = (first, second) => { const a = gl.createVertexArray(); gl.bindVertexArray(a); for (const [k, n, type, norm, off] of [[0, 3, gl.SHORT, true, first * 16], [1, 3, gl.SHORT, true, second * 16], [2, 3, gl.BYTE, true, first * 16 + 6], [3, 1, gl.UNSIGNED_BYTE, false, first * 16 + 9], [4, 3, gl.UNSIGNED_BYTE, true, first * 16 + 10]]) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, n, type, norm, 16, off); } return a; };
    for (const [k, l] of Object.entries(from)) { const next = from[k.replace(/\d$/, (d) => Number(d) + 1)]; parts[k] = l.map(([first, count], i) => ({ vao: vao(first, next && /\d$/.test(k) ? next[i][0] : first), count })); } });
  let size = [0, 0], textures = null;
  const sized = (w, h) => { if (size[0] === w && size[1] === h) return; size = [w, h]; canvas.width = w; canvas.height = h; const t = (f, i, type) => { const x = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, x); gl.texImage2D(gl.TEXTURE_2D, 0, f, w * 2, h * 2, 0, i, type, null); for (const q of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, q, gl.NEAREST); for (const q of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, q, gl.CLAMP_TO_EDGE); return x; };
    if (textures) for (const x of textures.all) gl.deleteTexture(x); const at = t(gl.RGBA32F, gl.RGBA, gl.FLOAT), way = t(gl.RGBA16F, gl.RGBA, gl.HALF_FLOAT), hull = t(gl.R8, gl.RED, gl.UNSIGNED_BYTE), big = t(gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE), deep = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, deep); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w * 2, h * 2);
    const frame = (...c) => { const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); c.forEach((x, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, x, 0)); if (c.length > 1) gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, deep); gl.drawBuffers(c.map((_, i) => gl.COLOR_ATTACHMENT0 + i)); return f; };
    textures = { all: [at, way, hull, big], at, way, hull, big, room: frame(at, way), shade: frame(hull), whole: frame(big) }; };
  // (Drawn twice as fine as it is shown: four of it to a pixel.)
  const half_ = program(ALL, '#version 300 es\nprecision highp float; uniform sampler2D uBig; in vec2 vUv; out vec4 o; void main() { ivec2 p = ivec2(gl_FragCoord.xy) * 2; o = 0.25 * (texelFetch(uBig, p, 0) + texelFetch(uBig, p + ivec2(1, 0), 0) + texelFetch(uBig, p + ivec2(0, 1), 0) + texelFetch(uBig, p + ivec2(1, 1), 0)); }');
  const flat = program(MADE, '#version 300 es\nprecision highp float; in vec3 vP, vN, vC; in float vM; out vec4 o; void main() { o = vec4(1.0); }');
  // One look of it, `w` by `h` px: the metres a side of it has (z0, z1 along; x in its middle); what is set: its lamps, its doors, how much has formed. The canvas it is on.
  window.MAP = (ship, w, h, { mid, metres, form, lamps, doors, colours, whole, power, head }) => {
    sized(w, h); const s = INSIDE[ship], half = [metres / 2, metres / 2 * h / w], see = [mid[0], mid[1], 1 / half[0], 1 / half[1]], use = (q) => { gl.useProgram(q.p); gl.uniform4f(q.u('uSee'), ...see); gl.uniform1f(q.u('uFloor'), s.floor); };
    const draw = (q, k, by, id) => { const n = Math.min(3, Math.floor(by * 4)), name = /^(door|ramp)$/.test(k) ? `${k}${n}` : k; gl.uniform1f(q.u('uBy'), name === k ? 0 : by * 4 - n); if (id != null) gl.uniform1f(q.u('uId'), id); for (const { vao, count } of parts[`${ship} ${name}`] ?? []) { gl.bindVertexArray(vao); gl.drawArrays(gl.TRIANGLES, 0, count); } };
    gl.viewport(0, 0, w * 2, h * 2); gl.disable(gl.BLEND); gl.bindFramebuffer(gl.FRAMEBUFFER, textures.shade); gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); use(flat); gl.uniform1f(flat.u('uTall'), 0); draw(flat, 'hull', 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, textures.room); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); use(put); gl.uniform1f(put.u('uTall'), 1); gl.uniform1f(put.u('uCut'), s.cut); gl.uniform1f(put.u('uWide'), s.wide); gl.enable(gl.CULL_FACE); gl.cullFace(gl.BACK); draw(put, 'rooms', 0, 1); gl.disable(gl.CULL_FACE); draw(put, 'door', doors[0].at, 2); draw(put, 'ramp', doors[1].at, 3);
    gl.disable(gl.DEPTH_TEST); gl.bindFramebuffer(gl.FRAMEBUFFER, textures.whole); gl.clear(gl.COLOR_BUFFER_BIT); gl.useProgram(show.p); gl.bindVertexArray(none); [textures.at, textures.way, textures.hull].forEach((t, i) => { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, t); }); gl.activeTexture(gl.TEXTURE0);
    ['uAt', 'uWay', 'uHull'].forEach((n, i) => gl.uniform1i(show.u(n), i)); gl.uniform2f(show.u('uPx'), 0.5 / w, 0.5 / h); for (const [n, c] of [['uLine', colours.line], ['uPick', colours.pick], ['uOpen', colours.open], ['uWrong', colours.wrong]]) gl.uniform3f(show.u(n), ...c);
    const L = new Float32Array(64), T = new Float32Array(64); lamps.slice(0, 16).forEach((l, i) => { L.set([...l.at, l.on * l.k / l.fall], i * 4); T.set([...l.colour, l.soft / l.fall], i * 4); }); gl.uniform4fv(show.u('uLamp'), L); gl.uniform4fv(show.u('uTint'), T);
    gl.uniform4f(show.u('uWall'), s.wall.z, s.wall.half, doors[0].at, 0); gl.uniform1f(show.u('uForm'), form); gl.uniform1f(show.u('uWhole'), whole); gl.uniform4f(show.u('uHead'), s.head.at[2], s.head.half, head, 0); gl.uniform3f(show.u('uHeadLit'), ...colours.lit); gl.uniform4f(show.u('uFrame'), mid[0], mid[1], ...half); gl.uniform1f(show.u('uPower'), power); gl.uniform4f(show.u('uSpan'), mid[0] - half[0], mid[0] + half[0], 0, 0); gl.uniform3fv(show.u('uDoors'), doors.flatMap((d) => [d.asked ? 1 : 0, d.at, d.mine ? 1 : 0])); gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, w, h); gl.clear(gl.COLOR_BUFFER_BIT); gl.useProgram(half_.p); gl.bindTexture(gl.TEXTURE_2D, textures.big); gl.drawArrays(gl.TRIANGLES, 0, 3); return canvas;
  };
  MAP.ready = ready;
  // Where a place is on it, of its width and height.
  MAP.at = ([x, y, z], { mid, metres }, w, h) => { const k = HIGH / (HIGH - y) / metres * w; return [w / 2 + (z - mid[0]) * k, h / 2 - (x - mid[1]) * k, k]; };
})();
