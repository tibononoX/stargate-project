// A weather as a small drawing, in the game's flat look (the forecast: features/Forecast.tsx). By night, the moon for the sun.
import type { WeatherKind } from '@stargate/shared';

const SUN = '#f0a04b';
const MOON = '#c9d2e0';
const CLOUD = '#b9bdc4';
const DARK = '#7d838d';
const RAIN = '#7fb4e6';
const SNOW = '#eef4fb';

const cloud = (fill: string, y = 0) => <path d={`M7 ${19 + y}h11.5a4 4 0 0 0 .6-7.96A6 6 0 0 0 7.6 ${9.9 + y}A4.6 4.6 0 0 0 7 ${19 + y}z`} fill={fill} />;
const lines = (d: string, stroke: string, width = 1.6) => <path d={d} stroke={stroke} strokeWidth={width} strokeLinecap="round" fill="none" />;
const flakes = (points: readonly (readonly [number, number])[]) => points.map(([x, y]) => <circle key={`${x},${y}`} cx={x} cy={y} r={1.25} fill={SNOW} />);

function Light({ night, small = false }: { night: boolean; small?: boolean }) {
  const [x, y, r] = small ? [8, 8, 3.6] : [12, 12, 5];
  if (night) return <path d={`M${x + r * 0.35} ${y - r}a${r} ${r} 0 1 0 ${r * 0.75} ${r * 1.45}a${r * 0.95} ${r * 0.95} 0 0 1 ${-r * 0.75} ${-r * 1.45}z`} fill={MOON} />;
  const rays = Array.from({ length: 8 }, (_, i) => [Math.cos((i * Math.PI) / 4), Math.sin((i * Math.PI) / 4)] as const);
  return (
    <>
      <circle cx={x} cy={y} r={r} fill={SUN} />
      {lines(rays.map(([c, s]) => `M${(x + c * (r + 1.8)).toFixed(1)} ${(y + s * (r + 1.8)).toFixed(1)}L${(x + c * (r + (small ? 3 : 4))).toFixed(1)} ${(y + s * (r + (small ? 3 : 4))).toFixed(1)}`).join(''), SUN, 1.5)}
    </>
  );
}

function drawn(kind: WeatherKind, night: boolean) {
  switch (kind) {
    case 'clear':
      return <Light night={night} />;
    case 'few':
    case 'scattered':
      return (
        <>
          <Light night={night} small />
          {cloud(kind === 'few' ? CLOUD : '#a4a9b2', 1)}
        </>
      );
    case 'cloudy':
      return cloud(DARK);
    case 'rain':
      return (
        <>
          {cloud(CLOUD, -4)}
          {lines('M8.5 17.5l-1.2 3.4M13 17.5l-1.2 3.4M17.5 17.5l-1.2 3.4', RAIN)}
        </>
      );
    case 'storm':
      return (
        <>
          {cloud(DARK, -4)}
          <path d="M13.4 12.5l-4.2 6h2.9l-1.3 4.6 4.8-6.4h-3l1.9-4.2z" fill="#ffd257" />
        </>
      );
    case 'snow':
    case 'blizzard':
      return (
        <>
          {cloud(kind === 'snow' ? CLOUD : DARK, -4)}
          {flakes([[8, 18.6], [12.4, 20.8], [16.8, 18.6]])}
          {kind === 'blizzard' && lines('M4 22.4h7M14 22.8h6', SNOW, 1.2)}
        </>
      );
    case 'fog':
      return lines('M4 8.5h13M7 12.5h13M4 16.5h15', CLOUD, 2);
    case 'mist':
      return lines('M4 9q3-2.6 6 0t6 0t4 0M4 13.5q3-2.6 6 0t6 0t4 0M4 18q3-2.6 6 0t6 0t4 0', '#b8a9e0', 1.7);
    case 'dust':
      return lines('M3.5 9h11a2.6 2.6 0 1 0-2.6-2.6M3.5 13h15a2.6 2.6 0 1 1-2.6 2.6M3.5 17h8', '#d2a265', 1.8);
    case 'ash':
      return (
        <>
          {cloud('#6b6460', -4)}
          {[[8, 18.2], [11, 21.2], [14.2, 18.6], [17.4, 20.8]].map(([x, y]) => (
            <rect key={x} x={x! - 0.9} y={y! - 0.9} width={1.8} height={1.8} fill="#c8bdb4" transform={`rotate(30 ${x} ${y})`} />
          ))}
        </>
      );
  }
}

export function WeatherIcon({ kind, night, size = 24 }: { kind: WeatherKind; night: boolean; size?: number }) {
  return (
    <svg className="weatherIcon" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
      {drawn(kind, night)}
    </svg>
  );
}
