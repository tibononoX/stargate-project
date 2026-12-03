// A planet's landscape: its sky (computed from the atmosphere, or the painted one by day), the sun, moons
// and stars where the planet's day puts them, clouds, the biome's far features, the two seeded hill
// layers of the old app (unchanged), the biome's details, the light of the hour over all of it, and the
// weather, and what the gate stands on (a platform or the ground, around the gate's real position).
// The day is the server's: `serverNow()` and the planet's stored day. Earth (the SGC) has none.
import { planetEnvironment, skyClock, surfaceTemperature, type Environment, type Rgb } from '@stargate/shared';
import { memo, useEffect, useId, useMemo, useState, useSyncExternalStore, type CSSProperties } from 'react';
import type { Planet } from '../lib/api.ts';
import { skyLook, type SkyLook } from '../lib/atmosphere.ts';
import { frontClipPath, midClipPath } from '../lib/landscape.ts';
import { CHEVRON_CENTERS, CHEVRON_LIGHT, GATE_CENTER, HORIZON_LIGHT, airGlow, type GateLights } from '../lib/gateLight.ts';
import { buildMount, type GateBox } from '../lib/mount.ts';
import { buildScene, type GlowSlot, type LitSlot, type SceneGeometry, type Shape } from '../lib/scene.ts';
import { serverNow } from '../lib/store.ts';

const subscribe = (onChange: () => void) => {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
};
export const useViewportWidth = () => useSyncExternalStore(subscribe, () => window.innerWidth);
const useViewportHeight = () => useSyncExternalStore(subscribe, () => window.innerHeight);

/** The server's time, refreshed every `ms` (the sky moves slowly: a few seconds is smooth enough). */
function useServerNow(ms: number, frozen: number | undefined): number {
  const [now, setNow] = useState(() => frozen ?? serverNow());
  useEffect(() => {
    if (frozen !== undefined) return;
    setNow(serverNow());
    const id = window.setInterval(() => setNow(serverNow()), ms);
    return () => window.clearInterval(id);
  }, [ms, frozen]);
  return frozen ?? now;
}

const GLOW_COLORS: Record<GlowSlot, string> = {
  lava: '#ff6a1a',
  crystal: '#d8b8ff',
  ember: '#ffb347',
  firefly: '#e8ff7a',
  spore: '#c8a0ff',
};

const rgb = (c: Rgb) => `rgb(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)})`;
const times = (c: Rgb, light: Rgb): Rgb => ({ r: (c.r * light.r) / 255, g: (c.g * light.g) / 255, b: (c.b * light.b) / 255 });
const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });

/** The palette slots, lit for this moment: far ones veiled more by the air than near ones. */
function slotColors(geometry: SceneGeometry, look: SkyLook): CSSProperties {
  const vars: Record<string, string> = {};
  for (const [slot, color] of Object.entries(geometry.palette) as [LitSlot, Rgb][]) {
    const lit = times(color, look.light);
    const veil = slot.startsWith('far') ? Math.min(0.85, look.aerial * 2.2 + 0.25) : slot.startsWith('m') ? look.aerial : 0;
    vars[`--${slot}`] = rgb(mixRgb(lit, times(look.horizon, look.light), veil));
  }
  for (const [slot, color] of Object.entries(GLOW_COLORS)) vars[`--${slot}`] = color;
  vars['--cloud'] = rgb(look.cloud);
  vars['--night'] = look.night.toFixed(3);
  return vars as CSSProperties;
}

const at = (gate: GateBox, [x, y]: readonly [number, number]) => [gate.cx + ((x - 400) / 800) * gate.size, gate.top + (y / 800) * gate.size] as const;

/**
 * The gate's lights around it. `air`: the glow of the air itself, sized and strengthened by how much the
 * air scatters (`glow`, 0 clear to 1 hazy; none without air). `land`: the light falling on the hills
 * behind, clipped to them, whatever the air.
 */
