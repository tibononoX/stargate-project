// The light the whole sky sends down to the land (docs/real-sky-plan/05, phase 1): on level ground so high, by the star's height there, per unit of the
// star's light at the planet (u_star), from the world's own air (air.ts: its gas, dust, haze and ozone), scattered once by their phases and many times
// (MANY_FS): blue under the Earth's air, reddish by day under Mars's, the twilight's own once the star has set, none without air. Bruneton and Neyret
// 2008's irradiance, the sky's half summed weighted by how steeply each way comes down. A table made once a world on the graphics card (glSky360.ts),
// its twin here for the tests, coarser. Pure.
import { airMassTable, densities, highOf, sunLeft, sunOf, takesAt, type AirLayers } from './air.ts';
import type { V3 } from './globeMap.ts';

/** Three numbers worked on in place, red, green, blue. */
type Rgb = [number, number, number];

/** The table's size: by the star's height there (its sine, finer near the horizon, as air.ts TABLE), by the height; so many ways round each way, so many steps along each. */
export const SKY_LIGHT = { sun: 64, high: 16, ways: 8, steps: 16 } as const;

/**
 * GLSL (after AIR_GLSL): the table's pass. Each pixel a place so high, the star overhead the planet's top (`u_sunAt` up), the place round from it by
 * its height's angle; the sky's half over it in ways spread as their cosine (so many, each as much), the air's light along each to its top
 * (`airLight`: the star's light as 1, no moon, no glow of its own: glSky360.ts sets them so for it).
 */
export const SKY_LIGHT_FS = (air: string) => `#version 300 es
precision highp float;
precision highp int;
out vec4 o;
${air}
void main() {
  vec2 at = (gl_FragCoord.xy - 0.5) / vec2(${SKY_LIGHT.sun - 1}.0, ${SKY_LIGHT.high - 1}.0);
  float u = 2.0 * at.x - 1.0;
  float mu = sign(u) * u * u;
  float high = max(1e-7, at.y * at.y * u_airs.z);
  vec3 up = vec3(sqrt(max(0.0, 1.0 - mu * mu)), mu, 0.0);
  vec3 from = up * (1.0 + high);
  vec3 e1 = vec3(mu, -up.x, 0.0);
  vec3 e2 = vec3(0.0, 0.0, 1.0);
  float top = 1.0 + u_airs.z;
  vec3 sum = vec3(0.0);
  for (int i = 0; i < ${SKY_LIGHT.ways}; i++) {
    for (int j = 0; j < ${SKY_LIGHT.ways}; j++) {
      float u1 = (float(i) + 0.5) / ${SKY_LIGHT.ways}.0;
      float ph = 6.2831853 * (float(j) + 0.5) / ${SKY_LIGHT.ways}.0;
      vec3 d = up * sqrt(1.0 - u1) + sqrt(u1) * (cos(ph) * e1 + sin(ph) * e2);
      float b = dot(from, d);
      float end = max(0.0, -b + sqrt(max(0.0, b * b - dot(from, from) + top * top)));
      if (end > 0.0) {
        vec3 through;
        vec3 light;
        airLight(from, d, 0.0, end, ${SKY_LIGHT.steps}, 1.7, through, light);
        sum += light;
      }
    }
  }
  o = vec4(sum * 3.1415927 / ${SKY_LIGHT.ways * SKY_LIGHT.ways}.0, 1.0);
}`;

/** GLSL (after AIR_GLSL's uniforms): the sky's light on level ground so high (radii), the star's height's sine there, per unit of the star's light. */
export const SKY_LIGHT_GLSL = `uniform sampler2D u_skyLight;
vec3 skyLightAt(float high, float sun) {
  vec2 at = vec2(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(u_airs.z, 1e-9), 0.0, 1.0)));
  return textureLod(u_skyLight, (at * vec2(${SKY_LIGHT.sun - 1}.0, ${SKY_LIGHT.high - 1}.0) + 0.5) / vec2(${SKY_LIGHT.sun}.0, ${SKY_LIGHT.high}.0), 0.0).rgb;
}`;
/** Where its columns and rows are, as the shaders read them: air.ts's (the star's height's sine from -1 to 1, finer near the horizon; the height to the air's top). */
export const skyLightSun = (column: number) => sunOf(column / (SKY_LIGHT.sun - 1));
export const skyLightHigh = (row: number, top: number) => highOf(row / (SKY_LIGHT.high - 1), top);

