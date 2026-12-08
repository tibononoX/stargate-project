// A planet's landscape: its sky (computed from the atmosphere, or the painted one by day), the sun, moons
// and stars where the planet's day puts them, clouds, the biome's far features, the two seeded hill
// layers of the old app (unchanged), the biome's details, the light of the hour over all of it, and the
// weather, and what the gate stands on (a platform or the ground, around the gate's real position).
// The day is the server's: `serverNow()` and the planet's stored day. Earth (the SGC) has none.
import { averageColor, type Biome, biomeColors, giantAngularRadius, giantAtmosphere, giantColor, giantNow, giantPhase, groundAfter, groundWetness, landCover, gustIntensity, letsWaterStand, lightningAt, nextLightning, isSeasonal, planetEnvironment, planetGiant, rainRate, seasonalTemperature, seasonTemperature, seasonTurn, seasonVariant, skyClock, starSystem, sunlightOn, systemSky, tearsWater, turnMs, variantOf, weatherAt, windAt, type Environment, type GasGiant, type Ground, type Rgb, type Season, type SkyClock, type Weather, type WeatherKind } from '@stargate/shared';
import { memo, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type CSSProperties, type ReactNode } from 'react';
import type { Planet } from '../lib/api.ts';
import type { GateSky } from '../lib/gate3d/look.ts';
import { LOOKAHEAD, airMass, bothSuns, nextWait, starColor, sunRadiusOf, skyLook, skySignature, type SkyLook } from '../lib/atmosphere.ts';
import { CHEVRON_LIGHT, LIGHTS_THROUGH_VEIL, chevronBloom, gateEmitters, gateVeil, horizonBloom, type Emitter, type GateLights, gateLightAt, overVeil, type Veil } from '../lib/gateLight.ts';
import { GasGiantSky, litShape } from './GasGiant.tsx';
import { DEFAULT_GLOW_COLOR, FLICKER_MAX, publishFlash, subscribeGlow, type Rgb01 } from '../lib/horizonGlow.ts';
import { covered, depthOrder, outside, overlaps, type Disc } from '../lib/occlusion.ts';
import { buildMount, PLATFORM, RING_METRES, type GateBox, type MountGeometry, type PuddleSite } from '../lib/mount.ts';
import { STANDING_WATER, levelFor, outlineBox, outlinePath, outlines, puddleCover, puddleField, ringSpots, underWater, type PuddleField } from '../lib/puddles.ts';
import { hailLook, planeOf, snowDepth, snowLook, soilLook, waterLook, type WaterLook } from '../lib/groundCover.ts';
import { seaLook, seaOf, type SeaLamp } from '../lib/sea.ts';
import { ACROSS, litToward, skyPoint, starTurn } from '../lib/skyProjection.ts';
import { around, grow, pathBounds, union, within, type Box } from '../lib/bounds.ts';
import { atRate, colorsDue, COLOR_EVERY, farthest, paced } from '../lib/pace.ts';
import { svgImage } from '../lib/svgImage.ts';
import { FrameCounter, fpsColor } from '../lib/fps.ts';
import { onBeat } from '../lib/frameClock.ts';
import { GateRoom } from './GateRoom.tsx';
import { SgcWarning } from './SgcWarning.tsx';
import { GlScene } from './GlScene.tsx';
import { GlCompositor, useCompositor } from './GlCompositor.tsx';
import { GlAurora } from './GlAurora.tsx';
import { GlDecks } from './GlDecks.tsx';
import { cloudLamps } from '../lib/cloudLamps.ts';
import { cloudColors, sunsetOn, type DeckFrame } from '../lib/glDecks.ts';
import { parseColor } from '../lib/glPath.ts';
import { amongLooks, amongOf, gapsOf, humidityAt, openCurtain, type AmongLook, type AmongScene } from '../lib/among.ts';
import { debrisOf } from '../lib/debris.ts';
import { dropsOf, rainVeil, sprayIn, type DropsLook } from '../lib/drops.ts';
import { plumeOf, rangeVeil, type PlumeScene } from '../lib/plumes.ts';
import { springLook } from '../lib/springs.ts';
import type { PlumeSource } from '../lib/terrain.ts';
import { decksOf } from '../lib/skyDecks.ts';
import { tweakAmong, tweakDecks, tweakGround, tweakWeather, type WeatherTweaks } from '../lib/weatherTweaks.ts';
import { auroraActivity, auroraColors, auroraDance, auroraGlow, auroraLightColor, auroraOval } from '../lib/aurora.ts';
import { GlGiant } from './GlGiant.tsx';
import { GlBeam } from './GlBeam.tsx';
import type { CharacterGate } from '../lib/character/crossing.ts';
import type { Traced } from '../lib/character/effects.ts';
import type { CharacterLight } from '../lib/character/glPerson.ts';
import { eyeOf, groundOf, type Eye, type Footing, type Props } from '../lib/character/ground.ts';
import type { Spill, SpillOn } from '../lib/gateSpill.ts';
import type { Vortex } from '../lib/vortex.ts';
import { characterLight, type CharacterAir, type CharacterSun } from '../lib/character/light.ts';
import { CharacterLayer } from './CharacterLayer.tsx';
import { DhdStands } from './DhdStands.tsx';
import type { SceneDhd } from '../lib/dhd/link.ts';
import { dhdClear, dhdPlace } from '../lib/dhd/place.ts';
import { lightingNow, onLighting, onWorld } from '../lib/gateLighting.ts';
import { ROOM_EXPOSURE, shineOf, type Shine } from '../lib/gateShine.ts';
import { RAMP } from '../lib/sgcRamp.ts';
import { SgcRamp } from './SgcRamp.tsx';
import { GateShadow } from './gate/GateShadow.tsx';
import { GateVortex } from './gate/GateVortex.tsx';
import { GlSky } from './GlSky.tsx';
import { aureoleStops, linearGradientOf, rgba01, rgbaOf, skyBands, sunGlare, sunIn, type SkyFrame, type SkyLight } from '../lib/glSky.ts';
import { beamOutline, realmLook, realmOf, realmWeather, shaftBeam, waterRays, type ShaftBeam } from '../lib/realms.ts';
import { type GiantLight } from '../lib/glGiant.ts';
import { bodyAir, drawnLit, giantAir, limbGlow, limbVeil } from '../lib/limbAir.ts';
import { LimbGlowSvg } from './LimbGlow.tsx';
import { BlackHoleSun } from './BlackHole.tsx';
import { AirShimmer, airLook, MAX_SWAY, type AirLook } from './AirShimmer.tsx';
import { CompositorContext, webgl2Available } from './useGlCanvas.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import type { Cast, GlLayer, GroundPart, SceneItem } from '../lib/glLand.ts';
import { fogVeil, groundFill, poolsOf, segmentsOf, type Pass } from '../lib/glGround.ts';
import { noteSceneRender, noteSkyTick } from '../lib/sessionLog.ts';
import { buildScene, type GlowSlot, type Paint, type SceneGeometry, type Shape } from '../lib/scene.ts';
import { Rush } from '../lib/rush.ts';
import { LAND_FOCAL, pairFaceLight, seaHeight } from '../lib/terrain.ts';
import { counterShown } from '../lib/settings.ts';
import { serverNow, useStore } from '../lib/store.ts';
import { blendFill, tintFill, type Tint } from '../lib/tint.ts';
import { flashLook, FOG, SNOW_PATCHES, tinted, weatherAir, weatherLayers, weatherLook, type FallLayer } from '../lib/weather.ts';
import { SHIMMER_DEFAULTS as SHIMMER, sunFlattening, sunGrain, sunOutline, sunShimmer } from '../lib/sunShimmer.ts';

/** The colours of what the characters throw up and leave (lib/character/effects.ts), in the hour's light. */
function tracedIn(ground: Rgb, light: Rgb, rest: Omit<Traced, 'ground' | 'dust' | 'snow' | 'water' | 'air'>): Traced {
  const lit = (c: readonly [number, number, number], k = 1) => [(c[0] * light.r * k) / 65025, (c[1] * light.g * k) / 65025, (c[2] * light.b * k) / 65025].map((v) => Math.min(1, v)) as [number, number, number];
  return { ...rest, ground: lit([ground.r, ground.g, ground.b]), dust: lit([ground.r + (255 - ground.r) * 0.42, ground.g + (255 - ground.g) * 0.4, ground.b + (255 - ground.b) * 0.36]), snow: lit([244, 248, 252]), water: lit([196, 214, 226]), air: lit([232, 238, 242]) };
}

const subscribe = (onChange: () => void) => {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
};
export const useViewportWidth = () => useSyncExternalStore(subscribe, () => window.innerWidth);

/** How much a cave's daylight through its opening blooms (lib/glBloom.ts): the glare round the hole. */
const CAVE_SKY_BLOOM = 1;
export const useViewportHeight = () => useSyncExternalStore(subscribe, () => window.innerHeight);

/** Re-renders after `wait.current` ms (set during each render from how fast the sky changes), unless frozen. */
function useSkyTicks(frozen: boolean, wait: { current: number }) {
  const [, setTick] = useState(0);
  // What a sky update costs here: how much longer than a normal frame the frame after it took (each update
  // repaints every shape). A fast machine updates as often as the sky changes; a slow one waits longer
  // between updates, so repainting never takes more than about a twelfth of its time.
  const cost = useRef(0);
  useEffect(() => {
    if (frozen) return;
    // Not an animation: two frames' times, to measure what the update cost (lib/frameClock.ts moves animations).
    let frame = requestAnimationFrame((a) => {
      frame = requestAnimationFrame((b) => {
        cost.current = cost.current * 0.6 + Math.max(0, b - a - 17) * 0.4;
      });
    });
    const delay = Math.max(wait.current, Math.min(1500, cost.current * 12));
    noteSkyTick(delay, cost.current);
    const id = window.setTimeout(() => setTick((n) => n + 1), delay);
    return () => {
      window.clearTimeout(id);
      cancelAnimationFrame(frame);
    };
  });
}

/**
 * The stars turn with the planet: one CSS rotation per planet day around the pole, set going in step with
 * the server's clock when the field appears. Turning on the compositor, they never jump.
 * Each layer is its shapes drawn once as an image (lib/svgImage.ts): turned as a picture, where Firefox drew the
 * inline SVG's stars again at every step of the turn (most of the graphics card's load at night).
 */
function StarField({ dayMs, phase, pole, width, height, dim, bright, k, turn, reach }: { dayMs: number; phase: number; pole: { x: number; y: number }; width: number; height: number; dim: string; bright: string; k: number; turn: number; reach: number }) {
  const [delay] = useState(() => -phase * dayMs);
  const fps = useStore((s) => s.settings.fpsLimit);
  // A margin wider than half the widest stroke, for the round ends at the edges.
  const pad = Math.ceil(2 * k) + 2;
  const dimImage = useMemo(() => svgImage(width, height, pad, `<path d="${dim}" stroke="#dfe8ff" stroke-width="${1.4 * k}" stroke-linecap="round" opacity="0.7"/>`), [width, height, pad, dim, k]);
  const brightImage = useMemo(() => svgImage(width, height, pad, `<path d="${bright}" stroke="#ffffff" stroke-width="${2.4 * k}" stroke-linecap="round"/>`), [width, height, pad, bright, k]);
  // Stepped each time its outermost stars (`reach` from the pole) have moved a quarter of a pixel (lib/pace.ts):
  // in an hour-long day, ten times a second.
  return (
    <div
      className="scene-layer scene-stars"
      style={{ transformOrigin: `${pole.x}px ${pole.y}px`, animationDuration: `${dayMs}ms`, animationDelay: `${delay}ms`, animationTimingFunction: paced(dayMs / 1000, reach * 2 * Math.PI, 0.25, fps), animationDirection: turn < 0 ? 'reverse' : 'normal' }}
    >
      <img className="scene-layer" src={dimImage.src} style={dimImage.box} alt="" draggable={false} />
      {/* Twinkling as a layer of its own (an animated shape would repaint the whole field every frame). */}
      <img className="scene-layer scene-twinkle" src={brightImage.src} style={brightImage.box} alt="" draggable={false} />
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

/** A colour (null: black) with its alpha times `k`. */
const withAlpha = (c: [number, number, number, number] | null, k: number): [number, number, number, number] => (c ? [c[0], c[1], c[2], c[3] * k] : [0, 0, 0, 0]);
/** (The darkest in sixteenths: the gate's light finds each thing's own colour from them.) */
const level = (v: number) => (v < 24 ? Math.round(v * 16) / 16 : Math.round(v));
const rgb = (c: Rgb) => `rgb(${level(c.r)}, ${level(c.g)}, ${level(c.b)})`;
const times = (c: Rgb, light: Rgb): Rgb => ({ r: (c.r * light.r) / 255, g: (c.g * light.g) / 255, b: (c.b * light.b) / 255 });
const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });

const SNOW: Rgb = { r: 240, g: 244, b: 250 };
/**
 * Snow in the light of the hour: the brightest thing on the ground (it gives back nearly all of it, the ground's own
 * colours being drawn a little dim), and half as tinted as the light: the eye takes snow for white (under an orange star
 * it looked like sand).
 */
function snowIn(light: Rgb): Rgb {
  const grey = 0.3 * light.r + 0.59 * light.g + 0.11 * light.b;
  const ch = (snow: number, l: number) => Math.min(255, (snow * (l + (grey - l) * 0.5) * 1.1) / 255);
  return { r: ch(SNOW.r, light.r), g: ch(SNOW.g, light.g), b: ch(SNOW.b, light.b) };
}

/** How much settled snow covers a slot's things, at full snow. */
function snowyness(slot: string): number {
  // The ranges (lib/terrain.ts): their snow is white already, forests hold less of it.
  if (/^r\d/.test(slot)) return slot[2] === 'w' ? 0 : slot[2] === 'f' ? 0.4 : 0.85;
  if (slot === 'stoneTop') return 0.85;
  if (/^t\d[abc]l$/.test(slot)) return 0.72;
  if (/^t\d[abc]s$/.test(slot) || slot.startsWith('tree')) return 0.3;
  if (slot.startsWith('f') || slot.startsWith('m')) return 0.55;
  if (slot.startsWith('stone')) return 0.35;
  return 0;
}

/** Two seasons' palettes, `t` of the way from one to the other (a slot only one of them has: its own colour). */
function mixPalettes(from: SceneGeometry['palette'], to: SceneGeometry['palette'], t: number): SceneGeometry['palette'] {
  const out = { ...from, ...to };
  for (const [slot, c] of Object.entries(from) as [keyof SceneGeometry['palette'], Rgb][]) if (to[slot]) out[slot] = mixRgb(c, to[slot], t);
  return out;
}

/** A part of the land's shapes for the graphics card: what is drawn after it, and the range whose last shapes it holds (lib/among.ts). */
type LandPart = { layers: GlLayer[]; plumes: PlumeSource[]; springs: SceneGeometry['springs']; range: number | null };
type LandLayers = { far: LandPart[]; hills: LandPart[]; details: LandPart[]; glow: GlLayer[] };
/** Each scene's, kept with it: the renderer knows a layer it has built by its list of shapes (lib/glLand.ts). */
const LAND_LAYERS = new WeakMap<SceneGeometry, LandLayers>();

/** A scene's land cut into the parts the graphics card draws one by one (`among`: the far land after each range). */
function glLayersOf(geometry: SceneGeometry, among: boolean): LandLayers {
  const had = LAND_LAYERS.get(geometry);
  if (had) return had;
  const cut = (shapes: Shape[], layer: 'far' | 'hills' | 'details'): LandPart[] => {
    const mine = geometry.plumes.filter((p) => p.layer === layer);
    const springs = layer === 'details' ? geometry.springs : [];
    const ends = layer === 'far' && among ? geometry.ranges.map((r) => r.end).filter((n): n is number => n !== null) : [];
    const ats = [...new Set([...mine.map((p) => p.at), ...springs.map((p) => p.at), ...ends, shapes.length])].sort((a, b) => a - b);
    const near = layer === 'hills' && among ? geometry.ranges.findIndex((r) => r.end === null) : -1;
    let from = 0;
    return ats.map((at) => {
      const range = near >= 0 ? (at === shapes.length ? near : null) : ends.includes(at) ? geometry.ranges.findIndex((r) => r.end === at) : null;
      const part = { layers: [{ shapes: shapes.slice(from, at) }] satisfies GlLayer[], plumes: mine.filter((p) => p.at === at).map((p) => p.source), springs: springs.filter((p) => p.at === at), range };
      from = at;
      return part;
    });
  };
  const made: LandLayers = { far: cut(geometry.far, 'far'), hills: cut(geometry.hills, 'hills'), details: cut(geometry.details, 'details'), glow: [{ shapes: geometry.glow, glow: true }] };
  LAND_LAYERS.set(geometry, made);
  return made;
}

/**
 * The palette slots, lit for this moment: far ones veiled more by the air than near ones. The ranges' (lib/terrain.ts)
 * each by its own distance, their faces by where the sun is (terrain.ts faceLight: `sun`, how much of it is hidden);
 * a close pair's by both, each by its share of the light on the land and in its own colour (`sun.second`, the sky's
 * `pair`): a face turned from one sun to the other is in the one's shade and the other's light.
 */
