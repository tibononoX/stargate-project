// A planet's landscape: its sky (computed from the atmosphere, or the painted one by day), the sun, moons
// and stars where the planet's day puts them, clouds, the biome's far features, the two seeded hill
// layers of the old app (unchanged), the biome's details, the light of the hour over all of it, and the
// weather, and what the gate stands on (a platform or the ground, around the gate's real position).
// The day is the server's: `serverNow()` and the planet's stored day. Earth (the SGC) has none.
import { averageColor, gasGiant, giantColor, giantNow, giantPhase, groundWetness, lightningAt, nextLightning, planetEnvironment, skyClock, surfaceTemperature, weatherAt, type Environment, type GasGiant, type Rgb, type WeatherKind } from '@stargate/shared';
import { memo, useCallback, useEffect, useId, useMemo, useRef, useState, useSyncExternalStore, type CSSProperties } from 'react';
import type { Planet } from '../lib/api.ts';
import { LOOKAHEAD, airMass, nextWait, sunRadius, skyLook, skySignature, type SkyLook } from '../lib/atmosphere.ts';
import { frontClipPath, midClipPath } from '../lib/landscape.ts';
import { CHEVRON_LIGHT, chevronBloom, gateEmitters, gateVeil, horizonBloom, type Emitter, type GateLights, gateLightAt, type Veil } from '../lib/gateLight.ts';
import { GasGiantSky } from './GasGiant.tsx';
import { DEFAULT_GLOW_COLOR, FLICKER_MAX, publishFlash, subscribeGlow, type Rgb01 } from '../lib/horizonGlow.ts';
import { covered, depthOrder, outside, type Disc } from '../lib/occlusion.ts';
import { buildMount, type GateBox, type Puddle } from '../lib/mount.ts';
import { skyPoint, starTurn } from '../lib/skyProjection.ts';
import { buildScene, type GlowSlot, type LitSlot, type SceneGeometry, type Shape } from '../lib/scene.ts';
import { serverNow } from '../lib/store.ts';
import { tintFill, type Tint } from '../lib/tint.ts';
import { FOG, SNOW_PATCHES, tinted, weatherAir, weatherLayers, weatherLook, type FallLayer } from '../lib/weather.ts';
import { cloudShows, cloudWeights } from '../lib/clouds.ts';

const subscribe = (onChange: () => void) => {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
};
export const useViewportWidth = () => useSyncExternalStore(subscribe, () => window.innerWidth);
const useViewportHeight = () => useSyncExternalStore(subscribe, () => window.innerHeight);

/**
 * A steady (linear) animation stepped 60 times a second: what a 60 Hz screen shows, and no more on faster
 * screens (the owner's rule: at most 60 frames a second). Only for animations of two keyframes: steps() apply to
 * each stretch between keyframes.
 */
const at60 = (seconds: number) => `steps(${Math.max(1, Math.round(seconds * 60))}, end)`;

/** Re-renders after `wait.current` ms (set during each render from how fast the sky changes), unless frozen. */
function useSkyTicks(frozen: boolean, wait: { current: number }) {
  const [, setTick] = useState(0);
  // What a sky update costs here: how much longer than a normal frame the frame after it took (each update
  // repaints every shape). A fast machine updates as often as the sky changes; a slow one waits longer
  // between updates, so repainting never takes more than about a twelfth of its time.
  const cost = useRef(0);
  useEffect(() => {
    if (frozen) return;
    let frame = requestAnimationFrame((a) => {
      frame = requestAnimationFrame((b) => {
        cost.current = cost.current * 0.6 + Math.max(0, b - a - 17) * 0.4;
      });
    });
    const id = window.setTimeout(() => setTick((n) => n + 1), Math.max(wait.current, Math.min(1500, cost.current * 12)));
    return () => {
      window.clearTimeout(id);
      cancelAnimationFrame(frame);
    };
  });
}

/**
 * The stars turn with the planet: one CSS rotation per planet day around the pole, set going in step with
 * the server's clock when the field appears. Turning on the compositor, they never jump.
 */
function StarField({ dayMs, phase, pole, width, height, dim, bright, k, turn }: { dayMs: number; phase: number; pole: { x: number; y: number }; width: number; height: number; dim: string; bright: string; k: number; turn: number }) {
  const [delay] = useState(() => -phase * dayMs);
  return (
    <div
      className="scene-layer scene-stars"
      style={{ transformOrigin: `${pole.x}px ${pole.y}px`, animationDuration: `${dayMs}ms`, animationDelay: `${delay}ms`, animationTimingFunction: at60(dayMs / 1000), animationDirection: turn < 0 ? 'reverse' : 'normal' }}
    >
      <svg className="scene-layer" width={width} height={height}>
        <path d={dim} stroke="#dfe8ff" strokeWidth={1.4 * k} strokeLinecap="round" opacity={0.7} />
      </svg>
      {/* Twinkling as a layer of its own (an animated shape would repaint the whole field every frame). */}
      <svg className="scene-layer scene-twinkle" width={width} height={height}>
        <path d={bright} stroke="#ffffff" strokeWidth={2.4 * k} strokeLinecap="round" />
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
  // The alien worlds' own light (each planet's hue from its seed: SceneGeometry.lum).
  foxfire: '#9dff6a',
  abyssal: '#5ad8ff',
  lantern: '#ffc46a',
};

const rgb = (c: Rgb) => `rgb(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)})`;
const times = (c: Rgb, light: Rgb): Rgb => ({ r: (c.r * light.r) / 255, g: (c.g * light.g) / 255, b: (c.b * light.b) / 255 });
const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });

const SNOW: Rgb = { r: 240, g: 244, b: 250 };

/** How much settled snow covers a slot's things, at full snow. */
function snowyness(slot: string): number {
  if (slot === 'stoneTop' || slot === 'farSnow') return 0.85;
  if (/^t\d[abc]l$/.test(slot)) return 0.55;
  if (/^t\d[abc]s$/.test(slot) || slot.startsWith('tree')) return 0.25;
  if (slot.startsWith('f') || slot.startsWith('m')) return 0.55;
  if (slot === 'far') return 0.45;
  if (slot.startsWith('stone')) return 0.35;
  return 0;
}

