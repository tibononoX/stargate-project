// The air's turbulence over everything beyond it (the owner's request, 2026-12-05: "make that kind of turbulence a sky
// bound thing, so it can affect everything beyond the atmosphere"): the black hole sun, a second sun, the moons, the gas
// giant, the near planets. Each by its own height, as the sun's disc is (lib/sunShimmer.ts): near the horizon,
// through more air, flattened by refraction and swayed and sheared by the eddies; high up, steady. Their edges are
// not rippled one by one as the star's is: a body is moved as a whole, a transform set on the game clock's beat (no
// render), and only while the air moves it at all (`AirLook`: a pixel and a half at most, near the horizon).
import { useEffect, useRef, type ReactNode, type RefObject } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import { REAL_SUN_RADIUS, sunFlattening, sunShimmer } from '../lib/sunShimmer.ts';

/**
 * How the air shows a body: its height over its width (refraction: real, and as big as drawn), how strongly the air
 * shimmers in front of it (0 to 1), and how far that moves it (px). Real seeing is a fraction of an arcminute, less
 * than a pixel here: only a body near the horizon, through dense, warm, windy air, is moved, a pixel and a half at
 * most at its edges, however big it is (the owner's request, 2026-12-05: "realistic, based on the air: heat,
 * density"). The star's own disc keeps its rippled edge (lib/sunShimmer.ts), tuned on its own.
 */
export type AirLook = { ratio: number; shimmer: number; sway: number };

/** The most the air moves a body's edge, px. */
export const MAX_SWAY = 1.5;

/**
 * The air's look on a body `degrees` in radius at `altitude`, through air of `pressure` bar in `wind` (0 to 1);
 * `heat` (0 to 1): how much the ground warms the air near it (hot by day, little in the cold or at night).
 */
export const airLook = (altitude: number, pressure: number, wind: number, degrees: number, heat = 1): AirLook => {
  const shimmer = sunShimmer(altitude, pressure, wind, degrees);
  // Refraction lifts the lowest fraction of a degree most: a body as big as the Sun is flattened by a fifth near the
  // horizon, one many degrees across by the same fraction of a degree, hardly at all.
  const squash = (1 - sunFlattening(altitude, pressure, degrees)) * Math.min(1, REAL_SUN_RADIUS / Math.max(1e-3, degrees));
  return { ratio: 1 - squash, shimmer, sway: MAX_SWAY * shimmer * Math.min(1, Math.max(0, heat)) };
};

/** Its sway (px) and its shear (degrees, its edges moved at most half as far) at `seconds`: slow. Pure. */
export function airSway(seconds: number, look: Pick<AirLook, 'sway'>, r: number, seed: number): { shift: number; shear: number } {
  const t = seconds * 0.6;
  const phase = (seed % 1000) * 0.37;
  const shift = look.sway * (0.6 * Math.sin(4.7 * t + phase) + 0.4 * Math.sin(-7.3 * t + 2 * phase));
  const edge = 0.5 * look.sway * Math.sin(3.1 * t + 1.3 * phase);
  return { shift, shear: (Math.atan(edge / Math.max(1, r)) * 180) / Math.PI };
}

const reduced = () => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

type Air = { x: number; y: number; r: number; look: AirLook; seed: number };

/** An SVG body through the air: flattened about its centre, swayed on the beat while the air shimmers. */
export function AirShimmer({ x, y, r, look, seed, filter, children }: Air & { filter?: string | undefined; children: ReactNode }) {
  const g = useRef<SVGGElement>(null);
  const moving = look.sway > 0.05;
  const flat = look.ratio < 0.999 ? `translate(${x} ${y}) scale(1 ${look.ratio.toFixed(4)}) translate(${-x} ${-y})` : '';
  useEffect(() => {
    const el = g.current;
    if (!el || !moving || reduced()) return;
    return onBeat((now) => {
      const { shift, shear } = airSway(now / 1000, look, r, seed);
      el.setAttribute('transform', `translate(${shift.toFixed(2)} 0) translate(${x} ${y}) skewX(${shear.toFixed(2)}) translate(${-x} ${-y}) ${flat}`);
    }, 'air shimmer');
  }, [x, y, r, look.sway, seed, moving, flat]);
  if (!flat && !moving && !filter) return <>{children}</>;
  return (
    <g ref={g} transform={flat || undefined} filter={filter}>
      {children}
    </g>
  );
}

/**
 * The same for an HTML element (the gas giant's canvas and its dark disc): its CSS transform about `origin` (px in the
 * element), set on the beat while the air shimmers.
 */
export function useAirShimmerCss(ref: RefObject<HTMLElement | null>, air: Air | null, origin: { x: number; y: number }) {
  const look = air?.look;
  const moving = !!look && look.sway > 0.05;
  const flat = look && look.ratio < 0.999 ? `scaleY(${look.ratio.toFixed(4)})` : '';
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.transformOrigin = `${origin.x}px ${origin.y}px`;
    el.style.transform = flat;
    if (!air || !moving || reduced()) return;
    return onBeat((now) => {
      const { shift, shear } = airSway(now / 1000, air.look, air.r, air.seed);
      el.style.transform = `translateX(${shift.toFixed(2)}px) skewX(${shear.toFixed(2)}deg) ${flat}`;
    }, 'air shimmer');
  }, [ref, air?.r, air?.seed, look?.sway, moving, flat, origin.x, origin.y]);
}

/** A div through the air (the gas giant's dark side): `useAirShimmerCss` on it. */
export function AirDiv({ air, origin, ...props }: { air: Air | null; origin: { x: number; y: number } } & React.HTMLAttributes<HTMLDivElement>) {
  const el = useRef<HTMLDivElement>(null);
  useAirShimmerCss(el, air, origin);
  return <div ref={el} {...props} />;
}
