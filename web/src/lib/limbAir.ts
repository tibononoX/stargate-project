// The air round a body's limb, seen from afar (the owner's request, 2026-12-05: "make it scatter properly, depending on
// the planet's atmosphere, without costing too much"): the gas giant's and the near planets' (shared sky.ts
// `neighbourLook`). Their air scatters their sun's light: the gas's share blue (Rayleigh: much more blue than red,
// both ways alike), the haze's share in its own colour and mostly forward (Henyey-Greenstein), so a body lit from
// behind wears a bright ring, one lit from the front only a faint blue edge. The sunlight that reaches the air near
// the shadow's edge has grazed through it, reddened (a ring of sunsets); the air in the planet's shadow is dark, so as
// the sun moves off from right behind, the ring shrinks to its side. Its glow fades with height (drawn about a
// hundred times thicker than real air, which is thinner than a pixel), and reaches a little over the disc.
// What it costs: the light along the limb is worked out here at nine points, from the far side to the sun's (`stops`),
// and the glow by height is one profile (`glowProfile`): the graphics card reads both per pixel (lib/glGiant.ts),
// the SVG draws them as two gradients, one masking the other (features/LimbGlow.tsx). Pure, tested (test/limbAir.test.ts).
import { giantColor, type BodyAir, type GasGiant, type Rgb } from '@stargate/shared';

/** A body's air as its limb shows it. */
export type LimbAir = {
  /** Its scale height, a share of the body's radius (as drawn). */
  height: number;
  /** Its optical depth straight up from the surface (the haze that shows). */
  depth: number;
  /** The gas's share of its scattering (blue); the rest is its haze's. */
  rayleigh: number;
  /** Its haze's colour. */
  haze: Rgb;
  /** How much its haze scatters forward (Henyey-Greenstein g: 0 every way, 1 straight on). */
  g: number;
};

/** The airs of BodyAir, their haze colour aside (the planet's own). */
const AIRS: Record<Exclude<BodyAir, 'none'>, Omit<LimbAir, 'haze'>> = {
  // A Mars: a thin air, its fine dust scattering forward.
  thin: { height: 0.01, depth: 0.03, rayleigh: 0.35, g: 0.65 },
  // An Earth: mostly the gas's blue.
  earthlike: { height: 0.012, depth: 0.1, rayleigh: 0.9, g: 0.6 },
  // A Venus: thick clouds and haze, high up.
  thick: { height: 0.022, depth: 0.6, rayleigh: 0.15, g: 0.75 },
  // A Titan: a deep orange haze, reaching far up.
  hazy: { height: 0.04, depth: 0.8, rayleigh: 0.1, g: 0.75 },
  giant: { height: 0.014, depth: 0.3, rayleigh: 0.3, g: 0.7 },
  'ice giant': { height: 0.016, depth: 0.25, rayleigh: 0.6, g: 0.6 },
};

/** Its haze in the body's own colour, paler (the light it scatters is the sun's, tinted). */
const hazeOf = (c: Rgb): Rgb => ({ r: Math.round(c.r + (255 - c.r) * 0.35), g: Math.round(c.g + (255 - c.g) * 0.35), b: Math.round(c.b + (255 - c.b) * 0.35) });

/** A neighbour planet's air (shared sky.ts BodyAir) with its colour; none: no glow. */
export function bodyAir(air: BodyAir, color: Rgb): LimbAir | null {
  return air === 'none' ? null : { ...AIRS[air], haze: hazeOf(color) };
}

/** The gas giant's air, by its kind (a Saturn's haze reaches higher, an ice giant's gas shows blue), in its colours. */
export function giantAir(giant: GasGiant): LimbAir {
  const base = giant.kind === 'ice' || giant.kind === 'neptunian' ? AIRS['ice giant'] : AIRS.giant;
  const tuned = giant.kind === 'saturnian' ? { height: 0.02, depth: 0.35, rayleigh: 0.25 } : giant.kind === 'neptunian' ? { rayleigh: 0.7 } : {};
  return { ...base, ...tuned, haze: hazeOf(giantColor(giant)) };
}

/** The glow of a body's limb now: its profile by height and its colour and strength along the limb. */
export type LimbGlow = {
  /** The scale height, a share of the radius. */
  height: number;
  /** The optical depth of a line of sight grazing the surface (the tangent column). */
  tangent: number;
  /** How much longer a grazing line is through the air than a straight-up one. */
  chapman: number;
  /** Along the limb, from the side away from the sun (0) to the sun's (1), at nine points: red, green, blue (0 to 1) and strength. */
  stops: [number, number, number, number][];
};

/** The gas's scattering by colour (as the sky's blue), and the extinction of red, green and blue through it. */
const RAYLEIGH: [number, number, number] = [0.3, 0.55, 1];
const RAY_EXTINCTION: [number, number, number] = [0.25, 0.5, 1];
const HAZE_EXTINCTION = 0.6;
/** How bright a glow of a given scattered light is drawn (calibrated: a giant lit from right behind, a full ring). */
const GAIN = 0.6;
/** The glow reaches this many scale heights above the limb, and this many under it over the disc. */
export const GLOW_OUT = 6;
export const GLOW_IN = 8;

