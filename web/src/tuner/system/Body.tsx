// The star system viewer's picture of a planet's body (SystemViewer.tsx, its step "Its body"): a cut through it, its core as big as its iron makes it,
// its mantle, its crust as its regime has it, its air twenty times as thick as its scale height, its magnetic field's lines round it when it has one,
// Earth's size beside it. A diagram, drawn once.
import { REGIME_WORDS, type PlanetBody, type Regime } from '@stargate/shared';

/** How much thicker its air is drawn than it is. */
const AIR_DRAWN = 20;
const CRUSTS: Record<Regime, string> = {
  plates: 'rgb(176, 150, 112)',
  stagnant: 'rgb(130, 112, 96)',
  episodic: 'rgb(110, 70, 58)',
  heatpipe: 'rgb(236, 110, 40)',
  ice: 'rgb(200, 226, 240)',
  dead: 'rgb(120, 118, 114)',
};

/** Its core's share of its radius, about: its iron, at the density iron has squeezed in a world that size. */
export function coreShare(body: Pick<PlanetBody, 'iron' | 'density' | 'radius'>): number {
  return Math.min(0.85, Math.max(0.1, Math.cbrt((body.iron * body.density) / (8.1 * (1 + 0.27 * body.radius ** 1.5)))));
}

export function BodyCut({ body, pressure }: { body: PlanetBody; /** Its air's, bar. */ pressure: number }) {
  const [w, h] = [860, 460];
  const [cx, cy] = [250, h / 2];
  const most = Math.max(body.radius, 1);
  const r = (170 * body.radius) / most;
  const earth = 170 / most;
  const core = coreShare(body) * r;
  const crust = Math.max(2.5, r * 0.018);
  const air = pressure > 0.003 ? Math.max(1.5, ((body.scaleHeight * AIR_DRAWN) / body.radiusKm) * r) : 0;
  const field = body.magnetic >= 0.05;
  // (A dipole's lines: r = L cos² of the latitude, L in radii, further out the stronger it is.)
  const lines = field
    ? [1.35, 1.7, 2.15].map((l) => {
        const L = l * Math.min(1.3, Math.cbrt(body.magnetic) * 0.9 + 0.2);
        const pts: string[] = [];
        for (let k = 0; k <= 60; k++) {
          const lat = -Math.acos(Math.min(1, Math.sqrt(1 / L))) + (2 * Math.acos(Math.min(1, Math.sqrt(1 / L))) * k) / 60;
          const rr = L * Math.cos(lat) ** 2 * r;
          pts.push(`${(rr * Math.cos(lat)).toFixed(1)},${(-rr * Math.sin(lat)).toFixed(1)}`);
        }
        return pts.join(' ');
      })
    : [];
  // Its labels down the right, each led to its part (at so far out, at so many degrees round from its right).
  const labels: { title: string; lines: string[]; at: [number, number] }[] = [
    ...(air > 0 ? [{ title: 'Its air', lines: [`${pressure < 0.01 ? pressure.toFixed(3) : pressure.toFixed(2)} bar, thinning by e every ${body.scaleHeight.toFixed(1)} km`, `(drawn ${AIR_DRAWN} times as thick)`], at: [r + crust + air / 2, 62] as [number, number] }] : []),
    { title: 'Its crust', lines: [REGIME_WORDS[body.regime]], at: [r - crust / 2, 44] },
    { title: 'Its mantle', lines: ['rock, hot and slowly flowing'], at: [(r + core) / 2, 26] },
    { title: `Its core, ${body.core}`, lines: [`about ${Math.round(coreShare(body) * 100)} % of its radius:`, `its iron, ${Math.round(body.iron * 100)} % of its mass`], at: [core * 0.6, 0] },
    ...(field ? [{ title: 'Its magnetic field', lines: [`× ${body.magnetic.toFixed(2)} Earth’s, from its molten core`], at: [r * 1.32, -24] as [number, number] }] : []),
    ...(Math.abs(body.radius - 1) > 0.05 ? [{ title: 'Earth’s size', lines: [`this world × ${body.radius.toFixed(2)}, ${body.radiusKm.toLocaleString('en')} km in radius`], at: [earth, -48] as [number, number] }] : []),
  ];
  const lx = cx + 230;
  return (
    <svg className="sv-body" viewBox={`0 0 ${w} ${h}`} role="img" aria-label="A cut through the planet">
      <defs>
        <radialGradient id="sv-mantle">
          <stop offset="0%" stopColor="rgb(214, 96, 40)" />
          <stop offset="100%" stopColor="rgb(92, 34, 22)" />
        </radialGradient>
        <radialGradient id="sv-core">
          <stop offset="0%" stopColor={body.core === 'molten' ? 'rgb(255, 236, 150)' : 'rgb(196, 196, 200)'} />
          <stop offset="100%" stopColor={body.core === 'molten' ? 'rgb(240, 150, 50)' : 'rgb(110, 112, 118)'} />
        </radialGradient>
      </defs>
      <g transform={`translate(${cx} ${cy})`}>
        {lines.map((p, i) => (
          <g key={i} fill="none" stroke="rgba(120, 170, 255, 0.45)" strokeWidth="1.2">
            <polyline points={p} />
            <polyline points={p} transform="scale(-1 1)" />
          </g>
        ))}
        {air > 0 && <circle r={r + crust + air} fill={`rgba(120, 170, 230, ${Math.min(0.55, 0.15 + 0.12 * Math.log10(1 + pressure * 10))})`} />}
        <circle r={r} fill={CRUSTS[body.regime]} />
        <circle r={r - crust} fill="url(#sv-mantle)" />
        <circle r={core} fill="url(#sv-core)" />
        {Math.abs(body.radius - 1) > 0.05 && <circle r={earth} fill="none" stroke="rgba(255,255,255,0.4)" strokeDasharray="5 5" />}
      </g>
      {labels.map((l, i) => {
        const y = cy - ((labels.length - 1) / 2) * 66 + i * 66;
        const [far, deg] = l.at;
        const [ax, ay] = [cx + far * Math.cos((deg * Math.PI) / 180), cy - far * Math.sin((deg * Math.PI) / 180)];
        return (
          <g key={l.title}>
            <circle cx={ax} cy={ay} r="2.5" fill="white" />
            <polyline points={`${ax},${ay} ${lx - 14},${y} ${lx - 4},${y}`} fill="none" stroke="rgba(255,255,255,0.4)" />
            <text x={lx} y={y + 4} fill="rgb(226,222,216)" fontSize="14">
              {l.title}
              {l.lines.map((line, k) => (
                <tspan key={k} x={lx} dy="16" fill="rgb(160,156,150)" fontSize="12">
                  {line}
                </tspan>
              ))}
            </text>
          </g>
        );
      })}
    </svg>
  );
}
