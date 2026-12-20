// The rising camera's trial, drawn (CameraTrial.tsx): the land, what stands on it, our gate, the DHD and the character under one camera, with one
// depth and one sun's shadows, in flat tones as the game's 3D things. The land (glTerrain.ts), its trees (forest.ts) and the
// whole sky (glSky360.ts) round them. Rough: a trial.
import { BARE_UNDER } from './biomes.ts';
import { CANOPY_GLSL, leavesNow, LIT_BY_GLSL, SHADE_GLSL } from './canopy.ts';
import { CHOICE, COVER_GLSL, CROWNS_GLSL, FIRED_GLSL, COVERS, GRASSY, N_COVERS, season, THIN, TUNDRA_SOIL, tonesNow, TONES_EACH, WOODED } from './cover.ts';
import { kitOf } from './kit.ts';
import { AIR_FAR, AIR_ONCE, LIVING, PLANTS_ON, forKind, kindKey, kindOf, type LandKind } from './landParts.ts';
import { AIR_FAR_GLSL } from './airTable.ts';
import { BODY, ENV, SEED, SEEDED } from './planet.ts';
import { SHAPE } from './relief.ts';
import { CardTimer } from './cardTimer.ts';
import type { FrameSplit } from './frameSplit.ts';
import { fromIt, seenFrom } from './farOrigin.ts';
import { SunSeen } from './sunSeen.ts';
import { SHAFTS, SunShafts, sunIsUp, sunOnWindow } from './sunShafts.ts';
import { MODEL_GLSL, SKIN_GLSL, drawModel } from '../../lib/character/glPerson.ts';
import type { Footing } from '../../lib/character/ground.ts';
import type { Model } from '../../lib/character/rig/model.ts';
import { DHD_CORNER, PART as DHD, dhdMesh } from '../../lib/dhd/mesh.ts';
import { toWorld } from '../../lib/dhd/place.ts';
import { gateMeshes } from '../../lib/gate3d/glGate3d.ts';
import { CHEVRONS, RADIUS } from '../../lib/gate3d/layout.ts';
import { CORNER, PART, type Mesh } from '../../lib/gate3d/mesh.ts';
import { STONE_NAMES, textureNow } from '../../lib/gate3d/texture.ts';
import { HORIZON_RADIUS } from '../../lib/gateShine.ts';
import { backMesh, sideMesh } from '../models/gateBack.ts';
import { STAND_GLSL, standMesh } from './stands.ts';
import { Bloom } from '../../lib/glBloom.ts';
import { CENTRE, DHD_AT, GateWorld, KEYS, WAVES_UNIT, centreFor, type GateNow, type Made } from './gateWorld.ts';
import { CORNER_GLSL, FAR_SHADOWS, GATE_CORNER_GLSL, GLOWS, LAND_SHADOW_GLSL, LAND_SHADOWS, OPEN_GLSL, OWN_SHADOWS, ROUND_GLSL, SHADOWS, STONE_GLSL, WORLD_CORNER_GLSL } from './glsl.ts';
/** The texture unit of the land's own shadow's map (glsl.ts LAND_SHADOW_GLSL): one no other uses (0 to 15 are taken, the sky's pictures on 1 and 2); WebGL2 gives 32 at least. */
const LAND_UNIT = 16;
/** The same map again, read as plain depths by the vertex shaders (glsl.ts LAND_SHADOW_VS_GLSL): through a sampler of its own, that compares nothing. */
const LAND_DEPTH_UNIT = 19;
import { isSeen, planesOf, type Plane } from './cull.ts';
import { HERE, HOME, RADIUS as GLOBE, follow, frameAt, gateHere, globeHeight, origin, planetMade, wayTo } from './globe.ts';
import { HOME_DISC } from './space.ts';
import { cellsOf, CRATERS_FOR_COVERS, FRESH, LATTICES, pointOf } from './relief.ts';
import { look, LOOK_COUNT, lookCells, lookPoint } from './look.ts';
import { DITHER_GLSL, GLOBE_GLSL, GROUND_FAR_GLSL, HERE_GLSL } from './globeGlsl.ts';
import { grassSeenGlsl } from './grassSeen.ts';
import { SKY_DEPTH, SUN_CD, Sky360, type Aloft, type SkyNow, type SkyWorld } from './glSky360.ts';
import { AURORA_STORE, AuroraPass } from './glAurora.ts';
import type { GalaxySeen } from './galaxies.ts';
import { Terrain } from './glTerrain.ts';
import { GRID } from './quadtree.ts';
import { TERRAIN_VS } from './terrainGlsl.ts';
import { BIG_FORMS, GEOMETRY, WATER_KEPT_GLSL } from './terrain.ts';
import { compilesFor, compiling, fewAtOnce, requestProgram, sourcesOf } from '../../lib/glProgram.ts';
import { APRON, coversAt, groundAt, here, moltenAt, moltenNear, points, woodedAt } from './land.ts';
/** How far from its middle the gate's legs stand in the ground, m (its ring's foot: foot.ts, the ground's height read there). */
/** Its moving sky held still (the aurora's flow), as the plants are: ?still, or the player's reduced motion. */
const STILL_SKY = typeof location !== 'undefined' && (new URLSearchParams(location.search).has('still') || (typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches));
const GATE_LEGS = 2.4;
import { LAG as SEASON_LAG } from '@stargate/shared';
import { groundLight, LAND_SEEN_GLSL, reflects, starLight, type LandLight } from './light.ts';
import { mistAtEye, mistVeil, sunOnLand } from './air.ts';
import { manyTable, skyLightAt } from './skyLight.ts';
import { FIRE_GLSL } from './fire.ts';
import { FIRE_PAINT_GLSL } from './firePaint.ts';
import { GlSteam, STEAM_FS, STEAM_VS } from './glSteam.ts';
import { puffsNear, forgetVents } from './ventsHere.ts';
import { LavaLight, lavaPool } from './lavaLight.ts';
import { NEAR_WATER_PAINT_GLSL, WET_GLOBALS_GLSL } from './nearWaterPaint.ts';
import { BARRED, RIVER_TOLD } from './nearWater.ts';
import { SALTED, MARSH_TREES, NO_WATER_BY, TIDE } from './wetGround.ts';
import { BLEND, FADES, GROUND_GLSL, GROUND_PX, GroundPaint, MATERIALS, PARALLAX, PATCHES, VARY, WET } from './groundPaint.ts';
import { FOOT_GLSL, landsGround, SANDY, UNGROWN } from './foot.ts';
import type { GlobeNow } from './world.ts';
import { DETAIL_DEFAULTS, lodOf, nearOf, type Detail } from './detail.ts';
import { reliefPass, FROM_G_GLSL, FS_CLASSIFY, FS_COPY, FS_PACK, FS_SMOOTH, FULL_VS, G_INPUTS_GLSL, ONCE_UNITS, OnceBuffers, SLOPES_AT_GLSL, SLOPES_NORMAL_GLSL, onceWay, type OnceWay } from './glLandOnce.ts';
import { LIVES, Things } from './glThings.ts';
import { ROCK_OWN_GLSL, SPECK_PIXEL_GLSL, SPECK_READ_GLSL, speckVs, thingVs } from './thingsGlsl.ts';
import { GROWS, ROCK_GLSL } from '../rocks/paint.ts';
import { SHOWN_GLSL } from '../trees/glTrees.ts';
import { CROWNS_SHOWN_GLSL, Forest } from './forest.ts';
import { Woods } from './glWoods.ts';
import { bigOf, EVERGREEN, footOfTree, treeOf } from './treePlaces.ts';
import { CARD_DEPTH_FS, CARD_PIXEL_GLSL, CARD_READ_GLSL, CARD_UNIT, FADED_GLSL, MELTS, STRAW_TONE, TONE_MOST, TUFT_FEEDBACK, cardVs } from './grassCards.ts';
import { TUFT_VS, TURF_GLSL, Turf, bladeVs } from './turf.ts';
import { BeamMeter, TORCH, TorchBlock, torchPool, type TorchNow } from './torch.ts';
import { GATE_LAMPS_GLSL, GateBlock } from './lamps.ts';
import { DUST_ALBEDO } from '../../lib/atmosphere.ts';
import { MOUNDS, MOUNDS_GLSL, MoundBlock } from './mounds.ts';
import { BULGE_REACH, BULGES_GLSL, CONTACT } from './bulges.ts';
import { useWorld, worldBuffer } from './worldBlock.ts';
import { ShipRenderer, WORLD_FS as SHIP_FS, WORLD_VS as SHIP_VS, outOfShip, type Parked, type ShipLook } from '../ships/glShip.ts';
import { levelFor, type Level } from '../ships/detail.ts';
import { DIMMED, DOWN, cabinFor, dimFlown, dimmerShare, hudSeen, jumperAt, lampsDim, panelsDim } from './jumperHere.ts';
import { HudPanes } from './glHudPane.ts';
import { ROCK_PX, RockRenderer, type RockLight, type RockView } from './glRock.ts';
import { NavPanes, navPoint, viewOfShip } from './glNavPane.ts';
import { NavMark, type MarkShow } from './glNavMark.ts';
import { DIMMERS } from '../ships/controls.ts';
import { dimmersAt } from '../ships/dash.ts';
import { BULKHEAD as CABIN_AFT, FLOOR as CABIN_FLOOR } from '../ships/cabin.ts';
import type { NavShow } from './navPicture.ts';
import type { Showing } from './hudPicture.ts';
import type { Hud } from './jumperHud.ts';
import { GATE } from './planet.ts';

type V3 = readonly [number, number, number];
export type Colors = { grass: V3; soil: V3; leaf: V3; leaf2: V3; rock: V3; tuft: V3; moss: V3; bark: V3; floor: V3 };
export type TrialView = {
  /** The eye flies: where it is over the planet (none: it is near the ground, by the gate). */
  aloft?: Aloft | null;
  /** The planet's air and light now, the sky's bodies (world.ts globeAt): the sky seen from the eye is worked out from it, from the ground too (docs/REAL_SKY_PLAN.md). */
  globe?: GlobeNow;
  /** How far the land is drawn in detail (none: detail.ts DETAIL_DEFAULTS). */
  detail?: Detail;
  /** The planet terrain's pieces tinted by their depth (a debug view). */
  tint?: boolean;
  /** The terrain's debug views (never kept): its pieces frozen as chosen then (glTerrain.ts prepare); its grid drawn on it. */
  freeze?: boolean;
  grid?: boolean;
  width: number;
  height: number;
  dpr: number;
  /** (`roll`, radians: its up turned to its right; the free camera's.) */
  eye: { x: number; y: number; z: number; pitch: number; yaw: number; level: number; roll?: number };
  focal: number;
  /** Whom it follows; the model, its joints (their x `aside`, their z `from` further on). */
  who: { x: number; y: number; z: number };
  /** Where the land is made round: whoever walks, or the free camera. */
  round: { x: number; y: number; z: number };
  up: number;
  map: number;
  /** The eye so close to things that they need a finer depth; through his eyes: he isn't drawn, only his shadow. */
  close: boolean;
  eyes: boolean;
  /** How much of him is there, dissolving as the eye goes through him to the DHD's dial (dhdUse.ts): 1 all of him (none: the same), 0 none. */
  there?: number;
  model: Model | null;
  skin: Float32Array | null;
  from: number;
  aside: number;
  /**
   * Far from the page's origin, the drawing's (farOrigin.ts, the eye's place): his bones (`skin`) given from it, the jumper's place and its eye so too, the
   * views turned to it in 64-bit. None near.
   */
  origin?: V3 | null;
  light: LandLight;
  /** The wind at the ground: its way, how hard (0 to 1). */
  wind: readonly [x: number, z: number, hard: number];
  /** The server's clock, ms: what every player sees at once goes by it (a geyser, steam.ts). */
  clock?: number;
  sky: SkyNow;
  gate: GateNow;
  /** His flashlight, on (torch.ts); none: off. */
  torch?: TorchNow | null;
  /** No world round it, only these colours: up, level, and under (the event horizon's tool). */
  plain?: readonly [V3, V3, V3] | null;
  now: number;
  colors: Colors;
  /** The small moons near as the rocks they are (docs/real-sky-plan/11 phase 3: CameraTrial.tsx `rocksSeen`), each in the chart's. */
  rocks?: readonly RockView[];
  /** The system's other worlds near enough for their land, held beside this one (docs/ONE_SYSTEM_PLAN.md phase 5): seen from out of its air alone. */
  others?: readonly OtherWorld[];
  /** The page's own world's dust's phase law, if it is airless (heavens.ts lawOf): its land lit so from high up, as the other pages' ball of it. */
  dust?: readonly [number, number] | null;
  /** The galaxy's stars round the system and its Milky Way's light, in the stars' picture, and its turn into the system's ways (world.ts galaxySky); none, the sky's stars by chance. */
  galaxy?: { picture: Uint8Array; turn: number[]; galaxies: readonly GalaxySeen[] } | null;
  /** The eye held as open as this, its exposure times its adaptation (glSky360.ts `held`): a page made ahead, as the one the ship leaves has it. */
  eyeHeld?: number | null;
  /** The puddle jumper, where it is parked on the gate's chart and how it is shown (jumperHere.ts, `?jumper`; none: not there). */
  jumper?: {
    parked: Parked;
    look: ShipLook;
    /** On the ground, pressing the grass under it (none flying: jumperFly.ts). */
    presses?: boolean;
    /** Flown: its cockpit's lamps lower still at night. */
    flies?: boolean;
    /** How far its cockpit is as flown, 0 to 1 (jumperHere.ts flownOn): from when one sits down to fly it. Its lamps as they are asked to be, where they are on their way. */
    flown?: number;
    soon?: Pick<ShipLook, 'power' | 'panels'>;
    /** Its HUD on its dashboard, its numbers and how far it has come on or gone off (glHudPane.ts); none, off. */
    hud?: { data: Hud; show: Showing; /** Seen from outside it, its pilot flying: its picture on the screen too. */ outside: boolean } | null;
    /** Its nav on its dashboard, its list and the picked body's card: glNavPane.ts; none, off. */
    nav?: { show: NavShow } | null;
    /** Its target marked on its windshield, from the pilot's eyes (glNavMark.ts); none, no target or not seen from there. */
    mark?: MarkShow | null;
    /** How much of the sky's light it gets, as much air as there is over it (docs/jumper-plan/12 phase 1: high up, none of the sky's daylight; 1 unless). */ sky?: number;
    /**
     * Out of its world's air: lit as space lights it, not as the land under it is (`spaceLit`, docs/jumper-plan/12 phase 2); and, made here, that light.
     */
    out?: boolean;
    lit?: LandLight;
    /** How much of its sun it sees from there, nothing in the way (jumperSpace.ts sunShown; 1 unless). */
    sun?: number;
  } | null;
};

