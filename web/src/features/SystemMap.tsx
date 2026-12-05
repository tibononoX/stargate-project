// The star system map (lib/systemMap.ts lays it out): the system's structure at a glance, in the game's colours.
// Its stars glowing in the middle (a black hole dark in its disc, a pulsar a point with its beams), the orbits, the
// planets lit from their star with their rings and moons, the gate's world marked by a ring like the gate's. Still:
// nothing moves, so nothing to hold to the frame rate. Hovering a planet says what it is.
import { averageColor, biomeColors, starSystem, starName, type Environment } from '@stargate/shared';
import { useId, useMemo } from 'react';
import { systemMap } from '../lib/systemMap.ts';

const KIND: Record<string, string> = { rocky: 'a rocky world', dwarf: 'a dwarf planet', 'gas giant': 'a gas giant', 'ice giant': 'an ice giant' };

export function SystemMap({ environment, seed }: { environment: Environment; seed: number }) {
  const uid = useId().replace(/:/g, '');
  const map = useMemo(() => {
    const system = starSystem(environment, seed);
    const { r, g, b } = averageColor(biomeColors(environment, seed).front);
    return { system, layout: systemMap(system, seed, `rgb(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)})`) };
  }, [environment, seed]);
  const { system, layout } = map;
  const { width, height, cx, cy } = layout;
  const au = (d: number) => (d < 0.1 ? d.toFixed(3) : d < 10 ? d.toFixed(2) : Math.round(d).toLocaleString('en'));

  const planet = (b: (typeof layout.bodies)[number]) => {
    const shade = `${uid}-p-${b.id}`;
    // The lit side towards the stars: a gradient whose bright spot leans their way.
    const fx = 50 + 35 * Math.cos(b.lit);
    const fy = 50 + 35 * Math.sin(b.lit);
    const ringBack = b.ring ? `M${b.x - b.ring.rx},${b.y} A${b.ring.rx},${b.ring.ry} 0 0 1 ${b.x + b.ring.rx},${b.y}` : '';
    const ringFront = b.ring ? `M${b.x - b.ring.rx},${b.y} A${b.ring.rx},${b.ring.ry} 0 0 0 ${b.x + b.ring.rx},${b.y}` : '';
    return (
      <g key={b.id}>
        <title>
          {b.gate ? (system.giant ? `The gate's world, a moon of ${KIND[b.kind]}` : "The gate's world") : KIND[b.kind]}, {au(b.distance)} AU from its star
        </title>
        <defs>
          <radialGradient id={shade} cx={`${fx}%`} cy={`${fy}%`} r="75%">
            <stop offset="0" stopColor={b.color} />
            <stop offset="0.55" stopColor={b.color} />
            <stop offset="1" stopColor="rgb(8, 8, 12)" />
          </radialGradient>
        </defs>
        {b.ring && <path d={ringBack} fill="none" stroke={b.ring.color} strokeWidth={Math.max(1.2, b.r * 0.35)} />}
        <circle cx={b.x} cy={b.y} r={b.r} fill={`url(#${shade})`} />
        {b.ring && <path d={ringFront} fill="none" stroke={b.ring.color} strokeWidth={Math.max(1.2, b.r * 0.35)} />}
        {b.moons.map((m, i) => (
          <circle key={i} cx={m.x} cy={m.y} r={m.r} fill="rgb(200, 200, 205)" />
        ))}
        {b.gate && (
          <g className="system-map-gate">
            {/* A ring like the gate's, with its nine chevrons, over the world that holds it. */}
            <circle cx={b.x} cy={b.y - b.r - 13} r={6} fill="none" stroke="rgb(238, 127, 79)" strokeWidth={2} />
            {Array.from({ length: 9 }, (_, k) => {
              const a = ((k * 40 - 90) * Math.PI) / 180;
              return <circle key={k} cx={b.x + 6 * Math.cos(a)} cy={b.y - b.r - 13 + 6 * Math.sin(a)} r={0.9} fill="rgb(255, 190, 140)" />;
            })}
            <circle cx={b.x} cy={b.y} r={b.r + 3} fill="none" stroke="rgba(238, 127, 79, 0.8)" strokeWidth={1} strokeDasharray="2 2" />
          </g>
        )}
      </g>
    );
  };

  const starShape = (s: (typeof layout.stars)[number], key: string) => {
    const glow = `${uid}-g-${key}`;
    if (s.kind === 'black hole') {
      return (
        <g key={key}>
          {s.disc && <ellipse cx={s.x} cy={s.y} rx={s.r * 3.4} ry={s.r * 1.1} fill="none" stroke="rgb(255, 170, 90)" strokeWidth={3} opacity={0.85} />}
          <circle cx={s.x} cy={s.y} r={s.r * 1.25} fill="none" stroke="rgba(255, 220, 180, 0.7)" strokeWidth={1} />
          <circle cx={s.x} cy={s.y} r={s.r} fill="rgb(0, 0, 0)" />
        </g>
      );
    }
    const beams = s.kind === 'pulsar' || s.kind === 'magnetar';
    return (
      <g key={key}>
        <defs>
          <radialGradient id={glow}>
            <stop offset="0" stopColor={s.color} stopOpacity={0.55} />
            <stop offset="1" stopColor={s.color} stopOpacity={0} />
          </radialGradient>
        </defs>
        <circle cx={s.x} cy={s.y} r={s.r * 2.6 + 6} fill={`url(#${glow})`} />
        {beams && <path d={`M${s.x - 30},${s.y - 26}L${s.x + 30},${s.y + 26}`} stroke={s.color} strokeWidth={1.5} opacity={0.6} />}
        <circle cx={s.x} cy={s.y} r={s.r} fill={s.color} />
      </g>
    );
  };

  return (
    <figure className="system-map">
      <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label={`The star system: ${system.stars.map(starName).join(', ')}, ${system.planets.length} planets`}>
        {layout.dust.map((d, i) => (
          <circle key={i} cx={d.x} cy={d.y} r={d.r} fill="white" opacity={d.a} />
        ))}
        {layout.bodies.map((b) => (
          <ellipse key={`o-${b.id}`} cx={cx} cy={cy} rx={b.orbit.rx} ry={b.orbit.ry} fill="none" stroke={b.gate ? 'rgba(238, 127, 79, 0.65)' : 'rgba(255, 255, 255, 0.16)'} strokeWidth={b.gate ? 1.4 : 1} />
        ))}
        {layout.bodies.filter((b) => b.behind).map(planet)}
        {layout.stars.map((s, i) => starShape(s, `s${i}`))}
        {layout.bodies.filter((b) => !b.behind).map(planet)}
        {layout.companion && (
          <g>
            {starShape(layout.companion, 'c')}
            <text x={layout.companion.x - 14} y={layout.companion.y + 4} textAnchor="end" className="system-map-label">
              {starName(system.stars[system.layout === 'triple' ? 2 : 1]!)}, {au(layout.companion.distance)} AU off
            </text>
          </g>
        )}
      </svg>
      <figcaption className="hint">
        {system.planets.length} planets round {system.stars.slice(0, system.layout === 'close pair' || system.layout === 'triple' ? 2 : 1).map(starName).join(' and ')}; distances not to scale (each orbit a step out). Hover a planet for what it is.
      </figcaption>
    </figure>
  );
}
