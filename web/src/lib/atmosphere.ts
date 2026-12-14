// The sky, computed from the atmosphere: single scattering in a uniform layer, for three wavelengths
// (red 680 nm, green 550 nm, blue 440 nm). Rayleigh scattering by the gases (∝ 1/λ⁴, stronger for CO₂,
// CH₄, SO₂, weaker per bar for heavy air), absorption (CH₄ eats red, SO₂ blue, ozone from O₂ some
// green: the blue hour), and Mie-like dust (Mars: butterscotch sky, blue sunsets) and haze (Titan:
// orange). The star is a blackbody seen by an eye that adapted to the Sun. A handful of exp() per frame:
// cheap enough for phones, and recomputed every few seconds only.
import { meanMolarMass, normalizedGases, type Environment, type Rgb, type SkyClock } from '@stargate/shared';

type V3 = [number, number, number];

const LAMBDA: V3 = [680e-9, 550e-9, 440e-9];
/** Vertical Rayleigh optical depth of Earth's air at 1 bar. */
const RAYLEIGH_EARTH: V3 = [0.04, 0.097, 0.236];
/** Rayleigh cross-section of each gas, relative to N₂ (∝ (n − 1)²). */
const SCATTER = { n2: 1, o2: 0.87, ar: 0.86, co2: 2.5, ch4: 2.2, h2o: 0.6, so2: 5 };
const EARTH_SCATTER = 0.78 * 1 + 0.21 * 0.87 + 0.0093 * 0.86;
/** Absorption per unit column, per gas (CH₄ bands in the red, SO₂ in the violet, H₂O a little red). */
const ABSORB = { ch4: [2, 0.25, 0.01] as V3, so2: [0, 0.4, 8] as V3, h2o: [2, 0.1, 0] as V3 };
/** Ozone (made from O₂ by sunlight): the Chappuis band, Earth's amount. */
const OZONE: V3 = [0.015, 0.035, 0.002];
export const DUST_ALBEDO: V3 = [0.97, 0.85, 0.6];
/** Forward scattering per channel: dust sends blue light forward the most (Mars's blue sunsets). */
export const DUST_G: V3 = [0.62, 0.7, 0.8];
export const HAZE_ALBEDO: V3 = [0.95, 0.72, 0.42];
export const HAZE_G = 0.6;
/** How bright airglow and starlight are: the darkest a sky with air gets (its luminance, the same on every world). */
export const NIGHT_GLOW_LUM = 0.2126 * 0.00005 + 0.7152 * 0.00008 + 0.0722 * 0.0002;
/** The colour each gas glows at night, and dust, haze and starlight (the owner's choice: the night from the air). */
const GLOW_HUES = {
  // Excited oxygen atoms: the green 557.7 nm line, with some of the red 630 nm one (the brightest glow, so a
  // share of oxygen counts six times).
  o2: [0.55, 1, 0.5] as V3,
  // A CO₂ world's night sky is ruddy, as its dust; methane and photochemical haze glow orange.
  co2: [1, 0.55, 0.4] as V3,
  ch4: [1, 0.65, 0.3] as V3,
  so2: [1, 0.9, 0.4] as V3,
  // Nitrogen's bands are blue-violet; water's hydroxyl glow is red.
  n2: [0.6, 0.6, 1] as V3,
  ar: [0.6, 0.6, 1] as V3,
  h2o: [1, 0.6, 0.5] as V3,
  haze: [1, 0.7, 0.35] as V3,
  dust: [0.9, 0.7, 0.5] as V3,
  starlight: [0.8, 0.85, 1] as V3,
};

/**
 * The colour of a world's night sky: its air's own glow (green over oxygen, ruddy over CO₂, orange under
 * haze, blue-violet over nitrogen), with starlight, kept as dark as ever. A colour of luminance 1.
 */
export function nightGlow(atmosphere: Environment['atmosphere']): V3 {
  const x = normalizedGases(atmosphere);
  const parts: [V3, number][] = [
    ...(['o2', 'co2', 'ch4', 'so2', 'n2', 'ar', 'h2o'] as const).map((g): [V3, number] => [GLOW_HUES[g], x[g] * (g === 'o2' ? 6 : 1)]),
    [GLOW_HUES.haze, atmosphere.haze * 1.5],
    [GLOW_HUES.dust, atmosphere.dust * 0.8],
    [GLOW_HUES.starlight, 0.35],
  ];
  const total = parts.reduce((t, [, w]) => t + w, 0);
  const mixed = map3((c) => parts.reduce((t, [hue, w]) => t + hue[c] * w, 0) / total);
  const l = lum(mixed);
  return map3((c) => mixed[c] / l);
}
const EXPOSURE = 98;
/** The land's, so that its days are as bright as the owner knows them. */
const LAND_EXPOSURE = 1.1;

