// The mockup flown: where the jumper is, over the land in flight or round the world in space, and what is seen of it through the glass, on a WebGL2 canvas copied under the
// HUD. The land and the world are land.js's; hovering keeps its picture of the game. A stand-in for the game's own view, drawn only so that the displays can be tried on the move.
(() => {
  'use strict';
  const L = window.LAND, { V } = SOLIDS, { clamp, mix, soft } = L, MID = [792, 430]; let PX = 771, SEAT = 0.167; // points a radian; the eye looks so much lower than the nose (`view`: another ship's)
  const add = (a, b, k = 1) => a.map((v, i) => v + b[i] * k), along = (list) => list.reduce((s, [v, k]) => add(s, v, k), [0, 0, 0]);
  const spun = (v, axis, a) => { const [c, s] = [Math.cos(a), Math.sin(a)], x = V.cross(axis, v), d = V.dot(axis, v) * (1 - c); return v.map((q, i) => q * c + x[i] * s + axis[i] * d); };
  const MU = 398600, R = 6371;

  // ---------- Where it is ----------
  const F = { mode: 'flight', p: [0, 0], alt: 2.3, head: 0, pitch: 0, roll: 0, thr: 0.4, speed: 0.2, r: [0, R + 390, 0], v: [0, 0, 0], body: null, keys: {}, sun: null, sky: {}, hit: 0, look: [0, 0] };
  const start = (trouble = 0) => {
    Object.assign(F, { p: [0, 0], head: 0, pitch: 0, roll: 0, thr: trouble ? 0.64 : 0.4, speed: trouble ? 0.32 : 0.2, alt: trouble ? 1.24 : 2.3 });
    const up = V.unit([0.42, 0.55, 0.72]), way = V.unit(V.cross(V.cross(up, [0.3, 1, -0.2]), up)), side = V.cross(way, up), high = trouble ? 122 : 390;
    F.r = V.mul(up, R + high); F.v = V.mul(way, trouble ? 7.42 : 7.752); F.body = { f: spun(way, side, -0.2), u: spun(up, side, -0.2), r: side };
    F.sun = V.unit(along([[up, 0.62], [way, 0.35], [side, -0.7]])); F.gate = V.unit(along([[up, 1], [way, 0.05], [side, 0.045]]));
    const e = eye([0, 0]), seen = (x, y) => V.unit(along([[e.f, 1], [e.r, (x - MID[0]) / PX], [e.u, (MID[1] - y) / PX]]));
    F.sky = { 'Moon I': seen(1130, 92), 'Moon II': seen(-300, 300), 'Moon III': seen(300, 1900), 'Planet 3': seen(1330, 60), 'Planet 1': seen(610, 52), 'Planet 4': seen(700, -900), 'Planet 5': seen(2300, 700) };
  };
  // The jumper's own three ways (ahead, up, right), then the eye's, which looks lower.
  const body = () => {
    if (F.mode === 'space') return F.body;
    const f = [Math.sin(F.head) * Math.cos(F.pitch), Math.sin(F.pitch), -Math.cos(F.head) * Math.cos(F.pitch)], r0 = [Math.cos(F.head), 0, Math.sin(F.head)], u0 = V.cross(r0, f);
    return { f, r: spun(r0, f, F.roll), u: spun(u0, f, F.roll) };
  };
  // (`look`: how far aside and up one looks from there, radians; nothing, in the jumper's.)
  const eye = ([a, c] = F.look) => { const b = body(), p = c - SEAT, f = along([[b.r, Math.sin(a) * Math.cos(p)], [b.u, Math.sin(p)], [b.f, Math.cos(a) * Math.cos(p)]]), r = along([[b.r, Math.cos(a)], [b.f, -Math.sin(a)]]); return { f, r, u: V.cross(r, f) }; };
  // Where a way falls on the picture; `ahead`: whether it is before the eye at all.
  const project = (d, e = eye()) => { const z = V.dot(d, e.f), k = Math.abs(z) < 1e-6 ? 1e-6 : z; return { ahead: z > 0.02, x: MID[0] + PX * V.dot(d, e.r) / k, y: MID[1] - PX * V.dot(d, e.u) / k, side: [V.dot(d, e.r), -V.dot(d, e.u)] }; };
  const from = (x, y, h) => { const [dx, dz] = [x - F.p[0], y - F.p[1]]; return [dx, h - (dx * dx + dz * dz) / (2 * R) - F.alt, dz]; };

  const step = (dt) => {
    const k = F.keys, on = (a, b) => (k[a] ? 1 : 0) - (k[b] ? 1 : 0), ease = (a, b, s) => a + (b - a) * (1 - Math.exp(-dt / s)); if (F.mode === 'hover') return;
    F.thr = clamp(F.thr + on('KeyW', 'KeyS') * dt * 0.35, 0, 1); F.roll = ease(F.roll, on('KeyD', 'KeyA') * 0.5, 0.45); F.pitch = ease(F.pitch, on('Space', 'KeyC') * 0.26, 0.5);
    if (F.mode === 'flight') {
      F.speed = ease(F.speed, F.thr * 0.5, 2.2); F.head += Math.tan(F.roll) * 0.42 * dt; const d = F.speed * Math.cos(F.pitch) * dt; F.p = [F.p[0] + Math.sin(F.head) * d, F.p[1] - Math.cos(F.head) * d];
      F.alt = clamp(F.alt + F.speed * Math.sin(F.pitch) * dt, 0, 14); const g = L.at(...F.p)[0] + 0.03; F.hit = Math.max(0, F.hit - dt); if (F.alt < g) { F.alt = g; F.hit = 0.4; }
    } else {
      // (Its push, much more than an orbit needs, so that the path is seen to answer; none unless W or S is held.)
      const n = 8; for (let i = 0; i < n; i++) { const r = Math.hypot(...F.r), a = along([[F.r, -MU / r ** 3], [F.body.f, on('KeyW', 'KeyS') * 0.07]]); F.v = add(F.v, a, dt / n); F.r = add(F.r, F.v, dt / n); }
      const b = F.body, [yaw, up] = [on('KeyD', 'KeyA') * 0.3 * dt, on('Space', 'KeyC') * 0.3 * dt], f = spun(spun(b.f, b.u, -yaw), b.r, up), u = spun(b.u, b.r, up); F.body = { f: V.unit(f), r: V.unit(V.cross(f, u)), u: V.unit(V.cross(V.cross(f, u), f)) };
      const low = Math.hypot(...F.r) - R; if (low < 8) start(0);
    }
  };

  // ---------- What it says ----------
  // The way ahead in flight: at so far along it (km), how high the jumper will be and the ground.
  const ahead = (d) => F.alt + d * Math.tan(F.pitch), under = (d, x = 0, n = 5) => L.at(F.p[0] + Math.sin(F.head) * d + Math.cos(F.head) * x, F.p[1] - Math.cos(F.head) * d + Math.sin(F.head) * x, n)[0];
  // Its path round the world: at each step of angle on from here, how high (km) and when (s); to where it meets the ground, or once round.
  const path = () => {
    const { r: P, v } = F, r = Math.hypot(...P), v2 = V.dot(v, v), up = V.mul(P, 1 / r), h = V.cross(P, v), hh = V.dot(h, h), side = V.mul(h, 1 / Math.sqrt(hh)), way = V.cross(side, up), p = hh / MU, rv = V.dot(P, v), ex = p / r - 1, ey = rv * Math.sqrt(p / MU) / r, e = Math.hypot(ex, ey), t0 = Math.atan2(ey, ex), a = 1 / (2 / r - v2 / MU);
    const high = (t) => p / (1 + e * Math.cos(t)) - R, out = []; let time = 0, down = null; const N = 360, all = Math.PI * 2;
    for (let i = 0; i <= N; i++) { const t = t0 + all * i / N, k = high(t); if (i) { const m = (k + out[i - 1].h) / 2 + R; time += m * m / Math.sqrt(hh) * (all / N); } out.push({ a: all * i / N, h: k, t: time }); if (k <= 0 && i) { down = i; break; } }
    const low = a * (1 - e) - R, far = a * (1 + e) - R, need = Math.sqrt(MU * (2 / r - 2 / (r + Math.min(r, R + 100)))) - Math.hypot(...v);
    return { up, way, side, points: out, down: down && out[down], low, far, once: a > 0 ? all * Math.sqrt(a ** 3 / MU) : 0, need };
  };

  // ---------- What is seen ----------
  const canvas = document.createElement('canvas'), gl = canvas.getContext('webgl2', { alpha: false, antialias: true });
  const shader = (type, text) => { const s = gl.createShader(type); gl.shaderSource(s, '#version 300 es\nprecision highp float; precision highp int;\n' + text); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s)); return s; };
  const program = (a, b) => { const p = gl.createProgram(); gl.attachShader(p, shader(gl.VERTEX_SHADER, a)); gl.attachShader(p, shader(gl.FRAGMENT_SHADER, 'out vec4 lit;\n' + b)); gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p)); const at = {}; for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) { const u = gl.getActiveUniform(p, i); at[u.name] = gl.getUniformLocation(p, u.name); } return { p, at }; };
  const AIR = `
    uniform vec3 sun;
    vec3 skyAt(vec3 d) { float k = clamp(d.y, 0.0, 1.0); vec3 c = mix(vec3(0.62, 0.69, 0.725), vec3(0.33, 0.49, 0.69), pow(k, 0.62)); float s = max(dot(d, sun), 0.0); return c + vec3(0.30, 0.25, 0.16) * pow(s, 7.0) * 0.5; }`;
  const QUAD = 'uniform vec3 f, u, r; uniform vec2 wide; out vec3 way; void main() { vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0; way = f + r * c.x * wide.x + u * (c.y * wide.y); gl_Position = vec4(c, 0.9999, 1.0); }';
  const sky = program(QUAD, L.GLSL + AIR + `
    in vec3 way; void main() { vec3 d = normalize(way), c = skyAt(d); if (d.y > 0.01) { vec2 p = d.xz / (d.y + 0.12); float v = rough(p * 1.3 + 4.0, 5) * rough(p * vec2(0.5, 2.6) + 9.0, 4); c = mix(c, vec3(0.86, 0.89, 0.91), smoothstep(0.24, 0.42, v) * 0.42 * smoothstep(0.01, 0.2, d.y)); } lit = vec4(c, 1.0); }`);
  const RINGS = 380, SPOKES = 300;
  const land = program(L.GLSL + `
    in vec2 at; uniform vec3 eyeAt, f, u, r; uniform vec2 lens; uniform float turn; out vec3 p; out float far;
    void main() { float d = 0.12 * pow(1500.0, at.y), a = turn + at.x * 1.18; vec2 q = eyeAt.xz + d * vec2(sin(a), -cos(a)); float h = landAt(q, d < 20.0 ? 7 : 5).x; p = vec3(q.x, h, q.y); far = d;
      vec3 w = vec3(q.x - eyeAt.x, h - d * d / 12742.0 - eyeAt.y, q.y - eyeAt.z); float z = dot(w, f); gl_Position = vec4(dot(w, r) * lens.x, dot(w, u) * lens.y, z * 1.0001 - 0.04, z); }`, L.GLSL + AIR + `
    in vec3 p; in float far; uniform vec3 eyeAt;
    void main() {
      vec3 w = p - eyeAt; float d = length(w), e = clamp(d * 0.0016, 0.006, 0.2); int n = d < 6.0 ? 9 : d < 25.0 ? 7 : 5; vec2 h = landAt(p.xz, n);
      vec3 m = normalize(vec3(h.x - landAt(p.xz + vec2(e, 0.0), n).x, e, h.x - landAt(p.xz + vec2(0.0, e), n).x)); float lamp = max(dot(m, sun), 0.0), steep = 1.0 - m.y;
      float clump = rough(p.xz * 9.0, 3), patchy = rough(p.xz * 0.9 + 3.0, 4);
      vec3 wood = mix(vec3(0.13, 0.215, 0.13), vec3(0.22, 0.31, 0.16), clump) * mix(1.0, 0.72 + 0.6 * noise(p.xz * 38.0), smoothstep(9.0, 2.0, d)), open = mix(vec3(0.42, 0.45, 0.25), vec3(0.36, 0.42, 0.22), clump), rock = mix(vec3(0.40, 0.385, 0.36), vec3(0.55, 0.52, 0.48), patchy);
      vec3 c = mix(wood, open, smoothstep(0.50, 0.60, patchy + 0.12 * (clump - 0.5))); c = mix(c, rock, max(smoothstep(0.20, 0.42, steep + 0.12 * (patchy - 0.5)), smoothstep(1.15, 1.6, h.x + 0.4 * (patchy - 0.5)))); c = mix(c, vec3(0.90, 0.93, 0.96), smoothstep(1.75, 2.1, h.x + 0.5 * (patchy - 0.5) - steep));
      c *= vec3(0.36, 0.42, 0.50) + vec3(1.22, 1.12, 0.94) * lamp; vec3 toward = w / d;
      if (h.y > 0.0) { vec3 k = reflect(toward, normalize(vec3(0.012 * (noise(p.xz * 60.0) - 0.5), 1.0, 0.012 * (noise(p.xz * 60.0 + 9.0) - 0.5)))); k.y = abs(k.y); c = mix(c, mix(vec3(0.06, 0.15, 0.19), skyAt(k), 0.25 + 0.6 * pow(1.0 - max(-toward.y, 0.0), 4.0)) + vec3(1.0, 0.9, 0.7) * 0.6 * pow(max(dot(k, sun), 0.0), 160.0), h.y); }
      // Haze, thicker low down, a mist lying in the valleys.
      float low = (exp(-max(p.y, 0.0) / 1.1) + exp(-eyeAt.y / 1.1)) * 0.5, haze = 1.0 - exp(-d * (0.012 + 0.030 * low)); vec3 flat_ = vec3(toward.x, 0.02, toward.z); lit = vec4(mix(c, skyAt(normalize(flat_)) * vec3(0.97, 0.99, 1.0), clamp(haze, 0.0, 1.0)), 1.0);
    }`);
  const space = program(QUAD, L.BALL + `
    in vec3 way; uniform vec3 o, sun; // o: the eye, in the world's radii from its middle
    float star(vec3 d, float k) { vec3 q = d * k, i = floor(q); float h = hash3(i); vec3 c = fract(q) - 0.5 - 0.3 * (vec3(hash3(i + 7.0), hash3(i + 13.0), hash3(i + 23.0)) - 0.5); return step(0.985, h) * smoothstep(0.10, 0.0, length(c)) * (0.25 + 0.75 * hash3(i + 3.0)); }
    void main() {
      vec3 d = normalize(way), c = vec3(0.0); float b = dot(o, d), q = dot(o, o) - 1.0, k = b * b - q, close = sqrt(max(dot(o, o) - b * b, 0.0)); vec3 near = normalize(o - d * b);
      if (k > 0.0 && b < 0.0) {
        float t = -b - sqrt(k); vec3 n = normalize(o + d * t); float h = many(n * 2.1 + 5.3, 10), fine = many(n * 90.0, 4), sea = 1.0 - smoothstep(0.484, 0.488, h), day = smoothstep(-0.10, 0.35, dot(n, sun)), look = max(-dot(n, d), 0.0);
        vec3 ground = mix(vec3(0.17, 0.25, 0.14), vec3(0.47, 0.41, 0.29), smoothstep(0.50, 0.66, h + 0.14 * (fine - 0.5))); ground = mix(ground, vec3(0.86, 0.90, 0.93), smoothstep(0.70, 0.74, h + 0.1 * (fine - 0.5)));
        c = mix(ground * (0.75 + 0.5 * fine), vec3(0.035, 0.12, 0.23) + vec3(0.04, 0.10, 0.10) * smoothstep(0.44, 0.484, h), sea) * day * 1.25; vec3 half_ = normalize(sun - d); c += sea * day * vec3(1.0, 0.86, 0.62) * 0.5 * pow(max(dot(n, half_), 0.0), 90.0);
        float cloud = smoothstep(0.50, 0.74, many(n * vec3(7.0, 12.0, 7.0) + 2.0 * many(n * 5.0, 3), 7)); c = mix(c, vec3(0.93, 0.95, 0.97) * (0.05 + day), cloud * 0.85);
        c = mix(c, vec3(0.36, 0.53, 0.80) * (0.04 + day), clamp(0.20 + 0.75 * pow(1.0 - look, 3.2), 0.0, 1.0));
      } else {
        c += vec3(0.9, 0.95, 1.0) * (star(d, 60.0) + star(d.zxy, 110.0) * 0.7); float up_ = max(b, 0.0), high = max((b < 0.0 ? close : length(o)) - 1.0, 0.0), thin = exp(-up_ * 9.0), day = smoothstep(-0.25, 0.35, dot(near, sun)); c = c * mix(1.0, smoothstep(0.0, 0.03, high), thin) + (vec3(0.34, 0.58, 1.0) * exp(-high * 95.0) + vec3(0.55, 0.75, 1.0) * 0.7 * exp(-high * 420.0)) * day * thin;
      }
      lit = vec4(c, 1.0);
    }`);
  const grainOf = (c) => { const t = c.createTexture(); c.bindTexture(c.TEXTURE_2D, t); c.pixelStorei(c.UNPACK_ALIGNMENT, 1); c.texImage2D(c.TEXTURE_2D, 0, c.R8, 256, 256, 0, c.RED, c.UNSIGNED_BYTE, L.grain); for (const k of [c.TEXTURE_MIN_FILTER, c.TEXTURE_MAG_FILTER]) c.texParameteri(c.TEXTURE_2D, k, c.NEAREST); };
  grainOf(gl);
  const empty = gl.createVertexArray(), mesh = gl.createVertexArray(); let count = 0;
  { const pts = [], tri = []; for (let j = 0; j <= RINGS; j++) for (let i = 0; i <= SPOKES; i++) { pts.push(i / SPOKES * 2 - 1, j / RINGS); if (i && j) { const a = j * (SPOKES + 1) + i, b = a - SPOKES - 1; tri.push(a, a - 1, b, a - 1, b - 1, b); } } count = tri.length;
    gl.bindVertexArray(mesh); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(pts), gl.STATIC_DRAW); const a = gl.getAttribLocation(land.p, 'at'); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 2, gl.FLOAT, false, 0, 0); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(tri), gl.STATIC_DRAW); }
  const SUN = V.unit([-0.62, 0.50, 0.42]); let TALL = 690; // (Its foot is under the sill: what is never seen is not drawn.)
  // Drawn 1584 by 690 points, the eye's middle at MID.
  const draw = (g, k) => {
    const w = Math.round(1584 * k), h = Math.round(TALL * k); if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; } gl.viewport(0, 0, w, h);
    const e0 = eye(), shift = (MID[1] - TALL / 2) / PX, wide = [792 / PX, TALL / 2 / PX], set = (q) => { gl.useProgram(q.p); };
    // (The picture's middle is not the eye's: the quad's ways start lower or higher by `shift`.)
    if (F.mode === 'space') { set(space); gl.bindVertexArray(empty); gl.disable(gl.DEPTH_TEST); gl.uniform3fv(space.at.f, add(e0.f, e0.u, shift)); gl.uniform3fv(space.at.u, e0.u); gl.uniform3fv(space.at.r, e0.r); gl.uniform2fv(space.at.wide, wide); gl.uniform3fv(space.at.o, V.mul(F.r, 1 / R)); gl.uniform3fv(space.at.sun, F.sun); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); }
    else {
      gl.enable(gl.DEPTH_TEST); gl.clear(gl.DEPTH_BUFFER_BIT); set(land); gl.bindVertexArray(mesh); gl.uniform3f(land.at.eyeAt, F.p[0], F.alt, F.p[1]); gl.uniform3fv(land.at.f, e0.f); gl.uniform3fv(land.at.r, e0.r);
      gl.uniform3fv(land.at.u, add(e0.u, e0.f, -shift)); gl.uniform2f(land.at.lens, PX / 792, PX / (TALL / 2)); gl.uniform1f(land.at.turn, Math.atan2(e0.f[0], -e0.f[2])); gl.uniform3fv(land.at.sun, SUN); gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_INT, 0);
      set(sky); gl.bindVertexArray(empty); gl.depthFunc(gl.LEQUAL); gl.uniform3fv(sky.at.f, add(e0.f, e0.u, shift)); gl.uniform3fv(sky.at.u, e0.u); gl.uniform3fv(sky.at.r, e0.r); gl.uniform2fv(sky.at.wide, wide); gl.uniform3fv(sky.at.sun, SUN); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    g.drawImage(canvas, 0, 0, 1584, TALL);
  };
  // What a spot of the glass rests on: where its way meets the land.
  const meets = (x, y) => { if (F.mode !== 'flight') return null; const e = eye(), d = V.unit(along([[e.f, 1], [e.r, (x - MID[0]) / PX], [e.u, (MID[1] - y) / PX]])); let t = 0.05, was = 0; while (t < 90) { const p = [F.p[0] + d[0] * t, F.alt + d[1] * t + t * t / (2 * R), F.p[1] + d[2] * t], over = p[1] - L.at(p[0], p[2], 5)[0]; if (over < 0) { let [a, b] = [was, t]; for (let i = 0; i < 10; i++) { const m = (a + b) / 2; if (F.alt + d[1] * m + m * m / (2 * R) < L.at(F.p[0] + d[0] * m, F.p[1] + d[2] * m, 5)[0]) b = m; else a = m; } const q = [F.p[0] + d[0] * b, F.p[1] + d[2] * b], k = L.at(...q, 5); return { p: q, h: k[0], wet: k[1], d: b }; } was = t; t += Math.max(0.03, over * 0.45); } return null; };
  // Whether the land stands between the eye and a place.
  const hidden = (w) => { const l = Math.hypot(...w); for (let i = 1; i < 26; i++) { const t = i / 26 * 0.97; if (F.alt + w[1] * t + (l * t) ** 2 / (2 * R) < L.at(F.p[0] + w[0] * t, F.p[1] + w[2] * t, 4)[0] - 0.03) return true; } return false; };
  start();
  window.FLOWN = { F, R, start, step, draw, body, eye, project, from, ahead, under, path, meets, hidden, spun, along, SEAT, SUN, view: (px, seat, tall) => { PX = px; SEAT = seat; TALL = tall; } };
})();