function castLights(gate: GateBox, lights: GateLights, glow: number): { air: string | null; land: string | null } {
  const s = gate.size;
  const [cx, cy] = at(gate, GATE_CENTER);
  const px = (n: number) => Math.round(n);
  const air: string[] = [];
  const land: string[] = [];
  if (glow > 0.01) {
    const a = (k: number) => (k * Math.min(1, 0.25 + glow)).toFixed(3);
    for (const i of lights.chevrons) {
      const [x, y] = at(gate, CHEVRON_CENTERS[i]!);
      air.push(`radial-gradient(circle ${px((0.07 + 0.12 * glow) * s)}px at ${px(x)}px ${px(y)}px, rgba(${CHEVRON_LIGHT}, ${a(0.45)}), transparent)`);
    }
    if (lights.horizon) {
      air.push(`radial-gradient(circle ${px((0.52 + 0.3 * glow) * s)}px at ${px(cx)}px ${px(cy)}px, rgba(${HORIZON_LIGHT}, ${a(0.35)}) ${px(0.45 * s)}px, transparent)`);
    }
  }
  for (const i of lights.chevrons) {
    const [x, y] = at(gate, CHEVRON_CENTERS[i]!);
    land.push(`radial-gradient(circle ${px(0.22 * s)}px at ${px(x)}px ${px(y)}px, rgba(${CHEVRON_LIGHT}, 0.35), transparent)`);
  }
  if (lights.horizon) {
    land.push(`radial-gradient(ellipse ${px(0.9 * s)}px ${px(0.6 * s)}px at ${px(cx)}px ${px(cy)}px, rgba(${HORIZON_LIGHT}, 0.4), rgba(${HORIZON_LIGHT}, 0.12) 50%, transparent)`);
  }
  return { air: air.length ? air.join(', ') : null, land: land.length ? land.join(', ') : null };
}

/** Pools of light on the ground (or platform) in front: blue before the open gate, orange under the low chevrons. */
function castPools(gate: GateBox, lights: GateLights, cut: number): string {
  const s = gate.size;
  const pools: string[] = [];
  if (lights.horizon) {
    pools.push(`radial-gradient(ellipse ${Math.round(0.62 * s)}px ${Math.round(0.16 * s)}px at ${Math.round(gate.cx)}px ${Math.round(cut + 0.03 * s)}px, rgba(${HORIZON_LIGHT}, 0.7), rgba(${HORIZON_LIGHT}, 0.2) 55%, transparent)`);
  }
  for (const i of lights.chevrons) {
    const [x, y] = at(gate, CHEVRON_CENTERS[i]!);
    if (y < cut - 0.3 * s) continue; // too high to light the ground
    const buried = y > cut;
    pools.push(`radial-gradient(ellipse ${Math.round(0.2 * s)}px ${Math.round(0.06 * s)}px at ${Math.round(x)}px ${Math.round(cut + 0.012 * s)}px, rgba(${CHEVRON_LIGHT}, ${buried ? 0.45 : 0.7}), transparent)`);
  }
  return pools.length ? pools.join(', ') : 'none';
}

/** Each channel times the light, then mixed towards `haze` by `veil`. */
function lightMatrix(light: Rgb, haze: Rgb, veil: number): string {
  const k = (c: number) => ((c / 255) * (1 - veil)).toFixed(4);
  const o = (c: number) => ((c / 255) * veil).toFixed(4);
  return `${k(light.r)} 0 0 0 ${o(haze.r)} 0 ${k(light.g)} 0 0 ${o(haze.g)} 0 0 ${k(light.b)} 0 ${o(haze.b)} 0 0 0 1 0`;
}

const paint = (slot: LitSlot | GlowSlot | undefined) => (slot ? `var(--${slot})` : 'none');

const Shapes = memo(function Shapes({ shapes, width, height, className }: { shapes: Shape[]; width: number; height: number; className: string }) {
  if (shapes.length === 0) return null;
  return (
    <svg className={className} width={width} height={height} viewBox={`0 0 ${width} ${height}`} aria-hidden="true">
      {shapes.map((s, i) => (
        <path
          key={i}
          d={s.d}
          className={s.className}
          style={{ fill: paint(s.fill), stroke: paint(s.stroke), strokeWidth: s.width, strokeLinecap: 'round', opacity: s.opacity }}
        />
      ))}
    </svg>
  );
});

function moonPath(x: number, y: number, r: number, lit: number, waxing: boolean): string {
  const rx = Math.abs(1 - 2 * lit) * r;
  const first = waxing ? 1 : 0;
  const second = lit < 0.5 ? 1 - first : first;
  return `M${x},${y - r}A${r},${r} 0 0,${first} ${x},${y + r}A${rx},${r} 0 0,${second} ${x},${y - r}Z`;
}

export type SceneFrame = { width: number; height: number; viewportWidth: number; viewportHeight: number };

