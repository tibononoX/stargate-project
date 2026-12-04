// A gas giant in the sky (shared giant.ts says which, where and how lit): its cloud bands and storm, lit on
// the side that faces the sun, its rings half behind it and half in front. Drawn in two parts, after the sun
// and before the clouds: its dark side (`part="dark"`, drawn over the sky: it hides the stars at night), and
// its light (`part="light"`, added to the sky's own light: PlanetScene draws it in a screen-blended layer, so
// by day the bright sky washes it out, as a daytime moon, and at night it shows whole).
import { GIANT_COLORS, RING_COLORS, type GasGiant } from '@stargate/shared';

/** A colour made brighter or darker (`k` times). */
function shade(hex: string, k: number): string {
  const n = parseInt(hex.slice(1), 16);
  const c = (v: number) => Math.round(Math.min(255, v * k));
  return `rgb(${c((n >> 16) & 255)}, ${c((n >> 8) & 255)}, ${c(n & 255)})`;
}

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
  part,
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
  part: 'dark' | 'light';
}) {
  const colors = GIANT_COLORS[giant.kind];
  const sunDeg = (toward * 180) / Math.PI;
  const rings = giant.rings;
  // Rings: a band tilted with the giant. Drawn whole behind the body, then again only where its near half
  // (below its axis) crosses in front of the body: cutting the ring in two halves along its axis left a thin
  // seam there; the ring crosses its axis only outside the body, where nothing is drawn twice.
  const ring = (half: 'back' | 'front') => {
    if (!rings) return null;
    const look = RING_COLORS[rings.material];
    const span = rings.outer - rings.inner;
    // A metallic ring glints on the side facing the sun: a gradient across it, towards the sun (in the
    // rings' own turned and squashed frame).
    const towardRings = ((sunDeg - giant.tilt) * Math.PI) / 180;
    const ringlets = (stroke: (shade: number) => string, k = 1) =>
      rings.ringlets.map((l, i) => (
        <circle key={i} r={rings.inner + (span * (l.from + l.to)) / 2} fill="none" stroke={stroke(l.shade)} strokeWidth={span * (l.to - l.from)} opacity={l.opacity * k} />
      ));
    return (
      <g
        transform={`rotate(${giant.tilt})`}
        clipPath={half === 'front' ? `url(#${id}-front)` : undefined}
        opacity={opacity * (0.45 + 0.55 * Math.min(1, lit * 2 + 0.3))}
      >
        <g clipPath={half === 'front' ? `url(#${id}-disc)` : undefined}>
          {/* Flat circular ringlets, seen at an angle: drawn as circles, then squashed as a whole (so a ring is
              wide at the sides and thin at the top and bottom, as a real one), gaps between them. */}
          <g transform={`scale(1 ${rings.open})`}>
            {look.sheen && (
              <defs>
                <linearGradient
                  id={`${id}-sheen-${half}`}
                  gradientUnits="userSpaceOnUse"
                  x1={-Math.cos(towardRings) * rings.outer}
                  y1={(-Math.sin(towardRings) * rings.outer) / rings.open}
                  x2={Math.cos(towardRings) * rings.outer}
                  y2={(Math.sin(towardRings) * rings.outer) / rings.open}
                >
                  <stop offset={0.45} stopColor={look.sheen} stopOpacity={0} />
                  <stop offset={1} stopColor={look.sheen} stopOpacity={0.85} />
                </linearGradient>
              </defs>
            )}
            {ringlets((k) => shade(look.color, k))}
            {look.sheen && ringlets(() => `url(#${id}-sheen-${half})`, 0.9)}
          </g>
        </g>
      </g>
    );
  };

  return (
    <g transform={`translate(${x} ${y}) scale(${r})`}>
      <defs>
        <clipPath id={`${id}-disc`}>
          <circle r={1} />
        </clipPath>
        <clipPath id={`${id}-front`}>
          <rect x={-4} y={0} width={8} height={4} />
        </clipPath>
        {/* The lit side, with a soft terminator (a ball of gas has no sharp edge between day and night). */}
        <filter id={`${id}-soft`} x="-0.3" y="-0.3" width="1.6" height="1.6">
          <feGaussianBlur stdDeviation={0.07} />
        </filter>
        <mask id={`${id}-lit`} maskUnits="userSpaceOnUse" x={-1.3} y={-1.3} width={2.6} height={2.6}>
          <path d={litShape(lit)} transform={`rotate(${sunDeg})`} fill="#fff" filter={`url(#${id}-soft)`} />
        </mask>
        {/* Limb darkening: the rim of a gas ball is seen through more of its haze. */}
        <radialGradient id={`${id}-limb`}>
          <stop offset="0.55" stopColor="#000" stopOpacity={0} />
          <stop offset="1" stopColor="#000" stopOpacity={0.45} />
        </radialGradient>
      </defs>
      {part === 'dark' ? (
        dark > 0.01 && <circle r={1} fill="#070a12" opacity={dark} />
      ) : (
        <>
          {ring('back')}
          {/* Black adds no light: it only hides the back of the rings behind the body. */}
          <circle r={1} fill="#000" />
          <g clipPath={`url(#${id}-disc)`} opacity={opacity}>
            <g mask={`url(#${id}-lit)`}>
          <g transform={`rotate(${giant.tilt})`}>
            {giant.bands.map((band, i) => {
              const to = giant.bands[i + 1]?.from ?? 1.2;
              return <rect key={i} x={-1.5} y={band.from} width={3} height={to - band.from + 0.01} fill={band.color} />;
            })}
            {giant.spot && <ellipse cx={giant.spot.x} cy={giant.spot.y} rx={giant.spot.w} ry={giant.spot.h} fill={giant.spotColor ?? colors.spot ?? undefined} opacity={0.85} />}
          </g>
              <circle r={1} fill={`url(#${id}-limb)`} />
            </g>
          </g>
          {ring('front')}
        </>
      )}
    </g>
  );
}