/** The palette slots, lit for this moment: far ones veiled more by the air than near ones. */
function slotColors(geometry: SceneGeometry, look: SkyLook, wet = 0, snow = 0): CSSProperties {
  const vars: Record<string, string> = {};
  for (const [slot, color] of Object.entries(geometry.palette) as [LitSlot, Rgb][]) {
    const lit = times(color, look.light);
    const veil = slot.startsWith('far') ? Math.min(0.85, look.aerial * 2.2 + 0.25) : slot.startsWith('m') ? look.aerial : 0;
    // Wet ground, stone and bark go darker (water fills the pores and the light goes in).
    const soaked = slot.startsWith('f') || slot.startsWith('stone') || slot.startsWith('bark') ? 1 - 0.3 * wet : 1;
    // Settled snow whitens what it lies on: the ground's details (grass pokes through), the top of stone,
    // the far hills' details, the lit tops of trees.
    const white = snow * snowyness(slot);
    const ground = mixRgb({ r: lit.r * soaked, g: lit.g * soaked, b: lit.b * soaked }, times(SNOW, look.light), white);
    vars[`--${slot}`] = rgb(mixRgb(ground, times(look.horizon, look.light), veil));
  }
  for (const [slot, color] of Object.entries({ ...GLOW_COLORS, ...geometry.lum })) vars[`--${slot}`] = color;
  // Clouds: lit body; undersides in their own shadow, bluer with the sky's light; tops in the sun.
  const cloud = look.cloud;
  const lift = (c: Rgb, k: number): Rgb => ({ r: Math.min(255, c.r * k), g: Math.min(255, c.g * k), b: Math.min(255, c.b * k) });
  vars['--cloud'] = rgb(cloud);
  vars['--cloud-shade'] = rgb(mixRgb(lift(cloud, 0.7), times(look.horizon, look.light), 0.25));
  vars['--cloud-lit'] = rgb(mixRgb(lift(cloud, 1.14), lift(look.light, 1), 0.2));
  vars['--cloud-amber'] = rgb(mixRgb(cloud, times({ r: 214, g: 150, b: 80 }, look.light), 0.6));
  vars['--cloud-iris'] = rgb(mixRgb(cloud, times({ r: 205, g: 180, b: 255 }, look.light), 0.4));
  vars['--cloud-ice'] = rgb(mixRgb(cloud, times({ r: 210, g: 228, b: 255 }, look.light), 0.45));
  vars['--night'] = look.night.toFixed(3);
  return vars as CSSProperties;
}

/**
 * The glow round the sun (its aureole): light scattered just off its path, fading smoothly away from it with no
 * edge (a bright core and a long tail, two exponentials), spreading along the horizon as the sun gets low (the
 * band of sky by the horizon is lit along its length). `glow`: its colours near the sun and further out.
 */
/** How much wider than tall the sun's glows are: spread along the horizon when it is low, round once high. */
const sunSpread = (altitude: number) => 1 + 0.9 * Math.min(1, Math.max(0, 1 - altitude / 25));

/** Gradient stops fading smoothly to nothing (a bright core, a long tail): no edge shows. `from`: where it starts. */
function fadeStops(color: string, from = 0) {
  const fall = (t: number) => 0.6 * Math.exp(-t / 0.12) + 0.4 * Math.exp(-t / 0.35);
  const end = fall(1);
  return [0, 0.04, 0.09, 0.15, 0.22, 0.31, 0.42, 0.55, 0.7, 0.85, 1].map((t) => (
    <stop key={t} offset={from + (1 - from) * t} stopColor={color} stopOpacity={Math.max(0, (fall(t) - end * t) / (1 - end))} />
  ));
}

function aureole(glow: { inner: string; outer: string }, x: number, y: number, reach: number, altitude: number): string {
  const parse = (css: string) => {
    const n = css.match(/[\d.]+/g)!.map(Number);
    return { r: n[0]!, g: n[1]!, b: n[2]!, a: n[3] ?? 1 };
  };
  const inner = parse(glow.inner);
  const outer = parse(glow.outer);
  const fall = (t: number) => 0.55 * Math.exp(-t / 0.1) + 0.45 * Math.exp(-t / 0.33);
  const end = fall(1);
  const stops = [0, 0.03, 0.07, 0.12, 0.18, 0.26, 0.36, 0.48, 0.62, 0.8, 1].map((t) => {
    const m = Math.min(1, t / 0.35);
    const mix = (u: number, v: number) => u + (v - u) * m;
    const strength = Math.max(0, (fall(t) - end * t) / (1 - end));
    const alpha = mix(inner.a, outer.a / 0.25) * strength;
    return `rgba(${Math.round(mix(inner.r, outer.r))}, ${Math.round(mix(inner.g, outer.g))}, ${Math.round(mix(inner.b, outer.b))}, ${Math.min(1, alpha).toFixed(3)}) ${(t * 100).toFixed(0)}%`;
  });
  const wide = sunSpread(altitude);
  return `radial-gradient(ellipse ${(reach * wide).toFixed(0)}px ${reach.toFixed(0)}px at ${x.toFixed(1)}px ${y.toFixed(1)}px, ${stops.join(', ')})`;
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
  const uid = useId().replace(/:/g, '');
  if (shapes.length === 0) return null;
  const path = (s: Shape, i: number, run: number) => {
    const drawn = <path key={i} d={s.d} style={{ fill: paint(s.fill), stroke: paint(s.stroke), strokeWidth: s.width, strokeLinecap: 'round', opacity: s.opacity }} />;
    if (!s.clip) return drawn;
    // Drawn inside another path (snow on its mountain): clipped to it.
    const id = `${uid}-clip-${run}-${i}`;
    return (
      <g key={i} clipPath={`url(#${id})`}>
        <clipPath id={id}>
          <path d={s.clip} />
        </clipPath>
        {drawn}
      </g>
    );
  };
  // An animated shape inside a big SVG makes the browser repaint all of it every frame (every tree, every
  // stone); so animated shapes get their own SVG, animated as a whole (a composited opacity or transform).
  // Runs of still shapes share one, and the drawing order is kept.
  const runs: { animation?: string; shapes: Shape[] }[] = [];
  for (const shape of shapes) {
    const last = runs[runs.length - 1];
    if (last && last.animation === shape.className) last.shapes.push(shape);
    else runs.push({ animation: shape.className, shapes: [shape] });
  }
  return (
    <>
      {runs.map((run, r) => (
        <svg key={r} className={run.animation ? `${className} ${run.animation}` : className} width={width} height={height} viewBox={`0 0 ${width} ${height}`} aria-hidden="true">
          {run.shapes.map((s, i) => path(s, i, r))}
        </svg>
      ))}
    </>
  );
});

/** A moon's lit part, `lit` 0 new to 1 full, lit on its right (it is turned to face the sun where it is drawn). */
function moonPath(x: number, y: number, r: number, lit: number): string {
  const rx = Math.abs(1 - 2 * lit) * r;
  return `M${x},${y - r}A${r},${r} 0 0,1 ${x},${y + r}A${rx},${r} 0 0,${lit < 0.5 ? 0 : 1} ${x},${y - r}Z`;
}

export type SceneFrame = { width: number; height: number; viewportWidth: number; viewportHeight: number };

/**
 * Puddles on the near ground, as full as the rain left them: each grows from nothing once the level passes
 * its own threshold, reflects the sky (part of it: water shows its dark bottom too), has a dark wet rim;
 * rain drops ring them while it rains.
 */