export function PlanetScene({
  planet,
  environment,
  time,
  frame,
  gate,
  onLight,
  lights,
}: {
  planet: Pick<Planet, 'seed' | 'colors' | 'alarm'> & { environment?: Environment | null };
  /** An environment being edited, instead of the planet's. */
  environment?: Environment;
  /** A fixed server time (the editor's time slider), instead of now. */
  time?: number;
  /** A fixed box (the editor's preview), instead of the window. */
  frame?: SceneFrame;
  /** Where the gate is, to stand it on something. */
  gate?: GateBox | null;
  /** The light of the hour, for the gate art (null: none, as on Earth). */
  onLight?: (light: Rgb | null) => void;
  /** The gate's own lights (lit chevrons, the event horizon), cast on the land around it. */
  lights?: GateLights;
}) {
  const winW = useViewportWidth();
  const winH = useViewportHeight();
  const vw = frame?.viewportWidth ?? winW;
  const vh = frame?.viewportHeight ?? winH;
  const width = frame?.width ?? Math.max(1920, winW);
  const height = frame?.height ?? Math.max(1080, winH);
  const stored = planet.environment;
  const env = useMemo(
    () => environment ?? planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: stored ?? null }),
    [environment, stored, planet.seed, planet.colors],
  );
  const now = useServerNow(3000, time);
  const uid = useId().replace(/:/g, '');
  const bloomId = `sun-bloom-${uid}`;
  const landId = `land-light-${uid}`;
  const farId = `far-light-${uid}`;

  const temperature = useMemo(() => surfaceTemperature(env), [env]);
  const geometry = useMemo(
    () => buildScene({ seed: planet.seed, environment: env, colors: planet.colors, width, height, viewportWidth: vw, viewportHeight: vh, temperature }),
    [planet.seed, planet.colors, env, width, height, vw, vh, temperature],
  );
  const mount = useMemo(
    () => (gate ? buildMount({ seed: planet.seed, environment: env, gate, width, height }) : null),
    [gate?.cx, gate?.top, gate?.size, planet.seed, env, width, height],
  );
  const clock = skyClock(env, planet.seed, now);
  const look = skyLook(env, clock);
  const lightKey = planet.alarm ? '' : `${Math.round(look.light.r)},${Math.round(look.light.g)},${Math.round(look.light.b)}`;
  useEffect(() => {
    onLight?.(lightKey ? look.light : null);
  }, [lightKey]);
  useEffect(() => () => onLight?.(null), []);
  if (planet.alarm) return null;

  const k = vw > 650 ? 1 : vw / 638;
  const horizon = geometry.horizon;
  const place = (body: { altitude: number; across: number }) => ({
    x: vw / 2 + body.across * vw * 0.46,
    y: horizon - (body.altitude / 90) * horizon * 0.95,
  });
  const sun = place(clock.sun);
  const glowY = Math.max(sun.y, horizon - 20);
  const skyStops = look.stops.map((s) => `${s.color} ${((s.at / 100) * horizon * 100) / height}%`).join(', ');
  const lightIsWhite = look.light.r > 252 && look.light.g > 252 && look.light.b > 252;
  const style = { width, height, ...slotColors(geometry, look) } as CSSProperties;
  const mid = midClipPath(planet.seed, vw);
  const front = frontClipPath(planet.seed, vw);
  const moonOpacity = (alt: number) => (alt < -1 ? 0 : (0.45 + 0.55 * look.night) * (1 - look.overcast.opacity));

  // The land is lit (and the far hills veiled) by a colour matrix on each layer, applied before its clip
  // path: a multiply layer clipped on top left a bright seam along every edge, from antialiasing.
  const haze = times(look.horizon, look.light);
  const veiled = look.aerial > 0.01;
  const landFilter = lightIsWhite ? undefined : `url(#${landId})`;
  const farFilter = lightIsWhite && !veiled ? undefined : `url(#${farId})`;
  // The gate's lights on the land: screen-blended glows, strongest at night.
  const castOpacity = 0.25 + 0.75 * look.night;
  const cast = gate && lights && (lights.horizon || lights.chevrons.length > 0) ? castLights(gate, lights, airGlow(env.atmosphere)) : null;
  const ground = (clip: string) => <div className="scene-layer" style={{ clipPath: clip, background: planet.colors.front, filter: landFilter }} />;

  return (
    <>
    <div className={frame ? 'planet-scene framed' : 'planet-scene'} style={style} aria-hidden="true">
      {env.sky === 'painted' && <div className="scene-layer" style={{ background: planet.colors.sky }} />}
      <div className="scene-layer" style={{ background: `linear-gradient(to bottom, ${skyStops})`, opacity: look.computedOpacity }} />
      <div
        className="scene-layer"
        style={{
          background: `radial-gradient(circle at ${sun.x}px ${glowY}px, ${look.glow.inner} 0, ${look.glow.outer} ${180 * k}px, transparent ${620 * k}px)`,
        }}
      />
      {look.stars > 0.01 && (
        <svg className="scene-layer" width={width} height={height} style={{ opacity: look.stars }}>
          <g transform={`rotate(${clock.starRotation} ${geometry.stars.pole.x} ${geometry.stars.pole.y})`}>
            <path d={geometry.stars.dim} stroke="#dfe8ff" strokeWidth={1.4 * k} strokeLinecap="round" opacity={0.7} />
            <path d={geometry.stars.bright} stroke="#ffffff" strokeWidth={2.4 * k} strokeLinecap="round" className="scene-twinkle" />
          </g>
        </svg>
      )}
      {geometry.aurora && look.night > 0.6 && (
        <div className="scene-aurora" style={{ '--aurora': geometry.aurora.color, opacity: (look.night - 0.6) * 2.5 * look.stars, top: horizon * 0.08, height: horizon * 0.7 } as CSSProperties} />
      )}
      <svg className="scene-layer" width={width} height={height}>
        {look.sun.opacity > 0.01 && (
          <>
            <defs>
              <radialGradient id={bloomId}>
                <stop offset="0" stopColor={look.sun.bloom} />
                <stop offset="1" stopColor={look.sun.bloom} stopOpacity={0} />
              </radialGradient>
            </defs>
            <circle cx={sun.x} cy={sun.y} r={look.sun.radius * 4 * k} fill={`url(#${bloomId})`} />
            <circle cx={sun.x} cy={sun.y} r={look.sun.radius * k} fill={look.sun.color} opacity={look.sun.opacity} />
          </>
        )}
        {clock.moons.map((moon, i) => {
          const p = place(moon);
          const r = 11 * moon.size * k;
          const o = moonOpacity(moon.altitude);
          if (o <= 0) return null;
          const tint = mixRgb({ r: 222, g: 220, b: 214 }, { r: 222, g: 190, b: 140 }, moon.tint);
          return (
            <g key={i} opacity={o}>
              <circle cx={p.x} cy={p.y} r={r} fill="rgba(20, 24, 36, 0.35)" />
              <path d={moonPath(p.x, p.y, r, moon.illumination, moon.waxing)} fill={rgb(tint)} />
            </g>
          );
        })}
      </svg>
      {geometry.clouds.map((c, i) => (
        <div
          key={i}
          className="scene-cloud"
          style={{ top: c.y, '--span': vw + 400, animationDuration: `${c.duration}s`, animationDelay: `${c.delay}s`, opacity: c.opacity } as CSSProperties}
        >
          <svg width={360 * c.scale} height={140 * c.scale} viewBox="-180 -100 360 140">
            <path d={c.d} style={{ fill: 'var(--cloud)' }} />
          </svg>
        </div>
      ))}
      {look.overcast.opacity > 0.01 && <div className="scene-layer" style={{ background: look.overcast.color, opacity: look.overcast.opacity }} />}
      <Shapes shapes={geometry.far} width={width} height={height} className="scene-layer" />
      <svg className="scene-filters" width="0" height="0" aria-hidden="true">
        <filter id={landId} colorInterpolationFilters="sRGB">
          <feColorMatrix type="matrix" values={lightMatrix(look.light, haze, 0)} />
        </filter>
        <filter id={farId} colorInterpolationFilters="sRGB">
          <feColorMatrix type="matrix" values={lightMatrix(look.light, haze, veiled ? look.aerial : 0)} />
        </filter>
      </svg>
      <div className="scene-layer" style={{ clipPath: mid, background: planet.colors.mid, filter: farFilter }} />
      <div className="scene-layer" style={{ clipPath: front, background: planet.colors.front, filter: landFilter }} />
      <Shapes shapes={geometry.details} width={width} height={height} className="scene-layer" />
      <div className="scene-layer" style={{ opacity: 0.2 + 0.8 * look.night }}>
        <Shapes shapes={geometry.glow} width={width} height={height} className="scene-layer scene-glow" />
      </div>
      {cast?.air && <div className="scene-layer scene-cast scene-horizon-light" style={{ background: cast.air, opacity: castOpacity }} />}
      {cast?.land && <div className="scene-layer scene-cast" style={{ clipPath: mid, background: cast.land, opacity: castOpacity }} />}
      <div className="scene-particles" style={{ '--fall': vh + 60 } as CSSProperties}>
        {geometry.particles.map((p, i) => (
          <span
            key={i}
            className={`scene-p scene-p-${p.kind}`}
            style={{ left: p.x, top: p.y, width: p.kind === 'rain' ? 1.2 : p.size, height: p.size, animationDuration: `${p.duration}s`, animationDelay: `${p.delay}s`, '--drift': p.drift } as CSSProperties}
          />
        ))}
      </div>
      {mount && !mount.inFront && (
        <>
          {ground(mount.ground)}
          <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
        </>
      )}
    </div>
    {mount?.inFront && (
      <div className={frame ? 'planet-scene planet-scene-front framed' : 'planet-scene planet-scene-front'} style={style} aria-hidden="true">
        {ground(mount.ground)}
        <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
        {cast && gate && (
          <div className="scene-layer scene-cast" style={{ clipPath: mount.lit, background: castPools(gate, lights!, mount.cut), opacity: castOpacity }} />
        )}
      </div>
    )}
    </>
  );
}
