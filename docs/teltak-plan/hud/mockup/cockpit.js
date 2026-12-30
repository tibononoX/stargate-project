// The Tel'tak's cockpit of its HUD's mockup, to look round in: its walls, panes, consoles, seats and grips by the game's own places (rust/forms/src/teltak: room.rs, cockpit.rs,
// console.rs, shape.rs; the pictures' unit, 1.32 m), in plain faces. The HUD stands in it as a thing: a sheet of light at an arm's length before the pilot, thrown from the slit in the
// console's shelf; it keeps its place wherever one looks, is hidden by what stands before it and lights what is near. What marks the way ahead lies on the glass, far out.
(() => {
  'use strict';
  const { W, H } = HAND, { V } = SOLIDS, PX = 863, LOW = -0.01, M = 1 / 1.32, UP = -0.60;
  // Its places (across to port, up, fore): each eye's; where the sheet of light is, and how it bends in to one at its ends.
  const SEAT = [0.47, 5.84], PLACES = { pilot: [-0.34, 0.46, 5.76], other: [0.34, 0.46, 5.76], behind: [-0.16, 0.66, 3.72] }, E0 = PLACES.pilot, AWAY = 0.41;
  // (Seen: right, up, fore, for one who looks fore: port is on the left.)
  const to = ([x, y, z]) => [-x, y, z], add = V.add, mul = V.mul, sub = V.sub, unit = V.unit, cross = V.cross, dot = V.dot, mix = (a, b, t) => add(a, mul(sub(b, a), t));
  const PANE = [[0.074, 0.70, 5.847], [0.078, 0.29, 6.683], [0.533, 0.166, 6.576], [0.82, 0.77, 5.114]];

  // ---------- Its faces: the game's own model of it (shape.js): places, the way out, a colour, what it is of ----------
  const read = (s, Kind) => new Kind(Uint8Array.from(atob(s), (c) => c.charCodeAt(0)).buffer), data = [];
  { const { p, n, c, k, i, big } = window.CABIN, [P, N, C, K, I] = [read(p, Int16Array), read(n, Int8Array), read(c, Uint8Array), read(k, Uint8Array), read(i, big ? Uint32Array : Uint16Array)]; for (const v of I) data.push(-P[v * 3] / 4000, P[v * 3 + 1] / 4000, P[v * 3 + 2] / 4000, -N[v * 3] / 127, N[v * 3 + 1] / 127, N[v * 3 + 2] / 127, C[v * 3] / 255, C[v * 3 + 1] / 255, C[v * 3 + 2] / 255, K[v]); }

  // ---------- The eye: where one is, which way one looks ----------
  const at = { place: 'pilot', e: [...E0] }, axes = () => { const [a, b] = FLOWN.F.look, p = b - LOW, f = [Math.sin(a) * Math.cos(p), Math.sin(p), Math.cos(a) * Math.cos(p)], r = [Math.cos(a), 0, -Math.sin(a)]; return { f, r, u: [f[1] * r[2] - f[2] * r[1], f[2] * r[0] - f[0] * r[2], f[0] * r[1] - f[1] * r[0]] }; };
  // (The head turns about the neck, a hand behind the eyes: what is near slides over what is far.)
  const eyeAt = () => { const { f } = axes(), z = [0, -Math.sin(LOW), Math.cos(LOW)]; return add(to(at.e), mul(sub(f, z), 0.075)); };
  const flat = (q, e = eyeAt(), x = axes()) => { const d = sub(q, e), z = dot(d, x.f); return { z, x: 792 + PX * dot(d, x.r) / z, y: 430 - PX * dot(d, x.u) / z }; };
  // A place of the straight view, on the sheet of light; how much nearer its ends are.
  const X0 = { f: [0, -Math.sin(LOW), Math.cos(LOW)], r: [1, 0, 0], u: [0, Math.cos(LOW), Math.sin(LOW)] }, sheet = (x, y, away) => add(to(E0), mul(add(X0.f, add(mul(X0.r, (x - 792) / PX), mul(X0.u, (430 - y) / PX))), away)), near = (x, bent) => { const d = Math.max(0, Math.abs(x - 792) - 300) / 492; return AWAY * (1 - (0.05 + 0.31 * bent) * d * d * (3 - 2 * d)); };

  const canvas = document.createElement('canvas'), gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: true });
  const program = (v, f) => { const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) { const q = gl.createShader(t); gl.shaderSource(q, '#version 300 es\nprecision highp float;\n' + s); gl.compileShader(q); if (!gl.getShaderParameter(q, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(q)); gl.attachShader(p, q); } gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p)); return { p, u: (n) => gl.getUniformLocation(p, n) }; };
  const SEE = 'uniform vec3 E, R, U, F; vec4 seen(vec3 q) { vec3 d = q - E; float z = dot(d, F); return vec4(dot(d, R) * 863.0 / 792.0, dot(d, U) * 863.0 / 430.5 + z * 0.00116, z * 1.0001 - 0.04, z); }\n';
  const solid = program(SEE + 'layout(location=0) in vec3 p; layout(location=1) in vec3 n; layout(location=2) in vec3 c; layout(location=3) in float m; out vec3 q, N, C; flat out float K; void main() { q = p; N = n; C = c; K = m; gl_Position = seen(p); }', `
    in vec3 q, N, C; flat in float K; out vec4 o; uniform vec3 E, lamp; uniform float day, glow, bent;
    float h(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5); } float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
    // The console's works: panels side by side, each of bars, chevrons or frames, in relief; how high it is there.
    float works(vec2 p) { p *= vec2(11.0, 8.0); vec2 c = floor(p), f = fract(p) - 0.5; float k = h(c + 3.0), e = max(abs(f.x), abs(f.y)), v = k < 0.35 ? abs(fract((f.y + abs(f.x)) * 5.0) - 0.5) * 2.0 : k < 0.7 ? abs(fract(e * 6.0) - 0.5) * 2.0 : abs(fract(f.x * 6.0) - 0.5) * 2.0; return smoothstep(0.25, 0.6, v) * smoothstep(0.5, 0.45, e); }
    void main() {
      vec3 n = normalize(N), v = normalize(E - q), c = C; float shine = 0.15, tight = 12.0;
      if (K > 2.5) { float r = K > 3.2 ? 0.35 + 0.75 * pow(max(dot(n, v), 0.0), 1.5) : 1.0; o = vec4(c * r * (K > 3.2 ? 0.8 : 1.0), 1); return; }
      if (K > 1.5) { vec2 p = vec2(abs(q.x), q.y); float w = works(p), wx = works(p + vec2(0.003, 0)), wy = works(p + vec2(0, 0.003)); n = normalize(n + vec3((w - wx) * sign(q.x), w - wy, 0) * 0.9); c *= 0.42 + 0.4 * w; c *= vec3(0.62, 0.52, 0.42); shine = 0.3; }
      else if (K > 0.5) { float g = noise(q.xy * 9.0 + q.z * 7.0) * 0.6 + noise(q.zy * 31.0 + q.x * 23.0) * 0.4; c *= (0.78 + 0.24 * g) * vec3(0.95, 0.80, 0.62); shine = 0.9; tight = 22.0; }
      else c *= 0.85 + 0.3 * noise(q.xz * 3.0 + q.y * 2.0);
      // The day through its panes; its own low lamps, warm, overhead aft; the sheet of light.
      vec3 l = vec3(0); vec3 d = vec3(0, 0.62, 6.1) - q; float a = length(d); d /= a; vec3 sky = mix(vec3(0.05, 0.07, 0.11), vec3(0.52, 0.58, 0.64), day); l += sky * (max(dot(n, d) * 0.75 + 0.25, 0.0) * 1.7 / (0.5 + a * a) + 0.06); vec3 hs = sky * pow(max(dot(n, normalize(d + v)), 0.0), tight) * shine / (0.6 + a * a);
      d = vec3(0, 0.75, 4.3) - q; a = length(d); d /= a; vec3 warm = vec3(1.0, 0.74, 0.46); l += warm * (max(dot(n, d), 0.0) * 0.62 / (0.4 + a * a) + 0.05); hs += warm * pow(max(dot(n, normalize(d + v)), 0.0), tight) * shine * 0.7 / (0.4 + a * a);
      for (int i = -1; i <= 1; i++) { d = lamp + vec3(0.42 * float(i) * bent, 0.02, 0) - q; a = length(d); d /= a; vec3 r = vec3(1.0, 0.40, 0.20) * glow * (i == 0 ? 0.6 : 0.35 * bent); l += r * abs(dot(n, d)) * 0.10 / (0.03 + a * a); hs += r * pow(abs(dot(n, normalize(d + v))), tight) * shine * 0.10 / (0.05 + a * a); }
      vec3 x = c * l * 1.5 + hs * (K > 0.5 ? c * 1.6 : vec3(0.25)); x = x / (1.0 + 0.35 * x); o = vec4(pow(x, vec3(0.84)), 1); }`);
  const light = program(SEE + 'layout(location=0) in vec3 p; layout(location=1) in vec2 t; out vec2 T; void main() { T = t; gl_Position = seen(p); }', 'in vec2 T; out vec4 o; uniform sampler2D s; uniform float much, beam; void main() { if (beam > 0.0) { float a = pow(1.0 - T.y, 1.6) * smoothstep(0.0, 0.12, T.x) * smoothstep(1.0, 0.88, T.x) * beam; o = vec4(vec3(1.0, 0.55, 0.28) * a, a * 0.25); } else o = texture(s, T) * much; }');
  const buffer = (d, sizes) => { const v = gl.createVertexArray(), b = gl.createBuffer(); gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(d), gl.DYNAMIC_DRAW); const all = sizes.reduce((a, n) => a + n) * 4; let o = 0; sizes.forEach((n, i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, gl.FLOAT, false, all, o); o += n * 4; }); return { v, b, n: d.length * 4 / all, fresh: (e) => { gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(e), gl.DYNAMIC_DRAW); } }; };
  const cells = (away) => { const o = [], N = 160, v = (i, j) => { const [x, y] = [i / N * W, j / 6 * H]; return [...sheet(x, y, away(x)), i / N, j / 6]; }; for (let i = 0; i < N; i++) for (let j = 0; j < 6; j++) o.push(...v(i, j), ...v(i + 1, j), ...v(i, j + 1), ...v(i, j + 1), ...v(i + 1, j), ...v(i + 1, j + 1)); return o; };
  const cabin = buffer(data, [3, 3, 3, 1]), glass = buffer(cells(() => 400), [3, 2]), tablet = buffer(cells((x) => near(x, 0)), [3, 2]), beams = buffer(new Array(30).fill(0), [3, 2]), texture = () => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v); return t; }, [TA, TB] = [texture(), texture()];
  let bentWas = -1;
  // One frame of it, over what is outside: what lies on the glass, the cabin, the sheet of light. `far` and `front`: those two as pictures; `top`: how high the sheet is now.
  const draw = (g, k, { far, front, scene, glow, bent, top, half }) => {
    const [w, h] = [Math.round(W * k), Math.round(H * k)]; if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; } gl.viewport(0, 0, w, h); gl.clearColor(0, 0, 0, 0); gl.clearDepth(1); gl.depthMask(true); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); const e = eyeAt(), x = axes(), set = (q) => { gl.useProgram(q.p); gl.uniform3fv(q.u('E'), e); gl.uniform3fv(q.u('R'), x.r); gl.uniform3fv(q.u('U'), x.u); gl.uniform3fv(q.u('F'), x.f); }, put = (t, c) => { gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, c); };
    gl.disable(gl.CULL_FACE); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.disable(gl.DEPTH_TEST); set(light); gl.uniform1f(light.u('much'), 1); gl.uniform1f(light.u('beam'), 0); put(TA, far); gl.bindVertexArray(glass.v); gl.drawArrays(gl.TRIANGLES, 0, glass.n);
    gl.disable(gl.BLEND); gl.enable(gl.DEPTH_TEST); set(solid); gl.uniform1f(solid.u('day'), scene === 'space' || scene === 'orbit' ? 0.03 : 1); gl.uniform1f(solid.u('glow'), glow); gl.uniform1f(solid.u('bent'), bent); gl.uniform3fv(solid.u('lamp'), sheet(792, (top + 806) / 2, AWAY)); gl.bindVertexArray(cabin.v); gl.drawArrays(gl.TRIANGLES, 0, cabin.n);
    gl.enable(gl.BLEND); gl.depthMask(false); set(light); if (glow > 0.02) { const a = sheet(792 - half, top, AWAY), b = sheet(792 + half, top, AWAY), [s, t] = [to([0.15, 0.134, 6.45]), to([-0.15, 0.134, 6.45])]; beams.fresh([...s, 0, 0, ...t, 1, 0, ...a, 0, 1, ...a, 0, 1, ...t, 1, 0, ...b, 1, 1]); gl.uniform1f(light.u('beam'), 0.22 * glow); gl.bindVertexArray(beams.v); gl.drawArrays(gl.TRIANGLES, 0, 6); }
    if (bent !== bentWas) { bentWas = bent; tablet.fresh(cells((q) => near(q, bent))); } gl.uniform1f(light.u('beam'), 0); put(TB, front); gl.bindVertexArray(tablet.v); gl.drawArrays(gl.TRIANGLES, 0, tablet.n); g.drawImage(canvas, 0, 0, W, H);
  };
  window.COCKPIT = {
    draw, at, PLACES, PX, LOW, WAY: 430 - PX * Math.tan(LOW), go: (n) => { at.place = n; at.e = [...PLACES[n]]; },
    // Whether a spot of the view is on the glass; where it is on the sheet of light, in the straight view's points.
    on: (x, y) => { const e = eyeAt(), a = axes(); return [1, -1].some((s) => { let odd = false; const c = PANE.map(([u, v, w]) => { const d = sub([-s * u, v, w], e); return [dot(d, a.r), dot(d, a.u), dot(d, a.f)]; }), p = []; c.forEach((q, i) => { const r = c[(i + 1) % 4], put = (t) => p.push({ x: 792 + PX * t[0] / t[2], y: 430 - PX * t[1] / t[2] }); if (q[2] > 0.03) put(q); if (q[2] > 0.03 !== r[2] > 0.03) put(mix(q, r, (0.03 - q[2]) / (r[2] - q[2]))); }); for (let i = 0, j = p.length - 1; i < p.length; j = i++) { if ((p[i].y > y) !== (p[j].y > y) && x < (p[j].x - p[i].x) * (y - p[i].y) / (p[j].y - p[i].y) + p[i].x) odd = !odd; } return odd; }); },
    sheet: (x, y) => { const e = eyeAt(), a = axes(), d = add(a.f, add(mul(a.r, (x - 792) / PX), mul(a.u, (430 - y) / PX))), b = to(E0), t = (AWAY - dot(sub(e, b), X0.f)) / dot(d, X0.f); if (!(t > 0)) return null; const q = sub(add(e, mul(d, t)), b); return [792 + PX * dot(q, X0.r) / AWAY, 430 - PX * dot(q, X0.u) / AWAY]; },
  };
})();