function Puddles({ puddles, level, rain, sky, ring, width, height }: { puddles: Puddle[]; level: number; rain: number; sky: Rgb; ring: (p: Puddle) => Rgb; width: number; height: number }) {
  const shown = puddles
    .map((p) => ({ p, fill: Math.min(1, (level - p.at) / 0.3) }))
    .filter(({ fill }) => fill > 0.02);
  if (shown.length === 0) return null;
  const color = rgb(sky);
  const sized = shown.map(({ p, fill }) => ({ p, rx: p.rx * Math.sqrt(fill), ry: p.ry * Math.sqrt(fill) }));
  return (
    <>
    <svg className="scene-layer" width={width} height={height}>
      {/* Each layer is drawn whole, with its opacity on the group: puddles that overlap share one wet patch
          and one sheet of water, instead of one puddle's rim covering the other's water. */}
      <g opacity={0.55} style={{ fill: 'var(--f0)' }}>
        {sized.map(({ p, rx, ry }, i) => (
          <ellipse key={i} cx={p.x} cy={p.y} rx={rx * 1.12} ry={ry * 1.3} />
        ))}
      </g>
      <g opacity={0.9} fill={color}>
        {sized.map(({ p, rx, ry }, i) => (
          <ellipse key={i} cx={p.x} cy={p.y} rx={rx} ry={ry} />
        ))}
      </g>
      <g opacity={0.08} fill="#ffffff">
        {sized.map(({ p, rx, ry }, i) => (
          <ellipse key={i} cx={p.x - rx * 0.2} cy={p.y - ry * 0.25} rx={rx * 0.55} ry={ry * 0.35} />
        ))}
      </g>
    </svg>
    {rain > 0.1 && (
      // Rings of rain drops: small HTML rings scaled by the GPU (scaling SVG shapes repainted the whole SVG).
      <div className="scene-layer">
        {shown.slice(-8).flatMap(({ p, fill }, i) => {
          const k = Math.sqrt(fill);
          const c = ring(p);
          return [0, 1].map((j) => {
            const rx = Math.min(p.rx * k * 0.35, 18);
            const ry = Math.min(p.ry * k * 0.35, 18) * 0.9;
            return (
              <span
                key={`${i}-${j}`}
                className="scene-ripple"
                style={{
                  left: p.x + (((i * 7 + j * 13) % 10) / 10 - 0.5) * p.rx * k - rx,
                  top: p.y + (((i * 3 + j * 7) % 10) / 10 - 0.5) * p.ry * k * 0.8 - ry,
                  width: rx * 2,
                  height: ry * 2,
                  animationDelay: `${-((i * 0.37 + j * 0.53) % 1.4)}s`,
                  // A ring shows only by the light it reflects: the sky, a flash, the gate's light where it falls.
                  borderColor: `rgba(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)}, 0.85)`,
                  opacity: 0.6 * Math.min(1, rain * 1.5),
                }}
              />
            );
          });
        })}
      </div>
    )}
    </>
  );
}

/** A tiled layer of rain, snow, dust or ash, moved by CSS, turned for the wind. */
function Fall({ layer, view }: { layer: FallLayer; view: { width: number; height: number } }) {
  const [w, h] = layer.size;
  const [dx, dy] = layer.move;
  // The texture is fixed on an inner layer one loop larger than the box, which slides by exactly one loop:
  // a transform the GPU composites, never a repaint (animating the mask's position repainted every frame).
  // The tile is an image in the layer's colour, not a mask over a colour: Firefox applied the mask again on
  // every frame on the processor (the fog banks of an ash fall: 15 fps), an image it just moves.
  const image = useMemo(() => tinted(layer.tile, layer.color), [layer.tile, layer.color]);
  // The layer covers what is on screen (the scene is fixed at the top left), not the whole scene: Firefox only
  // moves a layer on the GPU if it is not much larger than the screen, and the scene's box (1920 wide or more,
  // half as much again for a turned layer) is several screens on a phone: it was repainted every frame (7 fps on
  // a Note 9 in a storm). Turned for the wind, it is the smallest turned box that still covers the screen.
  const turn = (layer.angle * Math.PI) / 180;
  const c = Math.abs(Math.cos(turn));
  const sn = Math.abs(Math.sin(turn));
  const ow = layer.angle ? view.width * c + view.height * sn : view.width;
  const oh = layer.angle ? view.width * sn + view.height * c : view.height;
  const outer = {
    opacity: layer.opacity,
    left: (view.width - ow) / 2,
    top: (view.height - oh) / 2,
    width: ow,
    height: oh,
    transform: layer.angle ? `rotate(${layer.angle}deg)` : undefined,
  } as CSSProperties;
  const inner = {
    left: -dx,
    top: -dy,
    backgroundImage: image,
    backgroundSize: `${w}px ${h}px`,
    '--wx': `${dx}px`,
    '--wy': `${dy}px`,
    animationDuration: `${layer.duration}s`,
    animationTimingFunction: at60(layer.duration),
  } as CSSProperties;
  return (
    <div className="scene-weather" style={outer}>
      <div className="scene-weather-move" style={inner} />
    </div>
  );
}

/**
 * The storm's lightning at this moment, re-rendering for each flash (its times come from the server's
 * clock and the seed, so every player sees the same flash). Null outside storms.
 */
function useLightning(env: Environment, seed: number, strength: number) {
  const [, redraw] = useState(0);
  const key = Math.round(strength * 10);
  useEffect(() => {
    if (key <= 0) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let frame = 0;
    let stopped = false;
    const schedule = () => {
      if (stopped) return;
      const now = serverNow();
      const next = nextLightning(env, seed, now, key / 10);
      if (next === null) {
        timer = setTimeout(schedule, 10_000);
        return;
      }
      timer = setTimeout(() => {
        const end = serverNow() + 300;
        const loop = () => {
          redraw((n) => n + 1);
          if (!stopped && serverNow() < end) frame = requestAnimationFrame(loop);
          else schedule();
        };
        loop();
      }, next - now);
    };
    schedule();
    return () => {
      stopped = true;
      clearTimeout(timer);
      cancelAnimationFrame(frame);
    };
  }, [env, seed, key]);
  return key > 0 ? lightningAt(env, seed, serverNow(), key / 10) : null;
}

/** A lightning bolt from the clouds to the horizon: a jagged main stroke and a branch, by its flash. */
function boltPath(x: number, top: number, bottom: number, id: number): string {
  let s = id * 9301 + 49297;
  const r = () => ((s = (s * 16807) % 2147483647) / 2147483647);
  let d = `M${x.toFixed(0)},${top.toFixed(0)}`;
  let bx = x;
  let branch = '';
  const steps = 9;
  for (let i = 1; i <= steps; i++) {
    bx += (r() - 0.5) * 60;
    const y = top + ((bottom - top) * i) / steps;
    d += `L${bx.toFixed(0)},${y.toFixed(0)}`;
    if (i === 3) branch = `M${bx.toFixed(0)},${y.toFixed(0)}l${((r() - 0.3) * 90).toFixed(0)},${((bottom - top) * 0.18).toFixed(0)}l${((r() - 0.5) * 40).toFixed(0)},${((bottom - top) * 0.12).toFixed(0)}`;
  }
  return d + branch;
}

/**
 * The event horizon's light (lib/horizonGlow.ts): its colour as state (rounded, so it changes rarely) and its
 * flicker set straight on the layers it lights, every frame, without a render. Those layers are drawn at the
 * flicker's top (FLICKER_MAX) and shown at level / FLICKER_MAX.
 */
/** How much of the event horizon's light on the ground shows in its own colour rather than the ground's. */
const HORIZON_OWN = 0.5;
const luminance01 = (c: Rgb) => (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b) / 255;

