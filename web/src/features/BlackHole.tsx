// A black hole with a glowing accretion disc, as the sun of its world (the owner's requests, 2026-12-05: "look better
// and like they're actually behind the atmosphere", "with the light bending illusion, based on what we know", after
// NASA's visualisation of a disc seen nearly edge on, which the edge-on look follows in shape; and "a variant like
// the one in the TV show", the swirl of "A Matter of Time", the face-on look). Light only, drawn in the sun's
// screen-blended layer: its shadow is where no light comes from, so the sky's own light (the air between us and it)
// shows there; only through thin air at dusk is it black. Which way we see its disc is the star's (shared stars.ts
// `view`: by its seed, or set by hand).
//
// Edge on, its parts in photon-ring radii from its centre:
//  - the photon ring (1), a thin circle in the dark;
//  - the far half of the disc bent up over the shadow: a dome from 1.25 (a dark gap round the ring) to 2.55 high, its
//    outline the reference's (full shoulders, long low tails into the disc's plane by 5.8);
//  - the disc, a thin band across it all to 5.7 each way, its near half in front of the shadow;
//  - the underside of the far half bent down under the shadow: a ring 1.8 wide and 2.1 deep, cut off flat under the
//    band past a dark gap;
//  - hottest by the hole (white-gold), cooling outwards (orange, then deep red), with fine streaks along its orbits
//    (arcs, never wavy), the side coming towards us brighter (Doppler beaming).
// Face on: the gas falling in seen from above, a vortex of pale spiral arms (smooth spirals, never wavy) round a
// bright inner ring and the dark shadow in its eye.
// Tilted a little by the seed. Still pictures: a few paths and gradients.
import type { HoleView, Rgb } from '@stargate/shared';

const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
const css = (c: Rgb) => `rgb(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)})`;

/** Its shape, in photon-ring radii; the ring is `ring` of the sun's drawn radius. */
export const BLACK_HOLE = {
  ring: 0.62,
  /** The dome: its inner edge, its top, how far it reaches. */
  domeIn: 1.25,
  domeTop: 2.55,
  domeReach: 5.8,
  /** The disc: how far out, how thick (half, at its middle). */
  disc: 5.7,
  discHalf: 0.3,
  /** The ring below: its inner edge, its half-width and its depth, and where it is cut off under the band. */
  underIn: 1.2,
  underX: 1.78,
  underY: 2.1,
  underCut: 0.6,
  /** Face on: the vortex's reach and its arms. */
  swirl: 4.6,
};

/**
 * The dome's outline, as a share of its height, out from its middle (in ring radii, scaled with it): measured on the
 * owner's reference (NASA's visualisation): full shoulders, long low tails into the disc.
 */
const DOME_PROFILE: [number, number][] = [
  [0, 1],
  [0.9, 0.965],
  [1.67, 0.85],
  [2.5, 0.545],
  [3.5, 0.26],
  [4.44, 0.11],
  [5.33, 0.04],
  [5.8, 0],
];

/** The dome's height at `x` (ring radii) for a dome `top` high, `scale` as wide as the measured one (smooth: cubic Hermite). */
export function domeAt(x: number, top: number, scale = 1): number {
  const ax = Math.abs(x) / scale;
  const pts = DOME_PROFILE;
  if (ax >= pts[pts.length - 1]![0]) return 0;
  let i = 0;
  while (i < pts.length - 2 && ax > pts[i + 1]![0]) i++;
  const [x0, y0] = pts[i]!;
  const [x1, y1] = pts[i + 1]!;
  const slope = (k: number) => {
    const a = pts[Math.max(0, k - 1)]!;
    const b = pts[Math.min(pts.length - 1, k + 1)]!;
    return k === 0 ? 0 : (b[1] - a[1]) / (b[0] - a[0]);
  };
  const h = x1 - x0;
  const t = (ax - x0) / h;
  const t2 = t * t;
  const t3 = t2 * t;
  const v = (2 * t3 - 3 * t2 + 1) * y0 + (t3 - 2 * t2 + t) * h * slope(i) + (-2 * t3 + 3 * t2) * y1 + (t3 - t2) * h * slope(i + 1);
  return top * Math.max(0, v);
}

