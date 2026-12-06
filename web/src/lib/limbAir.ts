// The air round a body's limb, seen from afar (the owner's request, 2026-12-05: "make it scatter properly, depending on
// the planet's atmosphere, without costing too much"): the gas giant's and the near planets' (shared sky.ts
// `neighbourLook`). Their air scatters their sun's light: the gas's share blue (Rayleigh: much more blue than red,
// both ways alike), the haze's share in its own colour and mostly forward (Henyey-Greenstein), so a body lit from
// behind wears a bright ring, one lit from the front only a faint blue edge. The sunlight that reaches the air near
// the shadow's edge has grazed through it, reddened (a ring of sunsets); the air in the planet's shadow is dark, so as
// the sun moves off from right behind, the ring shrinks to its side. Seen from near (a giant from its moon, the owner's
// question, 2026-12-06: shouldn't the rim be invisible from close by?), the limb we see is on our side of the body, so
// with the sun behind it the air there is in its shadow too: a full ring only round a body that looks small, an arc by
// the sun round a big one, thickest and white-hot there, fading round the edge (`shadowShare`; the owner's references:
// Elite Dangerous and others, "the atmosphere lit up by the star behind it ... put in the real math"). Its glow fades
// with height (a neighbour's drawn about a hundred times thicker than real air, which is thinner than a pixel; a
// giant's some twenty times, a crisp rim a few pixels thick), and reaches a little over the disc.
// What it costs: the light along the limb is worked out here at nine points, from the far side to the sun's (`stops`),
// and the glow by height is one profile (`glowProfile`): the SVG draws them as two gradients, one masking the other
// (features/LimbGlow.tsx); the graphics card works the giant's light out per pixel (`rimLight`, lib/glGiant.ts), the
// brightest of it a light for the bloom. Pure, tested (test/limbAir.test.ts).
import { giantColor, type BodyAir, type GasGiant, type GiantAtmosphere, type GiantClouds, type Rgb } from '@stargate/shared';

