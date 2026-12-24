// The mockup's land and world: one set of sums, in the card's words and in the page's, so that what is seen outside, what the displays draw and what they say are the same
// ground. Kilometres; x to the east, z to the south. Made up for the page: the game's own land is its own (rust/world).
(() => {
  'use strict';
  const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t, soft = (a, b, v) => { const k = clamp((v - a) / (b - a)); return k * k * (3 - 2 * k); };
  const grain = new Uint8Array(65536); let s = 20251223; for (let i = 0; i < 65536; i++) { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; grain[i] = s >>> 24; }

  // ---------- In the card's words ----------
  const GLSL = `
    uniform sampler2D grain;
    float gr(ivec2 i) { return texelFetch(grain, i & 255, 0).r; }
    float noise(vec2 p) { vec2 i = floor(p), f = p - i; f = f * f * (3.0 - 2.0 * f); ivec2 k = ivec2(i); return mix(mix(gr(k), gr(k + ivec2(1, 0)), f.x), mix(gr(k + ivec2(0, 1)), gr(k + ivec2(1, 1)), f.x), f.y); }
    vec2 next(vec2 p) { return vec2(0.8 * p.x + 0.6 * p.y, -0.6 * p.x + 0.8 * p.y) * 2.03 + vec2(17.3, 5.1); }
    float rough(vec2 p, int n) { float a = 0.5, s = 0.0; for (int i = 0; i < n; i++) { s += a * noise(p); p = next(p); a *= 0.5; } return s; }
    float crests(vec2 p, int n) { float a = 0.5, s = 0.0, w = 1.0; for (int i = 0; i < n; i++) { float v = 1.0 - abs(2.0 * noise(p) - 1.0); v *= v; s += a * v * w; w = clamp(v * 1.7, 0.0, 1.0); p = next(p); a *= 0.5; } return s; }
    float riverX(float z) { return 3.0 + 2.2 * sin(0.31 * z) + 1.1 * sin(0.71 * z + 1.0); }
    // Its height, and whether it is water.
    vec2 landAt(vec2 p, int n) {
      float h = 0.12 + 0.62 * rough(p * 0.13, n), m = smoothstep(0.46, 0.78, noise(p * 0.043 + vec2(3.4, 7.7))), wet = 0.0;
      h += m * 1.15 * crests(p * 0.19 + 5.0, n);
      vec2 q = p - vec2(5.0, -13.0); float along = 0.964 * q.x - 0.266 * q.y, off = 0.266 * q.x + 0.964 * q.y + 0.9 * (noise(p * 0.35) - 0.5);
      h = mix(h, 0.72 + 1.75 * crests(p * 0.27 + 2.0, n), exp(-off * off / 3.6) * smoothstep(14.0, 8.0, abs(along)));
      float dv = abs(p.x - riverX(p.y)), cut = smoothstep(-21.0, -17.0, p.y); h = mix(h, 0.16, smoothstep(1.7, 0.10, dv) * cut * 0.96);
      if (dv < 0.082 && cut > 0.5) { h = mix(0.16, h, smoothstep(0.072, 0.082, dv)); wet = smoothstep(0.082, 0.070, dv); }
      float dl = length((p - vec2(-13.0, -22.0)) * vec2(0.8, 1.0)) + 2.2 * (rough(p * 0.42 + 9.0, 3) - 0.44); h = mix(0.24, h, smoothstep(3.0, 6.0, dl)); if (dl < 3.05) { h = 0.24; wet = smoothstep(3.05, 3.0, dl); }
      float dc = length(p - vec2(22.0, -37.0)); h = mix(h, 0.30 + 0.9 * exp(-pow((dc - 4.6) / 0.9, 2.0)) + 0.32 * exp(-pow(dc / 0.8, 2.0)) + 0.12 * rough(p * 0.8, n), smoothstep(7.5, 5.0, dc));
      float shore = -p.y - 60.0 + 14.0 * (rough(p * 0.06 + 3.0, 4) - 0.47); h = mix(h, -0.12, smoothstep(-4.0, 2.0, shore));
      float dv2 = length(p - vec2(20.0, -84.0)), cone = 3.35 * exp(-pow(dv2 / 6.2, 1.15)) * (1.0 - 0.14 * crests(p * 0.5, 4)) - 0.14; if (dv2 < 1.05) cone = min(cone, 2.2 + 0.7 * smoothstep(0.5, 1.05, dv2)); h = max(h, cone);
      if (h < 0.0) { h = 0.0; wet = 1.0; }
      return vec2(h, wet);
    }`;
  // The world from afar: how much land and how high (0 to 1), at a place on its ball; the same from space and in the display's globe.
  const BALL = `
    float hash3(vec3 p) { p = fract(p * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yzx + 33.33); return fract((p.x + p.y) * p.z); }
    float noise3(vec3 x) { vec3 i = floor(x), f = fract(x); f = f * f * (3.0 - 2.0 * f);
      return mix(mix(mix(hash3(i), hash3(i + vec3(1, 0, 0)), f.x), mix(hash3(i + vec3(0, 1, 0)), hash3(i + vec3(1, 1, 0)), f.x), f.y), mix(mix(hash3(i + vec3(0, 0, 1)), hash3(i + vec3(1, 0, 1)), f.x), mix(hash3(i + vec3(0, 1, 1)), hash3(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
    float many(vec3 p, int n) { float a = 0.5, s = 0.0; for (int i = 0; i < n; i++) { s += a * noise3(p); p = p * 2.03 + 7.1; a *= 0.5; } return s; }`;

  // ---------- In the page's ----------
  const gr = (i, j) => grain[(j & 255) * 256 + (i & 255)] / 255;
  const noise = (x, y) => { const i = Math.floor(x), j = Math.floor(y); let u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return mix(mix(gr(i, j), gr(i + 1, j), u), mix(gr(i, j + 1), gr(i + 1, j + 1), u), v); };
  const rough = (x, y, n) => { let a = 0.5, s = 0; for (let i = 0; i < n; i++) { s += a * noise(x, y); [x, y] = [(0.8 * x + 0.6 * y) * 2.03 + 17.3, (-0.6 * x + 0.8 * y) * 2.03 + 5.1]; a *= 0.5; } return s; };
  const crests = (x, y, n) => { let a = 0.5, s = 0, w = 1; for (let i = 0; i < n; i++) { let v = 1 - Math.abs(2 * noise(x, y) - 1); v *= v; s += a * v * w; w = clamp(v * 1.7); [x, y] = [(0.8 * x + 0.6 * y) * 2.03 + 17.3, (-0.6 * x + 0.8 * y) * 2.03 + 5.1]; a *= 0.5; } return s; };
  const riverX = (z) => 3 + 2.2 * Math.sin(0.31 * z) + 1.1 * Math.sin(0.71 * z + 1);
  const at = (x, z, n = 6) => {
    let h = 0.12 + 0.62 * rough(x * 0.13, z * 0.13, n), wet = 0; const m = soft(0.46, 0.78, noise(x * 0.043 + 3.4, z * 0.043 + 7.7)); if (m > 0) h += m * 1.15 * crests(x * 0.19 + 5, z * 0.19 + 5, n);
    const [qx, qz] = [x - 5, z + 13], along = 0.964 * qx - 0.266 * qz, off = 0.266 * qx + 0.964 * qz + 0.9 * (noise(x * 0.35, z * 0.35) - 0.5), k = Math.exp(-off * off / 3.6) * (1 - soft(8, 14, Math.abs(along))); if (k > 1e-3) h = mix(h, 0.72 + 1.75 * crests(x * 0.27 + 2, z * 0.27 + 2, n), k);
    const dv = Math.abs(x - riverX(z)), cut = soft(-21, -17, z); h = mix(h, 0.16, (1 - soft(0.1, 1.7, dv)) * cut * 0.96); if (dv < 0.075 && cut > 0.5) { h = 0.16; wet = 1; }
    const dl = Math.hypot((x + 13) * 0.8, z + 22) + 2.2 * (rough(x * 0.42 + 9, z * 0.42 + 9, 3) - 0.44); h = mix(0.24, h, soft(3, 6, dl)); if (dl < 3.05) { h = 0.24; wet = 1; }
    const dc = Math.hypot(x - 22, z + 37); if (dc < 7.5) h = mix(h, 0.3 + 0.9 * Math.exp(-(((dc - 4.6) / 0.9) ** 2)) + 0.32 * Math.exp(-((dc / 0.8) ** 2)) + 0.12 * rough(x * 0.8, z * 0.8, n), 1 - soft(5, 7.5, dc));
    const shore = -z - 60 + 14 * (rough(x * 0.06 + 3, z * 0.06 + 3, 4) - 0.47); h = mix(h, -0.12, soft(-4, 2, shore));
    const d2 = Math.hypot(x - 20, z + 84); let cone = 3.35 * Math.exp(-((d2 / 6.2) ** 1.15)) * (1 - 0.14 * crests(x * 0.5, z * 0.5, 4)) - 0.14; if (d2 < 1.05) cone = Math.min(cone, 2.2 + 0.7 * soft(0.5, 1.05, d2)); h = Math.max(h, cone);
    return h < 0 ? [0, 1] : [h, wet];
  };

  // The places on it, `wide`: how much of the land round it is shown in small, km.
  const top = (x, z, r) => { let best = [x, z, 0]; for (let i = -r; i <= r; i += r / 12) for (let j = -r; j <= r; j += r / 12) { const h = at(x + i, z + j)[0]; if (h > best[2]) best = [x + i, z + j, h]; } return best; }, m = (h) => `${Math.round(h * 1000).toLocaleString('en')} m`;
  const ridge = top(8, -13.8, 2.6), rim = top(20, -84, 1.6);
  const PLACES = [
    { n: 'River', f: 'flows north', p: [riverX(-4.6), -4.6], wide: 1.6 }, { n: 'Ridge', f: `granite · ${m(ridge[2])}`, p: ridge.slice(0, 2), wide: 3.2 }, { n: 'Lake', f: '7 km long', p: [-13, -22], wide: 6.4 },
    { n: 'Crater', f: '9 km wide', p: [22, -37], wide: 6.6 }, { n: 'Coast', f: 'cliffs', p: [-6, -60], wide: 7 }, { n: 'Volcano', f: `active · ${m(rim[2])}`, p: [20, -84], wide: 9 }, { n: 'Highlands', f: 'bare rock', p: [96, 58], wide: 9 },
  ].map((q) => ({ ...q, kind: 'place' }));
  const GATE = { n: 'Stargate', kind: 'gate', f: '', p: [-1.5, 2.1] };

  window.LAND = { GLSL, BALL, grain, at, PLACES, GATE, clamp, mix, soft };
})();