/** How far the second, coarser shadows go, m. */
const FAR_REACH = 170;
/** The shadow of whoever walks: how far round them it goes, and how far on it falls, m. */
const OWN_REACH = 1.7;
const OWN_DEEP = 60;
const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform mat4 u_see;`;
/** What is drawn, each by a program of its own: things on the land, whoever walks, the gate and the DHD, the far land, the grass, the far grass's cards, things from afar. */
const KIND = { thing: 1, person: 2, stone: 3, far: 4, grass: 6, card: 7, speck: 8 } as const;
type Drawn = keyof typeof KIND;
/** Grass, as blades or as cards of them: lit the same. */
const isGrass = (kind: number) => kind === KIND.grass || kind === KIND.card;
/** Things, as their models or their pictures (thingsGlsl.ts): lit the same. */
const isThing = (kind: number) => kind === KIND.thing || kind === KIND.speck;
/**
 * How much of the ground at one's feet its strewn shapes cover (`nearGround`'s three sizes, one over another, three in four drawn): its grass under
 * them is reckoned by it, so that the grass and its blades together are the far land's meadow on the whole (docs/land-up-close-plan/10 R1; the
 * blades 1 / 0.86 of the grass under them, as they were). test/landNear.test.ts measures both from the shapes themselves.
 */
export const STREWN_COVER = 0.182;
/** A blade's shade on the whole, of its grass (0.74 + 0.36 s.y + 0.07 s.z, three in four drawn: s.y over a quarter). */
export const BLADE_MEAN = 0.977;
export const GRASS_UNDER = 1 / (1 - STREWN_COVER + (STREWN_COVER * BLADE_MEAN) / 0.86);
export const GRASS_BLADE = GRASS_UNDER / 0.86;
/** How steeply what is finer than the land's big forms lights it, over their bands: the bands' own steepness on the whole (R2). */
export const SOFT = 1.1;
/**
 * How soft the edges of things chosen by the land's slope are, in its up's or its facing of the sun's units, at least: its light's two steps (the land's bands)
 * and its bare rock where too steep for soil. A pixel wide (0.015, 0.01), on a broad smooth slope each was a straight line hundreds of metres long, read
 * as a shadow's edge gone wrong ('terrain shadow square bug', the owner's video, 2026-12-14); on a form that bends they stay as crisp.
 */
export const SLOPE_EDGE = { light: 0.05, rock: 0.035 } as const;
/** The ground and the gate (`depth`: for the shadows, only where it is); things are thingsGlsl.ts's. */
const vs = (depth = false) => `${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
// Where the eye is.
uniform vec3 u_eyeAt;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
${depth ? '' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
void main() {
  v_at = a_at;
  v_out = a_out;
  v_color = a_color;
${depth ? '' : '  round_(a_at);'}
  gl_Position = u_see * vec4(a_at, 1.0);
}`;
const person = (depth = false) => `${HEAD}
${MODEL_GLSL}
${SKIN_GLSL}
uniform vec2 u_from;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out vec4 v_paint;
out vec2 v_look;
${depth ? '' : WORLD_CORNER_GLSL}
void main() {
  v_at = skinned(vec4(a_at, 1.0)) - vec3(u_from.x, 0.0, u_from.y);
  v_out = skinned(vec4(a_out, 0.0));
  v_color = a_color;
  v_paint = a_paint;
  v_look = a_look;
${depth ? '' : '  round_(v_at);'}
  gl_Position = u_see * vec4(v_at, 1.0);
}`;
/**
 * The far land's programs tried side by side on the same frames (Play in 3D's ?landtrials, scripts/bench: landShots.mjs `covers`, landProfile.mjs):
 * its fragment shader as it is (0); the covers' cost cut (docs/LAND_UP_CLOSE_PLAN.md phase 3): the choosing field from its vertices (1: terrainGlsl.ts
 * TERRAIN_VS `field`), that and at a border only its two most covers' tones (2), no field at all (3: what the cut can save at most); one plain colour
 * (4: its vertices and triangles alone, what its pixels cost the rest); its relief pixel by pixel as it was before 2026-12-11 (5: finerGlsl `was`); and
 * with one part of its pixels' work left out, what that part costs (6 to 9: the clouds under the eye, gone since, the air along the way, the planet's own colours
 * far off, its own shadow). 1 to 4 and 6 to 9 not meant to be seen.
 */
export const LAND_TRIALS = ['as it is', 'the field at the vertices', 'and two covers a border', 'no field (the most saved)', 'one plain colour', 'the relief pixel by pixel as it was', 'the same: no clouds under the eye any more (2026-12-11)', 'no air worked out along the way', 'no planet\'s own colours far off', 'its own shadow never read'] as const;
/** The plain colour's fragment shader (LAND_TRIALS 4): nothing worked out a pixel. */
const FS_PLAIN = `${HEAD}
out vec4 o;
void main() { o = vec4(0.45, 0.5, 0.35, 1.0); }`;
/**
 * The ground's textures laid on the planet terrain (docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 2; groundPaint.ts): each
 * material's share of the place as its colours have it (its grass, its litter under trees, its bare earth or a desert's sand, its rock, scree where
 * the rock lies gently, its snow; the far woods' canopy untextured: its trees' tops are its detail), the two strongest read at their three sizes,
 * their brightness against their mean over its colour (R1: its colour kept on the whole), their bumps in its light as softly as its finer slopes
 * (R2). None read where a pixel is wider than their biggest size's shapes (GROUND_PX), each size faded out before (FADES). Mud is painted for the biomes to come (a
 * wetland's), none of today's covers lay it.
 */
const GROUND_LAY = `  vec3 gdx = dFdx(v_at);
  vec3 gdy = dFdy(v_at);
  if (u_groundOn > 0.5 && px < ${GROUND_PX.toFixed(2)}) {
    float gNear = off < u_nearGround.y ? 1.0 - smoothstep(u_nearGround.x, u_nearGround.y, off) : 0.0;
    // (In the order its colours are laid, farLand: its cover's rock, its cover's snow and the season's, then its lines, the bare rock's over the
    // snow. The snow's first, as it was, a plateau of bare rock had the snow's texture, 2026-12-12.)
    float gSnow = mix((1.0 - (1.0 - cw0_) * (1.0 - snowNow_)) * (1.0 - lines_.x), 1.0, lines_.y);
    float gRock = mix(cw1_ * (1.0 - cw0_) * (1.0 - snowNow_), 1.0, lines_.x) * (1.0 - lines_.y);
    float gOpen = max(0.0, 1.0 - gSnow - gRock);
    float gCanopy = (1.0 - gNear) * woods_g * gOpen;
    float gGround = gOpen - gCanopy;
    // (Sand on a desert, its sand seas' dunes and a beach.)
    float gSand = soil_ > 0.001 ? clamp((${SANDY.map((c) => `cw${COVERS.indexOf(c)}_`).join(' + ')}) / soil_, 0.0, 1.0) * (1.0 - bared_) : 0.0;
    // (No grass's where its cover grows none: its near ground's had ignored it, and a desert was blotched like a meadow, 2026-12-12, then dunes, beaches and
    // every other bare ground (the owner, 2026-12-15: "do it for living worlds too"). Their share of its ground but its rock and its ice, apart above.)
    // (Its grass over its litter where its colour has it so (nearGround: grass wherever it is grown over a half, whatever wood stands over it). Its litter's weight
    // there under a colour that was all grass, a thin wood's ground came out half as bright again up close, 2026-12-16.)
    float gOver = smoothstep(0.3, 0.55, grown_g);
    float gGrass = mix(1.0 - soil_, grown_g * (1.0 - under_g * (1.0 - gOver)), gNear) * (1.0 - clamp((${UNGROWN.map((c) => `cw${COVERS.indexOf(c)}_`).join(' + ')}) / max(1.0 - cw0_ - cw1_, 0.001), 0.0, 1.0));
    // (Wet ground's mud under its reeds and its trees, where a wood's has its litter: wetGround.ts.)
    float gMarsh = clamp(${(['marsh', 'swamp forest', 'mangrove', 'salt marsh'] as const).map((c) => `cw${COVERS.indexOf(c)}_`).join(' + ')} + 0.4 * cw${COVERS.indexOf('bog')}_, 0.0, 1.0);
    float gLitter = gNear * under_g * (1.0 - gOver) * (1.0 - 0.85 * gMarsh);
    float gBare = max(0.0, 1.0 - gGrass - gLitter);
    float gSteep = smoothstep(0.25, 0.45, 1.0 - mesh.y);
    // (Its bare ground by its covers, docs/land-up-close-plan/16 phase 4: dark humus where things rot (a jungle's, a taiga's, a wood's, a moor's), gravel on
    // steppes and highlands, a crust on dry ground, the rest earth; mud on its flat ground where its climate is wet.)
    float gBareE = gGround * gBare * (1.0 - gSand);
    float gHum = clamp(cw${COVERS.indexOf('jungle')}_ + 0.5 * cw${COVERS.indexOf('taiga')}_ + 0.5 * cw${COVERS.indexOf('woods')}_ + 0.6 * cw${COVERS.indexOf('evergreen forest')}_ + 0.4 * cw${COVERS.indexOf('tundra')}_ + cw${COVERS.indexOf('tussock moor')}_ + cw${COVERS.indexOf('heath and moor')}_ + cw${COVERS.indexOf('temperate rainforest')}_ + cw${COVERS.indexOf('bog')}_, 0.0, 1.0);
    float gGrav = clamp(0.5 * cw${COVERS.indexOf('steppe')}_ + 0.6 * cw${COVERS.indexOf('mediterranean')}_ + cw${COVERS.indexOf('badlands')}_ + cw${COVERS.indexOf('high ground')}_ + cw${COVERS.indexOf('frost-broken stone')}_ + 0.6 * cw${COVERS.indexOf('cold desert')}_ + 0.6 * cw${COVERS.indexOf('polar desert')}_ + 0.5 * cw${COVERS.indexOf('lava plain')}_ + cw${COVERS.indexOf('fresh lava')}_ + 0.5 * cw${COVERS.indexOf('old lava')}_, 0.0, 1.0);
    float gCrust = clamp(cw${COVERS.indexOf('desert')}_ + cw${COVERS.indexOf('dried sea bed')}_ + 0.4 * cw${COVERS.indexOf('cold desert')}_ + 0.4 * cw${COVERS.indexOf('polar desert')}_ + 0.3 * cw${COVERS.indexOf('savanna')}_, 0.0, 1.0);
    // (Each in patches some metres wide, soft at their edges, never everywhere at once: their shares where each patch is, faded into their mean as a
    // patch gets small on the screen, PATCHES.)
${PATCHES.size.map((size, i) => `    ${['gHum', 'gGrav', 'gCrust'][i]} *= mix(${PATCHES.mean[i]!.toFixed(3)}, smoothstep(${PATCHES.edges[i]![0].toFixed(2)}, ${PATCHES.edges[i]![1].toFixed(2)}, same(v_at.xz / ${size.toFixed(1)}, ${91 + i})), 1.0 - smoothstep(${(size / FADES[0]).toFixed(3)}, ${(size / FADES[1]).toFixed(3)}, px));`).join('\n')}
    float gKinds = max(1.0, gHum + gGrav + gCrust);
    gHum /= gKinds;
    gGrav /= gKinds;
    gCrust /= gKinds;
    // (Its salt's crust, its shores' and its rivers' gravel: nearWaterPaint.ts.)
    gCrust = mix(gCrust, 1.0, saltK_);
    gGrav = mix(gGrav, 1.0, bared_ * (1.0 - saltK_));
    gHum *= 1.0 - bared_;
    gGrav *= 1.0 - saltK_;
    gCrust *= 1.0 - bared_ * (1.0 - saltK_);
    float gEarth = max(0.0, 1.0 - gHum - gGrav - gCrust);
    // (How wet its climate is, by its rain, m a year: the wet look and its mud by it, WET.)
    float gRainy = smoothstep(${WET.rain[0].toFixed(2)}, ${WET.rain[1].toFixed(2)}, own_.y) * (1.0 - gSnow);
    float gMud = ${WET.mud.toFixed(2)} * gRainy * (1.0 - gSteep) * (gEarth + gHum);
    gMud = max(gMud, gMarsh * (1.0 - gSteep) * (gEarth + gHum));
    // (The two strongest, in groundPaint.ts MATERIALS' order; each chosen, not indexed: no array a GPU would keep out of its registers.)
    int gA = 0;
    int gB = 0;
    float gWa = -1.0;
    float gWb = -1.0;
    for (int i = 0; i < ${MATERIALS.length}; i++) {
      float w = i == 0 ? gGround * gGrass : i == 1 ? gBareE * gEarth * (1.0 - gMud) : i == 2 ? gGround * gLitter : i == 3 ? gRock * gSteep : i == 4 ? gRock * (1.0 - gSteep) : i == 5 ? gSnow : i == 6 ? gGround * gBare * gSand : i == 7 ? gBareE * gHum * (1.0 - gMud) : i == 8 ? gBareE * gGrav : i == 9 ? gBareE * gCrust : gBareE * gMud;
      if (w > gWa) {
        gWb = gWa;
        gB = gA;
        gWa = w;
        gA = i;
      } else if (w > gWb) {
        gWb = w;
        gB = i;
      }
    }
    vec3 gPlanes = groundPlanes(mesh);
    // (Its relief in depth near, docs/land-up-close-plan/16 phases 2 and 3: its two materials' heights (groundPaint.ts DEPTHS, their smallest size) under its
    // surface, and over it what stands up from the ground near (the berm round the gate's legs and the DHD, bulges.ts; the lips round the rocks, mounds.ts),
    // followed along the view from as high as those reach till the view meets them, where its textures are read: stones, grit and ripples standing out
    // where they are painted, the berm and the lips over the ground, hiding what lies behind them as one moves (parallax), the slopes of what stands up lit
    // as such. Within u_parallax m (detail.ts parallax), on its ground's plane alone; no farther sideways than PARALLAX.side at a grazing view; its hollows
    // a little darker. Never the mesh moved: "pure displacement should be avoided as it tanks framerate", the owner, 2026-12-13.)
    vec3 gAt = v_at;
    vec3 gN = n;
    // (Its two materials' heights where the view met them, by the parallax; else read there, where they meet.)
    float gHa = -1.0;
    float gHb = -1.0;
    float gHollow = 0.0;
    float gShadow = 0.0;
    float gDeep = u_parallax > 0.0 ? 1.0 - smoothstep(0.6 * u_parallax, u_parallax, off) : 0.0;
    float gDown = -dot(way, n);
    if (gDeep > 0.0 && gPlanes.x > 0.5 && gDown > 0.05) {
      float gbS = gWb > ${PARALLAX.second.toFixed(2)} ? gWb : 0.0;
      float gaS = gWa / max(gWa + gbS, 1e-6);
      gbS = 1.0 - gaS;
      vec2 gAlong = way.xz / gDown;
      float gAmp = min(gDeep * (gaS * G_DEPTH[gA] + gbS * G_DEPTH[gB]), ${PARALLAX.side.toFixed(2)} / max(length(gAlong), 1e-4));
      // (How high what stands up may be round here: the berm's highest on this world (its block's numbers), a lip's; none, and it is as before.)
      vec2 gGate = v_at.xz - u_gateAt;
      bool gBerm = length(gGate) < ${(BULGE_REACH[0].r + MOUNDS.side).toFixed(2)} || length(gGate - vec2(${BULGE_REACH[1].x.toFixed(2)}, ${BULGE_REACH[1].z.toFixed(2)})) < ${(BULGE_REACH[1].r + MOUNDS.side).toFixed(2)};
      ivec4 gLips = moundsNear(v_at.xz);
      float gTop = max(gBerm ? max(bulge_.x * (1.0 + abs(bulgeLook_.w)), bulge_.z) * (1.0 + 0.5 * bulgeLook_.x) : 0.0, gLips.x > 0 ? ${MOUNDS.top.toFixed(2)} : 0.0);
      gTop = min(gDeep * gTop, ${PARALLAX.side.toFixed(2)} / max(length(gAlong), 1e-4));
      // (The view's steps, fewer the more it looks down (shorter there); then the sun's from where the view met the relief, back up through it: what stands
      // between takes the sun from it, the sky's light left, the shade of the Witness-like look (docs/LOOK_RULES.md). Both in one loop, one reading of the
      // relief: a shader's call is copied where it is written, and the land's program is compiled at every load.)
      // (And none finer than the pixels it moves what is seen by: two or three steps where that is two.)
      int gSteps = min(int(mix(${PARALLAX.steps.toFixed(1)}, ${PARALLAX.fewest.toFixed(1)}, gDown)), 2 + int(length(gAlong) * (gAmp + gTop) / px));
      float gSpan = gAmp + gTop;
      float gStep = gSpan / float(gSteps);
      float gSunUp = dot(u_sunTo, n);
      vec2 gSunAlong = u_sunTo.xz / max(gSunUp, 0.05);
      float gLong = min(gSpan, ${PARALLAX.side.toFixed(2)} / max(length(gSunAlong), 1e-4));
      int gSun = gSunUp > 0.05 ? min(${PARALLAX.sunSteps}, 1 + int(length(gSunAlong) * gLong / px)) : 0;
      float gRise = gLong / float(max(gSun, 1));
      float gWas = 0.0;
      float gHit = gAmp;
      int gI = 0;
      bool gLooking = true;
      for (int j = 0; j <= gSteps + gSun + u_zero; j++) {
        float t = gLooking ? float(gI) * gStep - gTop : -gHit + float(j - gI) * gRise;
        vec2 o = gLooking ? v_at.xz + gAlong * t : gAt.xz + gSunAlong * (float(j - gI) * gRise);
        float hA = groundHeight(gA, o, px);
        float hB = gbS > 0.0 ? groundHeight(gB, o, px) : hA;
        float h = gaS * hA + gbS * hB;
        if (gLooking) {
          gHa = hA;
          gHb = hB;
        }
        float up = gTop > 0.0 ? gDeep * max(gBerm ? bulgeAt(o - u_gateAt) : 0.0, moundAt(o, gLips)) : 0.0;
        // (How high the relief stands there over the ground's surface, m.)
        float surface = up - gAmp * (1.0 - h);
        if (gLooking) {
          float gap = t + surface;
          if (gap >= 0.0 || gI == gSteps) {
            gHit = gap < 0.0 ? gAmp : gI == 0 ? t : t - gStep * gap / (gap - gWas);
            gAt.xz = v_at.xz + gAlong * gHit;
            gLooking = false;
            if (gSun == 0) break;
          } else {
            gWas = gap;
            gI++;
          }
        } else {
          // (Over the sun's line there by so much of the relief's height: so much of the sun taken, softly.)
          gShadow = max(gShadow, clamp((surface - t) / max(${PARALLAX.soft.toFixed(2)} * gSpan, 1e-4), 0.0, 1.0));
        }
      }
      gHollow = gAmp > 0.0 ? max(0.0, gHit) / gAmp : 0.0;
      gShadow *= gDeep;
      // (What stands up there lit by its slopes.)
      if (gTop > 0.0) {
        vec2 q = gAt.xz;
        float u0 = max(gBerm ? bulgeAt(q - u_gateAt) : 0.0, moundAt(q, gLips));
        vec2 du = vec2(max(gBerm ? bulgeAt(q + vec2(0.02, 0.0) - u_gateAt) : 0.0, moundAt(q + vec2(0.02, 0.0), gLips)) - u0, max(gBerm ? bulgeAt(q + vec2(0.0, 0.02) - u_gateAt) : 0.0, moundAt(q + vec2(0.0, 0.02), gLips)) - u0) / 0.02;
        gN = normalize(n - gDeep * vec3(du.x, 0.0, du.y));
      }
    }
    // (Where its two materials meet, the higher of them shows, by their heights there and their shares (height blending, BLEND): sand between the stones,
    // soil between the grass's clumps, never a blur of both. Their colours so, its own detail kept: the ratio of the blend by heights to the plain one.)
    if (gHa < 0.0 && gWb > 0.01) {
      gHa = groundHeight(gA, v_at.xz, px);
      gHb = groundHeight(gB, v_at.xz, px);
    }
    float gLin = gWa / max(gWa + max(gWb, 0.0), 1e-5);
    float gBy = gLin;
    if (gWb > 0.01 && gHa >= 0.0) {
      float ha = gHa + gLin;
      float hb = gHb + 1.0 - gLin;
      float top = max(ha, hb) - ${BLEND.toFixed(2)};
      gBy = max(ha - top, 0.0) / max(max(ha - top, 0.0) + max(hb - top, 0.0), 1e-5);
      vec3 colA = (gA == 0 ? meadow_ : gA == 1 ? SOIL_ : gA == 2 ? u_floor : gA == 3 ? stone_ : gA == 4 ? mix(stone_, SOIL_, 0.35) : gA == 5 ? u_snow : gA == 6 ? SOIL_ * 1.05 : gA == 7 ? SOIL_ * 0.58 : gA == 8 ? mix(SOIL_, stone_, 0.4) : gA == 9 ? SOIL_ * 1.08 : SOIL_ * 0.62);
      vec3 colB = (gB == 0 ? meadow_ : gB == 1 ? SOIL_ : gB == 2 ? u_floor : gB == 3 ? stone_ : gB == 4 ? mix(stone_, SOIL_, 0.35) : gB == 5 ? u_snow : gB == 6 ? SOIL_ * 1.05 : gB == 7 ? SOIL_ * 0.58 : gB == 8 ? mix(SOIL_, stone_, 0.4) : gB == 9 ? SOIL_ * 1.08 : SOIL_ * 0.62);
      c *= mix(colB, colA, gBy) / max(mix(colB, colA, gLin), vec3(0.02));
    }
    // (Its bare ground's own colour: humus darker, gravel greyer, a crust paler, mud darker.)
    c *= mix((gB == 7 ? vec3(0.76, 0.73, 0.7) : gB == 8 ? mix(vec3(1.0), stone_ / max(SOIL_, vec3(0.02)), 0.4 * (1.0 - bared_)) : gB == 9 ? mix(vec3(1.1, 1.08, 1.04), vec3(1.0), saltK_) : gB == 10 ? vec3(0.74, 0.72, 0.7) : vec3(1.0)), (gA == 7 ? vec3(0.76, 0.73, 0.7) : gA == 8 ? mix(vec3(1.0), stone_ / max(SOIL_, vec3(0.02)), 0.4 * (1.0 - bared_)) : gA == 9 ? mix(vec3(1.1, 1.08, 1.04), vec3(1.0), saltK_) : gA == 10 ? vec3(0.74, 0.72, 0.7) : vec3(1.0)), gBy);
    vec4 gT = groundOf(ivec2(gA, gB), vec2(gBy, gWb > 0.01 ? 1.0 - gBy : 0.0) * (gWa + max(gWb, 0.0)), gCanopy + 0.0001, gAt, gdx, gdy, gPlanes, px);
    // (Each size faded into its mean by GROUND_GLSL before GROUND_PX: nothing ends at a line.)
    c *= gT.x * (1.0 - ${PARALLAX.shade.toFixed(2)} * gHollow * gDeep);
    // (Shut in where it meets the gate's legs and the DHD's feet: darker against them, bulges.ts contactAt.)
    c *= 1.0 - ${CONTACT.dark.toFixed(2)} * contactAt(gAt.xz - u_gateAt);
    // (Its tone and warmth over a few sizes, broad and soft, their mean as before (VARY): damper and drier patches, warmer and cooler; faded as its textures
    // fade, so that nothing ends at a line.)
    float gKeep = 1.0 - smoothstep(${(0.5 * GROUND_PX).toFixed(2)}, ${GROUND_PX.toFixed(2)}, px);
    float gV1 = same(v_at.xz / ${VARY.sizes[0].toFixed(1)}, 81);
    float gV2 = same(v_at.xz / ${VARY.sizes[1].toFixed(1)}, 82);
    float gV3 = same(v_at.xz / ${VARY.sizes[2].toFixed(1)}, 83);
    c *= 1.0 + gKeep * ${VARY.tone.toFixed(2)} * (0.4 * (gV1 - 0.5) + 0.6 * (gV2 - 0.5));
    c *= mix(vec3(1.0), mix(vec3(${VARY.cool.join(', ')}), vec3(${VARY.warm.join(', ')}), gV3), gKeep);
    // (Wetter ground darker, its hollows first, by its climate's rain and its material (WET: mud, humus and earth the most, snow none), a soft glint of
    // the sun on the wettest.)
    float gSoaks = (gA == 10 || gA == 7 || gA == 1 ? 1.0 : gA == 5 ? 0.0 : gA == 3 || gA == 4 || gA == 6 || gA == 8 ? 0.4 : 0.7);
    float gLow = gHa >= 0.0 ? 1.0 - smoothstep(0.25, 0.6, mix(gHb, gHa, gBy)) : 0.5;
    float gWet = clamp(gRainy * gSoaks * (${WET.flat.toFixed(2)} + (1.0 - ${WET.flat.toFixed(2)}) * gLow) + gMud * (1.0 - gBy * float(gA != 10)), 0.0, 1.0) * gKeep;
    c *= mix(vec3(1.0), vec3(${WET.dark.join(', ')}), gWet);
    // (Their bumps: the light as on its finer slopes, R2.)
    float gFacing = dot(normalize(gN - gT.yzw), u_sunTo);
    lit = max(0.0, lit + ${SOFT.toFixed(2)} * (gFacing - facing) * min(1.5, 0.75 / max(level, 0.45)));
    lit *= 1.0 - ${PARALLAX.dark.toFixed(2)} * gShadow;
    lit += ${WET.glint.toFixed(2)} * gWet * gWet * pow(max(dot(reflect(way, gN), u_sunTo), 0.0), ${WET.sharp.toFixed(1)}) * (1.0 - gShadow);
  }`;
/** A rock among the things, painted where it is on it (rocks/paint.ts): its colour, its way out bent by its relief; the edge of what snow lies on it ragged. */
const ROCK_HERE = `  float spotPx_ = length(fwidth(v_spot)) * 0.7;
  float cut_ = rockCut(v_rocky.x, v_spot);
  float ragged_ = 0.0;
  if (v_grows.w > 0.0) {
    rock_ = true;
    left_ = v_rocky.y;
    vec3 bent_ = n * v_to;
    c = rockPaint(v_spot, bent_, v_rocky.x, c, v_moss.rgb, vec4(v_grows.xyz, v_rocky.z), left_, v_grows.w, spotPx_, n.y, dot(n, u_shady), v_spot.y / v_moss.w, cut_);
    n = normalize(v_to * bent_);
    ragged_ = 0.5 * (rockRelief(v_spot, 6.0).x - 0.5);
  }
`;
/**
 * A thing's foot in its ground's colour and grain (foot.ts; the owner's request, 2026-12-13: terrain blending): as high as its ground climbs it, higher where
 * it faces up, its edge ragged in short folds; the grain its ground's own texture (groundPaint.ts) where it is painted, in the same place as on the ground.
 */
const FOOT_HERE = `  vec3 footDx_ = dFdx(v_at);
  vec3 footDy_ = dFdy(v_at);
  float footPx_ = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  float foot_ = footShare(v_over.x, v_over.y, n.y, (noise(v_at.xz * 9.0) + 0.5 * noise(v_at.xz * 23.0)) / 1.5 - 0.5);
  if (foot_ > 0.001) {
    float grain_ = u_groundOn > 0.5 ? groundOf(ivec2(int(v_ground.a + 0.5), 0), vec2(1.0, 0.0), 0.0, vec3(v_at.x, 0.0, v_at.z), footDx_, footDy_, vec3(1.0, 0.0, 0.0), footPx_).x : 1.0;
    c = mix(c, v_ground.rgb * grain_, foot_);
  }
`;
/**
 * The fragment shaders, each kind's; the far land's covers tried (`cover`, LAND_TRIALS); `once`: the far land's as B (glLandOnce.ts), over the window
 * once a pixel, its inputs from G (`fromG`), its slopes' normal and its footprint G's, nothing near (from 3 km up), no grid. `range`: the far land's whole,
 * or its near pieces' part alone or its far ones' (landParts.ts): the first with no relief finer than its mesh, the other with nothing of the ground near.
 */
const fs = (kind: number, cover = 0, once = false, range: 'whole' | 'near' | 'far' = 'whole') => `${HEAD}
${kind === KIND.far ? '// (Its craters seen at three places a pixel: relief.ts cratersOf6.)\n#define RELIEF_KEPT\n' : ''}${kind === KIND.card ? '// (A card: its tuft lit as blades are.)\n' : ''}const int v_kind = ${kind === KIND.card ? KIND.grass : isThing(kind) ? KIND.thing : kind};
${once || kind === KIND.speck ? '' : 'in vec3 v_at;\nin vec3 v_out;\nin vec3 v_color;'}
${kind === KIND.speck ? SPECK_PIXEL_GLSL : kind === KIND.thing ? `flat in float v_snow;\nflat in vec2 v_shown;\n${ROCK_OWN_GLSL('in')}\n${FOOT_GLSL}\n// The way its shaded side faces, level (nothing by the equator).\nuniform vec3 u_shady;\n${SHOWN_GLSL}\n${ROCK_GLSL}` : ''}
${kind === KIND.card ? `${CARD_PIXEL_GLSL}\nfloat v_thin;` : kind === KIND.grass ? `in float v_thin;\n${FADED_GLSL}` : kind === KIND.thing ? 'in float v_thin;' : kind === KIND.speck ? '' : 'const float v_thin = 0.0;'}${isGrass(kind) ? '\n// The ground under a blade: what it is lit by, as its ground (turf.ts bladeVs).\nin vec3 v_ground;' : ''}
${kind === KIND.person ? 'in vec4 v_paint;\nin vec2 v_look;' : 'const vec4 v_paint = vec4(0.0);\nconst vec2 v_look = vec2(0.0);'}
${kind === KIND.far && once ? `uniform float u_tintLevels;\nuniform float u_gridShown;\nuniform float u_finer;\n// (Its slopes worked out in G: every piece has them.)\nconst ivec4 v_slots = ivec4(0);\nuniform mat3 u_origin;\n${G_INPUTS_GLSL}` : kind === KIND.far ? "in vec3 v_rel;\n// Its piece's depth and how far turned into its parent (terrainGlsl.ts; -1: the old ring mesh), tinted by them or not (the debug view).\nin float v_depth;\nuniform float u_tintLevels;\nuniform float u_gridShown;\n// Whether the relief finer than its pieces lights it pixel by pixel (Graphics, detail.ts relief).\nuniform float u_finer;\n// Its slopes' places and frame (terrainGlsl.ts TERRAIN_VS; the old ring mesh: none), the slopes' atlas.\nflat in ivec4 v_slots;\nin vec3 v_abk;\nflat in vec3 v_along;\n" + SLOPES_AT_GLSL + "\n// Where its own relief is read, from the eye's point (relief.ts: u_cell and u_in the eye's; the old ring mesh: the point itself, none set).\nin vec3 v_q;\nin vec3 v_way;\n// The chart's axes at its origin (globe.ts origin).\nuniform mat3 u_origin;" : 'in vec4 v_air;\nin vec4 v_shine;'}
${once ? `${AIR_FAR_GLSL}\n` : ''}${once ? '// (Nothing near from 3 km up: no sun map read, glsl.ts OPEN_GLSL.)\nuniform float u_shaded;\nconst float mapped_ = 0.0;\nfloat openAt(vec3 at, vec3 n) { return 1.0; }' : OPEN_GLSL}
${kind === KIND.far ? (cover === 9 ? '// (Its own shadow never read: LAND_TRIALS 9.)\nuniform float u_landShaded;\nfloat landOpen(vec3 rel, vec3 n) { return 1.0; }' : LAND_SHADOW_GLSL) : ''}
uniform vec4 u_wash;
uniform vec3 u_floor;
// Where the ground's fine detail gives way to the far land's colours, from the eye, m (detail.ts nearOf); how far round the eye its relief is seen in depth, m
// (detail.ts parallax, GROUND_LAY).
uniform vec2 u_nearGround;
uniform float u_parallax;
${kind === KIND.far ? '' : '// Its own colour alone, unlit and without its air (?show=albedo: what scripts/bench/landApproach.mjs reads); the land\'s: globeGlsl.ts.\nuniform float u_albedo;'}
${(kind === KIND.far && !once && range !== 'far') || kind === KIND.thing ? `// Its ground's textures (groundPaint.ts, docs/land-up-close-plan/10 phase 2); a thing's at its foot (foot.ts).\n${GROUND_GLSL}` : ''}
${kind === KIND.far && !once && range !== 'far' ? `// What stands up from the ground near, seen in depth (GROUND_LAY): the gate's and the DHD's berm, the rocks' lips.\n${BULGES_GLSL}\n${MOUNDS_GLSL}` : ''}
uniform vec3 u_leaf;
uniform vec3 u_rock;
uniform vec3 u_snow;
uniform vec3 u_grass;
uniform vec3 u_soil;
uniform vec3 u_eyeAt;
${DITHER_GLSL}out vec4 o;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
${TURF_GLSL}
${ROUND_GLSL}
${kind === KIND.far ? GLOBE_GLSL : HERE_GLSL}
${kind === KIND.far ? `// (The terrain lit pixel by pixel, by its own height and its own star's height there (globeGlsl.ts starLitAt), its woods and stones too:
// docs/real-sky-plan/05 phase 3. All else by the eye's, u_direct and u_ambient.)
vec3 landDirect_;
vec3 landAmbient_;
vec3 landGround_;
// (What the land round the eye reflects: its sunlit ground's light by its own light here.)
uniform vec3 u_around;
#define LIGHT_DIRECT landDirect_
#define LIGHT_AMBIENT landAmbient_
#define LIGHT_GROUND landGround_` : ''}
${STONE_GLSL}
${LAND_SEEN_GLSL}
${kind === KIND.far ? '#define OWN_LAVA_LIGHT\n' : ''}${GATE_LAMPS_GLSL}
${kind === KIND.person ? '// How much of them is there: pixel by pixel, in a fine even pattern.\nuniform float u_there;' : ''}
${kind === KIND.far || kind === KIND.stone || kind === KIND.person ? '' : 'in vec3 v_blue;\nin vec3 v_orange;'}
float tone(float v, float w) { float e = max(fwidth(v), w); return smoothstep(-e, e, v); }
${WET_GLOBALS_GLSL}
${kind === KIND.far ? `// Its own place's climate (docs/LAND_UP_CLOSE_PLAN.md phase 1: no country of the gate's): its warmth at the sea's level and its rain, its patch's
// (terrainGlsl.ts pass 0), its seasons' swing and its rain's season, its first level's: its summer so high (m over the gate's ground), what grows by it
// (land.ts woodedAt, the trees: their climate the same, globe.ts climateAt).
// Where it lies (terrainGlsl.ts pass 0): a valley's floor, a ridge, a closed hollow's depth, m (to 64).
// Its climate's year and the way north (TERRAIN_VS, at its vertices: read aside as the trees' is, globe.ts climateAt). (B: G's, glLandOnce.ts.)
${once ? '' : 'flat in int v_fires;\nin vec2 v_climate;\nin vec3 v_shape;\nin vec3 v_k;\nin vec3 v_north;'}
vec4 own_;
vec3 k_;
${cover === 1 || cover === 2 ? '// The choosing field from its vertices (the cost cut tried: LAND_TRIALS).\nin float v_choice;\n' : ''}void ownClimate() {
  k_ = v_k;
  own_ = vec4(v_climate.x + u_land.z * u_land.x + k_.x, v_climate.y, k_.y, k_.x);
}
${COVER_GLSL}
${FIRE_GLSL}
${FIRED_GLSL}${CROWNS_GLSL}
// Its covers here (cover.ts: one a spot, a pixel wide at their borders) and their tones now, mixed by their shares: its open ground's plants, its woods'
// canopy, its soil, how wooded (docs/LAND_UP_CLOSE_PLAN.md phase 3); the season's warmth now over its year's (its north's or its south's).
vec3 grassC_;
vec3 leafC_;
// How much of the north's year a place has (its woods' crowns, canopy.ts crownNorth_).
float north_ = 1.0;
vec3 soilC_;
float woodedC_;
// How much of it its crowns hide, seen from above (cover.ts CROWNS_GLSL): what is painted where no tree is drawn.
float crownsC_;
// How its trees stand there, where it lies (cover.ts standHere, biomeKit.ts stand).
vec3 standC_;
// How many firs are among its woods' trees (cover.ts firShare).
float firsC_;
float seasonC_;
// The field that breaks its covers' borders there (and its snow's: none of its ice's, nearWaterPaint.ts).
float fieldC_;
float snowNow_;
// How sunny its slope n (the chart's frame at its origin) is: facing the equator, by the sine of its slope (cover.ts SHIFTS); none near the equator.
float sunnyOf(vec3 n) { return -sign(v_north.z) * smoothstep(0.05, 0.3, abs(v_north.z)) * dot(n.xz, v_north.xy); }
${WATER_KEPT_GLSL}
void coversHere(vec3 q, float high, vec3 n, float px) {
  // (Where it lies and how its slope faces: docs/LAND_UP_CLOSE_PLAN.md phase 4.)
  vec2 sr = shiftedBy(own_.x - u_land.z * high, own_.y, v_shape.x, v_shape.y, v_shape.z, sunnyOf(n));
  float summer = sr.x;
  float rainHere = sr.y;
  float half_ = own_.w;
  float warm = summer - half_;
  float wets = rainHere / max(0.02, 0.02 * warm + own_.z);
  float field = ${cover === 1 || cover === 2 ? 'v_choice' : cover === 3 ? '0.0' : 'choiceAt(q, px)'};
  // (Its borders a pixel wide: how much its margins change across one.)
  float s = 0.6 * (fwidth(field) + fwidth(summer) / ${CHOICE.warmth.toFixed(1)}) + 0.002;
  float growing = growingWarmth(warm, half_);
  // (How wet it is there, by its own water, its sea's apart: wetGround.ts, land.ts sharesAt.)
  float above_ = overSea(high - u_land.x, sealess_);
  wetLow_ = !waterKept() || pieceWater_.x < -59.0 || pieceWater_.z > ${SALTED} || gravelOf(pieceWater_.w) > ${BARRED.gravel} || (pieceWater_.y < ${(RIVER_TOLD / 2).toFixed(4)} && seasOwn(-pieceWater_.x, high - u_land.x)) ? ${NO_WATER_BY.toFixed(1)} : -pieceWater_.x;
  wetSoft_ = 0.6 * fwidth(pieceWater_.x);
  wetRun_ = step(${(RIVER_TOLD / 2).toFixed(4)}, pieceWater_.y);
  // (n as the chart's origin has it, its up y: sunnyOf.)
  float up_ = clamp(n.y, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  wetFloor_ = v_shape.x;
  wetTide_ = abs(above_) < ${(2 * TIDE.top).toFixed(1)} && wetTan_ < ${TIDE.flat[1].toFixed(2)} && waterKept() ? tideOf(${look('country', 'q')}, wetLow_) : 0.0;
  coverWeights(summer, warm, warm - half_, wets, growing, dryOf(rainHere, k_.z), own_.z, 0.0, field, s, above_);
  // (What fire laid over them, by its live volcanoes: fire.ts.)
  if (FIRES_) {
    fireAt(v_q, px);
    fired(warm, wets, field, above_);
  }
  float north = smoothstep(-0.05, 0.05, v_north.z);
  north_ = north;
  // (One cover a spot but at its borders: that one's tones alone; one hemisphere's but near the equator.)
  int top = 0;
  float most = cw0_;
${COVERS.slice(1).map((_, j) => `  if (cw${j + 1}_ > most) { most = cw${j + 1}_; top = ${j + 1}; }`).join('\n')}
  if (most > 0.999) {
    grassC_ = toneOf(north, top, 0);
    leafC_ = toneOf(north, top, 1);
    soilC_ = toneOf(north, top, 2);
  }${cover === 2 ? ` else {
    // (Its two most covers' tones alone, by their shares: LAND_TRIALS 2.)
    int second = top == 0 ? 1 : 0;
    float next = -1.0;
${COVERS.map((_, i) => `    if (${i} != top && cw${i}_ > next) { next = cw${i}_; second = ${i}; }`).join('\n')}
    float w = most / max(most + next, 1e-6);
    grassC_ = mix(toneOf(north, second, 0), toneOf(north, top, 0), w);
    leafC_ = mix(toneOf(north, second, 1), toneOf(north, top, 1), w);
    soilC_ = mix(toneOf(north, second, 2), toneOf(north, top, 2), w);
  }` : ` else {
    int h = north > 0.5 ? 0 : ${N_COVERS};
    grassC_ = tonesOf(h, 0);
    leafC_ = tonesOf(h, 1);
    soilC_ = tonesOf(h, 2);
    if (north > 0.001 && north < 0.999) {
      int o = ${N_COVERS} - h;
      float k = north > 0.5 ? 1.0 - north : north;
      grassC_ = mix(grassC_, tonesOf(o, 0), k);
      leafC_ = mix(leafC_, tonesOf(o, 1), k);
      soilC_ = mix(soilC_, tonesOf(o, 2), k);
    }
  }`}
  woodedC_ = ${COVERS.map((c, i) => (WOODED[c] ? `${WOODED[c].toFixed(2)} * cw${i}_` : '')).filter(Boolean).join(' + ')};
  // (Its woods thinning towards their limit as their trees do: land.ts woodedAt, docs/LAND_UP_CLOSE_PLAN.md phase 5.)
  // (A marsh's trees a step above its water alone: wetGround.ts MARSH_TREES.)
  woodedC_ -= ${WOODED.marsh.toFixed(2)} * cw${COVERS.indexOf('marsh')}_ * (1.0 - smoothstep(${MARSH_TREES.map((v) => v.toFixed(2)).join(', ')}, wetLow_));
  float grown_ = grownIn(growing, 0.0, wets, field);
  crownsC_ = max(0.0, woodedC_ - crownsLess(wets, mix(${look('fire', 'q')}, 0.5, fades(px, 700.0)))) * crownsGrown(grown_);
  woodedC_ *= ${THIN.fewest.toFixed(2)} + ${(1 - THIN.fewest).toFixed(2)} * grown_;
  standC_ = standHere(v_shape.x, v_shape.y, sunnyOf(n));
  firsC_ = firShare(warm, field);
  // (Its season now: its winter's warmth at its year's coldest, the field making its snow's edge ragged.)
  seasonC_ = warm + half_ * mix(-u_season, u_season, north) + 1.5 * field;
  fieldC_ = field;
  // (None on a world without water but a Mars's frost, where it is as cold then as its caps are all summer: kit.ts, worldGlsl.ts kit_.)
  snowNow_ = tone(mix(-1.0, kit_.z, kit_.x) - seasonC_, 0.3);
  // (None lies on a hot springs' warm ground, nor on a flow still hot: docs/biomes-plan/04.)
  if (FIRES_) snowNow_ *= (1.0 - smoothstep(-28.0, -6.0, fireField_)) * (fireYears_ < 4.0 ? 1.0 - clamp(fireEdge_, 0.0, 1.0) : 1.0);
}
${kind === KIND.far ? NEAR_WATER_PAINT_GLSL + FIRE_PAINT_GLSL : ''}
#define GRASS_ grassC_
#define SOIL_ soilC_
// (The ground at one's feet: the far land's own covers under its detail, its snow lying now among them, docs/land-up-close-plan/10 R1.)
#define NOW_LINES(l) (l)
#define COVER_SNOW cw0_
#define COVER_ROCK cw1_
// (By how much of it their crowns cover: few and small, towards their woods' limit, they stand in grass, not in a wood's litter.)
#define WOODED_ crownsC_
#define STAND_ standC_
#define SNOW_NOW snowNow_
// Its bare soil among its plants: a desert's and every cover's without grass (biomeKit.ts), a tundra's patches by its trees' tops' noise (the far land's
// and the ground's at one's feet alike).
// (Its patches lost into their mean as they grow too small to see: globeGlsl.ts TUNDRA_SOIL.)
float soilOf(float tops, float px) { return ${COVERS.map((c, i) => (!GRASSY[c] && c !== 'ice' && c !== 'bare rock' ? `cw${i}_` : '')).filter(Boolean).join(' + ')} + cw${COVERS.indexOf('tundra')}_ * mix(0.35 * tone(tops - 0.62, 0.03), ${TUNDRA_SOIL.toFixed(2)}, fades(px, 11.0)); }
float summerOwn(float high) { return own_.x - u_land.z * high; }
float wetOwn(float high) {
  float s = summerOwn(high);
  float edge = max(0.02, 0.02 * (s - own_.w) + own_.z);
  return smoothstep(1.0, 2.6, own_.y / edge) * smoothstep(7.0, 10.0, s);
}
#define LAPSE u_land.z` : '#define summerOwn summerHere\n#define wetOwn wetHere\n#define LAPSE u_here.z\n#define GRASS_ u_grass\n#define SOIL_ u_soil\n#define NOW_LINES(l) (l)\n#define COVER_SNOW 0.0\n#define COVER_ROCK 0.0\n#define WOODED_ 1.0\n#define STAND_ vec3(0.0, 0.0, 1.0)\n#define SNOW_NOW 0.0\nfloat soilOf(float tops, float px) { return 0.0; }'}
// Bare rock over the trees and where it is too steep for soil; snow where it lies all year (summer under -1 °C): by its place's climate so high, ragged.
// The far land's lines, and the ground's at one's feet (docs/LAND_UP_CLOSE_PLAN.md phase 1: rock and snow underfoot where they are seen from afar).
vec2 linesAt(vec3 q, float high, vec3 n) {
  float rough = 260.0 * (${look('rough', 'q')} - 0.5) + 120.0 * (${look('rough2', 'q')} - 0.5);
  // (A world without water has neither its snow line nor its bare rock over its trees' line: its ground by its past, its caps, kit.ts.)
  float bare = max(tone(${BARE_UNDER.toFixed(1)} - summerOwn(high + rough), 12.0 * LAPSE) * (1.0 - kit_.x), tone(steepOver(n.y, high), ${SLOPE_EDGE.rock.toFixed(3)}));
  return vec2(bare, tone(-1.0 - summerOwn(high + 0.7 * rough - 900.0 * max(0.0, 0.78 - n.y)), 14.0 * LAPSE) * (1.0 - kit_.x));
}
${kind === KIND.far ? `// Its woods as their trees are seen from afar, lit as they are (canopy.ts, docs/land-up-close-plan/12-the-trees.md).${LIT_BY_GLSL}${SHADE_GLSL}${CANOPY_GLSL}
// How far grass is drawn, m (detail.ts grass): past it, what it makes of its ground's colour.
uniform float u_grassReach;
${CROWNS_SHOWN_GLSL}${grassSeenGlsl(GRASSY)}
${GROUND_FAR_GLSL}` : isThing(kind) ? LIT_BY_GLSL : ''}
// The colours the far land and the ground at one's feet share (docs/land-up-close-plan/10 R1): its trees' tops' lumps (and its soil's patches), its
// meadow's grass, its rock in bands by height (its bare rock's, its cover's too).
// (Worked out once a pixel, before either is drawn and out of their branches (basesAt): their derivatives taken where every pixel takes them, each
// read once. Within the branches, copied into both, they had doubled the land's compile on Windows, 2026-12-11.)
float tops_;
vec3 meadow_;
vec3 stone_;
float soil_;
float standsC_ = 0.0;
vec2 lines_;
// (What its textures are chosen by, docs/land-up-close-plan/10 phase 2: the ground at one's feet's grass and litter, the far land's woods; 0 where
// that one isn't drawn.)
float grown_g = 0.0;
float under_g = 0.0;
float woods_g = 0.0;
// off: how far it is, m; px: a pixel there, m. (Its patches of grass and its rock's bands lost into their mean as they grow too small to see.)
void basesAt(vec3 q, vec3 n, float off, float px) {
  tops_ = ${look('tops', 'q')} * 0.6 + ${look('tops2', 'q')} * 0.4;
  meadow_ = mix(GRASS_ * vec3(0.8, 0.9, 0.78), grassAt(GRASS_, mix(${look('tint', 'q')}, 0.5, fades(px, 47.0))), 0.5);
${kind === KIND.far ? `  // (How its woods stand there, read once for its grass and its crowns.)
  standsC_ = woodsBy(q, px, 0.03, standC_);
  // (Under its grass, where its tufts are drawn no more: as they melt into the same, grassCards.ts cardVs.)
  float gone_ = smoothstep(${MELTS[0]} * u_grassReach, max(${MELTS[1]} * u_grassReach, 1.0), off);
  if (gone_ > 0.0) meadow_ = mix(meadow_, grassed(meadow_, crownUp_, summerOwn(v_at.y), standsC_ * woodedC_), gone_);
` : ''}  stone_ = u_rock * (0.9 + 0.16 * mix(tone(${look('stone', 'q + vec3(0.0, v_at.y * 2.4, 0.0)')} - 0.5, 0.03), 0.5, fades(px, 190.0)));
  soil_ = mix(soilOf(tops_, px), 1.0, max(bared_, mudK_));
  lines_ = linesAt(q, v_at.y, n);
}
// The far land's colour: woods, with the tops of their trees, and meadows; higher, bare rock, then snow where it can lie: as its place's climate has them
// so high (land.ts woodedAt, its trees).
vec3 farLand(vec3 q, float off, float up) {
  vec2 p = v_at.xz;
  float px = max(${once ? 'g_L' : 'length(fwidth(p))'}, 0.01);
  // (Their tops: lumps, lost as they get too small to see.)
  float tops = tops_;
  float groves = ${look('groves', 'q')};
  float small = 1.0 - smoothstep(12.0, 50.0, px);
  float lumps = ${kind === KIND.far ? '0.85' : '0.84'} + 0.3 * mix(0.5, tone(tops - 0.5, 0.03), 1.0 - smoothstep(2.0, 9.0, px))${kind === KIND.far ? '' : ' + 0.14 * mix(0.5, tone(groves - 0.5, 0.03), small)'};
  vec3 stone = stone_;
${kind === KIND.far ? `  // (By its covers there, their tones now: cover.ts. The woods as the near land and the planet have them, turf.ts woodsAt, where its cover is woods.)
  // (Where its trees are drawn, their floor between them, as the ground at one's feet has it: forest.ts crownsShown, floorShare.)
  float stood_ = standsC_;
  float woods = crownsShown(stood_ * crownsC_, up, off);
  woods_g = woods;
  floor_ = floorShare(stood_ * crownsC_, soil_);
  vec3 open = among(among(meadow_, soilC_, soil_), u_floor, floor_);
  // (Its trees' own colour, all their crowns together, as they are seen from there: canopy.ts; they stand on it as far as they are drawn.)
  crownNorth_ = north_;
  vec3 c = among(open, crownsHere(firsC_, groves, small) * lumps, woods);
  c = mix(c, stone, cw1_);
  c = mix(c, u_snow, cw0_);
  // (Snow lying in its cold season, where its warmth now is under freezing: less of it seen on its woods' canopy.)
  float lies_ = snowNow_ * mix(1.0, 0.55, woods);
  c = mix(c, u_snow * 0.97, lies_);
  canopy_ = woods * (1.0 - cw1_) * (1.0 - cw0_) * (1.0 - lies_) * (1.0 - lines_.x) * (1.0 - lines_.y);` : `  // (The woods as the near land and the planet have them: turf.ts woodsAt.)
  float woods = woodsAt(q, px, 0.03) * wetOwn(v_at.y);
  vec3 c = mix(meadow_, u_leaf * lumps, woods);`}
  c = mix(c, stone, lines_.x);
  return mix(c, u_snow, lines_.y);
}
// Small flat shapes strewn about, one in each square of a grid turned its own way: how much of one is here, its chance, which half of it.
vec3 strewn(vec2 p, float size, float narrow, int n, float px) {
  float t = float(n);
  p = vec2(p.x * cos(t) - p.y * sin(t), p.x * sin(t) + p.y * cos(t)) / size;
  ivec2 i = ivec2(floor(p));
  vec3 r = vec3(one(i, n), one(i, n + 50), one(i, n + 90));
  vec2 q = fract(p) - 0.5 - 0.34 * (r.xy - 0.5);
  float a = r.z * 6.283;
  q = vec2(q.x * cos(a) + q.y * sin(a), q.y * cos(a) - q.x * sin(a));
  float w = narrow * (1.0 - pow(abs(q.x) / (0.2 + 0.12 * r.x), 1.6));
  float e = px / size;
  return vec3(smoothstep(-e, e, w - abs(q.y)) * (1.0 - smoothstep(narrow * 0.7, narrow * 2.4, e)), r.x * 0.5 + r.y * 0.5, step(0.0, q.y));
}
// The ground at one's feet (docs/land-up-close-plan/10-one-ground-at-every-distance.md R1): the far land's own colours (its meadow, its soil, its woods
// where its cover is woods, its cover's rock and snow, its snow lying now, its lines), each with its detail round it, its mean theirs, so that as it
// fades into the far land's nothing changes but the detail: blades over its grass, litter under the trees, grit and stones over rock, snow a little
// uneven. steep and lines by its big forms, as the far land's.
${PLANTS_ON}
vec3 nearGround(vec3 q, vec2 p, float steep, float px, vec2 lines, out float wood) {
  vec4 turf = vec4(0.0);
  if (plantsOn_) {
    turf = turfAt(q, p);
    // (Its woods where its cover is woods, standing as the far land's and the trees' (biomeKit.ts stand): none over the tree line, its grass grown back there.)
    float wild = turf.y;
    turf.y = woodAt(q, p, STAND_) * WOODED_;
    turf.x *= (1.0 - 0.8 * turf.y) / max(1.0 - 0.8 * wild, 0.2) * (1.0 - bared_);
    turf.x *= (1.0 - lines.x) * (1.0 - lines.y);
    turf.y *= (1.0 - lines.x) * (1.0 - lines.y);
  }
  wood = turf.y;
  // (Its grass the far land's meadow, drier and greener patch by patch round it: their mean the meadow's.)
  vec3 grass = meadow_ * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, turf.w)) / vec3(0.93, 0.985, 0.875);
  // Earth, darker where it is damp; under the trees, needles and dead leaves.
  float grain = ${look('earth', 'q')};
  vec3 earth = SOIL_ * (0.9 + 0.2 * grain);
  float under_ = smoothstep(0.15, 0.6, wood);
  under_g = under_;
  vec3 under = mix(earth, u_floor * (0.9 + 0.2 * ${look('floor', 'q')}), under_);
  // (None where its covers grow none: under a thin taiga's trees it had grown all the same, 2026-12-16.)
  float grown = turf.x * (1.0 - smoothstep(0.1, 0.3, steep)) * (1.0 - smoothstep(0.5, 1.0, soil_));
  grown_g = grown;
  vec3 a = strewn(p, 0.25, 0.1, 61, px);
  vec3 b = strewn(p, 0.16, 0.11, 62, px);
  vec3 d = strewn(p + 3.1, 0.1, 0.13, 63, px);
  // (Its grass under its blades and its blades, by how much of it they cover: STREWN_COVER, their mean the grass's.)
  vec3 c = mix(under, grass * ${GRASS_UNDER.toFixed(4)}, smoothstep(0.3, 0.55, grown + 0.35 * (same(p / 0.31, 39) - 0.5)));
  // (Where one becomes the other, leaf by leaf and blade by blade: never an outline.)
  for (int i = 0; i < 3; i++) {
    vec3 s = i == 0 ? a : i == 1 ? b : d;
    float chance = fract(s.y * 9.7);
    vec3 blade = grass * ${GRASS_BLADE.toFixed(4)} * (0.74 + 0.36 * s.y + 0.07 * s.z);
    vec3 litter = mix(u_floor * (0.72 + 0.75 * s.y), vec3(0.56, 0.38, 0.17), step(0.86, chance) * 0.7) * (0.92 + 0.12 * s.z);
    vec3 grit = mix(SOIL_ * (0.78 + 0.5 * s.y), u_rock * 0.9, step(0.8, chance));
    c = mix(c, chance < grown * 1.15 ? blade : wood > 0.3 * chance + 0.12 ? litter : grit, s.x * step(0.25, s.y));
  }
  // (Its bare soil, as the far land's open ground has it.)
  c = mix(c, earth, soil_ * (1.0 - under_));
  if (COVER_ROCK + COVER_SNOW + SNOW_NOW + lines.x + lines.y > 0.0) {
    vec3 stone = stone_;
    vec3 rock = stone * (0.9 + 0.2 * grain);
    for (int i = 0; i < 2; i++) {
      vec3 s = i == 0 ? a : d;
      rock = mix(rock, stone * (0.62 + 0.6 * s.y), s.x * step(0.3, s.y));
    }
    vec3 snow = u_snow * (1.0 + 0.06 * (grain - 0.5)) * (1.0 - 0.06 * b.x * step(0.6, b.y));
    // (In the far land's order: its cover's rock, its cover's snow, its snow lying now (less of it under the trees), its lines.)
    c = mix(c, rock, COVER_ROCK);
    c = mix(c, snow, COVER_SNOW);
    c = mix(c, snow * 0.97, SNOW_NOW * mix(1.0, 0.55, wood));
    c = mix(c, rock, lines.x);
    c = mix(c, snow, lines.y);
  }
  return c;
}
// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
vec3 person(vec3 n, vec3 eye, vec3 all, float open_) {
  vec3 own = reflects(mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5, 0.002)));
  float strong = clamp(dot(u_direct, vec3(1.0)) / max(dot(all, vec3(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  vec3 from = normalize(mix(vec3(0.0, 1.0, 0.0) + 0.25 * vec3(eye.x, 0.0, eye.z), u_sunTo * 1.6, strong));
  float dark = v_look.x;
  float facing = dot(n, from);
  float seen_ = facing - 0.7 * dark;
  float lit = (0.5 * tone(seen_ + 0.02, 0.002) + 0.5 * tone(seen_ - 0.3, 0.002)) * mix(1.0, open_, strong);
  float high = tone(seen_ - 0.8, 0.002) * lit;
  float deep = tone(dark - 0.62 - 0.2 * facing, 0.002);
  float gloss = v_look.y;
  float low = 0.76 - 0.14 * strong;
  // (Its shade the sky's light, as blue as the air makes it: docs/real-sky-plan/05 phase 2; the 2D's was a share of all the light, tinted by hand.)
  // (In the shade the sky's light, and the sunlit ground's as much as he faces it: light.ts groundLight.)
  vec3 dim = mix(all * vec3(low, low + 0.015, low + 0.06), u_ambient + u_groundLight * (0.5 - 0.5 * n.y), strong);
  vec3 shade = dim * (abs(gloss - 0.15) < 0.05 ? vec3(1.14, 0.98, 0.9) : vec3(1.0));
  vec3 light = mix(shade * (1.0 - 0.3 * deep), all * (1.0 + 0.07 * high), lit * (1.0 - 0.45 * deep));
  float rim = 1.0 - dot(n, eye);
  light += (all - dim) * 0.55 * (1.0 - lit) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1), 0.002) * (1.0 - deep);
  float glint = tone(dot(n, normalize(from + eye)) - mix(0.93, 0.972, gloss), 0.002) * smoothstep(0.1, 0.9, gloss) * (1.0 - dark) * step(0.0, facing + 0.15) * mix(1.0, open_, strong);
  // (The gate's light on him as on all else: the place's lamps, after this.)
  return own * light + (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * all * glint * 0.6;
}
${once ? FROM_G_GLSL : ''}
void main() {
${kind === KIND.person ? '  if (u_there < 1.0) {\n    ivec2 at_ = ivec2(gl_FragCoord.xy);\n    int mixed = at_.x ^ at_.y;\n    if ((float((mixed & 1) << 3 | (at_.y & 1) << 2 | (mixed & 2) | (at_.y & 2) >> 1) + 0.5) / 16.0 >= u_there) discard;\n  }\n' : ''}${once ? '  fromG();\n' : ''}${isThing(kind) ? '  // (Whether it is a rock; how much light is left in its hollows.)\n  bool rock_ = false;\n  float left_ = 1.0;\n' : ''}${kind === KIND.speck ? `${SPECK_READ_GLSL}\n` : kind === KIND.thing ? '  if (!shownBy(v_shown)) discard;\n' : ''}${kind === KIND.card ? `${CARD_READ_GLSL}\n  v_thin = mix(0.33, pic_.g / pic_.a, v_grain);\n` : ''}  vec3 n = normalize(v_out);
  vec3 c = ${kind === KIND.card ? `mix(v_color * v_seen.x + vec3(${STRAW_TONE.join(', ')}) * v_seen.y, mix(v_color, vec3(${STRAW_TONE.join(', ')}), pic_.b / pic_.a) * ${TONE_MOST.toFixed(2)} * pic_.r / pic_.a, v_grain)` : 'v_color'};
${kind === KIND.thing ? ROCK_HERE + FOOT_HERE : ''}${isThing(kind) ? `  // (The season's snow on it, as on the ground round it.)\n  c = mix(c, u_snow, v_snow * smoothstep(0.2, 0.65, n.y${kind === KIND.thing ? ' + ragged_' : ''}));\n` : ''}  float off = ${kind === KIND.far ? 'length(v_rel)' : 'length(u_eyeAt - v_at)'};
  float px = max(${once ? 'g_L' : 'length(fwidth(v_at.xz))'} * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  vec3 q_ = ${kind === KIND.far ? 'v_q' : 'qAt(v_at.xz)'};
${kind === KIND.far ? (once ? '' : '  fireMask_ = v_fires;\n') + '  ownClimate();\n' : ''}${kind === KIND.far ? finerGlsl(cover === 5, once, range !== 'near' && !once) : ''}${kind === KIND.far ? '\n  sealess_ = waterKept() ? sealess(pieceWater_.w) : 0.0;\n  // (Its covers after its slopes, by its big forms\' (mesh): the same seen from any distance, docs/land-up-close-plan/10 R1.)\n  // (A world without water\'s high ground and plains told by its ground under its craters: cover.ts craterUnder_, as land.ts craterHeight.)\n  if (kit_.x > 0.5 && craterRule_.x > 0.0) {\n    // (Only where its height is near the one that parts its high ground from its plains: cover.ts craterNear.)\n    if (craterNear(v_at.y - u_land.x)) {\n' + (once ? '      vec3 dc_ = normalize(v_way);\n      vec4 wc_;\n      craterUnder_ = cratersOf2(v_q, dc_, mapAt(dc_, wc_).x, px, px, ' + CRATERS_FOR_COVERS + ', false).x * smoothstep(' + APRON[0].toFixed(1) + ', ' + APRON[1].toFixed(1) + ', R_ * angleOf(length(dc_.xz), dc_.y));\n' : '      craterUnder_ = pieceCraters_.x;\n') + '    }\n    // (Its fresh craters\' ground bright, an airless world\'s alone: relief.ts craterFresh, rule 2.11. Both as its pieces keep them, made once each\n    // (terrain.ts CRATERS_KEPT_GLSL); from 3 km up worked out here, the smallest, a few pixels there, finer than its pieces keep them.)\n' + (once ? '    if (craterRule_.y < 1e-3) {\n      vec3 dc_ = normalize(v_way);\n      vec4 wc_;\n      craterFresh_ = craterFresh(v_q, dc_, mapAt(dc_, wc_).x, px) * smoothstep(' + APRON[0].toFixed(1) + ', ' + APRON[1].toFixed(1) + ', R_ * angleOf(length(dc_.xz), dc_.y));\n    }\n' : '    craterFresh_ = pieceCraters_.y;\n') + '  }\n  coversHere(q_, v_at.y, mesh, px);\n  // (Its ground by its lakes, its rivers and its salt: nearWaterPaint.ts. How fast its depth changes taken where every pixel takes it.)\n  float dDeep_ = fwidth(pieceWater_.x);\n  if (waterKept()) groundByWater(q_, px, dDeep_, mesh.y);\n  if (FIRES_) groundByFire(px);\n' : ''}
  vec3 way = normalize(${kind === KIND.far ? 'v_rel' : 'v_at - u_eyeAt'});
${kind === KIND.far ? '  // (Its light here, at its own height and its own star\'s height: the same as the planet\'s far off, globeGlsl.ts starLitAt.)\n  vec3 from_;\n  starLitAt(normalize(v_way), v_at.y, landDirect_, landAmbient_, from_);\n  // (The way to the eye there, as its ground has its axes.)\n  vec3 look_ = carried(u_eyeTurn * -way, normalize(v_way), u_chart[1]) * u_chart;\n  landGround_ = u_around * (landDirect_ * max(from_.y, 0.0) + landAmbient_);\n' : ''}  float facing = dot(n, ${kind === KIND.far ? 'from_' : 'u_sunTo'});
  // (Level ground lit as it faces the light, as all else: a low sun lights it little, and the eye opens for it, as for the sky. Before, it had the
  // light as it was whatever the sun's height, what was turned to a low sun more of it: docs/real-sky-plan/05 phase 2.)
  float level = 1.0;
  float lit = v_kind == 6 ? min(1.7, max(0.0, facing) / level) : v_kind == 4 ? (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45)) : ${kind === KIND.speck ? '(0.55 * smoothstep(-v_ball.y, v_ball.y, facing - 0.02) + 0.45 * smoothstep(-v_ball.y, v_ball.y, facing - 0.42))' : '(0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012))'} * min(1.6, 0.85 / max(level, 0.4));
${kind === KIND.far ? `  // (One light at every distance, docs/land-up-close-plan/10-one-ground-at-every-distance.md R2: its big forms (mesh, terrain.ts BIG_FORMS) in the far
  // land's bands, what is finer (its slopes near, the relief a pixel sees far) softly over them, as steep as the bands are on the whole: nothing
  // switches as one nears it. Before, the ground within some 300 m had a light of its own, plain, crossfaded into the bands. Its shadows the
  // sun's maps' near and its own far, its sky dimmed under the trees near: ground_, as before.)
  float ground_ = 1.0 - smoothstep(u_nearGround.y, u_nearGround.y * 1.25, off);
  // (By its star's way there, not the eye's: on a small moon 400 km off it stands 12 degrees higher or lower, and the country round the eye was lit past the
  // day's edge, a bright disc on the land: seen flying down to one, 2026-12-15.)
  float big_ = dot(mesh, from_);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, ${SLOPE_EDGE.light.toFixed(3)}) + 0.3 * tone(big_ - 0.5, ${SLOPE_EDGE.light.toFixed(3)}) + ${SOFT.toFixed(2)} * (facing - big_)) * min(1.5, 0.75 / max(level, 0.45));
  // (An airless world from high up lit as its dust is, as the ball the other pages draw of it (globeGlsl.ts dustLit, docs/real-sky-plan/11 phase 5).)
  if (u_dust.z > 0.0) {
    lit = mix(lit, dustLit(big_, dot(mesh, look_), acos(clamp(dot(from_, look_), -1.0, 1.0))), u_dust.z);
  }` : ''}
  float sky = v_kind == 1 ? 0.92 + 0.14 * n.y : 1.0;
${kind === KIND.far ? `  // (The ground: its fine colours near, the far land's beyond, their mean the same (R1), by its big forms' normal (mesh).)
  {
    vec3 nrm = mesh;
    crownUp_ = clamp(look_.y, 0.0, 1.0);
    basesAt(q_, nrm, off, px);
    float wood = 0.0;
${range === 'far' ? '' : '    if (off < u_nearGround.y) c = nearGround(q_, v_at.xz, 1.0 - nrm.y, px, lines_, wood);\n'}    if (off > u_nearGround.x) {
      float far_ = smoothstep(u_nearGround.x, u_nearGround.y, off);
      c = mix(c, farLand(q_, off, clamp(dot(nrm, look_), 0.0, 1.0)), far_);
      canopy_ *= far_;
      floor_ *= far_;
    }
    sky *= 1.0 - 0.28 * wood;
    // (Its fresh craters' ground, as bright as it is young: relief.ts craterFresh.)
    c *= 1.0 + ${FRESH.gain.toFixed(2)} * craterFresh_;
  }` : ''}
${kind === KIND.far ? '  float dryLit_ = lit;\n' : ''}${kind === KIND.far && !once && range !== 'far' ? GROUND_LAY : ''}
${kind === KIND.far ? `  // (Its water over it, level: nearWaterPaint.ts.)
  if (waterKept() && waterK_ + dampK_ + filmK_ > 0.0) {
    c = waterOver(c, q_, v_at.y, px);
    lit = mix(lit, dryLit_, max(waterK_, filmK_));
  }
  // (Its lava, its ash, its springs: firePaint.ts.)
  if (FIRES_ && (fireYears_ < 1e8 || fireAsh_ > 0.0 || fireField_ > -20.0 || fireMolten_ > -90.0)) c = fireOver(c, px);` : ''}
${isGrass(kind) ? `  // (Lit as the ground it stands on, docs/land-up-close-plan/10 R2: the far land's bands by its ground's lie, the blade's own turn softly over them;
  // a little darker at its foot, lighter at its tip, on the whole as its ground.)
  float big_ = dot(normalize(v_ground), u_sunTo);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, ${SLOPE_EDGE.light.toFixed(3)}) + 0.3 * tone(big_ - 0.5, ${SLOPE_EDGE.light.toFixed(3)}) + ${(SOFT / 2).toFixed(2)} * (facing - big_)) * min(1.5, 0.75 / max(level, 0.45));
  sky = 0.9 + 0.2 * v_thin;` : ''}
  // What stands in the way of the light.
  float open_ = ${kind === KIND.far ? (range === 'far' ? '1.0' : 'ground_ > 0.0 ? mix(1.0, openAt(v_at, n), ground_) : 1.0') : kind === KIND.speck ? 'openAt(v_at + 1.1 * v_ball.x * u_sunTo, n)' : 'openAt(v_at, n)'};${kind === KIND.speck ? '\n  // (From outside it: its picture stands in its middle, in its own shadow.)' : ''}
${kind === KIND.speck ? '  // (Past the sun\'s maps, among trees: their shade.)\n  open_ *= mix(1.0 - 0.75 * v_ball.w, 1.0, mapped_);\n' : ''}  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= ${kind === KIND.far ? 'landOpen(v_rel, n)' : 'v_shine.w'};
${kind === KIND.far ? `  // (Its woods' floor in their shade, where no map of the sun's has it.)
  float openOver_ = open_;
  if (floor_ > 0.0) open_ *= 1.0 - shadeOnFloor(crownsC_, dot(mesh, from_)) * (1.0 - (ground_ > 0.0 ? ground_ * mapped_ : 0.0));
` : ''}${isThing(kind) ? `  // (Bushes, ferns and rocks in the trees' light, canopy.ts, a rock as their wood; the rest in the land's, its tufts as the grass round them.)
  bool as_ = v_thin > 0.5 || rock_;
  vec3 grown_ = as_ ? litBy(reflects(c), facing, n.y, rock_ ? 0.0 : 1.0, left_, max(dot(way, u_sunTo), 0.0), open_) : vec3(0.0);
` : ''}  vec3 light = LIGHT_AMBIENT * sky + LIGHT_DIRECT * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  float through = max(dot(way, u_sunTo), 0.0);
  light += LIGHT_DIRECT * open_ * v_thin * 0.75 * through * through * through * vec3(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  // (The land's by its own colour there, the ground round it as its own: a snowfield's white, a meadow's green. Before, the gate's grass's
  // everywhere, and a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  // (Its light on level ground, as much as it faces the ground: light.ts groundLight. Before, the colour as it is shown, three times what it reflects.)
  light += ${kind === KIND.far ? 'reflects(c) * (landDirect_ * max(from_.y, 0.0) + landAmbient_)' : isGrass(kind) ? 'reflects(c) * (u_direct * max(u_sunTo.y, 0.0) + u_ambient)' : 'LIGHT_GROUND'} * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
${kind === KIND.far ? `  // (Its woods their trees' light, what they shade of one another where no map of the sun's has it: nothing changes where they end.)
  if (canopy_ > 0.0) {
    crownLit_ = crownLight(-look_, from_, openOver_ * mix(crownsLit(mesh, min(1.0, crownsC_), look_, from_), 1.0, ground_ > 0.0 ? ground_ * mapped_ : 0.0));
    light = mix(light, crownLit_, canopy_);
  }
` : ''}  vec3 own_ = c;
${kind === KIND.far ? '' : '  if (u_albedo > 0.5) {\n    o = vec4(min(own_, vec3(1.0)), 1.0);\n    return;\n  }'}
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  if (v_kind == 3) c = stone(v_at, u_eyeAt, reflects(c), n, open_, 1.0);
  else if (v_kind == 2) c = person(n, -way, u_ambient + u_direct, open_);
  else c = ${isThing(kind) ? 'as_ ? grown_ : reflects(c) * light' : 'reflects(c) * light'};
${kind === KIND.far ? '  if (u_albedo > 0.5) c = own_;' : ''}
${kind === KIND.far ? `  // Elsewhere on the planet, and from high up: its own seas and climates (globeGlsl.ts), as the sky's shader has them beyond.
  // (By where it is, never by how high the eye is: docs/PLANET_TERRAIN_PLAN.md phase 4. Its sea, wherever it is.)
  // (The near land's country round where the chart is centred, the gate's near it: one walks in it wherever one is, docs/PLANET_TERRAIN_PLAN.md phase 6.)
  vec3 middle_ = u_origin[1];
  float home = 1.0 - smoothstep(${HOME[0].toFixed(1)}, ${HOME[1].toFixed(1)}, R_ * angleOf(length(cross(normalize(v_way), middle_)), dot(normalize(v_way), middle_)));
  // (From high up, where a pixel is some hundreds of metres, the planet's own colours, lit as the near land is: no disc of the gate's country seen from space.)
  // (Under its sea's level: its sea, but in a hollow that does not reach.)
  float planet = max(max(1.0 - home, (1.0 - step(u_land.x + 0.5, v_at.y)) * (1.0 - sealess_)), smoothstep(300.0, 3000.0, px));
  if (${cover === 8 ? 'false' : 'planet > 0.0'}) {
    if (!mapRead) {
      d_ = normalize(v_way);
      m_ = mapAt(d_, w_);
    }
    float h = reliefAt(v_q, vec2(m_.w * u_land.y, ruggedAt(d_, m_)), px);
    // (Its coasts finer than the mesh.)
    h += overAt(d_, v_at.xz, m_, px);
    landHigh_ = v_at.y;
    // (Its light the same as the near land's (starLitAt): only which land's colours and relief are drawn changes, no disc.)
    c = mix(c, litGround(d_, v_q, h, n, px, home, m_, w_, -way, open_), planet);
  }
  if (u_albedo > 0.5) {
    o = vec4(c, 1.0);
    return;
  }` : ''}
${kind === KIND.far ? `  // (The star in its water, as in the sea: globeGlsl.ts litGround.)
  // (And a salt flat's film of still water, as much of the sky as its slant gives back: its light all round, no air being dead calm.)
  if (filmK_ > 0.0) c = mix(c, landAmbient_, filmK_ * (1.0 - planet) * (0.12 + 0.8 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 5.0)));
  if (waterK_ + filmK_ > 0.0 && from_.y > 0.0) {
    vec3 half_ = normalize(look_ + from_);
    float shine = max(half_.y, 1e-4);
    float reflected = 0.02 + 0.98 * pow(1.0 - max(dot(look_, half_), 0.0), 5.0);
    c += max(waterK_ * (1.0 - min(iceK_, 1.0)), filmK_) * (1.0 - planet) * reflected * open_ * landDirect_ * from_.y * (6.1 * pow(shine, 90.0) + 56.8 * pow(shine, 900.0));
  }
` : ''}  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(${kind === KIND.person ? 'mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5, 0.002))' : 'min(own_, vec3(1.0))'}) * ${kind === KIND.stone || kind === KIND.far || kind === KIND.person ? `lampsOn(v_at, ${kind === KIND.far ? 'v_rel' : 'v_at - u_eyeAt'}, n, 0.6 * v_thin)` : `lampsOn(v_at - u_eyeAt, n, ${kind === KIND.speck ? '0.5' : '0.6 * v_thin'}, gateLight(v_at, v_blue, v_orange))`};
${kind === KIND.far ? '  // (What is molten, as bright as it is; what it lights: firePaint.ts.)\n  c += fireGlow_ * (1.0 - planet);\n' : ''}${kind === KIND.far ? '  // (The mist of its valleys is the gate country\'s, not the sea\'s.)\n  vec3 through_;\n  vec4 v_air = airAt(v_at, way, off, home, through_);\n  vec4 v_shine = vec4(through_, 1.0);\n  vec3 lin_ = c;\n' : ''}  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine.rgb + v_air.rgb);
${kind === KIND.far ? `  if (${cover === 7 ? 'false' : 'u_globe.x > 0.0'}) {
    vec3 through;
    vec3 inAir;
    vec3 to = u_frame * way;
    // (From where the way comes into the air, from above it: from orbit, all of its steps in the air.)
    float into = max(0.0, meets(u_frame[1], to, u_airs.z).x);
    ${once ? AIR_ONCE : AIR_FAR}
    // (The land as it is lit, what the air lets through of its light and what it adds, through the eye's curve at once: docs/real-sky-plan/05 phase 3.
    // Before, its colour seen through the air greyed, the air's light laid over as a screen.)
    // (The gate's light and the flashlight's in it, before its curve as the star's.)
    c = mix(c, asSeen(lin_ * through + u_globe.z * inAir), u_globe.x);
  }` : ''}
${kind === KIND.far ? '  if (u_tintLevels > 0.0) c = mix(c, clamp(abs(fract(v_depth / 6.0 + vec3(0.0, 2.0, 1.0) / 3.0) * 6.0 - 3.0) - 1.0, 0.0, 1.0), 0.5);' : ''}
${kind === KIND.far && !once ? GRID_GLSL : ''}
  o = vec4(dithered(c), ${kind === KIND.card ? 'faded(pic_.a)' : kind === KIND.grass ? 'faded(1.0)' : kind === KIND.speck ? 'partly(filled_)' : '1.0'});
}`;
/** The land's program's part for its near pieces or its far ones, on a kind of world (landParts.ts). */
const landSources = (kind: LandKind, range: 'near' | 'far'): readonly [string, string] => [TERRAIN_VS(HEAD, true), forKind(fs(KIND.far, 0, false, range), kind)];
/** This world's. */
const kindNow = () => kindOf(kitOf(SEEDED, BODY), SEEDED.atmosphere.pressure);
/** Its land's once a pixel from 3 km up, the same (glLandOnce.ts). */
const onceSource = (kind: LandKind) => forKind(fs(KIND.far, 0, true, 'far'), kind);
/** The relief finer than its slopes, worked out before it, a step of its own (glLandOnce.ts reliefPass). */
const onceRelief = (kind: LandKind) => reliefPass(onceSource(kind), finerGlsl(false, true, true));
/** How fast the wind carries steam and smoke, m/s, for the grass's wind's way (`TrialView.wind`). */
const STEAM_WIND = 3;
/** So high over the ground (m) nothing on it is drawn any more: it has shrunk into it by then. */
const BARE = 3000;
/**
 * So high over the ground (m) the land is coloured once a pixel (glLandOnce.ts), on a world with water: what is near enough for its ground's fine detail drawn as before
 * (FS_CLASSIFY), so nothing changes but the time; lower, the trees hide most of it and the old way is as quick. A world without water from BARE, its craters worked out pixel by pixel so, dearer than its pieces' own.
 */
const ONCE_FROM = 700;
/** How far the light turns, radians, before the near shadows are drawn again: a twelve-thousandth of a turn, as often as the sky was worked out (dayClock.ts skyEvery). */
const SHADE_TURN = (2 * Math.PI) / 12_000;
/** How many beats the near shadows' far map waits at most while their near one is made again at each. */
const FAR_SHADE_WAITS = 5;
/** How tall the mountains are whose shadows the land's own shadow follows as the sun goes (landShadeTurn), m. */
const LAND_TALL = 2000;
/** The least between two of the land's own shadow's, as the sun goes, ms. */
const LAND_SHADE_EVERY = 30;
/** How far apart two ways are, radians. */
const turnedFrom = (a: readonly number[], b: readonly number[]) =>
  Math.atan2(Math.hypot(a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!), a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!);
/**
 * How far the sun turns, radians, before the land's own shadow is made again: as far as moves the end of a mountain's by one of its texels, or of the
 * view's pixels there from high up (the wider, so many m), the sun so high (its sine), never more than some 0.15 degrees. That far whatever its height before, a mountain's shadow near the day's edge hopped some
 * 700 m at a time (the sun 5 degrees up), each 0.8 s on world 3000 (the owner, 2026-12-15: "The planets rotation day/night cycle jumps").
 */
export const landShadeTurn = (sine: number, texel: number) => Math.min(1 / 400, (texel * sine * sine) / LAND_TALL);
/** Bare as it is so high, the puddle jumper is still drawn within so far of the eye, m: flown or followed there (docs/jumper-plan/12 phase 1). */
const SHIP_BARE = 2000;
/**
 * GLSL, the far land's (the terrain's): the slopes finer than its mesh added to its normal, per pixel, as steep as they are (TERRAIN_RULES section 9,
 * the owner's decision 3): those a pixel sees less those the mesh has, its heights faded as the height maker fades them (terrainGlsl.ts GEOMETRY).
 * Where the mesh is finer than some 70 m, none. Before phase 4 they were all of the slopes from 500 m up and none under it, the mesh's own aside.
 * The map read here is kept for what follows (mapRead, d_, m_, w_).
 */
/**
 * The relief finer than its mesh, pixel by pixel (Graphics, detail.ts `relief`), after its mesh's own slopes. `was`: as it was before 2026-12-11
 * (LAND_TRIALS 5, to time against): its six reads in full wherever its mesh was coarser than a pixel or 70 m, faded in or not.
 */
const finerGlsl = (was = false, once = false, finer = true) => `  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  vec3 mesh = n;
${once ? '  // (Its slopes\' normal, G\'s.)\n  n = g_n;' : SLOPES_NORMAL_GLSL}
  bool mapRead = false;
  vec3 d_ = vec3(0.0, 1.0, 0.0);
  vec4 m_ = vec4(0.0);
  vec4 w_ = vec4(0.0);
${finer ? finerBlock(was, once) : ''}`;
const finerBlock = (was: boolean, once = false) => `  {
    // (How finely its slopes are kept here, m: its mesh's spacing by its depth, less as far as it has turned into its parent, and half that, its
    // slopes at twice its resolution.)
    float spacing = spacing_ / exp2(v_depth) * (v_slots.x >= 0 ? 0.5 : 1.0);
    float e = max(${BIG_FORMS.toFixed(1)}, px);
${was ? `    float fade = smoothstep(e, 2.0 * e, spacing);
    if (spacing > e && u_finer > 0.5) {` : `    // (Faded in as its mesh is coarser than e, from a twentieth: under it, too faint to be seen, its reads not made at all. From 10 km up the
    // nearest pieces' slopes are 77 m apart, faded in at a thirtieth: their six reads had been half the land's time there, 2026-12-11.)
    float fade = max(0.0, smoothstep(e, 2.0 * e, spacing) - 0.05) / 0.95;
    if (fade > 0.0 && u_finer > 0.5) {`}
      d_ = normalize(v_way);
${once ? `      // (As its corners read its map, its warmth its climate's at the sea's level, cooler as high as the map has it.)
      vec2 up = g_lie.xy;
      byShore_ = hilled(g_lie.z);
      float over_ = g_lie.z;
      formBy(v_climate.x - u_land.z * over_, v_climate.y, k_.y);
` : `      mapRead = true;
      m_ = mapAt(d_, w_);
      vec2 up = vec2(m_.w * u_land.y, ruggedAt(d_, m_));
      float over_ = m_.x;
      // (Its crests as its climate rounds them, as its mesh has them: relief.ts FORMED.)
      formBy(m_.y, m_.z, k_.y);
`}      // (Along the chart's x and z there.)
      vec3 ex = carried(u_origin[0], u_origin[1], d_) * e;
      vec3 ez = carried(u_origin[2], u_origin[1], d_) * e;
      float g = ${GEOMETRY.toFixed(2)} * spacing;
${was ? `      float h = reliefAt(v_q, up, px);
      vec2 seen = vec2(h - reliefAt(v_q + ex, up, px), h - reliefAt(v_q + ez, up, px)) / e;
      float k = reliefOf(v_q, up, g, g);
      vec2 held = vec2(k - reliefOf(v_q + ex, up, g, g), k - reliefOf(v_q + ez, up, g, g)) / e;` : `      // (As the pixel sees it and as its mesh has it, its lattices read once for both: relief.ts reliefSlopes.)
      vec2 hs[3] = vec2[3](vec2(0.0), vec2(0.0), vec2(0.0));
      reliefSlopes(v_q, up, px, 3.0 * px, g, g);
      vec2 seen = -vec2(dot(slopeSeen_, ex), dot(slopeSeen_, ez)) / e;
      vec2 held = -vec2(dot(slopeHeld_, ex), dot(slopeHeld_, ez)) / e;
      // (Its craters with it, as the pixel and its mesh see them.)
      cratersOf6(v_q, ex, ez, e, d_, over_, px, g, hs);
      vec2 h0 = hs[0];
      vec2 hx = hs[1];
      vec2 hz = hs[2];
      seen += vec2(h0.x - hx.x, h0.x - hz.x) / e;
      held += vec2(h0.y - hx.y, h0.y - hz.y) / e;`}
      // (Kept as smooth as its land on a valley's floor: relief.ts floored, docs/LAND_UP_CLOSE_PLAN.md phase 2.)
      n = normalize(n + vec3(seen.x - held.x, 0.0, seen.y - held.y) * fade * (1.0 - ${(1 - SHAPE.keep).toFixed(3)} * v_shape.x));
    }
  }`;
// (The debug view's grid: each piece's lines, a pixel wide, its edges darker.)
const GRID_GLSL = `  if (u_gridShown > 0.0 && v_slots.x >= 0) {
    vec2 g_ = abs(fract(v_abk.xy + 0.5) - 0.5) / max(fwidth(v_abk.xy), vec2(1e-6));
    vec2 e_ = min(v_abk.xy, ${GRID.toFixed(1)} - v_abk.xy) / max(fwidth(v_abk.xy), vec2(1e-6));
    c = mix(c, vec3(0.02), 0.45 * (1.0 - clamp(min(g_.x, g_.y), 0.0, 1.0)));
    c = mix(c, vec3(0.9, 0.2, 0.1), 1.0 - clamp(min(e_.x, e_.y) - 0.5, 0.0, 1.0));
  }`;
const FS_DEPTH = `#version 300 es
precision lowp float;
void main() {}`;


/** All that shines of the gate, the DHD and the kawoosh at its longest are this near the gate's middle, m. */
const SHINES = 16;
/** How long its first view waits for its trees to be grown, at most, ms. */
const GROWN_BY = 20_000;

type Shadow = { tex: WebGLTexture; fbo: WebGLFramebuffer };
type Solid = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };

const DHD_COLORS: Record<number, V3> = { [DHD.key]: [0.27, 0.25, 0.225], [DHD.bevel]: [0.4, 0.36, 0.32], [DHD.dome]: [0.36, 0.07, 0.05], [DHD.rim]: [0.3, 0.28, 0.26] };
/** Our gate and the DHD where they stand: place, way out, colour; made once a palette (a scene made again over another world: docs/ONE_SYSTEM_PLAN.md phase 3). */
let builtFor: { palette: unknown; made: { mesh: Float32Array; gate: number } } | null = null;
function built(): { mesh: Float32Array; gate: number } {
  const { palette: now } = textureNow();
  if (builtFor?.palette !== now) builtFor = { palette: now, made: buildIt() };
  return builtFor.made;
}
function buildIt(): { mesh: Float32Array; gate: number } {
  const out: number[] = [];
  const { palette } = textureNow();
  const middle = CENTRE;
  const lay = (mesh: Mesh, turn: number, flip: 1 | -1) => {
    const [c, s] = [Math.cos(turn), Math.sin(turn)];
    for (const t of mesh.triangles) {
      const v = mesh.corners.subarray(t * CORNER, t * CORNER + CORNER);
      if (v[7]! % 10 >= PART.blade) continue;
      const stone = 3 * (v[6]! + (flip < 0 && v[6]! < STONE_NAMES.length ? STONE_NAMES.length : 0));
      out.push((v[0]! * c + v[1]! * s) * RADIUS, (v[1]! * c - v[0]! * s) * RADIUS + middle, v[2]! * RADIUS * flip);
      out.push(v[3]! * c + v[4]! * s, v[4]! * c - v[3]! * s, v[5]! * flip, palette[stone]!, palette[stone + 1]!, palette[stone + 2]!);
    }
  };
  const { sector, ring } = gateMeshes(GATE);
  const [side, back] = [sideMesh(), backMesh()];
  for (let i = 0; i < CHEVRONS; i++) {
    const turn = (i * 2 * Math.PI) / CHEVRONS;
    lay(sector, turn, 1);
    lay(side, turn, 1);
    lay(back, turn, -1);
  }
  lay(ring, 0, 1);
  const gate = out.length / 9;
  const dhd = dhdMesh(KEYS);
  const foot = toWorld(DHD_AT, [0, 0, 0]);
  for (const t of dhd.triangles.subarray(0, dhd.solid)) {
    const v = dhd.corners.subarray(t * DHD_CORNER, t * DHD_CORNER + DHD_CORNER);
    const way = toWorld(DHD_AT, [v[3]!, v[4]!, v[5]!]);
    out.push(...toWorld(DHD_AT, [v[0]!, v[1]!, v[2]!]), way[0] - foot[0], way[1] - foot[1], way[2] - foot[2], ...(DHD_COLORS[Math.round(v[6]!)] ?? [0.2, 0.185, 0.17]).map((c) => c * 1.08));
  }
  return { mesh: new Float32Array(out), gate };
}

/** Two matrices as one, by columns: `b` first. */
const times = (a: readonly number[], b: readonly number[]) => Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((t, k) => t + a[k * 4 + (i % 4)]! * b[(i >> 2) * 4 + k]!, 0));

type Ball = { x: number; y: number; z: number; r: number };
/** When the eye is close to things, the depth is in two halves: what is within this, m, and what is beyond that. */
const HALVES = [42, 40] as const;
/** How far past the eye the depth goes from high up, whatever the horizon, m, besides twice its height (as it always has). */
const LAND_TO = 73_600;
/** Where the middle third of the depth ends and the last begins, m (the terrain's: 3 km to the horizon). */
const MIDDLE = 3000;
/**
 * The deepest the land is drawn from high up, just before the sky (glSky360.ts SKY_DEPTH). Its far half ran to 1: from the puddle jumper, its cockpit
 * near (0.08 m), that half began at 2,940 m, and a planet past 147,000 km lay as deep as the sky and the sky drew over it, none of it seen (the owner, 2026-12-15:
 * "Also the planet isn't visible from far": planet II, 8,410 km, black from 152,928 km, seen from 136,073).
 */
const LAND_DEEPEST = SKY_DEPTH - 1e-5;
/** Where the gate and the DHD are. */
const STONES: Ball = { x: -1, y: 3, z: 1.5, r: 9.5 };

/** How much colder than its summer the chart's origin is now, °C (its half swing, its hemisphere's season: cover.ts season), for the grass's blades. */
function seasonDrop(): number {
  const c = Math.cos(2 * Math.PI * (season.phase - 0.25 - SEASON_LAG));
  const lat = points.north(0, 0)[1];
  const t = Math.min(1, Math.max(0, (lat + 0.05) / 0.1));
  const north = t * t * (3 - 2 * t);
  return here.half * (1 - (north * c - (1 - north) * c));
}
/** Its dimmers in its own frame; how near one the mouse turns it, CSS px. */
const DIMMER_SPOTS = dimmersAt(CABIN_FLOOR, CABIN_AFT);
const DIMMER_REACH = 14;

/**
 * All the scene holds of one world of the system (docs/ONE_SYSTEM_PLAN.md phase 4): its numbers' block, its air's tables, its map and tiles on the card
 * (glSky360.ts SkyWorld), its terrain, its trees, what lies among them, its covers' tones. The page's own is in the renderer's own fields; another's is held
 * beside it, put in their stead as its land is drawn (`borrowed`) or as its frame becomes the page's (`enter`).
 */
export type WorldScene = {
  block: WebGLBuffer;
  kind: LandKind;
  sky: SkyWorld;
  terrain: Terrain;
  forest: Forest;
  woods: Woods;
  things: Things;
  tones: Float32Array<ArrayBuffer>;
  summer: Float32Array<ArrayBuffer>;
  leaves: Float32Array<ArrayBuffer>;
  /** Its land was all there once, as it is drawn beside another's (`otherReady`): from then on drawn in its ball's stead. */
  shown: boolean;
  /** How many beats it has been made ready for that: a piece of its land made the first, one more each beat. */
  warmed: number;
};
/**
 * Another world of the system whose land is drawn, held beside the page's (docs/ONE_SYSTEM_PLAN.md phase 5): its id among the sky's bodies (its ball there left
 * out), its scene, how far its middle is from the eye, m; what asks its own modules (planet.ts within); the view as it has it, the same eye over its own land.
 */
export type OtherWorld = { id: string; off: number; scene: WorldScene; within<T>(f: () => T): T; view(own: TrialView): TrialView };
/** The share of the depth the other worlds drawn have, while any is: behind all of the page's own world and what is near, before the farthest rocks and the sky. */
const OTHERS_DEPTH = [0.98, 0.9998] as const;
/** The land's own shadow shows whole from so high over the ground, in how far round it goes, and none of it past the second. */
const LAND_SHADES_TO = [2, 5] as const;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** The most another world's land stands over its middle's round, m, for how near it may come (quadtree.ts boundsOf, generous). */
const OTHERS_HIGH = 15_000;
/** The window's lens on the view, from `near` to `far` m deep. */
const lensOf = ({ focal, width, height, eye }: Pick<TrialView, 'focal' | 'width' | 'height' | 'eye'>, near: number, far: number) => [(2 * focal) / width, 0, 0, 0, 0, (2 * focal) / height, 0, 0, 0, -(1 - 2 * eye.level), -(far + near) / (far - near), -1, 0, 0, (-2 * far * near) / (far - near), 0];
/** The eye's right, up and back on the chart: level or looking down, turned, rolled. */
function axesOf(eye: TrialView['eye']): number[][] {
  const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
  const [sa, ca] = [Math.sin(eye.yaw), Math.cos(eye.yaw)];
  const [right0, up0] = [[ca, 0, -sa], [-sa * s, c, -ca * s]];
  const [cr, sr] = [Math.cos(eye.roll ?? 0), Math.sin(eye.roll ?? 0)];
  return [right0.map((v, i) => v * cr - up0[i]! * sr), up0.map((v, i) => v * cr + right0[i]! * sr), [sa * c, s, ca * c]];
}
/** From the chart to the view, the eye its origin. */
const turnOf = (eye: TrialView['eye'], axes = axesOf(eye)) => [...[0, 1, 2].flatMap((i) => [...axes.map((a) => a[i]!), 0]), ...axes.map((a) => -(a[0]! * eye.x + a[1]! * eye.y + a[2]! * eye.z)), 1];
/** How far a planet's land is seen from so high over its sea (m): to its horizon, the land's highest beyond it. */
const horizonFrom = (high: number, radius: number) => Math.max(70_000, 1.05 * (Math.sqrt(high * (2 * radius + high)) + Math.sqrt(2 * radius * 20_000)));
/** So many beats at most the land's light is held for another world's air while the sky makes its own table for it (`starLit`): some two seconds. */
const HELD_LIGHT = 120;
/** Another world's land ready to be drawn this beat: its view with its light, the lens on it, its chart's turn, what the land round under the eye reflects. */
type OtherReady = { of: OtherWorld; v: TrialView; lens: number[]; turn: number[]; around: V3 };
export class TrialRenderer {
  /** The world's numbers' block its programs draw by (worldBlock.ts). */
  private block: WebGLBuffer;
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private main: Record<Drawn, Made>;
  /** The near pieces' part of the land's program, `main.far` its far ones' (landParts.ts), for a world of `kind`. */
  private nearLandBy: Made;
  private kind: LandKind = LIVING;
  /** Each kind of world's, asked for so far: its near pieces', its far ones', its own once a pixel from 3 km up (glLandOnce.ts). */
  private readonly kinds = new Map<string, { near: Made; far: Made; relief: (Made & { failed?: boolean }) | null; colour: (Made & { failed?: boolean }) | null }>();
  private depth: Record<'thing' | 'stone' | 'person' | 'grass', Made>;
  /** What lies and grows among the trees, near and far (glThings.ts); how far what is big of it is drawn, m (0: none). */
  things: Things;
  private thingsTo = 0;
  /** The terrain's depth alone: what of it stands before the gate's lights. */
  private terrainDepth: Made;
  private built: Solid;
  /** How many of its corners are the gate's. */
  private ofGate: number;
  /** What it may stand on. */
  private stands: Partial<Record<Footing, Solid>> = {};
  private backdrop: Made;
  private turf: Turf;
  /** What works out every tuft of the grass (turf.ts TUFT_VS), its blades and cards drawn after by `main.grass` and `main.card`; the cards' depth alone; what the tufts are worked out from. */
  private tufts: Made;
  private cardDepth: Made;
  private tuftsFrom = new Float32Array(2 * N_COVERS * TONES_EACH * 3 + 5);
  /** The near shadows and the far ones, kept until something of them changes; whoever walks. */
  private shadow: Shadow & { key: readonly number[]; see: number[] };
  private shadow2: Shadow & { key: readonly number[]; see: number[] };
  private shadow3: Shadow & { see: number[] };
  private footing: Footing = 'buried';
  /** Its DHD is there. */
  private dialled = true;
  private sky: Sky360;
  /** The aurora's picture each beat (glAurora.ts), which the sky adds and, from over its floor, is laid over the land. */
  private aurora: AuroraPass;
  /** How much of the sun's disc the eye sees (sunSeen.ts): what its glare is held to. */
  private sunSeen: SunSeen;
  /** How open the eye is, its exposure times its adaptation; none till it has seen the sky: handed with the ship to the page ahead (voyage.ts `seen`). */
  eyeSeen(): number | null {
    const e = this.sky.eyeNow();
    return e ? e.exposure * e.adapt : null;
  }
  /** Its light through the gaps of what stands before it, round their edges (sunShafts.ts). */
  private shafts: SunShafts;
  /** The way to the sun, as the land lies (right, up, behind), as last drawn. */
  sunWay: V3 = [0, 1, 0];
  get sunShare() {
    return this.sunSeen.seen;
  }
  /** The ground's textures (groundPaint.ts), painted once their program is ready. */
  private painted: GroundPaint;
  private gate: GateWorld;
  /** The planet's trees (treePlaces.ts): those round the eye, kept (glWoods.ts), and what draws them (forest.ts). */
  woods: Woods;
  forest: Forest;
  /** How big things are seen this beat (forest.ts zoomOf): what each tree's level goes by; how far trees are drawn, m (0: none). */
  private zoom = 1;
  private treesTo = 0;

  /** The planet terrain (glTerrain.ts); the holes it leaves shown in magenta, no sky (?holes). */
  private terrain: Terrain;
  private readonly holes: boolean;
  /** How far the far pass reaches, m: to the horizon with the terrain. */
  private farOut = 70_000;

  /** Each program asked for, filled in once it is ready (`lazy`); none left: all drawn. A program that will never be: why, said once. */
  private pending: (() => boolean)[] = [];
  broken: string | null = null;
  /** It has drawn a frame: its programs were all ready, its trees grown (till then the page says it is preparing the view); when it was made, ms. */
  firstDrawn = false;
  private readonly born = performance.now();
  /** How much of what is waited for is ready, by the size of each program's sources (the bigger compile far longer): the page's loading bar. */
  private load = { total: 0, done: 0 };
  get loading(): number {
    return this.load.total ? this.load.done / this.load.total : 1;
  }
  /**
   * The aurora's picture for this beat (glAurora.ts AuroraPass), and how much of the sky's units it is for the sky to add (Sky360.aurora): from where the eye is,
   * as the sky is drawn (its window's ways, its frame, its height); none while the eye cannot see it (its brightest under a few ten-thousandths of white as the
   * eye is open: by day, under the sky's light) nor on a world without one.
   */
  private auroraNow(from: Aloft | null, way: readonly number[], w: number, h: number) {
    const a = from?.globe.aurora ?? null;
    const eye = this.sky.eyeNow();
    const main = a?.now.light.main;
    const seen = a && eye && main ? eye.exposure * eye.adapt * a.now.kr * (0.2126 * main[0] + 0.7152 * main[1] + 0.0722 * main[2]) : 0;
    const R = GLOBE / 1000;
    const view = from && a ? { way, frame: frameAt(from.up).flat(), eye: from.up.map((c) => c * (R + from.y / 1000)) as unknown as V3, pole: a.pole, night: a.night, radiusKm: R } : null;
    this.aurora.draw(w, h, view, this.holes ? null : (a?.now ?? null), seen);
    this.sky.aurora = this.aurora.shown ? 1 / AURORA_STORE : 0;
    this.sky.auroraTex = this.aurora.tex;
    this.sky.auroraOver = !!(from && a && from.y / 1000 > a.now.heights.floor);
  }

  private lazy(vertex: string, fragment: string, feedback: readonly string[] | null = null): Made {
    const ref = requestProgram(this.gl, vertex, fragment, undefined, feedback);
    const made: Made = { p: null as unknown as WebGLProgram, u: {} };
    const weight = vertex.length + fragment.length;
    this.load.total += weight;
    this.pending.push(() => {
      const p = ref.get();
      if (!p) {
        if (ref.failed) this.broken ??= 'camera trial: a shader program did not compile (the console says why).';
        return false;
      }
      this.load.done += weight;
      made.p = p.program;
      for (const [name, at] of Object.entries(p.u)) if (at) made.u[name] = at;
      return true;
    });
    return made;
  }
  /**
   * The same for a program that may fail: its step left out then (said once in the console), the rest drawn (glLandOnce.ts). Where the browser
   * compiles aside (Chrome, Edge), not waited for: drawn as before till it is ready; in Firefox with the first wave (the owner's choice, 2026-12-11).
   */
  private aside: (() => boolean)[] = [];
  private optional(vertex: string, fragment: string): Made & { failed?: boolean } {
    const ref = requestProgram(this.gl, vertex, fragment, undefined, null, true);
    const made: Made & { failed?: boolean } = { p: null as unknown as WebGLProgram, u: {} };
    const aside = !!this.gl.getExtension('KHR_parallel_shader_compile');
    const weight = aside ? 0 : vertex.length + fragment.length;
    this.load.total += weight;
    (aside ? this.aside : this.pending).push(() => {
      const p = ref.get();
      if (!p) {
        if (ref.failed) {
          made.failed = true;
          this.load.done += weight;
        }
        return ref.failed;
      }
      this.load.done += weight;
      made.p = p.program;
      for (const [name, at] of Object.entries(p.u)) if (at) made.u[name] = at;
      return true;
    });
    return made;
  }
  /** Whether every program is ready, none compiling in a wave (Firefox: drawing then would wait for them). */
  private settled(): boolean {
    if (this.aside.length) this.aside = this.aside.filter((done) => !done());
    if (this.pending.length) this.pending = this.pending.filter((done) => !done());
    return !this.pending.length && !compiling(this.gl);
  }

  /** Its covers' tones now, and in summer (cover.ts tonesNow); its woods' leaves now (canopy.ts leavesNow). */
  private tones = new Float32Array(2 * N_COVERS * TONES_EACH * 3);
  private summer = new Float32Array(2 * N_COVERS * TONES_EACH * 3);
  private leaves = new Float32Array((EVERGREEN + 1) * 3);
  /** The card's own time a frame, by its passes, when asked (`?timing`, or the debug panel on: cardTimer.ts); and whether `?timing` asked for it. */
  timer: CardTimer | null;
  private readonly timingAsked: boolean;
  /** The processor's time in the draw, its laps (frameSplit.ts): the page's, while the debug panel is on; none otherwise. */
  split: FrameSplit | null = null;
  /** The far land's other programs tried (`?landtrials`: LAND_TRIALS 1 to 9; none unless asked), and which one draws (0: its own). */
  private readonly trials: Made[] = [];
  landTrial = 0;
  /**
   * The land coloured once a pixel from high up (glLandOnce.ts; detail.ts `once`, `edges`): its programs, asked for with the rest (in Firefox in the
   * first wave: a longer first load, never a pause in flight, the owner's choice, 2026-12-11), its buffers, and how it is drawn this beat.
   */
  private onceMade: Record<'copy' | 'pack' | 'classify' | 'relief' | 'colour' | 'smooth', Made & { failed?: boolean }> | null = null;
  private readonly onceBuf: OnceBuffers | null = null;
  private onceNow: OnceWay = { once: 0, smooth: false };
  /** How it is drawn now, which of its programs are ready or failed, its buffers' memory (the bench's scripts: landShot.once). */
  /** Every program's sources, for the checks of how long each takes to compile. */
  sources() {
    return sourcesOf(this.gl);
  }
  /** The sky's light table as the card made it (glSky360.ts skyLightRead), for the shot helper. */
  skyLightRead() {
    return this.sky.skyLightRead();
  }
  onceProbe(x: number, y: number) {
    return this.onceBuf?.probe(x, y) ?? null;
  }
  get onceState() {
    const made = this.onceMade;
    return { now: this.onceNow, programs: made && Object.fromEntries(Object.entries(made).map(([k, m]) => [k, m.failed ? 'failed' : m.p ? 'ready' : 'waiting'])), failed: this.onceBuf?.failed, bytes: this.onceBuf?.bytes ?? 0, pending: this.pending.length };
  }

  /** The land's own colour alone, unlit and without its air (?show=albedo, scripts/bench/landApproach.mjs: docs/land-up-close-plan/10 phase 1). */
  private readonly albedo: boolean;
  constructor(canvas: HTMLCanvasElement, { holes = false, timing = false, landTrials = false, smooth = true, albedo = false }: { holes?: boolean; timing?: boolean; landTrials?: boolean; smooth?: boolean; albedo?: boolean } = {}) {
    this.canvas = canvas;
    this.albedo = albedo;
    // (smooth: its edges smoothed by the card, four samples a pixel; off with ?noaa, to time what that costs: scripts/bench/landProfile.mjs.)
    const gl = canvas.getContext('webgl2', { antialias: smooth, alpha: false, powerPreference: 'high-performance' });
    if (!gl) throw new Error('This browser has no WebGL2.');
    this.gl = gl;
    // (The gate's haze first: its three small programs are waited for, behind all that is asked for before them: 0.8 s of the first load, the page held.)
    const bloom = new Bloom(gl);
    useWorld(gl, (this.block = worldBuffer(gl)));
    this.torch = new TorchBlock(gl);
    this.gateLamps = new GateBlock(gl);
    // (The puddle jumper parked by every gate: its program asked for with the rest, the same one its renderer gets once it is parked: glProgram.ts.)
    // (A few at once, the computer usable as they compile.)
    fewAtOnce(gl, compilesFor(globalThis.navigator?.hardwareConcurrency ?? 8));
    requestProgram(gl, SHIP_VS, SHIP_FS);
    this.mounds = new MoundBlock(gl);
    this.timingAsked = timing;
    this.timer = timing ? new CardTimer(gl) : null;
    this.kind = kindNow();
    const sources: Record<Drawn, readonly [string, string]> = {
      thing: [thingVs(HEAD, false), fs(KIND.thing)],
      speck: [speckVs(HEAD), fs(KIND.speck)],
      person: [person(), fs(KIND.person)],
      stone: [vs(), fs(KIND.stone)],
      far: landSources(this.kind, 'far'),
      grass: [`${HEAD}${bladeVs(`${ROUND_GLSL}${CORNER_GLSL}${GATE_CORNER_GLSL}`)}`, fs(KIND.grass)],
      card: [`${HEAD}${cardVs(`${ROUND_GLSL}${CORNER_GLSL}${GATE_CORNER_GLSL}`)}`, fs(KIND.card)],
    };
    // (All asked for without waiting: lib/glProgram.ts, the browser compiling them aside, or Firefox in waves; nothing drawn till they are ready.)
    this.main = Object.fromEntries(Object.entries(sources).map(([k, [v, f]]) => [k, this.lazy(v, f)])) as typeof this.main;
    this.depth = Object.fromEntries(Object.entries({ thing: thingVs(HEAD, true), stone: vs(true), person: person(true), grass: `${HEAD}${bladeVs(null)}` }).map(([k, v]) => [k, this.lazy(v, FS_DEPTH)])) as typeof this.depth;
    this.cardDepth = this.lazy(`${HEAD}${cardVs(null)}`, CARD_DEPTH_FS);
    this.nearLandBy = this.lazy(...landSources(this.kind, 'near'));
    this.terrainDepth = this.lazy(TERRAIN_VS(HEAD), FS_DEPTH);
    if (landTrials) for (const trial of [1, 2, 3, 4, 5, 6, 7, 8, 9]) this.trials.push(this.lazy(TERRAIN_VS(HEAD, true, trial === 1 || trial === 2), trial === 4 ? FS_PLAIN : fs(KIND.far, trial)));
    const { mesh, gate } = built();
    this.built = this.solid(mesh, 9);
    this.ofGate = gate;
    this.backdrop = this.lazy(...STAND_GLSL);
    this.turf = new Turf(gl);
    this.tufts = this.lazy(`${HEAD}${TUFT_VS}`, `${HEAD}void main() {}`, TUFT_FEEDBACK);
    this.shadow = { ...this.shadowMap(SHADOWS), key: [], see: [] };
    this.shadow2 = { ...this.shadowMap(FAR_SHADOWS), key: [], see: [] };
    this.shadow3 = { ...this.shadowMap(OWN_SHADOWS), see: [] };
    this.landMap = { ...this.shadowMap(LAND_SHADOWS), key: [], from: [0, 1, 0], chart: [], at: 0, shines: false, whole: false, of: -1 };
    this.landDepths = gl.createSampler()!;
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.NONE]] as const) gl.samplerParameteri(this.landDepths, k, v);
    this.sky = new Sky360(gl, (_, v, f) => this.lazy(v, f));
    this.sunSeen = new SunSeen(gl, (v, f) => this.lazy(v, f));
    this.shafts = new SunShafts(gl, (v, f) => this.lazy(v, f));
    this.aurora = new AuroraPass(gl, (v, f) => this.lazy(v, f), STILL_SKY);
    this.painted = new GroundPaint(gl);
    this.gate = new GateWorld(gl, ([v, f]) => this.lazy(v, f), bloom);
    this.steam = new GlSteam(gl, this.lazy(`${HEAD}${STEAM_VS}`, `${HEAD}${STEAM_FS}`));
    this.terrain = new Terrain(gl, (v, f) => this.lazy(v, f));
    this.holes = holes;
    this.forest = new Forest(gl, (v, f) => this.lazy(v, f));
    const maker = Woods.maker((v, f) => this.lazy(v, f));
    this.woods = new Woods(gl, (v, f) => this.lazy(v, f), maker);
    this.things = new Things(gl, (v, f) => this.lazy(v, f), { thing: this.main.thing, speck: this.main.speck, depth: this.depth.thing }, maker);
    this.kinds.set(kindKey(this.kind), { near: this.nearLandBy, far: this.main.far, relief: null, colour: null });
    this.onceBuf = new OnceBuffers(gl);
  }

  private shadowMap(size: number): Shadow {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, size, size);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { tex, fbo };
  }

  private corners(size: 6 | 9) {
    const gl = this.gl;
    for (let i = 0; i < size / 3; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, size * 4, i * 12);
    }
  }
  private solid(data: Float32Array, size: 6 | 9, triangles?: Uint16Array | Uint32Array): Solid {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffers = [gl.createBuffer()!];
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    this.corners(size);
    if (triangles) {
      buffers.push(gl.createBuffer()!);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    }
    gl.bindVertexArray(null);
    return { vao, buffers, count: triangles?.length ?? data.length / size };
  }

  /** The trunks and rocks near a place, to bump into: where, how wide. */
  near(x: number, z: number): ReturnType<Things['near']> {
    const out = this.things.near(x, z);
    this.woods.near(x, z, 3, (x, z, k, b) => {
      const kept = b.trees.words[k + 1]!;
      out.posts.push({ x, z, r: footOfTree(treeOf(kept)) * bigOf(kept) });
    });
    return out;
  }
  /** Whether all that stands round a place is there, its trees and what lies among them, m: what is drawn from as high as the eye is (from higher none is asked for). */
  thereRound(x: number, z: number, reach: number): boolean {
    return (!this.treesTo || this.woods.thereRound(x, z, reach)) && this.things.thereRound(x, z, reach);
  }
  private use({ p, u }: Made, see: readonly number[]): Made['u'] {
    this.gl.useProgram(p);
    this.gl.uniformMatrix4fv(u.u_see!, false, see);
    return u;
  }
  private person(made: Made, see: readonly number[], v: TrialView) {
    if (!v.model || !v.skin) return;
    // (His bones given from the drawing's origin far out: the view turned to it, farOrigin.ts.)
    const u = this.use(made, seenFrom(see, v.origin ?? null));
    this.gl.uniform2f(u.u_from!, v.aside, v.from);
    // (And where he is seen from: else the air and the light on him are as from as far as the eye is high.)
    if (u.u_eyeAt) this.gl.uniform3fv(u.u_eyeAt, fromIt([v.eye.x, v.eye.y, v.eye.z], v.origin ?? null));
    this.gl.uniform4fv(u.u_bones!, v.skin);
    if (u.u_there) this.gl.uniform1f(u.u_there, v.there ?? 1);
    drawModel(this.gl, v.model);
  }
  private stones(made: Made, see: readonly number[]) {
    const { gl } = this;
    // (The gate stands where the chart is its own: elsewhere it is far.)
    if (!gateHere()) return;
    const up = this.gate.centre - CENTRE;
    this.use(made, up ? times(see, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, up, 0, 1]) : see);
    gl.bindVertexArray(this.built.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.ofGate);
    this.use(made, see);
    if (this.dialled) gl.drawArrays(gl.TRIANGLES, this.ofGate, this.built.count - this.ofGate);
    this.stand(made, see);
  }
  /** The platform or the ramp, where it stands on one. */
  private stand(made: Made, see: readonly number[]) {
    const footing = this.footing;
    if (footing !== 'ramp' && footing !== 'sgc') return;
    const s = (this.stands[footing] ??= this.solid(standMesh(footing), 9));
    this.use(made, see);
    this.gl.bindVertexArray(s.vao);
    this.gl.drawArrays(this.gl.TRIANGLES, 0, s.count);
  }

  /**
   * The puddle jumper, where it is parked (docs/jumper-plan/09-flight.md): drawn only where the chart is the gate's and near the ground, at the level of
   * detail as many pixels as a metre of it takes ask (detail.ts `levelFor`), its picture from the sun made again as needed (glShip.ts `prepare`).
   */
  private parkShip(v: TrialView, bare: boolean) {
    this.shipNow = null;
    // (Wherever it is: it is a thing of its own, carried with the chart as it moves, jumperFly.ts. High up, where nothing near is drawn, still drawn near
    // the eye: flown out of the air, docs/jumper-plan/12 phase 1.)
    if (!v.jumper || v.plain) return;
    const { parked, look } = v.jumper;
    const { centre, radius } = jumperAt(0);
    const [x, y, z] = outOfShip(parked, [centre[0], centre[1] + look.lift, centre[2]]);
    const far = Math.max(0.1, Math.hypot(v.eye.x - x, v.eye.y - y, v.eye.z - z));
    if (bare && far > SHIP_BARE) return;
    this.ship ??= ShipRenderer.inWorld(this.gl);
    this.shipLevel = levelFor((v.focal * v.dpr) / far, this.shipLevel);
    // (Far out, its place given from the drawing's origin, its eye and its views so too: farOrigin.ts.)
    this.ship.prepare(jumperAt(this.shipLevel), v.origin ? { ...parked, at: fromIt(parked.at, v.origin) } : parked, (v.jumper.lit ?? v.light).from, look);
    this.shipNow = { x, y, z, r: radius };
  }

  /**
   * A rock's light (docs/real-sky-plan/11 phase 3): its sun's from wherever it is, as the jumper's out there (`spaceLit`), as much as it sees of it; its
   * planet's on its dark side and its ground as the sky draws its disc (world.ts planetsFrom, `asPlanet`: its finer ground near, else its small one).
   */
  private rockLightOf(v: TrialView, r: RockView): RockLight {
    const s = v.sky.sun;
    const n = Math.hypot(s[0], s[1], s[2]) || 1;
    const k = this.eyeOpen / Math.PI;
    const star = v.globe?.star ?? [1, 1, 1];
    const p = (v.sky.planets ?? []).find((q) => q.moon === r.id);
    return {
      from: [s[0] / n, s[1] / n, -s[2] / n],
      direct: [0, 1, 2].map((i) => star[i]! * k * (v.sky.sunLight ?? 1)) as unknown as V3,
      shine: [0, 1, 2].map((i) => (p?.shine[i] ?? 0) * star[i]! * k) as unknown as V3,
      ground: p?.near?.of ?? p?.ground?.of ?? null,
      mean: p?.mean ?? [0.12, 0.12, 0.12],
    };
  }
  private drawRock(see: readonly number[], r: RockView, v: TrialView) {
    const { eye } = v;
    const px = (2 * r.reach * v.focal * v.dpr) / Math.max(1, Math.hypot(r.at[0] - eye.x, r.at[1] - eye.y, r.at[2] - eye.z));
    // (Timed with the sky, a body of it drawn near: cardTimer.ts. Never drawn within the sky's own timing, whose end this would take.)
    this.timer?.begin('sky');
    (this.rockR ??= new RockRenderer(this.gl)).draw(see, r, [eye.x, eye.y, eye.z], px, this.rockLightOf(v, r));
    this.timer?.end('sky');
  }

  /** The puddle jumper, in the world's light as the land is, as the eye is open (docs/real-sky-plan/05). */
  private drawShip(see: readonly number[], v: TrialView) {
    this.timer?.begin('jumper');
    try {
      this.shipDrawn(see, v);
    } finally {
      this.timer?.end('jumper');
    }
  }
  private shipDrawn(see: readonly number[], v: TrialView) {
    const { eye } = v;
    // (Lit by the sky's light from above as much as there is air over it: high up, none of the day's sky on it nor in its glass; the planet's from below kept.)
    const skyShare = v.jumper?.sky ?? 1;
    const light = v.jumper?.lit ?? v.light;
    const o = v.origin ?? null;
    this.ship!.drawIn(seenFrom(see, o), { at: fromIt([eye.x, eye.y, eye.z], o), right: this.eyeWays[0], up: this.eyeWays[1] }, { ...light, ambient: light.ambient.map((c) => c * skyShare) as unknown as [number, number, number], adapt: this.sky.adapt, cd: this.eyeOpen > 0 ? this.eyeOpen / SUN_CD : 0 }, o);
  }

  /** What the eye sees, the nearest first; `within`, `beyond`: only what is so near, or farther, m; `range`, the share of the depth it is drawn into. */
  private all(see: readonly number[], planes: readonly Plane[], v: TrialView, within = Infinity, beyond = 0, lens: readonly number[] | null = null, range: readonly [number, number] = [0, 1]) {
    const { eye } = v;
    const off = (p: Ball) => Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z);
    const isIn = (p: Ball) => off(p) - p.r < within && off(p) + p.r > beyond && isSeen(planes, p.x, p.y, p.z, p.r);
    if (!v.eyes && beyond < 12) this.person(this.main.person, see, v);
    this.timer?.begin('gate');
    if (!this.bare && gateHere() && isIn(STONES)) this.gate.draw(see, [eye.x, eye.y, eye.z], v.focal * v.dpr, this.canvas.width, this.canvas.height, v.light, this.dialled);
    if (!this.bare && gateHere() && isIn(STONES)) this.stand(this.main.stone, see);
    this.timer?.end('gate');
    // (In the world's light as the land is, as the eye is open: docs/real-sky-plan/05.)
    // (The small moons near enough, as the rocks they are, in the scene's own depth: the land hides them and they the land, docs/real-sky-plan/11 phase 3.)
    for (const r of this.rocksIn) if (isIn({ x: r.at[0], y: r.at[1], z: r.at[2], r: r.reach })) this.drawRock(see, r, v);
    if (this.shipNow && isIn(this.shipNow)) {
      this.drawShip(see, v);
      // (Its HUD on its dashboard, drawn once all the rest is: hudPasses.)
      if (v.jumper) this.hudPasses.push({ see, range, parked: v.jumper.parked, lift: v.jumper.look.lift });
    }
    if (v.plain) return;
    // (What lies and grows among the trees, then the grass; the trees: each once, whatever its level, in each range of the depth that has some.)
    if (beyond < this.thingsTo) {
      this.timer?.begin('things');
      this.things.draw(see, this.terrain, { now: performance.now(), within, beyond });
      this.timer?.end('things');
    }
    if (!this.bare) this.nearGrass(see, within, beyond);
    if (beyond < this.treesTo) {
      const runs = this.woods.inView(within, beyond);
      this.timer?.begin('trees');
      this.forest.draw(see, [eye.x, eye.y, eye.z], this.woods, runs, this.terrain, { zoom: this.zoom, reach: this.treesTo, now: performance.now(), within, beyond, seen: (x, y, z, r) => isSeen(planes, x, y, z, r) });
      this.timer?.end('trees');
    }
    // (The land in each range that reaches past the near one, as far as it goes: its lens.)
    if (!lens) return;
    this.farLand(lens, within);
  }

  private farSeen: { turn: readonly number[]; eye: TrialView['eye'] } | null = null;
  /** How far the land is drawn in detail, this beat, and what follows from it. */
  private detail: Detail = DETAIL_DEFAULTS;
  /**
   * The ground's colour at the gate's foot and the DHD's, as the land draws it there (glTrial.ts nearGround: its earth, some of its grass; cover.ts tones
   * now, mixed by its covers' shares, its north's and its south's): what their feet take (foot.ts; the owner, 2026-12-13: "it must match the ground's colors").
   */
  /** What the land round the eye reflects (landAround), this beat. */
  private around: V3 = [0.15, 0.15, 0.15];
  /**
   * What the land round a place reflects of the light, colour by colour (light.ts reflects): its covers there by their shares (land.ts coversAt), each its
   * ground as the land draws it (foot.ts landsGround: its grass over its soil, its woods' litter, its rock, its snow) in its tones now, its woods' canopy
   * over as much of it as they cover (land.ts woodedAt). What the eye meters the land by, and what its sunlit ground sends back into the shade. Before,
   * the world's palette on the whole, whatever stood round the eye: a desert's sand metered as a meadow (docs/real-sky-plan/05).
   */
  private landAround(x: number, z: number, floor: readonly number[], rock: readonly number[]): V3 {
    const y = groundAt(x, z);
    const { shares, north } = coversAt(x, z, y, 0);
    const wooded = Math.min(1, Math.max(0, woodedAt(x, z, y)));
    const tone = (cover: number, t: number, c: number) => north * this.tones[(cover * TONES_EACH + t) * 3 + c]! + (1 - north) * this.tones[((N_COVERS + cover) * TONES_EACH + t) * 3 + c]!;
    const [ground, canopy] = [[0, 0, 0], [0, 0, 0]];
    let woods = 0;
    for (let i = 0; i < N_COVERS; i++) {
      const s = shares[i]!;
      if (!(s > 0)) continue;
      const lays = landsGround(COVERS[i]!);
      const w = s * WOODED[COVERS[i]!];
      woods += w;
      for (let c = 0; c < 3; c++) {
        const [soil, grass] = [tone(i, 2, c), tone(i, 0, c)];
        ground[c]! += s * (lays === 'litter' ? 0.6 * floor[c]! + 0.4 * soil : lays === 'grass' ? 0.2 * soil + 0.8 * grass : lays === 'rock' ? rock[c]! : lays === 'snow' ? 0.93 : soil);
        canopy[c]! += w * tone(i, 1, c);
      }
    }
    return ground.map((g, c) => reflects(Math.min(1, Math.max(0, g + ((woods > 0 ? canopy[c]! / woods : g) - g) * wooded)))) as unknown as V3;
  }
  private groundAtGate(floor: readonly number[], rock: readonly number[], grass: readonly number[]): readonly [number, number, number] {
    // (Its covers there, land.ts coversAt: asked each beat, a few reads of the land; kept, they might be the world's before it was made.)
    const { shares, north } = coversAt(0, 0, 0, 0);
    const out: [number, number, number] = [0, 0, 0];
    const aged: [number, number, number] = [0, 0, 0];
    const moss: [number, number, number] = [0, 0, 0];
    const tone = (cover: number, t: number, c: number) => north * this.tones[(cover * TONES_EACH + t) * 3 + c]! + (1 - north) * this.tones[((N_COVERS + cover) * TONES_EACH + t) * 3 + c]!;
    for (let i = 0; i < N_COVERS; i++) {
      if (!(shares[i]! > 0)) continue;
      // (The ground the land draws for its cover there, foot.ts landsGround: not a rock's foot's, footMaterial, which on a cold desert had taken its rocks'
      // scree, paler than the soil the land draws there.)
      const lays = landsGround(COVERS[i]!);
      for (let c = 0; c < 3; c++) {
        const [soil, grass] = [tone(i, 2, c), tone(i, 0, c)];
        const ground = lays === 'litter' ? 0.6 * floor[c]! + 0.4 * soil : lays === 'grass' ? 0.6 * soil + 0.4 * grass : lays === 'rock' ? rock[c]! : lays === 'snow' ? 0.93 : soil;
        out[c]! += shares[i]! * ground;
      }
      // (What its years laid on the gate and the DHD, as on its rocks: rocks/paint.ts GROWS, moss and lichens where anything lives, glThings.ts LIVES; its moss
      // the green of its grass, darker: its covers' grass tones turn with the season, and moss stays green.)
      const g = GROWS[COVERS[i]!];
      const lives = Math.min(1, BODY.habitability / LIVES);
      [g.moss * lives, g.lichen * lives, g.varnish].forEach((v, k) => (aged[k]! += shares[i]! * v));
      for (let c = 0; c < 3; c++) moss[c]! += shares[i]! * 0.75 * grass[c]!;
    }
    this.gate.aged = aged;
    this.gate.moss = moss;
    return out;
  }
  private nearGround = nearOf(DETAIL_DEFAULTS.near);
  /** Nothing of the land but its shape is drawn. */
  private bare = false;
  /** The puddle jumper's renderer, in this context (made the first time it is there); the level of detail it is drawn at; its sphere this beat (none: not drawn). */
  private ship: ShipRenderer | null = null;
  /** The jumper's HUD on its dashboard (glHudPane.ts); how bright it is this beat. */
  private huds: HudPanes | null = null;
  /** The jumper's nav on its dashboard (glNavPane.ts); how its frame was last seen, and lifted, and the card's side: for the mouse (`navAt`). */
  private navs: NavPanes | null = null;
  private navSeen: { view: number[]; lift: number } | null = null;
  /** Its target on its windshield (glNavMark.ts). */
  private marks: NavMark | null = null;
  /** Where on the jumper's nav's picture (px) a point of the view is (CSS px, of a view so big), as it was last drawn; none off it (glNavPane.ts navPoint). */
  navAt(x: number, y: number, w: number, h: number): { x: number; y: number } | null {
    const seen = this.navSeen;
    return seen && navPoint(seen.view, seen.lift, { x: (2 * x) / w - 1, y: 1 - (2 * y) / h });
  }
  /** Which of its dimmers (ships/controls.ts DIMMERS) is under a place on the view (CSS px), if one is: within its knob, or `DIMMER_REACH` px of it. */
  dimmerAt(x: number, y: number, w: number, h: number): number | null {
    const seen = this.shipSeen;
    if (!seen) return null;
    const onView = (p: readonly number[]) => {
      const m = seen.view;
      const c = [0, 1, 2, 3].map((r) => m[r]! * p[0]! + m[4 + r]! * (p[1]! + seen.lift) + m[8 + r]! * p[2]! + m[12 + r]!);
      return c[3]! > 0 ? { x: ((c[0]! / c[3]! + 1) / 2) * w, y: ((1 - c[1]! / c[3]!) / 2) * h } : null;
    };
    let best: { k: number; d: number } | null = null;
    DIMMER_SPOTS.forEach(({ at, across }, k) => {
      const [mid, edge] = [onView(at), onView(at.map((v, i) => v + across[i]! * DIMMERS.r))];
      if (!mid || !edge) return;
      const d = Math.hypot(mid.x - x, mid.y - y);
      if (d <= Math.max(DIMMER_REACH, Math.hypot(edge.x - mid.x, edge.y - mid.y)) && (!best || d < best.d)) best = { k, d };
    });
    return (best as { k: number } | null)?.k ?? null;
  }
  /** How the jumper's cockpit was seen this frame, for the mouse (its dimmers). */
  private shipSeen: { view: number[]; lift: number } | null = null;
  private hudBright = 1;
  private hudSeen = 1;
  /** Where the jumper was drawn this frame, its HUD drawn there once all the rest is: through what it sees, into its share of the depth. */
  private hudPasses: { see: readonly number[]; range: readonly [number, number]; parked: Parked; lift: number }[] = [];
  private shipLevel: Level = 0;
  private shipNow: Ball | null = null;
  /** Its headlight's pool, for the eye's meter, and when it was last read, ms. */
  private readonly beamMeter = new BeamMeter();
  private beamAt = 0;
  /** The small moons' renderer (glRock.ts); those drawn in the scene's own depth this beat (`all`), the land's reach holding them. */
  private rockR: RockRenderer | null = null;
  private rocksIn: RockView[] = [];
  /** The eye's right and up this beat, on the chart. */
  private eyeWays: readonly [V3, V3] = [[1, 0, 0], [0, 1, 0]];

  /** The grass near by. */
  private nearGrass(see: readonly number[], within: number, beyond: number) {
    this.timer?.begin('grass');
    this.use(this.main.grass, see);
    this.turf.draw(within, beyond);
    this.turf.far.draw({ u: this.use(this.main.card, see) }, within, beyond);
    this.timer?.end('grass');
  }

  private farLand(lens: readonly number[], within = Infinity) {
    // (Coloured once a pixel: laid into the view by its pieces, the card's samples deciding its edges; smoothed by a filter, laid in after the halves.)
    if (this.onceNow.once && this.onceNow.smooth) return;
    this.terrainBy(this.onceNow.once ? this.onceMade!.copy : (this.trials[this.landTrial - 1] ?? null), lens, within);
  }

  /**
   * The terrain's pieces drawn by `made` in one range of the depth: as far as it goes, as far off as its far end is at the window's corners, `within`
   * (the terrain's pieces sorted by how near they come, not by their depth: a piece off to the side, farther than the range's end but not as deep,
   * fell between the ranges, the sky showing through it from space: the owner's screenshots, 2026-12-10), or its lens's far end.
   */
  private terrainBy(made: Made | null, lens: readonly number[], within: number) {
    const upTo = Number.isFinite(within) ? within : lens[14]! / (lens[10]! + 1);
    // (None: the land's own two, its near pieces' then its far ones', landParts.ts.)
    for (const [by, part] of made ? ([[made, 'both']] as const) : ([[this.nearLandBy, 'near'], [this.main.far, 'far']] as const)) {
      const u = this.use(by, times(lens, this.farSeen!.turn));
      this.timer?.begin('land');
      this.terrain.draw(u, upTo, part);
      this.timer?.end('land');
    }
  }

  /**
   * The land coloured once a pixel (glLandOnce.ts), before it is laid into the view: step 1, its own program at one sample a pixel into A; step 2, its
   * pieces into G, the edges' squares marked, its colour once a pixel (B), those squares on their own triangles (E). Then, smoothed by a filter, the
   * sky behind it. In the two halves of the depth as the view has them (`halves`: each lens and how far it reaches).
   */
  private landOnce(halves: readonly (readonly [readonly number[], number])[], w: number, h: number, sky: () => void) {
    const gl = this.gl;
    const buf = this.onceBuf!;
    const made = this.onceMade!;
    const { once, smooth } = this.onceNow;
    const both = (m: Made | null) =>
      halves.forEach(([lens, within], k) => {
        gl.depthRange(k / 2, k === halves.length - 1 ? this.deepest : (k + 1) / 2);
        this.terrainBy(m, lens, within);
      });
    gl.viewport(0, 0, w, h);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
    gl.enable(gl.STENCIL_TEST);
    gl.stencilMask(0xff);
    gl.stencilFunc(gl.ALWAYS, 1, 0xff);
    gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
    if (once === 2) {
      buf.bindG();
      for (let i = 0; i <= 4; i++) gl.clearBufferuiv(gl.COLOR, i, [0, 0, 0, 0]);
      gl.clearBufferfi(gl.DEPTH_STENCIL, 0, 1, 0);
      both(made.pack);
      buf.bindA();
      gl.clearBufferfv(gl.COLOR, 0, [0, 0, 0, 0]);
      gl.depthRange(0, 1);
      gl.disable(gl.DEPTH_TEST);
      gl.bindVertexArray(null);
      this.timer?.begin('land');
      // (The squares that cross an edge: 2.)
      gl.colorMask(false, false, false, false);
      gl.stencilFunc(gl.ALWAYS, 2, 0xff);
      gl.useProgram(made.classify.p);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.colorMask(true, true, true, true);
      // (The rest of the land, once a pixel: its relief, then its colour.)
      gl.stencilFunc(gl.EQUAL, 1, 0xff);
      gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);
      buf.bindN();
      gl.useProgram(made.relief.p);
      this.terrain.frameFor(made.relief.u);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      buf.bindA();
      gl.useProgram(made.colour.p);
      this.terrain.frameFor(made.colour.u);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      this.timer?.end('land');
      // (The edges' squares on their own triangles, a hair nearer than G's depth, so that its own nearest passes and nothing behind it.)
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(false);
      gl.enable(gl.POLYGON_OFFSET_FILL);
      gl.polygonOffset(-1, -2);
      gl.stencilFunc(gl.EQUAL, 2, 0xff);
      both(null);
      gl.disable(gl.POLYGON_OFFSET_FILL);
      gl.depthMask(true);
    } else {
      buf.bindA();
      gl.clearBufferfv(gl.COLOR, 0, [0, 0, 0, 0]);
      gl.clearBufferfi(gl.DEPTH_STENCIL, 0, 1, 0);
      both(this.trials[this.landTrial - 1] ?? null);
    }
    gl.disable(gl.STENCIL_TEST);
    gl.depthRange(0, 1);
    if (smooth) sky();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    buf.bindTextures();
  }

  /** How many beats the far one of the near shadows has waited for the near one (`shade`). */
  private farStale = 0;
  /** What stands in the light's way. Near and far, drawn again only once one has gone some way, or the sun has, or the land there is new; whoever walks, each beat. */
  private shade(v: TrialView, back: readonly number[]) {
    const gl = this.gl;
    const flat = Math.hypot(back[0]!, back[2]!);
    const right = flat > 1e-3 ? [back[2]! / flat, 0, -back[0]! / flat] : [1, 0, 0];
    const top = [back[1]! * right[2]!, back[2]! * right[0]! - back[0]! * right[2]!, -back[1]! * right[0]!];
    const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
    const seenBy = (at: readonly number[], reach: number, texels: number, deep: number) => {
      const texel = (2 * reach) / texels;
      const held = (a: readonly number[]) => Math.round(dot(a, at) / texel) * texel;
      return [...[0, 1, 2].flatMap((i) => [right[i]! / reach, top[i]! / reach, -back[i]! / deep, 0]), -held(right) / reach, -held(top) / reach, dot(back, at) / deep, 1];
    };
    const into = (s: Shadow, size: number) => {
      gl.bindFramebuffer(gl.FRAMEBUFFER, s.fbo);
      gl.viewport(0, 0, size, size);
      gl.clear(gl.DEPTH_BUFFER_BIT);
    };
    /** Whether what is in a ball may cast a shadow on what is so far round a place, or stand there. */
    const casts = (p: Ball, at: readonly number[], to: number, deep: number) => {
      const d = [p.x - at[0]!, p.y - at[1]!, p.z - at[2]!];
      return Math.abs(dot(d, right)) < to + p.r && Math.abs(dot(d, top)) < to + p.r && Math.abs(dot(d, back)) < deep + p.r;
    };
    const isOld = (key: readonly number[], at: readonly number[], by: number, rest: readonly number[]) => key.length === 0 || Math.hypot(at[0]! - key[0]!, at[1]! - key[1]!, at[2]! - key[2]!) > by || rest.some((c, i) => c !== key[3 + i]);
    const shines = Math.max(...v.light.direct) > 0.004 ? 1 : 0;
    const reach = 30 + (v.up > 0.5 ? 60 * v.up : 0) + 190 * v.map;
    const ahead = 14 * Math.max(0, 1 - v.up);
    const near = [v.round.x - ahead * Math.sin(v.eye.yaw), v.round.y, v.round.z - ahead * Math.cos(v.eye.yaw)];
    const spare = reach * 0.1;
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1.2, 2);
    const [s1, s2, s3] = [this.shadow, this.shadow2, this.shadow3];
    // (The far ones wait until all the land is made.)
    const stage = (v.plain ? 10 : 0) + ['buried', 'ramp', 'sgc', 'floor'].indexOf(this.footing);
    // (The puddle jumper's shadow too, where it stands: made again as it moves, its ramp, its pods, its door or its weapon bays, or as it is drawn finer or coarser.)
    const j = this.shipNow && v.jumper;
    const ship = j ? [...j.parked.at, j.parked.yaw, j.look.turn, j.look.pods, j.look.door, j.look.weapons, this.shipLevel] : [];
    const casting = (see: readonly number[], at: readonly number[], to: number, deep: number) => {
      if (this.shipNow && casts(this.shipNow, at, to, deep)) this.ship!.cast(seenFrom(see, v.origin ?? null));
    };
    const rest = [...back, reach, shines, stage, this.forest.ready ? this.woods.changedNear : -1, this.things.changedNear, ...ship];
    const drawn = isOld(s1.key, near, spare, rest);
    if (drawn) {
      s1.key = [...near, ...rest];
      s1.see = seenBy(near, reach + spare, SHADOWS, 150);
      into(s1, SHADOWS);
      if (shines) {
        if (!v.plain) this.things.cast(s1.see, [near[0]!, near[1]!, near[2]!], reach + spare + 8, false);
        this.stones(this.depth.stone, s1.see);
        this.forest.shade(s1.see, this.woods, performance.now(), { at: [near[0]!, near[1]!, near[2]!], reach: reach + spare + 8 });
        casting(s1.see, near, reach + spare, 150);
      }
    }
    const far = Math.max(FAR_REACH, reach * 1.5);
    const round = [v.round.x, v.round.y, v.round.z];
    const rest2 = [...back, far, shines, v.plain ? 1 : 0, this.forest.ready ? this.woods.changedNear : -1, this.things.changedNear, ...ship];
    // (Never both at one beat, but at first, and now and then where the near one is made again at every beat: as the jumper moves, the far one was never, its own.)
    const stale = isOld(s2.key, round, 9, rest2);
    this.farStale = stale && drawn ? this.farStale + 1 : 0;
    if (s2.key.length === 0 || (stale && (!drawn || this.farStale >= FAR_SHADE_WAITS))) {
      this.farStale = 0;
      s2.key = [...round, ...rest2];
      s2.see = seenBy(round, far, FAR_SHADOWS, 420);
      into(s2, FAR_SHADOWS);
      if (shines) {
        if (!v.plain) this.things.cast(s2.see, [round[0]!, round[1]!, round[2]!], far, true);
        this.forest.shade(s2.see, this.woods, performance.now(), { runs: this.woods.patches((x, y, z, r) => casts({ x, y, z, r }, round, far, 420)) });
        casting(s2.see, round, far, 420);
      }
    }
    s3.see = seenBy([v.who.x, v.who.y + 1, v.who.z], OWN_REACH, OWN_SHADOWS, OWN_DEEP);
    into(s3, OWN_SHADOWS);
    if (shines) this.person(this.depth.person, s3.see, v);
    gl.disable(gl.POLYGON_OFFSET_FILL);
  }

  /**
   * The land's own shadow (docs/PLANET_TERRAIN_PLAN.md phase 7): the terrain seen from the sun so far round the ground under the eye (Graphics, detail.ts
   * `shadow`; none at 0), from any height, made again once that has gone 1.5 km, or the sun as far as moves a mountain's shadow by one of its texels (landShadeTurn), or the chart moved (`moved`); its box held to its texels on the chart, so that its edges
   * stay where they are as one goes. Looked up from the eye (`landSee`): the terrain as it is drawn, what stands at its vertices (glsl.ts round_).
   */
  private landShade(v: TrialView, back: readonly number[]) {
    const s = this.landMap;
    // (Less and less from high up, where its box would be a square of shadows on land that has none.)
    const reaches = Math.max(1, (v.detail ?? DETAIL_DEFAULTS).shadow * 1000);
    this.landShades = 1 - smooth(LAND_SHADES_TO[0] * reaches, LAND_SHADES_TO[1] * reaches, Math.max(0, v.eye.y - globeHeight(v.eye.x, v.eye.z)));
    const eye = [v.eye.x, v.eye.y, v.eye.z];
    const under = [v.eye.x, globeHeight(v.eye.x, v.eye.z), v.eye.z];
    const at = (e: readonly number[]) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, e[0]!, e[1]!, e[2]!, 1];
    const reach = (v.detail ?? DETAIL_DEFAULTS).shadow * 1000;
    if (!this.terrainDepth.p || reach <= 0) {
      this.terrain.shadowCount = 0;
      return void (this.landSee = null);
    }
    const shines = Math.max(...v.light.direct) > 0.004 && back[1]! > 0;
    const rest = [shines ? 1 : 0, reach];
    // (No finer than a pixel of the view is there, from high up.)
    const pixel = Math.max(0, eye[1]! - under[1]!) / Math.max(1, v.focal * v.dpr);
    const turned = turnedFrom(s.from, back) > landShadeTurn(back[1]!, Math.max((2 * reach) / LAND_SHADOWS, pixel));
    // (Made again while the land round one is still being made: what it has so far, a quarter of a second apart.)
    // (None waiting, and some drawn: at first none is asked for yet.)
    // (Of the pieces it is drawn from alone: the finest, under one, always some on their way as one flies low and fast, it was made again from half of them four times
    // a second, its shadows flickering: the owner's video, 2026-12-15.)
    const whole = this.terrain.counts.broad === 0 && this.terrain.counts.quarters > 0;
    // (Or what its pieces are has changed since, finer ones come, and all are there: drawn once from the coarse ones of a place just come to, whole land stood
    // in their shadow for as long as one stayed there, black: seen on a moon, 2026-12-15.)
    const old = s.key.length === 0 || !s.whole || (s.of !== this.terrain.broad && whole) || Math.hypot(under[0]! - s.key[0]!, under[1]! - s.key[1]!, under[2]! - s.key[2]!) > 1500 || rest.some((c, i) => c !== s.key[3 + i]);
    // (For the sun's turning at once, but for a beat or two between: near the day's edge its shadows go fast.)
    const since = performance.now() - s.at;
    if ((old && since > 250) || (turned && s.whole && since > LAND_SHADE_EVERY)) {
      const gl = this.gl;
      [s.key, s.from, s.at, s.shines, s.whole, s.of] = [[...under, ...rest], [back[0]!, back[1]!, back[2]!], performance.now(), shines, whole, this.terrain.broad];
      const flat = Math.hypot(back[0]!, back[2]!);
      const right = flat > 1e-3 ? [back[2]! / flat, 0, -back[0]! / flat] : [1, 0, 0];
      const top = [back[1]! * right[2]!, back[2]! * right[0]! - back[0]! * right[2]!, -back[1]! * right[0]!];
      const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
      const texel = (2 * reach) / LAND_SHADOWS;
      const held = (a: readonly number[]) => Math.round(dot(a, under) / texel) * texel;
      s.chart = [...[0, 1, 2].flatMap((i) => [right[i]! / reach, top[i]! / reach, -back[i]! / reach, 0]), -held(right) / reach, -held(top) / reach, dot(back, under) / reach, 1];
      gl.bindFramebuffer(gl.FRAMEBUFFER, s.fbo);
      gl.viewport(0, 0, LAND_SHADOWS, LAND_SHADOWS);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      if (shines) {
        gl.enable(gl.DEPTH_TEST);
        gl.depthMask(true);
        gl.enable(gl.POLYGON_OFFSET_FILL);
        gl.polygonOffset(1.5, 3);
        const light = times(s.chart, at(eye));
        this.terrain.shadow(this.use(this.terrainDepth, light), light);
        gl.disable(gl.POLYGON_OFFSET_FILL);
      }
    }
    this.landSee = s.shines && s.chart.length === 16 ? times(s.chart, at(eye)) : null;
  }
  /** The land's own shadow's map, its box on the chart, when and for what it was made; from the eye to it this beat (none: none). */
  private landMap: Shadow & { key: number[]; from: readonly number[]; chart: number[]; at: number; shines: boolean; whole: boolean; /** Its pieces' version then (glTerrain.ts). */ of: number };
  /** How much of it shows from so high (LAND_SHADES_TO). */
  private landShades = 1;
  /** The way the near shadows' light comes from, as they were last drawn for it (SHADE_TURN). */
  private shadeFrom: V3 | null = null;
  private landSee: number[] | null = null;
  private landDepths: WebGLSampler;

  /** His flashlight's numbers, which every program of the scene reads (torch.ts). */
  private readonly torch: TorchBlock;
  /** The gate's lamps' numbers, which every program of the scene reads (lamps.ts). */
  private readonly gateLamps: GateBlock;
  private readonly lava = new LavaLight();
  private readonly steam: GlSteam;
  private lavaNow: ReturnType<LavaLight['seen']> = [];
  /** The near rocks' lips, seen in depth by the land (mounds.ts). */
  private readonly mounds: MoundBlock;

  /** The sky's light worked out on the processor, where the card draws no floats (skyLight.ts's twin), by the body's height to the hundredth of its sine. */
  private skyTwin: { air: GlobeNow['air']; many: ReturnType<typeof manyTable>; at: Map<number, V3> } | null = null;
  /** The land's last light, its air's, and for how many beats it has been held for another's (`starLit`). */
  private litWas: { air: GlobeNow['air']; lit: LandLight; held: number } | null = null;
  /** The land's light this beat, and its parts, for the shot helper (landShot.light). */
  lightNow: unknown = null;
  /** How open the eye is this beat (its exposure and adaptation: starLight's `eye`), for what lights itself (the puddle jumper's lamps). */
  private eyeOpen = 0;
  /** The light on the land from its star and its brightest moon through its own air, where the eye is (light.ts starLight). */
  private starLit(v: TrialView, eye: number): LandLight | null {
    const globe = v.globe;
    if (!globe || !v.sky) return null;
    const air = globe.air;
    // (Another world placed in this one's stead, in place (docs/ONE_SYSTEM_PLAN.md phase 3): its air's light on the land is the sky's to make on the
    // card, in a few beats; till then the light the land had, not the twin of it worked out here at once, half a second (scripts' switch timing, 2026-12-15).
    // A page that opens has had none: the twin. One whose card never makes it: the twin, after HELD_LIGHT beats.)
    const was = this.litWas;
    if (was && was.air !== air && was.held < HELD_LIGHT && !this.sky.skyLightOn(air, 0, 0)) {
      was.held++;
      return was.lit;
    }
    const high = Math.max(0, groundAt(v.eye.x, v.eye.z) - (planetMade()?.sea ?? -320)) / GLOBE;
    const sky = (sine: number): V3 => {
      const seen = this.sky.skyLightOn(air, high, sine);
      if (seen) return seen;
      if (this.skyTwin?.air !== air) this.skyTwin = { air, many: manyTable(air), at: new Map() };
      const key = Math.round(sine * 100);
      const twin = this.skyTwin;
      if (!twin.at.has(key)) twin.at.set(key, skyLightAt(air, 0, key / 100, twin.many));
      return twin.at.get(key)!;
    };
    // (Every other body, its way where the eye is, as the sky has it: its moons, its giant, its other suns (from the planet's middle, its z the sky's ahead, else).)
    const sky_ = v.sky;
    const bodies = globe.bodyLights.map((b) => ({ at: (b.kind === 'moon' ? sky_.moons[b.which]?.at : b.kind === 'giant' ? sky_.giant?.at : b.kind === 'sun' ? sky_.suns?.[b.which]?.at : null) ?? ([b.at[0], b.at[1], -b.at[2]] as V3), light: b.light }));
    const lit = starLight({ sun: v.sky.sun, bodies, star: globe.star, eclipsed: v.sky.eclipsed, through: (sine) => sunOnLand(air, high, sine, (planetMade()?.map.kit?.noWater ?? 0) > 0.5), sky, eye, night: globe.night });
    // (Through the weather's fog and dust over the eye: air.ts mistVeil, as starLitAt.)
    const out = { ...lit, ...mistVeil(mistAtEye(globe.mist, v.eye.y), lit) };
    this.litWas = { air, lit: out, held: 0 };
    return out;
  }

  /**
   * The light on the puddle jumper out of its world's air (docs/jumper-plan/12 phase 2; the owner, of it far out: "It works it's jus very dark"): the sun's
   * own, as strong as it is where it is (space.ts sunFrom, the sky's `sunLight`), from wherever it is, as much as it sees of it (the owner: "The sun
   * should light anything, anywhere in the system as long as it has direct line of sight with it": jumperSpace.ts sunShown); no sky's; from below, the planet's light as the land under it sends it up (`land`, light.ts groundLight), as much as the
   * planet fills its view (its radius over its distance, squared). Before, the land's under it: dark wherever that land had its night.
   */
  private spaceLit(v: TrialView, eye: number, land: LandLight): LandLight | null {
    const globe = v.globe;
    if (!globe || !v.sky || !v.aloft) return null;
    const s = v.sky.sun;
    const r = GLOBE + v.aloft.y;
    const k = (eye / Math.PI) * (v.sky.sunLight ?? 1) * (v.jumper?.sun ?? 1);
    const fill = (GLOBE / r) ** 2;
    const n = Math.hypot(s[0], s[1], s[2]) || 1;
    return {
      from: [s[0] / n, s[1] / n, -s[2] / n],
      direct: globe.star.map((c) => c * k) as unknown as V3,
      ambient: [0, 0, 0],
      wash: { color: [0, 0, 0], amount: 0 },
      ground: (land.ground ?? groundLight(land, this.around)).map((c) => c * fill) as unknown as V3,
    };
  }

  draw(view: TrialView) {
    // (The land lit by its star, and its brightest moon, through its own air, counted as the eye is open now (its exposure and adaptation, as the
    // sky's): light.ts starLight, docs/real-sky-plan/05 phase 2. Before, the 2D game's land's light, its shade tinted by the real sky's colour. Before its
    // planet's air is known, its first beat, as the view came.)
    const eye = (view.globe?.exposure ?? 0) * this.sky.adapt;
    this.eyeOpen = eye;
    const lit = this.starLit(view, eye) ?? view.light;
    // (What the land round the eye reflects: what the eye meters it by, and what its sunlit ground sends back into the shade, light.ts groundLight.)
    this.around = this.landAround(view.eye.x, view.eye.z, view.colors.floor, view.colors.rock);
    // (The puddle jumper's cabin lamps dimmed by the light outside, lux on level ground: jumperHere.ts lampsDim.)
    // (Out of its air, space's light on it, the sun's from wherever it is: spaceLit.)
    const landStar = this.starLit(view, 1);
    const star = view.jumper?.out && landStar ? (this.spaceLit(view, 1, landStar) ?? landStar) : landStar;
    const lux = (c: V3) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    const outside = star ? SUN_CD * Math.PI * (lux(star.direct) * (view.jumper?.out ? 1 : Math.max(0, star.from[1])) + lux(star.ambient)) : Infinity;
    const dim = lampsDim(outside);
    // (Its cockpit's lamps and console lower still while it is flown: jumperHere.ts lampsDim.)
    // (From when one sits down to fly it, by degrees: jumperHere.ts flownOn.)
    const flown = view.jumper?.flown ?? (view.jumper?.flies ? 1 : 0);
    const cockpit = dimFlown(dim, lampsDim(outside, true), flown);
    // (Flown, its panels and strips apart from its lamps overhead: at night its only light, jumperHere.ts panelsDim.)
    const panels = dimFlown(dim, panelsDim(outside), flown);
    // (Its HUD as bright as its panels, never so dim as they: its picture drawn again as it changes.)
    this.hudBright = 0.35 + 0.65 * Math.sqrt(panels);
    // (Its holographic panels' dimmer, the third, its HUD and its nav: as it is turned down, they fade till they are gone, never darker. ships/controls.ts DIMMERS.)
    this.hudSeen = hudSeen(view.jumper?.look.dials?.[2]);
    if (view.jumper?.hud) (this.huds ??= new HudPanes(this.gl)).prepare(view.jumper.hud.data, view.jumper.hud.show, performance.now());
    else this.huds?.prepare(null, null, performance.now());
    if (view.jumper?.nav) (this.navs ??= new NavPanes(this.gl)).prepare(view.jumper.nav.show);
    else this.navs?.prepare(null);
    if (view.jumper?.mark) (this.marks ??= new NavMark(this.gl)).prepare(view.jumper.mark);
    else this.marks?.prepare(null);
    const landLit = { ...lit, ground: groundLight(lit, this.around) };
    const shipLit = view.jumper?.out ? this.spaceLit(view, eye, landLit) : null;
    const dimmed = (look: ShipLook) => {
      const desk = panels * dimmerShare(look.dials?.[1], DIMMED.panels);
      return {
        power: { cockpit: look.power.cockpit * cockpit * dimmerShare(look.dials?.[0], DIMMED.lamps), aft: look.power.aft * dim },
        panels: { sides: (look.panels?.sides ?? look.power.cockpit) * desk, dash: (look.panels?.dash ?? look.power.cockpit) * desk },
      };
    };
    const jumper = view.jumper && { ...view.jumper, look: { ...view.jumper.look, ...dimmed(view.jumper.look) }, ...(shipLit ? { lit: shipLit } : {}) };
    const v: TrialView = { ...view, light: landLit, jumper };
    // (What the land round the eye reflects on the whole, for the eye's meter: landAround.)
    this.sky.landReflects = 0.2126 * this.around[0] + 0.7152 * this.around[1] + 0.0722 * this.around[2];
    // (In the puddle jumper's cabin, the eye metered by its light: jumperHere.ts cabinFor.)
    // (As lit as it is about to be: its lamps coming on, the eye closes with them, not after, or they dazzled and then dimmed; the owner's video, 2026-12-16.)
    const soon = view.jumper && dimmed({ ...view.jumper.look, ...view.jumper.soon });
    this.sky.room = jumper && soon ? { ...cabinFor(jumper.parked, soon.power, view.eye, Math.max(soon.panels.sides, soon.panels.dash), flown), lighting: soon.power.aft > jumper.look.power.aft || soon.power.cockpit > jumper.look.power.cockpit } : { share: 0, lux: 0, day: 0 };
    this.lightNow = { light: v.light, star, eye, sun: view.sky?.sun, moons: view.globe?.bodyLights.map((m) => ({ ...m, up: m.kind === 'moon' ? view.sky?.moons[m.which]?.at[1] : m.kind === 'giant' ? view.sky?.giant?.at[1] : m.kind === 'sun' ? view.sky?.suns?.[m.which]?.at[1] : m.at[1] })) };
    const [w, h] = [Math.round(v.width * v.dpr), Math.round(v.height * v.dpr)];
    if (this.canvas.width !== w || this.canvas.height !== h) Object.assign(this.canvas, { width: w, height: h });
    // (Its programs ready, and its trees grown: nothing stands in for them. A worker that never answers is not waited for.)
    if (!this.settled() || (!this.firstDrawn && !this.forest.grown && performance.now() - this.born < GROWN_BY)) return;
    this.firstDrawn = true;
    this.torch.set(v.torch ?? null, [v.eye.x, v.eye.y, v.eye.z], this.eyeOpen);
    // (His flashlight's pool and the gate's light where he is, for the eye's meter.)
    const gatePool = gateHere() ? this.gate.poolAt([v.eye.x, v.eye.y, v.eye.z]) : [0, 0, 0];
    // (A headlight's pool where its beam meets the land, on as much of the view as it lights, read all over it and eased: torch.ts BeamMeter.)
    const beatAt = performance.now();
    const beam = this.beamMeter.pool(!!v.torch?.lamp && v.torch.seen > 0, v.torch?.lamp ?? TORCH, v.torch?.at ?? [0, 0, 0], v.torch?.to ?? [0, 0, 1], groundAt, Math.min(0.25, (beatAt - this.beamAt) / 1000));
    this.beamAt = beatAt;
    const pool = v.torch?.lamp ? beam : torchPool(!!v.torch && v.torch.seen > 0);
    // (And what is molten round him: lavaLight.ts.)
    this.lavaNow = this.lava.seen(v.eye, performance.now(), moltenNear(v.eye.x, v.eye.z), moltenAt, groundAt);
    const lava = lavaPool(this.lavaNow);
    this.sky.lampLight = pool.map((c, i) => c + gatePool[i]! + lava[i]!);
    // (What the weather's fog and dust give back: the land's light where the eye is, as on level ground, white for the fog, the dust's colour: air.ts MIST.)
    const level = v.light.direct.map((d, i) => d * Math.max(0, v.light.from[1]) + v.light.ambient[i]!);
    this.sky.mistLight = { fog: level, dust: level.map((c, i) => c * DUST_ALBEDO[i]!) };
    // (Its ground's textures painted for this world once, as soon as their program is ready: the land drawn without them till then.)
    this.painted?.ready(SEED);
    this.split?.lap('Scene: getting ready');
    const t = this.timer;
    if (!t) {
      this.drawn(v);
      return this.hudOnScreen(v);
    }
    t.ready();
    t.next();
    t.begin('all');
    try {
      this.drawn(v);
    } finally {
      t.end('all');
    }
    t.begin('hud');
    this.hudOnScreen(v);
    t.end('hud');
  }
  /**
   * What the scene's programs (`list`) read of this beat, told each: the world's light, the eye's place on its land, its covers' tones, the wind, its sky
   * (`v`: as the page has it, or as another world held beside it does, its land drawn: `otherDrawn`; `bare`: nothing near the ground drawn).
   */
  /** Its steam and its smoke in one of the depth's ranges (glSteam.ts), after the sky, which takes the shadows' units for its own pictures: theirs again. */
  private steamIn(see: readonly number[]) {
    if (!this.steam.any) return;
    const { gl } = this;
    [this.shadow, this.shadow2, this.shadow3].forEach(({ tex }, i) => {
      gl.activeTexture(gl.TEXTURE3 + i);
      gl.bindTexture(gl.TEXTURE_2D, tex);
    });
    gl.activeTexture(gl.TEXTURE0);
    this.steam.draw(see, this.eyeWays[0], this.eyeWays[1]);
  }
  private tell(list: readonly Made[], v: TrialView, bare: boolean) {
    const gl = this.gl;
    const { eye } = v;
    const aloft = v.aloft;
    const detail = v.detail ?? DETAIL_DEFAULTS;
    const back = v.light.from;
    const gone = (v.now / 1000) % 100000;
    const shadows = [this.shadow, this.shadow2, this.shadow3];
    const { leaf, rock, grass, soil, floor } = v.colors;
    // (Where the land's look and relief are read from: the eye's point on the planet, its cells worked out in doubles; its frame there. look.ts,
    // relief.ts: the same land whatever the chart.)
    const eyeWay = wayTo(eye.x, eye.z);
    lookCells(lookPoint(eyeWay, GLOBE), this.eyeLook.cell, this.eyeLook.inside);
    cellsOf(pointOf(eyeWay, GLOBE), this.eyeRelief.cell, this.eyeRelief.inside);
    const eyeAxes = frameAt(eyeWay).flat();
    const threes = {
      u_direct: v.light.direct,
      u_ambient: v.light.ambient,
      u_groundLight: v.light.ground ?? [0, 0, 0],
      u_around: this.around,
      u_sunTo: back,
      u_leaf: leaf,
      u_rock: rock,
      u_snow: [0.93, 0.95, 0.97],
      u_grass: grass,
      u_soil: soil,
      u_floor: floor,
      u_eyeAt: [eye.x, eye.y, eye.z],
      u_whoAt: [v.who.x, v.who.y, v.who.z],
      // (The puddle jumper parked by the gate, pressing the grass under it: turf.ts; far off where the chart is not the gate's.)
      u_shipAt: v.jumper && v.jumper.presses !== false ? [v.jumper.parked.at[0], v.jumper.parked.at[2], v.jumper.look.turn / DOWN] : [1e6, 1e6, 0],
      u_stands: [v.who.x, v.who.y, v.who.z],
    };
    tonesNow(ENV, SEED, season.phase - 0.25 - SEASON_LAG, this.tones);
    leavesNow(this.tones, tonesNow(ENV, SEED, 0, this.summer), this.leaves);
    for (const made of list) {
      const { p, u } = made;
      gl.useProgram(p);
      shadows.forEach(({ see }, i) => {
        const n = i ? i + 1 : '';
        if (u[`u_sunMap${n}`]) gl.uniform1i(u[`u_sunMap${n}`]!, 3 + i);
        // (None made yet, flying high from the first: nothing to give.)
        if (u[`u_sunsee${n}`] && see.length === 16) gl.uniformMatrix4fv(u[`u_sunsee${n}`]!, false, see);
      });
      if (u.u_shaded) gl.uniform1f(u.u_shaded, !bare && this.shadow.see.length === 16 ? 1 : 0);
      for (const [name, value] of Object.entries(threes)) if (u[name]) gl.uniform3fv(u[name], value);
      // (The jumper's heading, for the grass pressed under it: turf.ts.)
      if (u.u_shipYaw) gl.uniform2f(u.u_shipYaw, Math.cos(v.jumper?.parked.yaw ?? Math.PI), Math.sin(v.jumper?.parked.yaw ?? Math.PI));
      if (u.u_wash) gl.uniform4f(u.u_wash, ...v.light.wash.color, v.light.wash.amount);
      // (The gate's own climate, what grows round it: land.ts here.)
      if (u.u_here) gl.uniform4fv(u.u_here, (planetMade()?.here ?? HERE).slice(0, 4));
      if (u.u_sea) gl.uniform1f(u.u_sea, planetMade()?.sea ?? -320);
      // (Its covers' tones now and its season: cover.ts, docs/LAND_UP_CLOSE_PLAN.md phase 3.)
      if (u.u_tones) gl.uniform3fv(u.u_tones, this.tones);
      // (The season's leaves, and the woods' crowns on the whole for the land painted as woods: canopy.ts.)
      if (u.u_leaves) gl.uniform3fv(u.u_leaves, this.leaves);
      if (u.u_crowns) gl.uniform4fv(u.u_crowns, this.forest.crowns.tones);
      if (u.u_crownWays) gl.uniform2fv(u.u_crownWays, this.forest.crowns.ways);
      // (Each wooded cover's own trees, painted past where they are drawn: canopy.ts coverCrowns.)
      if (u.u_coverCrowns) {
        const covers = this.forest.coverCrownsNow();
        gl.uniform4fv(u.u_coverCrowns, covers.tones);
        gl.uniform4fv(u.u_coverBlooms!, covers.blooms);
        gl.uniform1fv(u.u_coverFirs!, covers.firs);
      }
      if (u.u_season) gl.uniform1f(u.u_season, Math.cos(2 * Math.PI * (season.phase - 0.25 - SEASON_LAG)));
      // (The grass's blades under the season's snow as the ground at one's feet: how much colder than its summer it is now, turf.ts.)
      if (u.u_drop) gl.uniform1f(u.u_drop, seasonDrop());
      if (u.u_wind) gl.uniform4f(u.u_wind, ...v.wind, gone);
      // (The event horizon's waves as it throws them, for the gate's light: its numbers in their block, lamps.ts.)
      if (u.u_gateWaves) gl.uniform1i(u.u_gateWaves, WAVES_UNIT);
      // (Its clearing only where the chart is the gate's: elsewhere it is far.)
      if (u.u_gateAt) gl.uniform2f(u.u_gateAt, ...((gateHere() ? [0, 0] : [1e6, 1e6]) as [number, number]));
      this.sky.setSky(made, v.sky);
      this.sky.setGlobe(made, aloft ?? null);
      // (G's program and its relief's read no air: their map, climate and lapse given as the patch maker's are, glLandOnce.ts.)
      if (made === this.onceMade?.pack || made === this.onceMade?.relief) this.sky.setLand(made);
      if (u.u_nearGround) gl.uniform2fv(u.u_nearGround, this.nearGround);
      if (u.u_parallax) gl.uniform1f(u.u_parallax, detail.parallax);
      if (u.u_albedo) gl.uniform1f(u.u_albedo, this.albedo ? 1 : 0);
      if (u.u_grassReach) gl.uniform1f(u.u_grassReach, detail.grass);
      if (u.u_treesTo) gl.uniform1f(u.u_treesTo, this.treesTo);
      if (u.u_tintLevels) gl.uniform1f(u.u_tintLevels, v.tint ? 1 : 0);
      if (u.u_gridShown) gl.uniform1f(u.u_gridShown, v.grid ? 1 : 0);
      if (u.u_finer) gl.uniform1f(u.u_finer, (v.detail ?? DETAIL_DEFAULTS).relief);
      if (u.u_origin) gl.uniformMatrix3fv(u.u_origin, false, origin.turn);
      if (u.u_lookCell) gl.uniform3iv(u.u_lookCell, this.eyeLook.cell);
      if (u.u_lookIn) gl.uniform3fv(u.u_lookIn, this.eyeLook.inside);
      if (u.u_cell) gl.uniform3iv(u.u_cell, this.eyeRelief.cell);
      if (u.u_in) gl.uniform3fv(u.u_in, this.eyeRelief.inside);
      if (u.u_eyeAxes) gl.uniformMatrix3fv(u.u_eyeAxes, false, eyeAxes);
      if (u.u_lookEye) gl.uniform2f(u.u_lookEye, eye.x, eye.z);
      if (u.u_unrolled) gl.uniform2f(u.u_unrolled, ...origin.unrolled);
      if (u.u_landMap) gl.uniform1i(u.u_landMap, LAND_UNIT);
      if (u.u_ground && this.painted) this.painted.bind(u);
      if (u.u_cards) gl.uniform1i(u.u_cards, CARD_UNIT);
      if (u.u_landDepth) gl.uniform1i(u.u_landDepth, LAND_DEPTH_UNIT);
      if (u.u_landShaded) gl.uniform1f(u.u_landShaded, this.landSee ? this.landShades : 0);
      if (u.u_landSee && this.landSee) gl.uniformMatrix4fv(u.u_landSee, false, this.landSee);
      if (u.u_onceColor) gl.uniform1i(u.u_onceColor, ONCE_UNITS.color);
      if (u.u_onceDepth) gl.uniform1i(u.u_onceDepth, ONCE_UNITS.depth);
      if (u.u_g) gl.uniform1i(u.u_g, ONCE_UNITS.g);
      if (u.u_w) gl.uniform1i(u.u_w, ONCE_UNITS.w);
      if (u.u_onceN) gl.uniform1i(u.u_onceN, ONCE_UNITS.n);
    }
  }

  /** How deep the page's own land may be drawn (LAND_DEEPEST; less while another world's is drawn behind it: OTHERS_DEPTH). */
  private deepest = LAND_DEEPEST;
  /**
   * Another world's land made ready for this beat, from the same eye as that world has it (docs/ONE_SYSTEM_PLAN.md phase 5): its map's tiles and its pieces
   * round there, the half of the page's own a beat; its air's tables; its light, the eye as open as it is. None while it is out of the view, nor till all
   * of it seen is there once: its ball stands in the sky till then.
   */
  private otherReady(of: OtherWorld, own: TrialView): OtherReady | null {
    return of.within(() =>
      this.borrowed(of.scene, () => {
        const seen = of.view(own);
        const { eye } = seen;
        const aloft = seen.aloft!;
        const detail = own.detail ?? DETAIL_DEFAULTS;
        const turn = turnOf(eye);
        const far = horizonFrom(Math.max(0, eye.y - (planetMade()?.sea ?? 0) + 11_000), GLOBE);
        const lens = lensOf(seen, Math.max(1, 0.9 * (eye.y - OTHERS_HIGH)), far);
        // (Its middle straight under the eye on its chart.)
        if (!isSeen(planesOf(times(lens, turn)), eye.x, -GLOBE, eye.z, GLOBE + OTHERS_HIGH)) return null;
        follow(seen.round.x, seen.round.z, aloft.high, performance.now(), Math.max(1, Terrain.reachFor(lodOf(detail))), true);
        const flat = [...turn.slice(0, 12), 0, 0, 0, 1];
        this.terrain.prepare(eye, times(lensOf(seen, 0.5, far), flat), performance.now(), this.sky, lodOf(detail), Math.max(1, Math.min(++of.scene.warmed, Math.ceil(detail.work / 2))), detail.memory);
        const { quarters, missing } = this.terrain.counts;
        of.scene.shown ||= quarters > 0 && missing === 0;
        if (!of.scene.shown) return null;
        // (The eye as open as it is, whatever that world's own would be.)
        const globe = { ...seen.globe!, exposure: own.globe?.exposure ?? seen.globe!.exposure };
        const v: TrialView = { ...seen, detail, globe, aloft: { ...aloft, globe } };
        this.sky.airTables(v.aloft!);
        this.gl.bindFramebuffer(this.gl.FRAMEBUFFER, null);
        tonesNow(ENV, SEED, season.phase - 0.25 - SEASON_LAG, this.tones);
        this.around = this.landAround(eye.x, eye.z, v.colors.floor, v.colors.rock);
        const lit = this.starLit(v, this.eyeOpen) ?? v.light;
        return { of, v: { ...v, light: { ...lit, ground: groundLight(lit, this.around) } }, lens, turn: flat, around: this.around };
      }),
    );
  }
  /** Its land drawn, into its share of the depth: no shadow but its slopes' own, as from so far up none is seen; nothing of what stands on it. */
  private otherDrawn({ of, v, lens, turn, around }: OtherReady, range: readonly [number, number]) {
    of.within(() =>
      this.borrowed(of.scene, () => {
        const { gl } = this;
        const own = [this.nearLandBy, this.main.far] as const;
        const by = this.kinds.get(kindKey(this.kind));
        if (!by?.near.p || !by.far.p) return;
        [this.nearLandBy, this.main.far] = [by.near, by.far];
        this.around = around;
        this.farSeen = { turn, eye: v.eye };
        const back = this.sky.lit(v.dust ?? null, v.sky.eclipsed);
        this.tell([by.near, by.far], v, true);
        gl.depthRange(...range);
        this.terrainBy(null, lens, Infinity);
        gl.depthRange(0, 1);
        back();
        [this.nearLandBy, this.main.far] = own;
      }),
    );
  }
  /** The card timed or not (cardTimer.ts): with ?timing always; else while the debug panel is on, its figures dropped once it is off. */
  timing(on: boolean) {
    const wanted = on || this.timingAsked;
    if (wanted && !this.timer) this.timer = new CardTimer(this.gl);
    else if (!wanted && this.timer) {
      this.timer.clear();
      this.timer = null;
    }
  }
  /** From outside the jumper, its HUD low in the middle of the view, over all the rest (the owner: "in external view show the hud at the bottom of the screen"). */
  private hudOnScreen(v: TrialView) {
    // (Not as the view goes from one to the other, the dashboard's own in it, nor over the map: the owner's video, 2026-12-15.)
    if (v.jumper?.hud?.outside) this.huds?.drawOnScreen(this.canvas.width, this.canvas.height, v.dpr, this.hudBright, this.hudSeen);
  }
  private drawn(v: TrialView) {
    // (What is to be drawn got ready: the land's, the trees' and the rest's uploads, the sky's own view, the aurora's: cardTimer.ts `ready`.)
    this.timer?.begin('ready');
    const gl = this.gl;
    const [w, h] = [this.canvas.width, this.canvas.height];
    this.footing = v.gate.footing ?? 'buried';
    this.dialled = !v.plain && this.footing !== 'sgc';
    const centre = centreFor(this.footing);
    const { aloft } = v;
    // (How far the land is drawn in detail: made again as far as it changes.)
    const detail = v.detail ?? DETAIL_DEFAULTS;
    if (detail.near !== this.detail.near) this.nearGround = nearOf(detail.near);
    this.detail = detail;
    // (High up, or far from the gate: no tree, no blade of grass.)
    // (The planet terrain's land is made wherever one is: docs/PLANET_TERRAIN_PLAN.md phase 6.)
    const bare = !!aloft && aloft.high > BARE;
    // (Far out, the planet is drawn as its system's other planets are, by the sky, and nothing of its land: docs/real-sky-plan/10 phase 6, space.ts HOME_DISC.)
    const discOnly = !!aloft && GLOBE + aloft.y > HOME_DISC * GLOBE;
    // The map's finer levels round where the land is made (lod.ts).
    // (The planet terrain's nodes need theirs out to some K times their side: glTerrain.ts reachFor.)
    follow(v.round.x, v.round.z, aloft?.high ?? 0, performance.now(), Math.max(1, Terrain.reachFor(lodOf(detail))), true);
    // (The woods' trees round the eye, before what lies among them: glWoods.ts. From any height they are seen from.)
    this.zoom = Forest.zoomOf(v.focal * v.dpr);
    this.treesTo = v.plain ? 0 : detail.trees * 1000;
    const over = aloft?.high ?? 0;
    if (over < this.treesTo) this.woods.prepare(v.eye.x, v.eye.z, Math.sqrt(this.treesTo ** 2 - over ** 2), performance.now(), (made) => this.sky.setLand(made));
    else this.treesTo = this.woods.counts.waiting = 0;
    // (What lies among them, the same way: glThings.ts.)
    this.thingsTo = v.plain ? 0 : detail.things * 1000;
    this.things.prepare(v.eye, { focal: v.focal * v.dpr, reach: this.thingsTo, high: over, now: performance.now(), setLand: (made) => this.sky.setLand(made) });
    if (over >= this.thingsTo) this.thingsTo = 0;
    const reach_ = LAND_TO;
    // The eye: level or looking down, turned.
    const { eye } = v;
    const shape = (near: number, far: number) => lensOf(v, near, far);
    const axes = axesOf(eye);
    const turn = turnOf(eye, axes);
    // (From the window to the ways of the sky: right, up, ahead.)
    const [wx, wy] = [v.width / 2 / v.focal, v.height / 2 / v.focal];
    const column = (a: readonly number[], k: number) => [a[0]! * k, a[1]! * k, -a[2]! * k];
    const ahead3 = axes[2]!.map((b, i) => -b - axes[1]![i]! * wy * (1 - 2 * eye.level));
    const way = [...column(axes[0]!, wx), ...column(axes[1]!, wy), ...column(ahead3, 1)];
    const toGate = Math.max(1.2, Math.hypot(eye.x, eye.y - centre, eye.z) - 1);
    const disc = { ...STONES, x: 0, y: centre, z: 0, r: HORIZON_RADIUS + 6 };
    const seesDisc = gateHere() && isSeen(planesOf(times(shape(0.08, 70_000), turn)), disc.x, disc.y, disc.z, disc.r);
    this.gate.prepare(v.gate, v.now, seesDisc ? (2 * HORIZON_RADIUS * v.focal * v.dpr) / toGate : 0);
    // (Its lamps as strong as they are, the eye as open as it is, for every program of the scene: lamps.ts; none where the chart is not the gate's.)
    // (And what is molten round him: lavaLight.ts.)
    this.gateLamps.set(gateHere() ? this.gate.lampsNow() : null, this.eyeOpen, this.lavaNow);
    this.gate.from([eye.x, eye.y, eye.z]);
    if (!discOnly) {
      // (To the horizon, the land's highest beyond it: the terrain is the whole planet.)
      this.farOut = horizonFrom(Math.max(0, eye.y - (planetMade()?.sea ?? 0) + 11_000), GLOBE);
      this.terrain.prepare(eye, times(shape(0.5, this.farOut), [...turn.slice(0, 12), 0, 0, 0, 1]), performance.now(), this.sky, lodOf(detail), detail.work, detail.memory, !!v.freeze);
    }
    this.forest.prepare();
    // (The system's other worlds near enough for their land, theirs made ready; their balls left out of the sky: docs/ONE_SYSTEM_PLAN.md phase 5.)
    const others = aloft && !v.close && !v.plain && !this.holes ? (v.others ?? []).flatMap((o) => this.otherReady(o, v) ?? []).sort((a, b) => a.of.off - b.of.off) : [];
    this.deepest = others.length ? OTHERS_DEPTH[0] - 1e-4 : LAND_DEEPEST;
    gl.disable(gl.BLEND);
    // The sky seen from the eye, its air worked out from there: all that fades into it reads it (glSky360.ts see).
    // (The sun's glare as much as its disc was seen when last read: none through the gate's stone, the land, the leaves.)
    this.sunWay = [v.sky.sun[0], v.sky.sun[1], -v.sky.sun[2]];
    this.sky.sunSeen = this.sunSeen.seen;
    this.sky.held = v.eyeHeld ?? null;
    this.sky.dust = v.dust ?? null;
    this.sky.setGalaxy(v.galaxy ?? null);
    const seenFrom: Aloft | null = v.globe ? (aloft ?? { up: wayTo(eye.x, eye.z), y: eye.y, high: Math.max(0, eye.y - v.round.y), space: 0, globe: v.globe }) : null;
    // (The small moons big enough in view as the rocks they are, their discs left out of the sky, docs/real-sky-plan/11 phase 3; under, the sky's
    // disc as ever. Their meshes let go once they are no longer about.)
    const rockPx = (r: RockView) => (2 * r.reach * v.focal * v.dpr) / Math.max(1, Math.hypot(r.at[0] - eye.x, r.at[1] - eye.y, r.at[2] - eye.z));
    const rocks = (v.rocks ?? []).filter((r) => rockPx(r) >= ROCK_PX);
    this.sky.apart = new Set([...rocks.map((r) => r.id), ...others.map((o) => o.of.id)]);
    this.rockR?.keepOnly(new Set((v.rocks ?? []).map((r) => r.id)));
    this.rocksIn = [];
    if (seenFrom) this.sky.see(seenFrom, v.sky);
    // The aurora's picture for this beat, from where the eye is, as the sky is drawn (glAurora.ts): only while the eye can see it.
    this.auroraNow(seenFrom, way, w, h);
    const back = v.light.from;
    // (The near shadows' light held till it has turned a little: drawn again for each way it comes from, the woods in them, and it turns every beat.)
    if (!this.shadeFrom || turnedFrom(this.shadeFrom, back) > SHADE_TURN) this.shadeFrom = [back[0]!, back[1]!, back[2]!];
    this.eyeWays = [axes[0] as unknown as V3, axes[1] as unknown as V3];
    this.parkShip(v, bare);
    // (The processor's time drawing from here on: before, what is to be drawn worked out; much is still, the card's commands each sent.)
    this.split?.lap('Scene: drawing');
    this.timer?.end('ready');
    this.timer?.begin('shadows');
    if (!bare) this.shade(v, this.shadeFrom);
    this.landShade(v, back);
    this.timer?.end('shadows');
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.clearColor(this.holes ? 1 : 0, 0, this.holes ? 1 : 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    // (Its depth tested whether or not its shadows were made this beat: from 3,000 m up they are not, and the far land was drawn untested, the sky's
    // flat land over it: the jump the owner saw, 2026-12-10.)
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    [this.shadow, this.shadow2, this.shadow3].forEach(({ tex }, i) => {
      gl.activeTexture(gl.TEXTURE3 + i);
      gl.bindTexture(gl.TEXTURE_2D, tex);
    });
    gl.activeTexture(gl.TEXTURE0 + LAND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.landMap.tex);
    gl.activeTexture(gl.TEXTURE0 + LAND_DEPTH_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.landMap.tex);
    gl.bindSampler(LAND_DEPTH_UNIT, this.landDepths);
    gl.activeTexture(gl.TEXTURE0);
    const { leaf, rock, grass } = v.colors;
    const onceAll = this.onceMade ? Object.values(this.onceMade).filter((m) => m.p) : [];
    this.tell([...Object.values(this.main), this.nearLandBy, ...this.trials, ...onceAll, this.depth.grass, this.depth.thing, this.cardDepth, this.tufts, ...this.gate.all, this.steam.made, ...this.forest.all, ...this.things.all, ...(this.ship?.lit ? [this.ship.lit] : [])], v, bare);
    this.gate.foot = this.groundAtGate(v.colors.floor, rock, grass);
    // (Where its legs stand in it: the land as it is drawn there, a little off the gate's own ground: land.ts groundAt.)
    this.gate.footHigh = (groundAt(-GATE_LEGS, 0) + groundAt(GATE_LEGS, 0)) / 2;
    // (From high up nothing is near.)
    const seeLens = shape(aloft ? (aloft.near ?? Math.max(0.5, 0.03 * aloft.high)) : 0.5, Math.max(this.farOut, aloft ? reach_ + 2 * aloft.high : 0));
    const see = times(seeLens, turn);
    this.farSeen = { turn: [...turn.slice(0, 12), 0, 0, 0, 1], eye };
    this.bare = bare;
    const planes = planesOf(see);
    this.turf.unrolled = origin.unrolled;
    // (What rises from its springs and its craters: ventsHere.ts.)
    this.steam.set(discOnly ? [] : puffsNear(eye, v.clock ?? 0, [v.wind[0] * STEAM_WIND, v.wind[1] * STEAM_WIND]), eye, (x, y, z, r) => isSeen(planes, x, y, z, r));
    // (What thick woods hide of the rocks, plants and far grass is not drawn either: glWoods.ts `hides`, once they have looked.)
    const hidden = (x: number, y: number, z: number, r: number) => this.woods.hides(x, y, z, r);
    this.things.view(eye, (x, y, z, r) => isSeen(planes, x, y, z, r), hidden);
    if ((v.detail ?? DETAIL_DEFAULTS).parallax > 0) this.mounds.set(this.things.nearVersion, eye.x, eye.z, () => this.things.moundsNear());
    if (this.treesTo > 0 && !v.plain) this.woods.look(eye, (x, y, z, r) => isSeen(planes, x, y, z, r), this.terrain.apart);
    else this.woods.blind();
    if (!bare) {
      this.turf.prepare(eye, planes, detail.grass, hidden);
      // (Every tuft's numbers, once: before anything draws its blades, the shadows' maps too.)
      // (What the cards' are kept till it changes: the season's tones and how much colder it is, the wind's way, whether the ground's textures are painted.)
      const from = this.tuftsFrom;
      from.set(this.tones);
      from.set([seasonDrop() / 20, v.wind[0], v.wind[1], this.painted?.means ? 1 : 0, SEED % 997], this.tones.length);
      this.timer?.begin('grass');
      if (this.tufts.p) this.turf.work(this.tufts, from);
      this.timer?.end('grass');
    }
    // (What is so far ahead is farther off at the window's sides.)
    const corner = Math.hypot(1, wx, 2 * wy);
    this.hudPasses = [];
    // (Coloured once only where this beat says so, below: in three thirds of the depth it never is. Kept from the beat before, the land of a ship come down under a
    // kilometre was the last picture of it from up there, the ground gone: the owner, 2026-12-17.)
    this.onceNow = { once: 0, smooth: false };
    if (v.close) {
      // (In three thirds of the depth, or far ranges would show through nearer ones, or fight each other, the terrain reaching the horizon:
      // docs/PLANET_TERRAIN_PLAN.md phase 3.)
      const lenses = [shape(0.08, HALVES[0]), shape(HALVES[1], MIDDLE), shape(MIDDLE * 0.98, this.farOut)];
      const [near, middle, far] = lenses.map((l) => times(l, turn));
      gl.depthRange(0, 1 / 3);
      this.all(near!, planes, v, HALVES[0] * corner, 0, lenses[0], [0, 1 / 3]);
      gl.depthRange(1 / 3, 2 / 3);
      this.all(middle!, planes, v, MIDDLE * corner, HALVES[1], lenses[1], [1 / 3, 2 / 3]);
      gl.depthRange(2 / 3, 1);
      this.all(far!, planes, v, Infinity, MIDDLE * 0.98, lenses[2], [2 / 3, 1]);
      gl.depthRange(0, 1);
      // (A small moon, as the rock it is, beyond all the land: from a world without air, from its ground.)
      for (const r of rocks) {
        if (!isSeen(planes, r.at[0], r.at[1], r.at[2], r.reach)) continue;
        const d = Math.hypot(r.at[0] - eye.x, r.at[1] - eye.y, r.at[2] - eye.z);
        gl.depthRange(0.9999, 1);
        this.drawRock(times(shape(Math.max(0.05, d - r.reach), d + r.reach), turn), r, v);
        gl.depthRange(0, 1);
      }
      this.timer?.begin('sky');
      if (!this.holes) this.sky.draw(v.sky, way);
      this.timer?.end('sky');
      for (const [k, seen] of [far!, middle!, near!].entries()) {
        gl.depthRange((2 - k) / 3, (3 - k) / 3);
        this.timer?.begin('gate');
        if (seesDisc) this.gate.disc(seen);
        this.steamIn(seen);
        this.timer?.end('gate');
      }
      gl.depthRange(0, 1);
    } else {
      // (From high up, in two halves: the near one as deep as a hundred times its first metres.)
      const first = aloft ? (aloft.near ?? Math.max(0.5, 0.03 * aloft.high)) : 0.5;
      const last = Math.max(this.farOut, aloft ? reach_ + 2 * aloft.high : 0);
      const cut = Math.min(last / 2, Math.max(MIDDLE, 100 * first));
      const lenses = [shape(first, cut), shape(cut * 0.98, last)];
      // (Those within the land's reach in its depth; farther, or with no land drawn, each in a depth of its own behind all else: docs/real-sky-plan/11.)
      const rockOff = (r: RockView) => Math.hypot(r.at[0] - eye.x, r.at[1] - eye.y, r.at[2] - eye.z);
      this.rocksIn = discOnly ? [] : rocks.filter((r) => rockOff(r) - r.reach < last);
      // (From high enough, the land coloured once a pixel, as Graphics has it: detail.ts `once`, `edges`; glLandOnce.ts.)
      const made = this.onceMade;
      const buf = this.onceBuf;
      const ready = (m: (Made & { failed?: boolean }) | undefined) => !!m && !m.failed && !!m.p;
      const onceHigh = !!aloft && aloft.high > (this.kind.dry ? BARE : ONCE_FROM);
      this.onceNow = onceWay({ once: detail.once, edges: bare ? detail.edges : 0, bare: onceHigh, close: !!v.close, plain: !!v.plain, holes: this.holes, grid: !!v.grid, trial: this.landTrial, has1: ready(made?.copy) && !buf?.failed.one, has2: ready(made?.pack) && ready(made?.classify) && ready(made?.relief) && ready(made?.colour) && !buf?.failed.once, hasSmooth: ready(made?.smooth) });
      if (this.onceNow.once && !buf!.fit(w, h, this.onceNow.once === 2)) this.onceNow = buf!.failed.one ? { once: 0, smooth: false } : { ...this.onceNow, once: 1 };
      if (discOnly) this.onceNow = { once: 0, smooth: false };
      const skyNow = () => {
        this.timer?.begin('sky');
        this.sky.draw(v.sky, way, aloft, { u_grass: grass, u_leaf: leaf, u_rock: rock, u_snow: [0.93, 0.95, 0.97] });
        this.timer?.end('sky');
      };
      if (this.onceNow.once) this.landOnce([[lenses[0]!, cut * corner], [lenses[1]!, Infinity]], w, h, skyNow);
      if (!discOnly) {
        gl.depthRange(0, 0.5);
        this.all(times(lenses[0]!, turn), planes, v, cut * corner, 0, lenses[0], [0, 0.5]);
        gl.depthRange(0.5, this.deepest);
        this.all(times(lenses[1]!, turn), planes, v, Infinity, cut * 0.98, lenses[1], [0.5, this.deepest]);
        gl.depthRange(0, 1);
      } else if (this.shipNow && isSeen(planes, this.shipNow.x, this.shipNow.y, this.shipNow.z, this.shipNow.r)) {
        // (So far out the planet is a disc and nothing of it is drawn; the jumper flown there is, by the eye: docs/jumper-plan/12 phase 2.)
        gl.depthRange(0, 0.5);
        const shipSee = times(lenses[0]!, turn);
        this.drawShip(shipSee, v);
        gl.depthRange(0, 1);
        // (Its HUD and its nav with it, as near: out here they were left undrawn, the planet once a disc (the owner: "the UI disappeared completely").)
        if (v.jumper) this.hudPasses.push({ see: shipSee, range: [0, 0.5], parked: v.jumper.parked, lift: v.jumper.look.lift });
      }
      for (const r of rocks) {
        if (this.rocksIn.includes(r) || !isSeen(planes, r.at[0], r.at[1], r.at[2], r.reach)) continue;
        const d = rockOff(r);
        // (Before another world's land or behind it, as it is nearer or farther.)
        const before = others.length > 0 && d < others[0]!.of.off;
        gl.depthRange(...((before ? [discOnly ? 0.5 : this.deepest, OTHERS_DEPTH[0]] : [discOnly && !others.length ? 0.5 : 0.9999, 1]) as [number, number]));
        this.drawRock(times(shape(Math.max(0.05, d - r.reach), d + r.reach), turn), r, v);
        gl.depthRange(0, 1);
      }
      if (v.plain) {
        gl.useProgram(this.backdrop.p);
        gl.uniformMatrix3fv(this.backdrop.u.u_way!, false, way);
        gl.uniform3fv(this.backdrop.u.u_colors!, v.plain.flat());
        gl.bindVertexArray(null);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
      } else if (this.onceNow.once && this.onceNow.smooth) {
        // (The land and the sky behind it, A, laid in at once, its edges smoothed: its depth A's, what stands nearer kept.)
        const { p, u } = this.onceMade!.smooth;
        gl.useProgram(p);
        gl.uniform4f(u.u_texel!, ...this.onceBuf!.texel(w, h));
        gl.depthFunc(gl.LEQUAL);
        gl.bindVertexArray(null);
        this.timer?.begin('land');
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        this.timer?.end('land');
      } else if (!this.holes) skyNow();
      // (The other worlds' lands, each in a share of the depth behind all of this one's, the nearest first.)
      others.forEach((o, k) => {
        const share = (OTHERS_DEPTH[1] - OTHERS_DEPTH[0]) / others.length;
        this.otherDrawn(o, [OTHERS_DEPTH[0] + k * share, OTHERS_DEPTH[0] + (k + 1) * share]);
      });
      for (const [k, l] of [lenses[1]!, lenses[0]!].entries()) {
        gl.depthRange((1 - k) / 2, (2 - k) / 2);
        this.timer?.begin('gate');
        if (seesDisc) this.gate.disc(times(l, turn));
        this.steamIn(times(l, turn));
        this.timer?.end('gate');
      }
      gl.depthRange(0, 1);
    }
    // (The jumper's HUD on its dashboard, once all the rest is: seen through, it marks no depth, and what is farther, drawn after the near range, the land
    // and the sky seen through its windshield, covered it (the owner: "It's an issue with the glass, it doesn't want to show above it"). In each range
    // the jumper was drawn in, behind what of its cockpit is nearer: glHudPane.ts.)
    this.navSeen = null;
    this.timer?.begin('hud');
    this.shipSeen = null;
    for (const { see: s, range, parked, lift } of this.hudPasses) {
      gl.depthRange(range[0], range[1]);
      this.huds?.draw(s, parked, lift, this.hudBright, this.hudSeen);
      // (Its nav with it; how it was seen kept for the mouse.)
      this.navs?.draw(s, parked, lift, this.hudBright, this.hudSeen);
      // (Faded out by its dimmer, nothing of it to look at.)
      if (v.jumper?.nav && this.hudSeen > 0) this.navSeen ??= { view: viewOfShip(s, parked), lift };
      this.shipSeen ??= { view: viewOfShip(s, parked), lift };
      // (Its target on its windshield, on the glass only: a holographic display too, faded with the rest.)
      this.marks?.draw(s, parked, lift, this.hudBright, this.hudSeen);
    }
    gl.depthRange(0, 1);
    this.timer?.end('hud');
    this.timer?.begin('after');
    // (How much of the sun's disc all that stands leaves seen, asked now: read a frame or two later.)
    // (From above the aurora's floor all the land lies under it: its picture laid over what is drawn, through the eye's curve; the sky added its own.)
    const auroraSky = seenFrom?.globe.aurora;
    const eyeNow = this.sky.eyeNow();
    if (auroraSky && eyeNow && !this.holes && !v.plain && seenFrom!.y / 1000 > auroraSky.now.heights.floor)
      this.aurora.overLand((eyeNow.exposure * eyeNow.adapt) / AURORA_STORE, [eyeNow.adapt, SUN_CD / (eyeNow.exposure * eyeNow.adapt)]);
    const seeSun = v.close ? times(shape(0.08, 900), turn) : see;
    if (!v.plain && !this.holes) this.sunSeen.measure(seeSun, this.sunWay, v.sky.sunRadius);
    // (Its light through the gaps of the crowns and round their edges, spread from the bright sky round it: while it is up and in the view or near it.)
    const sunAt = !v.plain && !this.holes && detail.shafts > 0 && sunIsUp(this.sunWay[1], aloft ? aloft.y / GLOBE : 0) ? sunOnWindow(seeSun, this.sunWay, h) : null;
    if (sunAt) this.shafts.draw(w, h, sunAt, this.sky.sunTint, (SHAFTS.strength * detail.shafts * this.sky.sunLeft) / 100);
    this.timer?.end('after');
    // (The gate is far too small to see.)
    if (bare) return;
    const one = v.close ? times(shape(0.08, 900), turn) : see;
    /** What may stand before the gate's lights, its depth alone: nothing that is farther off than all of them. */
    const reach = toGate + 1 + SHINES;
    const hide = (grass: boolean) => {
      if (!v.eyes && (v.there ?? 1) > 0.5) this.person(this.depth.person, one, v);
      this.stones(this.depth.stone, one);
      if (v.plain) return;
      // (The land: the terrain within reach, placed from the eye as it is drawn.)
      this.terrain.drawWithin(this.use(this.terrainDepth, times(v.close ? shape(0.08, 900) : seeLens, this.farSeen!.turn)), reach);
      this.things.hide(one, reach);
      if (!grass) return;
      this.use(this.depth.grass, one);
      this.turf.draw(reach);
      this.turf.far.draw({ u: this.use(this.cardDepth, one) }, reach);
    };
    this.timer?.begin('gate');
    if (gateHere()) this.gate.vortex(one, w, h, v.focal * v.dpr, (2 * HORIZON_RADIUS * v.focal * v.dpr) / toGate, () => hide(true));
    this.timer?.end('gate');
    // What shines spreads, hidden by what stands before it.
    if (!gateHere() || !this.gate.shines || toGate > GLOWS * 2 || !isSeen(planes, STONES.x, STONES.y, STONES.z, STONES.r + 4)) return;
    this.timer?.begin('gate');
    this.gate.spread(one, [eye.x, eye.y, eye.z], v.light, w, h, () => hide(false), this.dialled);
    this.timer?.end('gate');
  }

  /**
   * The chart moved (globe.ts recentre) by `by`, its new middle on the old one: all that stands round one moved back as far (near one, the old chart
   * and the new differ by no more than that), kept, nothing made again: what is keyed by the planet stays where it is on it. `fresh`: what grows
   * by the chart's own places (the grass, keyed by how far it moved) made again: it went back to the gate's own.
   */
  moved(by: { x: number; z: number }, fresh: boolean) {
    const [dx, dz] = [-by.x, -by.z];
    this.woods.moved();
    this.things.moved();
    this.lava.forget();
    forgetVents();
    this.turf.moved(dx, dz, fresh);
    this.shadow.key = [];
    this.landMap.key = [];
  }
  /**
   * The land's programs of another kind of world asked for aside, as the ship heads for one (landParts.ts), and whether they are there: it goes over only
   * once they are (CameraTrial, with its planet and its air), so that nothing waits for them. The kinds it has had, kept.
   */
  landAhead(kind: LandKind): () => boolean {
    const key = kindKey(kind);
    let made = this.kinds.get(key);
    if (!made) this.kinds.set(key, (made = { near: this.optional(...landSources(kind, 'near')), far: this.optional(...landSources(kind, 'far')), relief: this.optional(FULL_VS, onceRelief(kind)), colour: this.optional(FULL_VS, onceSource(kind)) }));
    const { near, far } = made;
    return () => !!near.p && !!far.p;
  }
  /**
   * The land's programs for the view from 3 km up (glLandOnce.ts), asked for once the first view is shown (CameraTrial): one of the biggest there is, some 28 s of
   * the processor's time on Windows, and nothing of what that view waits for; from up there it is drawn by the others till they are ready.
   */
  askOnce() {
    if (this.onceMade) return;
    const kind = this.kinds.get(kindKey(this.kind))!;
    this.onceMade = {
      copy: this.optional(TERRAIN_VS(HEAD), FS_COPY),
      pack: this.optional(TERRAIN_VS(HEAD, true, false, true), FS_PACK),
      classify: this.optional(FULL_VS, FS_CLASSIFY),
      relief: (kind.relief ??= this.optional(FULL_VS, onceRelief(this.kind))),
      colour: (kind.colour ??= this.optional(FULL_VS, onceSource(this.kind))),
      smooth: this.optional(FULL_VS, FS_SMOOTH),
    };
  }
  /** This world's kind's programs its land is drawn by from now on; nothing drawn till they are there. */
  private landPlaced() {
    this.kind = kindNow();
    const there = this.landAhead(this.kind);
    if (!there()) this.pending.push(there);
    const made = this.kinds.get(kindKey(this.kind))!;
    [this.nearLandBy, this.main.far] = [made.near, made.far];
    if (this.onceMade) {
      this.onceMade.relief = made.relief ??= this.optional(FULL_VS, onceRelief(this.kind));
      this.onceMade.colour = made.colour ??= this.optional(FULL_VS, onceSource(this.kind));
    }
  }
  /**
   * A scene for another world of the system, the one placed now (planet.ts within: each call of what this answers made in it), beside the page's own: a part
   * of it made each call, as a scene that opens makes them, till it is whole; the card given its air's tables, its map and its tiles' room a part a call too
   * (all at once, 120 ms of it). Its programs are the renderer's, asked for already (`landAhead`). `globe`: its air then.
   */
  sceneAside(globe: GlobeNow): () => WorldScene | null {
    const gl = this.gl;
    const lazy = (v: string, f: string) => this.lazy(v, f);
    const made: Partial<WorldScene> = {};
    const steps: (() => void)[] = [
      () => Object.assign(made, { block: worldBuffer(gl), kind: kindNow(), sky: this.sky.fresh(), shown: false, warmed: 0, tones: new Float32Array(this.tones.length), summer: new Float32Array(this.summer.length), leaves: new Float32Array(this.leaves.length) }),
      ...[0, 1, 2].map((part) => () => {
        const was = this.sky.swap(made.sky!);
        this.sky.warm(part, { up: [0, 1, 0], y: 0, high: 0, space: 0, globe });
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        made.sky = this.sky.swap(was);
      }),
      () => void (made.terrain = new Terrain(gl, lazy)),
      () => void (made.forest = new Forest(gl, lazy)),
      () => {
        const maker = Woods.maker(lazy);
        made.woods = new Woods(gl, lazy, maker);
        made.things = new Things(gl, lazy, { thing: this.main.thing, speck: this.main.speck, depth: this.depth.thing }, maker);
      },
    ];
    return () => {
      // (Its trees' pictures last, one a call, once they are grown.)
      const step = steps.shift();
      step?.();
      this.isHere();
      return step || steps.length || made.forest!.warm() !== 'done' ? null : (made as WorldScene);
    };
  }
  /** The page's own terrain, woods and things said to be so again, for the console's checks: those made last were another world's. */
  private isHere() {
    Terrain.here(this.terrain);
    [Woods.last, Things.last] = [this.woods, this.things];
  }
  /** The page's world's scene, taken out of the renderer's own fields; another's put there. */
  private swap(next: WorldScene): WorldScene {
    const was: WorldScene = { block: this.block, kind: this.kind, sky: this.sky.swap(next.sky), terrain: this.terrain, forest: this.forest, woods: this.woods, things: this.things, tones: this.tones, summer: this.summer, leaves: this.leaves, shown: true, warmed: Infinity };
    [this.block, this.kind, this.terrain, this.forest, this.woods, this.things, this.tones, this.summer, this.leaves] = [next.block, next.kind, next.terrain, next.forest, next.woods, next.things, next.tones, next.summer, next.leaves];
    useWorld(this.gl, this.block);
    return was;
  }
  /** What another world's scene draws, or makes ready, the page's own put back after: in that world (planet.ts within). */
  private borrowed<T>(scene: WorldScene, f: () => T): T {
    const held = [this.farSeen, this.landSee, this.litWas, this.around] as const;
    const was = this.swap(scene);
    [this.landSee, this.litWas] = [null, null];
    try {
      return f();
    } finally {
      const own = this.swap(was);
      // (Its tables made as it was drawn, kept with it.)
      Object.assign(scene, own, { shown: scene.shown, warmed: scene.warmed });
      [this.farSeen, this.landSee, this.litWas, this.around] = held;
    }
  }
  /**
   * Over to another world of the system, the one placed now (planet.ts placeKept), its frame the page's from this beat on (docs/ONE_SYSTEM_PLAN.md phase 6): its
   * scene the page's, the one left answered, whole, to hold beside it or let go (`letGo`). Nothing made: but the grass, the near shadows and the land's own
   * shadow's map, which near no ground has (`moved`, fresh). The eye as open as it was (`exposures`: each world's own, the left's, this one's).
   */
  enter(next: WorldScene, exposures: readonly [number, number]): WorldScene {
    const was = this.swap(next);
    this.sky.carried(...exposures);
    this.landPlaced();
    this.isHere();
    this.turf.forget();
    [this.shadow.key, this.shadow2.key, this.landMap.key, this.landMap.chart] = [[], [], [], []];
    [this.farSeen, this.landSee] = [null, null];
    return was;
  }
  /** All a world's scene holds on the card let go. */
  letGo(scene: WorldScene) {
    scene.forest.dispose();
    scene.woods.dispose();
    scene.things.dispose();
    scene.terrain.dispose();
    this.sky.letGo(scene.sky);
    this.gl.deleteBuffer(scene.block);
  }
  /** The eye's cells of the land's look and relief (look.ts, relief.ts), each beat. */
  private eyeLook = { cell: new Int32Array(3 * LOOK_COUNT), inside: new Float32Array(3 * LOOK_COUNT) };
  private eyeRelief = { cell: new Int32Array(3 * LATTICES.length), inside: new Float32Array(3 * LATTICES.length) };

  dispose() {
    this.ship?.dispose();
    this.huds?.dispose();
    this.navs?.dispose();
    this.marks?.dispose();
    this.gate.dispose();
    this.steam.dispose();
    this.sunSeen.dispose();
    this.shafts.dispose();
    this.forest.dispose();
    this.woods.dispose();
    this.things.dispose();
    this.terrain.dispose();
  }
}
