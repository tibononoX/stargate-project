// The star system map's layout (docs/PLANET_PLAN.md phase 6, the owner's request of 2026-12-05: "quickly see the
// system's structure"): the stars in the middle, each planet's orbit a tilted ellipse round them (seen from above
// and in front), spaced by the log of their distances so the near and the far fit together, each planet at a place on
// its orbit by seed, drawn bigger the bigger it is (giants with their rings and a few moons), the gate's world marked.
// A far companion star sits at the edge with its distance. Pure; features/SystemMap.tsx draws it.
import { giantColor, seededRandom, type Star, type StarSystem, type SystemPlanet } from '@stargate/shared';
import { starColor } from './atmosphere.ts';

export type MapStar = { x: number; y: number; r: number; color: string; kind: Star['kind']; disc: boolean; name: string };
export type MapBody = {
  id: string;
  x: number;
  y: number;
  r: number;
  color: string;
  kind: SystemPlanet['kind'];
  gate: boolean;
  /** Behind the stars (drawn before them). */
  behind: boolean;
  /** Its rings' half-widths, or none. */
  ring: { rx: number; ry: number; color: string } | null;
  moons: { x: number; y: number; r: number }[];
  /** Where its lit side faces (towards the stars), radians on the screen. */
  lit: number;
  distance: number;
  orbit: { rx: number; ry: number };
};
export type SystemMapLayout = {
  width: number;
  height: number;
  cx: number;
  cy: number;
  stars: MapStar[];
  bodies: MapBody[];
  /** A far companion (a wide pair's, a triple's third): at the edge, its distance said. */
  companion: (MapStar & { distance: number }) | null;
  /** Faint background stars. */
  dust: { x: number; y: number; r: number; a: number }[];
};

/** How flat the orbits look: seen a little from above. */
const TILT = 0.34;

const css = (r: number, g: number, b: number) => `rgb(${Math.round(Math.min(255, r))}, ${Math.round(Math.min(255, g))}, ${Math.round(Math.min(255, b))})`;

/** A star's colour on the map: its light's, bright. */
function starCss(temperature: number): string {
  if (temperature <= 0) return 'rgb(0, 0, 0)';
  const [r, g, b] = starColor(Math.min(40000, Math.max(800, temperature)));
  const top = Math.max(r, g, b);
  return css((255 * r) / top, (255 * g) / top, (255 * b) / top);
}

/** A star's size on the map (its radius in the Sun's, much compressed): giants big, dwarfs and dead stars tiny. */
function starSize(star: Star): number {
  if (star.kind === 'black hole') return 7;
  if (star.kind === 'neutron star' || star.kind === 'pulsar' || star.kind === 'magnetar') return 2.5;
  if (star.kind === 'white dwarf') return 3;
  return Math.min(46, Math.max(5, 15 * Math.pow(star.radius, 0.33)));
}

/** A planet's colour by what it is and how much light it gets (the gate's world in its land's colour). */
function bodyColor(p: SystemPlanet, random: () => number, gateColor: string, giant: string | null): string {
  if (p.gate && giant) return giant;
  if (p.gate) return gateColor;
  const v = random();
  switch (p.kind) {
    case 'gas giant':
      return v < 0.6 ? css(200 + 30 * random(), 160 + 30 * random(), 110 + 30 * random()) : css(170 + 40 * random(), 120 + 30 * random(), 90 + 20 * random());
    case 'ice giant':
      return css(120 + 40 * random(), 180 + 40 * random(), 210 + 30 * random());
    case 'dwarf':
      return css(170 + 30 * v, 165 + 30 * v, 160 + 30 * v);
    default: {
      // Scorched near the star, grey and ochre in between, icy far out.
      if (p.insolation > 3) return css(120 + 40 * v, 95 + 30 * v, 80 + 20 * v);
      if (p.insolation < 0.05) return css(185 + 40 * v, 195 + 40 * v, 205 + 40 * v);
      return v < 0.5 ? css(150 + 50 * random(), 120 + 40 * random(), 90 + 30 * random()) : css(120 + 40 * v, 120 + 40 * v, 125 + 40 * v);
    }
  }
}

