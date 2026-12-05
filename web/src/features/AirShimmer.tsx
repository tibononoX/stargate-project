// The air's turbulence over everything beyond it (the owner's request, 2026-12-05: "make that kind of turbulence a sky
// bound thing, so it can affect everything beyond the atmosphere"): the black hole sun, a second sun, the moons, the gas
// giant, the near planets. Each by its own height, as the sun's disc is (lib/sunShimmer.ts): near the horizon,
// through more air, flattened by refraction and swayed and sheared by the eddies; high up, steady. Their edges are
// not rippled one by one as the star's is: a body is moved as a whole, a transform set on the game clock's beat (no
// render), and only while the air moves it at all (`AirLook`: a pixel and a half at most, near the horizon).
import { useEffect, useRef, type ReactNode, type RefObject } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import { airSway, type AirLook } from '../lib/airShimmer.ts';

export { airLook, airSway, MAX_SWAY, type AirLook } from '../lib/airShimmer.ts';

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
