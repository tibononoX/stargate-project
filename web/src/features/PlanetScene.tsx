// A planet's landscape: its sky (computed from the atmosphere, or the painted one by day), the sun, moons
// and stars where the planet's day puts them, clouds, the biome's far features, the two seeded hill
// layers of the old app (unchanged), the biome's details, the light of the hour over all of it, and the
// weather, and what the gate stands on (a platform or the ground, around the gate's real position).
// The day is the server's: `serverNow()` and the planet's stored day. Earth (the SGC) has none.
import { planetEnvironment, skyClock, surfaceTemperature, type Environment, type Rgb } from '@stargate/shared';
import { memo, useEffect, useId, useMemo, useRef, useState, useSyncExternalStore, type CSSProperties } from 'react';
import type { Planet } from '../lib/api.ts';
import { skyLook, type SkyLook } from '../lib/atmosphere.ts';
import { frontClipPath, midClipPath } from '../lib/landscape.ts';
import { airBloom, airGlow, gateEmitters, type Emitter, type GateLights } from '../lib/gateLight.ts';
import { buildMount, type GateBox } from '../lib/mount.ts';
import { buildScene, type GlowSlot, type LitSlot, type SceneGeometry, type Shape } from '../lib/scene.ts';
import { serverNow } from '../lib/store.ts';

const subscribe = (onChange: () => void) => {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
};
export const useViewportWidth = () => useSyncExternalStore(subscribe, () => window.innerWidth);
const useViewportHeight = () => useSyncExternalStore(subscribe, () => window.innerHeight);

/**
 * Re-renders the sky as often as it visibly changes: it measures how fast the colours and the sun and
 * moons move, and waits until the next change would be about half a colour step or half a pixel. Every
 * 3 s at noon, much more often at dusk and dawn, never more than ~12 times a second.
 */
function useSkyTicks(frozen: boolean, now: number, signature: { current: number[] | null }) {
  const [, setTick] = useState(0);
  const last = useRef<{ t: number; sig: number[] } | null>(null);
  const wait = useRef(250);
  useEffect(() => {
    if (frozen) return;
    const sig = signature.current;
    const prev = last.current;
    if (sig && prev && now > prev.t) {
      let change = 0;
      sig.forEach((v, i) => (change = Math.max(change, Math.abs(v - (prev.sig[i] ?? v)))));
      const rate = change / (now - prev.t);
      wait.current = rate > 0 ? Math.min(3000, Math.max(80, 0.5 / rate)) : 3000;
    }
    if (sig && (!prev || now > prev.t)) last.current = { t: now, sig };
    const id = window.setTimeout(() => setTick((n) => n + 1), wait.current);
    return () => window.clearTimeout(id);
  });
}

/**
 * The stars turn with the planet: one CSS rotation per planet day around the pole, set going in step with
 * the server's clock when the field appears. Turning on the compositor, they never jump.
 */