function useHorizonGlow(): [Rgb01, (el: HTMLElement | null) => (() => void) | undefined] {
  const [color, setColor] = useState<Rgb01>(DEFAULT_GLOW_COLOR);
  const layers = useRef(new Set<HTMLElement>());
  const opacity = useRef('');
  useEffect(
    () =>
      subscribeGlow((glow) => {
        if (glow) {
          const c = glow.color.map((v) => Math.round(v * 50) / 50) as Rgb01;
          setColor((was) => (was.every((v, i) => v === c[i]) ? was : c));
        }
        opacity.current = (Math.round(((glow ? glow.level : 1) / FLICKER_MAX) * 200) / 200).toString();
        for (const el of layers.current) if (el.style.opacity !== opacity.current) el.style.opacity = opacity.current;
      }),
    [],
  );
  const cast = useCallback((el: HTMLElement | null) => {
    if (!el) return undefined;
    el.style.opacity = opacity.current;
    layers.current.add(el);
    return () => {
      layers.current.delete(el);
    };
  }, []);
  return [color, cast];
}

export function PlanetScene({
  planet,
  environment,
  time,
  frame,
  gate,
  onLight,
  lights,
  weather,
  giant: giantOverride,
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
  /** The light of the hour (null: none, as on Earth) and the air in front of the gate (null: clear), for the gate art. */
  onLight?: (light: Rgb | null, veil: Veil | null) => void;
  /** The gate's own lights (lit chevrons, the event horizon), cast on the land around it. */
  lights?: GateLights;
  /** The editor's preview of one weather, instead of the planet's own. */
  weather?: WeatherKind;
  /** A gas giant instead of the seed's (null: none), for the scene viewer (web/viewer.html). */
  giant?: GasGiant | null;
}) {
  const winW = useViewportWidth();
  const winH = useViewportHeight();
  const vw = frame?.viewportWidth ?? winW;
  const vh = frame?.viewportHeight ?? winH;
  const view = useMemo(() => ({ width: vw, height: vh }), [vw, vh]);
  const width = frame?.width ?? Math.max(1920, winW);
  const height = frame?.height ?? Math.max(1080, winH);
  const stored = planet.environment;
  const env = useMemo(
    () => environment ?? planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: stored ?? null }),
    [environment, stored, planet.seed, planet.colors],
  );
  const now = time ?? serverNow();
  const wait = useRef(250);
  useSkyTicks(time !== undefined, wait);
  const uid = useId().replace(/:/g, '');
  // The gas giant this planet orbits, if any (rolled from the seed, shared giant.ts).
  const seeded = useMemo(() => gasGiant(planet.seed), [planet.seed]);
  const chosen = giantOverride === undefined ? seeded : giantOverride;
  // Where it is now: it sways (a tidally locked moon) or rises and sets (a moon that turns on its own).
  const giant = chosen ? giantNow(chosen, env, now) : null;
  const [horizonGlow, cast] = useHorizonGlow();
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
    () => (gate ? buildMount({ seed: planet.seed, environment: env, gate, width, height, viewportWidth: vw, viewportHeight: vh }) : null),
    [gate?.cx, gate?.top, gate?.size, planet.seed, env, width, height, vw, vh],
  );
  const clock = skyClock(env, planet.seed, now);
  // The weather of the moment changes the air the sky is computed from, then darkens it under storms.
  const sky = weatherAt(env, planet.seed, now, weather);
  // An eclipse: how much of the sun the giant and the moons cover, as drawn (the same places and sizes as below),
  // and how much the giant alone does.
  const [eclipsed, behindGiant] = (() => {
    const kk = vw > 650 ? 1 : vw / 638;
    const at = (b: { altitude: number; across: number }) => skyPoint(b, vw, geometry.horizon);
    const sunDisc = { ...at(clock.sun), r: sunRadius(env) * kk };
    const discs: Disc[] = clock.moons.filter((m) => m.altitude > -1).map((m) => ({ ...at(m), r: 11 * m.size * kk }));
    const giantDisc = giant ? { ...at(giant), r: giant.size * kk } : null;
    if (giantDisc) discs.push(giantDisc);
    return [covered(sunDisc, discs), giantDisc ? covered(sunDisc, [giantDisc]) : 0];
  })();
  // How the giant is lit. With the sun behind it, we are in its shadow: none of its face towards us is in
  // sunlight (only the rim of its atmosphere glows), so its lit crescent goes as the sun goes behind it.
  const giantLight = giant ? (({ lit, toward }) => ({ lit: lit * (1 - behindGiant), toward }))(giantPhase(giant, env, planet.seed, now)) : null;
  // A gas giant lights the night (planetshine), in the sky's light like a moon.
  const shine = giant && giantLight ? { ...giantLight, radius: giant.size, altitude: giant.altitude, color: giantColor(giant) } : null;
  const look = weatherLook(skyLook(weatherAir(env, sky), clock, shine, eclipsed), sky);
  const lightning = useLightning(env, planet.seed, sky.lightning);
  const clouds = cloudWeights(sky);
  const rain = weatherLayers(sky, look, averageColor(planet.colors.front));
  const lightKey = planet.alarm ? '' : `${Math.round(look.light.r)},${Math.round(look.light.g)},${Math.round(look.light.b)}`;
  // The air between the eye and the gate, for the gate to veil itself with.
  const veil = planet.alarm ? null : gateVeil(rain.fog);
  const veilKey = veil ? `${Math.round(veil.color.r)},${Math.round(veil.color.g)},${Math.round(veil.color.b)},${veil.amount.toFixed(2)}` : '';
  useEffect(() => {
    onLight?.(lightKey ? look.light : null, veil);
  }, [lightKey, veilKey]);
  useEffect(() => () => onLight?.(null, null), []);
  // The flash, for the event horizon to catch (it reads it every frame). Hooks: before the early return below.
  const bolt = lightning && lightning.brightness > 0 && !planet.alarm ? lightning : null;
  const flashSide = bolt && gate ? Math.max(-1, Math.min(1, (bolt.x * vw - gate.cx) / gate.size)) : 0;
  const flashBrightness = bolt ? bolt.brightness : 0;
  useEffect(() => publishFlash({ brightness: flashBrightness, side: flashSide }), [flashBrightness, flashSide]);
  useEffect(() => () => publishFlash({ brightness: 0, side: 0 }), []);
  if (planet.alarm) return null;

  const k = vw > 650 ? 1 : vw / 638;
  const horizon = geometry.horizon;
  // Projected onto the plane the view faces: a body's daily path is an ellipse (lib/skyProjection.ts).
  const place = (body: { altitude: number; across: number }) => skyPoint(body, vw, horizon);
  const sun = place(clock.sun);
  const giantAt = giant ? { ...place(giant), r: giant.size * k } : null;
  // The sky is a function of time: look 2 s ahead to know how soon it will have visibly changed.
  if (time === undefined) {
    const ahead = skyClock(env, planet.seed, now + LOOKAHEAD);
    const aheadSky = weatherAt(env, planet.seed, now + LOOKAHEAD, weather);
    wait.current = nextWait(
      skySignature(look, [sun, ...clock.moons.map(place), ...(giant ? [place(giant)] : [])]),
      skySignature(weatherLook(skyLook(weatherAir(env, aheadSky), ahead), aheadSky), [
        place(ahead.sun),
        ...ahead.moons.map(place),
        ...(chosen ? [place(giantNow(chosen, env, now + LOOKAHEAD))] : []),
      ]),
    );
  }
  // The aureole is always centred on the sun (forward scattering peaks round it); once the sun has set, the land
  // hides its lower part and its upper part is the twilight glow over the place where it went down.
  const glowY = sun.y;
  // The sun's wide bloom spreads a little along the horizon when low (the aureole much more).
  const bloomSpread = 1 + (sunSpread(clock.sun.altitude) - 1) / 3;
  const skyStops = look.stops.map((s) => `${s.color} ${((s.at / 100) * horizon * 100) / height}%`).join(', ');
  const lightIsWhite = look.light.r > 254.5 && look.light.g > 254.5 && look.light.b > 254.5;
  const soil = groundWetness(env, planet.seed, now, weather);
  const style = { width, height, ...slotColors(geometry, look, soil.wet, soil.snow) } as CSSProperties;
  const mid = midClipPath(planet.seed, vw);
  const front = frontClipPath(planet.seed, vw);
  const moonOpacity = (alt: number) => (alt < -6 ? 0 : (0.45 + 0.55 * look.night) * (1 - look.overcast.opacity));
  // The moons that show, farthest first (lib/occlusion.ts), and what hides what.
  const moonDiscs = depthOrder(clock.moons.map((m) => m.size))
    .map((i) => {
      const moon = clock.moons[i]!;
      return { moon, i, o: moonOpacity(moon.altitude), disc: { ...place(moon), r: 11 * moon.size * k } };
    })
    .filter((m) => m.o > 0);
  const clips = new Map<string, string>();
  /** The clip path hiding a body where nearer ones cover it (a <clipPath> to put in the SVG), or null. */
  const occlude = (key: string, target: Disc, nearer: Disc[]) => {
    const d = outside(width, height, target, nearer);
    if (!d) return null;
    clips.set(key, `url(#${uid}-hide-${key})`);
    return (
      <clipPath id={`${uid}-hide-${key}`}>
        <path clipRule="evenodd" d={d} />
      </clipPath>
    );
  };
  const clipOf = (key: string) => clips.get(key);
  // The stars are behind the gas giant and the moons: none shows on their discs (lit side or dark).
  const starHoles = outside(width, height, { x: width / 2, y: height / 2, r: Math.hypot(width, height) }, [...(giantAt ? [giantAt] : []), ...moonDiscs.map((m) => m.disc)]);
  // One part of the gas giant (features/GasGiant.tsx): hidden where a moon covers it, veiled by the air.
  const giantPart = (part: 'dark' | 'light') => {
    if (!giant || !giantAt) return null;
    const { lit, toward } = giantLight!;
    const veil = 1 - look.overcast.opacity;
    const key = `giant-${part}`;
    const hidden = occlude(key, giantAt, moonDiscs.map((m) => m.disc));
    const top = giantMask?.[0]?.y ?? 0;
    const bottom = giantMask?.[giantMask.length - 1]?.y ?? 1;
    const air = `${uid}-${key}-air`;
    return (
      <g clipPath={clipOf(key)} mask={giantMask ? `url(#${air})` : undefined}>
        {hidden}
        {giantMask && (
          <>
            <linearGradient id={`${air}-g`} gradientUnits="userSpaceOnUse" x1={0} y1={top} x2={0} y2={Math.max(bottom, top + 1)}>
              {giantMask.map((m, i) => (
                <stop key={i} offset={i / (giantMask.length - 1)} stopColor="#fff" stopOpacity={+m.a.toFixed(3)} />
              ))}
            </linearGradient>
            <mask id={air} maskUnits="userSpaceOnUse" x={0} y={0} width={width} height={height}>
              <rect width={width} height={height} fill={`url(#${air}-g)`} />
            </mask>
          </>
        )}
        <GasGiantSky
          part={part}
          giant={giant}
          x={giantAt.x}
          y={giantAt.y}
          r={giantAt.r}
          lit={lit}
          toward={toward}
          opacity={0.95 * veil}
          dark={0.92 * look.night * veil}
          id={`${uid}-${key}`}
        />
      </g>
    );
  };
  // The giant's atmosphere lit from behind: with the sun near its edge (or just behind it), the thin haze round
  // its limb scatters the light forward, a bright rim on the sun's side, strongest when the sun is right at the
  // edge, fading as it moves away (a few sun widths), in the colour of its atmosphere. One stroked ring with a
  // gradient: cheap.
  const giantRim = (() => {
    if (!giantAt || look.sun.opacity < 0.01) return null;
    const dx = sun.x - giantAt.x;
    const dy = sun.y - giantAt.y;
    const dist = Math.hypot(dx, dy) || 1;
    const sunR = look.sun.radius * k;
    const strength = Math.exp(-Math.abs(dist - giantAt.r) / (4 * sunR)) * look.sun.opacity * (1 - look.overcast.opacity);
    if (strength < 0.02) return null;
    const ux = dx / dist;
    const uy = dy / dist;
    const id = `${uid}-giant-rim`;
    // The sunlight its atmosphere scatters takes the atmosphere's colour (its bands', averaged: giantColor),
    // brightened: a deep blue giant's rim glows blue, a pale ice giant's cyan, a banded one's warm cream.
    const tint = giantColor(giant!);
    const top = Math.max(tint.r, tint.g, tint.b, 1);
    const sunRgb = (look.sun.core.match(/[\d.]+/g) ?? ['255', '255', '255']).map(Number);
    const glow = (k: number) => `rgb(${[tint.r, tint.g, tint.b].map((c, i) => Math.round(Math.min(255, ((c / top) * 0.7 + 0.3) * (sunRgb[i] ?? 255) * k))).join(', ')})`;
    const rim = (width: number, opacity: number) => (
      <circle cx={giantAt.x} cy={giantAt.y} r={giantAt.r * 1.004} fill="none" stroke={`url(#${id})`} strokeWidth={width} opacity={opacity} />
    );
    return (
      <>
        <defs>
          <linearGradient id={id} gradientUnits="userSpaceOnUse" x1={giantAt.x - ux * giantAt.r} y1={giantAt.y - uy * giantAt.r} x2={giantAt.x + ux * giantAt.r} y2={giantAt.y + uy * giantAt.r}>
            <stop offset={0.5} stopColor={glow(0.85)} stopOpacity={0} />
            <stop offset={0.85} stopColor={glow(0.9)} stopOpacity={0.35} />
            <stop offset={1} stopColor={glow(1)} />
          </linearGradient>
        </defs>
        {rim(Math.max(1.5, giantAt.r * 0.012), strength)}
        {rim(Math.max(4, giantAt.r * 0.06), strength * 0.3)}
      </>
    );
  })();
  // The air between us and the gas giant: its light comes through less of it high up than near the horizon,
  // and less through thin air than through thick, hazy or dusty air (none on an airless world). A mask of the
  // light that gets through, by height, fades it into the sky behind (so it takes the sky's own colour).
  const air = env.atmosphere;
  const thickness = air.pressure <= 0 ? 0 : 0.08 * Math.min(3, air.pressure) + 0.5 * air.haze + 0.7 * air.dust;
  const through = (y: number) => Math.exp(-thickness * airMass(Math.max(0, ((horizon - y) / (horizon * 0.95)) * 90)));
  const giantMask = giantAt && thickness > 0.001
    ? Array.from({ length: 9 }, (_, i) => {
        const y = Math.max(0, giantAt.y - giantAt.r * 2.6) + ((Math.min(horizon, giantAt.y + giantAt.r) - Math.max(0, giantAt.y - giantAt.r * 2.6)) * i) / 8;
        return { y, a: through(y) };
      })
    : null;

  // The land is lit (and the far hills veiled) by a colour matrix on each layer, applied before its clip
  // path: a multiply layer clipped on top left a bright seam along every edge, from antialiasing.
  const haze = times(look.horizon, look.light);
  const veiled = look.aerial > 0.01;
  const landFilter = lightIsWhite && soil.wet < 0.01 ? undefined : `url(#${landId})`;
  const farFilter = lightIsWhite && !veiled ? undefined : `url(#${farId})`;
  // The same light, as a tint of each layer's own colours (lib/tint.ts): the filter stays only for a fill
  // whose colours can't be read. The matrices below are the filters' (lightMatrix, emitMatrix).
  const wetLight = { r: look.light.r * (1 - 0.3 * soil.wet), g: look.light.g * (1 - 0.3 * soil.wet), b: look.light.b * (1 - 0.3 * soil.wet) };
  const landTint: Tint = { k: [wetLight.r / 255, wetLight.g / 255, wetLight.b / 255], o: [0, 0, 0] };
  const farVeil = veiled ? look.aerial : 0;
  const farTint: Tint = {
    k: [(look.light.r / 255) * (1 - farVeil), (look.light.g / 255) * (1 - farVeil), (look.light.b / 255) * (1 - farVeil)],
    o: [(haze.r / 255) * farVeil, (haze.g / 255) * farVeil, (haze.b / 255) * farVeil],
  };
  const lit = (fill: string, tint: Tint, filter: string | undefined): CSSProperties => {
    if (!filter) return { background: fill };
    const tinted = tintFill(fill, tint);
    return tinted ? { background: tinted } : { background: fill, filter };
  };
  // The gate's lights on the land: screen-blended glows, strongest at night.
  // Each light adds what it brings, times the colour of what it falls on: the ground (and the platform) is
  // drawn again, lit by that light only, masked by its falloff, and added (screen) on top.
  const exposure = 0.2 + 0.8 * look.night;
  const shining = gate && lights && (lights.horizon || lights.chevrons.length > 0) ? lights : null;
  const fog = rgb(rain.fog.color);
  const frontTop = (horizon + height * 0.53) / 2;
  const flash = lightning && lightning.brightness > 0 ? lightning : null;
  // Fog thickest far away: over the far land, then the middle ground, then a veil before the gate.
  const fogLayer = (opacity: number, from: number, to: number) =>
    opacity > 0.01 && <div className="scene-layer" style={{ background: `linear-gradient(to bottom, transparent ${from}px, ${fog} ${to}px, ${fog} 100%)`, opacity }} />;
  const fogBank = (opacity: number) =>
    opacity > 0.01 && <Fall layer={{ color: fog, opacity, tile: FOG, size: [1600, height], duration: 140, move: [1600, 0], angle: 0 }} view={view} />;
  const nearWeather = (
    <>
      {rain.fog.near > 0.01 && (
        <div className="scene-layer" style={{ background: `linear-gradient(to top, ${fog} 0, ${fog} 18%, transparent 75%)`, opacity: rain.fog.near }} />
      )}
      {rain.fog.near > 0.01 && <div className="scene-layer" style={{ background: fog, opacity: rain.fog.near * 0.45 }} />}
      {rain.near.map((l, i) => (
        <Fall key={i} layer={l} view={view} />
      ))}
      {flash && <div className="scene-layer scene-flash" style={{ opacity: flash.brightness * 0.22 }} />}
    </>
  );
  // The event horizon's light flickers with its surface (drawn at the flicker's top, shown at its level); the
  // chevrons' is steady.
  const glowAtTop = horizonGlow.map((v) => v * FLICKER_MAX) as Rgb01;
  // The lit chevrons' halo in thick air, over the gate.
  const bloom = gate && shining && mount ? chevronBloom(gate, shining, veil, mount.cut) : null;
  const glowInAir = gate && shining ? horizonBloom(gate, shining, veil, horizonGlow) : null;
  const emitters = gate && shining && mount ? gateEmitters(gate, shining, mount.cut, exposure, glowAtTop) : [];
  const emitted = (e: Emitter, i: number, layers: React.ReactNode) => (
    <div key={i} ref={e.horizon ? cast : undefined} className="scene-layer scene-cast" style={{ maskImage: e.mask, WebkitMaskImage: e.mask }}>
      {layers}
    </div>
  );
  // How a light colours the ground it falls on: times the ground's colour. The event horizon's, half of it in its
  // own colour at the ground's brightness: else a warm ground (sand) under a blue light turned grey-teal, not the
  // blue of the surface it comes from (the owner's request: the light in the horizon's colour).
  const groundLum = luminance01(averageColor(planet.colors.front));
  const castTint = (e: Emitter): Tint =>
    e.horizon
      ? { k: e.color.map((c) => c * (1 - HORIZON_OWN)) as Tint['k'], o: e.color.map((c) => c * HORIZON_OWN * groundLum) as Tint['o'] }
      : { k: e.color, o: [0, 0, 0] };
  const litBy = (e: Emitter) => {
    const vars: Record<string, string> = {};
    for (const [slot, c] of Object.entries(geometry.palette)) vars[`--${slot}`] = rgb({ r: Math.min(255, c.r * e.color[0]), g: Math.min(255, c.g * e.color[1]), b: Math.min(255, c.b * e.color[2]) });
    return vars as CSSProperties;
  };
  const groundFill = planet.colors.front;
  // A beach looks out to sea: the middle layer is flat water from the horizon down, the sky's horizon
  // colour reflected on it near the horizon (water reflects more at grazing angles).
  const seaTop = geometry.sea ? (geometry.sea.y / height) * 100 : 0;
  const midClip = geometry.sea ? `polygon(0% ${seaTop}%, 100% ${seaTop}%, 100% 100%, 0% 100%)` : mid;
  // Wet ground reflects the sky a little, more towards the distance (a grazing view); puddles reflect it whole.
  const skyShine = mixRgb(times(look.horizon, look.light), look.cloud, Math.min(1, look.overcast.opacity + 0.25));
  // What a rain ring on a puddle reflects: the sky above it, a lightning flash, the gate's light where it falls.
  const ringLight = (p: Puddle): Rgb => {
    const f = flash ? flash.brightness : 0;
    const g = gate && shining && mount ? gateLightAt(gate, shining, mount.cut, exposure, p.x, p.y, horizonGlow) : [0, 0, 0];
    const ch = (sky: number, bolt: number, gateLight: number) => Math.min(255, sky + f * bolt + gateLight * 255);
    return { r: ch(skyShine.r, 215, g[0]!), g: ch(skyShine.g, 225, g[1]!), b: ch(skyShine.b, 255, g[2]!) };
  };
  const snowLit = rgb(mixRgb(times(SNOW, look.light), times(look.horizon, look.light), 0.12));
  // Snow on a layer of land: patches first, then all of it.
  const snowOn = (clip: string, veil = 0) =>
    soil.snow > 0.02 && (
      <>
        <div
          className="scene-layer"
          style={{ clipPath: clip, background: snowLit, opacity: Math.min(1, soil.snow * 1.8) * (1 - veil * 0.5), maskImage: SNOW_PATCHES, WebkitMaskImage: SNOW_PATCHES, maskSize: '600px 300px', WebkitMaskSize: '600px 300px' }}
        />
        <div className="scene-layer" style={{ clipPath: clip, background: snowLit, opacity: Math.min(1, Math.max(0, (soil.snow - 0.35) * 1.6)) * (1 - veil * 0.5) }} />
      </>
    );
  const ground = (clip: string) => (
    <>
      <div className="scene-layer" style={{ clipPath: clip, ...lit(groundFill, landTint, landFilter) }} />
      {snowOn(clip)}
      {soil.wet > 0.02 && (
        <div className="scene-layer" style={{ clipPath: clip, background: `linear-gradient(to bottom, ${rgb(skyShine)} ${horizon}px, transparent 85%)`, opacity: 0.22 * soil.wet }} />
      )}
      {soil.puddles > 0.01 && soil.snow < 0.3 && mount && <Puddles puddles={mount.puddles} level={soil.puddles * (1 - soil.snow * 3)} rain={sky.rain} sky={mixRgb(skyShine, times({ r: 52, g: 48, b: 40 }, look.light), 0.38)} ring={ringLight} width={width} height={height} />}
    </>
  );

  return (
    <>
    <div className={frame ? 'planet-scene framed' : 'planet-scene'} style={style} aria-hidden="true">
      {env.sky === 'painted' && <div className="scene-layer" style={{ background: planet.colors.sky }} />}
      <div className="scene-layer" style={{ background: `linear-gradient(to bottom, ${skyStops})`, opacity: look.computedOpacity }} />
      <div
        className="scene-layer"
        style={{
          background: aureole(look.glow, sun.x, glowY, 620 * k, clock.sun.altitude),
        }}
      />
      {look.stars > 0.01 && (
        <div className="scene-layer" style={{ opacity: look.stars, ...(starHoles ? { clipPath: `path(evenodd, "${starHoles}")` } : {}) }}>
          {time === undefined ? (
            <StarField
              key={`${env.day.minutes}:${env.day.offset}:${env.day.latitude}:${vw}x${vh}`}
              turn={starTurn(env.day.latitude)}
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
      {/* The sun is light: its layer is added to the sky's (screen), so its glare can only brighten what is behind
          it, never leave a darker ring round it where the sky is already bright. */}
      <svg className="scene-layer" width={width} height={height} style={{ mixBlendMode: 'screen' }}>
        {look.sun.opacity > 0.01 && (
          <>
            <defs>
              {/* Its glare, wide and close: fading smoothly with no edge. The close one stays round (glare in the eye
                  is); the wide one spreads a little along the horizon when low. The colours carry their own alpha,
                  which the stops scale. */}
              <radialGradient id={bloomId}>{fadeStops(look.sun.bloom)}</radialGradient>
              {/* The glare starts at full strength right at the disc's rim (r / 2.4 of its circle) and fades out. */}
              <radialGradient id={`${bloomId}-corona`}>{fadeStops(look.sun.corona, 1 / 2.4)}</radialGradient>
              {/* The disc: one even, white-hot face (overexposed, as in a photograph), its rim melting softly into
                  the glare round it; never a darker outline. */}
              <radialGradient id={`${bloomId}-disc`}>
                <stop offset="0" stopColor={look.sun.core} />
                <stop offset="0.86" stopColor={look.sun.core} />
                <stop offset="1" stopColor={look.sun.core} stopOpacity={0} />
              </radialGradient>
            </defs>
            {/* A gas giant or a moon in front of the sun hides it (an eclipse), its night side included. */}
            {occlude('sun', { x: sun.x, y: sun.y, r: look.sun.radius * 4 * k * bloomSpread }, [...(giantAt ? [giantAt] : []), ...moonDiscs.map((m) => m.disc)])}
            <g clipPath={clipOf('sun')}>
              <ellipse cx={sun.x} cy={sun.y} rx={look.sun.radius * 4 * k * bloomSpread} ry={look.sun.radius * 4 * k} fill={`url(#${bloomId})`} />
              <circle cx={sun.x} cy={sun.y} r={look.sun.radius * 2.4 * k} fill={`url(#${bloomId}-corona)`} />
              <circle cx={sun.x} cy={sun.y} r={look.sun.radius * 1.08 * k} fill={`url(#${bloomId}-disc)`} opacity={look.sun.opacity} />
            </g>
          </>
        )}
      </svg>
      {/* The gas giant: its dark side over the sky, then its light added to the sky's (screen): by day the
          bright sky washes it out, at night it shows whole. */}
      {giant && (
        <svg className="scene-layer" width={width} height={height}>
          {giantPart('dark')}
        </svg>
      )}
      {giant && (
        <svg className="scene-layer" width={width} height={height} style={{ mixBlendMode: 'screen' }}>
          {giantPart('light')}
          {giantRim}
        </svg>
      )}
      <svg className="scene-layer" width={width} height={height}>
        {/* Farthest first; each hidden where a nearer one covers it. */}
        {moonDiscs.map(({ moon, disc, i, o }, n) => {
          const tint = mixRgb({ r: 222, g: 220, b: 214 }, { r: 222, g: 190, b: 140 }, moon.tint);
          const key = `moon-${i}`;
          const hidden = occlude(key, disc, moonDiscs.slice(n + 1).map((m) => m.disc));
          return (
            <g key={i} opacity={o} clipPath={clipOf(key)}>
              {hidden}
              <circle cx={disc.x} cy={disc.y} r={disc.r} fill="rgba(20, 24, 36, 0.35)" />
              {/* Its lit side faces the sun, where the sun is drawn (below the horizon at night). */}
              <path
                d={moonPath(disc.x, disc.y, disc.r, moon.illumination)}
                transform={`rotate(${((Math.atan2(sun.y - disc.y, sun.x - disc.x) * 180) / Math.PI).toFixed(2)} ${disc.x.toFixed(1)} ${disc.y.toFixed(1)})`}
                fill={rgb(tint)}
              />
            </g>
          );
        })}
      </svg>
      {/* The aurora is in the planet's own air: in front of the sun, the gas giant and the moons. */}
      {geometry.aurora && look.night > 0.6 && (
        <div className="scene-aurora" style={{ '--aurora': geometry.aurora.color, opacity: (look.night - 0.6) * 2.5 * look.stars, top: horizon * 0.08, height: horizon * 0.7 } as CSSProperties} />
      )}
      {look.overcast.opacity > 0.01 && <div className="scene-layer" style={{ background: look.overcast.color, opacity: look.overcast.opacity }} />}
      {/* Clouds below the overcast deck, each kind as the weather shows it. */}
      {geometry.clouds.map((c, i) => {
        const opacity = cloudShows(c, clouds);
        if (opacity < 0.02) return null;
        const clip = `${uid}-cloud-${i}`;
        const art = (
          <svg width={c.width} height={c.height} viewBox={`0 0 ${c.width} ${c.height}`} style={{ overflow: 'visible', ...(c.blur ? { filter: `blur(${c.blur * k}px)` } : {}) }}>
            <defs>
              <clipPath id={clip}>
                <path d={c.body} />
              </clipPath>
              {/* The underside's shadow deepens downwards: no edge where it starts. */}
              <linearGradient id={`${clip}-shade`} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" style={{ stopColor: 'var(--cloud-shade)', stopOpacity: 0 }} />
                <stop offset="0.55" style={{ stopColor: 'var(--cloud-shade)', stopOpacity: 0.85 }} />
                <stop offset="1" style={{ stopColor: 'var(--cloud-shade)', stopOpacity: 1 }} />
              </linearGradient>
            </defs>
            <path d={c.body} style={{ fill: c.tint ? `var(--cloud-${c.tint})` : 'var(--cloud)' }} />
            {c.shade && <path d={c.shade} clipPath={`url(#${clip})`} fill={`url(#${clip}-shade)`} />}
            {c.light && <path d={c.light} clipPath={`url(#${clip})`} style={{ fill: 'var(--cloud-lit)' }} />}
          </svg>
        );
        return c.duration === 0 ? (
          <div key={i} className="scene-cloud-still" style={{ top: c.y, left: c.width > vw ? (vw - c.width) / 2 : c.x * (vw - c.width), opacity }}>
            {art}
          </div>
        ) : (
          <div
            key={i}
            className="scene-cloud"
            style={{ top: c.y, '--span': vw, '--w': c.width, animationDuration: `${c.duration}s`, animationDelay: `${c.delay}s`, animationTimingFunction: at60(c.duration), opacity } as CSSProperties}
          >
            {art}
          </div>
        );
      })}
      {flash && (
        <>
          <div className="scene-layer scene-flash" style={{ opacity: flash.brightness * 0.45 }} />
          <svg className="scene-layer" width={width} height={height}>
            <path d={boltPath(flash.x * vw, horizon * 0.05, horizon + 10, flash.id)} className="scene-bolt" style={{ opacity: flash.brightness }} strokeWidth={2.4 * k} />
          </svg>
        </>
      )}
      <Shapes shapes={geometry.far} width={width} height={height} className="scene-layer" />
      <svg className="scene-filters" width="0" height="0" aria-hidden="true">
        <filter id={landId} colorInterpolationFilters="sRGB">
          <feColorMatrix type="matrix" values={lightMatrix({ r: look.light.r * (1 - 0.3 * soil.wet), g: look.light.g * (1 - 0.3 * soil.wet), b: look.light.b * (1 - 0.3 * soil.wet) }, haze, 0)} />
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
      <div className="scene-layer" style={{ clipPath: midClip, ...lit(planet.colors.mid, farTint, farFilter) }} />
      {geometry.sea && (
        <div
          className="scene-layer"
          style={{ clipPath: midClip, background: `linear-gradient(to bottom, ${rgb(look.horizon)} ${seaTop}%, transparent ${seaTop + 5}%)`, opacity: 0.6 }}
        />
      )}
      {snowOn(midClip, look.aerial)}
      {fogLayer(rain.fog.far, horizon * 0.35, horizon + 10)}
      {fogBank(rain.fog.far * 0.5)}
      <div className="scene-layer" style={{ clipPath: front, ...lit(planet.colors.front, landTint, landFilter) }} />
      {snowOn(front)}
      <Shapes shapes={geometry.details} width={width} height={height} className="scene-layer" />
      <div className="scene-layer" style={{ opacity: 0.2 + 0.8 * look.night }}>
        <Shapes shapes={geometry.glow} width={width} height={height} className="scene-layer scene-glow" />
      </div>
      {emitters.map((e, i) => emitted(e, i, <div className="scene-layer" style={{ clipPath: front, ...lit(planet.colors.front, castTint(e), `url(#${emitId}-${i})`) }} />))}
      <div className="scene-particles" style={{ '--fall': vh + 60 } as CSSProperties}>
        {geometry.particles.map((p, i) => (
          <span
            key={i}
            className={`scene-p scene-p-${p.kind}`}
            style={{
              left: p.x,
              top: p.y,
              width: p.kind === 'rain' ? 1.2 : p.size,
              height: p.size,
              ...(p.firefly ? {} : { animationDuration: `${p.duration}s`, animationDelay: `${p.delay}s` }),
              // Falling rain and snow (two keyframes) step at 60 a second; the others fade in on keyframes of their own.
              ...(p.kind === 'rain' || p.kind === 'snow' ? { animationTimingFunction: at60(p.duration) } : {}),
              // A firefly flies on one clock and blinks on another, its species' (fireflies.ts).
              ...(p.firefly
                ? {
                    animation: `ff-move-${p.firefly.move} ${p.duration}s ease-in-out ${p.delay}s infinite, ff-blink-${p.firefly.blink} ${p.firefly.period}s linear ${p.firefly.phase}s infinite`,
                    '--ff': p.firefly.color,
                    '--halo': `${p.firefly.halo}px`,
                  }
                : {}),
              ...(p.color ? { '--spore': p.color } : {}),
              '--drift': p.drift,
            } as CSSProperties}
          />
        ))}
      </div>
      {fogLayer(rain.fog.mid, horizon * 0.6, frontTop)}
      {rain.far.map((l, i) => (
        <Fall key={i} layer={l} view={view} />
      ))}
      {mount && mount.behind.length > 0 && <Shapes shapes={mount.behind} width={width} height={height} className="scene-layer" />}
      {fogBank(rain.fog.mid * 0.6)}
      {mount && !mount.inFront && (
        <>
          {ground(mount.ground)}
          <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
        </>
      )}
      {!mount?.inFront && nearWeather}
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
              <div className="scene-layer" style={{ clipPath: mount.ground, ...lit(groundFill, castTint(e), `url(#${emitId}-${i})`) }} />
              <div className="scene-layer" style={litBy(e)}>
                <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
              </div>
            </>,
          ),
        )}
        {nearWeather}
        {glowInAir && (
          // Flickers with the surface (the layer `cast` sets the opacity of, every frame).
          <div ref={cast} className="scene-layer scene-cast">
            <div className="scene-layer" style={{ background: glowInAir, opacity: 0.35 + 0.65 * look.night }} />
          </div>
        )}
        {bloom && (
          // The chevrons' glow in thick air: their own shapes, blurred twice (a bright core, a wide halo).
          <svg className="scene-layer scene-cast" width={width} height={height} style={{ opacity: 0.35 + 0.65 * look.night }}>
            <defs>
              {(['near', 'far'] as const).map((b) => (
                <filter key={b} id={`${uid}-chev-${b}`} filterUnits="userSpaceOnUse" {...bloom.box}>
                  <feGaussianBlur stdDeviation={bloom[b]} />
                </filter>
              ))}
            </defs>
            <path d={bloom.d} fill={`rgb(${CHEVRON_LIGHT})`} opacity={bloom.alpha * 0.55} filter={`url(#${uid}-chev-far)`} />
            <path d={bloom.d} fill={`rgb(${CHEVRON_LIGHT})`} opacity={bloom.alpha} filter={`url(#${uid}-chev-near)`} />
          </svg>
        )}
      </div>
    )}
    </>
  );
}