const phaseR = (c: number) => 0.0596831 * (1 + c * c);
const phaseCS = (g: number, c: number) => (0.1193662 * (1 - g * g) * (1 + c * c)) / ((2 + g * g) * Math.max(1e-4, 1 + g * g - 2 * g * c) ** 1.5);
const within = (x: number) => (x < 1e-3 ? 1 - 0.5 * x : (1 - Math.exp(-x)) / x);
/** So many ways round a place over its whole sphere, spread evenly (MANY_FS's). */
function sphere(n: number): V3[] {
  const out: V3[] = [];
  for (let i = 0; i < n; i++)
    for (let j = 0; j < n; j++) {
      const th = (2 * Math.PI * (i + 0.5)) / n;
      const ph = Math.acos(1 - (2 * (j + 0.5)) / n);
      out.push([Math.sin(ph) * Math.cos(th), Math.cos(ph), Math.sin(ph) * Math.sin(th)]);
    }
  return out;
}
/** The way from `from` along `d` to the air's top, or to the ground (radii), and whether it meets the ground. */
function wayOut(from: V3, d: V3, top: number): { end: number; ground: boolean } {
  const b = from[0] * d[0] + from[1] * d[1] + from[2] * d[2];
  const r2 = from[0] ** 2 + from[1] ** 2 + from[2] ** 2;
  const sg = b * b - r2 + 1;
  const ground = sg >= 0 && b < 0;
  return { end: Math.max(0, ground ? -b - Math.sqrt(sg) : -b + Math.sqrt(Math.max(0, b * b - r2 + (1 + top) ** 2))), ground };
}

/**
 * The light scattered many times, per unit of scattering (MANY_FS, coarser: `ways`² ways round, `steps` along each, the ground lit under them with an
 * albedo of 0.25), on a grid by the star's height's sine (-1 to 1) and the height (0 to the top), `size` a side.
 */
export function manyTable(a: AirLayers, size = 8, ways = 6, steps = 12): { size: number; at: (high: number, sun: number) => V3 } {
  const values = (size === 8 && ways === 6 && steps === 12 ? manyKept.get(airKey(a)) : undefined) ?? manyValues(a, size, ways, steps);
  const at = (high: number, sun: number): V3 => {
    const x = Math.min(size - 1, Math.max(0, ((sun + 1) / 2) * (size - 1)));
    const y = Math.min(size - 1, Math.max(0, (high / a.top) * (size - 1)));
    const [i, j] = [Math.min(size - 2, Math.floor(x)), Math.min(size - 2, Math.floor(y))];
    const [fx, fy] = [x - i, y - j];
    const v = (ii: number, jj: number) => values[jj * size + ii]!;
    return [0, 1, 2].map((c) => (v(i, j)[c]! * (1 - fx) + v(i + 1, j)[c]! * fx) * (1 - fy) + (v(i, j + 1)[c]! * (1 - fx) + v(i + 1, j + 1)[c]! * fx) * fy) as Rgb;
  };
  return { size, at };
}

/**
 * An air as a key: the same numbers, the same air, whichever object holds them (another world's made ahead, then its own once placed: docs/ONE_SYSTEM_PLAN.md
 * phase 3).
 */
export const airKey = (a: AirLayers): string => JSON.stringify(a);
/** The many-times-scattered light's numbers kept by air (manyTable's own size), made ahead for another world's (airWorker.ts: world.ts airAhead). */
const manyKept = new Map<string, V3[]>();
export const keepMany = (a: AirLayers, values: V3[], mass: Float32Array | null = null): void => {
  manyKept.set(airKey(a), values);
  if (mass) massKept.set(airKey(a), mass);
};
/** And how its sun comes through it and sets (air.ts airMassTable), worked out aside with them, else now. */
const massKept = new Map<string, Float32Array>();
export const massTable = (a: AirLayers): Float32Array => massKept.get(airKey(a)) ?? airMassTable(a);
/** Whether they are kept for an air (manyTable's own size). */
export const manyHeld = (a: AirLayers): boolean => manyKept.has(airKey(a));