/**
 * The glow of `air` round its body now: `lit` its lit share as seen (0: the sun right behind it, 1: behind us), `sun`
 * its sun's colour, `light` how much of that light gets here (the sun's opacity, the overcast). Null: none to see.
 */
export function limbGlow(air: LimbAir, lit: number, sun: Rgb, light: number): LimbGlow | null {
  if (light <= 0.005 || air.depth <= 0) return null;
  const h = air.height;
  const chapman = Math.sqrt(Math.PI / (2 * h));
  const tangent = air.depth * 2 * chapman;
  // The sun's direction from the body: x towards the sun across the sky, z towards us.
  const cosA = Math.min(1, Math.max(-1, 2 * lit - 1));
  const sinA = Math.sqrt(1 - cosA * cosA);
  // The light's turn towards us: forward (1) when the sun is behind the body.
  const cosT = -cosA;
  const pr = 0.75 * (1 + cosT * cosT);
  const g = air.g;
  const ph = (1 - g * g) / Math.pow(1 + g * g - 2 * g * cosT, 1.5);
  const beta = RAY_EXTINCTION.map((e) => air.rayleigh * e + (1 - air.rayleigh) * HAZE_EXTINCTION);
  const haze = [air.haze.r / 255, air.haze.g / 255, air.haze.b / 255];
  const sunRgb = [sun.r / 255, sun.g / 255, sun.b / 255];
  const z0 = h;
  const stops: [number, number, number, number][] = [];
  for (let i = 0; i <= 8; i++) {
    // A point of the limb's air, a scale height up, its part towards the sun `c` (−1 the far side, 1 the sun's).
    const c = (i / 8) * 2 - 1;
    const ps = (1 + z0) * c * sinA;
    const perp = Math.sqrt(Math.max(0, (1 + z0) ** 2 - ps * ps));
    let sunlit = 1;
    let depthToSun: number;
    if (ps >= 0) {
      // On the sun's side: its light comes down to it, through the air above it only.
      const mu = ps / (1 + z0);
      depthToSun = air.depth * Math.exp(-z0 / h) * Math.min(chapman, 1 / Math.max(mu, 1 / chapman));
    } else {
      // Behind the limb as the sun sees it: lit only above the shadow, by light that grazed the air on the way.
      const graze = perp - 1;
      sunlit = Math.min(1, Math.max(0, (graze / h + 1) / 2));
      depthToSun = air.depth * Math.exp(-Math.max(graze, 0) / h) * 2 * chapman;
    }
    const col = [0, 1, 2].map((k) => sunRgb[k]! * Math.exp(-depthToSun * beta[k]!) * (air.rayleigh * pr * RAYLEIGH[k]! + (1 - air.rayleigh) * ph * haze[k]!) * sunlit);
    const top = Math.max(col[0]!, col[1]!, col[2]!);
    const a = Math.min(0.95, top * GAIN * light);
    stops.push(top > 1e-6 ? [col[0]! / top, col[1]! / top, col[2]! / top, Number(a.toFixed(4))] : [0, 0, 0, 0]);
  }
  if (stops.every((s) => s[3] < 0.01)) return null;
  return { height: h, tangent, chapman, stops };
}

/**
 * How much of the glow shows at `rho` radii from the body's centre: above the limb, the air a line of sight grazes,
 * thinning with height; over the disc, the air in front of it, fading within a few scale heights. The shader in
 * lib/glGiant.ts is the same.
 */
export function glowProfile(glow: Pick<LimbGlow, 'height' | 'tangent' | 'chapman'>, rho: number): number {
  const h = glow.height;
  const z = rho - 1;
  if (z >= 0) {
    if (z >= GLOW_OUT * h) return 0;
    const fade = z <= (GLOW_OUT - 2) * h ? 1 : 1 - smooth((z - (GLOW_OUT - 2) * h) / (2 * h));
    return (1 - Math.exp(-glow.tangent * Math.exp(-z / h))) * fade;
  }
  if (z <= -GLOW_IN * h) return 0;
  const mu = Math.sqrt(Math.max(0, 1 - rho * rho));
  return (1 - Math.exp(-glow.tangent * Math.min(1, 1 / Math.max(2 * glow.chapman * mu, 1e-4)))) * Math.exp(z / (2 * h));
}

const smooth = (t: number) => {
  const x = Math.min(1, Math.max(0, t));
  return x * x * (3 - 2 * x);
};

/** The glow's colour and strength at `t` along the limb (0 the far side, 1 the sun's), between its stops. */
export function glowAt(glow: Pick<LimbGlow, 'stops'>, t: number): [number, number, number, number] {
  const x = Math.min(1, Math.max(0, t)) * 8;
  const i = Math.min(7, Math.floor(x));
  const a = glow.stops[i]!;
  const b = glow.stops[i + 1]!;
  const f = x - i;
  return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f, a[3] + (b[3] - a[3]) * f];
}