/** A body's air as its limb shows it. */
export type LimbAir = {
  /** Its scale height, a share of the body's radius (as drawn: its shadow and its light go by the air as thick as that). */
  height: number;
  /** Its optical depth straight up from the surface (the haze that shows). */
  depth: number;
  /** The gas's share of its scattering (blue); the rest is its haze's. */
  rayleigh: number;
  /** Its haze's colour. */
  haze: Rgb;
  /** How much its haze scatters forward (Henyey-Greenstein g: 0 every way, 1 straight on). */
  g: number;
  /** What its gas swallows (red, green, blue), its vertical optical depth at the glow's height: a giant's methane, the red. */
  absorb?: [number, number, number];
  /** A haze layer floating above the rest: how high and how thick (scale heights over the limb), how dense against it. */
  layer?: { at: number; width: number; depth: number } | null;
  /** How fine its haze's grains (0 coarse, 1 fine: a floating layer's are, bluer). */
  fine?: number;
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

/** Jupiter's own scale height over its radius (its air's height as shared giant.ts works it out), drawn GIANT_HEIGHT thick. */
const JUPITER_HEIGHT = 2.3e-4;
const GIANT_HEIGHT = 0.0042;
/** The scattering its cloud tops add at the limb's foot (white). */
const CLOUD_DEPTH: Record<GiantClouds, number> = { ammonia: 0.1, water: 0.15, clear: 0 };
/** The gas's own scattering at the glow's height, against which the haze's counts. */
const GAS_DEPTH = 0.12;
/** Methane's vertical optical depth a scale height up in red, green and blue, an Uranus's (2.3 % of its air). */
const METHANE: [number, number, number] = [0.26, 0.07, 0.007];

/**
 * The gas giant's air as its limb shows it (shared giant.ts `giantAtmosphere`): as thick as its scale height
 * against its size (squeezed, and some twenty times thicker than a Jupiter's real air, which would be a hairline: a
 * crisp rim a few pixels thick, thinner for a heavy giant, two or three times thicker for a light Saturn or an ice
 * giant), its haze in its grains' colour over its white cloud tops (a little of its own colour in it), the gas's blue
 * against them, its methane swallowing the red (an ice giant's cyan), a haze layer floating above it now and then.
 */
export function giantAir(giant: GasGiant, air: GiantAtmosphere): LimbAir {
  const height = Math.min(0.016, Math.max(0.0025, GIANT_HEIGHT * Math.pow(air.height / JUPITER_HEIGHT, 0.4)));
  const depth = air.haze.depth + CLOUD_DEPTH[air.clouds];
  const own = hazeOf(giantColor(giant));
  const haze = { r: Math.round(air.haze.color.r * 0.75 + own.r * 0.25), g: Math.round(air.haze.color.g * 0.75 + own.g * 0.25), b: Math.round(air.haze.color.b * 0.75 + own.b * 0.25) };
  const m = air.methane / 0.023;
  return {
    height,
    depth,
    rayleigh: GAS_DEPTH / (GAS_DEPTH + depth),
    haze,
    g: 0.8 - 0.3 * air.haze.fine,
    absorb: [METHANE[0] * m, METHANE[1] * m, METHANE[2] * m],
    layer: air.layer,
    fine: air.haze.fine,
  };
}

/**
 * The lit disc's edge seen through its air (the graphics card's): its colour (0-1) and how much of the edge's
 * shading is that lit haze rather than darkness. A clear air darkens the limb; a hazy one veils it in its haze's
 * colour, through its methane (a hazy Jupiter's edge tan, an ice giant's cyan).
 */
export function limbVeil(air: LimbAir): [number, number, number, number] {
  const share = air.depth / (air.depth + 0.25);
  const a = air.absorb ?? [0, 0, 0];
  const c = [air.haze.r, air.haze.g, air.haze.b].map((v, k) => (v / 255) * Math.exp(-3.5 * a[k]!) * 0.6);
  return [c[0]!, c[1]!, c[2]!, Number((0.7 * share).toFixed(3))];
}

/** Where the air round a body's limb is in its shadow as seen from here (limbGlow works it out, shadowShare reads it). */
export type LimbShadow = {
  /** The sun's direction from the body: across the sky towards it (a sine) and towards us (a cosine). */
  sinA: number;
  cosA: number;
  /** How big the body looks: its angular radius (radians; 0 from afar). */
  radius: number;
  /** √(2H), H the air's scale height over the body's radius. */
  spread: number;
};

/** The glow of a body's limb now: its profile by height and its colour and strength along the limb. */
export type LimbGlow = {
  /** The scale height, a share of the radius. */
  height: number;
  /** The optical depth of a line of sight grazing the surface (the tangent column). */
  tangent: number;
  /** How much longer a grazing line is through the air than a straight-up one. */
  chapman: number;
  /**
   * Along the limb, from the side away from the sun (0) to the sun's (1), at nine points: red, green, blue (0 to 1) and
   * strength, its shadow in it (at a scale height up).
   */
  stops: [number, number, number, number][];
  /** What its light is made of, for the graphics card, which works it out per pixel (rimLight): its sun, its air. */
  lamp: { sun: [number, number, number]; gain: number; air: LimbAir };
  /** Where its air is in its shadow (shadowShare). */
  shadow: LimbShadow;
  /** The brightest it gets anywhere (0 to 1): what the bloom spreads round it (the graphics card's). */
  peak: number;
  /**
   * A haze layer floating above the rest (the graphics card's): where and how thick (scale heights over the limb),
   * how bright against the glow there, its colour times the glow's (its fine grains bluer, its light less reddened).
   */
  layer?: { at: number; width: number; strength: number; tint: [number, number, number] } | null;
};

/** The gas's scattering by colour (as the sky's blue), and the extinction of red, green and blue through it. */
const RAYLEIGH: [number, number, number] = [0.3, 0.55, 1];
const RAY_EXTINCTION: [number, number, number] = [0.25, 0.5, 1];
const HAZE_EXTINCTION = 0.6;
/** Its extinction of red, green and blue: its gas's and its haze's shares. */
export const extinctionOf = (air: LimbAir): [number, number, number] => RAY_EXTINCTION.map((e) => air.rayleigh * e + (1 - air.rayleigh) * HAZE_EXTINCTION) as [number, number, number];
/** How bright a glow of a given scattered light is drawn (calibrated: a giant lit from right behind, a full ring). */
const GAIN = 0.6;
/** The glow reaches this many scale heights above the limb (its floating layer the highest), and this many under it over the disc. */
export const GLOW_OUT = 9;
export const GLOW_IN = 8;

/**
 * The glow of `air` round its body now: `lit` its lit share as a faraway eye would see it (0: the sun right behind it,
 * 1: behind us; so the sun's angle from the body's centre in our sky), `sun` its sun's colour, `light` how much of that
 * light gets here (the sun's opacity, the overcast), `radius` how big the body looks (its angular radius, radians; 0:
 * far off). Null: none to see.
 *
 * Seen from near (a giant from its moon), the limb we see is a circle on our side of the body, tilted towards us by
 * its angular radius: with the sun behind the body, the air there is on its night side, the sun under its horizon by
 * as much, and a line of sight grazing it only reaches sunlit air beyond, high up, where there is little
 * (shadowShare). So a body that looks small wears a full ring with the sun right behind it (the Moon sees one round
 * the Earth in a lunar eclipse); a big one only an arc by the sun as it goes behind and comes out (from orbit,
 * astronauts see the sunset's band where the sun has just set, never a ring), the longer the higher its air reaches.
 */
export function limbGlow(air: LimbAir, lit: number, sun: Rgb, light: number, radius = 0): LimbGlow | null {
  if (light <= 0.005 || air.depth <= 0) return null;
  const h = air.height;
  const chapman = Math.sqrt(Math.PI / (2 * h));
  const tangent = air.depth * 2 * chapman;
  // The sun's direction from the body: x towards the sun across the sky, z towards us.
  const cosA = Math.min(1, Math.max(-1, 2 * lit - 1));
  const sinA = Math.sqrt(1 - cosA * cosA);
  // The limb we see is tilted towards us by the body's angular radius (none from afar): along it, the sun's height
  // over the air the eye grazes and the light's turn there to come to us (sunOver).
  const shadow: LimbShadow = { sinA, cosA, radius: Math.min(1.5, Math.max(0, radius)), spread: Math.sqrt(2 * h) };
  const glow: LimbGlow = {
    height: h,
    tangent,
    chapman,
    stops: [],
    lamp: { sun: [sun.r / 255, sun.g / 255, sun.b / 255], gain: GAIN * light, air },
    shadow,
    peak: 0,
    layer: null,
  };
  // The height it shows at: where a line of sight grazing it goes through one optical depth of it.
  const shown = Math.max(1, Math.log(tangent));
  let most = 0;
  for (let i = 0; i <= 8; i++) {
    // A point of the limb's air at that height, its part towards the sun `c` (−1 the far side, 1 the sun's).
    const c = (i / 8) * 2 - 1;
    const col = rimLight(glow, c, 1, shown);
    const top = Math.max(col[0], col[1], col[2]);
    const a = Math.min(0.95, top * shadowShare(shadow, c, shown));
    glow.stops.push(top > 1e-6 ? [col[0] / top, col[1] / top, col[2] / top, Number(a.toFixed(4))] : [0, 0, 0, 0]);
    // The most of it that shows at any height (its foot the first in the shadow, its thin top the last).
    for (let z = 0; z < GLOW_OUT; z++) {
      const l = rimLight(glow, c, 1, z);
      most = Math.max(most, Math.max(l[0], l[1], l[2]) * shadowShare(shadow, c, z) * glowProfile(glow, 1 + z * h));
    }
  }
  if (most < 0.01) return null;
  glow.peak = Number(Math.min(1, most).toFixed(3));
  // The floating layer: fine grains high up, where little of the light was reddened on its way (bluer than the glow
  // below it), seen along its own long grazing path.
  const L = air.layer;
  const fine = air.fine ?? 0.5;
  if (L) glow.layer = { at: shown + L.at - 1, width: L.width, strength: Number(Math.min(1.2, L.depth * 2.5).toFixed(3)), tint: [1 - 0.28 * fine, 1 - 0.12 * fine, 1].map((v) => Number(v.toFixed(3))) as [number, number, number] };
  return glow;
}

/**
 * The light the air `k` scale heights over the limb sends us, at `c` along the limb (−1 the far side, 1 the sun's),
 * `rho` radii from the body's centre (under 1, the air over the disc, down onto it): its sun's light reaching it
 * through the air above it (or, the sun under its horizon, grazed through the air on the way, the more of it the lower
 * the sun), reddened, scattered towards us by its gas (Rayleigh: blue, both ways alike) and its haze (Henyey-Greenstein:
 * in its own colour, mostly forward), its gas's swallowing (a giant's methane, the red) along both ways. Red, green,
 * blue; a light lit from right behind is far brighter than white (its rim thin, it shares its pixel with the dark).
 * The shader in lib/glGiant.ts is the same.
 */
export function rimLight(glow: Pick<LimbGlow, 'lamp' | 'shadow' | 'chapman'>, c: number, rho: number, k: number): [number, number, number] {
  const { sun, gain, air } = glow.lamp;
  const { u, sinE, cosT } = under(glow.shadow, c, rho);
  const pr = 0.75 * (1 + cosT * cosT);
  const g = air.g;
  const ph = (1 - g * g) / Math.pow(1 + g * g - 2 * g * cosT, 1.5);
  const density = Math.exp(-k);
  const mass = sinE >= 0 ? Math.min(glow.chapman, 1 / Math.max(sinE, 1 / glow.chapman)) : glow.chapman * (2 - Math.exp(-u * u));
  const depthToSun = air.depth * density * mass;
  // (Its methane's depth is given a scale height up.)
  const gasPath = Math.exp(1 - k) * (Math.exp(-1) * mass + glow.chapman);
  const absorb = air.absorb ?? [0, 0, 0];
  const beta = extinctionOf(air);
  const haze = [air.haze.r / 255, air.haze.g / 255, air.haze.b / 255];
  return [0, 1, 2].map((i) => sun[i]! * Math.exp(-depthToSun * beta[i]! - absorb[i]! * gasPath) * (air.rayleigh * pr * RAYLEIGH[i]! + (1 - air.rayleigh) * ph * haze[i]!) * gain) as [number, number, number];
}

/**
 * The lit share limbGlow takes for a giant `radius` big (its angular radius) whose sun is drawn `drawn` of its radii
 * from its centre, `lit` its true lit share. The sky's drawing squeezes its height, so near the giant the sun's angle
 * as drawn is not the true one: there it goes by the drawing (its angular radius times `drawn`), as the eclipse does
 * (the sun drawn behind the disc, the sky darkened, is behind it for the glow too); from three radii off, by the true
 * angle, easing between from one and a half.
 */
export function drawnLit(radius: number, drawn: number, lit: number): number {
  const near = radius * Math.max(0, drawn);
  const far = Math.acos(Math.min(1, Math.max(-1, 1 - 2 * lit)));
  const w = Math.min(1, Math.max(0, (drawn - 1.5) / 1.5));
  const angle = Math.min(Math.PI, near + (far - near) * w);
  return (1 - Math.cos(angle)) / 2;
}

/**
 * The sun's height (a sine) over the air the eye meets `rho` radii from the body's centre at `c` along the limb (−1
 * the far side, 1 the sun's), and the turn of its light there to come to us (a cosine). At the limb and above it, the
 * air a line of sight grazes, on the limb we see, tilted towards us by the body's angular radius; over the disc, the
 * air down onto its ground, which faces us the more the further in (a line of sight `beta` from the centre meets it
 * at an angle whose sine is sin(beta) over sin(radius)). The shader in lib/glGiant.ts is the same.
 */
function sunOver(shadow: LimbShadow, c: number, rho: number): { sinE: number; cosT: number } {
  const r = Math.min(1, Math.max(0, rho));
  const beta = shadow.radius * r;
  const sinI = shadow.radius < 1e-4 ? r : Math.min(1, Math.sin(beta) / Math.sin(shadow.radius));
  // The ground's normal there, its angle from the direction towards us.
  const psi = Math.asin(sinI) - beta;
  return {
    sinE: Math.sin(psi) * c * shadow.sinA + Math.cos(psi) * shadow.cosA,
    cosT: Math.sin(beta) * c * shadow.sinA - Math.cos(beta) * shadow.cosA,
  };
}

/**
 * How low the sun is under the horizon of the air the eye meets at `c` along the limb, `rho` radii out, against how
 * high that air reaches (`u`, 0: over it), the light's turn there (`w`: 1 + its cosine), and sunOver's two.
 */
function under(shadow: LimbShadow, c: number, rho = 1): { u: number; w: number; sinE: number; cosT: number } {
  const { sinE, cosT } = sunOver(shadow, c, rho);
  const w = Math.max(0.05, 1 + cosT);
  return { u: sinE >= 0 ? 0 : Math.max(1e-4, -sinE / (w * shadow.spread)), w, sinE, cosT };
}

/**
 * How much of the air a line of sight grazing the limb `k` scale heights up crosses is sunlit, at `c` along the limb
 * (−1 the far side, 1 the sun's). All of it with the sun over the horizon there. Under it, only the air beyond the
 * limb high enough to see the sun over the body: that line of sight first meets it some way past the limb, higher up
 * the lower the sun (by the square of how low, so it is soon thin air), the sooner the higher the line grazes; the
 * share of its column past that point, the air's density falling by its scale height (a Gaussian along the line: half
 * its complementary error function). Over the disc (`rho` under 1), the air down onto its ground: with the sun behind
 * the body, dark but at its very edge. The shader in lib/glGiant.ts is the same.
 */
export function shadowShare(shadow: LimbShadow, c: number, k: number, rho = 1): number {
  const { u, w } = under(shadow, c, rho);
  return u === 0 ? 1 : 0.5 * erfc(u - k / (2 * u * w));
}

/** The complementary error function (Abramowitz and Stegun 7.1.26, within 1.5e-7); the shader in lib/glGiant.ts too. */
export function erfc(x: number): number {
  const z = Math.abs(x);
  const t = 1 / (1 + 0.3275911 * z);
  const y = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429)))) * Math.exp(-z * z);
  return x >= 0 ? y : 2 - y;
}

/**
 * How much of a floating haze layer shows at `rho` radii from the body's centre: a band round the limb at its height,
 * fading smoothly either side (a Gaussian of its thickness), within the glow's reach. The shader in lib/glGiant.ts is
 * the same.
 */
export function layerProfile(glow: Pick<LimbGlow, 'height' | 'layer'>, rho: number): number {
  const L = glow.layer;
  if (!L) return 0;
  const z = (rho - 1) / glow.height;
  if (z <= 0 || z >= GLOW_OUT) return 0;
  const d = (z - L.at) / L.width;
  return L.strength * Math.exp(-0.5 * d * d) * (1 - smooth((z - (GLOW_OUT - 1)) / 1));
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