/** manyTable's numbers, `size` by `size`, by the star's height's sine and the height: some half a second for an air, worked out once. */
export function manyValues(a: AirLayers, size = 8, ways = 6, steps = 12): V3[] {
  const values: V3[] = [];
  const dirs = sphere(ways);
  for (let j = 0; j < size; j++)
    for (let i = 0; i < size; i++) {
      const mu = -1 + (2 * i) / (size - 1);
      const high = Math.max(1e-7, (j / (size - 1)) * a.top);
      const sun: V3 = [Math.sqrt(Math.max(0, 1 - mu * mu)), mu, 0];
      const from: V3 = [0, 1 + high, 0];
      const second: Rgb = [0, 0, 0];
      const back: Rgb = [0, 0, 0];
      for (const d of dirs) {
        const { end, ground } = wayOut(from, d, a.top);
        const dt = end / steps;
        const thr: Rgb = [1, 1, 1];
        const light: Rgb = [0, 0, 0];
        const sends: Rgb = [0, 0, 0];
        for (let k = 0; k < steps; k++) {
          const p: V3 = [d[0] * (k + 0.5) * dt, 1 + high + d[1] * (k + 0.5) * dt, d[2] * (k + 0.5) * dt];
          const r = Math.hypot(...p);
          const h = Math.max(0, r - 1);
          const n = densities(a, h);
          const ext = takesAt(a, n);
          const left = sunLeft(a, h, (p[0] * sun[0] + p[1] * sun[1]) / r);
          for (let c = 0; c < 3; c++) {
            const scatter = a.gasScatters[c]! * n[0] + a.dustScatters[c]! * n[1] + a.hazeScatters[c]! * n[2];
            const w = within(ext[c]! * dt) * dt;
            light[c] = light[c]! + thr[c]! * left[c]! * scatter * 0.0795775 * w;
            sends[c] = sends[c]! + thr[c]! * scatter * w;
            thr[c] = thr[c]! * Math.exp(-ext[c]! * dt);
          }
        }
        if (ground) {
          const g: V3 = [d[0] * end, 1 + high + d[1] * end, d[2] * end];
          const r = Math.hypot(...g);
          const lit = (g[0] * sun[0] + g[1] * sun[1]) / r;
          const left = sunLeft(a, 0, lit);
          for (let c = 0; c < 3; c++) light[c] = light[c]! + (thr[c]! * left[c]! * Math.max(0, lit) * 0.25) / Math.PI;
        }
        for (let c = 0; c < 3; c++) {
          second[c] = second[c]! + light[c]! / dirs.length;
          back[c] = back[c]! + sends[c]! / dirs.length;
        }
      }
      values.push(second.map((s, c) => s / (1 - Math.min(back[c]!, 0.95))) as Rgb);
    }
  return values;
}

/**
 * The sky's light on level ground `high` up (radii), the star's height's sine `sun` there, per unit of the star's light: SKY_LIGHT_FS's, coarser
 * (`ways`² ways over the sky's half, `steps` along each; the light scattered many times from `many`).
 */
export function skyLightAt(a: AirLayers, high: number, sun: number, many = manyTable(a), ways = 6, steps = 12): V3 {
  const mu = sun;
  const up: V3 = [Math.sqrt(Math.max(0, 1 - mu * mu)), mu, 0];
  const from: V3 = up.map((v) => v * (1 + high)) as Rgb;
  const e1: V3 = [mu, -up[0], 0];
  const sum: Rgb = [0, 0, 0];
  for (let i = 0; i < ways; i++)
    for (let j = 0; j < ways; j++) {
      const u1 = (i + 0.5) / ways;
      const ph = (2 * Math.PI * (j + 0.5)) / ways;
      const [cz, s] = [Math.sqrt(1 - u1), Math.sqrt(u1)];
      const d: V3 = [up[0] * cz + s * Math.cos(ph) * e1[0], up[1] * cz + s * Math.cos(ph) * e1[1], s * Math.sin(ph)];
      const { end } = wayOut(from, d, a.top);
      if (end <= 0) continue;
      // (Closer steps near the place, where its air is thickest: airLight's lean of 1.7.)
      const thr: Rgb = [1, 1, 1];
      let before = 0;
      const c = d[1];
      for (let k = 0; k < steps; k++) {
        const to = ((k + 1) / steps) ** 1.7;
        const dt = (to - before) * end;
        const t = ((before + to) / 2) * end;
        before = to;
        const p: V3 = [from[0] + d[0] * t, from[1] + d[1] * t, from[2] + d[2] * t];
        const r = Math.hypot(...p);
        const h = Math.max(0, r - 1);
        const n = densities(a, h);
        const ext = takesAt(a, n);
        const sunThere = p[1] / r;
        const left = sunLeft(a, h, sunThere);
        const m = many.at(h, sunThere);
        for (let ch = 0; ch < 3; ch++) {
          const [sg, sd, sh] = [a.gasScatters[ch]! * n[0], a.dustScatters[ch]! * n[1], a.hazeScatters[ch]! * n[2]];
          const S = left[ch]! * (sg * phaseR(c) + sd * phaseCS(a.dustG[ch]!, c) + sh * phaseCS(a.hazeG, c)) + m[ch]! * (sg + sd + sh);
          sum[ch] = sum[ch]! + thr[ch]! * S * within(ext[ch]! * dt) * dt;
          thr[ch] = thr[ch]! * Math.exp(-ext[ch]! * dt);
        }
      }
    }
  return sum.map((v) => (v * Math.PI) / (ways * ways)) as Rgb;
}