/** The map of a system: `gateColor` the gate's world's (its land's) colour. */
export function systemMap(system: StarSystem, seed: number, gateColor: string, width = 800, height = 340): SystemMapLayout {
  const random = seededRandom(seed, 140);
  const cx = width / 2;
  const cy = height / 2 + 6;
  // The stars that light the planets in the middle (a close pair side by side), the far one at the edge.
  const lit = system.layout === 'close pair' || system.layout === 'triple' ? 2 : 1;
  const central = system.stars.slice(0, lit);
  const sizes = central.map(starSize);
  const spread = central.length > 1 ? sizes[0]! + sizes[1]! + 6 : 0;
  const stars: MapStar[] = central.map((s, i) => ({
    x: cx + (central.length > 1 ? (i === 0 ? -spread / 2 : spread / 2) : 0),
    y: cy,
    r: sizes[i]!,
    color: starCss(s.temperature),
    kind: s.kind,
    disc: !!s.disc,
    name: s.kind,
  }));
  const far = system.stars[lit];
  const companion = far ? { x: width - 34, y: 30, r: Math.min(9, starSize(far) * 0.6), color: starCss(far.temperature), kind: far.kind, disc: !!far.disc, name: far.kind, distance: system.separation } : null;

  const planets = system.planets;
  const inner = Math.max(...sizes) + spread / 2 + 18;
  const outer = width / 2 - 26;
  const lo = Math.log(planets[0]?.distance ?? 1);
  const hi = Math.log(planets[planets.length - 1]?.distance ?? 1);
  const giant = system.giant ? (({ r, g, b }) => css(r, g, b))(giantColor(system.giant)) : null;
  const bodies: MapBody[] = planets.map((p, i) => {
    const t = hi > lo ? (Math.log(p.distance) - lo) / (hi - lo) : 0.5;
    const rx = inner + (outer - inner) * t;
    const ry = rx * TILT;
    // Its place on its orbit by seed (the gate's world in front, where it shows best).
    const angle = p.gate ? Math.PI * (0.3 + 0.4 * random()) : random() * 2 * Math.PI;
    const x = cx + rx * Math.cos(angle);
    const y = cy + ry * Math.sin(angle);
    const r = p.kind === 'gas giant' ? 8 + 0.4 * p.radius : p.kind === 'ice giant' ? 7 + 0.4 * p.radius : p.kind === 'dwarf' ? 2.2 : 3 + 3 * Math.sqrt(p.radius);
    const color = bodyColor(p, random, gateColor, giant);
    const ringed = p.gate && system.giant ? system.giant.rings !== null : p.kind === 'gas giant' ? random() < 0.4 : p.kind === 'ice giant' ? random() < 0.15 : false;
    const ring = ringed ? { rx: r * 1.9, ry: r * 0.55, color: p.kind === 'ice giant' ? 'rgba(170, 200, 220, 0.6)' : 'rgba(210, 175, 130, 0.65)' } : null;
    const shown = Math.min(3, p.moons);
    const moons = Array.from({ length: shown }, (_, k) => {
      const a = random() * 2 * Math.PI;
      const d = r + 4 + k * 3.5 + (ring ? ring.rx - r : 0);
      return { x: x + d * Math.cos(a), y: y + d * TILT * 1.4 * Math.sin(a), r: 1.1 };
    });
    return { id: p.id, x, y, r, color, kind: p.kind, gate: p.gate, behind: Math.sin(angle) < 0, ring, moons, lit: Math.atan2(cy - y, cx - x), distance: p.distance, orbit: { rx, ry } };
  });
  const dust = Array.from({ length: 70 }, () => ({ x: random() * width, y: random() * height, r: 0.4 + random() * 0.8, a: 0.15 + random() * 0.45 }));
  return { width, height, cx, cy, stars, bodies, companion, dust };
}
