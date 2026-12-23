// The solids of the displays' mockup, drawn as light with WebGL: the jumper itself (jumper.js), a piece of land, a world. All go in one picture, each in its own
// corner of it, copied onto the page's canvas in the same beat. In the game they are the hologram's own pass (rust/draw/src/holo.rs). Samples only.
(() => {
  'use strict';

  // ---------- Sums ----------
  const V = {
    add: (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]],
    sub: (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]],
    mul: (a, k) => [a[0] * k, a[1] * k, a[2] * k],
    dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
    cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
    unit: (a) => V.mul(a, 1 / (Math.hypot(...a) || 1)),
  };
  // Four by four, by columns.
  const M = {
    of: (x, y, z, at) => [...x, 0, ...y, 0, ...z, 0, ...at, 1],
    one: () => M.of([1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, 0]),
    mul: (a, b) => { const o = new Array(16).fill(0); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k]; return o; },
    move: (x, y, z) => M.of([1, 0, 0], [0, 1, 0], [0, 0, 1], [x, y, z]),
    scale: (x, y = x, z = x) => M.of([x, 0, 0], [0, y, 0], [0, 0, z], [0, 0, 0]),
    turnX: (a) => { const [c, s] = [Math.cos(a), Math.sin(a)]; return M.of([1, 0, 0], [0, c, s], [0, -s, c], [0, 0, 0]); },
    turnY: (a) => { const [c, s] = [Math.cos(a), Math.sin(a)]; return M.of([c, 0, -s], [0, 1, 0], [s, 0, c], [0, 0, 0]); },
    turnZ: (a) => { const [c, s] = [Math.cos(a), Math.sin(a)]; return M.of([c, s, 0], [-s, c, 0], [0, 0, 1], [0, 0, 0]); },
    look: (eye, at) => { const z = V.unit(V.sub(eye, at)), x = V.unit(V.cross([0, 1, 0], z)), y = V.cross(z, x); return [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -V.dot(x, eye), -V.dot(y, eye), -V.dot(z, eye), 1]; },
    lens: (up, wide, near, far) => { const f = 1 / Math.tan(up / 2); return [f / wide, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0]; },
    put: (m, p) => { const w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15]; return [0, 1, 2].map((r) => (m[r] * p[0] + m[r + 4] * p[1] + m[r + 8] * p[2] + m[r + 12]) / w); },
  };

  // ---------- The picture they are drawn in ----------
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2', { alpha: true, antialias: true, premultipliedAlpha: true });
  const grain = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, grain); gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1); gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, 256, 256, 0, gl.RED, gl.UNSIGNED_BYTE, window.LAND.grain);
  for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.NEAREST);
  const shader = (type, text) => { const s = gl.createShader(type); gl.shaderSource(s, text); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s)); return s; };
  const program = (corners, colours) => {
    const p = gl.createProgram();
    gl.attachShader(p, shader(gl.VERTEX_SHADER, '#version 300 es\nprecision highp float;\n' + corners));
    gl.attachShader(p, shader(gl.FRAGMENT_SHADER, '#version 300 es\nprecision highp float;\nout vec4 lit;\n' + colours));
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
    const at = {};
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const u = gl.getActiveUniform(p, i); at[u.name] = gl.getUniformLocation(p, u.name); }
    return { p, at };
  };
  // Every solid is light: brighter where it turns away from the eye, a little shaded, the outside seen a little through it.
  // It is formed by a line of light: `formed`, how far that line has gone (0 to 1, past 1 all is there); `v`, how far along the solid a spot is.
  const FORMED = `
    uniform float formed;
    vec4 forming(vec4 c, float v) { if (formed >= 1.0) return c; float k = formed * 1.12 - v; if (k < 0.0) discard; float edge = exp(-k * 26.0); return c * smoothstep(0.0, 0.22, k) + vec4(0.55, 0.95, 1.0, 0.7) * edge * (1.0 - formed * formed); }`;
  const LIGHT = FORMED + `
    vec4 asLight(vec3 colour, vec3 n, vec3 toEye, float body, float rim) {
      n = normalize(n); if (dot(n, toEye) < 0.0) n = -n;
      float edge = pow(1.0 - clamp(dot(n, toEye), 0.0, 1.0), 2.4), lamp = 0.5 + 0.5 * dot(n, normalize(vec3(-0.35, 0.85, 0.4)));
      return vec4(colour * (body * lamp * lamp + rim * edge), 1.0);
    }`;

  // ---------- The jumper ----------
  const J = window.JUMPER, bytes = (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
  const NAMES = Object.keys(J.parts), HULL = 0, GLASS = 1, RAMP = 2, POD = 3;
  const ship = program(`
    in vec3 at; in vec3 out_; in float part;
    uniform mat4 seen, model, parts[14]; uniform vec3 eye; uniform float side, edge_;
    uniform vec3 colours[14]; out vec3 n, way; out vec4 tint; out float v; // (Not flat: with it, lines come out filled on some cards.)
    void main() {
      int which = int(part + 0.5); tint = vec4(colours[which], which == 1 ? 1.0 : 0.0);
      vec4 p = parts[which] * vec4(at, 1.0); vec3 m = mat3(parts[which]) * out_;
      p.x *= side; m.x *= side;
      vec4 w = model * p; n = mat3(model) * m; way = eye - w.xyz; v = clamp((4.7 - (parts[which] * vec4(at, 1.0)).z) / 9.4, 0.0, 1.0); gl_Position = seen * w; gl_Position.z -= edge_ * 0.00002 * gl_Position.w;
    }`, LIGHT + `
    in vec3 n, way; in vec4 tint; in float v;
    uniform float strong, edge;
    void main() { bool glass = tint.a > 0.5; vec4 c = asLight(tint.rgb, n, normalize(way), glass ? 0.8 : 0.40, glass ? 0.6 : 1.0); lit = edge > 0.0 ? vec4(tint.rgb * 1.2 + 0.06, 0.75) * strong * edge : vec4(c.rgb, 0.66) * strong; lit = forming(lit, v); }`);
  const shipOf = gl.createVertexArray();
  const [faces, edges] = [bytes(J.index), bytes(J.lines)], both = new Uint8Array(faces.length + edges.length);
  both.set(faces);
  both.set(edges, faces.length);
  gl.bindVertexArray(shipOf);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, bytes(J.verts), gl.STATIC_DRAW);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, both, gl.STATIC_DRAW);
  for (const [name, size, type, normal, off] of [['at', 3, gl.SHORT, false, 0], ['out_', 3, gl.BYTE, true, 6], ['part', 1, gl.UNSIGNED_BYTE, false, 9]]) {
    const a = gl.getAttribLocation(ship.p, name);
    gl.enableVertexAttribArray(a);
    gl.vertexAttribPointer(a, size, type, normal, 10, off);
  }
  const IN_METRES = M.scale(1 / J.scale);
  // Where each of its parts is: its ramp so much of the way down, its pods so much of the way out.
  const posed = (ramp, pods) => {
    const [high, far] = J.ramp.hinge, k = Math.min(J.pods.length - 1.0001, Math.max(0, pods * (J.pods.length - 1))), i = Math.floor(k), t = k - i;
    const down = M.mul(M.move(0, high, far), M.mul(M.turnX(-J.ramp.down * ramp), M.move(0, -high, -far)));
    return NAMES.map((_, n) => {
      if (n === RAMP) return M.mul(down, IN_METRES);
      if (n < POD) return IN_METRES;
      const v = J.pods[i][n - POD].map((a, c) => a + (J.pods[i + 1][n - POD][c] - a) * t);
      return M.mul(M.of(v.slice(0, 3), v.slice(3, 6), v.slice(6, 9), v.slice(9, 12)), IN_METRES);
    });
  };
  // `colours`: the hull's, its glass's, its ramp's, its pods'.
  const drawShip = (view, model, { ramp = 0, pods = 0, colours, strong = 1, lines = 0.5, formed = 1 }) => {
    gl.useProgram(ship.p);
    gl.bindVertexArray(shipOf);
    gl.uniformMatrix4fv(ship.at.seen, false, view.seen);
    gl.uniformMatrix4fv(ship.at.model, false, model);
    gl.uniform3fv(ship.at.eye, view.eye);
    gl.uniform1f(ship.at.strong, strong);
    gl.uniform1f(ship.at.formed, formed);
    gl.uniformMatrix4fv(ship.at['parts[0]'], false, posed(ramp, pods).flat());
    gl.uniform3fv(ship.at['colours[0]'], NAMES.map((_, n) => colours[Math.min(n, POD)]).flat());
    const span = (of, first) => { const last = of[NAMES[NAMES.length - 1]]; return [of[NAMES[first]][0], last[0] + last[1] - of[NAMES[first]][0]]; };
    for (const [type, of, off, edge] of [[gl.TRIANGLES, J.parts, 0, 0], [gl.LINES, J.lineOf, faces.length, lines]]) {
      if (type === gl.LINES && !lines) continue;
      gl.uniform1f(ship.at.edge, edge);
      gl.uniform1f(ship.at.edge_, edge ? 1 : 0);
      if (type === gl.LINES) { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); }
      for (const [side, first] of [[1, 0], [-1, POD]]) { const [from, count] = span(of, first); gl.uniform1f(ship.at.side, side); gl.drawElements(type, count, gl.UNSIGNED_SHORT, off + from * 2); }
      gl.disable(gl.BLEND);
    }
  };

  // ---------- Land: a sheet of heights over a square or a round, its sides cut straight down ----------
  const LAND_LIT = LIGHT + `
    // told: how high of its highest (0 to 1; less than 0 on its cut sides); how far it may be set down on; how near the jumper's way; water.
    in vec3 n, way, p; in vec4 t; in float v;
    uniform vec2 cells, ends; uniform float strong, high, thick; uniform vec3 low_, top_;
    float line(float v, float w) { float d = abs(fract(v - 0.5) - 0.5) / max(fwidth(v), 1e-5); return 1.0 - smoothstep(w - 0.5, w + 0.5, d); }
    void main() {
      vec3 toEye = normalize(way);
      if (t.x < -0.5) { float k = clamp((p.y + high) / max(high + t.y, 1e-4), 0.0, 1.0); lit = vec4(low_ * (0.10 + 0.6 * k * k * k), 0.30 + 0.25 * k) * strong; lit = forming(lit, v); return; }
      vec3 m = normalize(n); if (dot(m, toEye) < 0.0) m = -m;
      float lamp = clamp(dot(m, normalize(vec3(-0.62, 0.55, 0.32))), 0.0, 1.0);
      vec3 c = mix(low_, top_, smoothstep(0.05, 1.15, t.x));
      vec3 s = c * (0.07 + 0.95 * lamp * lamp) * mix(0.42, 1.0, m.y * m.y) + c * 0.26 * pow(1.0 - clamp(dot(m, toEye), 0.0, 1.0), 2.0);
      float grid = max(line(p.x * cells.x, 0.55), line(p.z * cells.y, 0.55));
      s += vec3(0.09, 0.66, 0.84) * grid * (0.42 + 0.30 * lamp);
      s = mix(s, vec3(0.02, 0.20, 0.42) + vec3(0.1, 0.45, 0.65) * pow(1.0 - toEye.y, 3.0), t.w);
      s = mix(s, s * 0.55 + vec3(0.12, 0.92, 0.46) * (0.18 + 0.26 * lamp + 0.55 * grid), t.y);
      s = mix(s, vec3(1.0, 0.30, 0.16) * (0.16 + 1.15 * lamp * lamp + 0.4 * grid), clamp(t.z, 0.0, 1.0) * 0.92);
      float faint = smoothstep(ends.y, ends.x, p.z);
      lit = forming(vec4(s, thick) * strong * faint, v);
    }`;
  const land = program(`
    in vec3 at; in vec3 out_; in vec4 told;
    uniform mat4 seen; uniform vec3 eye;
    out vec3 n, way, p; out vec4 t; out float v;
    void main() { p = at; v = clamp(length(at.xz) / 1.42, 0.0, 1.0); n = out_; t = told; way = eye - at; gl_Position = seen * vec4(at, 1.0); }`, LAND_LIT);
  const sheets = {};
  // `over(x, z)`: at a place of the sheet, its height and what is told of it ([high, landable, near, water]); `round`: cut round, else its box.
  const makeSheet = (name, { nx, nz, box, round = false, high, foot, over }) => {
    const s = (sheets[name] ??= { vao: gl.createVertexArray(), of: gl.createBuffer(), by: gl.createBuffer(), count: 0 });
    const W = nx + 1, H = nz + 1, [x0, x1, z0, z1] = box, hs = new Array(W * H), out = [], put = (p, n, t) => { out.push(...p, ...n, ...t); return out.length / 10 - 1; };
    const place = (i, j) => { const u = i / nx, v = j / nz; if (!round) return [x0 + (x1 - x0) * u, z0 + (z1 - z0) * v]; const r = v, a = u * Math.PI * 2; return [Math.cos(a) * r * x1, Math.sin(a) * r * x1]; };
    for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { const [x, z] = place(i, j); hs[j * W + i] = [x, z, ...over(x, z)]; }
    const e = (x1 - x0) / nx;
    for (const [x, z, h, ok = 0, near = 0, wet = 0] of hs) { const dx = over(x + e, z)[0] - over(x - e, z)[0], dz = over(x, z + e)[0] - over(x, z - e)[0]; put([x, h, z], V.unit([-dx, 2 * e, -dz]), [Math.max(0, h / high), ok, near, wet]); }
    const tri = [];
    for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) { const a = j * W + i; tri.push(a, a + 1, a + W, a + 1, a + W + 1, a + W); }
    const wall = (list, n) => { let was = null; for (const k of list) { const [x, z, h] = hs[k], a = put([x, h, z], n, [-1, h, 0, 0]), b = put([x, -foot, z], n, [-1, h, 0, 0]); if (was) tri.push(was[0], a, was[1], a, b, was[1]); was = [a, b]; } };
    if (round) wall(Array.from({ length: W }, (_, i) => nz * W + i), [0, 0, 1]);
    else { wall(Array.from({ length: W }, (_, i) => i), [0, 0, 1]); wall(Array.from({ length: H }, (_, j) => j * W), [-1, 0, 0]); wall(Array.from({ length: H }, (_, j) => j * W + nx), [1, 0, 0]); }
    gl.bindVertexArray(s.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, s.of);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(out), gl.DYNAMIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, s.by);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(tri), gl.DYNAMIC_DRAW);
    for (const [n, size, off] of [['at', 3, 0], ['out_', 3, 12], ['told', 4, 24]]) { const a = gl.getAttribLocation(land.p, n); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, size, gl.FLOAT, false, 40, off); }
    s.count = tri.length; s.foot = foot;
  };
  const drawSheet = (view, name, { cells = [4, 4], ends = [-1e6, -2e6], strong = 1, low = [0.03, 0.3, 0.44], top = [0.62, 0.95, 1], formed = 1 } = {}) => {
    const s = sheets[name];
    gl.useProgram(land.p);
    gl.bindVertexArray(s.vao);
    gl.uniformMatrix4fv(land.at.seen, false, view.seen);
    gl.uniform3fv(land.at.eye, view.eye);
    gl.uniform2fv(land.at.cells, cells);
    gl.uniform2fv(land.at.ends, ends);
    gl.uniform1f(land.at.strong, strong);
    gl.uniform1f(land.at.high, s.foot);
    gl.uniform1f(land.at.thick, 0.62);
    gl.uniform1f(land.at.formed, formed);
    gl.uniform3fv(land.at.low_, low);
    gl.uniform3fv(land.at.top_, top);
    gl.drawElements(gl.TRIANGLES, s.count, gl.UNSIGNED_SHORT, 0);
  };

  // ---------- The land itself in small, laid by the card from land.js: a strip of it ahead, or a round of it about a place ----------
  // `spread`: how many km one of its units is, across and along; `up`: units a km of height; `base`: the height its foot stands on, km; `line`: the jumper's height over it and how
  // it changes along the way (km, km a km), its ground red where it comes near; `lift`: 0 to 1, as it rises.
  const live = program(window.LAND.GLSL + `
    in vec3 at; uniform mat4 seen; uniform vec3 eye; uniform vec2 from, on, spread, mid; uniform float up, base, lift, foot, tall, span; uniform vec3 line_; uniform int fine;
    out vec3 n, way, p; out vec4 t; out float v;
    vec2 placed(vec2 q) { vec2 k = q * spread; return from + vec2(-on.y, on.x) * k.x - on * k.y; }
    void main() {
      vec2 h = landAt(placed(at.xy), fine); float e = 0.018, y = (h.x - base) * up * lift; vec2 d = vec2(landAt(placed(at.xy + vec2(e, 0.0)), fine).x, landAt(placed(at.xy + vec2(0.0, e)), fine).x) - h.x;
      n = normalize(vec3(-d.x * up * lift, e, -d.y * up * lift)); float along = -at.y * spread.y, near = line_.x > 0.0 ? smoothstep(-0.13, 0.0, h.x - line_.x - along * line_.y) * smoothstep(line_.z, line_.z * 0.35, abs(at.x * spread.x)) : 0.0;
      p = vec3(at.x, at.z > 1.5 ? -foot : y, at.y); t = at.z > 0.5 ? vec4(-1.0, y, 0.0, 0.0) : vec4(clamp((h.x - base) / tall, 0.0, 1.0), 0.0, near, h.y);
      v = clamp(length(at.xy - mid) / span, 0.0, 1.0); way = eye - p; gl_Position = seen * vec4(p, 1.0); }`, LAND_LIT);
  const laid = {};
  const layLive = (name, { nx, nz, box, round = false }) => {
    const W = nx + 1, out = [], tri = [], [x0, x1, z0, z1] = box, place = (i, j) => { const u = i / nx, w = j / nz; return round ? [Math.cos(u * Math.PI * 2) * w * x1, Math.sin(u * Math.PI * 2) * w * x1] : [x0 + (x1 - x0) * u, z0 + (z1 - z0) * w]; }, put = (p, k) => { out.push(p[0], p[1], k); return out.length / 3 - 1; };
    for (let j = 0; j <= nz; j++) for (let i = 0; i <= nx; i++) { put(place(i, j), 0); if (i && j) { const a = j * W + i, b = a - W; tri.push(a, a - 1, b, a - 1, b - 1, b); } }
    const wall = (n, f) => { let was = null; for (let i = 0; i <= n; i++) { const p = f(i), a = put(p, 1), b = put(p, 2); if (was) tri.push(was[0], a, was[1], a, b, was[1]); was = [a, b]; } };
    if (round) wall(nx, (i) => place(i, nz)); else { wall(nx, (i) => place(i, 0)); wall(nz, (j) => place(0, j)); wall(nz, (j) => place(nx, j)); }
    const vao = gl.createVertexArray(); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(out), gl.STATIC_DRAW); const a = gl.getAttribLocation(live.p, 'at'); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 3, gl.FLOAT, false, 0, 0);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(tri), gl.STATIC_DRAW); laid[name] = { vao, count: tri.length };
  };
  const drawLive = (view, name, { from, on = [0, -1], spread, up, base = 0, tall = 2, foot = 0.06, lift = 1, line = [0, 0, 1], cells = [0, 0], ends = [-1e6, -2e6], strong = 1, thick = 0.7, formed = 1, mid = [0, 0], span = 1, fine = 6, low = [0.03, 0.3, 0.44], top = [0.62, 0.95, 1] }) => {
    const u = live.at; gl.useProgram(live.p); gl.bindVertexArray(laid[name].vao); gl.uniformMatrix4fv(u.seen, false, view.seen); gl.uniform3fv(u.eye, view.eye);
    for (const [n, v] of Object.entries({ from, on, spread, mid, cells, ends })) gl.uniform2fv(u[n], v); for (const [n, v] of Object.entries({ line_: line, low_: low, top_: top })) gl.uniform3fv(u[n], v);
    for (const [n, v] of Object.entries({ up, base, lift, foot, tall, span, strong, thick, formed, high: foot })) gl.uniform1f(u[n], v); gl.uniform1i(u.fine, fine); gl.drawElements(gl.TRIANGLES, laid[name].count, gl.UNSIGNED_INT, 0);
  };

  // ---------- What stands on it: crowns on their trunks, a ring for the gate; many at once ----------
  const lathe = (rings, sides) => { const out = [], tri = []; rings.forEach(([y, r], j) => { for (let i = 0; i <= sides; i++) { const a = i / sides * Math.PI * 2, [y0, r0] = rings[Math.max(0, j - 1)], [y1, r1] = rings[Math.min(rings.length - 1, j + 1)], n = V.unit([Math.cos(a) * (y1 - y0), r0 - r1, Math.sin(a) * (y1 - y0)]); out.push(Math.cos(a) * r, y, Math.sin(a) * r, ...n); if (j && i) { const k = j * (sides + 1) + i; tri.push(k, k - 1, k - sides - 1, k - 1, k - sides - 2, k - sides - 1); } } }); return [out, tri]; };
  const hoop = (r, w, n, m) => { const out = [], tri = []; for (let i = 0; i <= n; i++) for (let k = 0; k <= m; k++) { const a = i / n * Math.PI * 2, b = k / m * Math.PI * 2, d = [Math.cos(a) * Math.cos(b), Math.sin(a) * Math.cos(b), Math.sin(b)]; out.push(Math.cos(a) * r + d[0] * w, Math.sin(a) * r + d[1] * w, d[2] * w, ...d); if (i && k) { const q = i * (m + 1) + k; tri.push(q, q - 1, q - m - 1, q - 1, q - m - 2, q - m - 1); } } return [out, tri]; };
  // One of the gate's nine chevrons, at the top of its ring (turned to its own place by `spin`), and the disc of what opens in it.
  const chevron = (() => { const face = [[-0.42, 3.62], [0.42, 3.62], [0.26, 3.0], [0, 2.72], [-0.26, 3.0]], out = [], tri = []; for (const [z, s] of [[0.42, 1], [-0.42, -1]]) { const k = out.length / 6; for (const [x, y] of face) out.push(x, y, z, 0, 0, s); tri.push(k, k + 1, k + 2, k, k + 2, k + 4, k + 2, k + 3, k + 4); } return [out, tri]; })();
  const nine = {}; for (let i = 0; i < 9; i++) { const a = -i * Math.PI * 2 / 9, [c, s] = [Math.cos(a), Math.sin(a)]; nine[`chevron${i}`] = [chevron[0].map((v, j, o) => { const k = j % 6; return k === 0 || k === 3 ? v * c - o[j + 1] * s : k === 1 || k === 4 ? o[j - 1] * s + v * c : v; }), chevron[1]]; }
  const stood = program(`
    in vec3 at; in vec3 out_; in vec4 where; in vec4 tint;
    uniform mat4 seen; uniform vec3 eye; uniform float turn;
    out vec3 n, way; out vec4 c; out float v;
    void main() { float s = sin(turn), k = cos(turn); mat3 r = mat3(k, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, k); vec3 p = where.xyz + r * at * where.w; n = r * out_; way = eye - p; c = tint; v = clamp(length(p.xz) / 1.42, 0.0, 1.0); gl_Position = seen * vec4(p, 1.0); }`, LIGHT + `
    in vec3 n, way; in vec4 c; in float v; uniform float strong;
    uniform float body; void main() { vec4 s = asLight(c.rgb, n, normalize(way), body, 1.0); lit = vec4(s.rgb, body < 0.5 ? 0.34 : 0.85) * c.a * strong; lit = forming(lit, v); }`);
  const kinds = {};
  for (const [name, [out, tri]] of Object.entries({ crown: lathe([[0, 0.05], [0.3, 0.06], [0.32, 0.26], [0.6, 0.36], [0.85, 0.24], [1, 0]], 8), ring: hoop(3.05, 0.34, 48, 8), rim: hoop(2.62, 0.07, 48, 6), horizon: (() => { const out = [0, 0, 0, 0, 0, 1], tri = []; for (let i = 0; i <= 48; i++) { const t = i / 48 * Math.PI * 2; out.push(2.6 * Math.cos(t), 2.6 * Math.sin(t), 0, 0.5 * Math.cos(t), 0.5 * Math.sin(t), 0.7); if (i) tri.push(0, i, i + 1); } return [out, tri]; })(), ...nine })) {
    const k = (kinds[name] = { vao: gl.createVertexArray(), many: gl.createBuffer(), count: tri.length });
    gl.bindVertexArray(k.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(out), gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(tri), gl.STATIC_DRAW);
    for (const [n, off] of [['at', 0], ['out_', 12]]) { const a = gl.getAttribLocation(stood.p, n); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 3, gl.FLOAT, false, 24, off); }
    gl.bindBuffer(gl.ARRAY_BUFFER, k.many);
    for (const [n, off] of [['where', 0], ['tint', 16]]) { const a = gl.getAttribLocation(stood.p, n); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 4, gl.FLOAT, false, 32, off); gl.vertexAttribDivisor(a, 1); }
  }
  // `list`: [x, y, z, size, r, g, b, how strong] of each.
  const drawStood = (view, name, list, { strong = 1, turn = 0, body = 0.9, formed = 1 } = {}) => {
    if (!list.length) return;
    const k = kinds[name];
    gl.useProgram(stood.p);
    gl.bindVertexArray(k.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, k.many);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(list.flat()), gl.DYNAMIC_DRAW);
    gl.uniformMatrix4fv(stood.at.seen, false, view.seen);
    gl.uniform3fv(stood.at.eye, view.eye);
    gl.uniform1f(stood.at.strong, strong);
    gl.uniform1f(stood.at.turn, turn);
    gl.uniform1f(stood.at.body, body);
    gl.uniform1f(stood.at.formed, formed);
    gl.drawElementsInstanced(gl.TRIANGLES, k.count, gl.UNSIGNED_SHORT, 0, list.length);
  };

  // ---------- A world: a ball, its land and seas, its bands or its craters, night on its far side ----------
  const world = program(`
    uniform vec4 box; out vec2 q;
    void main() { vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1); q = (c * 2.0 - 1.0) * 1.3; gl_Position = vec4(mix(box.xy, box.zw, c), 0.0, 1.0); }`, `
    in vec2 q;
    ${FORMED}
    uniform mat3 turn; uniform vec3 sun, low_, top_; uniform float kind, seed, strong, lines; uniform vec4 part, fade;
    ${window.LAND.BALL}
    float grid(float v) { float d = abs(fract(v - 0.5) - 0.5) / max(fwidth(v), 1e-5); return 1.0 - smoothstep(0.1, 1.1, d); }
    void main() {
      float r2 = dot(q, q), r = sqrt(r2), px = fwidth(r);
      float rim = exp(-max(r - 1.0, 0.0) * 14.0) * step(1.0, r) * smoothstep(1.3, 1.05, r);
      vec3 n = vec3(q, sqrt(max(0.0, 1.0 - r2))), p = turn * n;
      float day = smoothstep(-0.12, 0.42, dot(n, sun)), v;
      if (kind < 0.5) { float h = many(p * 2.1 + seed, 6); v = smoothstep(0.480, 0.490, h) * (0.45 + 1.1 * smoothstep(0.5, 0.75, h)) + 0.10; }
      else if (kind < 1.5) { v = 0.25 + 0.75 * many(p * 3.0 + seed, 5); float c = noise3(p * 6.0 + seed * 3.0); v *= 0.75 + 0.5 * smoothstep(0.35, 0.7, c); }
      else if (kind < 2.5) { float b = p.y * 7.0 + 0.55 * many(p * vec3(1.6, 5.0, 1.6) + seed, 5); v = 0.12 + 0.88 * smoothstep(0.2, 0.8, noise3(vec3(b, seed, 0.5))); }
      else { v = 0.62 + 0.45 * many(p * 4.0 + seed, 5) - 0.35 * smoothstep(0.03, 0.0, abs(many(p * 2.6 + seed, 5) - 0.47)); }
      vec3 c = mix(low_, top_, clamp(v, 0.0, 1.0));
      float lon = atan(p.x, p.z) / 6.2831853 * 12.0, lat = asin(clamp(p.y, -1.0, 1.0)) / 3.14159265 * 6.0;
      float g = max(grid(lat), grid(lon) * smoothstep(0.98, 0.8, abs(p.y))) * lines;
      vec3 o = c * (0.08 + 0.50 * day) + vec3(0.10, 0.75, 0.95) * g * 0.26 + mix(top_, vec3(0.3, 0.85, 1.0), 0.5) * pow(1.0 - n.z, 3.0) * (0.22 + 0.34 * day);
      float ball = 1.0 - smoothstep(1.0 - px, 1.0, r);
      vec3 glow = mix(top_, vec3(0.25, 0.8, 1.0), 0.6) * rim * 0.32 * (0.35 + 0.65 * smoothstep(-0.5, 0.6, dot(vec3(q / max(r, 1e-3), 0.0), sun)));
      vec2 s01 = (gl_FragCoord.xy - part.xy) / part.zw, away = min(s01, 1.0 - s01); // (Of its corner: left and right, then the foot, then the top.)
      float whole = smoothstep(0.0, max(fade.x, 1e-4), away.x) * smoothstep(0.0, max(fade.y, 1e-4), s01.y) * smoothstep(0.0, max(fade.z, 1e-4), 1.0 - s01.y);
      lit = whole * (vec4(o, 0.72) * ball + vec4(glow, max(glow.g, glow.b) * 0.55) * (1.0 - ball)) * strong; if (formed < 1.0) { vec4 f = forming(lit, clamp(0.5 - q.y / 2.6, 0.0, 1.0)); lit = mix(lit * formed, f * whole, ball); }
    }`);
  const KINDS = {
    world: [0, [0.02, 0.17, 0.36], [0.34, 0.86, 0.92]],
    rock: [1, [0.10, 0.22, 0.30], [0.62, 0.84, 0.92]],
    gas: [2, [0.10, 0.30, 0.42], [0.72, 0.95, 1]],
    ice: [3, [0.30, 0.55, 0.68], [0.92, 1, 1]],
  };
  const empty = gl.createVertexArray();
  // In the corner now drawn in: a ball so big (points) about its middle; turned by `spin` about its pole and `lean` toward the eye.
  const drawWorld = (kind, { at, r, spin = 0, lean = 0.35, sun = [-0.55, 0.45, 0.7], seed = 1, strong = 1, lines = 1, fade = [0, 0, 0], turned = null, formed = 1 }) => {
    const [k, low, top] = KINDS[kind], c = corner, box = [at[0] - 1.3 * r, at[1] + 1.3 * r, at[0] + 1.3 * r, at[1] - 1.3 * r], t = M.mul(M.turnY(spin), M.turnX(lean));
    gl.useProgram(world.p);
    gl.bindVertexArray(empty);
    gl.disable(gl.DEPTH_TEST);
    gl.uniform4f(world.at.box, box[0] / c.w * 2 - 1, 1 - box[1] / c.h * 2, box[2] / c.w * 2 - 1, 1 - box[3] / c.h * 2);
    gl.uniformMatrix3fv(world.at.turn, false, turned || [t[0], t[1], t[2], t[4], t[5], t[6], t[8], t[9], t[10]]);
    gl.uniform3fv(world.at.sun, V.unit(sun));
    gl.uniform4fv(world.at.part, c.px);
    gl.uniform4f(world.at.fade, ...fade, 0);
    gl.uniform3fv(world.at.low_, low);
    gl.uniform3fv(world.at.top_, top);
    for (const [n, v] of Object.entries({ kind: k, seed, strong, lines, formed })) gl.uniform1f(world.at[n], v);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.enable(gl.DEPTH_TEST);
    return t;
  };

  // ---------- A corner of the picture, begun, then copied out ----------
  let corner = null, fine = 2;
  const ROOM = { ship: [0, 0, 300, 200], under: [0, 200, 480, 250], sight: [300, 0, 180, 180] };
  const sized = (k) => { const w = Math.ceil(480 * k), h = Math.ceil(450 * k); if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; } fine = k; };
  // How it is seen there: from an eye, looking at a place, so wide an angle up and down (radians).
  const begin = (name, { eye, at, up = 0.5, roll = 0 } = {}) => {
    const [x, y, w, h] = ROOM[name], px = [x, 450 - y - h, w, h].map((v) => Math.round(v * fine));
    corner = { x, y, w, h, px };
    gl.viewport(...px);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(...px);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    if (!eye) return { w, h };
    const seen = M.mul(M.lens(up, w / h, 0.05, 400), M.mul(M.turnZ(roll), M.look(eye, at)));
    // (Where a place falls in the corner, points, and how far.)
    return { w, h, eye, seen, point: (p) => { const q = M.put(seen, p); return [(q[0] + 1) / 2 * w, (1 - q[1]) / 2 * h, q[2]]; } };
  };
  const blend = (on) => { if (on) { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); } else gl.disable(gl.BLEND); };
  const copy = (g, x, y) => { const c = corner; g.drawImage(canvas, c.x * fine, c.y * fine, c.w * fine, c.h * fine, x, y, c.w, c.h); };

  window.SOLIDS = { V, M, sized, begin, copy, blend, drawShip, makeSheet, drawSheet, layLive, drawLive, drawStood, drawWorld, ROOM };
})();
