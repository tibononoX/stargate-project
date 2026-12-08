// The night's lights behind the clouds (the owner's request, 2026-12-08: "lit from behind by the moon(s) or any skylight behind them, like
// the sun does, depending on their thickness"): the moons, a gas giant, a far companion star, each where it is drawn. Its light goes through
// what lies before it: nearly all of it through a thin edge or a veil, sent a little aside (a bright glow close round the lamp, a faint wide
// one), hardly any through a thick middle, a soft patch. lib/glDecks.ts works it out at each pixel: in the decks, by how thick they are there; and for
// all the clouds as they stand together, by how near their edge it is (a heaped cloud is a pile of parts: none of them knows its outline). Pure.
type Rgb = { r: number; g: number; b: number };

/** Where it is drawn and how big (scene px); its colour (0 to 255), how strong it is (0 to 1). */
export type CloudLamp = { x: number; y: number; r: number; color: Rgb; strength: number };

/** As many as the shader takes, the strongest first. */
export const CLOUD_LAMPS = 4;
/** How far their light goes round them, in heights of the sky: the bright glow, the wide one; how much of the wide one there is; what a thick cloud lets through. */
const GLOW = { near: 0.03, wide: 0.15, share: 0.3, thick: 0.07 } as const;

type Body = { x: number; y: number; r: number };

/** The lamps of the night; `night`: how dark it is (0 to 1: by day the sun and the sky outshine them), `height`: the sky's, px. */
export function cloudLamps(
  night: number,
  height: number,
  moons: readonly (Body & { lit: number; color: Rgb })[],
  giant: (Body & { lit: number; color: Rgb }) | null,
  stars: readonly (Body & { color: Rgb; strength: number })[],
): CloudLamp[] {
  const dark = night * night;
  if (dark < 0.01) return [];
  const up = (b: Body) => Math.min(1, Math.max(0, (height + b.r - b.y) / (2 * b.r + 0.02 * height)));
  // (A bigger moon gives more light; a thin crescent little.)
  const lamps = [
    ...moons.map((m) => ({ x: m.x, y: m.y, r: m.r, color: m.color, strength: 0.62 * dark * up(m) * m.lit ** 0.7 * Math.min(1.3, (m.r / (0.0165 * height)) ** 0.5) })),
    ...(giant ? [{ x: giant.x, y: giant.y, r: giant.r, color: giant.color, strength: 0.3 * dark * up(giant) * giant.lit ** 1.5 }] : []),
    ...stars.map((s) => ({ x: s.x, y: s.y, r: s.r, color: s.color, strength: 0.5 * dark * up(s) * Math.min(1, s.strength) ** 0.5 })),
  ];
  return lamps.filter((l) => l.strength > 0.01).sort((a, b) => b.strength - a.strength).slice(0, CLOUD_LAMPS);
}

/** How much of a lamp's light comes through a cloud `off` heights of the sky past its edge, `thin` 0 (its thick middle) to 1. As the shader has it. */
export const throughCloud = (off: number, thin: number) => {
  const far = Math.max(0, off);
  return (Math.exp(-far / GLOW.near) + GLOW.share * Math.exp(-far / GLOW.wide)) * (GLOW.thick + (1 - GLOW.thick) * thin * thin);
};

/** GLSL: the lamps' light at a place of the sky (px), through a cloud so thin. */
export const LAMPS_GLSL = `
// Where each is and how big (px), its light; how many, the sky's height.
uniform vec3 u_lampAt[${CLOUD_LAMPS}];
uniform vec3 u_lampLight[${CLOUD_LAMPS}];
uniform int u_lampCount;
uniform float u_lampSky;
vec3 lampsAt(vec2 px) {
  vec3 sum = vec3(0.0);
  for (int i = 0; i < ${CLOUD_LAMPS}; i++) {
    if (i >= u_lampCount) break;
    float far = max(0.0, length(px - u_lampAt[i].xy) - u_lampAt[i].z) / u_lampSky;
    sum += u_lampLight[i] * (exp(-far / ${GLOW.near.toFixed(3)}) + ${GLOW.share.toFixed(2)} * exp(-far / ${GLOW.wide.toFixed(3)}));
  }
  return sum;
}
float letsThrough(float thin) { return ${GLOW.thick.toFixed(2)} + ${(1 - GLOW.thick).toFixed(2)} * thin * thin; }`;