type Props = { x: number; y: number; r: number; color: Rgb; /** Degrees. */ tilt: number; opacity: number; id: string; seed?: number };

export function BlackHoleSun({ view, ...props }: Props & { view: HoleView }) {
  // Seen through the air, never as crisp as a drawing (the owner's request): softened a little, about a twelfth of
  // its photon ring's radius.
  const blur = Math.max(0.5, 0.085 * BLACK_HOLE.ring * props.r);
  return (
    <>
      <defs>
        <filter id={`${props.id}-soft`} x="-20%" y="-40%" width="140%" height="180%">
          <feGaussianBlur stdDeviation={blur.toFixed(2)} />
        </filter>
      </defs>
      <g filter={`url(#${props.id}-soft)`}>{view === 'face' ? <FaceOn {...props} /> : <EdgeOn {...props} />}</g>
    </>
  );
}

/** A seeded run of numbers in [0, 1). */
const randomOf = (seed: number) => {
  let n = (seed * 2654435761) >>> 0;
  return () => ((n = (Math.imul(n, 1664525) + 1013904223) >>> 0), n / 2 ** 32);
};

function EdgeOn({ x, y, r, color, tilt, opacity, id, seed = 1 }: Props) {
  const B = BLACK_HOLE;
  const u = B.ring * r;
  /** A point, in ring radii, up positive. */
  const P = (px: number, py: number) => `${(x + px * u).toFixed(2)},${(y - py * u).toFixed(2)}`;
  // Its colours by heat: the disc's own light (`color`) warmed, as such pictures show it.
  const hot = mixRgb(color, { r: 255, g: 232, b: 165 }, 0.85);
  const mid = mixRgb(color, { r: 255, g: 125, b: 28 }, 0.9);
  const cool = mixRgb(color, { r: 140, g: 26, b: 8 }, 0.92);
  // The dome: its bell-curve top from one side to the other, back along the plane, round the gap over the ring.
  const domeCurve = (top: number, scale: number, reach: number, steps = 60) =>
    Array.from({ length: steps + 1 }, (_, i) => {
      const px = -reach + (2 * reach * i) / steps;
      return `${i === 0 ? 'M' : 'L'}${P(px, domeAt(px, top, scale))}`;
    }).join('');
  const dome = `${domeCurve(B.domeTop, 1, B.domeReach)}L${P(B.domeReach, 0)}L${P(B.domeIn, 0)}A${B.domeIn * u},${B.domeIn * u} 0 0 0 ${P(-B.domeIn, 0)}L${P(-B.domeReach, 0)}Z`;
  // The disc's halves: above the plane (far, behind) and below it (near, in front).
  const disc = (far: boolean) => `M${P(-B.disc, 0)}A${B.disc * u},${B.discHalf * u} 0 0 ${far ? 1 : 0} ${P(B.disc, 0)}Z`;
  // The ring below: between its inner circle and its outer oval, under the cut.
  const under = `M${P(-B.underIn, 0)}A${B.underIn * u},${B.underIn * u} 0 0 0 ${P(B.underIn, 0)}L${P(B.underX, 0)}A${B.underX * u},${B.underY * u} 0 0 1 ${P(-B.underX, 0)}Z`;
  const cut = `M${P(-B.underX - 0.2, -B.underCut)}L${P(B.underX + 0.2, -B.underCut)}L${P(B.underX + 0.2, -B.underY - 0.2)}L${P(-B.underX - 0.2, -B.underY - 0.2)}Z`;
  // The streaks along its orbits: thin arcs in each part, by seed (arcs only: never wavy).
  const rnd = randomOf(seed);
  const streak = (d: string, key: number, k = 1) => <path key={key} d={d} fill="none" stroke={css(hot)} strokeWidth={(0.015 + 0.025 * rnd()) * u} opacity={(0.1 + 0.35 * rnd()) * k} />;
  const domeStreaks = Array.from({ length: 9 }, (_, i) => {
    const t = (i + 0.3 + 0.4 * rnd()) / 9;
    const top = B.domeIn + (B.domeTop - B.domeIn) * t;
    return streak(domeCurve(top, Math.pow(top / B.domeTop, 0.8), B.domeReach, 40), i, 1 - 0.6 * t);
  });
  const discStreaks = (far: boolean) =>
    Array.from({ length: 7 }, (_, i) => {
      const rx = 1.4 + ((B.disc - 1.6) * (i + 0.3 + 0.4 * rnd())) / 7;
      return streak(`M${P(-rx, 0)}A${rx * u},${rx * (B.discHalf / B.disc) * u} 0 0 ${far ? 1 : 0} ${P(rx, 0)}`, i, 0.8);
    });
  const underStreaks = Array.from({ length: 5 }, (_, i) => {
    const t = (i + 0.3 + 0.4 * rnd()) / 5;
    const rx = B.underIn + (B.underX - B.underIn) * t;
    const ry = B.underIn + (B.underY - B.underIn) * t;
    return streak(`M${P(-rx, 0)}A${rx * u},${ry * u} 0 0 0 ${P(rx, 0)}`, i, 1 - 0.5 * t);
  });
  // Nothing behind shows inside the gap round the ring.
  const R = B.disc * 1.2 * u;
  const g = B.domeIn * 0.97;
  const hidden = `M${x - R},${y - R}h${2 * R}v${2 * R}h${-2 * R}Z M${P(g, 0)}A${g * u},${g * u} 0 1,0 ${P(-g, 0)}A${g * u},${g * u} 0 1,0 ${P(g, 0)}Z`;
  const stops = (list: [number, Rgb, number][]) => list.map(([o, c, op], i) => <stop key={i} offset={o} stopColor={css(c)} stopOpacity={op} />);
  const oval = (rx: number, ry: number) => `translate(${x} ${y}) scale(1 ${(ry / rx).toFixed(4)}) translate(${-x} ${-y})`;
  return (
    <g opacity={opacity} transform={`rotate(${tilt.toFixed(1)} ${x} ${y})`}>
      <defs>
        {/* The dome, bright along the gap and fading up to its edge; its flanks, dimmer, into the disc. */}
        <radialGradient id={`${id}-dome`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={B.domeTop * 1.02 * u}>
          {stops([
            [B.domeIn / (B.domeTop * 1.02), hot, 1],
            [0.62, hot, 0.88],
            [0.8, mid, 0.78],
            [0.95, cool, 0.55],
            [1, cool, 0.35],
          ])}
        </radialGradient>
        <radialGradient id={`${id}-flank`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={B.domeReach * u} gradientTransform={oval(B.domeReach, B.domeTop)}>
          {stops([
            [0.25, mid, 0.85],
            [0.5, mid, 0.65],
            [0.8, cool, 0.4],
            [1, cool, 0.15],
          ])}
        </radialGradient>
        {/* The disc: hottest by the hole, cooling out to its ends. */}
        <radialGradient id={`${id}-disc`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={B.disc * u} gradientTransform={oval(B.disc, B.discHalf)}>
          {stops([
            [0, hot, 1],
            [0.25, hot, 0.95],
            [0.45, mid, 0.85],
            [0.75, cool, 0.5],
            [1, cool, 0],
          ])}
        </radialGradient>
        <radialGradient id={`${id}-under`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={B.underY * u} gradientTransform={`translate(${x} ${y}) scale(${(B.underX / B.underY).toFixed(4)} 1) translate(${-x} ${-y})`}>
          {stops([
            [B.underIn / B.underX, hot, 0.95],
            [0.75, mid, 0.85],
            [0.9, cool, 0.45],
            [1, cool, 0],
          ])}
        </radialGradient>
        {/* Doppler beaming: the side coming towards us (left) brighter than the side going away. */}
        <linearGradient id={`${id}-beam-g`} gradientUnits="userSpaceOnUse" x1={x - B.disc * u} y1={y} x2={x + B.disc * u} y2={y}>
          <stop offset={0} stopColor="#fff" />
          <stop offset={0.5} stopColor="#d8d8d8" />
          <stop offset={1} stopColor="#909090" />
        </linearGradient>
        <mask id={`${id}-beam`} maskUnits="userSpaceOnUse" x={x - R} y={y - R} width={2 * R} height={2 * R}>
          <rect x={x - R} y={y - R} width={2 * R} height={2 * R} fill={`url(#${id}-beam-g)`} />
        </mask>
        <clipPath id={`${id}-behind`}>
          <path clipRule="evenodd" d={hidden} />
        </clipPath>
        <clipPath id={`${id}-in-dome`}>
          <path d={dome} />
        </clipPath>
        <clipPath id={`${id}-in-under`}>
          <path d={under} />
        </clipPath>
        <clipPath id={`${id}-cut`}>
          <path d={cut} />
        </clipPath>
      </defs>
      <g mask={`url(#${id}-beam)`}>
        {/* Behind: the far half of the disc and its images; none of it inside the gap round the ring. */}
        <g clipPath={`url(#${id}-behind)`}>
          <path d={disc(true)} fill={`url(#${id}-disc)`} />
          <path d={dome} fill={`url(#${id}-flank)`} />
          <path d={dome} fill={`url(#${id}-dome)`} />
          <g clipPath={`url(#${id}-in-dome)`}>{domeStreaks}</g>
          <g clipPath={`url(#${id}-cut)`}>
            <path d={under} fill={`url(#${id}-under)`} />
            <g clipPath={`url(#${id}-in-under)`}>{underStreaks}</g>
          </g>
          {discStreaks(true)}
        </g>
        <circle cx={x} cy={y} r={u} fill="none" stroke={css(mid)} strokeWidth={Math.max(0.5, 0.02 * u)} opacity={0.6} />
        {/* In front: the disc's near half, across the shadow. */}
        <path d={disc(false)} fill={`url(#${id}-disc)`} />
        {discStreaks(false)}
      </g>
    </g>
  );
}

/**
 * Face on: the gas spiralling in, seen from a little above its plane (squashed a little), pale cloudy arms of a vortex
 * winding into a bright ring round the dark eye. Each arm is a band between two smooth logarithmic spirals, a little
 * turned from each other, widening outwards as such arms do, laid four times from wide and faint to narrow and
 * brighter (soft edges, no blur); the arms differ in width, brightness and pitch, a thin bright filament along some.
 */
function FaceOn({ x, y, r, color, tilt, opacity, id, seed = 1 }: Props) {
  const B = BLACK_HOLE;
  const u = B.ring * r;
  const rnd = randomOf(seed + 7);
  const pale = mixRgb(color, { r: 226, g: 228, b: 234 }, 0.8);
  const bright = mixRgb(color, { r: 255, g: 250, b: 242 }, 0.6);
  const arms = 6 + Math.floor(rnd() * 4);
  const pitch = 0.2 + 0.06 * rnd();
  const turn = rnd() * 2 * Math.PI;
  const r0 = 1.15;
  /** A point of a spiral (ring radii), winding inwards. */
  const at = (theta: number, start: number, k: number) => {
    const rr = r0 * Math.exp(k * theta);
    const a = start - theta;
    return `${(x + Math.cos(a) * rr * u).toFixed(2)},${(y + Math.sin(a) * rr * u).toFixed(2)}`;
  };
  const arm = (start: number, width: number, k: number) => {
    const end = Math.log(B.swirl / r0) / k;
    const steps = 40;
    const out = Array.from({ length: steps + 1 }, (_, i) => at((end * i) / steps, start, k));
    // Thin where it winds into the eye, full width from a quarter of the way out.
    const back = Array.from({ length: steps + 1 }, (_, i) => at((end * (steps - i)) / steps, start + width * Math.min(1, (steps - i) / (steps * 0.25)), k));
    return `M${out.join('L')}L${back.join('L')}Z`;
  };
  const filament = (start: number, k: number) => {
    const end = Math.log(B.swirl / r0) / k;
    return `M${Array.from({ length: 41 }, (_, i) => at((end * i) / 40, start, k)).join('L')}`;
  };
  const R = B.swirl * 1.1 * u;
  const hidden = `M${x - R},${y - R}h${2 * R}v${2 * R}h${-2 * R}Z M${x + u},${y}a${u},${u} 0 1,0 ${-2 * u},0a${u},${u} 0 1,0 ${2 * u},0Z`;
  const armList = Array.from({ length: arms }, (_, i) => ({
    start: turn + (2 * Math.PI * i) / arms + (rnd() - 0.5) * 0.4,
    width: 0.35 + 0.55 * rnd(),
    k: pitch * (0.85 + 0.3 * rnd()),
    light: 0.45 + 0.55 * rnd(),
    filament: rnd() < 0.5,
  }));
  return (
    <g opacity={opacity} transform={`rotate(${tilt.toFixed(1)} ${x} ${y}) translate(${x} ${y}) scale(1 0.82) translate(${-x} ${-y})`}>
      <defs>
        <radialGradient id={`${id}-swirl`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={B.swirl * u}>
          <stop offset={1 / B.swirl} stopColor={css(bright)} stopOpacity={0.9} />
          <stop offset={0.35} stopColor={css(pale)} stopOpacity={0.65} />
          <stop offset={0.7} stopColor={css(pale)} stopOpacity={0.28} />
          <stop offset={1} stopColor={css(pale)} stopOpacity={0} />
        </radialGradient>
        <radialGradient id={`${id}-haze`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={B.swirl * u}>
          <stop offset={1 / B.swirl} stopColor={css(pale)} stopOpacity={0.55} />
          <stop offset={0.45} stopColor={css(pale)} stopOpacity={0.22} />
          <stop offset={1} stopColor={css(pale)} stopOpacity={0} />
        </radialGradient>
        <clipPath id={`${id}-eye`}>
          <path clipRule="evenodd" d={hidden} />
        </clipPath>
      </defs>
      <g clipPath={`url(#${id}-eye)`}>
        {/* The haze of the whole vortex, then its arms, each from wide and faint to narrow and brighter. */}
        <circle cx={x} cy={y} r={B.swirl * u} fill={`url(#${id}-haze)`} />
        {armList.map((a, i) => (
          <g key={i} opacity={a.light}>
            {[1, 0.75, 0.5, 0.28].map((w, j) => (
              <path key={j} d={arm(a.start + (a.width * (1 - w)) / 2, a.width * w, a.k)} fill={`url(#${id}-swirl)`} opacity={0.2} />
            ))}
            {a.filament && <path d={filament(a.start + a.width * 0.5, a.k)} fill="none" stroke={`url(#${id}-swirl)`} strokeWidth={0.04 * u} opacity={0.6} />}
          </g>
        ))}
        <circle cx={x} cy={y} r={u * 1.2} fill="none" stroke={css(bright)} strokeWidth={0.32 * u} opacity={0.45} />
      </g>
      <circle cx={x} cy={y} r={u * 1.03} fill="none" stroke={css(bright)} strokeWidth={Math.max(0.5, 0.05 * u)} opacity={0.85} />
    </g>
  );
}