function StarField({ dayMs, phase, pole, width, height, dim, bright, k }: { dayMs: number; phase: number; pole: { x: number; y: number }; width: number; height: number; dim: string; bright: string; k: number }) {
  const [delay] = useState(() => -phase * dayMs);
  return (
    <div className="scene-layer scene-stars" style={{ transformOrigin: `${pole.x}px ${pole.y}px`, animationDuration: `${dayMs}ms`, animationDelay: `${delay}ms` }}>
      <svg className="scene-layer" width={width} height={height}>
        <path d={dim} stroke="#dfe8ff" strokeWidth={1.4 * k} strokeLinecap="round" opacity={0.7} />
        <path d={bright} stroke="#ffffff" strokeWidth={2.4 * k} strokeLinecap="round" className="scene-twinkle" />
      </svg>
    </div>
  );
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

const emitMatrix = ([r, g, b]: [number, number, number]) => `${r.toFixed(4)} 0 0 0 0 0 ${g.toFixed(4)} 0 0 0 0 0 ${b.toFixed(4)} 0 0 0 0 0 1 0`;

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
  const now = time ?? serverNow();
  const signature = useRef<number[] | null>(null);
  useSkyTicks(time !== undefined, now, signature);
  const uid = useId().replace(/:/g, '');
  const bloomId = `sun-bloom-${uid}`;
  const landId = `land-light-${uid}`;
  const farId = `far-light-${uid}`;
  const emitId = `emit-${uid}`;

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
  // What the eye would see change: the light, the sky's colours, where the sun and moons are.
  const sig = [look.light.r, look.light.g, look.light.b, sun.x, sun.y];
  for (const stop of look.stops) for (const n of stop.color.match(/[\d.]+/g) ?? []) sig.push(Number(n));
  for (const moon of clock.moons) {
    const p = place(moon);
    sig.push(p.x, p.y);
  }
  signature.current = sig;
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
  // Each light adds what it brings, times the colour of what it falls on: the ground (and the platform) is
  // drawn again, lit by that light only, masked by its falloff, and added (screen) on top.
  const exposure = 0.2 + 0.8 * look.night;
  const shining = gate && lights && (lights.horizon || lights.chevrons.length > 0) ? lights : null;
  const bloom = gate && shining ? airBloom(gate, shining, airGlow(env.atmosphere)) : null;
  const emitters = gate && shining && mount ? gateEmitters(gate, shining, mount.cut, exposure) : [];
  const emitted = (e: Emitter, i: number, layers: React.ReactNode) => (
    <div key={i} className="scene-layer scene-cast" style={{ maskImage: e.mask, WebkitMaskImage: e.mask }}>
      {layers}
    </div>
  );
  const litBy = (e: Emitter) => {
    const vars: Record<string, string> = {};
    for (const [slot, c] of Object.entries(geometry.palette)) vars[`--${slot}`] = rgb({ r: Math.min(255, c.r * e.color[0]), g: Math.min(255, c.g * e.color[1]), b: Math.min(255, c.b * e.color[2]) });
    return vars as CSSProperties;
  };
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
        <div className="scene-layer" style={{ opacity: look.stars }}>
          {time === undefined ? (
            <StarField
              key={`${env.day.minutes}:${env.day.offset}:${vw}x${vh}`}
              dayMs={env.day.minutes * 60_000}
              phase={clock.phase}
              pole={geometry.stars.pole}
              width={width}
              height={height}
              dim={geometry.stars.dim}
              bright={geometry.stars.bright}
              k={k}
            />
          ) : (
            <svg className="scene-layer" width={width} height={height}>
              <g transform={`rotate(${clock.starRotation} ${geometry.stars.pole.x} ${geometry.stars.pole.y})`}>
                <path d={geometry.stars.dim} stroke="#dfe8ff" strokeWidth={1.4 * k} strokeLinecap="round" opacity={0.7} />
                <path d={geometry.stars.bright} stroke="#ffffff" strokeWidth={2.4 * k} strokeLinecap="round" />
              </g>
            </svg>
          )}
        </div>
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
        {emitters.map((e, i) => (
          <filter key={i} id={`${emitId}-${i}`} colorInterpolationFilters="sRGB">
            <feColorMatrix type="matrix" values={emitMatrix(e.color)} />
          </filter>
        ))}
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
      {emitters.map((e, i) => emitted(e, i, <div className="scene-layer" style={{ clipPath: front, background: planet.colors.front, filter: `url(#${emitId}-${i})` }} />))}
      {bloom && <div className="scene-layer scene-cast scene-horizon-light" style={{ background: bloom, opacity: 0.25 + 0.75 * look.night }} />}
      <div className="scene-particles" style={{ '--fall': vh + 60 } as CSSProperties}>
        {geometry.particles.map((p, i) => (
          <span
            key={i}
            className={`scene-p scene-p-${p.kind}`}
            style={{ left: p.x, top: p.y, width: p.kind === 'rain' ? 1.2 : p.size, height: p.size, animationDuration: `${p.duration}s`, animationDelay: `${p.delay}s`, '--drift': p.drift } as CSSProperties}
          />
        ))}
      </div>
      {mount && mount.behind.length > 0 && <Shapes shapes={mount.behind} width={width} height={height} className="scene-layer" />}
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
        {emitters.map((e, i) =>
          emitted(
            e,
            i,
            <>
              <div className="scene-layer" style={{ clipPath: mount.ground, background: planet.colors.front, filter: `url(#${emitId}-${i})` }} />
              <div className="scene-layer" style={litBy(e)}>
                <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
              </div>
            </>,
          ),
        )}
      </div>
    )}
    </>
  );
}
