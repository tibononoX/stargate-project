// The ground under a hover, a mockup (../12-the-ground-under-a-hover.md): the jumper's hologram, round and fading; the Tel'tak's flat map with its side view. One land, one shader, seen aslant or from above.
(() => {
  'use strict';
  const S = { ship: 'jumper', x: 0, z: 0, h: 6, r: 25 }, W = 1584, H = 861;
  const OUT = { jumper: [[-1.8, -4.55], [1.8, -4.55], [1.8, 2.8], [0.9, 4.55], [-0.9, 4.55], [-1.8, 2.8]], teltak: [[-4.3, -10.7], [4.3, -10.7], [6.2, -9.1], [6.7, -7.1], [5, -0.6], [3, 1.8], [2.9, 6.5], [0.85, 12], [-0.85, 12], [-2.9, 6.5], [-3, 1.8], [-5, -0.6], [-6.7, -7.1], [-6.2, -9.1]] };
  const smooth = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
  // The land, in the page's words and the card's: x to the right, z ahead, m.
  const SEA = -2.2;
  const bare = (x, z) => 1.5 * Math.sin(x * 0.07 + 0.6) * Math.cos(z * 0.06) + 0.35 * Math.sin(x * 0.21 + z * 0.13) + 8 * smooth(15, 27, x * 0.75 + z * 0.65) - 6 * Math.exp(-((x + 21) ** 2 + (z - 13) ** 2) / 90);
  const land = (x, z) => Math.max(SEA, bare(x, z));
  const TREES = [[-9, 13, 2.2, 9], [-13, 3, 2.6, 11], [-6, 19, 1.8, 7], [9, 10, 2.3, 9], [12, 2, 1.7, 6], [14, -7, 2.7, 12], [-11, -12, 2.4, 10], [-17, -5, 2.0, 8], [4, -17, 2.2, 9], [-3, -20, 1.6, 6], [18, -15, 2.5, 10], [-20, -16, 2.6, 11], [2, 24, 2.1, 9], [28, 6, 2.6, 11], [-30, -4, 2.6, 11], [22, -28, 2.4, 9], [-14, 30, 2.2, 9], [-34, 22, 2.6, 11], [33, -12, 2.4, 10], [8, -38, 2.4, 9]];
  const reach = () => ({ jumper: 4.55, teltak: 12 })[S.ship];
  // How far a place is out of the ship's outline, m (less than nothing: in it).
  const off = (x, z) => { const o = OUT[S.ship]; let d = 1e9, inside = false; for (let i = 0, j = o.length - 1; i < o.length; j = i++) { const [ax, az] = o[i], [bx, bz] = o[j], t = Math.min(1, Math.max(0, ((x - ax) * (bx - ax) + (z - az) * (bz - az)) / ((bx - ax) ** 2 + (bz - az) ** 2))); d = Math.min(d, Math.hypot(x - ax - t * (bx - ax), z - az - t * (bz - az))); if ((az > z) !== (bz > z) && x < (bx - ax) * (z - az) / (bz - az) + ax) inside = !inside; } return inside ? -d : d; };
  const inWay = (t) => off(t[0] - S.x, t[1] - S.z) < t[2] * 0.5;

  const GLSL = `#version 300 es
  precision highp float; uniform vec4 at; uniform vec4 box; uniform int flat_; uniform vec4 trees[20]; uniform float way[20]; uniform float hold; in vec2 uv; out vec4 o;
  float sm(float a, float b, float v) { return smoothstep(a, b, v); }
  float bare(vec2 p) { return 1.5 * sin(p.x * 0.07 + 0.6) * cos(p.y * 0.06) + 0.35 * sin(p.x * 0.21 + p.y * 0.13) + 8.0 * sm(15.0, 27.0, p.x * 0.75 + p.y * 0.65) - 6.0 * exp(-(pow(p.x + 21.0, 2.0) + pow(p.y - 13.0, 2.0)) / 90.0); }
  float land(vec2 p) { return max(${SEA.toFixed(1)}, bare(p)); }
  float lift(float h) { return 0.5 * tanh((h - at.w) / at.z / 0.5); }
  float high(vec2 q) { return lift(land(at.xy + q * at.z)); }
  // Lines each so many m, as wide as so many pixels.
  float grid(vec2 p, float each, float wide) { vec2 g = p / each, w = fwidth(g); vec2 d = abs(fract(g - 0.5) - 0.5) / max(w, 1e-4); return 1.0 - sm(wide - 0.5, wide + 0.7, min(d.x, d.y)); }
  // The ground's look: its colour, and how much of it, at a place.
  vec4 look(vec2 q, vec3 n, vec3 to) {
    vec2 p = at.xy + q * at.z; float e = 0.5;
    float slope = length(vec2(land(p + vec2(e, 0)) - land(p - vec2(e, 0)), land(p + vec2(0, e)) - land(p - vec2(0, e)))) / (2.0 * e), steep = sm(0.2, 0.34, slope), wet = 1.0 - sm(-0.12, 0.12, bare(p) - (${SEA.toFixed(1)}));
    float clear = 1.0; for (int i = 0; i < 20; i++) clear = min(clear, sm(hold * 0.35, hold * 1.05, length(p - trees[i].xy) - trees[i].z * 0.5));
    clear *= 1.0 - max(steep, wet);
    float lit = 0.35 + 0.65 * max(dot(n, normalize(vec3(-0.45, 0.8, -0.4))), 0.0), each = at.z / 5.0;
    if (flat_ == 1) {
      vec3 c = mix(vec3(0.17, 0.055, 0.035), vec3(0.50, 0.29, 0.085), clear); c = mix(c, vec3(0.40, 0.07, 0.035), steep); c = mix(c, vec3(0.13, 0.12, 0.30), wet);
      float relief = 0.45 + 1.0 * pow(max(dot(n, normalize(vec3(-0.6, 0.62, 0.5))), 0.0), 1.4), hatch = 1.0 - sm(0.5, 1.4, abs(fract((gl_FragCoord.x + gl_FragCoord.y) / 11.0) - 0.5) * 11.0);
      c *= mix(relief, 0.8, wet); c += vec3(1.0, 0.42, 0.2) * hatch * steep * 0.30; c += vec3(1.0, 0.55, 0.28) * grid(p, each, 0.4) * 0.10;
      float shore = 1.0 - sm(0.8, 2.0, abs(bare(p) - (${SEA.toFixed(1)})) / max(fwidth(bare(p)), 1e-4)); c += vec3(0.5, 0.45, 0.95) * shore * 0.7;
      return vec4(c, 1.0);
    }
    vec3 c = mix(vec3(0.13, 0.30, 0.36), vec3(0.07, 0.54, 0.37), clear); c = mix(c, vec3(0.80, 0.42, 0.08), steep * (1.0 - wet)); c = mix(c, vec3(0.10, 0.30, 0.86), wet);
    float rim = pow(1.0 - clamp(dot(n, to), 0.0, 1.0), 3.0), r = length(q);
    c = c * (lit * 1.25) + vec3(0.25, 0.85, 1.0) * (rim * 0.42);
    float g = grid(p, each, 0.55) * (1.0 - wet) * mix(0.6, 0.12, sm(0.1, 0.9, r)); c = mix(c, vec3(0.45, 0.95, 1.0), g * 0.75);
    return vec4(c, mix(0.84, 0.6, wet));
  }
  vec3 turned(vec2 q) { float e = 0.018; return normalize(vec3(high(q - vec2(e, 0)) - high(q + vec2(e, 0)), 2.0 * e, high(q - vec2(0, e)) - high(q + vec2(0, e)))); }
  void main() {
    vec2 s = mix(box.xy, box.zw, uv);
    if (flat_ == 1) {
      vec4 c = look(s, turned(s), vec3(0, 1, 0)); vec2 p = at.xy + s * at.z;
      for (int i = 0; i < 20; i++) { vec2 d = (p - trees[i].xy) / trees[i].z; float r = length(d), px = fwidth(p.x) / trees[i].z; if (r > 1.4) continue;
        vec3 crown = mix(vec3(0.86, 0.66, 0.40), vec3(1.0, 0.22, 0.10), way[i]) * (0.55 + 0.55 * max(dot(vec3(d.x, sqrt(max(0.0, 1.0 - r * r)), d.y), normalize(vec3(-0.6, 0.62, 0.5))), 0.0));
        float shade = (1.0 - sm(0.7, 1.3, length(d - vec2(0.3, -0.25)))) * 0.5; c.rgb *= 1.0 - shade; c.rgb = mix(c.rgb, crown, (1.0 - sm(1.0 - px * 1.4, 1.0, r)) * 0.94); }
      o = c; return;
    }
    // (Seen as the game's block is: 0.46 of a radian over it, five times its half side away.)
    float sn = sin(0.46), cs = cos(0.46); vec3 eye = vec3(0, 5.0 * sn, -5.0 * cs), dir = normalize(vec3(0, -sn, cs) * 5.0 + vec3(1, 0, 0) * s.x + vec3(0, cs, sn) * s.y);
    float t0 = (0.56 - eye.y) / dir.y, t1 = (-0.56 - eye.y) / dir.y, a = t0, b = t1, hit = -1.0;
    for (int i = 1; i <= 110; i++) { float t = mix(t0, t1, float(i) / 110.0); vec3 q = eye + dir * t; if (length(q.xz) < 1.05 && q.y < high(q.xz)) { b = t; for (int k = 0; k < 8; k++) { float m = 0.5 * (a + b); vec3 w = eye + dir * m; if (w.y < high(w.xz)) b = m; else a = m; } hit = b; break; } a = t; }
    vec4 c = vec4(0); float far = 1e9;
    if (hit > 0.0) { vec3 q = eye + dir * hit; float r = length(q.xz); vec4 k = look(q.xz, turned(q.xz), -dir); k.a *= 1.0 - sm(0.52, 1.0, r); c = vec4(k.rgb * k.a, k.a); far = hit; }
    // (Crowns, the far ones first being few enough to blend in any order by the nearest.)
    for (int pass = 0; pass < 20; pass++) { vec2 m = (trees[pass].xy - at.xy) / at.z; float r = length(m); if (r > 1.0) continue; float g = high(m), k = 1.0 / at.z; vec3 mid = vec3(m.x, g + trees[pass].w * k * 0.62, m.y), half_ = vec3(trees[pass].z, trees[pass].w * 0.4, trees[pass].z) * k;
      float seen = 1.0 - sm(0.55, 0.97, r); vec3 tint = mix(vec3(0.20, 0.62, 0.70), vec3(1.0, 0.45, 0.16), way[pass]);
      vec3 e = (eye - mid) / half_, d = dir / half_; float A = dot(d, d), B = dot(e, d), D = B * B - A * (dot(e, e) - 1.0);
      if (D > 0.0) { float t = (-B - sqrt(D)) / A; if (t < far) { vec3 n = normalize((e + d * t) / half_); float l = 0.4 + 0.6 * max(dot(n, normalize(vec3(-0.45, 0.8, -0.4))), 0.0), edge = sm(0.0, 0.25, D / A), al = 0.72 * seen * edge; vec3 col = tint * l + vec3(0.4, 0.9, 1.0) * 0.25 * pow(1.0 - max(dot(n, -dir), 0.0), 2.0); c = vec4(col * al, al) + c * (1.0 - al); } }
      vec2 foot = vec2(m.x, g + 0.2 * trees[pass].w * k); vec3 q = eye + dir * ((m.y - eye.z) / dir.z); float wide = 0.012; if (abs(q.x - m.x) < wide && q.y > g && q.y < foot.y + 0.08 && (m.y - eye.z) / dir.z < far) { float al = 0.6 * seen; c = vec4(tint * 0.6 * al, al) + c * (1.0 - al); } }
    o = c;
  }`;
  const glass = document.createElement('canvas'), gl = glass.getContext('webgl2', { premultipliedAlpha: true, preserveDrawingBuffer: true, antialias: false });
  const shader = (kind, src) => { const s = gl.createShader(kind); gl.shaderSource(s, src); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s)); return s; };
  const prog = gl.createProgram(); gl.attachShader(prog, shader(gl.VERTEX_SHADER, '#version 300 es\nout vec2 uv; void main() { vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1); uv = p; gl_Position = vec4(p * 2.0 - 1.0, 0, 1); }')); gl.attachShader(prog, shader(gl.FRAGMENT_SHADER, GLSL)); gl.linkProgram(prog); gl.useProgram(prog); if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog));
  const U = (n) => gl.getUniformLocation(prog, n), FINE = 2;
  const drawn = (box, w, h, flat) => { glass.width = w * FINE; glass.height = h * FINE; gl.viewport(0, 0, glass.width, glass.height); gl.uniform4f(U('at'), S.x, S.z, S.r, land(S.x, S.z)); gl.uniform4f(U('box'), ...box); gl.uniform1i(U('flat_'), flat ? 1 : 0); gl.uniform1f(U('hold'), { jumper: 4.2, teltak: 9.5 }[S.ship]); gl.uniform4fv(U('trees'), TREES.flat()); gl.uniform1fv(U('way'), TREES.map((t) => inWay(t) ? 1 : 0)); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); return glass; };

  const view = document.getElementById('view'), g = view.getContext('2d'), pics = {};
  const line = (pts, c, w, { close, dash, glow = 0, fill } = {}) => { g.save(); g.beginPath(); pts.forEach((p, i) => (i ? g.lineTo(...p) : g.moveTo(...p))); if (close) g.closePath(); if (fill) { g.fillStyle = fill; g.fill(); } g.setLineDash(dash ?? []); g.strokeStyle = c; g.lineWidth = w; g.lineJoin = 'round'; g.shadowColor = c; g.shadowBlur = glow; if (w) g.stroke(); g.restore(); };
  const word = (x, y, t, c, size, to = 'left', face = 'Chakra Petch') => { g.font = `600 ${size}px '${face}'`; g.textAlign = to; g.fillStyle = c; g.shadowColor = '#000a'; g.shadowBlur = 3; g.fillText(t, x, y); g.shadowBlur = 0; };
  const refused = () => TREES.some(inWay) || OUT[S.ship].some(([a, b]) => bare(S.x + a, S.z + b) < SEA || Math.abs(land(S.x + a, S.z + b) - land(S.x, S.z)) > 0.27 * Math.hypot(a, b) + 0.6);
  const GATE = [-15, 21];

  const jumper = () => {
    g.drawImage(pics.jumper, 0, 0, W, H);
    // (The old hologram of the picture covered by ground beside it.)
    const cover = document.createElement('canvas'); cover.width = 420; cover.height = 260; const q = cover.getContext('2d'); q.drawImage(pics.jumper, 420, 480, 215, 130, 0, 0, 420, 260); q.globalCompositeOperation = 'destination-in'; q.filter = 'blur(12px)'; q.fillRect(34, 22, 352, 206); g.drawImage(cover, 0, 0, 420, 260, 612, 418, 360, 232);
    const k = 150, foot = [792, 548], see = (x, y, z) => { const s = Math.sin(0.46), c = Math.cos(0.46), p = [x, y - 5 * s, z + 5 * c], d = -p[1] * s + p[2] * c; return [foot[0] + x * 5 / d * k, foot[1] - (p[1] * c + p[2] * s) * 5 / d * k]; };
    // (Its light, out of the sill.)
    const beam = g.createRadialGradient(792, 660, 4, 792, 640, 120); beam.addColorStop(0, 'rgba(60,220,255,0.32)'); beam.addColorStop(1, 'rgba(60,220,255,0)'); g.save(); g.beginPath(); g.moveTo(774, 668); g.lineTo(810, 668); g.lineTo(886, 578); g.lineTo(698, 578); g.closePath(); g.filter = 'blur(6px)'; g.fillStyle = beam; g.fill(); g.restore();
    const box = [-1.2, -0.8, 1.2, 0.8]; g.drawImage(drawn(box, 2.4 * k, 1.6 * k, false), foot[0] - 1.2 * k, foot[1] - 0.8 * k, 2.4 * k, 1.6 * k);
    const base = land(S.x, S.z), up = (h) => 0.5 * Math.tanh((h - base) / S.r / 0.5), on = (x, z) => see(x / S.r, up(land(S.x + x, S.z + z)) + 0.004, z / S.r), at = (x, z, h) => see(x / S.r, up(base + h), z / S.r), bad = refused(), c = bad ? '#ff6a2a' : '#7dffd2';
    const [gx, gz] = [GATE[0] - S.x, GATE[1] - S.z], gr = Math.hypot(gx, gz) / S.r; if (gr < 1) { g.globalAlpha = 1 - smooth(0.6, 1, gr); line(Array.from({ length: 28 }, (_, i) => { const e = i * Math.PI / 14; return see((gx + Math.cos(e) * 3.3) / S.r, up(land(...GATE) + 3.1 + Math.sin(e) * 3.3), gz / S.r); }), '#ffbe2e', 2.2, { close: true, glow: 4 }); g.globalAlpha = 1; }
    line(OUT.jumper.map(([a, b]) => on(a, b)), c, 1.8, { close: true, glow: 6, fill: bad ? 'rgba(255,106,42,0.28)' : 'rgba(125,255,210,0.28)' });
    line([on(0, 0), at(0, 0, S.h)], '#ffbe2e', 1.1, { dash: [2, 3] });
    // (The jumper itself, as the game has it: its outline, low and high.)
    const low = OUT.jumper.map(([a, b]) => at(a, b, S.h)), top = OUT.jumper.map(([a, b]) => at(a * 0.7, b * 0.86 - 0.3, S.h + 2.7)); for (let i = 0; i < 6; i++) { const j = (i + 1) % 6; line([low[i], low[j], top[j], top[i]], '#ffd773', 0.6, { close: true, fill: ['#a56d12', '#d2932a', '#b97d1c', '#8c5a0c', '#b97d1c', '#c98a22'][i] }); } line(top, '#ffe9ad', 0.8, { close: true, fill: '#eebb4a' });
  };

  const teltak = () => {
    const X = 1584 / 1283, H2 = 697 * X; g.fillStyle = '#000'; g.fillRect(0, 0, W, H); g.drawImage(pics.teltak, 0, 0, W, H2);
    // (Its screen under its title, in the picture.)
    const [x0, y0, x1, y1] = [479, 512, 805, 610].map((v) => v * X), w = x1 - x0, h = y1 - y0, side = w * 0.3, m = [x0, y0, w - side - 8, h];
    g.save(); g.beginPath(); g.rect(x0, y0, w, h); g.clip(); g.fillStyle = '#0a0203'; g.fillRect(x0, y0, w, h);
    const k = m[3] * 0.5 / (S.r * 0.62), half = [m[2] / 2 / k / S.r, m[3] / 2 / k / S.r]; g.drawImage(drawn([-half[0], -half[1], half[0], half[1]], m[2], m[3], true), m[0], m[1], m[2], m[3]);
    const cx = m[0] + m[2] / 2, cy = m[1] + m[3] / 2, on = (a, b) => [cx + a * k, cy - b * k], bad = refused(), c = bad ? '#ff5a3c' : '#b8f27a', [gx, gz] = [GATE[0] - S.x, GATE[1] - S.z];
    g.save(); g.beginPath(); g.rect(...m); g.clip(); line([on(gx - 3.3, gz), on(gx + 3.3, gz)], '#ffd070', 4, { glow: 6 }); line(OUT.teltak.map(([a, b]) => on(a, b)), c, 1.8, { close: true, glow: 5, fill: bad ? 'rgba(255,70,40,0.24)' : 'rgba(150,230,90,0.20)' }); line([on(-1.7, 9), on(0, 11.4), on(1.7, 9)], '#fff6e0', 1.6); g.restore();
    // (From the side: tail to the left, nose to the right.)
    const sx = x0 + w - side, reachs = 21, u = side / (2 * reachs), floor = y0 + h - 22, base = land(S.x, S.z), P = (b, up) => [sx + side / 2 + b * u, floor - (up - base) * u]; g.fillStyle = '#120405'; g.fillRect(sx, y0, side, h);
    const cut = Array.from({ length: 64 }, (_, i) => { const b = -reachs + i * 2 * reachs / 63; return P(b, land(S.x, S.z + b)); }), fade = g.createLinearGradient(0, floor - 18, 0, y0 + h); fade.addColorStop(0, 'rgba(255,125,82,0.34)'); fade.addColorStop(1, 'rgba(255,125,82,0.03)');
    line([...cut, [x0 + w, y0 + h], [sx, y0 + h]], '#000', 0, { fill: fade }); line(cut, '#ff9a6a', 1.5, { glow: 3 });
    const f = S.h, q = (pts) => pts.map(([b, a]) => P(b, base + f + a)); line(q([[-10.7, 0.7], [-10.2, 4.6], [-7, 6.4], [-1, 6.0], [6, 3.2], [12, 1.0], [11.4, 0.2], [2, 0], [-6, 0.2]]), '#f6bd4a', 1.2, { close: true, fill: 'rgba(110,64,12,0.92)' });
    for (const b of [-10, 11]) line([P(b, base + f - 0.1), P(b, land(S.x, S.z + b))], c, 1, { dash: [2, 3] });
    line([[sx - 4, y0 + 6], [sx - 4, y0 + h - 6]], 'rgba(246,189,74,0.5)', 1); g.restore();
    word(x0 + 10, y1 - 9, bad ? 'In the way' : 'Clear to land', bad ? '#ff8a72' : '#a6e06a', 13);
  };
  const draw = () => { g.setTransform(1, 0, 0, 1, 0, 0); ({ jumper, teltak })[S.ship](); };
  const held = new Set(); view.addEventListener('keydown', (e) => { held.add(e.code); if (e.code === 'KeyT') S.ship = S.ship === 'jumper' ? 'teltak' : 'jumper'; if (e.code === 'ArrowUp') S.r = Math.max(25, S.r / 2); if (e.code === 'ArrowDown') S.r = Math.min(100, S.r * 2); e.preventDefault(); }); view.addEventListener('keyup', (e) => held.delete(e.code));
  let was = 0; const beat = (now) => { const dt = Math.min(0.05, (now - was) / 1000); was = now; const on = (a, b) => (held.has(a) ? 1 : 0) - (held.has(b) ? 1 : 0); S.x += on('KeyD', 'KeyA') * 6 * dt; S.z += on('KeyW', 'KeyS') * 6 * dt; S.h = Math.max(0, S.h + on('Space', 'KeyC') * 4 * dt); if (held.size) draw(); requestAnimationFrame(beat); };
  const load = (n, src) => new Promise((r, no) => { pics[n] = new Image(); pics[n].onload = r; pics[n].onerror = no; pics[n].src = src; });
  Promise.all([load('jumper', 'displays/pictures/hover.jpg'), load('teltak', '../../teltak-plan/hud/pictures/hover.jpg'), document.fonts.load("600 12px 'Chakra Petch'")]).then(() => { draw(); window.ready = true; view.focus(); requestAnimationFrame(beat); });
  window.takeStill = (set) => { Object.assign(S, set); draw(); return view.toDataURL('image/jpeg', 0.92); };
})();