const RAD = Math.PI / 180;
const clamp = (x: number, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, x));
export const smoothstep = (a: number, b: number, x: number) => {
  const t = clamp((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const map3 = (f: (c: 0 | 1 | 2) => number): V3 => [f(0), f(1), f(2)];
const lum = (v: V3) => 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2];

export type Optics = {
  rayleigh: V3;
  absorb: V3;
  dust: V3;
  haze: V3;
  extinction: V3;
  pressure: number;
  /**
   * Longest sun path used: in a thick or dusty sky, light scattered many times still arrives along
   * shorter paths, which single scattering alone misses (it would turn a Martian sunset black).
   */
  maxPath: number;
  /** 0 clear to 1 opaque: under a thick sky, brightness follows the sun's height (the light diffuses). */
  thick: number;
  /** The share of `absorb` that is ozone (the 3D world's air lays it in a layer of its own, high up: src/tuner/camera/air.ts). */
  ozone: V3;
};

export function optics(atmosphere: Environment['atmosphere']): Optics {
  const x = normalizedGases(atmosphere);
  const p = atmosphere.pressure;
  const column = p * (29 / meanMolarMass(atmosphere));
  const scatter = (x.n2 * SCATTER.n2 + x.o2 * SCATTER.o2 + x.ar * SCATTER.ar + x.co2 * SCATTER.co2 + x.ch4 * SCATTER.ch4 + x.h2o * SCATTER.h2o + x.so2 * SCATTER.so2) / EARTH_SCATTER;
  const rayleigh = map3((c) => RAYLEIGH_EARTH[c] * column * scatter);
  const ozone = (x.o2 / 0.209) * Math.min(1, column);
  const absorb = map3((c) => column * (x.ch4 * ABSORB.ch4[c] + x.so2 * ABSORB.so2[c] + x.h2o * ABSORB.h2o[c]) + ozone * OZONE[c]);
  // Dust and haze need air to stay up.
  const lofted = smoothstep(0, 0.004, p);
  const dust = map3((c) => atmosphere.dust * 1.2 * lofted * [0.9, 1, 1.1][c]!);
  const haze = map3((c) => atmosphere.haze * 3 * smoothstep(0, 0.05, p) * [0.6, 1, 1.6][c]!);
  const extinction = map3((c) => rayleigh[c] + absorb[c] + dust[c] + haze[c]);
  const mean = (extinction[0] + extinction[1] + extinction[2]) / 3;
  return { rayleigh, absorb, dust, haze, extinction, pressure: p, maxPath: Math.min(40, 6 / Math.max(1e-6, mean)), thick: smoothstep(0.5, 3, mean), ozone: map3((c) => ozone * OZONE[c]) };
}

/** Relative air mass at an altitude in degrees (Kasten and Young); the horizon's ≈ 38. */
export function airMass(altitude: number): number {
  const a = Math.max(0, altitude);
  return 1 / (Math.sin(a * RAD) + 0.50572 * Math.pow(a + 6.07995, -1.6364));
}

function planck(lambda: number, t: number): number {
  return 1 / (Math.pow(lambda, 5) * (Math.exp(0.014388 / (lambda * t)) - 1));
}

/** The star's colour outside the air, white-balanced on the Sun, luminance 1. */
export function starColor(temperature: number): V3 {
  const rgb = map3((c) => planck(LAMBDA[c], temperature) / planck(LAMBDA[c], 5778));
  const l = lum(rgb);
  return map3((c) => rgb[c] / l);
}

const rayleighPhase = (cos: number) => (3 / (16 * Math.PI)) * (1 + cos * cos);
const hgPhase = (g: number, cos: number) => (1 - g * g) / (4 * Math.PI * Math.pow(1 + g * g - 2 * g * cos, 1.5));

/**
 * Light scattered towards the eye from a view `elevation` degrees up, at `cosTheta` from the light, the
 * light (irradiance `e`) being `lightAltitude` degrees up. Single scattering in a uniform slab, plus a
 * flat term for the light scattered many times (what whitens thick skies).
 */
function radiance(o: Optics, e: V3, lightAltitude: number, elevation: number, cosTheta: number): V3 {
  const mv = airMass(elevation);
  // Light reaching high up (what the upper sky scatters) has crossed less air than light near the ground.
  const ms = Math.min(o.maxPath, airMass(lightAltitude) * (0.35 + 0.65 * (1 - Math.sin(Math.max(0, elevation) * RAD))));
  return map3((c) => {
    const t = o.extinction[c];
    if (t < 1e-7) return 0;
    const phase =
      o.rayleigh[c] * rayleighPhase(cosTheta) +
      o.dust[c] * DUST_ALBEDO[c] * hgPhase(DUST_G[c], cosTheta) +
      o.haze[c] * HAZE_ALBEDO[c] * hgPhase(HAZE_G, cosTheta);
    const path = Math.abs(mv - ms) < 1e-3 ? t * mv * Math.exp(-t * mv) : (mv / (mv - ms)) * (Math.exp(-t * ms) - Math.exp(-t * mv));
    const scattered = o.rayleigh[c] + o.dust[c] * DUST_ALBEDO[c] + o.haze[c] * HAZE_ALBEDO[c];
    // Light scattered many times: coloured by the air's albedo, it fills thick skies (Titan, Venus).
    const multiple = 0.03 * (scattered / t) * (1 - Math.exp(-scattered)) * Math.exp(-1.66 * o.absorb[c]) * Math.max(0.05, Math.sin(Math.max(0, lightAltitude) * RAD));
    return e[c] * ((phase / t) * path + multiple);
  });
}

/** Sunlight below the horizon still lights the air above for a while (twilight ends at −18°). */
const twilight = (altitude: number) => (altitude >= 0 ? 1 : Math.exp(altitude * 0.55));

function irradiance(env: Environment, altitude: number, o?: Optics): V3 {
  const star = starColor(env.star.temperature);
  const diffused = o ? 1 - o.thick + o.thick * Math.pow(Math.max(0.02, Math.sin(Math.max(0, altitude) * RAD)), 0.7) : 1;
  const k = env.star.insolation * twilight(altitude) * diffused;
  return map3((c) => star[c] * k);
}

/**
 * The light on the ground (and on the gate), linear: the sun's direct light after crossing the air (it
 * reddens as the path lengthens), plus the light of the whole sky dome: radiance sampled at three heights
 * towards, across and away from the sun, weighted by the solid angle and the angle onto the ground
 * (irradiance = ∫ L cos θ dΩ). Under cloud, the direct light the clouds stop comes back as diffuse light,
 * coloured by the sun and the clouds.
 */
/**
 * How much of the sun's disc is above the horizon, 0 to 1, as drawn (its radius on the screen, over the sky's
 * height there: lib/skyProjection.ts; a full-size screen's horizon is about 500 px high).
 */
export function sunAbove(env: Environment, altitude: number): number {
  const radius = sunRadius(env) / (0.95 * 500);
  const h = Math.max(-1, Math.min(1, Math.sin(altitude * RAD) / radius));
  return 1 - (Math.acos(h) - h * Math.sqrt(1 - h * h)) / Math.PI;
}

/** How bare of air a world is, 0 (air enough to scatter light) to 1 (none: no twilight, no light but the sun's). */
const bareness = (o: Optics) => 1 - smoothstep(0, 0.02, o.pressure);

function groundLight(o: Optics, env: Environment, altitude: number): V3 {
  const e = irradiance(env, altitude, o);
  const ms = airMass(altitude);
  // Low sun: the land's slopes and faces still catch it (the warm light of sunset). With no air, nothing
  // scatters it: the land, the gate and the stones facing us take the sun's whole light while it is up, as
  // much of it as its disc still shows above the horizon as it sets, none once it has gone.
  const bare = bareness(o);
  const facing =
    (Math.max(0, Math.sin(altitude * RAD)) + 0.12 * smoothstep(-3, 2, altitude) * (1 - smoothstep(10, 25, altitude))) * (1 - bare) + sunAbove(env, altitude) * bare;
  const clouds = env.atmosphere.clouds * Math.min(1, o.pressure * 4);
  const cover = 1 - Math.exp(-1.6 * clouds);
  const through = map3((c) => Math.exp(-o.extinction[c] * Math.min(ms, o.maxPath)));
  const direct = map3((c) => e[c] * through[c] * facing);
  const sinH = Math.sin(altitude * RAD);
  const cosH = Math.cos(altitude * RAD);
  const dome: V3 = [0, 0, 0];
  let weights = 0;
  for (const el of [12, 40, 72]) {
    // A band of sky at this height: solid angle ∝ cos(el), falls on the ground at sin(el).
    const w = Math.cos(el * RAD) * Math.sin(el * RAD);
    for (const az of [0, 90, 180]) {
      const cosTheta = Math.sin(el * RAD) * sinH + Math.cos(el * RAD) * cosH * Math.cos(az * RAD);
      const l = radiance(o, e, altitude, el, cosTheta);
      const share = az === 90 ? 2 : 1; // across the sun counts twice (left and right)
      for (const c of [0, 1, 2] as const) dome[c] += l[c] * w * share;
      weights += w * share;
    }
  }
  const sky = map3((c) => (dome[c] / weights) * Math.PI);
  // Clouds: some of the direct light is lost upwards, the rest scatters down, grey-white.
  const lum3 = (v: V3) => 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2];
  const diffuse = lum3(direct) * cover * 0.55;
  return map3((c) => direct[c] * (1 - cover) + sky[c] * (1 - 0.5 * cover) + diffuse * (0.85 * through[c] / Math.max(1e-6, lum3(through)) * 0.5 + 0.5));
}

/** How bright a world's air is as the eye sees it by day: what its light is multiplied by (`skyLook`'s `tone`), for its air seen from anywhere (the 3D world's, from space). */
export const skyExposure = (env: Environment) => EXPOSURE * clamp(Math.pow(EARTH_NOON_SKY / Math.max(1e-9, noonSky(optics(env.atmosphere), env)), 0.8), 0.3, 200);
/** The sun's light on level ground and the sky's, as a share of that world's noon, each colour by itself: not as an eye used to it sees it. */
export function plainLight(env: Environment, altitude: number): V3 {
  const o = optics(env.atmosphere);
  const [lit, noon] = [groundLight(o, env, altitude), lum(groundLight(o, env, 60))];
  return map3((c) => (lit[c] / Math.max(1e-9, noon)) * (lum(EARTH_NOON_LIGHT) / EARTH_NOON_LIGHT[c]));
}

const EARTH: Environment = {
  biome: 'plains',
  detail: 0.5,
  sky: 'atmosphere',
  atmosphere: { pressure: 1, gases: { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0.05, haze: 0, clouds: 0 },
  star: { temperature: 5778, insolation: 1 },
  day: { minutes: 30, offset: 0, latitude: 0 },
  moons: 0,
  mount: 'ramp',
};
const EARTH_NOON_LIGHT = groundLight(optics(EARTH.atmosphere), EARTH, 60);
/** The reference brightness: the sky 32° up, away from a sun 60° up. */
const AWAY_32_60 = Math.sin(32 * RAD) * Math.sin(60 * RAD) + Math.cos(32 * RAD) * Math.cos(60 * RAD) * Math.cos(150 * RAD);
const noonSky = (o: Optics, env: Environment) => lum(radiance(o, irradiance(env, 60, o), 60, 32, AWAY_32_60));
const EARTH_NOON_SKY = noonSky(optics(EARTH.atmosphere), EARTH);
/** A full Moon 50° up on Earth: its light's share of the land's (as `skyLook` adds moonlight), the aurora's unit. */
const FULL_MOON = (() => {
  const o = optics(EARTH.atmosphere);
  return 0.003 * Math.sin(50 * RAD) * lum(radiance(o, irradiance(EARTH, 30, o), 50, 30, 0)) * 1.2;
})();

/**
 * A close pair's second sun, for `skyLook`; `hidden`: how much of its disc the first sun (in front of it), the giant
 * or a moon covers (0-1), its light cut by as much.
 */
export type SecondSun = { altitude: number; temperature: number; share: number; first: number; hidden?: number };

/** How far the sun has risen from one altitude to another, degrees, 0 to 1; a close pair's two, together. */
export type Risen = (from: number, to: number) => number;

type SunBody = { altitude: number; across: number; ahead: number };
/** How much light a sun gives, for where both suns' comes from: its share, what of it shows, how far it is up. */
const sunGives = (share: number, left: number, altitude: number) => share * left * (0.005 + smoothstep(-8, 6, altitude));

/**
 * Where the sunlight comes from, for what takes one sun only (the clouds, the smoke, the snow, the character): a close pair's
 * light adds up, from between the two, nearer to the one that gives more. `hidden`: how much of the second's disc is covered,
 * `eclipsed` of the first's; `shows`: how much of their light does, 0 to 1. A lone sun: itself.
 */
export function bothSuns(first: SunBody, eclipsed: number, second: (SunBody & { share: number; hidden: number }) | null): SunBody & { shows: number } {
  if (!second) return { altitude: first.altitude, across: first.across, ahead: first.ahead, shows: 1 - eclipsed };
  const share = 1 - second.share;
  const a = sunGives(share, 1 - 0.98 * eclipsed, first.altitude);
  const b = sunGives(second.share, 1 - 0.98 * second.hidden, second.altitude);
  const to = (one: number, other: number) => (one * a + other * b) / (a + b);
  const way = [to(first.across, second.across), to(Math.sin(first.altitude * RAD), Math.sin(second.altitude * RAD)), to(first.ahead, second.ahead)] as const;
  const long = Math.hypot(...way) || 1;
  return {
    altitude: Math.asin(Math.max(-1, Math.min(1, way[1] / long))) / RAD,
    across: way[0] / long,
    ahead: way[2] / long,
    shows: Math.min(1, (share * (1 - eclipsed) + second.share * (1 - second.hidden)) / Math.max(share, second.share)),
  };
}

/** An aurora's light on the land: its colour, and how bright, in full Moons (lib/aurora.ts auroraGlow). */
export type AuroraShine = { color: Rgb; strength: number };

export type SkyLook = {
  /** The sky, top to horizon, as CSS stops placed in % of the horizon height. */
  stops: { color: string; at: number }[];
  /** Painted planets: how much of the computed sky shows over the painted one (twilight and night). */
  computedOpacity: number;
  /** The glow around the sun (or where it set), two colours with alpha. */
  glow: { inner: string; outer: string };
  /** The glow round a close pair's second sun (or where it set), its share of it; none alone. */
  glow2: { inner: string; outer: string } | null;
  /**
   * The sun: a light source, always far brighter than the sky round it. `core` its overexposed face (near
   * white, tinted only by the air it shines through: pale yellow at sunset), `color` the colour the air leaves
   * its light, `corona` the tight glare round the disc (between the two), `bloom` the wider one.
   */
  sun: {
    color: string;
    core: string;
    corona: string;
    opacity: number;
    radius: number;
    bloom: string;
    /** The colour of the sunlight on the clouds: `color`, or both suns' together; and whether any of it is there (as `opacity`). */
    cast: string;
    shows: number;
    /** How much of its light still reaches the clouds (0 to 1), by the sky it lights: hardly any through a very thick air at dusk. */
    reach: number;
  };
  /** Multiplied onto the land: white at an Earth noon. */
  light: Rgb;
  /**
   * The sky shining off the land at a low sun (the owner, 2026-12-06: a vivid sky should colour the ground more): its own
   * colour laid over everything that stands there, as much as `amount`. Dark ground, whose own colour takes no tint,
   * reflects the sky at the low angle one sees it from. Null by day and by night.
   */
  wash: { color: Rgb; amount: number } | null;
  /** Colour of the far air, and how much of it veils the far hills. */
  horizon: Rgb;
  aerial: number;
  /**
   * The colour the far land fades into, where it isn't the far air lit by the day (`horizon` × `light`): under the
   * sea, the water's own, which shines in the depths however little of the day reaches the floor (lib/realms.ts).
   */
  veil?: Rgb;
  stars: number;
  overcast: { color: string; opacity: number };
  cloud: Rgb;
  /** 0 full day, 1 full night: emissive details (lava, crystals, fireflies) show more at night. */
  night: number;
  /**
   * A close pair's suns: each one's light on flat ground (linear, before the eye adapts: only their ratio and colour
   * count), so a face turned to one and away from the other takes the one's light in its colour (PlanetScene's faces).
   */
  pair?: { first: [number, number, number]; second: [number, number, number] };
};

const toByte = (v: number) => Math.round(clamp(v) * 255);
const css = (v: V3, a = 1) => (a >= 1 ? `rgb(${toByte(v[0])}, ${toByte(v[1])}, ${toByte(v[2])})` : `rgba(${toByte(v[0])}, ${toByte(v[1])}, ${toByte(v[2])}, ${a.toFixed(3)})`);

const planetCache = new WeakMap<Environment['atmosphere'], { noonSky: number; noonLight: V3 }>();

/** The look of a planet's sky at a moment of its day. */
/**
 * A gas giant's light, for `skyLook`: how much of it is lit (0-1), its radius in the sky (px on a full-size
 * screen; a moon is 11 × its size), its altitude, and its colour (0-255).
 */
export type GiantShine = { lit: number; radius: number; altitude: number; color: { r: number; g: number; b: number } };

/** The sun's radius in the sky (px on a full-size screen), from the star's brightness and colour. */
export function sunRadius(env: Environment): number {
  return clamp(16 * Math.sqrt(env.star.insolation) * Math.pow(5778 / env.star.temperature, 2), 5, 90);
}

/**
 * The sun's drawn radius (px) from its real apparent size (shared sky.ts: the Sun's from Earth = 1, 16 px): a white
 * dwarf small, a red giant huge, a neutron star's a point; without one, as a main-sequence star of its light.
 */
export function sunRadiusOf(env: Environment, size?: number): number {
  if (size === undefined) return sunRadius(env);
  return size <= 0 ? 2.5 : clamp(16 * size, 3, 90);
}

/**
 * `eclipsed`: how much of the sun's disc a gas giant or a moon covers (0-1): its light, on the sky and on the
 * land, is cut by as much, and the day counts as night by as much (stars, glowing details).
 */
export function skyLook(
  env: Environment,
  clock: SkyClock,
  giant: GiantShine | null = null,
  eclipsed = 0,
  aurora: AuroraShine | null = null,
  /** The sun's real apparent size (shared sky.ts `sunSize`); absent: as a main-sequence star's. */
  sunSize?: number,
  /** Other lights of the night: a far companion star, a near neighbour planet (in full Moons, as the aurora's). */
  lights: AuroraShine[] = [],
  /**
   * A close pair's second sun (shared sky.ts): its altitude, its colour (K), its share of the starlight (the first sun
   * keeps the rest, in its own colour `first`). Each lights the sky and the land from where it stands: one may be up
   * while the other has set.
   */
  second: SecondSun | null = null,
): SkyLook {
  // A trace stays at totality (light scattered in from beyond the shadow: a twilight all round).
  const sunLeft = 1 - 0.98 * clamp(eclipsed);
  const o = optics(env.atmosphere);
  const h = clock.sun.altitude;
  let cached = planetCache.get(env.atmosphere);
  if (!cached) {
    cached = {
      noonSky: noonSky(o, env),
      noonLight: groundLight(o, env, 60),
    };
    planetCache.set(env.atmosphere, cached);
  }
  // Day and night: with air, a long twilight; with none, day while the sun shows, night the moment it is gone.
  const bare = bareness(o);
  // Each sun's share of the light, in its own colour (a lone sun: all of it, the planet's light's colour).
  const share = second ? 1 - second.share : 1;
  const envOf = (temperature: number, part: number): Environment => ({ ...env, star: { temperature: Math.min(15000, Math.max(2000, temperature)), insolation: env.star.insolation * part } });
  const env1 = second ? envOf(second.first, share) : env;
  const env2 = second ? envOf(second.temperature, second.share) : null;
  const h2 = second ? second.altitude : -90;
  // What of the second sun shows (the first in front of it, the giant, a moon), its light cut as the first's is.
  const secondLeft = 1 - 0.98 * clamp(second?.hidden ?? 0);
  const daynessOf = (alt: number) => smoothstep(-8, 6, alt) * (1 - bare) + sunAbove(env, alt) * bare;
  // Day while either is up, by the light it gives (the brighter one's share counting full).
  const lead = Math.max(share, second?.share ?? 0);
  const dayness = Math.min(1, (share * daynessOf(h) * sunLeft + (second ? second.share * daynessOf(h2) * secondLeft : 0)) / lead);
  // The suns add up (the owner, 2026-12-07: never one or the other, or the light jumps as one takes over from the other): what
  // comes with a sun's height comes with either's, as much as its light counts (the eye feels a sun of a quarter the light as
  // half as bright), and more with both. So a sun that rises never takes away from the one that is up.
  const strongest = Math.max(share * sunLeft, second ? second.share * secondLeft : 0);
  const [counts, counts2] = second ? [Math.sqrt((share * sunLeft) / strongest), Math.sqrt((second.share * secondLeft) / strongest)] : [1, 0];
  const risen: Risen = (from, to) => (second ? 1 - (1 - counts * smoothstep(from, to, h)) * (1 - counts2 * smoothstep(from, to, h2)) : smoothstep(from, to, h));
  // The eye adapts: a bit to a dim world, more to the night.
  const planetAdapt = clamp(Math.pow(EARTH_NOON_SKY / Math.max(1e-9, cached.noonSky), 0.8), 0.3, 200);
  const adapt = planetAdapt * (1 + 1.5 * (1 - risen(-2, 12)) + 4 * (1 - risen(-12, -1)));
  const airy = smoothstep(0, 0.02, o.pressure);
  const tone = (v: V3): V3 => map3((c) => 1 - Math.exp(-EXPOSURE * adapt * v[c]));

  const sunlight = irradiance(env1, h, o);
  const e = map3((c) => sunlight[c] * sunLeft);
  const sunlight2 = env2 ? irradiance(env2, h2, o) : null;
  const e2 = sunlight2 ? map3((c) => sunlight2[c] * secondLeft) : null;
  // The night's own light, from the air (or starlight alone, without air).
  const glow = airy > 0 ? nightGlow(env.atmosphere) : map3((c) => GLOW_HUES.starlight[c] / lum(GLOW_HUES.starlight));
  // That light on the land, whose own colours it shows: a white stone under the night sky is as bright as it is (without air, under the
  // stars alone, less). No light that comes from nowhere (the owner's rule, 2026-12-08): this is all a night without a moon has.
  const nightHue = map3((c) => 0.6 * glow[c] + 0.4);
  const nightSky = (lum(tone(map3((c) => (glow[c] * NIGHT_GLOW_LUM * (0.4 + 0.6 * airy)) / planetAdapt))) / LAND_EXPOSURE) ** 2.5 / lum(nightHue);
  const moonlight: V3 = [0, 0, 0];
  const planetshine: V3 = [0, 0, 0];
  for (const moon of clock.moons) {
    if (moon.altitude <= 0) continue;
    const k = 0.003 * moon.illumination * moon.size * Math.sin(moon.altitude * RAD);
    const m = radiance(o, irradiance(env, 30, o), moon.altitude, 30, 0);
    for (const c of [0, 1, 2] as const) moonlight[c] += k * m[c] * 1.2;
  }
  // Planetshine: a gas giant lit by the sun lights the night like a huge moon, in its own colour: the land
  // only, not the sky (the owner's choice: it would tint the whole air). Its light
  // grows with how much of it is lit and how much sky it covers: a full giant filling much of the sky is
  // worth a few full moons (the eye adapts to it).
  if (giant && giant.altitude > -5 && giant.lit > 0.01) {
    const k = 0.003 * giant.lit * (giant.radius / 11) * 0.12 * Math.sin(Math.max(2, giant.altitude) * RAD);
    const m = radiance(o, irradiance(env, 30, o), Math.max(2, giant.altitude), 30, 0);
    // Its colour a little stronger than its own (the owner's choice, for the effect).
    const raw: V3 = [giant.color.r / 255, giant.color.g / 255, giant.color.b / 255];
    const grey = lum(raw);
    const tint = map3((c) => Math.max(0, grey + (raw[c] - grey) * 1.8));
    for (const c of [0, 1, 2] as const) planetshine[c] += k * m[c] * 1.2 * tint[c];
  }
  // The aurora's own light (not the sun's: the air's glow): the land only, as planetshine; the eye adapted to the night
  // sees snow and stone take its green under a strong one.
  const auroraLight: V3 = [0, 0, 0];
  for (const shine of [aurora, ...lights]) {
    if (!shine || shine.strength <= 0) continue;
    const raw: V3 = [shine.color.r / 255, shine.color.g / 255, shine.color.b / 255];
    const k = (shine.strength * FULL_MOON) / Math.max(1e-6, lum(raw));
    for (const c of [0, 1, 2] as const) auroraLight[c] += k * raw[c];
  }
  // A far companion's or a near neighbour's light in the night sky, as a moon's (not the aurora's: drawn on its own).
  const starsLight: V3 = [0, 0, 0];
  for (const shine of lights) {
    if (shine.strength <= 0) continue;
    const raw: V3 = [shine.color.r / 255, shine.color.g / 255, shine.color.b / 255];
    const k = (shine.strength * FULL_MOON) / Math.max(1e-6, lum(raw));
    for (const c of [0, 1, 2] as const) starsLight[c] += k * raw[c] * airy;
  }
  const at = (elevation: number, cos: number): V3 => {
    const sky = radiance(o, e, h, elevation, cos);
    // The second sun, near the first in the sky: its light from its own height, the same side.
    const sky2 = e2 ? radiance(o, e2, h2, elevation, cos) : null;
    return map3((c) => sky[c] + (sky2 ? sky2[c] : 0) + (glow[c] * NIGHT_GLOW_LUM * airy) / planetAdapt + moonlight[c] + starsLight[c]);
  };
  const sinH = Math.sin(h * RAD);
  const cosH = Math.cos(h * RAD);
  // The base gradient looks away from the sun (150° round from it); the glow adds the sun's side.
  const away = (el: number) => Math.sin(el * RAD) * sinH + Math.cos(el * RAD) * cosH * Math.cos(150 * RAD);
  const elevations = [58, 32, 16, 7, 2];
  const stops = elevations.map((el) => ({ color: css(tone(at(el, away(el)))), at: Math.round((1 - el / 62) * 100) }));
  const base = tone(at(3, away(3)));
  const glowAt = Math.max(3, h);
  const toward = (deg: number) => tone(at(glowAt, Math.cos(deg * RAD)));
  const inner = toward(4);
  const outer = toward(30);
  const glow2At = Math.max(3, h2);
  const inner2 = second ? tone(at(glow2At, Math.cos(4 * RAD))) : inner;
  const outer2 = second ? tone(at(glow2At, Math.cos(30 * RAD))) : outer;
  const reach = clamp(3 * lum(outer)) * airy + 1 - airy;
  const alpha = (v: V3) => clamp((lum(v) - lum(base)) * 2.2 + 0.15 * smoothstep(0, 0.03, lum(v) - lum(base))) * airy;

  // The sun's disc: its light after crossing the air, and its size from the star's brightness and colour.
  const ms = airMass(h);
  const through = map3((c) => Math.exp(-o.extinction[c] * Math.min(ms, o.maxPath)));
  const star = starColor(env.star.temperature);
  const discRaw = map3((c) => star[c] * through[c]);
  const discMax = Math.max(...discRaw, 1e-9);
  const hue = map3((c) => Math.pow(discRaw[c] / discMax, 0.45));
  const radius = sunRadiusOf(env, sunSize);
  const overcastOpacity = smoothstep(0.55, 1, env.atmosphere.clouds) * 0.95 * airy;
  // A star: wherever it is in view it is a light, far brighter than anything round it, however low and
  // through however much air. Nothing fades it: the land in front hides it as it sets (the hills dip below the
  // mean horizon in places, where it shows longer), an overcast sky hides it, a moon or a giant eclipses it.
  // Below -12° no hill on screen dips low enough to show it: it is not drawn.
  const passing = lum(through);
  const sunOpacity = (1 - overcastOpacity) * (h > -12 ? 1 : 0);
  // Overexposed: white in the middle, its colour (what the air leaves of its light) at the edge, deeper as the
  // air thickens, but never dark.
  const whiteness = 0.3 + 0.65 * clamp(passing * 3);
  // The sky round it as drawn: the glow blended over the gradient.
  const glowAlpha = alpha(inner);
  const around = lum(base) * (1 - glowAlpha) + lum(inner) * glowAlpha;
  const lift = (v: V3, w: number): V3 => map3((c) => v[c] + (1 - v[c]) * w);
  // Lifted towards white (smoothly: luminance is linear in the lift) to at least `want`.
  const atLeast = (v: V3, want: number): V3 => {
    const L = lum(v);
    return lift(v, L >= want ? 0 : (want - L) / Math.max(1e-6, 1 - L));
  };
  // Lifted only a little towards white, so it keeps its star's colour (and the air's) as the light on the land
  // does: peach under a red dwarf, white under a Sun, blue-white under a hot star; bright enough to outshine
  // the sky round it.
  const disc = atLeast(lift(hue, whiteness * 0.12), 0.5);
  // A close pair's light on the clouds, each sun's through its own air, as much of each as it gives.
  const cast = ((): V3 => {
    if (!second) return disc;
    const of = (temperature: number, altitude: number): V3 => {
      const mass = Math.min(airMass(altitude), o.maxPath);
      const passed = map3((c) => Math.exp(-o.extinction[c] * mass));
      const raw = map3((c) => starColor(temperature)[c] * passed[c]);
      const most = Math.max(...raw, 1e-9);
      return atLeast(lift(map3((c) => Math.pow(raw[c] / most, 0.45)), (0.3 + 0.65 * clamp(lum(passed) * 3)) * 0.12), 0.5);
    };
    const [a, b] = [sunGives(share, sunLeft, h), sunGives(second.share, secondLeft, h2)];
    const [one, other] = [of(second.first, h), of(second.temperature, h2)];
    return map3((c) => (one[c] * a + other[c] * b) / (a + b));
  })();
  const core = atLeast(lift(disc, 0.25 + 0.2 * whiteness), Math.min(0.95, Math.max(0.72, around + 0.18)));

  // The land: relative to the planet's own noon, partly (a dim world stays a bit dim), Earth noon is white.
  const lit = groundLight(o, env1, h);
  const lit2 = env2 ? groundLight(o, env2, h2) : null;
  const ground = map3((c) => lit[c] * sunLeft + (lit2 ? lit2[c] * secondLeft : 0));
  const noon = lum(cached.noonLight);
  const dim = Math.pow(noon / lum(EARTH_NOON_LIGHT), 0.25);
  // The eye adapts to brightness, not to colour: the curve compresses the luminance and keeps each
  // channel's share, so a golden hour stays golden and a Martian noon stays ochre.
  const relative = map3((c) => (ground[c] / Math.max(1e-9, noon)) * dim * (lum(EARTH_NOON_LIGHT) / EARTH_NOON_LIGHT[c]) + (moonlight[c] + planetshine[c] + auroraLight[c]) * 150 + nightHue[c] * nightSky);
  const y = Math.max(1e-9, lum(relative));
  const seen = Math.pow(y, 0.4) / y;
  const direct = map3((c) => clamp(LAND_EXPOSURE * relative[c] * seen));

  const horizon = tone(at(1, away(1)));
  const aerial = clamp(1 - Math.exp(-0.8 * (o.rayleigh[1] + o.dust[1] + o.haze[1])), 0, 0.6);
  const zenith = lum(tone(at(80, away(80))));
  const stars = clamp(1 - 4 * zenith) * (1 - overcastOpacity) * Math.exp(-1.5 * (o.haze[1] + o.dust[1]) - 0.05 * o.rayleigh[1]);

  const x = normalizedGases(env.atmosphere);
  const tint: V3 = x.so2 > 1e-4 ? [1, 0.93, 0.72] : env.atmosphere.haze > 0.4 ? [1, 0.85, 0.6] : [1, 1, 1];
  // (At dusk they catch more of the sun's last light than the land; by night no more than it does, the owner's choice: the moon behind
  // them shines through, lib/cloudLamps.ts.)
  const ofSun = (lum(ground) * dim) / Math.max(1e-9, noon) / y;
  const catches = 1.08 * (1 + 0.8 * (1 - dayness) * clamp(ofSun));
  const cloud = map3((c) => clamp(direct[c] * catches * tint[c]));
  // The sky's own light on the land while the sun is low, as the eye sees that sky (the owner, 2026-12-06: at the golden
  // hours "the sky should light up and color the scene properly"; the eye had adapted to the sky alone, over black land):
  // a white stone under a sky is as bright as it is, all of it together, with the clouds the low sun lights.
  // (Nothing of it by day and by night: not worked out then.)
  const low = risen(-10, -9) > 0 && risen(23, 24) < 1 && airy > 0;
  const under: V3 = !low ? [0, 0, 0] : skyOver(
    (elevation, azimuth) => tone(at(elevation, Math.sin(elevation * RAD) * sinH + Math.cos(elevation * RAD) * cosH * Math.cos(azimuth * RAD))),
    { color: map3((c) => cloud[c] + (0.9 * cast[c] - cloud[c]) * 0.85 * reach * risen(-3.5, -0.5) * (1 - risen(3, 12)) * (1 - 0.3 * overcastOpacity)), cover: env.atmosphere.clouds },
  );
  const light = litBySky(direct, under, risen, airy, dim);
  const glare = vivid(under);
  const washed = low ? 0.17 * airy * risen(-7, -1.5) * (1 - risen(3, 14)) * clamp(lum(under) / 0.35) : 0;

  return {
    stops,
    computedOpacity: env.sky === 'atmosphere' ? 1 : 1 - dayness,
    // The glow round the sun is its light scattered in the air around us: in an eclipse's shadow, the sun no
    // longer lights that air, and it goes (faster than the light: it needs the sun itself, not the sky).
    glow: { inner: css(inner, alpha(inner) * sunLeft * sunLeft), outer: css(outer, alpha(outer) * 0.6 * sunLeft * sunLeft) },
    glow2: second ? { inner: css(inner2, alpha(inner2) * second.share * secondLeft * secondLeft), outer: css(outer2, alpha(outer2) * 0.6 * second.share * secondLeft * secondLeft) } : null,
    sun: {
      color: css(disc),
      cast: css(cast),
      shows: (1 - overcastOpacity) * (Math.max(h, h2) > -12 ? 1 : 0),
      core: css(core),
      // The glare round the disc: between its white face and the colour the air gives its light, nearly opaque at
      // the rim (no step from the disc to the sky).
      // In an eclipse the part still showing is as bright as ever: its glare dims only a little with it.
      corona: css(map3((c) => (core[c] + disc[c]) / 2), 0.9 * sunOpacity * (0.45 + 0.55 * Math.sqrt(sunLeft))),
      opacity: sunOpacity,
      radius,
      bloom: css(disc, 0.35 * sunOpacity * Math.sqrt(sunLeft)),
      reach,
    },
    light: { r: light[0] * 255, g: light[1] * 255, b: light[2] * 255 },
    wash: washed > 0.004 ? { color: { r: glare[0] * 255, g: glare[1] * 255, b: glare[2] * 255 }, amount: washed } : null,
    ...(lit2 ? { pair: { first: map3((c) => lit[c] * sunLeft), second: map3((c) => lit2[c] * secondLeft) } } : {}),
    horizon: { r: horizon[0] * 255, g: horizon[1] * 255, b: horizon[2] * 255 },
    aerial: aerial * (0.4 + 0.6 * dayness),
    stars,
    overcast: { color: css(cloud), opacity: overcastOpacity },
    cloud: { r: cloud[0] * 255, g: cloud[1] * 255, b: cloud[2] * 255 },
    night: 1 - dayness,
  };
}

/**
 * The colour of the whole sky together (as drawn: 0 to 1 a channel), as level ground and what stands on it have it: `at`
 * its colour at an elevation and an azimuth from the sun (degrees); the clouds' share of it.
 */
export function skyOver(at: (elevation: number, azimuth: number) => V3, clouds: { color: V3; cover: number }): V3 {
  const sum: V3 = [0, 0, 0];
  // (Half what falls on level ground, mostly from overhead, half on something upright, more from low down.)
  for (const [elevation, weight] of [[58, 0.34], [32, 0.32], [16, 0.19], [7, 0.1], [2, 0.05]] as const)
    for (const [azimuth, share] of [[20, 0.35], [90, 0.45], [160, 0.2]] as const) {
      const color = at(elevation, azimuth);
      for (const c of [0, 1, 2] as const) sum[c] += weight * share * color[c] ** 2.2;
    }
  // (Seen low over the land, a few clouds already fill much of the sky.)
  const cover = Math.min(0.9, 1.1 * clamp(clouds.cover) ** 0.6);
  return map3((c) => (sum[c] * (1 - cover) + clamp(clouds.color[c]) ** 2.2 * cover) ** (1 / 2.2));
}

/**
 * The land's light with the sky's on it: `direct` the sun's and the night's; the sky's counts from dusk to a low sun
 * (`sun`: the sun's altitude, degrees, or how far the suns have risen together; by day they outshine it), the more the less light there is, the eye adapting. About the
 * brighter of the two, in the colour of both, the sun's first. `dim`: how bright the world's own noon is (1: Earth's).
 */
export function litBySky(direct: V3, sky: V3, sun: number | Risen, air: number, dim = 1): V3 {
  const risen: Risen = typeof sun === 'number' ? (from, to) => smoothstep(from, to, sun) : sun;
  const gain = air * risen(-10, -4) * (1.6 - 0.65 * risen(-6, 3.5) - 0.95 * risen(8, 24));
  const a = lum(direct);
  // (Never brighter than the land is a little later: the eye's own adapting would light it up at sunrise, then dim it.)
  const most = Math.min(1.05, dim) * (0.42 + 0.17 * risen(-4, 4) + 0.1 * risen(3, 14));
  const full = gain * lum(sky);
  const b = (full * most) / (full ** 4 + most ** 4) ** 0.25;
  if (b < 1e-4) return direct;
  const bright = (a ** 4 + b ** 4) ** 0.25;
  const first = 1 + 2 * risen(0.5, 6);
  const own = (first * a ** 3) / (first * a ** 3 + b ** 3);
  // (Its colour a little stronger than it is, the owner's choice: a vivid sky colours the ground under it.)
  const hue = vivid(sky);
  return map3((c) => clamp((own * (direct[c] / Math.max(1e-6, a)) + (1 - own) * (hue[c] / Math.max(1e-6, lum(hue)))) * bright));
}

/** The sky's colour as it falls on the land at low sun: stronger than it is, as bright. */
const VIVID = 1.45;
const vivid = (sky: V3): V3 => map3((c) => clamp(lum(sky) + VIVID * (sky[c] - lum(sky))));

/** What the eye would see change: the light, the sky's colours, the glow, where the sun and moons are. */
export function skySignature(look: SkyLook, bodies: { x: number; y: number }[]): number[] {
  const sig = [look.light.r, look.light.g, look.light.b, look.stars * 255, look.night * 255];
  for (const css of [...look.stops.map((st) => st.color), look.glow.inner, look.glow.outer, look.sun.color]) {
    // Always four numbers per colour (rgb() and rgba() alike), so two moments line up.
    const n = (css.match(/[\d.]+/g) ?? []).map(Number);
    sig.push(n[0] ?? 0, n[1] ?? 0, n[2] ?? 0, (n[3] ?? 1) * 255);
  }
  for (const b of bodies) sig.push(b.x, b.y);
  return sig;
}

/** How long until the sky has visibly changed: half a colour step or half a pixel, between 50 ms and 2 s. */
export const LOOKAHEAD = 2000;
export function nextWait(a: number[], b: number[]): number {
  let change = 0;
  a.forEach((v, i) => (change = Math.max(change, Math.abs((b[i] ?? v) - v))));
  return change > 0 ? Math.min(LOOKAHEAD, Math.max(50, (LOOKAHEAD * 0.5) / change)) : LOOKAHEAD;
}
