// The air between an eye high up and the land, worked out once a frame in a small picture in place of at every pixel (2026-12-16): its eight steps along the way
// took 13 of the land's 31 ms at 37 km over World 3000 (2560 x 1440). What it lets through and the light it adds hang on three things alone for one eye: how far
// the land's point is, which way round, and how high it stands; each changes them smoothly, past the horizon too, so a picture of those three read between its
// points has them. Told by the point, not by the view's way to it: no edge at the horizon. The same steps as before (globeGlsl.ts airLight), so the same look.
// Pure, tested (test/airTable.test.ts); drawn by glSky360.ts, read by the land's once-a-pixel program (glTrial.ts), which alone has a texture to spare.

/** Its sides: ways round, distances (even by their logarithm), heights; `low`, the first height over the chart's 0, m, `each`, m apart. */
export const AIR_FAR_TABLE = { around: 96, away: 64, heights: 20, low: -3000, each: 800 } as const;
const T = AIR_FAR_TABLE;
/** Its rows: the light it adds first, then what it lets through, a block of distances a height. */
export const AIR_FAR_ROWS = 2 * T.away * T.heights;
/** So high over the ground, m, it is made and read: as high as the land is drawn once a pixel (glTrial.ts ONCE_FROM). */
export const AIR_FAR_FROM = 700;

/** The nearest and the farthest land it holds for an eye `y` m over the chart's 0 on a planet of that radius, m: straight down on its highest, to the last peak over the horizon. */
export function airReach(y: number, radius: number): [number, number] {
  const high = T.low + T.each * (T.heights - 1);
  const near = Math.max(300, y - high);
  const past = (h: number) => Math.sqrt(Math.max(0, h) * (2 * radius + Math.max(0, h)));
  return [near, Math.max(2 * near, past(y) + past(high))];
}

const f = (v: number) => (Number.isInteger(v) ? `${v}.0` : `${v}`);
/** GLSL: it read. u_farAir: its nearest and its farthest (log2, m), what its light is to be times by (the eye's opening since), whether it is this eye's (1). */
export const AIR_FAR_GLSL = `uniform highp sampler2D u_farAirs;
uniform vec4 u_farAir;
void airTo(vec3 way, float off, float high, out vec3 through, out vec3 light) {
  float round_ = atan(way.z, way.x) / 6.2831853;
  float k = 0.5 + ${f(T.away - 1)} * clamp((log2(off) - u_farAir.x) / (u_farAir.y - u_farAir.x), 0.0, 1.0);
  float h = clamp((high - ${f(T.low)}) / ${f(T.each)}, 0.0, ${f(T.heights - 1.001)});
  float h0 = floor(h);
  vec2 at0 = vec2(round_, (h0 * ${f(T.away)} + k) / ${f(AIR_FAR_ROWS)});
  vec2 at1 = at0 + vec2(0.0, ${f(T.away)} / ${f(AIR_FAR_ROWS)});
  light = u_farAir.z * mix(textureLod(u_farAirs, at0, 0.0).rgb, textureLod(u_farAirs, at1, 0.0).rgb, h - h0);
  through = mix(textureLod(u_farAirs, at0 + vec2(0.0, 0.5), 0.0).rgb, textureLod(u_farAirs, at1 + vec2(0.0, 0.5), 0.0).rgb, h - h0);
}`;

/** The program that draws it, after the world's numbers and the air's GLSL (globeGlsl.ts AIR_GLSL). */
export const AIR_FAR_FS = (world: string, air: string) => `#version 300 es
precision highp float;
precision highp int;
out vec4 o;
uniform vec4 u_farAir;
${world}
${air}
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  bool lets = p.y >= ${AIR_FAR_ROWS / 2};
  int row = lets ? p.y - ${AIR_FAR_ROWS / 2} : p.y;
  float round_ = (float(p.x) + 0.5) / ${f(T.around)} * 6.2831853;
  float off = exp2(mix(u_farAir.x, u_farAir.y, float(row % ${T.away}) / ${f(T.away - 1)}));
  float high = ${f(T.low)} + ${f(T.each)} * float(row / ${T.away});
  // (The way to a point so far and so high, by the triangle of it, the eye and the planet's middle; one too near to be so low: straight down.)
  float y = u_globe.y * R_;
  float down = ((high - y) * (2.0 * R_ + high + y) - off * off) / (2.0 * (R_ + y) * off);
  down = clamp(down, -1.0, 1.0);
  float level = sqrt(max(0.0, 1.0 - down * down));
  vec3 to = u_frame * vec3(level * cos(round_), down, level * sin(round_));
  vec3 through;
  vec3 light;
  float into = max(0.0, meets(u_frame[1], to, u_airs.z).x);
  airLight(u_frame[1] * (1.0 + u_globe.y), to, min(into, off / R_), off / R_, 8, u_globe.y < u_airs.z ? 1.7 : -1.7, through, light);
  o = vec4(lets ? through : u_farAir.z * light, 1.0);
}`;
