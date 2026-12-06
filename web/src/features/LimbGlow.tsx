// A body's air glowing round its limb, in SVG (lib/limbAir.ts works it out): the gas giant's when the browser draws
// it, the near planets' always. Two gradients: along the limb towards the sun, its colour and strength (`stops`); by
// height, how much shows (`glowProfile`), as a mask. Drawn in a screen-blended layer: it only adds light.
import { glowProfile, GLOW_IN, GLOW_OUT, type LimbGlow } from '../lib/limbAir.ts';

/** How many points of the profile the mask's gradient takes, from under the limb to the glow's top. */
const SAMPLES = 14;

export function LimbGlowSvg({ x, y, r, glow, toward, id }: { x: number; y: number; r: number; glow: LimbGlow; /** The sun's direction on the screen (radians). */ toward: number; id: string }) {
  // A rim thinner than a pixel still shows, about a pixel thick.
  const h = Math.max(glow.height, 0.8 / r);
  const profile = { height: h, tangent: glow.tangent, chapman: glow.chapman };
  const outer = 1 + GLOW_OUT * h;
  const inner = Math.max(0, 1 - GLOW_IN * h);
  const R = r * outer;
  const c = Math.cos(toward);
  const s = Math.sin(toward);
  return (
    <>
      <defs>
        <radialGradient id={`${id}-p`} gradientUnits="userSpaceOnUse" cx={x} cy={y} r={R}>
          <stop offset={inner / outer} stopColor="#fff" stopOpacity={0} />
          {Array.from({ length: SAMPLES + 1 }, (_, i) => {
            const rho = inner + ((outer - inner) * i) / SAMPLES;
            return <stop key={i} offset={rho / outer} stopColor="#fff" stopOpacity={+glowProfile(profile, rho).toFixed(3)} />;
          })}
        </radialGradient>
        <mask id={`${id}-m`} maskUnits="userSpaceOnUse" x={x - R} y={y - R} width={2 * R} height={2 * R}>
          <circle cx={x} cy={y} r={R} fill={`url(#${id}-p)`} />
        </mask>
        <linearGradient id={`${id}-a`} gradientUnits="userSpaceOnUse" x1={x - c * r} y1={y - s * r} x2={x + c * r} y2={y + s * r}>
          {glow.stops.map((st, i) => (
            <stop key={i} offset={i / 8} stopColor={`rgb(${Math.round(st[0] * 255)}, ${Math.round(st[1] * 255)}, ${Math.round(st[2] * 255)})`} stopOpacity={st[3]} />
          ))}
        </linearGradient>
      </defs>
      <circle cx={x} cy={y} r={R} fill={`url(#${id}-a)`} mask={`url(#${id}-m)`} />
    </>
  );
}
