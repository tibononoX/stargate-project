// A gas giant in the sky (shared giant.ts says which, where and how lit): its cloud bands and storm, lit on
// the side that faces the sun, its rings half behind it and half in front. Drawn in the sky's SVG, after the
// sun and before the clouds; its dark side hides the stars behind it at night.
import { GIANT_COLORS, type GasGiant } from '@stargate/shared';

/** The lit part of a disc of radius 1 whose sun is to the right (+x): `lit` 0 new to 1 full. */
function litShape(lit: number): string {
  const rx = Math.abs(1 - 2 * lit);
  // Right half, then back along the terminator: bulging left when more than half is lit, right when less.
  return `M0,-1A1,1 0 0,1 0,1A${rx},1 0 0,${lit > 0.5 ? 1 : 0} 0,-1Z`;
}

export function GasGiantSky({
  giant,
  x,
  y,
  r,
  lit,
  toward,
  opacity,
  dark,
  id,
}: {
  giant: GasGiant;
  /** Its centre and radius on the screen, px. */
  x: number;
  y: number;
  r: number;
  /** The lit fraction and the sun's direction on the screen (radians), from `giantPhase`. */
  lit: number;
  toward: number;
  /** How much of its lit side shows through the sky (less by day, none under overcast). */
  opacity: number;
  /** How dark its night side is drawn (0 by day: the sky shows through it; near 1 at night: it hides the stars). */
  dark: number;
  /** A unique id for its clip paths and gradients. */
  id: string;
}) {
  const colors = GIANT_COLORS[giant.kind];
  const sunDeg = (toward * 180) / Math.PI;
  const rings = giant.rings;
  // Rings: an ellipse band, tilted with the giant; the half above its axis passes behind the body.
  const ring = (half: 'back' | 'front') =>
    rings && colors.rings ? (
      <g transform={`rotate(${giant.tilt})`} clipPath={`url(#${id}-${half})`} opacity={opacity * (0.45 + 0.55 * Math.min(1, lit * 2 + 0.3))}>
        {[0, 0.25, 0.5, 0.75].map((t) => {
          const rad = rings.inner + (rings.outer - rings.inner) * (t + 0.125);
          return (
            <ellipse
              key={t}
              rx={rad}
              ry={rad * rings.open}
              fill="none"
              stroke={colors.rings!}
              strokeWidth={((rings.outer - rings.inner) / 4) * (t === 0.5 ? 0.5 : 0.95)}
              opacity={t === 0.75 ? 0.55 : 0.85}
            />
          );
        })}
      </g>
    ) : null;

  return (
    <g transform={`translate(${x} ${y}) scale(${r})`}>
      <defs>
        <clipPath id={`${id}-disc`}>
          <circle r={1} />
        </clipPath>
        <clipPath id={`${id}-back`}>
          <rect x={-4} y={-4} width={8} height={4} />
        </clipPath>
        <clipPath id={`${id}-front`}>
          <rect x={-4} y={0} width={8} height={4} />
        </clipPath>
        <clipPath id={`${id}-lit`}>
          <path d={litShape(lit)} transform={`rotate(${sunDeg})`} />
        </clipPath>
        {/* Limb darkening: the rim of a gas ball is seen through more of its haze. */}
        <radialGradient id={`${id}-limb`}>
          <stop offset="0.55" stopColor="#000" stopOpacity={0} />
          <stop offset="1" stopColor="#000" stopOpacity={0.45} />
        </radialGradient>
      </defs>
      {ring('back')}
      {dark > 0.01 && <circle r={1} fill="#070a12" opacity={dark} />}
      <g clipPath={`url(#${id}-disc)`} opacity={opacity}>
        <g clipPath={`url(#${id}-lit)`}>
          <g transform={`rotate(${giant.tilt})`}>
            {giant.bands.map((band, i) => {
              const to = giant.bands[i + 1]?.from ?? 1.2;
              return <rect key={i} x={-1.5} y={band.from} width={3} height={to - band.from + 0.01} fill={band.color} />;
            })}
            {giant.spot && <ellipse cx={giant.spot.x} cy={giant.spot.y} rx={giant.spot.w} ry={giant.spot.h} fill={colors.spot ?? undefined} opacity={0.85} />}
          </g>
          <circle r={1} fill={`url(#${id}-limb)`} />
        </g>
      </g>
      {ring('front')}
    </g>
  );
}