type SunOnLand = { body: { altitude: number; across: number; ahead: number }; hidden: number };
function slotColors(geometry: SceneGeometry, look: SkyLook, wet = 0, snow = 0, sun?: SunOnLand & { planet?: number; second?: SunOnLand | null; /** Where the light on the clouds comes from, and how much shows (atmosphere.ts bothSuns). */ all: { altitude: number; shows: number } }): CSSProperties {
  const vars: Record<string, string> = {};
  const haze = look.veil ?? times(look.horizon, look.light);
  // (The low sun's sky over it all: lib/atmosphere.ts `wash`.)
  // (The stone and the far land as the ground; the plants less: they stand dark against that sky.)
  const washed = (c: Rgb, share = 1): Rgb => (look.wash ? mixRgb(c, look.wash.color, share * look.wash.amount) : c);
  const second = sun?.second && look.pair ? { ...sun.second, light: look.pair } : null;
  const faces = geometry.ranges.map((r) => (sun ? pairFaceLight(sun, second, r.steep) : { a: [1, 1, 1] as const, b: [1, 1, 1] as const }));
  for (const [slot, color] of Object.entries(geometry.palette) as [string, Rgb][]) {
    const range = /^r(\d)/.exec(slot);
    if (range) {
      const i = Number(range[1]);
      const air = geometry.ranges[i]?.air ?? 0;
      const [kr, kg, kb] = (slot.endsWith('b') ? faces[i]?.b : faces[i]?.a) ?? [1, 1, 1];
      // Settled snow whitens it, its faces lit as before.
      const own = mixRgb(color, SNOW, snow * snowyness(slot));
      const lit = times(own, look.light);
      // What the sun leaves in shade the sky still lights, in its own colour: blue shadows on snow.
      const sky = times(own, look.horizon);
      const shaded = Math.max(0, 1 - (kr + kg + kb) / 3) * 0.3;
      const faced = { r: Math.min(255, lit.r * kr + sky.r * shaded), g: Math.min(255, lit.g * kg + sky.g * shaded), b: Math.min(255, lit.b * kb + sky.b * shaded) };
      // The air between: little before the near hills, most of the light lost on the way from the far land.
      const veil = rangeVeil(look.aerial, air);
      vars[`--${slot}`] = rgb(washed(mixRgb(faced, haze, veil)));
      continue;
    }
    const lit = times(color, look.light);
    const veil = slot.startsWith('m') ? look.aerial : 0;
    // Wet ground, stone and bark go darker (water fills the pores and the light goes in).
    const soaked = slot.startsWith('f') || slot.startsWith('stone') || slot.startsWith('bark') ? 1 - 0.3 * wet : 1;
    // Settled snow whitens what it lies on: the ground's details (grass pokes through), the top of stone,
    // the far hills' details, the lit tops of trees.
    const white = snow * snowyness(slot);
    const ground = mixRgb({ r: lit.r * soaked, g: lit.g * soaked, b: lit.b * soaked }, snowIn(look.light), white);
    vars[`--${slot}`] = rgb(washed(mixRgb(ground, haze, veil), slot.startsWith('stone') ? 1 : 0.45));
  }
  for (const [slot, color] of Object.entries({ ...GLOW_COLORS, ...geometry.lum })) vars[`--${slot}`] = color;
  // Piled snow (lib/snowCaps.ts), and its own shade, lit by the sky.
  const pile = snowIn(look.light);
  vars['--cap'] = rgb(pile);
  vars['--capShade'] = rgb(mixRgb({ r: pile.r * 0.76, g: pile.g * 0.8, b: pile.b * 0.86 }, times(look.horizon, look.light), 0.2));
  vars['--haze'] = rgb(haze);
  vars['--sky'] = rgb(look.horizon);
  const cloud = look.cloud;
  const clouds = cloudColors(look, sun ? { altitude: sun.all.altitude, hidden: look.overcast.opacity + 1 - sun.all.shows, planet: sun.planet } : null);
  vars['--cloud'] = rgb(clouds.body);
  vars['--cloud-shade'] = rgb(clouds.shade);
  vars['--cloud-lit'] = rgb(clouds.lit);
  vars['--cloud-amber'] = rgb(mixRgb(cloud, times({ r: 214, g: 150, b: 80 }, look.light), 0.6));
  vars['--cloud-iris'] = rgb(mixRgb(cloud, times({ r: 205, g: 180, b: 255 }, look.light), 0.4));
  vars['--cloud-ice'] = rgb(mixRgb(cloud, times({ r: 210, g: 228, b: 255 }, look.light), 0.45));
  vars['--night'] = look.night.toFixed(3);
  // Marine snow and a cave's dust: pale, in the light of where they drift.
  const mote = { r: Math.min(255, look.light.r * 1.5), g: Math.min(255, look.light.g * 1.5), b: Math.min(255, look.light.b * 1.5) };
  vars['--mote'] = `rgba(${Math.round(mote.r)}, ${Math.round(mote.g)}, ${Math.round(mote.b)}, 0.55)`;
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
  const stops = aureoleStops(glow).map((s) => `rgba(${Math.round(s.r)}, ${Math.round(s.g)}, ${Math.round(s.b)}, ${s.a.toFixed(3)}) ${(s.t * 100).toFixed(0)}%`);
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

const paint = (slot: Paint | undefined) => (slot ? `var(--${slot})` : 'none');

/**
 * An SVG layer only as big as `box`, drawn in the scene's own coordinates (its view box is that part of the
 * scene): what it holds stays where it was, the browser draws a layer that much smaller.
 */
/** A star's colour (K) as an Rgb, its brightest channel full. */
function starRgb(temperature: number): Rgb {
  const [r, g, b] = starColor(Math.min(40000, Math.max(800, temperature || 9000)));
  const top = Math.max(r, g, b, 1e-6);
  return { r: (255 * r) / top, g: (255 * g) / top, b: (255 * b) / top };
}

/**
 * A cave's shaft of daylight (lib/realms.ts shaftBeam), added to what it falls through (screen): the beam brightest
 * under the opening and fading to the floor, its rays (straight streaks), the patch it lights where it lands, the
 * glare round the opening. In its own box.
 */
function CaveBeam({ beam, color, box }: { beam: ShaftBeam; color: string; box: Box }) {
  const id = useId().replace(/:/g, '');
  const { top, foot, strength: s } = beam;
  // Along the beam: nothing at the opening's middle (the sky shows there), full just under its rim, fading to the floor.
  const from = { x: top.x, y: top.y - top.ry * 0.2 };
  const length = Math.hypot(foot.x - from.x, foot.y - from.y) || 1;
  const rim = Math.min(0.35, (top.ry * 1.6) / length);
  // A ray: a straight streak from a point of the opening's lower rim to the floor, as wide as its share.
  const ray = (at: number, width: number) => {
    const point = (u: number, end: 'top' | 'foot') => {
      const c = Math.max(-0.98, Math.min(0.98, u));
      return end === 'top' ? [top.x + c * top.half, top.y + Math.sqrt(1 - c * c) * top.ry * 0.7] : [foot.x + c * foot.half, foot.y];
    };
    const [a, b, c, d] = [point(at - width / 2, 'top'), point(at + width / 2, 'top'), point(at + width / 2, 'foot'), point(at - width / 2, 'foot')];
    return `M${a!.map((v) => v.toFixed(1)).join(',')}L${b!.map((v) => v.toFixed(1)).join(',')}L${c!.map((v) => v.toFixed(1)).join(',')}L${d!.map((v) => v.toFixed(1)).join(',')}Z`;
  };
  return (
    <BoxedSvg box={box} style={{ mixBlendMode: 'screen' }}>
      <defs>
        <linearGradient id={`${id}-b`} gradientUnits="userSpaceOnUse" x1={from.x} y1={from.y} x2={foot.x} y2={foot.y}>
          <stop offset="0" stopColor={color} stopOpacity={0} />
          <stop offset={rim} stopColor={color} stopOpacity={0.4 * s} />
          <stop offset={rim + (1 - rim) * 0.6} stopColor={color} stopOpacity={0.2 * s} />
          <stop offset="1" stopColor={color} stopOpacity={0.05 * s} />
        </linearGradient>
        <radialGradient id={`${id}-p`}>
          <stop offset="0" stopColor={color} stopOpacity={0.55 * s} />
          <stop offset="1" stopColor={color} stopOpacity={0} />
        </radialGradient>
        <radialGradient id={`${id}-g`}>
          <stop offset="0.45" stopColor={color} stopOpacity={0.35 * beam.hole.glare} />
          <stop offset="1" stopColor={color} stopOpacity={0} />
        </radialGradient>
      </defs>
      <path d={beamOutline(beam)} fill={`url(#${id}-b)`} />
      {beam.rays.map((r, i) => (
        <path key={i} d={ray(r.at, r.width)} fill={`url(#${id}-b)`} opacity={r.strength} />
      ))}
      <ellipse cx={foot.x} cy={foot.y} rx={foot.half * 1.5} ry={foot.half * 0.4} fill={`url(#${id}-p)`} />
      {/* The glare round the opening, softly, its brightest under the rim. */}
      <ellipse cx={top.x} cy={top.y + top.ry * 0.3} rx={top.half * 2} ry={top.ry * 2} fill={`url(#${id}-g)`} />
    </BoxedSvg>
  );
}

function BoxedSvg({ box, className = 'scene-layer', style, children }: { box: Box; className?: string; style?: CSSProperties; children: React.ReactNode }) {
  return (
    <svg className={className} style={{ ...style, left: box.x, top: box.y }} width={box.w} height={box.h} viewBox={`${box.x} ${box.y} ${box.w} ${box.h}`} aria-hidden="true">
      {children}
    </svg>
  );
}

const Shapes = memo(function Shapes({ shapes, className }: { shapes: Shape[]; width: number; height: number; className: string }) {
  const uid = useId().replace(/:/g, '');
  // An animated shape inside a big SVG makes the browser repaint all of it every frame (every tree, every
  // stone); so animated shapes get their own SVG, animated as a whole (a composited opacity or transform).
  // Runs of still shapes share one, and the drawing order is kept. Each SVG is only as big as what it holds
  // (lib/bounds.ts), with room for strokes, glows and the shimmer's sway: a layer the size of the scene cost a
  // whole screen each time anything under or over it moved.
  const runs = useMemo(() => {
    const out: { animation?: string; shapes: Shape[]; box: Box | null }[] = [];
    for (const shape of shapes) {
      const last = out[out.length - 1];
      if (last && last.animation === shape.className) last.shapes.push(shape);
      else out.push({ animation: shape.className, shapes: [shape], box: null });
    }
    for (const run of out) {
      const drawn = union(run.shapes.map((s) => pathBounds(s.d)));
      run.box = drawn && grow(drawn, 24 + Math.max(0, ...run.shapes.map((s) => s.width ?? 0)));
    }
    return out;
  }, [shapes]);
  if (shapes.length === 0) return null;
  const path = (s: Shape, i: number, run: number) => {
    // Mist: from nothing at the top of its band to its colour at the bottom.
    const fade = s.fade || s.halo ? `${uid}-fade-${run}-${i}` : null;
    // A texture: a tile the browser draws once and repeats.
    const tile = s.texture ? `${uid}-tex-${run}-${i}` : null;
    // Its own light shows more at night (as the glow layer: a fifth of it by day).
    const opacity = s.night ? `calc(${s.opacity ?? 1} * (0.2 + 0.8 * var(--night)))` : s.opacity;
    const fill = fade ? `url(#${fade})` : tile ? `url(#${tile})` : paint(s.fill);
    const shape = <path d={s.d} style={{ fill, stroke: paint(s.stroke), strokeWidth: s.width, strokeLinecap: 'round', opacity }} />;
    const drawn = fade || tile ? (
      <g key={i}>
        {fade && s.fade && (
          <linearGradient id={fade} gradientUnits="userSpaceOnUse" x1={0} y1={s.fade[0]} x2={0} y2={s.fade[1]}>
            <stop offset={0} style={{ stopColor: paint(s.fill), stopOpacity: 0 }} />
            <stop offset={1} style={{ stopColor: paint(s.fill), stopOpacity: 1 }} />
          </linearGradient>
        )}
        {/* A glow: brightest at its centre, gone at its edge. */}
        {fade && s.halo && (
          <radialGradient id={fade}>
            <stop offset={0} style={{ stopColor: paint(s.fill), stopOpacity: 1 }} />
            <stop offset={0.4} style={{ stopColor: paint(s.fill), stopOpacity: 0.45 }} />
            <stop offset={1} style={{ stopColor: paint(s.fill), stopOpacity: 0 }} />
          </radialGradient>
        )}
        {tile && (
          <pattern id={tile} patternUnits="userSpaceOnUse" width={s.texture!.w} height={s.texture!.h}>
            <path d={s.texture!.d} style={{ fill: paint(s.texture!.fill) }} />
          </pattern>
        )}
        {shape}
      </g>
    ) : (
      <path key={i} d={s.d} style={{ fill: paint(s.fill), stroke: paint(s.stroke), strokeWidth: s.width, strokeLinecap: 'round', opacity }} />
    );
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
  return (
    <>
      {runs.map(
        (run, r) =>
          run.box && (
            <BoxedSvg key={r} box={run.box} className={run.animation ? `${className} ${run.animation}` : className}>
              {run.shapes.map((s, i) => path(s, i, r))}
            </BoxedSvg>
          ),
      )}
    </>
  );
});

/** A moon's lit part, `lit` 0 new to 1 full, lit on its right (it is turned to face the sun where it is drawn). */
function moonPath(x: number, y: number, r: number, lit: number): string {
  const rx = Math.abs(1 - 2 * lit) * r;
  return `M${x},${y - r}A${r},${r} 0 0,1 ${x},${y + r}A${rx},${r} 0 0,${lit < 0.5 ? 0 : 1} ${x},${y - r}Z`;
}

/**
 * The page's frame rate (the owner's request), small in the scene's top left corner, outlined in black and
 * coloured by the rate (red at 10 or less to white at 60, lib/fps.ts), counted each second and written straight into
 * its text, so it costs no render. What it counts is what moves the picture: the game clock's beats, or, when the
 * player lets the browser run the animations (lib/settings.ts), the frames the browser draws (the beats stay at the
 * limit while the browser moves the particles and clouds at the screen's rate).
 */
function FpsCounter() {
  const el = useRef<HTMLDivElement>(null);
  const browser = useStore((s) => s.settings.browserAnimations);
  useEffect(() => {
    const counter = new FrameCounter();
    const show = (now: number) => {
      const rate = counter.tick(now);
      const box = el.current;
      if (rate !== null && box) {
        box.textContent = `${rate} fps`;
        box.style.color = fpsColor(rate);
        // In a scaled preview (the editor, the viewer), the same size on the screen as in the game.
        const shown = box.getBoundingClientRect().width / (parseFloat(box.style.getPropertyValue('--fps-scale')) || 1);
        const scale = box.offsetWidth > 0 && shown > 0 ? box.offsetWidth / shown : 1;
        box.style.setProperty('--fps-scale', Math.abs(scale - 1) < 0.02 ? '1' : scale.toFixed(3));
      }
    };
    // The game clock's beats (lib/frameClock.ts): the frames the game draws, at most the frame rate limit.
    if (!browser) return onBeat(show, 'fps counter');
    let id = 0;
    const frame = (t: number) => {
      show(t);
      // Not an animation: counts the frames the browser draws (it moves the animations itself; this moves nothing).
      id = requestAnimationFrame(frame);
    };
    // Not an animation: the counter's first frame.
    id = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(id);
  }, [browser]);
  return <div ref={el} className="scene-fps" aria-hidden="true" />;
}

export type SceneFrame = { width: number; height: number; viewportWidth: number; viewportHeight: number };

/**
 * Puddles on the near ground, as full as the rain left them (lib/puddles.ts): the hollows of the ground's own
 * relief filled to the water's level (the lowest first; irregular shores that change as they grow, puddles running
 * together; a flood, rarely, over most of it), with a dark wet rim; the water reflects the sky (more of it far away:
 * a grazing view), part of it shows the dark bottom; rain drops ring it while it rains.
 */
function Puddles(props: {
  site: PuddleSite;
  seed: number;
  biome: Biome;
  view: { width: number; height: number };
  s: number;
  level: number;
  flood: number;
  rain: number;
  sky: Rgb;
  ring: (x: number, y: number) => Rgb;
}) {
  const { site, seed, biome, view, s } = props;
  const uid = useId().replace(/:/g, '');
  const field = useMemo(() => puddleField({ ...site, seed, biome, view, s }), [site, seed, biome, view, s]);
  // The water's share of the ground in steps of a 400th: the shores are worked out again only when they move.
  const cover = Math.round(puddleCover(field, props.level, props.flood) * 400) / 400;
  const shapes = useMemo(() => {
    if (cover <= 0) return null;
    const level = levelFor(field, cover);
    const water = outlines(field, level);
    if (water.length === 0) return null;
    // The wet rim: the ground just above the water's level (a little more of it).
    const rim = outlines(field, levelFor(field, Math.min(1, cover * 1.25 + 0.004)));
    return { water: outlinePath(water), rim: outlinePath(rim), box: outlineBox(rim.length ? rim : water, 4)!, rings: ringSpots(field, level, 16) };
  }, [field, cover]);
  if (!shapes) return null;
  const { box } = shapes;
  return (
    <>
      <BoxedSvg box={box}>
        <defs>
          <linearGradient id={`${uid}-sheen`} gradientUnits="userSpaceOnUse" x1={0} y1={box.y} x2={0} y2={box.y + box.h}>
            <stop offset={0} stopColor="#ffffff" stopOpacity={0.16} />
            <stop offset={1} stopColor="#ffffff" stopOpacity={0.03} />
          </linearGradient>
        </defs>
        <path d={shapes.rim} fillRule="evenodd" style={{ fill: 'var(--f0)' }} opacity={0.55} />
        <path d={shapes.water} fillRule="evenodd" fill={rgb(props.sky)} opacity={0.9} />
        <path d={shapes.water} fillRule="evenodd" fill={`url(#${uid}-sheen)`} />
      </BoxedSvg>
      {props.rain > 0.1 && (
        // Rings of rain drops: small HTML rings scaled by the GPU (scaling SVG shapes repainted the whole SVG).
        <div className="scene-layer">
          {shapes.rings.map((r, i) => {
            const c = props.ring(r.x, r.y);
            return (
              <span
                key={i}
                className="scene-ripple"
                style={{
                  left: r.x - r.rx,
                  top: r.y - r.ry,
                  width: r.rx * 2,
                  height: r.ry * 2,
                  animationDelay: `${-((i * 0.37) % 1.4)}s`,
                  // A ring shows only by the light it reflects: the sky, a flash, the gate's light where it falls.
                  borderColor: `rgba(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)}, 0.85)`,
                  opacity: 0.6 * Math.min(1, props.rain * 1.5),
                }}
              />
            );
          })}
        </div>
      )}
    </>
  );
}

/** The near ground's relief (lib/puddles.ts), for the graphics card's water and snow: kept while the ground is the same. */
let reliefCache: { key: unknown[]; field: PuddleField } | null = null;
function reliefOf(site: PuddleSite, seed: number, biome: Biome, view: { width: number; height: number }, s: number): PuddleField {
  const key = [site, seed, biome, view.width, view.height, s];
  if (!reliefCache || !key.every((v, i) => v === reliefCache!.key[i])) reliefCache = { key, field: puddleField({ ...site, seed, biome, view, s }) };
  return reliefCache.field;
}

/**
 * The scene's layers in one canvas when the graphics card draws them (features/GlCompositor.tsx, docs/GL_PLAN.md phase
 * 3), rendered once it is there; else as they are (SVG and CSS).
 */
function SceneCanvas({ on, compositor, children }: { on: boolean; compositor: Compositor | null; children: ReactNode }) {
  if (!on) return <>{children}</>;
  return compositor && <CompositorContext.Provider value={compositor}>{children}</CompositorContext.Provider>;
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
  const fps = useStore((s) => s.settings.fpsLimit);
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
    // Stepped each half pixel it has moved (lib/pace.ts): a slow fog bank 23 times a second, rain 60.
    animationTimingFunction: paced(layer.duration, Math.hypot(dx, dy), 0.5, fps),
  } as CSSProperties;
  return (
    <div className="scene-weather" style={outer}>
      <div className="scene-weather-move" style={inner} />
    </div>
  );
}

/**
 * Goes up each time something the scene is drawn from is picked by hand (another world, weather or moment): its clouds
 * are then drawn so at once; as the weather goes on by itself they follow it gently (lib/glide.ts).
 */
function usePicked(...what: unknown[]): number {
  const last = useRef({ what, n: 0 });
  if (what.some((v, i) => v !== last.current.what[i])) last.current = { what, n: last.current.n + 1 };
  return last.current.n;
}

/** The time as it is moved by hand (the viewer's, while `held`), for the clouds to go along (lib/rush.ts). Another world: from there. */
function useRush(world: unknown, now: number, held: boolean): Rush {
  const at = performance.now();
  const kept = useRef<{ rush: Rush; world: unknown; now: number; held: boolean; at: number } | null>(null);
  const last = kept.current ?? { rush: new Rush(), world, now, held, at };
  // (The clouds go on by themselves meanwhile: played at its real pace, the time moves them no more than that.)
  if (last.world === world && last.now !== now && (held || last.held)) last.rush.move((now - last.now) / 1000 - Math.min(1, (at - last.at) / 1000), at);
  kept.current = { rush: last.rush, world, now, held, at };
  return last.rush;
}

/** With the weather set by hand (the viewer), a spell of it passes over the ground in this long, s: seven times as fast as in the game or so. */
const GROUND_SPELL = 100;

/**
 * What lies on the ground (shared weather.ts Ground): the weather's history; with the weather set by hand (`sky`, as
 * drawn), it goes on from what that weather begins with as one watches: hail gathers and melts, puddles fill, dry or
 * freeze. (The puddles a hurricane blows away stay in it: one sees them go, lib/groundCover.ts.)
 */
function useGround(env: Environment, seed: number, now: number, picked: boolean, weather: WeatherKind | undefined, tweaks: WeatherTweaks | undefined, sky: Weather, altitude: number): Ground {
  const own = groundWetness(env, seed, now, weather);
  const byHand = weather !== undefined || Object.keys(tweaks ?? {}).length > 0;
  const live = useRef<{ env: Environment; seed: number; weather: WeatherKind | undefined; now: number; at: number; ground: Ground } | null>(null);
  const [, redraw] = useState(0);
  const at = performance.now();
  let l = live.current;
  if (!byHand) live.current = l = null;
  // (Another world, another weather picked, another moment: from what it begins with.)
  else if (!l || l.env !== env || l.seed !== seed || l.weather !== weather || Math.abs(now - l.now) > 60_000) live.current = l = { env, seed, weather, now, at, ground: { ...own, blown: false, puddles: own.filled } };
  else if (at - l.at >= 250) {
    const next = groundAfter(tweakGround(l.ground, tweaks), env, seed, { ...sky, sunlight: sunlightOn(env, sky, altitude) }, Math.min(5, (at - l.at) / 1000) / GROUND_SPELL);
    live.current = l = { ...l, now, at, ground: { ...next, blown: false, puddles: next.filled } };
  }
  useEffect(() => {
    if (!byHand) return;
    const timer = setInterval(() => redraw((n) => n + 1), 500);
    return () => clearInterval(timer);
  }, [byHand]);
  return tweakGround(l ? l.ground : picked ? { ...own, blown: false, puddles: own.filled } : own, tweaks);
}

/**
 * The storm's lightning at this moment, re-rendering for each flash (its times come from the server's
 * clock and the seed, so every player sees the same flash). Null outside storms.
 */
function useLightning(env: Environment, seed: number, strength: number, power: number) {
  const [, redraw] = useState(0);
  const key = Math.round(strength * 10);
  useEffect(() => {
    if (key <= 0) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let off = () => {};
    let stopped = false;
    const schedule = () => {
      if (stopped) return;
      const now = serverNow();
      const next = nextLightning(env, seed, now, key / 10, power);
      if (next === null) {
        timer = setTimeout(schedule, 10_000);
        return;
      }
      timer = setTimeout(() => {
        // The flash redrawn on the game clock's beat (lib/frameClock.ts) for its 300 ms.
        const end = serverNow() + 300;
        redraw((n) => n + 1);
        off = onBeat(() => {
          redraw((n) => n + 1);
          if (stopped || serverNow() >= end) {
            off();
            schedule();
          }
        }, 'lightning');
      }, next - now);
    };
    schedule();
    return () => {
      stopped = true;
      clearTimeout(timer);
      off();
    };
  }, [env, seed, key, power]);
  return key > 0 ? lightningAt(env, seed, serverNow(), key / 10, power) : null;
}

/**
 * The sun's disc low over the horizon (lib/sunShimmer.ts): flattened by refraction, its edges rippling and sliced by
 * the turbulent air, moved on the game clock's beat (still with reduced motion). High in the sky, a plain circle.
 */
function SunDisc({ x, y, r, ratio, shimmer, grain, seed, horizon, fill, filter, opacity }: { x: number; y: number; r: number; ratio: number; shimmer: number; grain: number; seed: number; horizon: number; fill: string; filter?: string; opacity: number }) {
  const path = useRef<SVGPathElement>(null);
  const moving = shimmer > 0.005;
  useEffect(() => {
    const el = path.current;
    if (!el || !moving || (typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches)) return;
    return onBeat((now) => el.setAttribute('d', sunOutline(x, y, r, ratio, shimmer, now / 1000, seed, horizon, grain)), 'sun shimmer');
  }, [x, y, r, ratio, shimmer, grain, seed, horizon, moving]);
  if (ratio > 0.999 && !moving) return <circle cx={x} cy={y} r={r} fill={fill} opacity={opacity} />;
  return <path ref={path} d={sunOutline(x, y, r, ratio, moving ? shimmer : 0, performance.now() / 1000, seed, horizon, grain)} fill={fill} filter={filter} opacity={opacity} />;
}

/** A far flash's light low over where it is (lib/weather.ts flashLook): the flash's white, fading out. */
const FLASH_GLOW = [
  { at: 0, color: 'rgba(238, 242, 255, 1)' },
  { at: 0.35, color: 'rgba(238, 242, 255, 0.45)' },
  { at: 0.7, color: 'rgba(238, 242, 255, 0.12)' },
  { at: 1, color: 'rgba(238, 242, 255, 0)' },
];

/**
 * A lightning bolt from the clouds to the horizon: a jagged main stroke and a branch, by its flash; `scale`: its
 * sideways reach, a far one's narrower as it is shorter.
 */
function boltPath(x: number, top: number, bottom: number, id: number, scale = 1): string {
  let s = id * 9301 + 49297;
  const r = () => ((s = (s * 16807) % 2147483647) / 2147483647);
  let d = `M${x.toFixed(0)},${top.toFixed(0)}`;
  let bx = x;
  let branch = '';
  const steps = 9;
  for (let i = 1; i <= steps; i++) {
    bx += (r() - 0.5) * 60 * scale;
    const y = top + ((bottom - top) * i) / steps;
    d += `L${bx.toFixed(0)},${y.toFixed(0)}`;
    if (i === 3) branch = `M${bx.toFixed(0)},${y.toFixed(0)}l${((r() - 0.3) * 90 * scale).toFixed(0)},${((bottom - top) * 0.18).toFixed(0)}l${((r() - 0.5) * 40 * scale).toFixed(0)},${((bottom - top) * 0.12).toFixed(0)}`;
  }
  return d + branch;
}

/**
 * The event horizon's light (lib/horizonGlow.ts): its colour as state (rounded, so it changes rarely) and its
 * flicker set straight on the layers it lights, every frame, without a render. Those layers are drawn at the
 * flicker's top (FLICKER_MAX) and shown at level / FLICKER_MAX.
 */
/** How the land behind the gate stands in its light (lib/gateSpill.ts), m: what is on the near ground, the hills beyond as near as they look; the far land takes none. */
const SPILLED: Partial<Record<GroundPart, { spill: SpillOn }>> = { near: { spill: { on: 'wall', near: 0, far: -8 } }, hills: { spill: { on: 'wall', near: 0, far: -26 } } };
/** And what stands round its foot, in front of it. */
const STANDING: SpillOn = { on: 'things', near: 11, far: 0.4 };

/** The gate's light on the scene: the same object while nothing of it changes. */
function useSpill(gate: GateBox | null, footing: Footing, shine: Shine | null, vortex: Vortex | null, r: number, g: number, b: number): Spill | null {
  const eye = useMemo(() => gate && eyeOf(gate, footing), [gate?.cx, gate?.top, gate?.size, gate?.raised, footing]);
  return useMemo(() => (eye && shine ? { shine, eye, vortex, ambient: [r, g, b], low: footing === 'ramp' ? PLATFORM.height : footing === 'sgc' ? RAMP.top : 0 } : null), [eye, shine, vortex, r, g, b, footing]);
}

/** How much of the event horizon's light on the ground shows in its own colour rather than the ground's. */
const HORIZON_OWN = 0.5;
const luminance01 = (c: Rgb) => (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b) / 255;

function useHorizonGlow(): [Rgb01, (el: HTMLElement | null) => (() => void) | undefined, { current: number }, { current: number }] {
  const [color, setColor] = useState<Rgb01>(DEFAULT_GLOW_COLOR);
  const layers = useRef(new Set<HTMLElement>());
  const opacity = useRef('');
  // The same, as a number, for the graphics card (it reads it every frame: lib/glLand.ts LandRenderer.flicker).
  const level = useRef(1);
  // In how many steps the flicker is shown (set by the page from how bright the light is): each step changes the
  // brightest pixel it lights by about one colour level, at most 200 steps. Faint (by day), its many tiny
  // changes showed nothing on the screen and each made the browser draw the ground under it again.
  const steps = useRef(200);
  useEffect(
    () =>
      subscribeGlow((glow) => {
        if (glow) {
          const c = glow.color.map((v) => Math.round(v * 50) / 50) as Rgb01;
          setColor((was) => (was.every((v, i) => v === c[i]) ? was : c));
        }
        const n = steps.current;
        opacity.current = (Math.round(((glow ? glow.level : 1) / FLICKER_MAX) * n) / n).toString();
        level.current = Number(opacity.current);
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
  return [color, cast, steps, level];
}

export function PlanetScene({
  planet,
  environment,
  time,
  frame,
  gate,
  onLight,
  onGateSky,
  lights,
  weather,
  giant: giantOverride,
  water,
  gl = false,
  aurora: forcedAurora,
  tweaks,
  onCompositor,
  onCard,
  character = null,
  dhd = null,
  warning = 0,
  course = null,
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
  /** Told where the light on our own gate comes from, as that changes. */
  onGateSky?: (sky: GateSky) => void;
  /** The gate's own lights (lit chevrons, the event horizon), cast on the land around it. */
  lights?: GateLights;
  /** The editor's preview of one weather, instead of the planet's own. */
  weather?: WeatherKind;
  /** The puddles set by hand (the scene viewer's puddle tool): how full (0-1), the flood (0-1), the rain on them (0-1). */
  water?: { puddles: number; flood: number; rain: number };
  /** A gas giant instead of the seed's (null: none), for the scene viewer (web/viewer.html). */
  giant?: GasGiant | null;
  /** The land and its particles drawn by the graphics card (lib/glLand.ts): the owner's WebGL2 spike, the bench's ?gl. */
  gl?: boolean;
  /** The scene viewer's aurora: none, a quiet one, a storm or a storm breaking up, on any planet with air (instead of its own by the time). */
  aurora?: 'none' | 'quiet' | 'storm' | 'breakup';
  /** The scene viewer's weather editor: any of the weather's and its clouds' numbers set by hand (lib/weatherTweaks.ts). */
  tweaks?: WeatherTweaks;
  /**
   * Given, the page draws its gate in the scene's canvas (GateArt under this compositor): what stands in front of the
   * gate is then drawn in the same canvas, over it. Told the canvas's compositor (null: none, the browser draws).
   */
  onCompositor?: (compositor: Compositor | null) => void;
  /** Told whether the graphics card draws the scene (not when it is off, missing or lost). */
  onCard?: (card: boolean) => void;
  /** The experimental character walks about in front of the gate (docs/CHARACTER_PLAN.md), where the page's gate is in the scene's canvas: the gate as he meets it, null without him. */
  character?: CharacterGate | null;
  /** The DHD that stands in front of the gate (docs/DHD_PLAN.md), where the page's gate is in the scene's canvas; null: none, as on Earth. */
  dhd?: SceneDhd | null;
  /** How strong the SGC's warning light is, on Earth (lib/gateAlert.ts `warningOf`). */
  warning?: number;
  /** What else stands in front of the gate for him, and the layer that draws it, under him (the test planet's obstacles: web/src/tuner/character). */
  course?: { props: Props; layer: (at: { eye: Eye; view: { width: number; height: number }; light: CharacterLight }) => ReactNode } | null;
}) {
  // What each redraw of the game's scene costs, for the session log (lib/sessionLog.ts): from here to the commit.
  const renderStart = performance.now();
  useLayoutEffect(() => {
    if (frame !== undefined || time !== undefined) return;
    const at = performance.now();
    noteSceneRender(at - renderStart, at);
  });
  const winW = useViewportWidth();
  const winH = useViewportHeight();
  const vw = frame?.viewportWidth ?? winW;
  const vh = frame?.viewportHeight ?? winH;
  const view = useMemo(() => ({ width: vw, height: vh }), [vw, vh]);
  const width = frame?.width ?? Math.max(1920, winW);
  const height = frame?.height ?? Math.max(1080, winH);
  const stored = planet.environment;
  const yearRound = useMemo(
    () => environment ?? planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: stored ?? null }),
    [environment, stored, planet.seed, planet.colors],
  );
  const now = time ?? serverNow();
  // A seasonal biome in its season's look (shared calendar.ts: the year chooses, never a pick). As a season turns its
  // land fades into the next one's over a few days (`turned`: how much of it has; both scenes are built for that while):
  // its colours mixed, its shapes crossfaded by the graphics card. What isn't a colour or a shape (the particles) goes
  // over halfway, as `env` does; so does all of it where the browser draws.
  const turn = isSeasonal(yearRound.biome) ? seasonTurn(yearRound, planet.seed, now) : null;
  const looks = useMemo(() => new Map<string, Environment>([[yearRound.variant ?? '', yearRound]]), [yearRound]);
  const lookOf = (season: Season | null): Environment => {
    const variant = seasonVariant(yearRound.biome, season);
    const look = looks.get(variant) ?? { ...yearRound, variant };
    looks.set(variant, look);
    return look;
  };
  const envFrom = turn ? lookOf(turn.from) : yearRound;
  const envTo = turn ? lookOf(turn.to) : yearRound;
  const turned = turn && envFrom !== envTo ? Math.round(turn.share * 200) / 200 : 0;
  const env = turned < 0.5 ? envFrom : envTo;
  // The ground's and the hills' colours in each look (a planet's own colours are its biome's all year round).
  const seasonColors = useMemo(() => new Map<Environment, Planet['colors']>(), [planet.colors, planet.seed, yearRound]);
  const colorsOf = (look: Environment): Planet['colors'] => {
    if (!isSeasonal(look.biome)) return planet.colors;
    const had = seasonColors.get(look) ?? { ...planet.colors, ...biomeColors(look, planet.seed) };
    seasonColors.set(look, had);
    return had;
  };
  const land = { front: blendFill(colorsOf(envFrom).front, colorsOf(envTo).front, turned), mid: blendFill(colorsOf(envFrom).mid, colorsOf(envTo).mid, turned) };
  const wait = useRef(250);
  // The colours last given to the land, and when (lib/pace.ts colorsDue): it follows the light a few times a second.
  const shownColors = useRef<{ vars: Record<string, string>; at: number } | null>(null);
  // The graphics card draws what it can (gl), unless this browser has no WebGL2 or takes a context back (too many on
  // the page, a driver reset): the scene then goes back to SVG and CSS for good (features/useGlCanvas.ts).
  const [glLost, setGlLost] = useState(false);
  const onGlLost = useCallback(() => setGlLost(true), []);
  const card = gl && !glLost && webgl2Available();
  // The scene's canvas, under its layers (docs/GL_PLAN.md phase 3); with the page's gate too when it says so (then what
  // stands in front of the gate is a layer of it as well, over the gate's: `data-gl-z`).
  const [canvasHolder, setCanvasHolder] = useState<HTMLDivElement | null>(null);
  const oneCanvas = card && onCompositor !== undefined;
  // Earth (the alarm planets) has no landscape: its canvas only holds the page's gate, when the page draws it there.
  const compositor = useCompositor(canvasHolder, card && (!planet.alarm || oneCanvas), width, height, onGlLost);
  const toldCompositor = useRef(onCompositor);
  toldCompositor.current = onCompositor;
  useEffect(() => {
    toldCompositor.current?.(card ? compositor : null);
  }, [card, compositor]);
  useEffect(() => () => toldCompositor.current?.(null), []);
  const toldCard = useRef(onCard);
  toldCard.current = onCard;
  useEffect(() => toldCard.current?.(card), [card]);
  useSkyTicks(time !== undefined, wait);
  const uid = useId().replace(/:/g, '');
  // The gas giant this planet orbits, if any: rolled from the seed, or chosen by hand (an admin's world; giant.ts).
  const seeded = useMemo(() => planetGiant(planet.seed, env), [planet.seed, env]);
  const chosen = giantOverride === undefined ? seeded : giantOverride;
  // Where it is now: it sways (a tidally locked moon) or rises and sets (a moon that turns on its own).
  // Under the sea, or in a cavern (lib/realms.ts): no sky's bodies, clouds or weather seen there.
  const realm = realmOf(env);
  const giant = chosen && !realm ? giantNow(chosen, env, now) : null;
  const [horizonGlow, cast, castSteps, flickerLevel] = useHorizonGlow();
  const fpsLimit = useStore((s) => s.settings.fpsLimit);
  // The frame rate counter, unless the player turned it off, or the performance overlay shows it (PerfOverlay.tsx).
  const showCounter = useStore((s) => counterShown(s.settings));
  const bloomId = `sun-bloom-${uid}`;
  const landId = `land-light-${uid}`;
  const farId = `far-light-${uid}`;
  const emitId = `emit-${uid}`;

  // In the planet's season (a winter world is colder than its year): its middle, so the land holds still through it.
  // Each look's scene is kept (the last two: as a season turns, the one it leaves and the one it comes to).
  const scenes = useMemo(() => new Map<Environment, { temperature: number; geometry: SceneGeometry }>(), [planet.seed, planet.colors, yearRound, width, height, vw, vh]);
  const sceneOf = (look: Environment, at: number): SceneGeometry => {
    const temperature = Math.round(seasonTemperature(yearRound, planet.seed, at) * 100) / 100;
    const had = scenes.get(look);
    if (had && had.temperature === temperature) return had.geometry;
    const made = buildScene({ seed: planet.seed, environment: look, colors: colorsOf(look), width, height, viewportWidth: vw, viewportHeight: vh, temperature });
    scenes.delete(look);
    scenes.set(look, { temperature, geometry: made });
    for (const key of [...scenes.keys()].slice(0, -2)) scenes.delete(key);
    return made;
  };
  const halfTurn = turned > 0 ? turnMs(yearRound, planet.seed) / 2 : 0;
  const geometryFrom = sceneOf(envFrom, now - halfTurn);
  const geometryTo = turned > 0 ? sceneOf(envTo, now + halfTurn) : geometryFrom;
  const geometry = turned < 0.5 ? geometryFrom : geometryTo;
  const palette = useMemo(() => (turned > 0 ? mixPalettes(geometryFrom.palette, geometryTo.palette, turned) : geometryFrom.palette), [geometryFrom, geometryTo, turned]);
  // The land's layers for the graphics card (gl): the far land, the near hills, what stands on the ground and glows;
  // cut where smoke or steam rises (lib/plumes.ts), each plume after its range's shapes and before the nearer ones',
  // and where a hot spring lies on the ground (lib/springs.ts); the far land after each range, for what hangs among them
  // (lib/among.ts; none under the sea or in a cave): `range` the one whose last shapes a part holds.
  // (`laidFor`: the height the land is laid out for.)
  const laidFor = yearRound.biome === 'beach' ? seaHeight(height) : height;
  const gaps = useMemo(() => (realmOf(yearRound) ? [] : gapsOf(geometryFrom.ranges, laidFor * 0.525)), [geometryFrom, yearRound, laidFor]);
  const glLayersFrom = useMemo(() => glLayersOf(geometryFrom, gaps.length > 0), [geometryFrom, gaps]);
  const glLayersTo = useMemo(() => glLayersOf(geometryTo, gaps.length > 0), [geometryTo, gaps]);
  const glLayers = turned < 0.5 ? glLayersFrom : glLayersTo;
  // The DHD in front of it: what grows or lies there keeps clear (on the ground's level: it hardly rolls there).
  const hasDhd = !!dhd && oneCanvas;
  const mount = useMemo(
    // (The same through the year: built for the planet, not its season's look.)
    () => {
      if (!gate) return null;
      const eye = eyeOf(gate, yearRound.mount);
      return buildMount({ seed: planet.seed, environment: yearRound, gate, width, height, viewportWidth: vw, viewportHeight: vh, ...(hasDhd ? { clear: dhdClear(eye, dhdPlace(eye, () => 0)) } : {}) });
    },
    [gate?.cx, gate?.top, gate?.size, gate?.raised, planet.seed, yearRound, width, height, vw, vh, hasDhd],
  );
  const dhdGround = useMemo(() => (hasDhd && gate && mount ? groundOf({ gate, footing: yearRound.mount, view, edge: mount.puddles.edge }) : null), [hasDhd, gate?.cx, gate?.top, gate?.size, mount, yearRound.mount, view]);
  const dhdAt = useMemo(() => dhdGround && dhdPlace(dhdGround.eye, dhdGround.earth), [dhdGround]);
  // The platform's layers for the graphics card: behind the gate's plane, and in front of its foot.
  // Its shapes in parts where a hot spring lies on its ground (lib/springs.ts): each spring after the shapes under it,
  // before what stands on it (all of them in one part where there is none; the gate's light lays them all again).
  const mountLayers = useMemo(() => {
    if (!mount) return null;
    const shapes = [{ shapes: mount.shapes }] satisfies GlLayer[];
    const ats = [...new Set([...mount.springs.map((sp) => sp.at), mount.shapes.length])].sort((a, b) => a - b);
    let from = 0;
    const parts =
      mount.springs.length === 0
        ? [{ layers: shapes, springs: [] as MountGeometry['springs'] }]
        : ats.map((at) => {
            const part = { layers: [{ shapes: mount.shapes.slice(from, at) }] satisfies GlLayer[], springs: mount.springs.filter((sp) => sp.at === at) };
            from = at;
            return part;
          });
    return { behind: [{ shapes: mount.behind }] satisfies GlLayer[], flat: [{ shapes: mount.flat }] satisfies GlLayer[], shapes, parts };
  }, [mount]);
  const clock = skyClock(env, planet.seed, now);
  // The weather of the moment changes the air the sky is computed from, then darkens it under storms.
  const sky = tweakWeather(weatherAt(env, planet.seed, now, weather), tweaks);
  // The planet's star system (shared system.ts): its star, its orbit, its body (size, gravity, field, its air's
  // height...), for the details that depend on them.
  const system = useMemo(() => starSystem(env, planet.seed), [env, planet.seed]);
  // A beach's sea (lib/sea.ts): its swell, how steep its sand is.
  const ocean = useMemo(() => seaOf(yearRound, planet.seed, variantOf(yearRound, planet.seed), system.planet.gravity), [yearRound, planet.seed, system]);
  // Its gas giant's air (shared giant.ts giantAtmosphere: its warmth from this sun's light, its haze from its
  // ultraviolet), as its limb shows it (lib/limbAir.ts).
  const giantLimb = useMemo(
    () => (chosen ? giantAir(chosen, giantAtmosphere(chosen, planet.seed, { temperature: system.star.temperature, starlight: system.orbit.starlight })) : null),
    [chosen, planet.seed, system],
  );
  // What its sky holds of the system (shared sky.ts): the sun as big as it really looks, a close pair's second sun,
  // a far companion, the bright planets; a far companion's light on the night land (as moonlight is: a full Moon is
  // 2.5 millionths of Earth's sunlight).
  const heavens = systemSky(system, env, planet.seed, now);
  // A near neighbour planet's (brighter than a tenth of a full Moon) lights the night too, as the gas giant does.
  const nightLights = heavens.others
    .filter((o) => (o.role === 'companion' || (o.role === 'planet' && o.flux > 2.5e-7)) && o.flux > 0 && o.altitude > 0)
    .map((o) => ({ color: o.role === 'planet' ? { r: 255, g: 240, b: 215 } : starRgb(o.temperature), strength: Math.min(15, (o.flux / 2.5e-6) * Math.sin((o.altitude * Math.PI) / 180)) }));
  // A close pair's second sun: its own light from where it stands (lib/atmosphere.ts skyLook), its share by its light.
  const pairSun = heavens.others.find((o) => o.role === 'sun');
  // An eclipse: how much of the sun the giant and the moons cover, as drawn (the same places and sizes as below),
  // and how much the giant alone does; a close pair's suns, as drawn, the one in front hiding the other's disc
  // (shared sky.ts `front`), the hidden one's light cut by as much (the one in front still shines).
  const [eclipsed, behindGiant, pairHidden, pairCover] = (() => {
    const kk = vw > 650 ? 1 : vw / 638;
    const at = (b: { altitude: number; across: number }) => skyPoint(b, vw, geometry.horizon);
    const sunDisc = { ...at(clock.sun), r: sunRadiusOf(env, heavens.sunSize) * kk };
    const discs: Disc[] = clock.moons.filter((m) => m.altitude > -1).map((m) => ({ ...at(m), r: 11 * m.size * kk }));
    const giantDisc = giant ? { ...at(giant), r: giant.size * kk } : null;
    if (giantDisc) discs.push(giantDisc);
    const pairDisc = pairSun && pairSun.size > 0 ? { ...at(pairSun), r: sunRadiusOf(env, pairSun.size) * kk } : null;
    const inFront = pairDisc && pairSun?.front ? pairDisc : null;
    const behind = pairDisc && !pairSun?.front ? sunDisc : null;
    return [
      covered(sunDisc, inFront ? [...discs, inFront] : discs),
      giantDisc ? covered(sunDisc, [giantDisc]) : 0,
      pairDisc ? covered(pairDisc, behind ? [...discs, behind] : discs) : 0,
      // What of the two suns' discs hides the other's in the sky's drawing (lib/glSky.ts): one of them, or none.
      inFront ? { sun: [inFront], pair: [] } : behind ? { sun: [], pair: [behind] } : { sun: [], pair: [] },
    ] as const;
  })();
  const secondSun = pairSun
    ? { altitude: pairSun.altitude, temperature: pairSun.temperature, share: pairSun.flux / (pairSun.flux + system.star.luminosity / system.orbit.distance ** 2), first: system.star.temperature, hidden: pairHidden }
    : null;
  // Both suns' light as one, for what takes one sun only (a lone sun: itself).
  const allSun = bothSuns(clock.sun, eclipsed, pairSun && secondSun ? { ...pairSun, share: secondSun.share, hidden: pairHidden } : null);
  // How the giant is lit. With the sun behind it, we are in its shadow: none of its face towards us is in
  // sunlight (only the rim of its atmosphere glows), so its lit crescent goes as the sun goes behind it. Its lit
  // side faces the sun along the sky, as drawn, by the same rule as the moons' (lib/skyProjection.ts).
  const giantSun = giant ? giantPhase(giant, env, planet.seed, now) : null;
  const giantLight = giant && giantSun ? { lit: giantSun.lit * (1 - behindGiant), toward: litToward(giant, clock.sun, vw, geometry.horizon) } : null;
  // A gas giant lights the night (planetshine), in the sky's light like a moon.
  const shine = giant && giantLight ? { ...giantLight, radius: giant.size, altitude: giant.altitude, color: giantColor(giant) } : null;
  // The aurora's strength now: quiet nights, storms of a few hours (lib/aurora.ts), the same for every player.
  const auroraOf = forcedAurora === 'none' || realm ? null : forcedAurora && env.atmosphere.pressure > 0.05 ? (geometry.aurora ?? { color: 'rgba(90, 255, 160, 0.55)', look: auroraColors(env), giant: false }) : geometry.aurora;
  const auroraNow = !auroraOf ? 0 : forcedAurora === 'quiet' ? 0.25 : forcedAurora === 'storm' || forcedAurora === 'breakup' ? 0.95 : auroraActivity(system, planet.seed, now);
  // Its oval by the planet's field and size (none without a field); shown only where its curtains rise over the
  // horizon (the planet's curve hides one far off: their tops, km up, show from about √(2·R·top) km away).
  const auroraNear = auroraOf ? auroraOval(auroraNow, env.day.latitude, auroraOf.giant, system.planet) : null;
  const auroraShows = auroraNear !== null && auroraNear.near < Math.sqrt(2 * auroraNear.planet * auroraNear.top);
  // Its light on the land, by its strength and how near it hangs (lib/aurora.ts auroraGlow), a breakup brighter.
  const auroraDanceNow = forcedAurora === 'breakup' ? 1 : forcedAurora ? 0 : auroraDance(planet.seed, now, auroraNow);
  // (A cloud cover hides it, and its light with it.)
  const auroraShine = auroraOf && auroraNear && auroraShows ? { color: auroraLightColor(auroraOf.look), strength: auroraGlow(auroraNear, auroraNow, auroraDanceNow) * (1 - 0.9 * Math.min(1, sky.cover)) } : null;
  // The open sky's look, then what the gate sees of it where it stands (under the sea, in a cavern: lib/realms.ts).
  const openLook = weatherLook(skyLook(weatherAir(env, sky), clock, shine, eclipsed, auroraShine, heavens.sunSize, nightLights, secondSun), sky);
  const look = realmLook(openLook, env, planet.seed);
  const lightning = useLightning(env, planet.seed, realm ? 0 : sky.lightning, sky.power);
  const wetness = useGround(env, planet.seed, now, time !== undefined, weather, tweaks, sky, clock.sun.altitude);
  // The clouds (lib/skyDecks.ts), drawn by the graphics card: the three decks, the heaped clouds rising from the low
  // one (cumulus to cumulonimbus), the lenses over the hills, a hazy moon's bands.
  const decks = tweakDecks(decksOf(sky, env, planet.seed, system.planet), tweaks);
  const picked = usePicked(planet.seed, yearRound, weather, tweaks, time);
  const rush = useRush(yearRound, now, time !== undefined);
  // The wind at the gate (shared weather.ts windAt, the sound's own): the plants sway (lib/sway.ts) and the rain slants
  // with its gusts, worked out at each beat (features/GlScene.tsx); none in a cave. Under the sea its swell rocks what
  // grows there, more under a stormy sky.
  const breeze = realm ? null : windAt(env, planet.seed, now, sky);
  const breezeMean = breeze ? Math.round(breeze.mean * 10) / 10 : 0;
  const breezeAcross = breeze ? Math.round(Math.cos(breeze.direction) * 20) / 20 : 0;
  const breezeGusts = Math.round(gustIntensity(sky.wind, sky.power) * 100) / 100;
  const swell = realm === 'undersea' ? Math.round((0.35 + 0.65 * sky.wind) * 20) / 20 : 0;
  const swayWind = useMemo(
    () => (swell > 0 ? { seed: planet.seed, mean: swell, intensity: 0, across: planet.seed % 2 ? 0.8 : -0.8, sea: true } : breezeMean > 0 ? { seed: planet.seed, mean: breezeMean, intensity: breezeGusts, across: breezeAcross } : null),
    [planet.seed, swell, breezeMean, breezeGusts, breezeAcross],
  );
  // What falls slants the way the wind blows (the grass bends and the low clouds drift that way): a layer's angle
  // turns it clockwise, its drops drifting left, so a wind to the right turns it back.
  const fallen = realmWeather(weatherLayers(sky, look, averageColor(land.front), system.planet.gravity), look, env);
  const downwind = breezeAcross > 0 ? -1 : 1;
  const rain = downwind === 1 ? fallen : { ...fallen, far: fallen.far.map((l) => ({ ...l, angle: -l.angle })), near: fallen.near.map((l) => ({ ...l, angle: -l.angle })) };
  // With the graphics card rain, snow and hail fall drop by drop instead, as many, as big and as fast as how much falls
  // makes them (lib/drops.ts).
  const airDensity = (env.atmosphere.pressure * 288) / Math.max(40, 273 + sky.temperature);
  const lightKey = planet.alarm ? '' : `${Math.round(look.light.r)},${Math.round(look.light.g)},${Math.round(look.light.b)}`;
  // The air between the eye and the gate, for the gate to veil itself with.
  const veil = planet.alarm ? null : gateVeil(rain.fog);
  // The bloom grows in thick air (lib/glBloom.ts): the fog, the mist, the dust in front of the gate.
  const thickAir = veil ? veil.amount / 0.85 : 0;
  useEffect(() => compositor?.setAir(thickAir), [compositor, thickAir]);
  // (The low sun's sky shines off its stone too, a little: lib/atmosphere.ts `wash`.)
  const gateAir = planet.alarm || !look.wash ? veil : overVeil(veil, { color: look.wash.color, amount: 0.6 * look.wash.amount });
  const veilKey = gateAir ? `${Math.round(gateAir.color.r)},${Math.round(gateAir.color.g)},${Math.round(gateAir.color.b)},${gateAir.amount.toFixed(2)}` : '';
  useEffect(() => {
    onLight?.(lightKey ? look.light : null, gateAir);
  }, [lightKey, veilKey]);
  // The sun on those who stand there, and on our own gate (docs/GATE_PLAN.md), told as it moves.
  const sunThrough = realm ? 0 : look.sun.shows * (1 - look.overcast.opacity) * Math.max(0, 1 - 1.6 * rain.fog.mid);
  const nearSunOf = (body: { altitude: number; across: number; ahead: number }, shows: number): CharacterSun => ({ across: body.across, up: Math.sin((body.altitude * Math.PI) / 180), ahead: body.ahead, shows: sunThrough * shows, size: heavens.sunSize });
  const nearSun = nearSunOf(allSun, allSun.shows);
  const exposure = planet.alarm ? ROOM_EXPOSURE : 0.2 + 0.8 * look.night;
  const shineKey = Math.round(exposure * 50) / 50;
  const gateSky: GateSky = {
    sun: planet.alarm ? null : nearSun,
    // A close pair's two, each in its own light.
    pair: !planet.alarm && pairSun && look.pair ? { first: nearSunOf(clock.sun, 1 - eclipsed), second: nearSunOf(pairSun, 1 - pairHidden), weight: [0, 1, 2].map((i) => { const [a, b] = [look.pair!.first[i]!, look.pair!.second[i]!]; return a + b > 1e-12 ? b / (a + b) : 0; }) as [number, number, number] } : null,
    exposure: shineKey,
  };
  const skyKey = JSON.stringify(gateSky, (_, v: unknown) => (typeof v === 'number' ? Math.round(v * 100) / 100 : v));
  useEffect(() => onGateSky?.(gateSky), [skyKey]);
  useEffect(() => () => onLight?.(null, null), []);
  // The flash, for the event horizon to catch (it reads it every frame). Hooks: before the early return below.
  // As the scene shows it (lib/weather.ts flashLook): dimmer far off, a bolt only for a ground strike, as the thunder
  // has it.
  const flash = lightning && lightning.brightness > 0 ? lightning : null;
  const flashSeen = flash ? flashLook(flash, { width: vw, horizon: geometry.horizon, k: vw > 650 ? 1 : vw / 638 }, decks.convection.base, sky.rain) : null;
  const bolt = flash && !planet.alarm ? flash : null;
  const flashSide = bolt && gate ? Math.max(-1, Math.min(1, (bolt.x * vw - gate.cx) / gate.size)) : 0;
  const flashBrightness = bolt && flashSeen ? Math.min(1, flashSeen.sky + 0.5 * (flashSeen.glow?.opacity ?? 0)) : 0;
  useEffect(() => publishFlash({ brightness: flashBrightness, side: flashSide }), [flashBrightness, flashSide]);
  useEffect(() => () => publishFlash({ brightness: 0, side: 0 }), []);
  // The gate's lights on what stands in front of it (lib/gateShine.ts): the characters, Earth's ramp.
  const lighting = useSyncExternalStore(onLighting, lightingNow);
  const gateShine = useMemo(() => shineOf(lights, planet.alarm ? 'sgc' : env.mount, shineKey, horizonGlow.map((v) => v * FLICKER_MAX) as Rgb01, gate?.raised, onWorld(lighting)), [lighting, lights, planet.alarm, env.mount, shineKey, horizonGlow, gate?.raised]);
  // And on all that is round it (lib/gateSpill.ts): the land, or the gate room.
  const [lightR, lightG, lightB] = planet.alarm ? [1, 1, 1] : [Math.round(look.light.r) / 255, Math.round(look.light.g) / 255, Math.round(look.light.b) / 255];
  const spill = useSpill(card && gate ? gate : null, planet.alarm ? 'sgc' : env.mount, gateShine, lights?.vortex ?? null, lightR!, lightG!, lightB!);
  if (planet.alarm)
    // Earth: no landscape, as in the live app; only the scene's canvas when the page's gate is drawn in it, and over
    // the gate the SGC's ramp (lib/sgcRamp.ts).
    return oneCanvas ? (
      <>
        <div className={frame ? 'planet-scene framed' : 'planet-scene'} style={{ width, height }} aria-hidden="true">
          <div ref={setCanvasHolder} className="scene-layer" />
          <SceneCanvas on compositor={compositor}>
            <GateRoom view={view} spill={spill} warned={warning > 0} flicker={flickerLevel} onLost={onGlLost} />
          </SceneCanvas>
        </div>
        {gate && (
          <div className={frame ? 'planet-scene planet-scene-front framed' : 'planet-scene planet-scene-front'} style={{ width, height }} aria-hidden="true" data-gl-z={3}>
            <SceneCanvas on compositor={compositor}>
              <SgcRamp gate={gate} view={view} shine={gateShine} spill={spill} flicker={flickerLevel} onLost={onGlLost} />
              <GateVortex gate={gate} footing="sgc" view={view} lights={lights} />
              {character && <CharacterLayer world={planet.seed} gate={gate} footing="sgc" view={view} through={character} vortex={lights?.vortex ?? null} light={null} air={null} sun={null} shine={gateShine} flicker={flickerLevel} onLost={onGlLost} />}
              <SgcWarning gate={gate} view={view} level={warning} shines={(gateShine?.horizon ?? null) !== null} onLost={onGlLost} />
            </SceneCanvas>
          </div>
        )}
      </>
    ) : null;

  const k = vw > 650 ? 1 : vw / 638;
  const horizon = geometry.horizon;
  // Projected onto the plane the view faces: a body's daily path is an ellipse (lib/skyProjection.ts).
  const place = (body: { altitude: number; across: number }) => skyPoint(body, vw, horizon);
  const sun = place(clock.sun);
  // The air's turbulence on every body beyond it, by its height and size (features/AirShimmer.tsx; the owner's
  // request: "a sky bound thing, so it can affect everything beyond the atmosphere").
  // How much the ground warms the air near it: by the warmth now, by day (the air over a hot desert shimmers, over
  // ice or at night hardly).
  const airHeat = Math.min(1, Math.max(0.15, (sky.temperature + 5) / 45)) * (1 - 0.7 * look.night);
  const airOf = (altitude: number, rPx: number): AirLook => airLook(altitude, env.atmosphere.pressure, sky.wind, (rPx / ((horizon * 0.95) / 2)) * (180 / Math.PI), airHeat);
  const giantAt = giant ? { ...place(giant), r: giant.size * k } : null;
  const giantSeeing: AirLook = giant && giantAt ? airOf(giant.altitude, giantAt.r) : { ratio: 1, shimmer: 0, sway: 0 };
  // (A new object each render is fine: the giant's canvas is drawn again only when its box or light change, and the
  // sway follows plain numbers.)
  const giantSeeingProp = { look: giantSeeing, seed: planet.seed + 7 };
  // The sky is a function of time: look 2 s ahead to know how soon it will have visibly changed.
  if (time === undefined) {
    const ahead = skyClock(env, planet.seed, now + LOOKAHEAD);
    const aheadSky = tweakWeather(weatherAt(env, planet.seed, now + LOOKAHEAD, weather), tweaks);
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
  // Set by hand (the viewer's puddle tool): those puddles, the ground as wet as they make it.
  const soil = realm
    ? { ...wetness, wet: 0, snow: 0, hail: 0, puddles: 0, flood: 0, blown: false }
    : water
      ? { ...wetness, puddles: water.puddles, flood: water.flood, blown: false, wet: Math.max(wetness.wet, Math.min(1, water.puddles * 0.8 + water.flood)) }
      : wetness;
  const pileDepth = snowDepth(soil.snow);
  const colors = slotColors(turned > 0 ? { ...geometry, palette } : geometry, look, soil.wet, soil.snow, {
    body: clock.sun,
    hidden: look.overcast.opacity + eclipsed,
    planet: system.planet.radiusKm,
    second: pairSun ? { body: pairSun, hidden: look.overcast.opacity + pairHidden } : null,
    all: allSun,
  }) as Record<string, string>;
  const paintedAt = performance.now();
  if (time !== undefined || colorsDue(shownColors.current?.vars ?? null, colors, paintedAt - (shownColors.current?.at ?? 0))) shownColors.current = { vars: colors, at: paintedAt };
  // Held back: come back soon enough to give them the latest.
  else if (time === undefined) wait.current = Math.min(wait.current, COLOR_EVERY + 20);
  const style = { width, height, ...shownColors.current!.vars } as CSSProperties;
  // The near ground (lib/terrain.ts groundEdge): the gate's light falls on it, snow settles on it.
  const front = geometry.ground;
  const moonOpacity = (alt: number) => (alt < -6 ? 0 : (0.45 + 0.55 * look.night) * (1 - look.overcast.opacity));
  // The moons that show, farthest first (lib/occlusion.ts), and what hides what.
  const moonDiscs = depthOrder(realm ? [] : clock.moons.map((m) => m.size))
    .map((i) => {
      const moon = clock.moons[i]!;
      return { moon, i, o: moonOpacity(moon.altitude), disc: { ...place(moon), r: 11 * moon.size * k } };
    })
    .filter((m) => m.o > 0);
  // Each sky body's layer only as big as it is drawn (lib/bounds.ts), within the scene: the sun's glare, the
  // giant with its rings, the moons.
  const scene: Box = { x: 0, y: 0, w: width, h: height };
  // A cave's shaft of daylight, where the sun puts it (none at night), as bright as the sun shows through the clouds
  // over the cave. Its patch on the floor beyond the gate's own ground (which is drawn over the cave's floor, in front).
  const beam = geometry.opening ? shaftBeam({ ...geometry.opening, floor: Math.min(geometry.opening.floor, (mount?.cut ?? Infinity) - 24) }, clock.sun, planet.seed, openLook.sun.opacity) : null;
  const beamBox = beam
    ? within(union([around(beam.top.x, beam.top.y, beam.hole.rx * 2.2, beam.hole.ry * 2.5), around(beam.foot.x, beam.foot.y, beam.foot.half * 1.9, beam.foot.half * 0.6), around((beam.top.x + beam.foot.x) / 2, (beam.top.y + beam.foot.y) / 2, Math.abs(beam.foot.x - beam.top.x) / 2 + beam.foot.half * 1.3, Math.abs(beam.foot.y - beam.top.y) / 2)])!, scene)
    : null;
  const sunR = look.sun.radius * k;
  // The disc's radius in the sky, degrees, as drawn by the horizon (lib/skyProjection.ts: there a radian of
  // altitude is 0.95 / 2 of the horizon's height).
  const sunDegrees = ((look.sun.radius * 1.08 * k) / ((horizon * 0.95) / 2)) * (180 / Math.PI);
  const sunRatio = sunFlattening(clock.sun.altitude, env.atmosphere.pressure, sunDegrees);
  const sunLow = sunShimmer(clock.sun.altitude, env.atmosphere.pressure, sky.wind, sunDegrees);
  const sunBox = within(around(sun.x, sun.y, sunR * 4 * bloomSpread + 2, sunR * 4 + 2), scene);
  const giantBox = giantAt ? within(around(giantAt.x, giantAt.y, giantAt.r * 2.8), scene) : null;
  const moonBox = within(union(moonDiscs.map((m) => around(m.disc.x, m.disc.y, m.disc.r + 2))) ?? { x: 0, y: 0, w: 0, h: 0 }, scene);
  // The system's other lights (shared sky.ts): a close pair's second sun (a disc and its glare, like the first, in its
  // own colour), a far companion and the bright planets (points, brighter with a glare; by day only the brilliant),
  // a quiet black hole far off (a thin ring of bent light round nothing, at night).
  const clearSky = 1 - look.overcast.opacity;
  const extraLights = (realm ? [] : heavens.others)
    .map((o) => {
      const at = place(o);
      const above = Math.min(1, Math.max(0, (o.altitude + 1) / 3));
      if (o.role === 'sun') {
        const r = sunRadiusOf(env, o.size) * k;
        return { o, ...at, r, disc: false, glow: r * sunGlare(r / (16 * k)).reach[0], opacity: above * clearSky, color: starRgb(o.temperature) };
      }
      // A planet of magnitude 2 faint, a Venus full; by day, only what is brighter than magnitude −9.
      const strength = Math.min(1, Math.max(0, (2.5 - o.magnitude) / 6));
      const byDay = Math.min(1, Math.max(0, (-9 - o.magnitude) / 6));
      const quietHole = o.kind === 'black hole' && !o.disc;
      const opacity = above * clearSky * (quietHole ? look.stars : Math.max(look.stars * (0.3 + 0.7 * strength), byDay));
      // A near neighbour shows its disc (as big as it looks, up to three Suns): lit on its sun's side, in its colour,
      // its air glowing round it (lib/limbAir.ts).
      const disc = o.role === 'planet' && o.size * 16 > 1.5;
      const r = (disc ? Math.min(48, o.size * 16) : 0.9 + 1.6 * strength + 2 * byDay) * k;
      return { o, ...at, r, disc, glow: (3 + 10 * strength + 20 * byDay) * k, opacity, color: o.role === 'planet' ? { r: 255, g: 246, b: 225 } : starRgb(o.temperature) };
    })
    .filter((l) => l.opacity > 0.02 && l.x > -60 && l.x < width + 60 && l.y > -60 && l.y < height + 60);
  const lightsBox = extraLights.length ? within(union(extraLights.map((l) => around(l.x, l.y, l.glow + 2)))!, scene) : null;
  // The sun of the odd stars: a black hole's disc round its shadow, a pulsar's point flickering.
  // A black hole's light comes from its whole disc, not a point: little glare in the eye, its shape left to be seen.
  const hole = heavens.sun.kind === 'black hole';
  // How its disc is tilted as seen from here, by the seed (degrees).
  const holeTilt = ((((planet.seed * 2654435761) >>> 0) / 2 ** 32) - 0.5) * 36;
  const pulsing = heavens.sun.kind === 'pulsar' || heavens.sun.kind === 'magnetar';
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
  const giantPart = (part: 'dark' | 'light', also?: ReactNode) => {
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
        <AirShimmer x={giantAt.x} y={giantAt.y} r={giantAt.r} look={giantSeeing} seed={planet.seed + 7}>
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
        {also}
        </AirShimmer>
      </g>
    );
  };
  // The giant's own air, lit by its sun (lib/limbAir.ts): a bright ring when the sun is behind it, a faint edge when
  // it is behind us, reddened where the light grazed through it, in its gases' and its haze's colours. Its sun lights
  // it whether ours is up or not; only the overcast hides it.
  const sunRgbNow = (() => {
    const m = (look.sun.core.match(/[\d.]+/g) ?? ['255', '255', '255']).map(Number);
    return { r: m[0] ?? 255, g: m[1] ?? 255, b: m[2] ?? 255 };
  })();
  // Its air's glow by where the sun is, behind the giant or not, as drawn near it (lib/limbAir.ts drawnLit: the sky's
  // drawing squeezes its height, so there the sun can be drawn behind the disc, the sky darkened by the eclipse, while
  // it is still beside it in true angles), seen from its moon as big as it looks (from near, no ring with the sun
  // behind it, only an arc by the sun as it goes behind and comes out).
  const giantGlow =
    giant && giantSun && giantLimb && giantAt
      ? limbGlow(giantLimb, drawnLit(giantAngularRadius(giant), Math.hypot(sun.x - giantAt.x, sun.y - giantAt.y) / giantAt.r, giantSun.lit), sunRgbNow, 1 - look.overcast.opacity, giantAngularRadius(giant))
      : null;
  // A near neighbour's disc (shared sky.ts: its phase, its air, its colour): its lit side towards its sun as drawn,
  // its air's glow round it when it is big enough to show one.
  const neighbourDisc = (l: (typeof extraLights)[number], i: number) => {
    const o = l.o;
    const toward = litToward(o, clock.sun, vw, geometry.horizon);
    const lit = o.lit ?? 1;
    const air = o.air && o.color ? bodyAir(o.air, o.color) : null;
    const glow = air && l.r >= 3 ? limbGlow(air, lit, sunRgbNow, clearSky) : null;
    return (
      <g key={i} opacity={l.opacity}>
        <circle cx={l.x} cy={l.y} r={Math.max(l.r * 1.6, l.glow * 0.5)} fill={`url(#${uid}-light-${i})`} opacity={0.35 + 0.65 * lit} />
        {lit > 0.005 && <path d={litShape(lit)} transform={`translate(${l.x} ${l.y}) rotate(${((toward * 180) / Math.PI).toFixed(2)}) scale(${l.r})`} fill={rgb(o.color ?? l.color)} />}
        {glow && <LimbGlowSvg x={l.x} y={l.y} r={l.r} glow={glow} toward={toward} id={`${uid}-neighbour-${i}`} />}
      </g>
    );
  };
  const giantGlowSvg = () => giantGlow && giantAt && giantLight && <LimbGlowSvg x={giantAt.x} y={giantAt.y} r={giantAt.r} glow={giantGlow} toward={giantLight.toward} id={`${uid}-giant-glow`} />;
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
  // With the graphics card (gl): the giant's light drawn there (lib/glGiant.ts), from the same numbers as the SVG
  // above; its dark side a plain dark disc of CSS, under the same air and the same moons.
  const giantGl: GiantLight | null =
    card && giant && giantAt && giantLight
      ? { giant, x: giantAt.x, y: giantAt.y, r: giantAt.r, lit: giantLight.lit, toward: giantLight.toward, opacity: 0.95 * (1 - look.overcast.opacity), air: giantMask, holes: moonDiscs.map((m) => m.disc).filter((d) => overlaps(giantAt, d)), glow: giantGlow, veil: giantLimb ? limbVeil(giantLimb) : null, aurora: Math.round(0.75 * look.night * (1 - look.overcast.opacity) * 50) / 50 }
      : null;

  // The land is lit (and the far hills veiled) by a colour matrix on each layer, applied before its clip
  // path: a multiply layer clipped on top left a bright seam along every edge, from antialiasing.
  const haze = look.veil ?? times(look.horizon, look.light);
  const veiled = look.aerial > 0.01;
  const landFilter = lightIsWhite && soil.wet < 0.01 ? undefined : `url(#${landId})`;
  const farFilter = lightIsWhite && !veiled ? undefined : `url(#${farId})`;
  // The same light, as a tint of each layer's own colours (lib/tint.ts): the filter stays only for a fill
  // whose colours can't be read. The matrices below are the filters' (lightMatrix, emitMatrix).
  const wetLight = { r: look.light.r * (1 - 0.3 * soil.wet), g: look.light.g * (1 - 0.3 * soil.wet), b: look.light.b * (1 - 0.3 * soil.wet) };
  // (With the low sun's sky shining off it: lib/atmosphere.ts `wash`.)
  const washedTint = (t: Tint): Tint => {
    const w = look.wash;
    return w ? { k: [t.k[0] * (1 - w.amount), t.k[1] * (1 - w.amount), t.k[2] * (1 - w.amount)], o: [t.o[0] * (1 - w.amount) + (w.color.r / 255) * w.amount, t.o[1] * (1 - w.amount) + (w.color.g / 255) * w.amount, t.o[2] * (1 - w.amount) + (w.color.b / 255) * w.amount] } : t;
  };
  const landTint = washedTint({ k: [wetLight.r / 255, wetLight.g / 255, wetLight.b / 255], o: [0, 0, 0] });
  const farVeil = veiled ? look.aerial : 0;
  const farTint = washedTint({
    k: [(look.light.r / 255) * (1 - farVeil), (look.light.g / 255) * (1 - farVeil), (look.light.b / 255) * (1 - farVeil)],
    o: [(haze.r / 255) * farVeil, (haze.g / 255) * farVeil, (haze.b / 255) * farVeil],
  });
  const lit = (fill: string, tint: Tint, filter: string | undefined): CSSProperties => {
    if (!filter) return { background: fill };
    const tinted = tintFill(fill, tint);
    return tinted ? { background: tinted } : { background: fill, filter };
  };
  // The gate's lights on the land: screen-blended glows, strongest at night.
  // Each light adds what it brings, times the colour of what it falls on: the ground (and the platform) is
  // drawn again, lit by that light only, masked by its falloff, and added (screen) on top.
  const shining = gate && lights && (lights.horizon || lights.chevrons.length > 0) ? lights : null;
  const fog = rgb(rain.fog.color);
  const frontTop = (horizon + laidFor * 0.53) / 2;
  // Fog thickest far away: over the far land, then the middle ground, then a veil before the gate.
  const fogLayer = (opacity: number, from: number, to: number) =>
    opacity > 0.01 && <div className="scene-layer" style={{ background: `linear-gradient(to bottom, transparent ${from}px, ${fog} ${to}px, ${fog} 100%)`, opacity }} />;
  const fogBank = (opacity: number) =>
    opacity > 0.01 && <Fall layer={{ color: fog, opacity, tile: FOG, size: [1600, height], duration: 140, move: [1600, 0], angle: 0 }} view={view} />;
  // With characters or a DHD in front of the gate, the near weather is a layer of its own, over them.
  const peopled = (!!character || hasDhd) && !!gate && oneCanvas && !!mount?.inFront;
  // The air on those who stand there.
  const nearAir: CharacterAir = { veil: rain.fog.mid > 0.02 ? { color: rain.fog.color, amount: Math.min(0.85, rain.fog.mid * 0.5) } : null, wash: look.wash ? { color: look.wash.color, amount: 0.6 * look.wash.amount } : null };
  const nearWeather = (
    <>
      {rain.fog.near > 0.01 && (
        <div className="scene-layer" style={{ background: `linear-gradient(to top, ${fog} 0, ${fog} 18%, transparent 75%)`, opacity: rain.fog.near }} />
      )}
      {rain.fog.near > 0.01 && <div className="scene-layer" style={{ background: fog, opacity: rain.fog.near * 0.45 }} />}
      {rain.near.map((l, i) => (
        <Fall key={i} layer={l} view={view} />
      ))}
      {flashSeen && <div className="scene-layer scene-flash" style={{ opacity: flashSeen.sky * 0.22 }} />}
    </>
  );
  // The event horizon's light flickers with its surface (drawn at the flicker's top, shown at its level); the
  // chevrons' is steady.
  const glowAtTop = horizonGlow.map((v) => v * FLICKER_MAX) as Rgb01;
  // The lit chevrons' halo in thick air, over the gate.
  const bloom = gate && shining && mount ? chevronBloom(gate, shining, veil, mount.cut) : null;
  const glowInAir = gate && shining ? horizonBloom(gate, shining, veil, horizonGlow, mount?.cut) : null;
  // (The graphics card lights all that is round the gate instead: lib/gateSpill.ts.)
  const emitters = !card && gate && shining && mount ? gateEmitters(gate, shining, mount.cut, exposure, glowAtTop) : [];
  // The flicker's steps: a colour level of the brightest pixel the flickering light reaches (on white ground,
  // at the flicker's top), its light on the ground or its glow in the air.
  const flickerPeak = Math.max(0, ...emitters.filter((e) => e.horizon).flatMap((e) => e.color), glowInAir ? 0.26 * (0.35 + 0.65 * look.night) : 0);
  castSteps.current = Math.min(200, Math.max(8, Math.ceil(255 * flickerPeak)));
  // Each in the box its light falls in (Emitter.box): the event horizon's flickers every frame, and the browser
  // draws again only that much of the screen, not all of it.
  const emitted = (e: Emitter, i: number, layers: React.ReactNode) => (
    <div key={i} ref={e.horizon ? cast : undefined} className="scene-cast scene-cast-box" style={{ left: e.box.x, top: e.box.y, width: e.box.w, height: e.box.h, ...(e.horizon ? { willChange: 'opacity' } : {}) }}>
      <div className="scene-layer" style={{ left: -e.box.x, top: -e.box.y, width, height, maskImage: e.mask, WebkitMaskImage: e.mask }}>
        {layers}
      </div>
    </div>
  );
  // How a light colours the ground it falls on: times the ground's colour. The event horizon's, half of it in its
  // own colour at the ground's brightness: else a warm ground (sand) under a blue light turned grey-teal, not the
  // blue of the surface it comes from (the owner's request: the light in the horizon's colour).
  const groundLum = luminance01(averageColor(land.front));
  const castTint = (e: Emitter): Tint =>
    e.horizon
      ? { k: e.color.map((c) => c * (1 - HORIZON_OWN)) as Tint['k'], o: e.color.map((c) => c * HORIZON_OWN * groundLum) as Tint['o'] }
      : { k: e.color, o: [0, 0, 0] };
  const litBy = (e: Emitter) => {
    const vars: Record<string, string> = {};
    for (const [slot, c] of Object.entries(palette)) vars[`--${slot}`] = rgb({ r: Math.min(255, c.r * e.color[0]), g: Math.min(255, c.g * e.color[1]), b: Math.min(255, c.b * e.color[2]) });
    for (const [slot, k] of [['cap', 1], ['capShade', 0.8]] as const) vars[`--${slot}`] = rgb({ r: Math.min(255, SNOW.r * k * e.color[0]), g: Math.min(255, SNOW.g * k * e.color[1]), b: Math.min(255, SNOW.b * k * e.color[2]) });
    return vars as CSSProperties;
  };
  const groundFill_ = land.front;
  // A beach looks out to sea: flat water from the horizon down, the sky's horizon colour reflected on it near the
  // horizon (water reflects more at grazing angles).
  const seaTop = geometry.sea ? (geometry.sea.y / height) * 100 : 0;
  const seaClip = `polygon(0% ${seaTop}%, 100% ${seaTop}%, 100% 100%, 0% 100%)`;
  // Wet ground reflects the sky a little, more towards the distance (a grazing view); puddles reflect it whole.
  const skyShine = mixRgb(times(look.horizon, look.light), look.cloud, Math.min(1, look.overcast.opacity + 0.25));
  // What a rain ring on a puddle reflects: the sky above it, a lightning flash, the gate's light where it falls.
  const ringLight = (x: number, y: number): Rgb => {
    const f = flashSeen ? flashSeen.sky : 0;
    const g = gate && shining && mount ? gateLightAt(gate, shining, mount.cut, exposure, x, y, horizonGlow) : [0, 0, 0];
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
      <div className="scene-layer" style={{ clipPath: clip, ...lit(groundFill_, landTint, landFilter) }} />
      {snowOn(clip)}
      {soil.wet > 0.02 && (
        <div className="scene-layer" style={{ clipPath: clip, background: `linear-gradient(to bottom, ${rgb(skyShine)} ${horizon}px, transparent 85%)`, opacity: 0.22 * soil.wet }} />
      )}
      {(soil.puddles > 0.01 || soil.flood > 0.01 || STANDING_WATER.includes(env.biome)) && soil.snow < 0.3 && mount && gate && (
        <Puddles
          site={mount.puddles}
          seed={planet.seed}
          biome={env.biome}
          view={view}
          s={gate.size}
          level={soil.puddles * (1 - soil.snow * 3)}
          flood={soil.flood * (1 - soil.snow * 3)}
          rain={water?.rain ?? sky.rain}
          sky={mixRgb(skyShine, times({ r: 52, g: 48, b: 40 }, look.light), 0.38)}
          ring={ringLight}
        />
      )}
    </>
  );

  // With the graphics card (docs/GL_PLAN.md phase 2): the ground and the weather drawn between the land's layers
  // (lib/glGround.ts), from the same numbers as the CSS and SVG above: one canvas behind the gate up to the particles;
  // one after a cave's shaft of light (the platform behind the gate's plane, and what lies between it and the eye);
  // one in front of the gate; its lights' glows in thick air, added as light over the gate.
  const ponds = (!realm && (soil.puddles > 0.01 || soil.flood > 0.01 || STANDING_WATER.includes(env.biome))) || !!mount?.puddles.standing;
  const waterLevel = (relief: PuddleField) => levelFor(relief, Math.round(puddleCover(relief, soil.puddles, soil.flood) * 1000) / 1000);
  // Whether a character's boot comes down in it.
  const pooled =
    ponds && mount && gate && !soil.blown
      ? (x: number, y: number) => {
          const relief = reliefOf(mount.puddles, planet.seed, env.biome, view, gate.size);
          return underWater(relief, waterLevel(relief), x, y);
        }
      : null;
  const glGround = card
    ? (() => {
        // (Each one's part: the day/night bench's switches.)
        const partOf = (q: Pass): GroundPart =>
          q.kind === 'drops' || q.kind === 'debris' ? 'drops' : q.kind === 'water' || q.kind === 'sea' || q.kind === 'mist' ? 'water' : q.kind === 'snow' || q.kind === 'hail' ? 'lying' : q.kind === 'fall' || q.kind === 'bolt' || (q.kind === 'fill' && !q.clip && !q.pools) ? 'weather' : 'ground';
        const passes = (list: (Pass | null | false | undefined)[]): SceneItem[] => list.filter((q): q is Pass => !!q).map((pass) => ({ kind: 'pass', pass, part: partOf(pass) }));
        const fall = (layer: FallLayer): Pass => ({ kind: 'fall', layer, view });
        const bank = (opacity: number): Pass | null => (opacity > 0.01 ? fall({ color: fog, opacity, tile: FOG, size: [1600, height], duration: 140, move: [1600, 0], angle: 0 }) : null);
        const flashFill = (k: number): Pass | null => (flashSeen && flashSeen.sky > 0.005 ? { kind: 'fill', paint: { color: '#eef2ff' }, opacity: flashSeen.sky * k, blend: 'screen' } : null);
        const landTintNow = landFilter ? landTint : null;
        // The water and the snow on the near ground, on its own relief (lib/groundCover.ts).
        const relief = mount && gate && (ponds || soil.snow > 0.01 || soil.hail > 0.01) ? reliefOf(mount.puddles, planet.seed, env.biome, view, gate.size) : null;
        const snowNow = snowIn(look.light);
        // (The wet ground round it takes some of the event horizon's light too.)
        const mud = times(averageColor(land.front), wetLight);
        const byGate = spill?.shine.horizon?.map((c) => 255 * 0.2 * c * luminance01(averageColor(land.front))) ?? [0, 0, 0];
        const mudLit = { r: Math.min(255, mud.r + byGate[0]!), g: Math.min(255, mud.g + byGate[1]!), b: Math.min(255, mud.b + byGate[2]!) };
        const waterOn = (clip: string): WaterLook | null => {
          if (!ponds || !relief || !mount || !gate) return null;
          const level = waterLevel(relief);
          return waterLook(relief, level, {
            clip,
            plane: planeOf(mount.puddles.edge, view),
            // The ground under the ring: a platform holds it up.
            line: mount.cut + (mount.puddles.keepOut ? (PLATFORM.height * 0.945 * gate.size) / RING_METRES : 0),
            ground: mudLit,
            sky: skyShine,
            snow: snowNow,
            rain: water ? rainRate({ ...sky, rain: water.rain, snow: 0, lightning: 0 }) : rainRate(sky) * (sky.rain / Math.max(0.01, sky.rain + sky.snow)),
            wind: breezeMean,
            across: breezeAcross,
            // (An ice cave's meltwater is kept warm.)
            ice: realm ? 0 : soil.ice,
            // A hurricane's gusts blow the puddles away, as a mist; they stand again once it has calmed.
            flood: soil.flood,
            mist: sprayIn(look.light),
            tears: !realm && tearsWater(sky),
            settles: !!realm || letsWaterStand(sky),
            blown: !realm && soil.blown,
            seed: planet.seed,
          });
        };
        const pond = mount ? waterOn(mount.ground) : null;
        const pondMist = (): SceneItem[] => passes([pond && { kind: 'mist', water: pond }]);
        const soilNow = (clip: string, behind = false): Pass | null => {
          const made = mount && soilLook(mount.soils, { clip, plane: behind ? { top: horizon, depth: height - horizon, middle: view.width / 2 } : planeOf(mount.puddles.edge, view), seed: planet.seed, colorOf: (slot) => rgbOf(shown[`--${slot}`]) });
          return made && { kind: 'soil', ...made };
        };
        // A beach's sea (lib/sea.ts): the sky as it is drawn mirrored in it, the suns' and the moons' paths on it.
        const seaNow = (): Pass | null => {
          if (!geometry.sea || !ocean) return null;
          const top = look.stops[0] ? rgbOf(look.stops[0].color) : look.horizon;
          const sunny = (1 - eclipsed) * (1 - look.overcast.opacity);
          const second = extraLights.find((l) => l.o.role === 'sun');
          // (The moons' only once the sun is down, or hidden by the giant.)
          const dark = Math.max(1 - allSun.shows, Math.min(1, Math.max(0, -allSun.altitude / 6)));
          const lamps: SeaLamp[] = [
            { x: sun.x, altitude: clock.sun.altitude, strength: (look.sun.opacity * sunny) ** 2 * look.sun.reach, color: rgbOf(look.sun.color), radius: sunR },
            ...(second ? [{ x: second.x, altitude: second.o.altitude, strength: second.opacity * (1 - pairHidden), color: second.color, radius: second.r }] : []),
            ...moonDiscs.map((m) => ({ x: m.disc.x, altitude: m.moon.altitude, strength: dark * look.night ** 2 * m.o * Math.min(1, 0.2 + m.moon.illumination), color: { r: 176, g: 184, b: 198 }, radius: m.disc.r })),
          ];
          const ashore = (c: Rgb): Rgb => (landTintNow ? { r: c.r * landTintNow.k[0] + 255 * landTintNow.o[0], g: c.g * landTintNow.k[1] + 255 * landTintNow.o[1], b: c.b * landTintNow.k[2] + 255 * landTintNow.o[2] } : c);
          const made = seaLook(
            ocean,
            { horizon: geometry.sea.y, middle: view.width / 2, width: view.width, focal: LAND_FOCAL * k, k, coast: geometry.sea.coast, land: geometry.sea.land },
            { sea: averageColor(land.mid), sand: ashore(averageColor(land.front)) },
            { light: look.light, top: mixRgb(top, rgbOf(look.overcast.color), look.overcast.opacity), low: times(look.horizon, look.light), white: snowNow, altitude: allSun.altitude },
            { wind: breezeMean, across: breezeAcross, temperature: sky.temperature, rain: rainRate(sky), haze: veiled ? look.aerial : 0, fog: rain.fog.color, veil: 1 - (1 - rain.fog.far) * (1 - rainVeil(sky, 0.2, 12)), flash: flashSeen ? 0.45 * flashSeen.sky : 0 },
            lamps,
          );
          return { kind: 'sea', ...made };
        };
        const snowNowOn = (clip: string, field: PuddleField | null): Pass | null => {
          const made = snowLook(soil.snow, {
            field,
            clip,
            plane: mount && field ? planeOf(mount.puddles.edge, view) : { top: horizon, depth: height - horizon, middle: view.width / 2 },
            seed: planet.seed,
            snow: snowNow,
            sky: look.horizon,
            sun: allSun,
            sunShows: look.sun.shows * allSun.shows * (1 - look.overcast.opacity),
          });
          return made && { kind: 'snow', ...made };
        };
        // The hailstones lying on it, until they have melted.
        const hailOn = (clip: string, field: PuddleField | null): Pass | null => {
          const made = hailLook(soil.hail, { field, clip, plane: mount && field ? planeOf(mount.puddles.edge, view) : { top: horizon, depth: height - horizon, middle: view.width / 2 }, seed: planet.seed, snow: snowNow, power: sky.power });
          return made && { kind: 'hail', ...made };
        };
        // The gate's light on the ground, and on the snow that lies on it (as much of it as it covers).
        const snowy = soil.snow > 0.02 ? Math.min(1, soil.snow * 1.8) : 0;
        const spillsOn = (clip: string, on: SpillOn): Pass[] =>
          spill ? [{ kind: 'spill', paint: { css: groundFill_ }, clip, opacity: 1 - snowy, on }, ...(snowy > 0 ? [{ kind: 'spill' as const, paint: { color: rgb(SNOW) }, clip, opacity: snowy, on }] : [])] : [];
        const snowLitOn = (clip: string): Pass[] => (snowy > 0 ? spillsOn(clip, { on: 'ground', near: 11, far: 0 }) : []);
        const groundAt = (clip: string): SceneItem[] => [
          ...passes([groundFill(clip, groundFill_, landTintNow), soilNow(clip)]),
          ...passes(soil.snow > 0.02 ? [] : spillsOn(clip, { on: 'ground', near: 11, far: 0 })),
          ...(mountLayers && mount!.flat.length > 0 ? [{ kind: 'land', layers: mountLayers.flat, spill: { on: 'ground', near: 11, far: 0 } } satisfies SceneItem] : []),
          ...passes([
            soil.wet > 0.02 && { kind: 'fill', paint: { css: `linear-gradient(to bottom, ${rgb(skyShine)} ${horizon}px, transparent 85%)` }, opacity: 0.22 * soil.wet, clip },
            // (Open water takes the snow and the hail that fall in it; on ice they lie.)
            ...(soil.ice > 0.5
              ? [pond && { kind: 'water' as const, ...pond }, hailOn(clip, relief), snowNowOn(clip, relief), ...snowLitOn(clip)]
              : [hailOn(clip, relief), snowNowOn(clip, relief), ...snowLitOn(clip), pond && { kind: 'water' as const, ...pond }]),
          ]),
        ];
        const drops = realm ? { far: [], near: [], ground: [] } : dropsOf(sky, { light: look.light, gravity: system.planet.gravity, density: airDensity, wind: breezeMean * breezeAcross, ground: mount?.cut ?? frontTop, horizon });
        const dropPass = (d: DropsLook): Pass => ({ kind: 'drops', view, ...d });
        // What a violent world's storm tears loose (lib/debris.ts): past any ordinary gale only.
        const loose = realm ? 0 : Math.min(1, Math.max(0, (breezeMean - 24) / 14));
        const torn = loose > 0.02 ? landCover(env, planet.seed) : null;
        const inLight = ({ r, g, b }: Rgb): Rgb => ({ r: (r * look.light.r) / 255, g: (g * look.light.g) / 255, b: (b * look.light.b) / 255 });
        const debris: Pass | null = torn && { kind: 'debris', view, kinds: debrisOf(env.biome, torn.cover), plant: inLight(env.biome === 'beach' ? { r: 56, g: 98, b: 50 } : torn.forest), dry: inLight({ r: 128, g: 104, b: 66 }), stone: inLight(torn.cover === 'snow' ? torn.snow : torn.rock), amount: Math.round(loose * 20) / 20, way: breezeAcross < 0 ? -1 : 1, ground: mount?.cut ?? frontTop, horizon };
        // How much of what lies beyond a distance the rain or the snow hides on its way to the next (lib/drops.ts).
        const wetVeil = (from: number, to: number): SceneItem[] => passes([realm ? null : fogVeil(fog, rainVeil(sky, from, to), horizon * 0.12, horizon * 0.75, height)]);
        const nearWeatherItems = passes([
          rain.fog.near > 0.01 && { kind: 'fill', paint: { css: `linear-gradient(to top, ${fog} 0, ${fog} 18%, transparent 75%)` }, opacity: rain.fog.near },
          rain.fog.near > 0.01 && { kind: 'fill', paint: { color: fog }, opacity: rain.fog.near * 0.45 },
          ...rain.near.filter((l) => !l.drops).map(fall),
          ...drops.near.map(dropPass),
          debris,
          flashFill(0.22),
        ]);
        // Smoke and steam over the land (lib/plumes.ts), in the light and the wind of the moment.
        const shown = shownColors.current!.vars;
        const rgbOf = (css: string | undefined): Rgb => {
          const [r, g, b] = parseColor(css ?? '#888');
          return { r: r * 255, g: g * 255, b: b * 255 };
        };
        const plumeScene: PlumeScene = {
          weather: sky,
          wind: decks.low.wind,
          vw,
          across: ACROSS,
          sun: [allSun.across, Math.sin(allSun.altitude * (Math.PI / 180)), allSun.ahead],
          sunShows: look.sun.shows * allSun.shows,
          night: look.night,
          cloud: { lit: rgbOf(shown['--cloud-lit']), body: rgbOf(shown['--cloud']), shade: rgbOf(shown['--cloud-shade']) },
          light: look.light,
          haze,
          aerial: look.aerial,
          air: geometry.ranges.map((r) => r.air),
          lava: rgbOf(shown['--lava']),
        };
        const humidity = humidityAt(env, sky.temperature, seasonalTemperature(env, planet.seed, now));
        const among = tweakAmong(amongOf(sky, env, decks, humidity, { hour: clock.hour, altitude: clock.sun.altitude }), tweaks);
        const amongScene: AmongScene = {
          seed: planet.seed,
          width: Math.min(width, vw),
          horizon,
          focal: LAND_FOCAL * k,
          decks,
          sun: plumeScene.sun,
          sunShows: plumeScene.sunShows,
          cloud: plumeScene.cloud,
          sunset: rgbOf(look.sun.cast),
          dusk: sunsetOn(decks.low.height, allSun.altitude, system.planet.radiusKm) * look.sun.shows,
          fog: rain.fog.color,
          haze,
          aerial: look.aerial,
          humidity,
          temperature: sky.temperature,
        };
        const hung = amongLooks(among, gaps, amongScene);
        const plumeItems = (sources: PlumeSource[]): SceneItem[] =>
          sources.flatMap((source): SceneItem[] => {
            const made = plumeOf(source, plumeScene);
            return made ? [{ kind: 'pass', pass: { kind: 'plume', ...made }, part: 'plumes' }] : [];
          });
        const springItems = (springs: SceneGeometry['springs']): SceneItem[] =>
          springs.map((s): SceneItem => ({ kind: 'pass', pass: { kind: 'spring', ...springLook(s.site, s.life, landTintNow ? wetLight : look.light, skyShine) }, part: 'near' }));
        // The platform and what lies round it, its hot springs between its parts.
        const mountItems = (): SceneItem[] => (mountLayers?.parts ?? []).flatMap((p): SceneItem[] => [...(p.layers[0]!.shapes.length > 0 ? [{ kind: 'land', layers: p.layers, spill: STANDING } satisfies SceneItem] : []), ...springItems(p.springs)]);
        // What hangs among the ranges (lib/among.ts): the clouds' shadows on each, then after its smoke the cloud, the
        // showers and the fog in front of it.
        const hanging = (looks: (AmongLook | null)[]): SceneItem[] => looks.flatMap((a): SceneItem[] => (a ? [{ kind: 'pass', pass: { kind: 'among', ...a }, part: 'among' }] : []));
        // A layer of land; while a season turns, its part of the scene it leaves and of the one it comes to, laid as one,
        // each its share (their ranges are the same all year, so are their parts).
        let fades = 0;
        const landOf = (p: LandPart, next: LandPart | undefined, part: 'far' | 'hills' | 'near'): SceneItem[] => {
          if (!next || turned <= 0) return p.layers[0]!.shapes.length > 0 ? [{ kind: 'land', layers: p.layers, part, ...SPILLED[part] }] : [];
          const cast: Cast = { id: -1 - fades++, fade: true };
          return ([[p, 1 - turned], [next, turned]] as const).flatMap(([q, weight]): SceneItem[] => (q.layers[0]!.shapes.length > 0 ? [{ kind: 'land', layers: q.layers, part, cast, weight, ...SPILLED[part] }] : []));
        };
        const landWithPlumes = (layer: 'far' | 'hills' | 'details', part: 'far' | 'hills' | 'near'): SceneItem[] =>
          (glLayersFrom[layer].length === glLayersTo[layer].length ? glLayersFrom : glLayers)[layer].flatMap((p, n, all): SceneItem[] => {
            const here = p.range === null ? [] : (hung[p.range] ?? []);
            return [
              ...landOf(p, all === glLayersFrom[layer] ? glLayersTo[layer][n] : undefined, part),
              ...hanging(here.filter((a) => a.form === 'shade')),
              ...springItems(p.springs),
              ...plumeItems(p.plumes),
              ...hanging(here.filter((a) => a.form !== 'shade')),
              ...(p.range !== null && gaps[p.range] ? wetVeil(gaps[p.range]!.next, gaps[p.range]!.distance) : []),
            ];
          });
        const back: SceneItem[] = [
          ...passes([
            flashFill(0.45),
            flash && flashSeen?.glow && { kind: 'fill', paint: { radial: { x: flashSeen.glow.x, y: flashSeen.glow.y, r: flashSeen.glow.r, stops: FLASH_GLOW } }, opacity: flashSeen.glow.opacity * 0.5, blend: 'screen' },
            flash && flashSeen?.bolt && { kind: 'bolt', segments: segmentsOf(boltPath(flash.x * vw, flashSeen.bolt.top, flashSeen.bolt.bottom, flash.id, flashSeen.bolt.scale)), width: flashSeen.bolt.width, opacity: flashSeen.bolt.opacity },
          ]),
          ...landWithPlumes('far', 'far'),
          ...(gaps.length === 0 && !realm ? hanging([openCurtain(among, amongScene)]) : []),
          // (What is under the sea until its shader is ready: a little below its horizon, or it would show along it.)
          ...(geometry.sea ? passes([{ kind: 'fill', paint: { css: land.mid }, tint: farFilter ? farTint : null, opacity: 1, clip: `polygon(0% ${seaTop + 0.4}%, 100% ${seaTop + 0.4}%, 100% 100%, 0% 100%)` }]) : []),
          ...(gaps.length === 0 ? wetVeil(0.2, 12) : []),
          ...passes([fogVeil(fog, rain.fog.far, horizon * 0.35, horizon + 10, height), bank(rain.fog.far * 0.5)]),
          ...(geometry.sea ? [] : landWithPlumes('hills', 'hills')),
          ...passes([groundFill(front, groundFill_, landTintNow), soilNow(front, true), hailOn(front, null), snowNowOn(front, null), ...spillsOn(front, { on: 'ground', near: -0.3, far: -60 })]),
          // (Its waves run up the sand; the rocks in its shallows over it.)
          ...(geometry.sea ? [...passes([seaNow()]), ...landWithPlumes('hills', 'hills')] : []),
          ...landWithPlumes('details', 'near'),
          { kind: 'land', layers: glLayers.glow, part: 'near' },
          { kind: 'particles', particles: geometry.particles, fall: vh + 60, part: 'particles' },
        ];
        const middle: SceneItem[] = [
          ...passes([
            fogVeil(fog, rain.fog.mid, horizon * 0.6, frontTop, height),
            // (What a gale drives fills the air to the sky, unlike a fog.)
            rain.fog.blown > 0.01 && { kind: 'fill', paint: { color: fog }, opacity: 0.6 * rain.fog.blown },
            ...rain.far.filter((l) => !l.drops).map(fall),
            ...drops.far.map(dropPass),
          ]),
          ...(mount && mountLayers && mount.behind.length > 0 ? [{ kind: 'land', layers: mountLayers.behind, spill: SPILLED.near!.spill } satisfies SceneItem] : []),
          ...passes([bank(rain.fog.mid * 0.6)]),
          ...(mount && mountLayers && !mount.inFront ? [...groundAt(mount.ground), ...passes(drops.ground.map(dropPass)), ...mountItems(), ...pondMist(), ...plumeItems(mount.plumes)] : []),
          ...(!mount?.inFront ? nearWeatherItems : []),
        ];
        const inFront: SceneItem[] =
          mount && mountLayers && mount.inFront
            ? [
                ...groundAt(mount.ground),
                ...passes(drops.ground.map(dropPass)),
                ...mountItems(),
                // What a hurricane blows off the puddles; the steam from the vents round it (lib/plumes.ts): over the
                // ground and the platform in its light.
                ...pondMist(),
                ...plumeItems(mount.plumes),
                ...(peopled ? [] : nearWeatherItems),
              ]
            : [];
        // The glows of the gate's lights in thick air, drawn by hand: in the one canvas the bloom gives them instead
        // (lib/glBloom.ts, from the lit chevrons and the event horizon themselves).
        const glows: SceneItem[] = oneCanvas ? [] : passes([
          glowInAir && { kind: 'fill', paint: { radial: glowInAir.circle }, opacity: 0.35 + 0.65 * look.night, rect: glowInAir.box, flicker: true, blend: 'screen' },
          bloom && {
            kind: 'bloom',
            d: bloom.d,
            near: bloom.near,
            far: bloom.far,
            alpha: bloom.alpha,
            color: [255 / 255, 140 / 255, 45 / 255, 1],
            opacity: 0.35 + 0.65 * look.night,
            box: { x: bloom.box.x, y: bloom.box.y, w: bloom.box.width, h: bloom.box.height },
          },
        ]);
        return { back, middle, inFront, glows, over: peopled ? nearWeatherItems : [] };
      })()
    : null;

  // With the graphics card: the sky and its bodies on one canvas (lib/glSky.ts, docs/GL_PLAN.md), from the same
  // numbers as the CSS and SVG below draw them with.
  const skyFrame: SkyFrame | null = card
    ? (() => {
        const white = { r: 255, g: 255, b: 255 };
        const aureoleOf = (glow: { inner: string; outer: string }, x: number, y: number, altitude: number) => ({
          x,
          y,
          rx: 620 * k * sunSpread(altitude),
          ry: 620 * k,
          stops: aureoleStops(glow).map((st) => ({ at: st.t, color: [st.r / 255, st.g / 255, st.b / 255, st.a] as [number, number, number, number] })),
        });
        const glare = sunGlare(look.sun.radius / 16);
        const face = sunIn(look.horizon, glare.blend, { core: rgbaOf(look.sun.core) ?? [1, 1, 1, 1], corona: rgbaOf(look.sun.corona) ?? [1, 1, 1, 1], bloom: rgbaOf(look.sun.bloom) ?? [1, 1, 1, 1] });
        const smear: [number, number] = sunLow > 0.005 ? [sunR * 1.08 * SHIMMER.blurX * sunLow, sunR * 1.08 * SHIMMER.blurY * sunLow] : [0, 0];
        const lights: SkyLight[] = extraLights.map((l, i) => {
          if (l.o.kind === 'black hole' && !l.o.disc) return { kind: 'ring', x: l.x, y: l.y, r: 3 * k, width: 0.8 * k, color: rgba01({ r: 235, g: 240, b: 255 }), opacity: l.opacity };
          const seeing = { look: airOf(l.o.altitude, l.r), seed: planet.seed + 53 * (i + 1), r: l.r };
          // A close pair's second sun: its disc hidden where the first is in front of it, its glare dimmed as the
          // first's is by what covers it.
          if (!l.disc && l.o.role === 'sun')
            return { kind: 'point', x: l.x, y: l.y, r: l.r, glow: l.glow, halo: rgba01(l.color, Math.sqrt(1 - 0.98 * pairHidden)), color: rgba01(mixRgb(l.color, white, 0.6)), opacity: l.opacity, seeing, cover: pairCover.pair };
          if (!l.disc) return { kind: 'point', x: l.x, y: l.y, r: l.r, glow: l.glow, halo: rgba01(l.color), color: rgba01(mixRgb(l.color, white, 0.6)), opacity: l.opacity, seeing };
          const lit = l.o.lit ?? 1;
          const air = l.o.air && l.o.color ? bodyAir(l.o.air, l.o.color) : null;
          return {
            kind: 'disc',
            x: l.x,
            y: l.y,
            r: l.r,
            halo: Math.max(l.r * 1.6, l.glow * 0.5),
            haloOpacity: 0.35 + 0.65 * lit,
            haloColor: rgba01(l.color),
            color: rgba01(l.o.color ?? l.color),
            lit,
            toward: litToward(l.o, clock.sun, vw, horizon),
            glow: air && l.r >= 3 ? limbGlow(air, lit, sunRgbNow, clearSky) : null,
            opacity: l.opacity,
            seeing,
            bands: skyBands(l.o.air, l.r, [...l.o.id].reduce((h, ch) => Math.imul(h, 31) + ch.charCodeAt(0), planet.seed)),
          };
        });
        const dark = 0.92 * look.night * (1 - look.overcast.opacity);
        return {
          box: { x: 0, y: 0, w: Math.min(width, vw), h: Math.min(height, vh) },
          painted: env.sky === 'painted' && !realm ? linearGradientOf(planet.colors.sky, width, height) : null,
          sky: { stops: look.stops.map((st) => ({ at: (st.at / 100) * horizon, color: rgbaOf(st.color) ?? [0, 0, 0, 1] })), opacity: look.computedOpacity },
          aureoles: [aureoleOf(look.glow, sun.x, glowY, clock.sun.altitude), ...(look.glow2 && pairSun ? [aureoleOf(look.glow2, place(pairSun).x, place(pairSun).y, pairSun.altitude)] : [])],
          holes: [...(giantAt ? [giantAt] : []), ...moonDiscs.map((m) => m.disc)],
          stars:
            look.stars > 0.01
              ? {
                  dim: geometry.stars.dim,
                  bright: geometry.stars.bright,
                  pole: geometry.stars.pole,
                  k,
                  opacity: look.stars,
                  angle: clock.starRotation,
                  turn: starTurn(env.day.latitude),
                  dayMs: env.day.minutes * 60_000,
                  reach: farthest(geometry.stars.pole, vw, vh),
                  still: time !== undefined,
                }
              : null,
          lights,
          sun:
            look.sun.opacity > 0.01
              ? {
                  x: sun.x,
                  y: sun.y,
                  radius: sunR,
                  spread: bloomSpread,
                  ratio: sunRatio,
                  bloom: withAlpha(face.bloom, (1 - SHIMMER.glareWide * sunLow) * (hole ? 0.25 : 1)),
                  corona: withAlpha(face.corona, (1 - SHIMMER.glareClose * sunLow) * (hole ? 0.2 : 1)),
                  reach: glare.reach,
                  light: glare.light,
                  pulse: pulsing ? Math.min(3, Math.max(0.4, heavens.sun.spin ?? 1)) : null,
                  cover: pairCover.sun,
                  disc: hole
                    ? null
                    : { r: sunR * 1.08, ratio: sunRatio, shimmer: sunLow, grain: sunGrain(sunDegrees), seed: planet.seed, horizon, core: face.core, limb: face.limb, rim: 0.86 + SHIMMER.rim * sunLow, smear, opacity: look.sun.opacity },
                  hole: hole
                    ? { r: sunR, color: sunRgbNow, tilt: holeTilt, opacity: look.sun.opacity, seed: planet.seed, view: heavens.sun.view ?? 'edge', smear, seeing: { look: { ratio: sunRatio, shimmer: sunLow, sway: MAX_SWAY * sunLow * airHeat }, seed: planet.seed, r: sunR } }
                    : null,
                }
              : null,
          giantDark: giantAt && dark > 0.01 ? { x: giantAt.x, y: giantAt.y, r: giantAt.r, opacity: dark, air: giantMask, holes: moonDiscs.map((m) => m.disc), seeing: { look: giantSeeing, seed: planet.seed + 7, r: giantAt.r } } : null,
          water: realm === 'undersea' ? { sunX: sun.x, day: waterRays(openLook, env, planet.seed), floor: horizon } : null,
          cave: geometry.opening ? { opening: geometry.opening, stops: openLook.stops.map((st) => ({ at: (st.at / 100) * horizon, color: rgbaOf(st.color) ?? [0, 0, 0, 1] })) } : null,
          moons: moonDiscs.map(({ moon, disc, i, o }, n) => ({
            x: disc.x,
            y: disc.y,
            r: disc.r,
            lit: moon.illumination,
            toward: litToward(moon, clock.sun, vw, horizon),
            tint: rgba01(mixRgb({ r: 222, g: 220, b: 214 }, { r: 222, g: 190, b: 140 }, moon.tint)),
            opacity: o,
            holes: moonDiscs.slice(n + 1).map((m) => m.disc),
            seeing: { look: airOf(moon.altitude, disc.r), seed: planet.seed + 31 * (i + 1), r: disc.r },
          })),
        };
      })()
    : null;

  return (
    <>
    <div className={frame ? 'planet-scene framed' : 'planet-scene'} style={style} aria-hidden="true">
      {card && <div ref={setCanvasHolder} className="scene-layer" />}
      <SceneCanvas on={card} compositor={compositor}>
      {/* In a cave, the sky seen through its opening is its light (the bloom). */}
      {skyFrame && <GlSky frame={skyFrame} onLost={onGlLost} emits={realm === 'cavern' ? CAVE_SKY_BLOOM : 0} />}
      {!card && (
      <>
      {env.sky === 'painted' && !realm && <div className="scene-layer" style={{ background: planet.colors.sky }} />}
      <div className="scene-layer" style={{ background: `linear-gradient(to bottom, ${skyStops})`, opacity: look.computedOpacity }} />
      {/* A cave's opening: the open sky through it (its ragged edge the vault's, drawn over it). */}
      {geometry.opening && (
        <div
          className="scene-layer"
          style={{
            left: geometry.opening.x - geometry.opening.rx * 1.2,
            top: geometry.opening.y - geometry.opening.ry * 1.2,
            width: geometry.opening.rx * 2.4,
            height: geometry.opening.ry * 2.4,
            borderRadius: '50%',
            background: `linear-gradient(to bottom, ${openLook.stops.map((st) => st.color).join(', ')})`,
          }}
        />
      )}
      <div
        className="scene-layer"
        style={{
          background: aureole(look.glow, sun.x, glowY, 620 * k, clock.sun.altitude),
        }}
      />
      {look.glow2 && pairSun && (
        <div className="scene-layer" style={{ background: aureole(look.glow2, place(pairSun).x, place(pairSun).y, 620 * k, pairSun.altitude) }} />
      )}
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
              reach={farthest(geometry.stars.pole, vw, vh)}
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
      {lightsBox && (
        <BoxedSvg box={lightsBox} className="scene-layer scene-lights" style={{ mixBlendMode: 'screen' }}>
          <defs>
            {extraLights.map((l, i) => (
              <radialGradient key={i} id={`${uid}-light-${i}`}>
                <stop offset="0" stopColor={rgb(l.color)} stopOpacity={0.6} />
                <stop offset="1" stopColor={rgb(l.color)} stopOpacity={0} />
              </radialGradient>
            ))}
            {/* All of them are farther than the gas giant and the moons: hidden behind their discs, day or night. */}
            {occlude('lights', { x: lightsBox.x + lightsBox.w / 2, y: lightsBox.y + lightsBox.h / 2, r: Math.hypot(lightsBox.w, lightsBox.h) / 2 + 1 }, [...(giantAt ? [giantAt] : []), ...moonDiscs.map((m) => m.disc)])}
          </defs>
          <g clipPath={clipOf('lights')}>
          {extraLights.map((l, i) =>
            l.o.kind === 'black hole' && !l.o.disc ? (
              <circle key={i} cx={l.x} cy={l.y} r={3 * k} fill="none" stroke="rgb(235, 240, 255)" strokeWidth={0.8 * k} opacity={l.opacity} />
            ) : (
              <AirShimmer key={i} x={l.x} y={l.y} r={l.r} look={airOf(l.o.altitude, l.r)} seed={planet.seed + 53 * (i + 1)}>
                {l.disc ? (
                  neighbourDisc(l, i)
                ) : (
                  <g opacity={l.opacity}>
                    <circle cx={l.x} cy={l.y} r={l.glow} fill={`url(#${uid}-light-${i})`} />
                    <circle cx={l.x} cy={l.y} r={l.r} fill={rgb(mixRgb(l.color, { r: 255, g: 255, b: 255 }, 0.6))} />
                  </g>
                )}
              </AirShimmer>
            ),
          )}
          </g>
        </BoxedSvg>
      )}
      {/* The sun is light: its layer is added to the sky's (screen), so its glare can only brighten what is behind
          it, never leave a darker ring round it where the sky is already bright. */}
      {look.sun.opacity > 0.01 && sunBox && (
        <BoxedSvg
          box={sunBox}
          className={pulsing ? 'scene-layer scene-sun scene-sun-pulse' : 'scene-layer scene-sun'}
          style={{ mixBlendMode: 'screen', ...(pulsing ? { animationDuration: `${Math.min(3, Math.max(0.4, heavens.sun.spin ?? 1)).toFixed(2)}s` } : {}) }}
        >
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
                <stop offset={0.86 + SHIMMER.rim * sunLow} stopColor={look.sun.core} />
                <stop offset="1" stopColor={look.sun.core} stopOpacity={0} />
              </radialGradient>
              {/* Low, the turbulent air smears its outline a little, more up and down than across. */}
              {sunLow > 0.005 && (
                <filter id={`${bloomId}-smear`} x="-20%" y="-25%" width="140%" height="150%">
                  <feGaussianBlur stdDeviation={`${(sunR * 1.08 * SHIMMER.blurX * sunLow).toFixed(2)} ${(sunR * 1.08 * SHIMMER.blurY * sunLow).toFixed(2)}`} />
                </filter>
              )}
            </defs>
            {/* A gas giant or a moon in front of the sun hides it (an eclipse), its night side included. */}
            {occlude('sun', { x: sun.x, y: sun.y, r: look.sun.radius * 4 * k * bloomSpread }, [...(giantAt ? [giantAt] : []), ...moonDiscs.map((m) => m.disc)])}
            <g clipPath={clipOf('sun')}>
              {/* Low over the horizon the long path through the air takes most of the glare: the disc shows crisp,
                  its rippled edge with it (lib/sunShimmer.ts), as in a photograph of a sunset. */}
              <ellipse cx={sun.x} cy={sun.y} rx={look.sun.radius * 4 * k * bloomSpread} ry={look.sun.radius * 4 * k} fill={`url(#${bloomId})`} opacity={(1 - SHIMMER.glareWide * sunLow) * (hole ? 0.25 : 1)} />
              <ellipse cx={sun.x} cy={sun.y} rx={look.sun.radius * 2.4 * k} ry={look.sun.radius * 2.4 * k * sunRatio} fill={`url(#${bloomId}-corona)`} opacity={(1 - SHIMMER.glareClose * sunLow) * (hole ? 0.2 : 1)} />
{hole ? (
                // A black hole lit by its disc (features/BlackHole.tsx): light only, its shadow the sky's own.
                <AirShimmer x={sun.x} y={sun.y} r={sunR} look={{ ratio: sunRatio, shimmer: sunLow, sway: MAX_SWAY * sunLow * airHeat }} seed={planet.seed} filter={sunLow > 0.005 ? `url(#${bloomId}-smear)` : undefined}>
                  <BlackHoleSun x={sun.x} y={sun.y} r={sunR} color={sunRgbNow} tilt={holeTilt} opacity={look.sun.opacity} id={`${bloomId}-hole`} seed={planet.seed} view={heavens.sun.view ?? 'edge'} />
                </AirShimmer>
              ) : (
                            <SunDisc
                  x={sun.x}
                  y={sun.y}
                  r={look.sun.radius * 1.08 * k}
                  ratio={sunRatio}
                  shimmer={sunLow}
                  grain={sunGrain(sunDegrees)}
                  seed={planet.seed}
                  horizon={horizon}
                  fill={`url(#${bloomId}-disc)`}
                  filter={sunLow > 0.005 ? `url(#${bloomId}-smear)` : undefined}
                  opacity={look.sun.opacity}
                />
              )}
            </g>
        </BoxedSvg>
      )}
      </>
      )}
      {/* The gas giant: its dark side over the sky, then its light added to the sky's (screen): by day the
          bright sky washes it out, at night it shows whole. */}
      {giantBox && giantGl && <GlGiant box={giantBox} light={giantGl} onLost={onGlLost} seeing={giantSeeingProp} />}
      {giantBox && !card && (
        <BoxedSvg box={giantBox} className="scene-layer scene-giant">
          {giantPart('dark')}
        </BoxedSvg>
      )}
      {giantBox && !card && (
        <BoxedSvg box={giantBox} className="scene-layer scene-giant" style={{ mixBlendMode: 'screen' }}>
          {giantPart('light', giantGlowSvg())}
        </BoxedSvg>
      )}
      {moonBox && !card && (
      <BoxedSvg box={moonBox} className="scene-layer scene-moons">
        {/* Farthest first; each hidden where a nearer one covers it. */}
        {moonDiscs.map(({ moon, disc, i, o }, n) => {
          const tint = mixRgb({ r: 222, g: 220, b: 214 }, { r: 222, g: 190, b: 140 }, moon.tint);
          const key = `moon-${i}`;
          const hidden = occlude(key, disc, moonDiscs.slice(n + 1).map((m) => m.disc));
          return (
            <g key={i} opacity={o} clipPath={clipOf(key)}>
              {hidden}
              <AirShimmer x={disc.x} y={disc.y} r={disc.r} look={airOf(moon.altitude, disc.r)} seed={planet.seed + 31 * (i + 1)}>
                <circle cx={disc.x} cy={disc.y} r={disc.r} fill="rgba(20, 24, 36, 0.35)" />
                {/* Its lit side faces the sun along the sky (below the horizon at night), as the giant's does. */}
                <path
                  d={moonPath(disc.x, disc.y, disc.r, moon.illumination)}
                  transform={`rotate(${((litToward(moon, clock.sun, vw, horizon) * 180) / Math.PI).toFixed(2)} ${disc.x.toFixed(1)} ${disc.y.toFixed(1)})`}
                  fill={rgb(tint)}
                />
              </AirShimmer>
            </g>
          );
        })}
      </BoxedSvg>
      )}
      {/* The aurora is in the planet's own air: in front of the sun, the gas giant and the moons. */}
      {/* The graphics card's aurora kept through the day on a planet that has aurorae (hidden, nothing drawn): its
          shader compiles once, as the scene opens, not as night falls (a compile of seconds froze the page). */}
      {auroraOf && auroraNear && card && (
        <GlAurora
          look={auroraOf.look}
          oval={auroraNear}
          activity={auroraNow}
          opacity={auroraShows && look.night > 0.6 ? (look.night - 0.6) * 2.5 * look.stars : 0}
          seed={planet.seed}
          {...(forcedAurora === 'breakup' ? { dance: 1 } : forcedAurora ? { dance: 0 } : {})}
          width={width}
          horizon={horizon}
          viewportWidth={vw}
          onLost={onGlLost}
        />
      )}
      {/* The cloud decks over the sky, the sun, the moons, the giant and the aurora (the graphics card's); the
          overcast veil under them only the light's share of the grey (the decks draw the ceiling itself). Without
          the graphics card, the veil a gradient down the sky: darker overhead, paler at the horizon. */}
      {card && !realm && (
        <GlDecks
          frame={{
            decks,
            colors: { lit: shownColors.current!.vars['--cloud-lit']!, body: shownColors.current!.vars['--cloud']!, shade: shownColors.current!.vars['--cloud-shade']!, haze: shownColors.current!.vars['--sky']!, sunset: look.sun.cast },
            sun: [allSun.across, Math.sin(allSun.altitude * (Math.PI / 180)), allSun.ahead, look.sun.shows * look.sun.reach * allSun.shows],
            lamps: cloudLamps(
              look.night,
              horizon,
              moonDiscs.map(({ moon, disc }) => ({ ...disc, lit: moon.illumination, color: mixRgb({ r: 222, g: 220, b: 214 }, { r: 222, g: 190, b: 140 }, moon.tint) })),
              giant && giantAt && giantLight ? { ...giantAt, lit: giantLight.lit, color: giantColor(giant) } : null,
              extraLights.filter((l) => l.o.role === 'companion' && l.o.altitude > 0).map((l) => ({ x: l.x, y: l.y, r: l.r, color: l.color, strength: l.o.flux / 2.5e-6 })),
            ),
            planet: system.planet.radiusKm,
            veil: { color: look.overcast.color, opacity: look.overcast.opacity * 0.3 },
          }}
          picked={picked}
          rush={rush}
          width={width}
          horizon={horizon}
          viewportWidth={vw}
          onLost={onGlLost}
        />
      )}
      {!card && look.overcast.opacity > 0.01 && (
        <div
          className="scene-layer"
          style={{ background: `linear-gradient(to bottom, ${look.overcast.color}, ${look.overcast.color} 40%, transparent 125%)`, opacity: look.overcast.opacity }}
        />
      )}
      {/* With the graphics card, the land, the ground and the weather up to the particles in one canvas (above). */}
      {glGround && <GlScene items={glGround.back} spill={spill} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} wind={swayWind} snow={pileDepth} picked={picked} rush={rush} className="scene-layer scene-ground" onLost={onGlLost} />}
      {!card && (
      <>
      {flash && flashSeen && (
        <>
          <div className="scene-layer scene-flash" style={{ opacity: flashSeen.sky * 0.45 }} />
          {flashSeen.glow && (
            <div
              className="scene-layer"
              style={{ background: `radial-gradient(circle ${flashSeen.glow.r.toFixed(0)}px at ${flashSeen.glow.x.toFixed(0)}px ${flashSeen.glow.y.toFixed(0)}px, ${FLASH_GLOW.map((st) => `${st.color} ${st.at * 100}%`).join(', ')})`, mixBlendMode: 'screen', opacity: flashSeen.glow.opacity * 0.5 }}
            />
          )}
          {flashSeen.bolt && (
            <svg className="scene-layer" width={width} height={height}>
              <path d={boltPath(flash.x * vw, flashSeen.bolt.top, flashSeen.bolt.bottom, flash.id, flashSeen.bolt.scale)} className="scene-bolt" style={{ opacity: flashSeen.bolt.opacity }} strokeWidth={flashSeen.bolt.width} />
            </svg>
          )}
        </>
      )}
      <Shapes shapes={geometry.far} width={width} height={height} className="scene-layer scene-far" />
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
      {geometry.sea && (
        <>
          <div className="scene-layer" style={{ clipPath: seaClip, ...lit(land.mid, farTint, farFilter) }} />
          <div className="scene-layer" style={{ clipPath: seaClip, background: `linear-gradient(to bottom, ${rgb(look.horizon)} ${seaTop}%, transparent ${seaTop + 5}%)`, opacity: 0.6 }} />
        </>
      )}
      {fogLayer(rain.fog.far, horizon * 0.35, horizon + 10)}
      {fogBank(rain.fog.far * 0.5)}
      {/* The near hills and what stands on them, in front of the far land's fog. */}
      <Shapes shapes={geometry.hills} width={width} height={height} className="scene-layer scene-hills" />
      <div className="scene-layer" style={{ clipPath: front, ...lit(land.front, landTint, landFilter) }} />
      {snowOn(front)}
      {geometry.sea && <Shapes shapes={geometry.sea.surf} width={width} height={height} className="scene-layer scene-details" />}
      <Shapes shapes={geometry.details} width={width} height={height} className="scene-layer scene-details" />
      <div className="scene-layer scene-details" style={{ opacity: 0.2 + 0.8 * look.night }}>
        <Shapes shapes={geometry.glow} width={width} height={height} className="scene-layer scene-glow" />
      </div>
      {emitters.map((e, i) => emitted(e, i, <div className="scene-layer" style={{ clipPath: front, ...lit(land.front, castTint(e), `url(#${emitId}-${i})`) }} />))}
      <div className="scene-particles" style={{ '--fall': vh + 60 } as CSSProperties}>
        {/* Fireflies shine by the night (--night): none by day, where they only kept the screen redrawing unseen. */}
        {geometry.particles.map((p, i) => (p.kind === 'firefly' && look.night < 0.02 ? null : (
          <span
            key={i}
            className={`scene-p scene-p-${p.kind}`}
            style={{
              left: p.x,
              top: p.y,
              width: p.kind === 'rain' ? 1.2 : p.size,
              height: p.size,
              ...(p.firefly ? {} : { animationDuration: `${p.duration}s`, animationDelay: `${p.delay}s` }),
              // Falling rain and snow (two keyframes) step at the frame rate limit; the others fade in on keyframes of
              // their own (moved on the game clock's beat, as every animation, lib/frameClock.ts).
              ...(p.kind === 'rain' || p.kind === 'snow' ? { animationTimingFunction: atRate(p.duration, fpsLimit) } : {}),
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
        )))}
      </div>
      </>
      )}
      {beam && beamBox && (card ? <GlBeam box={beamBox} beam={beam} color={openLook.sun.color} seed={planet.seed} onLost={onGlLost} /> : <CaveBeam beam={beam} color={openLook.sun.color} box={beamBox} />)}
      {glGround && <GlScene items={glGround.middle} spill={spill} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} wind={swayWind} snow={pileDepth} className="scene-layer scene-near" onLost={onGlLost} />}
      {!card && (
        <>
          {fogLayer(rain.fog.mid, horizon * 0.6, frontTop)}
          {rain.far.map((l, i) => (
            <Fall key={i} layer={l} view={view} />
          ))}
          {mount && mount.behind.length > 0 && <Shapes shapes={mount.behind} width={width} height={height} className="scene-layer" />}
          {fogBank(rain.fog.mid * 0.6)}
          {mount && !mount.inFront && (
            <>
              {ground(mount.ground)}
              <Shapes shapes={mount.flat} width={width} height={height} className="scene-layer" />
              <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
            </>
          )}
          {!mount?.inFront && nearWeather}
        </>
      )}
      {showCounter && !mount?.inFront && <FpsCounter />}
      </SceneCanvas>
    </div>
    {mount?.inFront && (
      <div className={frame ? 'planet-scene planet-scene-front framed' : 'planet-scene planet-scene-front'} style={style} aria-hidden="true" data-gl-z={oneCanvas ? 3 : undefined}>
        {glGround && oneCanvas ? (
          // In the scene's canvas, over the gate: the land in front of it, then its lights' glows in the air, added as
          // light over all that lies under them (the gate included).
          <SceneCanvas on compositor={compositor}>
            <GlScene items={glGround.inFront} spill={spill} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} wind={swayWind} snow={pileDepth} className="scene-layer scene-front" onLost={onGlLost} />
            {glGround.glows.length > 0 && <GlScene items={glGround.glows} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} screen className="scene-layer scene-glows" onLost={onGlLost} />}
            {gate?.raised !== undefined && !realm && <GateShadow gate={gate} footing={env.mount} view={view} edge={mount.puddles.edge} land={{ seed: planet.seed, width, height, biome: yearRound.biome, horizon: geometry.horizon }} sky={gateSky} light={look.light} filled={!!lights?.horizon} onLost={onGlLost} />}
            {course && gate && course.layer({ eye: eyeOf(gate, env.mount), view, light: characterLight(look.light, nearAir, nearSun, 8) })}
            {gate && (
              <GateVortex
                gate={gate}
                footing={env.mount}
                view={view}
                lights={lights}
                sea={realm === 'undersea'}
                veil={veil ? { color: veil.color, amount: veil.amount * LIGHTS_THROUGH_VEIL } : null}
              />
            )}
            {dhd && dhdAt && dhdGround && <DhdStands dhd={dhd} place={dhdAt} ground={dhdGround} light={look.light} air={nearAir} sun={nearSun} shine={gateShine} flicker={flickerLevel} filled={!!lights?.horizon} onLost={onGlLost} />}
            {character && gate && (
              <CharacterLayer
                {...(dhd && dhdAt ? { dhd: { place: dhdAt, keys: dhd.keys, ...(dhd.onNear ? { onNear: dhd.onNear } : {}), ...(dhd.onUse ? { onUse: dhd.onUse } : {}) } } : {})}
                world={planet.seed}
                gate={gate}
                props={course?.props ?? null}
                footing={env.mount}
                view={view}
                edge={mount.puddles.edge}
                land={{ seed: planet.seed, width, height, biome: yearRound.biome, horizon: geometry.horizon }}
                through={character}
                vortex={lights?.vortex ?? null}
                undersea={realm === 'undersea'}
                gravity={system.planet.gravity}
                light={look.light}
                air={nearAir}
                sun={nearSun}
                shine={gateShine}
                flicker={flickerLevel}
                around={{
                  wind: breeze ? { x: Math.cos(breeze.direction) * breeze.speed, z: Math.sin(breeze.direction) * breeze.speed } : { x: 0, z: 0 },
                  celsius: realm === 'undersea' ? 15 : sky.temperature,
                  beaten: realm ? 0 : Math.min(1, sky.dust * 1.4 + sky.ash + 0.6 * sky.snow + 0.5 * sky.rain * Math.min(2, sky.power) + (soil.hail > 0.1 ? 0.5 : 0)),
                  pooled,
                  under: { biome: env.biome, variant: variantOf(env, planet.seed), wet: soil.wet, snow: soil.snow, puddles: soil.puddles, ice: soil.ice },
                  traced: tracedIn(averageColor(land.front), look.light, { celsius: realm === 'undersea' ? 15 : sky.temperature, wind: breeze ? { x: Math.cos(breeze.direction) * breeze.speed, z: Math.sin(breeze.direction) * breeze.speed } : { x: 0, z: 0 }, gravity: system.planet.gravity, thick: realm === 'undersea' ? 30 : airDensity, snowing: sky.snow }),
                }}
                onLost={onGlLost}
              />
            )}
            {peopled && glGround.over.length > 0 && (
              <div className="scene-layer" data-gl-z={4}>
                <GlScene items={glGround.over} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} wind={swayWind} className="scene-layer scene-front" onLost={onGlLost} />
              </div>
            )}
            {showCounter && <FpsCounter />}
          </SceneCanvas>
        ) : glGround ? (
          <>
            <GlCompositor width={width} height={height} onLost={onGlLost}>
              <GlScene items={glGround.inFront} spill={spill} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} wind={swayWind} snow={pileDepth} className="scene-layer scene-front" onLost={onGlLost} />
            </GlCompositor>
            {showCounter && <FpsCounter />}
            {glGround.glows.length > 0 && <GlScene items={glGround.glows} vars={shownColors.current!.vars} width={width} height={height} flicker={flickerLevel} screen className="scene-layer scene-glows" onLost={onGlLost} />}
          </>
        ) : (
        <>
        {ground(mount.ground)}
        <Shapes shapes={mount.flat} width={width} height={height} className="scene-layer" />
        <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
        {emitters.map((e, i) =>
          emitted(
            e,
            i,
            <>
              <div className="scene-layer" style={{ clipPath: mount.ground, ...lit(groundFill_, castTint(e), `url(#${emitId}-${i})`) }} />
              <div className="scene-layer" style={litBy(e)}>
                <Shapes shapes={mount.flat} width={width} height={height} className="scene-layer" />
                <Shapes shapes={mount.shapes} width={width} height={height} className="scene-layer" />
              </div>
            </>,
          ),
        )}
        {nearWeather}
        {/* The counter over all of the scene: the plants round the gate's foot drawn here would hide it. */}
        {showCounter && <FpsCounter />}
        {glowInAir && (
          // Flickers with the surface (the layer `cast` sets the opacity of, every frame), in its box, which cuts
          // it flat at the base of the surface's visible part.
          <div ref={cast} className="scene-cast scene-cast-box scene-air-glow" style={{ left: glowInAir.box.x, top: glowInAir.box.y, width: glowInAir.box.w, height: glowInAir.box.h, willChange: 'opacity' }}>
            <div className="scene-layer" style={{ left: -glowInAir.box.x, top: -glowInAir.box.y, width, height, background: glowInAir.background, opacity: 0.35 + 0.65 * look.night }} />
          </div>
        )}
        {bloom && (
          // The chevrons' glow in thick air: their own shapes, blurred twice (a bright core, a wide halo).
          <BoxedSvg box={grow({ x: bloom.box.x, y: bloom.box.y, w: bloom.box.width, h: bloom.box.height }, 0)} className="scene-layer scene-cast scene-air-glow" style={{ opacity: 0.35 + 0.65 * look.night }}>
            <defs>
              {(['near', 'far'] as const).map((b) => (
                <filter key={b} id={`${uid}-chev-${b}`} filterUnits="userSpaceOnUse" {...bloom.box}>
                  <feGaussianBlur stdDeviation={bloom[b]} />
                </filter>
              ))}
            </defs>
            <path d={bloom.d} fill={`rgb(${CHEVRON_LIGHT})`} opacity={bloom.alpha * 0.55} filter={`url(#${uid}-chev-far)`} />
            <path d={bloom.d} fill={`rgb(${CHEVRON_LIGHT})`} opacity={bloom.alpha} filter={`url(#${uid}-chev-near)`} />
          </BoxedSvg>
        )}
        </>
        )}
      </div>
    )}
    </>
  );
}
