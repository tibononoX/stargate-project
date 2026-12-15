// A trial of a free camera (web/camera.html via cameraMain.tsx; on the hub at /tools/camera; the owner's requests, 2026-12-08: a camera that rose as one walked away,
// then one "more like a GTA would", and first person): walk away from the gate in any direction, endlessly. A real
// world's sky and light, all round, our gate, the DHD and the character; the land is rough, only made for this. Nothing of it is in the game,
// nothing is kept but which of its sections are open (lib/sections.ts). ?hour=18&day=12 (so many of its days from today: either, or &now=, holds its clock there, dayClock.ts; &pace=1, 10, 60 or 300 lets it run from there; none: live, the planet's own moment)&x=60&z=-40&turn=90&view=eyes (near, middle, far)&who=woman&bare (no menu button: Esc still opens the menu)&nodebug (no debug info nor frame rate)&fly=400000&tilt=60&fov=20 (the free camera, m up (after a jump, over the land there), degrees down, its view's width; &eyesfov=20: first person's view so much wider; &moon=0: before its first moon; &planet=6: six radii from the system's seventh planet, &away=900 so many, &phase=80 its sun and the eye so many degrees apart from it); docs/real-sky-plan/10 phase 8: &body=6 (the world the system's seventh planet, its gate's world's seed &seed), &land=-4.2,65 (where one comes down on it, a latitude and a longitude east of its prime meridian, degrees); docs/LAND_UP_CLOSE_PLAN.md phase 0: &seed=7 (another world), &at=-12.5,40.2 (a latitude and longitude, degrees: the chart there, x and z from there), &timing (the graphics card's own time a frame), &shot (`landShot` on the page once the land round is all made, for scripts/bench/landShots.mjs); docs/jumper-plan/09-flight.md: &jumper (the puddle jumper parked by the gate, one starting behind its ramp; &seed=18 its test world): as it opens.
import { EARTH_PACE, LAG, LORE_SEEDS, LORE_WORLDS, seasonAt, skyClock, starSystem, surfaceTemperature, yearOf, yearPhase, type Environment, type WeatherKind } from '@stargate/shared';
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import '../../app.css';
import kept from '../../defaults/camera.ts';
import { SaveDefaults } from '../../features/SaveDefaults.tsx';
import { Section } from '../../features/Section.tsx';
import { HelpTip } from '../../features/HelpTip.tsx';
import { AddressBook } from '../../features/AddressBook.tsx';
import { FpsCounter } from '../../features/FpsCounter.tsx';
import { VolumeControl } from '../../features/VolumeControl.tsx';
import { currentPlanet, useStore } from '../../lib/store.ts';
import { saved } from '../../lib/saved.ts';
import { MAX_HEAD_BOB, heardVolume } from '../../lib/settings.ts';
import { rangeFill } from '../../features/rangeFill.ts';
import { useKeyName } from '../../features/useKeyName.ts';
import { driven, pointOf, walked, walkerAt, type Walker } from '../../lib/character/anim/body.ts';
import { motionNow } from '../../lib/character/anim/motion.ts';
import { takesLetters } from '../../lib/character/controls.ts';
import { FootControls } from './footControls.ts';
import { FlyHand, handedOn } from './flyHand.ts';
import { FLIGHT, aloftOf, apsesOf, bodyAt, carried, chartField, chartOf as chartOfAloft, eyeTurn, flightMode, flown as flownBody, flownAloft, orbitOf, heightOver, parkedOf, quatOf, powered, tiltOf, tilted, tiltedEye, tiltedSkin, waysOf, FOLLOWS, ORBIT_BACK, followed, orbitBack, roundAndDown, waysIn, type Aloft, type Body, type Follow, type Q } from './jumperFly.ts';
import { LEAVE_HOLD, NO_RAMPS, THROTTLE_NONE, codeName, flightOf, heldOf, recentred, sourceName, stickMoved, throttleOf, type Ramps } from './binds.ts';
import { HEADLIGHT } from '../ships/jumper.ts';
import { hidStart } from './hid.ts';
import { keyName } from '../../lib/character/useKey.ts';
import { surfaceAt, type Ground, type Solid } from '../../lib/character/ground.ts';
import { moved, type Ground3 } from './onFoot.ts';
import { BUMP, rocksTopAt, rockSolids, roundSolid, type RockHere } from './rockSolids.ts';
import { modelFor } from '../../lib/character/models.ts';
import { G, JOGS, MOVES, MOVES_DEFAULTS, STILL, standing, type Input, type Mover } from '../../lib/character/moves.ts';
import { sayCue } from '../../lib/character/cues.ts';
import { BONE } from '../../lib/character/rig/skeleton.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { audio } from '../../lib/audio.ts';
import { soundWorld } from '../../lib/ambience/world.ts';
import { hearingAt, placeIn3d, tellSteps } from './hearing.ts';
import { BODY, onPlaced, onWorld } from './planet.ts';
import { atDhd } from '../../lib/dhd/place.ts';
import { pressedSoFar } from '../../lib/state.ts';
import { LandWatch, landShown } from './landShown.ts';
import { HORIZON_DEFAULTS, MAX_WAVES, WAVE_SECONDS, type Wave } from '../../lib/eventHorizon.ts';
import { HORIZON_RADIUS } from '../../lib/gateShine.ts';
import { serverNow } from '../../lib/store.ts';
import { VORTEX_DEFAULTS, caught, ownOf } from '../../lib/vortex.ts';
import { motionAt, useGateMotion, useGateMoves } from '../../features/gate/useGateMoves.ts';
import { TrialRenderer } from './glTrial.ts';
import { PLACES, SIT, seatOf, seated } from './seated.ts';
import { intoShip, outOfShip, type Parked } from '../ships/glShip.ts';
import { DIMMER_NAMES, DOWN, HEADLAMP, JUMPER_ASKED, cabinFor, dimmerTurned, LAMPS_AFTER, LAMPS_ALL, LAMPS_DARK, LAMPS_OUT, PARKED_LOOK, STANDS, aboardAt, blocksNear, carriedAboard, turnedAboard, doesTo, floorAt, floorsNear, inItsWay, lampsAsked, lampsKept, lampsOn, lampsLook, lampsShown, lookedAt, parkedOn, shipRoom, solidSoon, startBy, type LampsKept, type LampsWay, type ShipPart } from './jumperHere.ts';
import { rampOn, type RampWay } from '../ships/ramp.ts';
import { DOORS } from '../ships/bulkhead.ts';
import type { ShipLook } from '../ships/glShip.ts';
import { solidNow, type ShipSolid } from '../ships/solid.ts';
import type { Stops } from './rig.ts';
import { airAhead, kindAhead, askShownGrounds, COLORS, ENV, SEED, faceTo, galaxySky, globeAt, heavensFor, homeDust, systemMap, homeGroundAsk, homeGroundReady, moonFace, moonSeed, placedAt, skyAt, skyFrom, skyPlaced, type GlobeNow } from './world.ts';
import { ROCK_UNDER, inChart, rockCovered, rockGround, rockRadius, rockReach, rockShape, rockSurface, wayInChart, type RockShape } from './rock.ts';
import type { RockView } from './glRock.ts';
import { CRUISE_LEAST, FAR_FROM, FAR_TO, bodiesOf, craftFrom, cruised, edgeOf, farFrom, frameOf, intoLand, isFar, latLonUnder, moonSphere, mostAt, outOfLand, withinEdge, withinReach, withinSphere, type Body as SpaceBody, type FarEye } from './space.ts';
import { GM_EARTH, KEPT_OVER, aloftOfFar, carriedBy, carriedV, carryOf, groundFrameOf, groundTurn, spinMatching, spinShare, turnedWith, type GroundFrame, closesAt, drivenOn, driveTo, farOf, handedOver, handsAt, keptOut, levelFrame, moonMatching, moonReach, noseOf, ownMost, pullOf, rebased, movedBy, seenCarried, spaceMost, spaceShare, squared, starsWay, sunShown, type Carry, type Far, type Meets } from './jumperSpace.ts';
import { MIST } from './air.ts';
import { DAY_LEAST, PACES, dayMsOf, dayWords, hourDayOf, isLive, liveClock, momentOf, openingClock, paced, setHourDay, skyEvery, type DayClock } from './dayClock.ts';
import { DEFAULT_SEED, GATE, GATED, GATE_INDEX, GATE_WORLD, HOME_INDEX, INDEX, MOON, MOON_OF, SYSTEM_SEED, worldOf } from './planet.ts';
import { season } from './cover.ts';
import { RECENT, type CardTimer } from './cardTimer.ts';
import { FrameSplit, splitRows } from './frameSplit.ts';
import { playLog } from './debugLog.ts';
import { fromIt, originFor, skinFrom } from './farOrigin.ts';
import { PIECE_BYTES } from './glTerrain.ts';
import { atHeight, craftOf, flyerOf, levelled, moved as flown, turned, type Craft } from './flight.ts';
import { MADE, makeAhead, RADIUS, UP, chartOfLatLon, flatAt, flyerAt, latLonAt, landReady, frameAt, gateHere, gateOff, globeHeight, gravityHere, highestLand, homeAt, movedUnder, origin, outOf, planet, planetMade, recentre, spaceAt, takeAhead, wayTo, type Ahead, type Flyer, type V3 } from './globe.ts';
import { CENTRE, DHD_AT, KEYS, type GateNow } from './gateWorld.ts';
import { ANIMATION, AnimationSliders, FASTEST, changed, nowSaved, toSave, type Animation } from './Animation.tsx';
import { CameraHand } from './hand.ts';
import { Compass, type CompassDrive } from './Compass.tsx';
import { MapScreen, type MapHooks } from './MapScreen.tsx';
import { GROUND_HIGH, ORBIT_FROM, POIS, bearingOf, easedHigh, farWords, keptOn, levelFor, lookAt, onBall, onScreen, situationOf, wayTowards, zoomed, type Level, type Situation } from './mapLevels.ts';
import { gateBasis } from './heavens.ts';
import type { SurfaceMark } from './maps/StarMap.tsx';
import type { YouInSpace } from './maps/you.ts';
import { onGround } from './maps/ground.ts';
import { prepareMapFor } from './maps/renderers.ts';
import { CLIMB_MS, CLIMB_TURN, DIVE_MS, DIVE_TURN, FADE_MS, RISE_FADE_MS, between, eased, handoff, overhead, type PlanetShot } from './dive.ts';
import { EYES, bobEye, bobbed, headFrom, type Bob } from './bob.ts';
import { CursorShapes } from './CursorShapes.tsx';
import { DhdHand } from './dhdHand.ts';
import { KeyChoice } from './KeyChoice.tsx';
import { ControlsPage } from './ControlsPage.tsx';
import { airLimit, airOver, airSpeedOf, spaceFrom, type AirSpeed } from './airSpeed.ts';
import { MATCHING_LEAST, hudOf, matchingOf, type Hud, type Matching } from './jumperHud.ts';
import { onScreenTop } from './glHudPane.ts';
import { lampHit, lampsLit } from './jumperLampSounds.ts';
import { rampSounds } from './jumperRampSounds.ts';
import { craftShots } from '../../lib/ambience/craftShots.ts';
import { JumperFlightTuner } from './JumperFlightTuner.tsx';
import { bindsNow, useBinds } from './bindsKept.ts';
import { bookAfter, bookAside, bookBeside, dhdHints, inTheWay, type Book, type Hint } from './dhdUse.ts';
import { gateOfSeed } from './gates.ts';
import { OnPage } from './onPage.ts';
import { LOOK_AHEAD, lookMoved, lookStep, type Look } from './lookRound.ts';
import { navRows, type NavRow } from './navList.ts';
import { navHit, scrolled, type NavHit, type NavShow } from './navPicture.ts';
import { MARK_SHARE, markOf, markWords, targetOf } from './navMark.ts';
import type { MarkShow } from './glNavMark.ts';
import { bodyName, type BodyCard } from '../../lib/starMapCards.ts';
import { bodyCard } from './lightWords.ts';
import { useDialling } from './useDialling.ts';
import { STEPS_OUT, SWAP_AT, arrivalHere, arrivalInPlace, stepsOut, voyages, worldUrl, type Arrival, type Following, type Handed, type InPlace } from './voyage.ts';
import type { Heavens } from './heavens.ts';
import { wayOnPlanet, worldOfPlanet } from './otherWorld.ts';
import { PauseMenu } from './PauseMenu.tsx';
import { escapedAt, mouseGiven, type Menu } from './pause.ts';
import { DETAIL_DEFAULTS, DETAIL_RANGES, PRESETS, lodOf, nearOf, type Detail } from './detail.ts';
import { GROUND_PX } from './groundPaint.ts';
import { LEAST_PX, SMALL_REACH } from './glThings.ts';
import { modelOf } from './things.ts';
import { SIZED } from './thingPlaces.ts';
import { ONCE_BYTES } from './glLandOnce.ts';
import { NodesView } from './nodesView.ts';
import type { Terrain } from './glTerrain.ts';
import { GRID, LEAF, nearer, nodeSide } from './quadtree.ts';
import { REACH } from './lod.ts';
import { REACH as GRASS_NEAR } from './turf.ts';
import { cellKm, LEVELS, onMap } from './globeMap.ts';
import { BiomesHere } from './BiomesHere.tsx';
import { cellWay, nearestCover } from './coverMap.ts';
import { coversAt, groundAt, heightAt, oldLand } from './land.ts';
import { COVERS } from './cover.ts';
import { onSlope, tooSteep, RIG_DEFAULTS, VIEWS, eyeFor, rigAt, rigged, shifted, smooth, speedFor, wheeled, widened, type Rig, type RigSettings, type Sprung, type View } from './rig.ts';
import { TORCH, beamOf, easedBeam } from './torch.ts';
import './camera.css';

const WEATHERS = [['few', 'A few clouds'], ['scattered', 'Scattered clouds'], ['cloudy', 'Cloudy'], ['clear', 'Clear'], ['storm', 'Storm (its clouds only)']] as const;
/** The character's own rules end at the gate and the screen's sides: he walks this far in front of it, where there are none. */
const FROM = 4000;
const asked = new URLSearchParams(location.search);
/** How often the ear is placed again (ms): the sounds' ways glide between. */
const HEAR_EVERY = 100;
let heardAt = -Infinity;
/** Stepping through, s: the view goes dark, then he is out again. */
const THROUGH = { in: 0.28, out: 0.6 };
/** The trip through the wormhole this page is the end of, if any (voyage.ts), and what one keeps from the world before. */
const ARRIVAL = arrivalHere();
/**
 * The puddle jumper flown to another planet's page, all of it as it is, as it nears it (docs/jumper-plan/12 phase 3): where it is from that planet's middle,
 * in the system's axes, as the stars see it (jumperSpace.ts Far, its turn and turning too); what its drive adds (space mode); its power, its mode, its pods,
 * its throttle; its headlight, its lamps, its ramp and door; the seat one sits in and how one sees, the outside view's angle.
 */
type JumperHanded = {
  far: Aloft;
  drivePart: number;
  on: boolean;
  power: number;
  flies: boolean;
  pods: Body['pods'];
  throttle: typeof THROTTLE_NONE;
  reversed: boolean;
  head: boolean;
  lamps: LampsKept;
  lampsWay: LampsWay;
  ramp: { ramp: number; door: number };
  rampWay: { ramp: RampWay; door: RampWay };
  seat: number;
  view: View;
  orbit: { yaw: number; pitch: number; far: number };
  /** Its nav's picked body and its target, kept as it goes (docs/jumper-plan/13-nav.md phase 3); how far its list is scrolled; how fast it closed on its target. */
  nav?: { picked: string | null; target: string | null; scroll?: number; close?: { id: string; at: number; far: number; closing: number } | null };
  /**
   * The cockpit as the pilot left it, over to another world in place (docs/ONE_SYSTEM_PLAN.md phase 3): its dimmers (ships/controls.ts DIMMERS); his head
   * turned (lookRound.ts); when its far view was last moved by hand (ms); the keys' share of its axes on their way (binds.ts); its keys and buttons held
   * last beat, none held across read as pressed anew. (The keys held and the mouse as a stick: flyHand.ts handedOn.)
   */
  dials?: [number, number, number];
  looked?: Look;
  orbitMoved?: number;
  ramps?: Ramps;
  held?: { power: boolean; lights: boolean; ramp: boolean; mode: boolean; reverse: boolean };
};
/**
 * (`space`: the ship where it was from the planet's middle and its ways, in the system's axes, as one came down to it: docs/real-sky-plan/10 phase 8;
 * `jumper`: the puddle jumper, if that ship was it.)
 */
type Kept = { settings: RigSettings; detail: Detail; wide: number; flyingWide: number; eyesWider: number; animation: Animation; sound: boolean; ambience: boolean; debug: boolean; view: View; clock?: DayClock; torch?: boolean; space?: Omit<FarEye, 'of'>; jumper?: JumperHanded };
const KEPT = (ARRIVAL?.handed ?? null) as Kept | null;
/** Come down to this planet by ship (voyage.ts approach): no gate stepped out of. */
const BY_SHIP = ARRIVAL?.by === 'ship';
/** In the puddle jumper (docs/jumper-plan/12 phase 3): it as it was handed, seated in it; null, in none. */
const SHIP_CAME = BY_SHIP ? (KEPT?.jumper ?? null) : null;
/** Flying freely (the free camera): where the ship was, kept from its middle; null, come through the gate, in the jumper or opened here. */
const LANDED = BY_SHIP && !SHIP_CAME ? (KEPT?.space ?? null) : null;
/**
 * Nearing another planet: within so many of its radii, heading for it, its own page is made ahead, unseen (docs/real-sky-plan/10 phase 8: some 20 s at full
 * Supercruise before it takes the ship, at voyage.ts SWAP_AT); given up past GIVE_UP.
 */
const PREPARE_FROM = 3000;
/**
 * The free camera out past its own world's sphere, and handed to the next world's page as it nears it, as a tool only (`&roam`; `&planet=`, by another
 * planet for a picture of it, the same): in play the other worlds are reached by ship (docs/real-sky-plan/10 phase 9, "only by ship").
 */
const ROAM = asked.has('roam') || asked.has('planet');
/** A moon's page's own dust's phase law, its land lit so from high up (world.ts homeDust); none, a planet's. */
let DUST = homeDust();
const GIVE_UP = 4000;
/**
 * A big moon's page (docs/real-sky-plan/11 phase 5): made ahead within so many of its spheres (space.ts moonSphere), heading for it, or within it whatever
 * the way; given up past MOON_GIVE_UP. On its page, its planet's made ahead going out past MOON_OUT of its sphere; the ship over to it past MOON_LEAVES.
 */
const MOON_PREPARE = 3;
const MOON_GIVE_UP = 4;
const MOON_OUT = 0.6;
const MOON_LEAVES = 1.1;
/** Which of the system's planets one may come down to: the gate's world, and those with ground (otherWorld.ts worldOfPlanet). */
const landable = new Map<number, boolean>();
const canLand = (index: number) => {
  if (!landable.has(index)) landable.set(index, index === GATE_INDEX || worldOfPlanet(SYSTEM_SEED, index) !== null);
  return landable.get(index)!;
};
/** His flashlight (torch.ts): on or off, carried through the gate; its beam's way as it eases, the clicks it made. */
let torchLit = KEPT?.torch ?? false;
let beam: V3 | null = null;
let clicks = 0;
/** Through one's own eyes, how far before its surface a wormhole takes one, m. (Coming out of the gate there, voyage.ts `STEPS_OUT`, the world is shown once its land is: landShown.ts.) */
const COMES = { eyes: 0.35 } as const;
/** One's last view is given to the tunnel at most so many pixels across. */
const SEEN = 1600;
/** The land as the camera has it while the event horizon is there: it never goes to the other side of it from him. */
const pastDisc = (side: number) => (x: number, z: number) => (Math.abs(x) < 2.6 && z * Math.sign(side) < 0.12 ? 99 : heightAt(x, z));
/** Nobody goes into the event horizon before it is calm. */
const SHUT: Solid = { x0: -2.5, x1: 2.5, z0: FROM - 0.06, z1: FROM + 0.06, top0: 99, top1: 99 };
const WHO = asked.get('who') === 'woman' ? 'woman' : 'man';
const number = (name: string, or: number) => (Number.isFinite(Number(asked.get(name) ?? NaN)) ? Number(asked.get(name)) : or);

/**
 * Where his own space is from the chart (lib/character's, its gate's rules far off): the chart's x, z plus this. Moved with the chart (globe.ts
 * recentre), so that he never jumps; set back to (0, FROM) as he lands, goes home, or stands still far from it (`REBASE`): his bones are kept in
 * 32-bit numbers in it.
 */
const shift = { x: 0, z: FROM };
const REBASE = 1000;
/** The gate's solids, made for it in his space at (0, FROM), where it is now in it. */
const inWalker = (b: Solid): Solid => ({ ...b, x0: b.x0 + shift.x, x1: b.x1 + shift.x, z0: b.z0 + shift.z - FROM, z1: b.z1 + shift.z - FROM });
/** The chart moves on (docs/PLANET_TERRAIN_PLAN.md phase 6): to the gate's own within so far of it, m, away from it past so far; elsewhere, once one is so far from its middle. */
const GATE_HOME = [2500, 3000] as const;
const RECENTRE = 1500;
const post = (x: number, z: number, r: number): Solid => ({ x0: x + shift.x - r, x1: x + shift.x + r, z0: z + shift.z - r, z1: z + shift.z + r, top0: 99, top1: 99 });
/** The rocks round him, as they lie (rockSolids.ts): what he bumps into and stands on. */
let rocksRound: readonly RockHere[] = [];
/** The puddle jumper's floors where it stands turned otherwise than square to the chart (jumperHere.ts floorAt): ground he stands on, on the chart. */
let floorRound: (x: number, z: number) => number = () => -Infinity;
/** Aboard the jumper, the ground under him none but its floors: how low he would fall (its frame's foot, some way down); none, the world's ground. */
let aboardLow: number | null = null;
/** `?jumper&pilot`: seated in the jumper's pilot's seat as the page opens. */
const PILOT_ASKED = asked.has('pilot');
/** How far the view turns as the mouse goes, looking round in flight, radians a pixel. */
const LOOKS = 0.0035;
/** The air of the world where the gate stands, for the jumper's speed (airSpeed.ts), worked out again as the world is placed. */
let airKept: { env: Environment; air: AirSpeed } | null = null;
// (Another world placed in this one's stead: what was round him on it, and its air, let go. planet.ts setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => {
  DUST = homeDust();
  Object.assign(shift, { x: 0, z: FROM });
  rocksRound = [];
  floorRound = () => -Infinity;
  aboardLow = null;
  airKept = null;
});
const airHere = (): AirSpeed => {
  if (airKept?.env !== ENV) airKept = { env: ENV, air: airSpeedOf(ENV.atmosphere, surfaceTemperature(ENV), BODY.scaleHeight) };
  return airKept.air;
};
const dotV = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
/** How high over its frame's foot the view from outside goes round it, m. */
const ORBIT_OVER = 2.4;
/** The views from its pilots' seats (hand.ts `only`): from his eyes, from outside it. */
const PILOT_VIEWS: readonly View[] = ['eyes', 'far'];
/** The jumper as if it stood level, round as it is: what is posed in it before it is turned with its tilt (jumperFly.ts tiltOf). */
const levelOf = (p: Parked): Parked => ({ at: p.at, yaw: p.yaw });
/** What the jumper's radio altimeter meets at a place of the chart: the land, or the sea's top over it. */
const radioAt = (x: number, z: number) => Math.max(groundAt(x, z), planet().sea);
/** The jumper's eye seen from as the free camera's is (the land from above, the sky from where it is) from so high over the land, m. */
const JUMPER_ALOFT = 1000;
/** Coming down out of space (airSpeed.ts spaceFrom), the jumper is on the chart again so much lower, a share of where it begins (not back and forth across it). */
const ALOFT_BACK = 0.1;
const unitOf = (v: readonly number[]): V3 => {
  const l = Math.hypot(v[0]!, v[1]!, v[2]!) || 1;
  return [v[0]! / l, v[1]! / l, v[2]! / l];
};
/**
 * The jumper's orbit as the stars see it (jumperFly.ts apsesOf): where it is from the planet's middle and how fast it goes in the land's frame (kept so high
 * up, else from the chart: its arcs at the radius, ways across, as fast at its own height), the land's turning added.
 */
function apsesNow(ship: Body, aloft: Aloft | null, spin: V3): { apo: number; peri: number } {
  let p: V3;
  let v: V3;
  if (aloft) [p, v] = [aloft.p, aloft.v];
  else {
    const up = wayTo(ship.at[0], ship.at[2]);
    const r = RADIUS + ship.at[1];
    const k = r / RADIUS;
    const [right, high, back] = frameAt(up);
    p = [up[0] * r, up[1] * r, up[2] * r];
    v = [0, 1, 2].map((i) => right![i]! * ship.v[0] * k + high![i]! * ship.v[1] + back![i]! * ship.v[2] * k) as unknown as V3;
  }
  const turned: V3 = [spin[1] * p[2] - spin[2] * p[1], spin[2] * p[0] - spin[0] * p[2], spin[0] * p[1] - spin[1] * p[0]];
  return apsesOf(p, [v[0] + turned[0], v[1] + turned[1], v[2] + turned[2]], gravityHere() * G, RADIUS);
}
/**
 * The jumper's speed as it truly is, in the chart's ways where it is, for its HUD (docs/jumper-plan/12 phase 2): on the chart its arcs at the radius made
 * its own height's; kept from the planet's middle, as the land sees it; out in space, as the stars see it from the body that holds it.
 */
function seenOf(ship: Body, aloft: Aloft | null, far: { f: Far; axes: readonly V3[] } | null): V3 {
  if (!aloft) {
    const k = (RADIUS + ship.at[1]) / RADIUS;
    return [ship.v[0] * k, ship.v[1], ship.v[2] * k];
  }
  const v = far ? intoLand({ axes: far.axes as [V3, V3, V3] }, far.f.v) : aloft.v;
  const [right, up, back] = frameAt(unitOf(aloft.p));
  const dot = (a: readonly number[]) => a[0]! * v[0] + a[1]! * v[1] + a[2]! * v[2];
  return [dot(right!), dot(up!), dot(back!)];
}
const along3 = (p: V3, way: V3, k: number): V3 => [p[0] + way[0] * k, p[1] + way[1] * k, p[2] + way[2] * k];
/**
 * Each moon's ground as it lies now, by its key among the bodies (space.ts bodiesOf), in the land's frame: its axis and its face to its planet
 * (neighbours.ts moonFace), as the sky draws it (world.ts planetsFrom: docs/real-sky-plan/11 phase 2).
 */
function moonGroundsOf(h: Heavens): Map<string, GroundFrame> {
  const out = new Map<string, GroundFrame>();
  h.moons.forEach((m, i) => out.set(`moon${i}`, groundFrameOf(m.axis, moonFace(m.axis, [-m.at[0], -m.at[1], -m.at[2]]))));
  for (const p of h.planets)
    p.moons.forEach((m, i) => out.set(`planet${p.index}moon${i}`, groundFrameOf(m.axis, moonFace(m.axis, [p.way[0] * p.far - m.at[0], p.way[1] * p.far - m.at[1], p.way[2] * p.far - m.at[2]]))));
  const g = h.giant;
  g?.moons.forEach((m, i) => out.set(`giantmoon${i}`, groundFrameOf(m.axis, moonFace(m.axis, [g.at[0] - m.at[0], g.at[1] - m.at[1], g.at[2] - m.at[2]]))));
  return out;
}
/** The small moons' shapes (rock.ts), made once, by their ids; their system, for their surfaces' age and which planets are giants. */
const rockShapes = new Map<string, RockShape>();
let rockSystem: ReturnType<typeof starSystem> | null = null;
/**
 * The small moons as the rocks they are (docs/real-sky-plan/11 phase 3: under rock.ts ROCK_UNDER of radius), by their keys among the bodies (space.ts
 * bodiesOf): each its id and its shape from its own seed (otherWorld.ts moonSeed, as its world's), its craters by its surface (rock.ts rockSurface: as old as
 * its system's star, its system's bombardment, more round a giant; docs/terrain/2-geology.md 2.9).
 */
function rocksOf(h: Heavens): Map<string, { id: string; shape: RockShape }> {
  const out = new Map<string, { id: string; shape: RockShape }>();
  rockSystem ??= starSystem(GATE_WORLD, SYSTEM_SEED);
  const giant = (index: number) => /giant/.test(rockSystem!.planets[index]?.kind ?? '');
  const add = (key: string, m: { id: string; radius: number; mass: number; surface: string }, round: number | 'giant') => {
    if (m.radius >= ROCK_UNDER) return;
    let shape = rockShapes.get(m.id);
    if (!shape) {
      const seed = moonSeed(SYSTEM_SEED, m.id);
      const surface = rockSurface(SYSTEM_SEED, seed, { age: rockSystem!.star.age, giant: round === 'giant' || giant(round), ice: m.surface === 'ice' || m.surface === 'haze', gravity: (GM_EARTH * m.mass) / m.radius ** 2 });
      rockShapes.set(m.id, (shape = rockShape(seed, m.radius, surface)));
    }
    out.set(key, { id: m.id, shape });
  };
  h.moons.forEach((m, i) => add(`moon${i}`, m, HOME_INDEX));
  for (const p of h.planets) p.moons.forEach((m, i) => add(`planet${p.index}moon${i}`, m, p.index));
  // (And the giant's other moons, the world's sisters: phase 3 meant them, the sky had them not.)
  h.giant?.moons.forEach((m, i) => add(`giantmoon${i}`, m, 'giant'));
  return out;
}
/** Small moons as rocks drawn from out of the air: so many of its scale heights over its ground (what of it is left over the eye, e^-12, shows nothing). */
const ROCKS_OVER = 12;
/** And from no farther than so many of their reaches: a 10 km one there is under a pixel. */
const ROCKS_WITHIN = 3000;
/**
 * The small moons seen as the rocks they are (glRock.ts; docs/real-sky-plan/11 phase 3), from `eye` (from the planet's middle, in its land's frame), the
 * sky as it is (`h`): each placed on the chart the scene is drawn on from `anchor` (the jumper's place there and on the chart, else the eye's: rock.ts
 * inChart), turned as its ground is (`moonGroundsOf`), lit as much as it sees its sun. One a nearer body covers some of is left to the sky (rockCovered).
 */
function rocksSeen(h: Heavens, eye: V3, anchor: { land: V3; chart: V3; frame: readonly V3[] }): RockView[] {
  const rocks = rocksOf(h);
  if (!rocks.size) return [];
  const bodies = bodiesOf(h, RADIUS);
  const grounds = moonGroundsOf(h);
  const sun = bodies.find((b) => b.kind === 'sun')!;
  return bodies.flatMap((b) => {
    const rock = rocks.get(b.key);
    const rows = grounds.get(b.key);
    if (!rock || !rows) return [];
    const reach = rockReach(rock.shape);
    if (Math.hypot(b.at[0] - eye[0], b.at[1] - eye[1], b.at[2] - eye[2]) > ROCKS_WITHIN * reach) return [];
    const others = bodies.filter((o) => o.key !== b.key && o.kind !== 'sun' && o.kind !== 'star');
    if (rockCovered(eye, { at: b.at, reach }, others)) return [];
    return [{ id: rock.id, shape: rock.shape, at: inChart(anchor, b.at), rows: rows.map((r) => wayInChart(anchor.frame, r)) as unknown as RockView['rows'], reach, sun: sunShown(b.at, sun, others) }];
  });
}
/** Carried by a rock (`rocksOf`), its ground under the jumper is kept from as a ball within it: so far under it the guard holds it (jumperSpace.ts keptOut), m. */
const ROCK_KEPT_UNDER = 1;
/** The bodies kept from (jumperSpace.ts keptOut; `keys` theirs), the rock it is carried by (`key`) as its ground under it is (`ground`), a little within it: its legs land it on it. */
function keptFrom<O extends { at: V3; radius: number }>(others: readonly O[], keys: readonly string[], key: string | undefined, p: V3, ground: ((way: V3) => number) | null): O[] {
  return ground ? others.map((o, i) => (keys[i] === key ? { ...o, radius: ground(along3(p, o.at, -1)) - KEPT_OVER - ROCK_KEPT_UNDER } : o)) : [...others];
}
/**
 * The moons among `near` (bodies about the jumper, `moved`: each where it is in the frame it is kept in and how fast it goes there), with how near each
 * carries it (jumperSpace.ts moonReach: by its planet's mass and how far it is from it, `bodies` as space.ts has them).
 */
function moonsOf(bodies: readonly SpaceBody[], near: readonly SpaceBody[], moved: readonly { at: V3; v: V3; moved: V3 }[]) {
  return near.flatMap((b, i) => {
    const planet = b.kind === 'moon' ? bodies.find((o) => (b.of === undefined ? o.kind === 'home' : b.of < 0 ? o.kind === 'giant' : o.key === `planet${b.of}`)) : undefined;
    if (!planet) return [];
    const from = Math.hypot(b.at[0] - planet.at[0], b.at[1] - planet.at[1], b.at[2] - planet.at[2]);
    return [{ key: b.key, at: moved[i]!.at, v: moved[i]!.v, moved: moved[i]!.moved, radius: b.radius, mass: b.mass, reach: moonReach(b, from, planet.mass) }];
  });
}
/** Carried with a moon, its planet's pull so much less and the moon's on it (jumperFly.ts flownAloft `own`, `pulls`). */
const pulledBy = (c: Carry | null) => (c ? { own: 1 - c.share, pulls: [{ at: c.at, mu: c.mu * c.share }] } : {});
/** Carried by a moon at least half, the moon is the world it flies by: level over it, its ground under its radio altimeter, its pull (`flownByMoon`). */
const moonWorld = (c: Carry | null): Carry | null => (c && c.share >= 0.5 ? c : null);
/**
 * Flown by a moon as by its world (`moonWorld`): from the moon's middle, level over its ground, its radio altimeter reading its height over it (hover and
 * flight mode's floor held over the moon), no air; its pull as much as it carries it, its planet's (at `planetAt`, G times its mass `planetMu`, in the
 * same frame) the rest. The other bodies about it (`others`, the moon among them, `keys` theirs) kept from as before.
 */
function flownByMoon(b: Body, a: Aloft, asks: Parameters<typeof flownAloft>[2], c: Carry, others: readonly { at: V3; radius: number; v: V3 }[], keys: readonly string[], planetAt: V3, planetMu: number, drift: V3, step: number, speeds: { fastest?: number; closes?: number }, shape?: (way: V3) => number) {
  const rel = (x: V3) => along3(x, c.at, -1);
  const bodies = others.flatMap((o, i) => (keys[i] === c.key ? [] : [{ ...o, at: rel(o.at) }]));
  const next = flownAloft(b, { ...a, p: rel(a.p) }, asks, { gravity: c.mu / c.radius ** 2, radius: c.radius, spin: [0, 0, 0], top: 0, ...speeds, bodies, drift, own: c.share, pulls: [{ at: rel(planetAt), mu: planetMu * (1 - c.share) }], ...(shape ? { shape } : {}) }, levelFrame, step);
  return { body: next.body, aloft: { ...next.aloft, p: along3(next.aloft.p, c.at, 1) } };
}
/**
 * Whether the jumper is matching the ground's turning, as it comes down from space onto a planet whose short day turns it fast (jumperHud.ts matchingOf,
 * docs/jumper-plan/12): its speed as the land sees it, its drive's push, the land's turning, all in the chart's ways where it is.
 */
function matchingNow(ship: Body, aloft: Aloft | null, spin: V3): Matching | null {
  if (!ship.drove) return null;
  const up = aloft ? unitOf(aloft.p) : wayTo(ship.at[0], ship.at[2]);
  const r = aloft ? Math.hypot(...aloft.p) : RADIUS + ship.at[1];
  const m = matchingOf(seenOf(ship, aloft, null), ship.drove, outOf(frameAt(up), spin), r, FLIGHT.bear * 9.80665);
  return m && { what: 'GROUND SPIN', ...m };
}
/**
 * The land's frame turning with the planet, radians a second about its axis, in that frame (docs/jumper-plan/12 phase 1: what a ship flying free feels of it):
 * once in its world's own day, a world locked to its sun once a year, the other way round a retrograde one; none while the clock is held. Its world's own
 * day: as many hours as the game's lasts minutes (shared EARTH_PACE: the game's clock runs its worlds' sixty times as fast). By the game's own, minutes
 * long, its ground went round faster than an orbit goes: the jumper was flung off near the ground at some 18 g, and came down from space at tens of km/s
 * against it.
 */
function spinOf(clock: DayClock): V3 {
  if (clock.speed <= 0) return [0, 0, 0];
  const day = (ENV.day.locked !== undefined ? yearOf(ENV, SEED).hours * 60 : ENV.day.minutes) * 60 * EARTH_PACE;
  const w = ((BODY.retrograde ? -1 : 1) * 2 * Math.PI) / day;
  const { axis } = gateBasis(planet().place.latitude, planet().place.facing);
  return [axis[0] * w, axis[1] * w, axis[2] * w];
}
/** The cockpit's two seats, where it is flown from. */
const PILOTS = PLACES.flatMap((p, i) => (p.name.includes('pilot’s seat') ? [i] : []));
/** The ring where it goes into the ground, the DHD. */
const BUILT: readonly Solid[] = [...[-2.75, 2.75].map((x) => ({ ...post(x, 0, 0.3), x0: x - 0.75, x1: x + 0.75 })), post(DHD_AT.x, DHD_AT.z, 0.5)];
/** He stands so far over the ground, m: on a slope it came up through his soles. */
const OVER_GROUND = 0.008;
const ground: Ground3 = {
  eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 },
  footing: 'buried',
  raised: 0,
  view: { width: 2e6, height: 1e3 },
  free: false,
  solids: [],
  blocks: BUILT,
  cover: null,
  // (The rocks round him a ground too, where he stands on them: rockSolids.ts.)
  earth: (x, z) =>
    aboardLow !== null
      ? Math.max(aboardLow, floorRound(x - shift.x, z - shift.z)) + OVER_GROUND
      : Math.max(groundAt(x - shift.x, z - shift.z) + OVER_GROUND, rocksTopAt(rocksRound, x - shift.x, z - shift.z) + OVER_GROUND, floorRound(x - shift.x, z - shift.z) + OVER_GROUND),
  back: () => 1,
  line: 0,
  drawn: () => -4,
  round: false,
  // (What is near the ground bumped onto, as high as his knee: rockSolids.ts BUMP.)
  step: BUMP,
};

type Numbers = { [K in keyof RigSettings]: RigSettings[K] extends number ? K : never }[keyof RigSettings];
type Boxes = Exclude<keyof RigSettings, Numbers>;
type Row = { key: Numbers; label: string; min: number; max: number; step: number; unit: string };
const row = (key: Numbers, label: string, min: number, max: number, step: number, unit = ''): Row => ({ key, label, min, max, step, unit });
/** Where a group is in the panel (the owner's request, 2026-12-10: the character's, its camera's, its controls', its graphics', each closed). */
type Where = 'character' | 'camera' | 'flying' | 'controls';
const GROUPS: readonly { title: string; in: Where; boxes: readonly { key: Boxes; label: string }[]; rows: readonly Row[] }[] = [
  {
    title: 'The camera',
    in: 'camera',
    boxes: [],
    rows: [row('far', 'How far behind', 2, 12, 0.1, ' m'), row('high', 'Height it looks at', 0.6, 2.5, 0.05, ' m'), row('rest', 'Default tilt', -10, 45, 1, '°'), row('up', 'As far as it looks up', 0, 85, 1, '°'), row('down', 'As far as it looks down', 10, 85, 1, '°'), row('eyes', 'First person, eye height', 1.2, 2, 0.01, ' m')],
  },
  {
    title: 'Sideways',
    in: 'camera',
    boxes: [],
    rows: [
      row('slack', 'I drift on the screen, at most', 0, 2.5, 0.05, ' m'),
      row('slackTime', 'Time I take to drift', 0.2, 8, 0.1, ' s'),
      row('centre', 'Time to recentre, going forward', 0.2, 12, 0.1, ' s'),
      row('keep', 'But stays this far off centre', 0, 1, 0.05, ' m'),
      row('side', 'Over the shoulder, at most', 0, 2, 0.05, ' m'),
      row('sideFrom', 'Over the shoulder from', 0, 85, 1, '°'),
      row('sideAngle', 'Wholly over it at', 10, 90, 1, '°'),
      row('sideWait', 'Wait before it does', 0, 5, 0.1, ' s'),
      row('drift', 'Time it takes', 0.2, 10, 0.1, ' s'),
    ],
  },
  {
    title: 'Following',
    in: 'camera',
    boxes: [{ key: 'follows', label: 'Swing back as I move' }],
    rows: [row('wait', 'Wait before it does', 0, 6, 0.1, ' s'), row('follow', 'How strongly', 0.1, 5, 0.1, ''), row('followFrom', 'Only faster than', 0, 6, 0.1, ' m/s'), row('followAngle', 'Only going within this angle of the view', 0, 180, 5, '°'), row('back', 'Farther back in a sprint', 0, 4, 0.1, ' m'), row('widerJog', 'Wider in a jog', 0, 25, 1, '°'), row('wider', 'Wider still in a sprint', 0, 25, 1, '°'), row('widens', 'Time it takes to widen', 0.1, 6, 0.1, ' s')],
  },
  {
    title: 'Looking round',
    in: 'controls',
    boxes: [{ key: 'invert', label: 'Up and down the other way' }],
    rows: [row('mouse', 'Mouse', 0.1, 4, 0.1, ' ×'), row('turn', 'Stick and arrows, across', 30, 400, 5, '°/s'), row('turnUp', 'Stick and arrows, up and down', 20, 300, 1, '°/s'), row('soft', 'Softness (none in first person)', 0.01, 0.6, 0.01, ' s')],
  },
  {
    title: 'Speeds',
    in: 'character',
    boxes: [],
    rows: [row('slowest', 'Slowest', 0.3, 3, 0.1, ' m/s'), row('fastest', 'Fastest, not sprinting', 1, MOVES.sprint, 0.1, ' m/s'), row('jogs', 'Walks below, jogs above', 1.5, 2.8, 0.05, ' m/s'), row('jogLeast', 'Slowest jog', 1.5, MOVES.sprint, 0.1, ' m/s'), row('sprint', 'Sprint', 4, 8.4, 0.1, ' m/s'), row('uphill', 'Slower up a steep slope', 0, 80, 5, ' %'), row('downhill', 'Slower down one', 0, 80, 5, ' %'), row('level', 'Slopes that don’t slow me, up to', 0, 15, 0.5, '°'), row('sprintUp', 'No sprinting uphill from', 5, 60, 1, '°'), row('sprintDown', 'No sprinting downhill from', 5, 60, 1, '°'), row('shift', 'Time from one speed to another', 0.1, 4, 0.1, ' s')],
  },
  {
    title: 'Flying',
    in: 'flying',
    boxes: [
      { key: 'over', label: 'Stay over the ground' },
      { key: 'slows', label: 'Slow down near the ground' },
      { key: 'horizon', label: 'Keep level with the land' },
    ],
    rows: [row('roll', 'Rolling', 10, 360, 5, '°/s'), row('zoom', 'Narrowing or widening the view', 1.1, 8, 0.1, ' × a second')],
  },
  {
    title: 'Joystick curves',
    in: 'controls',
    boxes: [],
    rows: [row('curveX', 'Right stick, across', 0.5, 4, 0.1), row('curveY', 'Right stick, up and down', 0.5, 4, 0.1), row('curveWalk', 'Left stick, my speed', 0.5, 4, 0.1), row('dead', 'Right stick, dead zone', 0, 40, 1, ' %')],
  },
  { title: 'The map', in: 'camera', boxes: [], rows: [row('mapFar', 'How high', 100, 6000, 50, ' m'), row('mapTilt', 'How steep', 35, 89, 1, '°')] },
];

/** A stick's curve: how far it is pushed, across; what that gives, up. */
const Curve = ({ power }: { power: number }) => (
  <svg className="camera-trial-curve" viewBox="-1 -1 42 42" aria-hidden="true">
    <path d="M0 0V40H40" />
    <polyline points={Array.from({ length: 21 }, (_, i) => `${i * 2},${(40 - 40 * (i / 20) ** power).toFixed(1)}`).join(' ')} />
  </svg>
);
/** What his legs do now. */
function doing(m: Mover, w: Walker | null, dashes: boolean): string {
  if (m.act) return 'climbing';
  if (!m.grounded) return m.vy > 0 ? 'jumping' : 'falling';
  const fast = Math.hypot(m.vx, m.vz);
  if (m.crouched) return fast > 0.1 ? 'crouched, walking' : 'crouched';
  if (fast < 0.1) return 'standing';
  const runs = w?.recorded && motionNow(w.manner.motion)?.runs[Math.floor(w.recorded.at)];
  return runs || fast > 3 ? (dashes && fast > 4 ? 'sprinting' : 'jogging') : 'walking';
}
/** The planet terrain (docs/PLANET_TERRAIN_PLAN.md phase 2), or the ring mesh it replaces (?terrain=old), whose finer levels' reach had its slider. */
const NEW_TERRAIN = asked.get('terrain') !== 'old';
// (The old ring mesh's trees by its old rule, as its colours: land.ts oldLand.)
oldLand.on = !NEW_TERRAIN;
/** A world without seasons (shared seasonAt: its axis tilted under 3°). */
const STILL_YEAR = seasonAt(ENV, SEED, 0) === null;
/** What a script waiting for the shot reads (`?shot`, scripts/bench/landShots.mjs): whether the land round is all made, where one is, the card's time. */
type Shot = { ready: boolean; go?: (to: ShotTo) => void; trial?: (which: number) => void; once?: () => unknown; woods?: () => unknown; probe?: (x: number, y: number) => unknown; skyLight?: () => unknown; light?: () => unknown; sun?: () => unknown; sources?: () => unknown; detail?: (d: Partial<Detail>) => void; beats?: number; at?: { latitude: number; longitude: number }; timing?: ReturnType<CardTimer['medians']> | null; programs?: number | null };
/**
 * A place to go to (`landShot.go`): its latitude and longitude, degrees; so far back from it, m (looking at it), so high over its land (flying), its
 * view turned and tilted, degrees; the gate's hour then (the place's own is the gate's less its longitude east of the gate over 15°); `aim`: tilted,
 * once it is set down, to look at the place itself, in the view's middle (scripts/bench/landApproach.mjs).
 */
type ShotTo = { latitude: number; longitude: number; back?: number; fly?: number; turn?: number; tilt?: number; hour?: number; aim?: boolean };
/** The debug panel's world: its name (a canon world's, or as the address book names a seed's: gates.ts worldOf); how high space begins, m; how near the gate is at it, m. */
/** A moon's name, as the star system map has it ("Moon b" round the gate's world, "VI a" round the sixth planet). */
function moonName(id: string): string {
  const map = systemMap();
  const body = map.byId.get(id);
  return body ? bodyName(map, body) : id;
}
const GATE_NAME = LORE_WORLDS.find((w) => LORE_SEEDS[w.name]?.[0] === SYSTEM_SEED)?.name ?? `World ${SYSTEM_SEED}`;
/** (Another planet of its system: so many from its star, docs/real-sky-plan/10 phase 8; a moon, as the star system map names it: docs/real-sky-plan/11 phase 5.) */
const worldName = () => (GATED ? GATE_NAME : MOON ? `${GATE_NAME}'s system, ${moonName(MOON)}` : `${GATE_NAME}'s system, planet ${INDEX! + 1}`);
let WORLD_NAME = worldName();
// (Made again for another world placed in this one's stead: planet.ts setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => void (WORLD_NAME = worldName()));
const SPACE_FROM = 100_000;
const AT_GATE = 30;
const SHOT: Shot | null = asked.has('shot') ? ((globalThis as { landShot?: Shot }).landShot = { ready: false }) : null;
// The planet and the gate's place on it, worked out once (globe.ts): its sky turned as the gate faces there.
faceTo(planet().place.facing);
const groundUnder = (x: number, z: number) => (NEW_TERRAIN || Math.hypot(x, z) < MADE ? Math.max(planet().sea, heightAt(x, z)) : globeHeight(x, z));
/** As the sky has it: right, up, ahead. */
const ahead = ([x, y, z]: V3): V3 => [x, y, -z];
const degrees = (radians: number) => Math.round((radians * 180) / Math.PI);
const round360 = (d: number) => ((d % 360) + 360) % 360;
/** How far the land is detailed: its sliders (detail.ts). */
const DETAIL_ROWS: { key: keyof Detail; label: string; unit: string }[] = [
  { key: 'near', label: "The ground's fine look, how far", unit: ' m' },
  { key: 'parallax', label: "The ground's depth, how far", unit: ' m' },
  { key: 'shafts', label: 'The sun through the leaves', unit: ' %' },
  { key: 'grass', label: 'Grass, how far', unit: ' m' },
  { key: 'trees', label: 'Trees, how far', unit: ' km' },
  { key: 'things', label: 'Rocks and plants, how far', unit: ' km' },
  { key: 'levels', label: 'Terrain detail, how far', unit: ' ×' },
];
/** How far off a big bush is as small as any is drawn, m, on a screen that shows a metre a metre away as some 900 pixels (the settings' "?"). */
const BUSH_TO = (900 * 2 * modelOf('bush').radius * (SIZED.bush[0] + SIZED.bush[1])) / LEAST_PX;
const DETAIL_SHOWN = DETAIL_ROWS.filter((r) => !(NEW_TERRAIN && r.key === 'levels'));
/** The planet terrain's own (detail.ts; docs/PLANET_TERRAIN_PLAN.md phase 8). */
const TERRAIN_ROWS: { key: keyof Detail; label: string; unit: string }[] = [
  { key: 'K', label: 'How fine far off', unit: ' ×' },
  { key: 'finest', label: 'As fine as can be, how far', unit: ' m' },
  { key: 'morph', label: 'Turning into the coarser', unit: '' },
  { key: 'work', label: 'Made a beat', unit: '' },
  { key: 'memory', label: 'Pieces held', unit: '' },
  { key: 'shadow', label: "The land's shadow, how far", unit: ' km' },
];
/** The terrain's switches (detail.ts, 1 or 0). */
const TERRAIN_SWITCHES: { key: keyof Detail; label: string }[] = [{ key: 'relief', label: 'The finest relief, pixel by pixel' }];
/** The terrain's choices (detail.ts `once`, `edges`; glLandOnce.ts): what each value is. */
const TERRAIN_CHOICES: { key: keyof Detail; label: string; values: readonly string[] }[] = [
  { key: 'once', label: 'The land from 3 km up, coloured', values: ['as before', 'at one sample a pixel', 'once a pixel'] },
  { key: 'edges', label: 'Its edges', values: ["the card's samples", 'a smoothing filter'] },
];
/** The box of figures is written this often, ms. */
const FIGURES = 100;
/** How low the free camera goes over the ground when it stays over it, m: down to it, a hair over the view's nearest depth (glTrial.ts, 8 cm) so the ground isn't cut. */
const FLY_LEAST = 0.1;
/** How wide the view is, degrees; flying; through their eyes, so much wider (the owner's request, 2026-12-10: "a dedicated +xx FOV slider for 1st person"). */
const WIDE = saved({ wide: 35, flying: 60, eyesWide: 20 }, kept);
/** Through their eyes, how much wider the view may be, degrees. */
const EYES_WIDER = 60;
/** Flying, how wide the view may be, degrees: from a telescope's to a fish-eye's. */
const FLYING_WIDE = [2, 140] as const;
/** Flying, back to level: how long it takes once asked (ms), how softly (s). */
const LEVELLING = [700, 0.12] as const;
/** The free camera's speed, m/s: the slowest and the fastest it is set to; near the ground (or a moon's) it goes no faster than this, higher up so much of its height a second: it never falls on it. */
const FLIES = [2, 100_000_000] as const;
const NEAR_GROUND = 5000;
const OF_HEIGHT = 1.3;
/** Light's own. */
const LIGHT = 299_792_458;
/** Into Supercruise at so much of the most it may go (space.ts): its throttle, the wheel, the triggers, W and S setting it from there. */
const CRUISE_THROTTLE = 0.75;
/** A body of the system as the free camera's words have it. */
const nameOf = (b: SpaceBody) =>
  b.kind === 'home' ? 'the planet' : b.kind === 'sun' ? 'the sun' : b.kind === 'star' ? 'its other sun' : b.kind === 'giant' ? 'the giant' : b.kind === 'planet' ? `its planet ${b.index! + 1}` : b.of !== undefined ? (b.of < 0 ? `moon ${b.index! + 1} of the giant` : `moon ${b.index! + 1} of its planet ${b.of + 1}`) : `its moon ${b.index! + 1}`;
/** A speed as the panel says it: in light's own once it nears it. */
const speedWords = (v: number) => (v >= 0.05 * LIGHT ? `${(v / LIGHT).toFixed(v < LIGHT ? 2 : v < 100 * LIGHT ? 1 : 0)} c` : v >= 10_000 ? `${Math.round(v / 1000).toLocaleString('en')} km/s` : `${Math.round(v).toLocaleString('en')} m/s`);
/** Where the dive starts or ends when the map has not drawn the planet: so many of its radii over the player. */
const ORBIT_HIGH = 2.4;
/** The ground's view moved by hand at most so far from him, m. */
const PAN_MOST = 40_000;
/** The map is made ready in the background at the latest so long after the view is first drawn, ms, the land round still coming or not. */
const MAP_AHEAD = 20_000;
const LOW_AFAR = 400;
/** He lands and walks where the water is no deeper than this, m: the shore a wall past it (swimming: docs/BACKLOG.md). */
const WADES = -0.4;
/** The sky is worked out again for where it has flown to, each time it has gone so far round the planet (radians), more the higher it is. */
const ANEW = 0.0025;
const told_ = (m: number) => (m < 10_000 ? `${Math.round(m).toLocaleString('en')} m` : `${Math.round(m / 1000).toLocaleString('en')} km`);
/** A notch of the wheel, m/s. */
const NOTCH = 0.35;
/** How long what a gate answers is said, ms. */
const SAID = 6000;
/** As far from the DHD as one stays over its dial, m. */
const BESIDE_DHD = 2.5;
/** The panel's hour and day are read again so often as the clock goes, ms. */
const SHOWN_EVERY = 500;
type Sky = ReturnType<typeof skyAt>;

export function CameraTrial() {
  const stage = useRef<HTMLDivElement>(null);
  /** The world ahead placed in this one's stead where the ship went over, in place: the arrival the page is made again over, and which run of it this is (docs/ONE_SYSTEM_PLAN.md phase 3). */
  const inPlace = useRef<InPlace | null>(null);
  /** The scene the page draws with, passed from one run to the next over another world in place, kept (glTrial.ts worldPlaced). */
  const sceneKept = useRef<TrialRenderer | null>(null);
  const [worldRun, setWorldRun] = useState(0);
  const canvas = useRef<HTMLCanvasElement>(null);
  const pin = useRef<HTMLDivElement>(null);
  /** The mouse as the jumper's stick: its circle and its point (binds.ts stickMoved), while one flies. */
  const stickRing = useRef<HTMLDivElement>(null);
  const stickDot = useRef<HTMLSpanElement>(null);
  /** The control hints' list: how far the key to stand up is held (`--held`). */
  const hintList = useRef<HTMLUListElement>(null);
  const where = useRef<HTMLParagraphElement>(null);
  const figures = useRef<HTMLDListElement>(null);
  /** To the nearest place of a biome (BiomesHere: a cover of coverMap.ts), from where one is: set by the game's loop. */
  const toBiome = useRef<((cover: number) => void) | null>(null);
  // (Its debug info and frame rate shown unless asked not to, even with its panel shut: the owner's, 2026-12-10.)
  const [debug, setDebug] = useState(KEPT?.debug ?? !asked.has('nodebug'));
  const [room, setRoom] = useState<{ w: number; h: number } | null>(null);
  const [settings, setSettings] = useState<RigSettings>(KEPT?.settings ?? RIG_DEFAULTS);
  // Its clock (dayClock.ts): live, the server's moment, the planet turning as the star map has it; held by the address (?hour=, ?day=, ?now=, the
  // shots); handed through the gate. What the panel shows of it (its hour, its day from today), read again every so often as it goes.
  const [clock, setClock] = useState<DayClock>(() => openingClock(ENV, serverNow(), asked, KEPT?.clock));
  const [shown, setShown] = useState(() => hourDayOf(clock, ENV, serverNow()));
  const { hour, days } = shown;
  const [weather, setWeather] = useState<WeatherKind>((asked.get('weather') as WeatherKind | null) ?? 'scattered');
  const [wide, setWide] = useState(KEPT?.wide ?? number('wide', WIDE.wide));
  const [flyingWide, setFlyingWide] = useState(KEPT?.flyingWide ?? number('fov', WIDE.flying));
  const [eyesWider, setEyesWider] = useState(KEPT?.eyesWider ?? number('eyesfov', WIDE.eyesWide));
  // (?nolandshadow: the land casting none, to compare.)
  const [detail, setDetail] = useState<Detail>(KEPT?.detail ?? { ...DETAIL_DEFAULTS, ...(asked.has('nolandshadow') ? { shadow: 0 } : {}) });
  // (The planet terrain's nodes over the view: a debug view, never kept. docs/PLANET_TERRAIN_PLAN.md phase 1.)
  const [showNodes, setShowNodes] = useState(asked.has('nodes'));
  const [tintLevels, setTintLevels] = useState(asked.has('tint'));
  const [freeze, setFreeze] = useState(false);
  const [gridShown, setGridShown] = useState(asked.has('grid'));
  const nodesCanvas = useRef<HTMLCanvasElement>(null);
  const flyingNow = useRef(flyingWide);
  const [pace, setPace] = useState(60);
  const [animation, setAnimation] = useState<Animation>(KEPT?.animation ?? ANIMATION);
  const paceNow = useRef(60);
  // The pause menu (pause.ts, PauseMenu.tsx; the owner's request, 2026-12-11): closed as it opens; nothing taken from the player while it shows.
  const [menu, setMenu] = useState<Menu>(null);
  // The map (mapLevels.ts, MapScreen.tsx; the owner's request, 2026-12-13): its level, or none; where the player was as it opened; whether the places
  // are marked on it; the place on the compass (Compass.tsx). None of it kept.
  const [mapLevel, setMapLevel] = useState<Level | null>(null);
  const mapNow = useRef<Level | null>(null);
  mapNow.current = mapLevel;
  const [situation, setSituation] = useState<Situation>('walking');
  const [marked, setMarked] = useState(true);
  const [picked, setPicked] = useState<string | null>(null);
  const pickedNow = useRef(picked);
  pickedNow.current = picked;
  const handNow = useRef<CameraHand | null>(null);
  /** The ground's view, how high (m): asked, and where it is on its way there (from the camera's own "How high", till the wheel changes it). */
  const groundHigh = useRef<{ to: number; now: number; from: number } | null>(null);
  /** Where the player is on the planet, the way to them from its middle. */
  const whereNow = useRef<V3>([0, 1, 0]);
  /** The eye flying, where it is (m, from the planet's middle, in its land's frame: space.ts) and how high; and the sky's moment: where the player is in the star system, for its map. */
  const eyeNow = useRef<{ time: number; at: V3 | null; high: number } | null>(null);
  /** The body the map is to open on, from the jumper's nav (its map id); and the one it was opened on (docs/jumper-plan/13-nav.md). */
  const mapBodyNow = useRef<string | null>(null);
  const [mapBody, setMapBody] = useState<string | null>(null);
  /** The jumper's nav's target (its map id), as it was last beat: the star system map marks it (docs/jumper-plan/13-nav.md phase 3). */
  const navTargetNow = useRef<string | null>(null);
  const navTarget = useCallback(() => navTargetNow.current, []);
  /** The target set or let go on the star system map, its body's card: taken by the nav at its next beat (none: nothing asked). */
  const navTargetAsk = useRef<{ target: string | null } | null>(null);
  const setNavTarget = useCallback((target: string | null) => {
    navTargetAsk.current = { target };
    navTargetNow.current = target;
  }, []);
  const mapHooks = useRef<MapHooks>({ marks: new Map(), far: new Map(), facts: { current: null }, layer: { current: null } }).current;
  const compassDrive = useRef<CompassDrive | null>(null);
  /**
   * From the planet down to the ground round the player, or back up (dive.ts; the owner's request, 2026-12-13): which way, since when (ms), from what
   * camera; the map kept while it fades out, the ground's own panel and marks hidden till the camera is there.
   */
  const diveNow = useRef<{ dir: 'down' | 'up'; start: number; from: Craft | null; gone?: boolean } | null>(null);
  const [keepMaps, setKeepMaps] = useState(false);
  const [diving, setDiving] = useState<'down' | 'up' | null>(null);
  /** How the map last drew the planet, and when (ms); the dive's camera the last beat. */
  const shotNow = useRef<{ shot: PlanetShot; at: number } | null>(null);
  const diveCraft = useRef<Craft | null>(null);
  /**
   * The ground's view moved by hand (MapScreen.tsx: dragged; the owner's request, 2026-12-13), chart m from where it looks at him, and whether it is
   * going back to him; how it looked the last beat, to turn a drag's pixels into metres; whether it has been moved (the button back to him shows).
   */
  const panNow = useRef({ x: 0, z: 0, homing: false });
  const lookNow = useRef<{ yaw: number; pitch: number; far: number; focal: number } | null>(null);
  const pannedNow = useRef(false);
  const [panned, setPanned] = useState(false);
  /** A controller used last, not the keyboard or the mouse (hand.ts): the map's hint shows its Back button, not Esc. */
  const padNow = useRef(false);
  /** What the use key does to the puddle jumper's part looked at (none: nothing), said in the view's bottom right corner (jumperHere.ts). */
  const [pad, setPad] = useState(false);
  /** Dragged so many pixels: the land held under the mouse, as far as it is under the view's middle. */
  const panBy = (dx: number, dy: number) => {
    const l = lookNow.current;
    if (!l) return;
    const k = l.far / l.focal;
    const [sy, cy] = [Math.sin(l.yaw), Math.cos(l.yaw)];
    // (Its right, and ahead along the ground: up the screen, stretched by the slant.)
    const up = 1 / Math.max(0.3, Math.sin(l.pitch));
    const p = panNow.current;
    p.homing = false;
    p.x += (-cy * dx - sy * dy * up) * k;
    p.z += (sy * dx - cy * dy * up) * k;
    const off = Math.hypot(p.x, p.z);
    if (off > PAN_MOST) [p.x, p.z] = [(p.x * PAN_MOST) / off, (p.z * PAN_MOST) / off];
  };
  const recenter = () => void (panNow.current.homing = true);
  const stopDive = () => {
    diveNow.current = null;
    setKeepMaps(false);
    setDiving(null);
  };
  const toLevel = (l: Level) => {
    const was = mapNow.current;
    const going = was === 'orbit' && l === 'ground' ? 'down' : was === 'ground' && l === 'orbit' ? 'up' : null;
    if (going) {
      // (Climbing, the ground's view goes back to him meanwhile: coming down again, it is over him.)
      if (going === 'up') panNow.current.homing = true;
      // (Turned back halfway: from where its camera is now, the map not shown again.)
      const from = diveNow.current ? diveCraft.current : null;
      diveNow.current = { dir: going, start: performance.now(), from };
      setKeepMaps(going === 'down' && !from);
      setDiving(going);
    } else if (diveNow.current) stopDive();
    mapNow.current = l;
    setMapLevel(l);
  };
  /** The places on the planet's ball for its map (maps/StarMap.tsx): the gate and the others, and the player. */
  const surfaceMarks = (): SurfaceMark[] => {
    const basis = gateBasis(planet().place.latitude, planet().place.facing);
    return [
      ...POIS.map((p) => ({ id: p.id, name: p.name, kind: p.kind, at: onBall(p.way, basis), picked: pickedNow.current === p.id, title: pickedNow.current === p.id ? `${p.name}: off the compass` : `${p.name}: on the compass` })),
      // (On its ground, or flying under orbit, on the gate's world: higher, or on another planet, where it is in space, maps/you.ts.)
      ...(GATED && !(eyeNow.current?.at && eyeNow.current.high >= ORBIT_FROM) ? [{ id: 'you', name: 'You', kind: 'you', at: onBall(whereNow.current, basis) }] : []),
    ];
  };
  /** Where the player is in the star system, for its map (maps/you.ts): the body whose pull holds the eye (space.ts frameOf), where from its middle in the system's axes. */
  const youInSpace = (): YouInSpace | null => {
    const e = eyeNow.current;
    if (!e) return null;
    const heavens = heavensFor(e.time);
    const bodies = bodiesOf(heavens, RADIUS);
    const at = e.at ?? (whereNow.current.map((c) => c * RADIUS) as unknown as V3);
    const by = frameOf(bodies, at);
    if (!by.id) return null;
    const spheres = Object.fromEntries(bodies.flatMap((b) => (b.id && b.sphere > 0 ? [[b.id, b.sphere] as const] : [])));
    return { of: by.id, at: outOfLand(heavens, at.map((c, i) => c - by.at[i]!)), spheres };
  };
  /** Shut by the page (its button, Esc): as M does. */
  const shutMap = () => void (handNow.current && (handNow.current.map = false));
  const pausedNow = useRef(false);
  pausedNow.current = menu !== null;
  const menuNow = useRef(menu);
  menuNow.current = menu;
  /** When the browser last gave the mouse back. */
  const givenAt = useRef(-Infinity);
  // The camera is over the DHD's dial (dhdHand.ts); asked to leave it (Esc, its button in the corner).
  const [over, setOver] = useState(false);
  const overNow = useRef(false);
  const leaving = useRef(false);
  const pointer = useRef<HTMLDivElement>(null);
  // The address book (the owner's requests, 2026-12-12): on the side, opened anywhere by its key, nothing of the camera nor of his going changed by it, used
  // with the mouse of the interaction key held (onPage.ts); or by itself beside the dial.
  const [book, setBook] = useState<Book>('shut');
  const bookShown = book !== 'shut' && !menu;
  const toMenu = (to: Menu) => {
    // (The mouse given back for the menu, if the view held it.)
    if (to !== null && document.pointerLockElement === canvas.current) document.exitPointerLock();
    setMenu(to);
  };
  /** Back to the game, the mouse held again for looking round (a browser may refuse so soon after Esc: then a click on the view). */
  const resume = () => {
    setMenu(null);
    if (!overNow.current) void Promise.resolve(canvas.current?.requestPointerLock()).catch(() => undefined);
  };
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.code !== 'Escape' || preparingNow.current) return;
      e.preventDefault();
      // (The map open: shut, no menu.)
      if (mapNow.current !== null && menuNow.current === null) return shutMap();
      // (Back from what is being written in the address book, else from the DHD's dial: no menu.)
      const writes = takesLetters(e.target as HTMLElement | null);
      if (menuNow.current === null && (writes || overNow.current)) {
        if (writes) (e.target as HTMLElement).blur();
        else leaving.current = true;
        return;
      }
      toMenu(escapedAt(menuNow.current, e.timeStamp, givenAt.current));
    };
    // (Esc while the view held the mouse: the browser takes it back, and the page never hears that Esc.)
    let held = false;
    const lock = (e: Event) => {
      const now = document.pointerLockElement === canvas.current;
      // (Taken just as the menu opened: given back.)
      if (now && menuNow.current !== null) document.exitPointerLock();
      // (Given back by us, for the DHD's dial, or to write in the address book: no Esc.)
      if (held && !now && !overNow.current && mapNow.current === null && !takesLetters(document.activeElement as HTMLElement | null)) {
        givenAt.current = e.timeStamp;
        setMenu((m) => mouseGiven(m, preparingNow.current));
      }
      held = now;
    };
    window.addEventListener('keydown', key);
    document.addEventListener('pointerlockchange', lock);
    return () => {
      window.removeEventListener('keydown', key);
      document.removeEventListener('pointerlockchange', lock);
    };
  }, []);
  const [error, setError] = useState('');
  // (Till its first frame: its programs compiling, a minute in Firefox with none kept from before.)
  const [preparing, setPreparing] = useState(true);
  const preparingNow = useRef(true);
  const loadingBar = useRef<HTMLDivElement>(null);
  const home = useRef(false);
  const [told, setTold] = useState('');
  const [hints, setHints] = useState<readonly Hint[]>([]);
  const [sound, setSound] = useState(KEPT?.sound ?? true);
  const [ambience, setAmbience] = useState(KEPT?.ambience ?? !asked.has('quiet'));
  // (The planet's sound's volume: the game's own setting, kept in this browser as there, lib/settings.ts.)
  const ambienceVolume = useStore((s) => s.settings.ambienceVolume);
  const headBob = useStore((s) => s.settings.headBob);
  const flightInertia = useStore((s) => s.settings.flightInertia);
  const useKey = useStore((s) => s.settings.useKey);
  const keyIs = useKeyName(useKey);
  const bookKey = useStore((s) => s.settings.bookKey);
  const bookIs = useKeyName(bookKey);
  const torchKey = useStore((s) => s.settings.torchKey);
  const setGameSettings = useStore((s) => s.setSettings);
  const pickKey = useCallback((code: string) => setGameSettings({ useKey: code }), [setGameSettings]);
  const pickBookKey = useCallback((code: string) => setGameSettings({ bookKey: code }), [setGameSettings]);
  const pickTorchKey = useCallback((code: string) => setGameSettings({ torchKey: code }), [setGameSettings]);
  // (What each key can't be: the other two.)
  // (None of them one of the keys on foot, as the player bound them: binds.ts.)
  const binds = useBinds();
  const footKeys = Object.values(binds.foot);
  // (The jumper's seat left by holding its key or button, as the player bound them: binds.ts `leave`.)
  const leaveIs = binds.buttons.leave.map(sourceName).join(' or ') || 'the key of Leave the seat';
  const footSaid = footKeys.join(' ');
  const notUse = useMemo(() => [bookKey, torchKey, ...footSaid.split(' ')], [bookKey, torchKey, footSaid]);
  const notBook = useMemo(() => [useKey, torchKey, ...footSaid.split(' ')], [useKey, torchKey, footSaid]);
  const notTorch = useMemo(() => [useKey, bookKey, ...footSaid.split(' ')], [useKey, bookKey, footSaid]);
  const keptKeys = useMemo(() => [useKey, bookKey, torchKey], [useKey, bookKey, torchKey]);
  useEffect(() => audio.setAmbienceVolume(ambienceVolume), [ambienceVolume]);
  const masterVolume = useStore((s) => heardVolume(s.settings));
  useEffect(() => audio.setVolume(masterVolume), [masterVolume]);
  // (Nothing of this world is heard from inside the wormhole one comes by.)
  useEffect(() => {
    audio.hold(!!ARRIVAL);
    ARRIVAL?.onOut(() => audio.hold(false));
  }, []);
  /** Where the ear was last heard from (the planet's soundscape reads it), and when (ms). */
  const ear = useRef<ReturnType<typeof hearingAt> | null>(null);
  const [placed, setPlaced] = useState(0);
  useEffect(() => onPlaced(() => setPlaced((n) => n + 1)), []);
  // The planet's own soundscape (the game's, heard from where the ear is: hearing.ts).
  useEffect(() => {
    if (!ambience) return;
    audio.setAmbience(placeIn3d(`camera:${SEED}:${weather}:${placed}`, weather, () => ear.current, () => audio.heard3d()?.land ?? [], () => moment()));
    return () => audio.setAmbience(null);
  }, [ambience, weather, placed]);
  useEffect(() => () => audio.hear3d(null), []);
  const dark = useRef<HTMLDivElement>(null);
  // (?dial: it dials by itself.)
  // (Come by ship, no gate opened from anywhere.)
  const dialling = useDialling(asked.has('dial'), BY_SHIP ? null : ARRIVAL);
  const { gate, dialler } = dialling;
  // (The tunnel one travels through made ready as the first world is, its bar filling; the trip itself worked out as the gate opens: nothing is left to do as one steps in.)
  useEffect(() => {
    if (!asked.has('bare')) voyages().prepare();
  }, []);
  // (A world that can't be drawn says why: the tunnel doesn't wait for it.)
  useEffect(() => {
    if (error) ARRIVAL?.ready();
  }, [error]);
  const toAddress = gate?.phase === 'opening' && gate.direction === 'outbound' ? (dialling.to?.address ?? null) : null;
  useEffect(() => {
    if (toAddress) voyages().aim(gateOfSeed(SEED).address, toAddress);
  }, [toAddress]);
  useEffect(() => {
    audio.setGatePlace(soundWorld(ENV, SEED, false));
    return () => audio.setGatePlace(null);
  }, []);
  if (dialler) dialler.sound = sound;
  const moves = useGateMoves(true, null, gate && { gate, dialMode: 'dhd' });
  const motion = useGateMotion(moves);
  const gateNow = { moves, motion, ...dialling };
  const bookAt = useMemo(() => room && (book === 'key' ? bookAside(DHD_AT, room) : bookBeside(DHD_AT, room)), [room, book]);
  /** Its year in its days. */
  const yearDays = useMemo(() => Math.max(1, Math.round((yearOf(ENV, SEED).hours * 60) / ENV.day.minutes)), []);
  // (The panel's hour and day, read again twice a second as the clock goes; at once when it is set.)
  useEffect(() => {
    const read = () => setShown(hourDayOf(clock, ENV, serverNow()));
    read();
    if (clock.speed === 0) return;
    let at = 0;
    return onBeat((now) => {
      if (now - at < SHOWN_EVERY) return;
      at = now;
      read();
    }, 'camera clock shown');
  }, [clock]);
  const kept: Kept = { settings, detail, wide, flyingWide, eyesWider, animation, sound, ambience, debug, view: 'middle', clock };
  const latest = useRef({ settings, room, wide, eyesWider, detail, showNodes, tintLevels, freeze, gridShown, animation, gateNow, clock, weather, placed, headBob, flightInertia, useKey, bookKey, torchKey, bookShown, book, kept });
  latest.current = { settings, room, wide, eyesWider, detail, showNodes, tintLevels, freeze, gridShown, animation, gateNow, clock, weather, placed, headBob, flightInertia, useKey, bookKey, torchKey, bookShown, book, kept };
  /** The moment the maps show: the clock's own, read as they draw (maps/StarMap.tsx). */
  const moment = useCallback(() => momentOf(latest.current.clock, serverNow()), []);

  useLayoutEffect(() => {
    const el = stage.current!;
    const measure = () => setRoom({ w: el.clientWidth, h: el.clientHeight });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    let r: TrialRenderer;
    // (Come by a trip, as the address has it: through the gate, or by ship to a page of its own (voyage.ts arrivalHere); or the world ahead placed in
    // this one's stead, in place (`inPlace`): the page made again over it as one arriving by ship is.)
    const cameBy: Arrival | null = inPlace.current ?? ARRIVAL;
    const cameKept = (cameBy?.handed ?? null) as Kept | null;
    const cameByShip = cameBy?.by === 'ship';
    const cameShip = cameByShip ? (cameKept?.jumper ?? null) : null;
    const cameSpace = cameByShip && !cameShip ? (cameKept?.space ?? null) : null;
    let nodes = new NodesView();
    try {
      // (The planet terrain, docs/PLANET_TERRAIN_PLAN.md phase 2; ?terrain=old the ring mesh it replaces, ?holes the holes it leaves in magenta.)
      // (Over another world in place, the scene the last run drew with: kept, what it made of the world it left let go.)
      const kept = sceneKept.current;
      sceneKept.current = null;
      kept?.worldPlaced();
      r = kept ?? new TrialRenderer(canvas.current!, { terrain: asked.get('terrain') !== 'old', holes: asked.has('holes'), timing: asked.has('timing'), landTrials: asked.has('landtrials'), smooth: !asked.has('noaa'), albedo: asked.get('show') === 'albedo' });
      nodes = new NodesView();
    } catch (e) {
      setError(String(e));
      return;
    }
    const controls = new FootControls();
    // (The devices the player gave the page to read directly opened again: hid.ts.)
    hidStart();
    // (Through his eyes unless asked otherwise: the owner's choice, 2026-12-13.)
    const height = new CameraHand(canvas.current!, cameKept?.view ?? (VIEWS.find((v) => v === asked.get('view')) as View | undefined) ?? 'eyes');
    handNow.current = height;
    // (Made again with the map open, the page reloaded in place while it is worked on: it knows.)
    height.map = mapNow.current !== null;
    // (Taken again once one has written in the address book, unless the menu opened or the camera is over the dial meanwhile.)
    const page = new OnPage(canvas.current!, stage.current!, () => {
      if (menuNow.current === null && !overNow.current && document.pointerLockElement !== canvas.current) void Promise.resolve(canvas.current?.requestPointerLock()).catch(() => undefined);
    });
    const dhd = new DhdHand(canvas.current!, pointer.current!, { place: DHD_AT, keys: KEYS }, page, (is) => {
      setOver((overNow.current = is));
      // (None by itself on a phone: no room beside the dial.)
      if (!is || (latest.current.room && bookBeside(DHD_AT, latest.current.room))) setBook((b) => bookAfter(b, is ? 'over' : 'left'));
    });
    // (?at=latitude,longitude: the chart moved there before he is placed, x and z from there: docs/LAND_UP_CLOSE_PLAN.md phase 0.)
    const atAsked = (asked.get('at') ?? '').split(',').map(Number);
    const jumped = NEW_TERRAIN && atAsked.length === 2 && atAsked.every(Number.isFinite);
    if (jumped) r.moved(recentre(chartOfLatLon(atAsked[0]!, atAsked[1]!)).by, origin.atGate);
    /** Set down on the land once it is all made where he is (after a jump its finer tiles come later). */
    let landed = !jumped;
    /** Beats in a row with nothing of the land made, nor its map tiles waiting any fewer (`?shot`): all made that has room. */
    let calm = 0;
    let tilesWaiting = -1;
    // (Out of the gate as far aside of its middle as one went in, on the same hand.)
    // (The puddle jumper, parked by every gate on its chart; with `?jumper` he starts by its ramp unless asked to start elsewhere: jumperHere.ts.)
    // (A thing of its own, jumperFly.ts: asleep where it is parked; flown from either pilot's seat; carried with the chart as it moves.)
    // (By the gate: none on another planet, docs/real-sky-plan/10 phase 8.)
    // (Flown here from another planet (docs/jumper-plan/12 phase 3): that one, taken as it was handed from the first beat; none parked by the gate.)
    // (A trial's start, `?jumper&pilot&aloft=`, on any world: docs/jumper-plan/12 phase 3, the way back.)
    let ship: Body | null = cameShip ? { ...bodyAt(parkedOn(groundAt)), asleep: false, touching: false } : !jumped && (GATED || (PILOT_ASKED && asked.has('aloft'))) ? bodyAt(parkedOn(groundAt)) : null;
    /** Flown here, its own once the page left has let it go (voyage.ts: the world ahead shown). */
    let shipOut = false;
    cameBy?.onOut(() => void (shipOut = true));
    /** High up, the jumper kept from the planet's middle instead of on the chart (jumperFly.ts Aloft, docs/jumper-plan/12 phase 1); null on the chart. */
    let aloft: Aloft | null = null;
    /**
     * Out past FAR_FROM of the planet's radii, kept in the space frames as the free camera's eye is (jumperSpace.ts Far, docs/jumper-plan/12 phase 2): then
     * `aloft` is where that has it from the planet's middle, made anew each beat; the pull of the body that holds it there. Null nearer.
     */
    let shipFar: Far | null = null;
    let farPull: { gravity: number; radius: number } | null = null;
    let farAxes: readonly V3[] | null = null;
    /** In space mode, what its drive adds to its own speed along its nose, m/s (jumperSpace.ts); the most it may go there and what holds it back. */
    let drivePart = 0;
    let shipSpace: { most: number; by: SpaceBody | null } | null = null;
    /** Out of the air, how much of its sun it sees, nothing in the way (jumperSpace.ts sunShown). */
    let shipSun = 1;
    /** The moon carrying it with it, as much as it does (jumperSpace.ts carryOf): none on its chart, nor away from any. */
    let shipCarry: Carry | null = null;
    /** Its name, for its HUD. */
    let carryName = '';
    /** Each moon's ground as it lay last beat, in the frame the jumper is kept in (`moonGroundsOf`); how much the carrying one's turning carries it, about which way, how fast (radians a second). */
    let moonGroundsWas = new Map<string, GroundFrame>();
    let shipSpin: { share: number; way: V3; rate: number } | null = null;
    // (Carried by a small moon, its ground along a way from its middle, in the frame the jumper is kept in: rock.ts, docs/real-sky-plan/11 phase 3.)
    let shipRock: ((way: V3) => number) | null = null;
    /**
     * Where each other body was last beat, in the frame the jumper is kept in, how fast it goes there (a moon going round, the land turning) and since when
     * (`flownFor`) it has been where it is: the sky is worked out again every so often (skyEvery), its bodies standing still in between, so how fast
     * each goes is what it moved over that while, not over a beat.
     */
    let bodiesWas = new Map<string, { at: V3; v: V3; since: number }>();
    /** How long it has been flown, s (as its steps go, slowed or not). */
    let flownFor = 0;
    let parked: Parked | null = ship ? parkedOf(ship) : null;
    // (Its keys held and the mouse as a stick as the run left them, flown over to this world in place.)
    const flyHand = new FlyHand(cameShip ? handedOn() : null);
    /** The mouse as a stick where the pilot left it, till he is seated again here. */
    let stickHanded: { x: number; y: number } | null = cameShip ? { ...flyHand.mouse } : null;
    /** Its power's key or button held last beat; the keys' share of each of its axes on their way (binds.ts). */
    let powerWas = cameShip?.held?.power ?? false;
    /** Its headlight on (binds.ts `lights`), lit while it is powered; its key or button held last beat. */
    let headOn = false;
    /**
     * Its nav (docs/jumper-plan/13-nav.md): the body picked, its target, how far its list is scrolled (rows), what the mouse is on; its rows, made once; the
     * body whose pull holds it and the picked one's card, made again each second.
     */
    const nav = { picked: cameShip?.nav?.picked ?? null, target: cameShip?.nav?.target ?? null, scroll: cameShip?.nav?.scroll ?? 0, hover: null as NavHit | null };
    let navList: readonly NavRow[] | null = null;
    let navHere: { at: number; id: string | null } = { at: -Infinity, id: null };
    let navCard: { id: string; at: number; card: BodyCard } | null = null;
    /** Its target: how far it was (m) half a second or so ago, and how fast it closed on it then (m/s): its mark's words (navMark.ts). */
    let navClose: { id: string; at: number; far: number; closing: number } | null = cameShip?.nav?.close ?? null;
    /** How wide the view was last beat, from its middle to its nearer edge, radians: where its target's arrow stands (navMark.ts markOf). */
    let viewHalf = 0.3;
    let lightsWas = cameShip?.held?.lights ?? false;
    /** Its ramp's key or button held last beat (binds.ts `ramp`). */
    let rampWas = cameShip?.held?.ramp ?? false;
    /** How long the key or button to leave a seat has been held, s (binds.ts `leave`, LEAVE_HOLD). */
    let leaveHeld = 0;
    let flyRamps = cameShip?.ramps ?? NO_RAMPS;
    /** In flight mode, its throttle's setting (binds.ts `throttleOf`); its mode's key or button held last beat. */
    let throttle = THROTTLE_NONE;
    /** Its dimmers (ships/controls.ts DIMMERS: its cockpit's lamps, its panels, its HUD), 0 to 1, kept while the page is open and flown over to another world; the one looked at. */
    const dials: [number, number, number] = cameShip?.dials ? [...cameShip.dials] : [1, 1, 1];
    let dimmerOver: number | null = null;
    /** Its HUD this beat (none: not shown); when it came on and went off (ms), and whether it was on last beat. */
    let hudNow: Hud | null = null;
    // (Flown over to this world powered, its HUD already on: not coming on again.)
    let [hudOn, hudOff, hudWasOn] = [-Infinity, -Infinity, !!cameShip?.on];
    let modeWas = cameShip?.held?.mode ?? false;
    /** A full-range throttle turned to back (binds.ts `reverse`); its key or button held last beat. */
    let reversed = false;
    let reverseWas = cameShip?.held?.reverse ?? false;
    /**
     * Looking round while flying (its key held, the owner: "Holding LAlt should make you move the camera freely with the mouse"): his head turned from
     * ahead, radians, right and down, kept so once let go, back ahead as its key is tapped (lookRound.ts; the owner: "Quick press of Alt recenters it"); the far view's orbit round the jumper (the owner: "add an orbit view around the jumper when in
     * external camera mode/3rd person far"): round from behind it, down, how far, m (the wheel).
     */
    let head: Look = cameShip?.looked ?? LOOK_AHEAD;
    // (From behind it, nearly level: the owner, with a picture, "Default external view should be looking more up like this".)
    const orbit: { yaw: number; pitch: number; far: number } = { yaw: 0, pitch: ORBIT_BACK.pitch, far: 22 };
    /** When the view from outside was last moved round it by hand (ms). */
    let orbitMoved = cameShip?.orbitMoved ?? -Infinity;
    /** The views from the jumper as they follow it (jumperFly.ts followed): from outside, chasing it; from the seat, faintly. */
    let chase: Follow | null = null;
    let cockpit: Follow | null = null;
    /** The way of seeing last beat (hand.ts). */
    let viewWas: View = 'eyes';
    /** Seated in the pilot's seat already, once, as `?pilot` asks. */
    let pilotSat = false;
    const byShip = parked && JUMPER_ASKED && !cameBy && !asked.has('x') && !asked.has('z') ? startBy(parked) : null;
    const [x0, z0] = cameBy ? [-cameBy.aside, STEPS_OUT.from] : byShip ? [byShip.x, byShip.z] : [number('x', jumped ? 0 : 1.6), number('z', jumped ? 0 : 4.5)];
    const start = (x: number, z: number, facing = Math.PI): Mover => standing({ x: x + shift.x, y: groundAt(x, z) + OVER_GROUND, z: z + shift.z }, facing);
    /** Where he is on the chart. */
    const chartOf = (p: { x: number; y: number; z: number }) => ({ x: p.x - shift.x, y: p.y, z: p.z - shift.z });
    let m = start(x0, z0, cameBy ? 0 : (byShip?.facing ?? Math.PI));
    // (What of the jumper one walks on and bumps into, as it is now: worked out apart from the page, a few seconds after it opens; till then it is not solid.)
    let shipSolid: { solid: ShipSolid; now: ReturnType<typeof solidNow> } | null = null;
    /** Its ramp and its door: where each is asked to go (1 down, open), on its way there; how it is shown now; what of it is looked at; where the eye was last beat. */
    let shipTo = { ramp: 0, door: 1 };
    let shipWay: { ramp: RampWay; door: RampWay } = { ramp: { at: 0, speed: 0 }, door: { at: 1, speed: 0 } };
    let shipLook: ShipLook = PARKED_LOOK;
    let shipLamps: LampsKept = { lamps: LAMPS_OUT, away: LAMPS_AFTER };
    let shipLampsWay = LAMPS_DARK;
    /** How many of its lamps' sounds have been played, each its own. */
    let lampHits = 0;
    /** Its jumper as its drive's moments were last heard: powered, its pods' way. */
    // (Flown over to this world powered: its power not heard coming on again.)
    const heardFrom = cameShip ?? ship;
    let shipHeard = { on: heardFrom?.on ?? false, pods: { speed: heardFrom?.pods.speed ?? 0 } };
    let shipAimed: ShipPart | null = null;
    let lastEye: { x: number; y: number; z: number; yaw: number; pitch: number } | null = null;
    let shipHintNow = '';
    /** On foot aboard the jumper: he walks in its frame as it would stand level, carried with it (jumperHere.ts aboardAt). */
    let aboard = false;
    /** The jumper on the ground, still: one may stand up from its seats. */
    let shipLanded = true;
    /** In the pilot's seat (seated.ts): how far set down into it (0 to 1, past 1 sat), from how he stood, where it is; the way he saw before. */
    let sitting: { t: number; from: Parameters<typeof seated>[1]; seat: ReturnType<typeof seatOf>; place: number; view: View; /** His eyes in its own frame, once sat. */ eye?: readonly [number, number, number] } | null = null;
    if (parked) void solidSoon().then((solid) => (shipSolid = { solid, now: solidNow(solid, shipLook) }));
    /** The camera kept off its hull and out of its walls (rig.ts `Stops`). */
    const shipStops: Stops = (from, way, far) => (shipSolid && parked ? shipRoom(shipSolid.solid, shipSolid.now.moving, parked, from, way, far) : far);
    let w: Walker | null = null;
    /** His head about its usual place, through his eyes. */
    let bob: Bob | null = null;
    let rig: Rig = cameBy ? { ...rigAt({ x: x0, y: m.y, z: z0 }, Math.PI), far: 0.9 } : rigAt({ x: x0, y: m.y, z: z0 }, (number('turn', 0) * Math.PI) / 180);
    let free: (ReturnType<typeof eyeFor> & { roll?: number }) | null = null;
    let flyer: Flyer | null = null;
    /** The free camera in space (flight.ts): where it is, which way it looks, its own up; until when it goes back to level. */
    let craft: Craft | null = null;
    let levelUntil = 0;
    /** The free camera as it was, while the map's view stands in for it for a beat (its orbit, or the ground from over the free camera). */
    let seenAs: [(ReturnType<typeof eyeFor> & { roll?: number }) | null, Flyer | null, Craft | null] | null = null;
    let mapWas = mapNow.current !== null;
    let factsAt = 0;
    let pinShown = 0;
    /** When the view was first drawn; whether the map has been made ready (its renderer, the planet's ground) in the background. */
    let drawnAt = -1;
    /** When it was first drawn behind the preparing view (0: not yet), waiting for its land round him. */
    let firstDrawnAt = 0;
    /** How long its land has been still (landShown.ts). */
    const landWatch = new LandWatch();
    let mapReady = false;
    /** The planet's axis, in space. */
    let axis: V3 | null = null;
    /** The map opened, or shut: the level that fits where one is, the mouse given back for it; taken again after. */
    const mapShown = (open: boolean) => {
      if (!open) {
        mapNow.current = null;
        setMapLevel(null);
        stopDive();
        panNow.current.homing = true;
        if (!overNow.current && menuNow.current === null) void Promise.resolve(canvas.current?.requestPointerLock()).catch(() => undefined);
        return;
      }
      const at = situationOf({ flying: !!free, high: free ? free.y - groundUnder(free.x, free.z) : 0 });
      // (Opened from the jumper's nav on a body: on it, at its planet's level; else the level that fits where one is.)
      const l: Level = mapBodyNow.current ? 'orbit' : levelFor(at);
      setMapBody(mapBodyNow.current);
      mapBodyNow.current = null;
      mapNow.current = l;
      setSituation(at);
      setMapLevel(l);
      if (document.pointerLockElement === canvas.current) document.exitPointerLock();
    };
    /** The sky where it has flown to. */
    let there: { up: V3; of: Sky; sky: Sky } | null = null;
    /**
     * The sky and the planet seen from above at the clock's moment: worked out again as it goes (dayClock.ts `skyEvery`), set, or the weather changed;
     * or as one of its system's other planets' grounds comes (maps/ground.ts: its disc and its light from it, docs/real-sky-plan/08 phase 2).
     */
    let skies: { clock: DayClock; weather: WeatherKind; placed: number; at: number; time: number; sky: Sky; globe: GlobeNow } | null = null;
    const stopGrounds = onGround(() => (skies = null));
    let fly = asked.has('fly') || asked.has('moon') || asked.has('planet') || cameSpace ? { y: number('fly', 1000), pitch: (number('tilt', 20) * Math.PI) / 180 } : null;
    /** Where `landShot.go` asked to go, till the next beat. */
    let goTo: ShotTo | null = null;
    /** Whether the jump asked for looks at its place once set down (ShotTo `aim`). */
    let aimed = false;
    if (SHOT)
      SHOT.go = (to) => {
        goTo = to;
        SHOT.ready = false;
        if (to.hour !== undefined) setClock((c) => setHourDay(c, ENV, serverNow(), { hour: ((to.hour! % 24) + 24) % 24 }));
      };
    // (The Debug tab's biomes: to the middle of the nearest cell of the map's first level painted so, from where one stands or flies.)
    toBiome.current = (cover) => {
      const made = planetMade();
      const here = free ?? chartOf(m);
      const c = made ? nearestCover(made.map, cover, onMap(planet().turn, wayTo(here.x, here.z))) : -1;
      if (c < 0) return;
      const d = cellWay(made!.map.size, c);
      goTo = { latitude: Math.asin(Math.max(-1, Math.min(1, d[1]))) * (180 / Math.PI), longitude: Math.atan2(d[2], d[0]) * (180 / Math.PI) };
    };
    // (The far land's programs tried side by side, with ?landtrials: glTrial.ts LAND_TRIALS; the card's times so far forgotten, those handed on too,
    // till the next beat hands on the new ones: read before it, the old ones had been taken for the new.)
    if (SHOT)
      SHOT.trial = (which) => {
        r.landTrial = which;
        r.timer?.clear();
        SHOT.timing = null;
      };
    // (Its Graphics set from the bench's scripts, scripts/bench/landProfile.mjs: what each costs.)
    if (SHOT) SHOT.detail = (d) => setDetail((was) => ({ ...was, ...d }));
    // (How the land is coloured from high up now: glLandOnce.ts.)
    if (SHOT) SHOT.once = () => r.onceState;
    if (SHOT) SHOT.woods = () => ({ ...r.woods.counts, forest: r.forest.counts, things: r.things.counts, big: r.things.big.counts, small: r.things.small.counts });
    if (SHOT) SHOT.probe = (x, y) => r.onceProbe(x, y);
    if (SHOT) SHOT.skyLight = () => Array.from(r.skyLightRead() ?? []);
    if (SHOT) SHOT.light = () => r.lightNow;
    if (SHOT) SHOT.sources = () => r.sources();
    if (SHOT) SHOT.sun = () => ({ way: r.sunWay, seen: r.sunShare });
    if (fly) height.fly();
    /** How fast the keyboard makes him go, the wheel's; at first as fast as he may. */
    let stride = Infinity;
    /** On the spot: he goes over flat ground elsewhere, as he is steered or straight on at the slider's speed, and is drawn where he stands. */
    let belt: { m: Mover; w: Walker; ground: Ground } | null = null;
    /** The speed asked of him, on its way to what the player asks. */
    let gear: Sprung = [0, 0];
    /** Too steep to sprint. */
    let steep = false;
    let told = { at: 0, vx: 0, vz: 0 };
    /** When each beat of the last second was. */
    let beats: number[] = [];
    /** How each beat's time is split, the processor's (frameSplit.ts): marked only while the debug panel is on. */
    const split = new FrameSplit();
    /** What the log last noted of the flight (debugLog.ts): when, its phase, whether a number had gone wrong. */
    let logged = { at: -Infinity, phase: '', wrong: false };
    let last = 0;
    /** How fast the free camera may go now, m/s. */
    let flies = 0;
    /**
     * Out in space (space.ts, docs/real-sky-plan/10 phase 6): the free camera kept from the body whose pull holds it, in the system's axes, still among the
     * stars while the planet turns under it; null near the planet, where it turns with it.
     */
    let far: FarEye | null = null;
    /**
     * Supercruise (space.ts): its speed (m/s) and its throttle (a share of the most it may go where it is); null out of it. Whether it may be gone into
     * where the free camera is (clear of every body's edge); the most it may go there and what holds it, for the panel.
     */
    let cruise: { speed: number; throttle: number } | null = null;
    let cruiseCan = false;
    let cruiseNow: { most: number; by: SpaceBody | null } | null = null;
    /** The world whose page is made ahead as the ship nears it (voyage.ts approach): its key among the bodies (a planet's, a big moon's), or none. */
    let approaching: string | null = null;
    /** And that world made in this page (`MADE_AHEAD`): its key, its name, its seed (its map's ways under the ship are by it). */
    let madeAhead: { key: string; name: string; seed: number; made: Ahead; air: () => boolean; land: () => boolean } | null = null;
    /** Over to it at the next beat's start: it, what the page made again over it is handed, the ship as it was then. */
    let switching: { ahead: { key: string; name: string; seed: number; made: Ahead; air: () => boolean }; handed: Handed; following: Following } | null = null;
    /** Its scene passed on to the next run, over the world it goes to (`sceneKept`). */
    let passScene = false;
    /** The ship placed as it was handed (the arrival held in memory let out the beat after). */
    let cameFollowed = false;
    /**
     * Nearing another world one may come down to: its own page made ahead, unseen, the ship handed to it each beat; it takes the ship once there (voyage.ts
     * approach, docs/real-sky-plan/10 phase 8). A planet within PREPARE_FROM of its radii, heading for it, over at SWAP_AT; given up past GIVE_UP. A big moon
     * (docs/real-sky-plan/11 phase 5) within MOON_PREPARE of its sphere (space.ts moonSphere), heading for it, over within it; given up past MOON_GIVE_UP. Within the
     * page's own world's sphere, only what goes round within it (its big moons); on a moon's page its planet's made ahead going out past MOON_OUT of its
     * sphere, over past MOON_LEAVES of it (never to and fro at its edge). The ship where it is (`at`, its ways), m and in the land's frame; how one sees;
     * what more of it is handed, by the world ahead (the free camera's pace, the jumper flown: docs/jumper-plan/12 phase 3).
     */
    const nearing = (at: V3, ahead: V3, up: V3, view: View, heavens: Heavens, bodies: readonly SpaceBody[], more: (to: SpaceBody) => Omit<Following, 'at' | 'ahead' | 'up' | 'near'>, handed: (to: SpaceBody) => Record<string, unknown> = () => ({})) => {
      const sphere = heavens.home.sphere;
      const out = Math.hypot(...at);
      const outward = at[0] * ahead[0] + at[1] * ahead[1] + at[2] * ahead[2] > 0;
      const roundKey = MOON_OF !== null && MOON ? `planet${MOON_OF}` : null;
      // (On a moon's page, going out: its planet's page made ahead from MOON_OUT of its sphere, kept from half of it.)
      const leaving = roundKey !== null && out > (approaching === roundKey ? 0.5 : MOON_OUT) * sphere && (outward || approaching === roundKey);
      const home = out < sphere * (MOON ? MOON_LEAVES : 1);
      let toward: { b: SpaceBody; near: number; over: number; ratio: number } | null = null;
      for (const b of bodies) {
        const planet = b.kind === 'planet' && b.index !== undefined && canLand(b.index);
        const moon = b.kind === 'moon' && b.id !== undefined && b.id !== MOON && b.radius >= ROCK_UNDER;
        if (!planet && !moon) continue;
        // (Within the page's own world's sphere only what goes round within it; its planet, leaving a moon.)
        if (home && Math.hypot(...b.at) > sphere && !(leaving && b.key === roundKey)) continue;
        const near = Math.hypot(...at.map((c, i) => c - b.at[i]!)) / b.radius;
        const over = moon ? moonSphere(b, bodies) / b.radius : b.key === roundKey && home ? 0 : SWAP_AT;
        // (The one it is deepest in, in what it goes over at; a planet's PREPARE_FROM is its 12.5 times SWAP_AT, a moon's MOON_PREPARE its sphere.)
        const ratio = near / (moon ? over : SWAP_AT);
        if (!toward || ratio < toward.ratio) toward = { b, near, over, ratio };
      }
      const from = (b: SpaceBody) => outOfLand(heavens, at.map((c, i) => c - b.at[i]!));
      const isMoon = (b: SpaceBody) => b.kind === 'moon';
      const prepares = (t: NonNullable<typeof toward>) => (isMoon(t.b) ? t.ratio < MOON_PREPARE : t.near < PREPARE_FROM);
      if (toward && prepares(toward) && approaching !== toward.b.key) {
        const to = toward.b.at.map((c, i) => c - at[i]!);
        const heading = (to[0]! * ahead[0] + to[1]! * ahead[1] + to[2]! * ahead[2]) / Math.hypot(...to);
        // (A moon's, whatever the way, only once within its sphere: going out of it, its page just left is not made again.)
        if (heading > 0.7 || (isMoon(toward.b) ? toward.ratio < 1 : toward.near < PREPARE_FROM / 3)) {
          const b = toward.b;
          approaching = b.key;
          const url = new URL(worldUrl(location.href, SYSTEM_SEED));
          if (isMoon(b)) {
            // (Where it is over the moon's ground, as every page draws it turned: moonGroundsOf.)
            const [face, , axis] = moonGroundsOf(heavens).get(b.key)!;
            const [lat, lon] = latLonUnder(at.map((c, i) => c - b.at[i]!), axis, face);
            url.searchParams.set('body', b.id!);
            url.searchParams.set('land', `${((lat * 180) / Math.PI).toFixed(3)},${((lon * 180) / Math.PI).toFixed(3)}`);
          } else if (b.index !== GATE_INDEX) {
            const q = heavens.planets.find((p) => p.index === b.index)!;
            const [lat, lon] = latLonUnder(at.map((c, i) => c - b.at[i]!), q.axis, q.meridian);
            url.searchParams.set('body', String(b.index));
            url.searchParams.set('land', `${((lat * 180) / Math.PI).toFixed(3)},${((lon * 180) / Math.PI).toFixed(3)}`);
          }
          const space = { at: from(b), ahead: outOfLand(heavens, ahead), up: outOfLand(heavens, up) };
          // (The world there made in this page, unseen: its body, where one comes down, as its address has them (docs/ONE_SYSTEM_PLAN.md phase 2).)
          const land = url.searchParams.get('land')?.split(',').map(Number);
          const w = { body: url.searchParams.get('body'), land: land?.length === 2 ? ([land[0]!, land[1]!] as const) : null };
          madeAhead?.made.stop();
          // (And its air's light scattered many times, aside: world.ts airAhead; its land's programs, if it is of another kind than this one: landParts.ts.)
          madeAhead = { key: b.key, name: nameOf(b), seed: worldOf(w).seed, made: makeAhead(w), air: airAhead(w), land: r?.landAhead(kindAhead(w)) ?? (() => true) };
          playLog?.note('approach', { to: approaching, near: toward.near, heading, url: url.href, space });
        }
      } else if (approaching !== null && (!toward || toward.b.key !== approaching || (isMoon(toward.b) ? toward.ratio > MOON_GIVE_UP : toward.near > GIVE_UP))) {
        playLog?.note('abandon', { was: approaching, toward: toward && { to: toward.b.key, near: toward.near } });
        approaching = null;
        madeAhead?.made.stop();
        madeAhead = null;
      }
      const held = approaching !== null && toward?.b.key === approaching ? toward : null;
      // (Its planet made and the ship where it goes over (SWAP_AT, a planet's; a big moon's, its sphere): over to it, in place, at the next beat's start,
      // the ship as it is now, as the page made ahead was handed it: docs/ONE_SYSTEM_PLAN.md phase 3.)
      if (held && madeAhead?.key === held.b.key && madeAhead.made.ready() && madeAhead.air() && madeAhead.land() && held.near < held.over && !switching) {
        const space = { at: from(held.b), ahead: outOfLand(heavens, ahead), up: outOfLand(heavens, up) };
        switching = {
          ahead: madeAhead,
          handed: { ...latest.current.kept, view, torch: torchLit, flyingWide: flyingNow.current, space, ...handed(held.b) },
          following: { ...space, ...more(held.b), near: held.near, over: held.over, seen: r?.eyeSeen() ?? undefined },
        };
      }
      // (The world made here aimed where the ship is over it, as its ground is turned there: its finer levels round there, by its height.)
      if (held && madeAhead?.key === held.b.key) {
        const b = held.b;
        const q = isMoon(b) ? null : heavens.planets.find((p) => p.index === b.index);
        const turned = isMoon(b) ? moonGroundsOf(heavens).get(b.key) : null;
        const under = q ? latLonUnder(at.map((c, i) => c - b.at[i]!), q.axis, q.meridian) : turned ? latLonUnder(at.map((c, i) => c - b.at[i]!), turned[2], turned[0]) : null;
        if (under) madeAhead.made.aim(wayOnPlanet(madeAhead.seed, under[0], under[1]), Math.max(0, held.near - 1) * b.radius);
      }
    };
    /** What touched the event horizon; his way through it: since when (s), whether he is out again; what is said of him, and until when. */
    let ripples: Wave[] = [];
    let passes: { for: number; out: boolean; lost: boolean; leaves?: boolean } | null = null;
    /** The world he leaves for, till the next picture is drawn: his last view here. */
    let leavesFor: { to: NonNullable<typeof dialling.to>; aside: number } | null = null;
    /** And then that last view is taken. */
    let takes = false;
    /** How he was going as he stepped in: he goes on so, into the surface, while the view turns white. */
    let goesIn: Input = STILL;
    /** Coming out of the gate: let out; still stepping out of it, and since when, s; whether the tunnel knows this world is there; how long it has been drawn, when it was last told, s. */
    const comes = { out: !cameBy, steps: !!cameBy && !cameByShip, for: 0, told: !cameBy, drawn: 0, saidAt: 0 };
    // (Come by ship: its disc's ground from far out, as the world it leaves draws it.)
    if (cameByShip) homeGroundAsk();
    let said = { text: '', until: Infinity };
    const say = (text: string, until = Infinity) => {
      if (said.text !== text) setTold(text);
      said = { text, until };
    };
    // (Told once he is out: at once if he is already, the page made again under him, say then known: the play log of 2026-12-15, "Cannot access 'say'
    // before initialization" as the page was made again on planet 2, all of it gone.)
    cameBy?.onOut(() => {
      comes.out = true;
      // (The mouse held again for looking round, where the browser lets it: else at the next click.)
      void Promise.resolve(canvas.current?.requestPointerLock()).catch(() => undefined);
      say(cameByShip ? WORLD_NAME : `${useStore.getState().planets.find((p) => p.id === useStore.getState().world.planetId)?.name ?? ''}`, performance.now() + SAID);
    });
    /** The control hints shown (the view's bottom right corner), set again only as they change. */
    let hinted = '';
    const hint = (rows: Hint[]) => {
      const now = JSON.stringify(rows);
      if (now === hinted) return;
      hinted = now;
      setHints(rows);
    };
    const stop = onBeat((now) => {
      // (Over to the world made ahead, in place: placed in this one's stead, this run let go, the page made again over it: docs/ONE_SYSTEM_PLAN.md phase 3.)
      if (switching) {
        const { ahead: to, handed: given, following } = switching;
        switching = null;
        stop();
        playLog?.note('switch', { to: to.key, name: to.name, near: following.near, over: following.over, at: performance.now() });
        // (Marked for whoever times it: the page's longest frames round it, a bench's.)
        performance.mark('world switch');
        passScene = true;
        takeAhead(to.made);
        inPlace.current = arrivalInPlace(GATE, given, following);
        setWorldRun((n) => n + 1);
        return;
      }
      if (cameFollowed && cameBy && 'goOut' in cameBy) (cameBy as InPlace).goOut();
      const { settings: s, room: size, wide, eyesWider, detail, showNodes: nodesShown, tintLevels: tinted, freeze: frozen, gridShown: gridded, animation, gateNow: g, clock, weather, placed: placedNow, headBob, flightInertia: inertia, useKey, bookKey, torchKey, bookShown, book, kept } = latest.current;
      // (Its time split between what it does, and the card's by its passes, only while the debug panel is on: nothing timed otherwise. The owner:
      // "add an info about how the frametime is split between tasks in the debug panel. Make the listeners/hooks ... only work if debug mode is on".)
      const cut = kept.debug ? split : null;
      cut?.start('Sky and clock');
      r.split = cut;
      r.timing(kept.debug);
      // (The page's log, on with the debug panel too, its listeners only then: debugLog.ts. The owner: "In debug mode, the game should write logs and
      // errors to a file you can check afterwards when there's issue".)
      const logWas = playLog?.isOn;
      playLog?.set(kept.debug);
      if (playLog?.isOn && !logWas) playLog.note('page', { url: location.href, world: WORLD_NAME, seed: SYSTEM_SEED, index: INDEX, moon: MOON, byShip: cameByShip, roam: ROAM, browser: navigator.userAgent });
      const beat = momentOf(clock, serverNow());
      if (!skies || skies.clock !== clock || skies.weather !== weather || skies.placed !== placedNow || now - skies.at >= skyEvery(clock.speed, dayMsOf(ENV))) {
        skies = { clock, weather, placed: placedNow, at: now, time: beat, sky: skyAt(beat, weather), globe: globeAt(beat, weather) };
      }
      const { sky: home_, time } = skies;
      // (Every body where it is this very beat, from the ground as from space, its place worked out anew each one (heavens.ts: a few hundredths of a ms):
      // the sky's weather and colours are worked out again only every so often (skyEvery, some 150 ms), and all in it stood still in between and hopped on
      // to its next place (the owner: "the planets/moons orbits aren't smooth, they constantly jump to their next position"; then of the sun, the stars and
      // the day's edge, "The planets rotation day/night cycle jumps like the moon used to on their orbit"). world.ts placedAt, skyPlaced.)
      const globe = placedAt(skies.globe, beat);
      const { slow } = animation;
      if (!size || size.w < 2) return;
      const dt = last ? Math.min(0.05, (now - last) / 1000) : 1 / 60;
      last = now;
      if (seenAs) [free, flyer, craft] = seenAs;
      seenAs = null;
      if (home.current) {
        home.current = false;
        if (!origin.atGate) recentre('gate');
        Object.assign(shift, { x: 0, z: FROM });
        m = start(1.6, 4.5);
        w = null;
        rig = rigAt(chartOf(m));
      }
      // The chart moves with one (docs/PLANET_TERRAIN_PLAN.md phase 6): back to the gate's own near it, elsewhere on to where one is. Nothing on the
      // planet moves: he, the view and the free camera are put where they were on it, his own space following the chart (`shift`).
      if (NEW_TERRAIN) {
        const at = free ? { x: free.x, z: free.z } : chartOf(m);
        const fromGate = gateOff(wayTo(at.x, at.z));
        const moved = !origin.atGate && fromGate < GATE_HOME[0] ? recentre('gate') : (origin.atGate ? fromGate > GATE_HOME[1] : Math.hypot(at.x, at.z) > RECENTRE) ? recentre(at) : null;
        if (moved) {
          // (What stands round one moved back on the chart as far, kept: glTrial.ts moved.)
          r.moved(moved.by, origin.atGate);
          if (!free) {
            const him = chartOf(m);
            const c = moved.carry(him.x, him.z);
            [shift.x, shift.z] = [m.x - c.x, m.z - c.z];
          }
          const r_ = moved.carry(rig.at.x, rig.at.z);
          rig = { ...rig, at: { ...rig.at, x: r_.x, z: r_.z } };
          if (free) {
            const f_ = moved.carry(free.x, free.z);
            free = { ...free, x: f_.x, z: f_.z };
          }
          // (The puddle jumper too, where it is on the planet: jumperFly.ts carried.)
          if (ship) {
            const c = moved.carry(ship.at[0], ship.at[2]);
            ship = carried(ship, c.x, c.z, c.turn);
            parked = parkedOf(ship);
          }
        }
        // (Standing still far from where his own space began: set down there afresh, as he is.)
        if (!free && w?.atRest && Math.hypot(shift.x, shift.z - FROM) > REBASE && Math.hypot(m.vx, m.vz) < 0.01) {
          const him = chartOf(m);
          Object.assign(shift, { x: 0, z: FROM });
          m = start(him.x, him.z, m.facing);
          w = null;
        }
      }
      cut?.lap('The land round him');
      // (A jump asked for by the shots' script, landShot.go.)
      if (goTo) {
        const to: ShotTo = goTo;
        goTo = null;
        aimed = to.aim === true;
        if (!origin.atGate) r.moved(recentre('gate').by, true);
        r.moved(recentre(chartOfLatLon(to.latitude, to.longitude)).by, origin.atGate);
        Object.assign(shift, { x: 0, z: FROM });
        m = start(0, to.back ?? 0);
        w = null;
        const turn = ((to.turn ?? 0) * Math.PI) / 180;
        rig = rigAt(chartOf(m), turn);
        if (free) {
          fly = { y: to.fly ?? fly?.y ?? 1000, pitch: ((to.tilt ?? 20) * Math.PI) / 180 };
          free = { ...free, x: 0, z: to.back ?? 0, yaw: turn, pitch: fly.pitch, roll: 0 };
          flyer = flyerAt(free);
          // (The flight goes from its craft: moved with it, or the next beat flies it back.)
          craft = craftOf(flyer, 0);
        }
        [landed, calm] = [false, 0];
      }
      // (After a jump: set down on its land once all of it round is made, nothing more being made; flying, so high over that land. Not before the view is
      // first drawn: till its programs are ready none of the land is asked for, and he was set down on the map's first level, tens of metres off.)
      const t_ = (globalThis as { terrainNow?: Terrain }).terrainNow;
      const waits = tilesWaiting;
      tilesWaiting = t_?.counts.tiles ?? 0;
      const under = free ?? chartOf(m);
      calm = t_ && r.firstDrawn && t_.counts.made === 0 && t_.counts.tiles === waits && landReady(under.x, under.z) && r.thereRound(under.x, under.z, 100) ? calm + 1 : 0;
      if (!landed && (!fly || free) && calm > 20) {
        [landed, calm] = [true, 0];
        if (free) {
          free = { ...free, y: Math.max(groundUnder(free.x, free.z), groundAt(free.x, free.z)) + (fly?.y ?? 0) };
          // (Looking at the place itself, the chart's middle: as far down as it is under the eye over as far as it is.)
          if (aimed) free = { ...free, pitch: Math.atan2(free.y - groundUnder(0, 0), Math.hypot(free.x, free.z)) };
          aimed = false;
          flyer = flyerAt(free);
          craft = craftOf(flyer, 0);
        } else {
          const him = chartOf(m);
          m = start(him.x, him.z, m.facing);
          w = null;
        }
      }
      // (On foot where his land still comes: stood on its ground anew each time it moves under him, the view with him.)
      // (Not on what stands on the land, the jumper's floor or its ramp: they stay where they are.)
      const onSolid = ground.solids.length > 0 && surfaceAt(ground, m.x, m.z, m.y + 0.05) > ground.earth(m.x, m.z) + 0.02;
      if (NEW_TERRAIN && !free && m.grounded && !onSolid) {
        const him = chartOf(m);
        const there = movedUnder(him.x, him.z, m.y - OVER_GROUND);
        if (there !== null) {
          const y = there + OVER_GROUND;
          rig = { ...rig, at: { ...rig.at, y: rig.at.y + y - m.y } };
          m = { ...m, y };
          w = null;
        }
      }
      // (Shown once its land round him is all there, as at the end of a trip, never while it is still coming: landShown.ts.)
      const still = landWatch.step(t_?.counts, now);
      if (preparingNow.current && r.firstDrawn) firstDrawnAt ||= now;
      // (And its sky's own stars there, made aside: galaxySky.ts.)
      if (preparingNow.current && r.firstDrawn && galaxySky() !== undefined && landShown({ calm, missing: t_?.counts.missing ?? 0, drawnFor: (now - firstDrawnAt) / 1000, stillFor: still })) {
        preparingNow.current = false;
        setPreparing(false);
        drawnAt = now;
        // (What the view from high up alone is drawn by, not waited for: glTrial.ts askOnce.)
        r.askOnce();
      } else if (preparingNow.current && loadingBar.current) loadingBar.current.style.transform = `scaleX(${r.loading.toFixed(3)})`;
      // The map made ready in the background once the land round is loaded, nothing more being made for a second (or after a while, if it keeps
      // coming): its renderer and its programs, and the planet's real ground baked and sent to it, so that it opens with it (maps/renderers.ts).
      if (!mapReady && drawnAt >= 0 && (calm > 60 || now - drawnAt > MAP_AHEAD)) {
        mapReady = true;
        const world = currentPlanet(useStore.getState());
        prepareMapFor(world && !world.alarm ? world.seed : null, world?.seed === SEED ? { map: planet().map, placed: planet().place } : null);
      }
      if (SHOT) {
        const here = latLonAt(free ? free.x : chartOf(m).x, free ? free.z : chartOf(m).z);
        // (Ready with no piece of the land left out, nor any of its trees to come: a hole is not a place loaded.)
        Object.assign(SHOT, { ready: landed && galaxySky() !== undefined && calm > 30 && t_?.counts.missing === 0 && r.woods.counts.waiting === 0 && r.things.counts.waiting === 0, beats: (SHOT.beats ?? 0) + 1, at: here, timing: r.timer?.medians() ?? null, programs: r.timer?.readyIn ?? null });
      }
      // (Where its year is: its covers' seasons, cover.ts.)
      // (A world without seasons, its axis hardly tilted: held in its summer, as the 2D game shows it, shared seasonAt.)
      season.phase = STILL_YEAR ? 0.25 + LAG : yearPhase(ENV, SEED, time);
      const model = modelFor(WHO);
      const { wormhole } = g.moves;
      const shut = wormhole && !wormhole.ready ? [SHUT] : [];
      const him_ = chartOf(m);
      // (The gate's own only where the chart is the gate's: elsewhere it is far.)
      // (The shore a wall where the water is deeper than he wades: the metre squares round him whose ground lies so far under the sea.)
      const shore: Solid[] = [];
      if (NEW_TERRAIN && !free)
        for (let i = -3; i <= 3; i++)
          for (let j = -3; j <= 3; j++) {
            const [x, z] = [Math.floor(him_.x) + i + 0.5, Math.floor(him_.z) + j + 0.5];
            if (groundAt(x, z) < planet().sea + WADES) shore.push(post(x, z, 0.5));
          }
      // (The stumps and trunks round him round posts; the rocks as they lie, their sides as they are, their tops where he meets them.)
      const nearHim = r.near(him_.x, him_.z);
      rocksRound = nearHim.rocks;
      // (The jumper's floors and ramp stood on, its walls and all in it within 2 m of him bumped into: jumperHere.ts, ships/solid.ts.)
      const shipMet = parked && shipSolid && !sitting ? shipSolid.now : null;
      // (Aboard, the jumper his world: its floors and walls as it would stand level, nothing else of the world's: the owner, "when entering a ship, it should
      // become the new reference for the player". He comes aboard as he stands over its floors, leaves past them, set where he truly is.)
      if (shipMet && parked && shipSolid) {
        const walked = shipMet.floors.slice(0, shipMet.floors.length - shipSolid.solid.tops.length);
        const level = levelOf(parked);
        const here_: V3 = [m.x - shift.x, m.y, m.z - shift.z];
        if (aboard && !aboardAt(walked, level, { x: here_[0], y: here_[1], z: here_[2] })) {
          const [x, y, z] = parked.m ? tilted(tiltOf(parked), here_) : here_;
          [m, aboard] = [{ ...m, x: x + shift.x, y, z: z + shift.z }, false];
        } else if (!aboard && aboardAt(walked, parked, { x: here_[0], y: here_[1], z: here_[2] })) {
          const [x, y, z] = carriedAboard(here_, parked, level);
          [m, aboard] = [{ ...m, x: x + shift.x, y, z: z + shift.z }, true];
        }
      } else if (!sitting) aboard = false;
      const shipFrame = parked && aboard ? levelOf(parked) : parked;
      aboardLow = aboard && parked ? parked.at[1] - 30 : null;
      ground.solids = shipMet ? floorsNear(shipMet.floors, shipFrame!, shift, him_, 2) : [];
      // (Turned otherwise than square to the chart, its floors are ground he stands on: jumperHere.ts floorAt; not its tops, the last of its floors.)
      {
        const [p, s_] = [shipFrame, shipSolid];
        floorRound = p && s_ && !sitting ? (x, z) => floorAt(s_.now.floors.slice(0, s_.now.floors.length - s_.solid.tops.length), p, x, z) : () => -Infinity;
      }
      ground.blocks = aboard && shipMet
        ? blocksNear(shipMet.boxes, shipFrame!, shift, him_, 2)
        : [...(gateHere() ? [...BUILT, ...shut].map(inWalker) : []), ...nearHim.posts.map((t) => roundSolid(t.x, t.z, t.r, shift)), ...rockSolids(nearHim.rocks, shift), ...shore, ...(shipMet ? blocksNear(shipMet.boxes, parked!, shift, him_, 2) : [])];
      cut?.lap('Controls, the jumper, the DHD');
      // (Walking goes by the view, however it is turned.)
      // (Flying, the controllers' cross is the view's: flight.ts.)
      // (Nothing taken from the player till the view is drawn, nor while the menu shows: the owner's requests, 2026-12-11.)
      const held = preparingNow.current || pausedNow.current || !comes.out;
      height.locked = held;
      controls.useKey = useKey;
      // (On foot, his keys as the player bound them: binds.ts.)
      const binds = bindsNow();
      controls.keys = binds.foot;
      height.walks = [binds.foot.forward, binds.foot.back, binds.foot.left, binds.foot.right];
      height.bookKey = bookKey;
      height.torchKey = torchKey;
      // (Nor while the map shows anything but the ground under him: on foot one may walk on over it.)
      const mapHolds = mapNow.current !== null && (mapNow.current !== 'ground' || !!free || !!diveNow.current);
      // The puddle jumper (jumperFly.ts, docs/jumper-plan/10-flying.md): from either pilot's seat, once sat, its power toggled and what is asked of it by the
      // player's binds (binds.ts), the mouse its stick while it is powered; each beat it meets the world where it is, its gravity and its land.
      const flyNow = flyHand.now();
      const pilots = !!sitting && sitting.t >= 1 && PILOTS.includes(sitting.place) && !held && !mapHolds;
      // (In its pilots' seats, from his eyes or from outside it, no nearer view of him: the owner, "remove the close 3rd person camera and only keep the
      // external one".)
      const pilotSeat = !!sitting && PILOTS.includes(sitting.place);
      height.only = pilotSeat ? PILOT_VIEWS : null;
      if (pilotSeat && !PILOT_VIEWS.includes(viewWas)) height.see('eyes');
      const powerDown = pilots && heldOf(binds.buttons.power, flyNow);
      if (ship && powerDown && !powerWas) ship = powered(ship, !ship.on);
      // (Hover or flight mode, its pods in or out: the owner, "Default keybinds to Toggle between flight mode and hover mode should be X"; flight from 7 m up.)
      const modeDown = pilots && heldOf(binds.buttons.mode, flyNow);
      if (ship?.on && modeDown && !modeWas) {
        if (ship.flies) ship = flightMode(ship, false, radioAt);
        else {
          const next = flightMode(ship, true, radioAt);
          if (next.flies) [ship, throttle] = [next, THROTTLE_NONE];
          else say(`Climb above ${FLIGHT.high.from} m first.`, now + 2000);
        }
      }
      modeWas = modeDown;
      // (A throttle's whole way turned to back, or ahead again: the owner, "a new binding option to toggle between backward and forward".)
      const reverseDown = pilots && heldOf(binds.buttons.reverse, flyNow);
      if (reverseDown && !reverseWas) reversed = !reversed;
      reverseWas = reverseDown;
      const fullRange = binds.axes.throttle.some((x) => x.kind === 'axis' && x.tune.full);
      // (Its ramp raised or lowered from the cockpit: the owner, "Add a keybind to close the ramp (defaults K)".)
      const rampDown_ = pilots && heldOf(binds.buttons.ramp, flyNow);
      if (rampDown_ && !rampWas) shipTo = { ...shipTo, ramp: shipTo.ramp > 0 ? 0 : 1 };
      rampWas = rampDown_;
      // (Up from any seat of it, its key held so long: the owner, "to leave a seat, you have to press hold Y".)
      const leavesSeat = !!sitting && sitting.t >= 1 && !held && !mapHolds && heldOf(binds.buttons.leave, flyNow);
      const leaveWas = leaveHeld;
      leaveHeld = leavesSeat ? leaveHeld + dt : 0;
      const leaveNow = leavesSeat && leaveHeld >= LEAVE_HOLD && leaveWas < LEAVE_HOLD;
      const lightsDown = pilots && heldOf(binds.buttons.lights, flyNow);
      if (ship?.on && lightsDown && !lightsWas) headOn = !headOn;
      lightsWas = lightsDown;
      const headLit = headOn && !!ship?.on;
      powerWas = powerDown;
      const piloting = !!ship && pilots && ship.on;
      // (Its nav, in a pilot's seat while it is powered, as its HUD: docs/jumper-plan/13-nav.md.)
      const navOn = piloting;
      nav.hover = null;
      // (The mouse: the jumper's stick; its look key held, or seated in the far view, the view's, round him or round the jumper.)
      const looking = piloting && heldOf(binds.buttons.look, flyNow);
      const orbits = !!sitting && sitting.t >= 1 && viewWas === 'far';
      flyHand.holds = pilots ? binds.buttons.look.flatMap((p) => (p.kind === 'key' ? [p.code] : [])) : [];
      height.stick = piloting && !looking && !dhd.points
        ? (dx, dy) => void (flyHand.mouse = stickMoved(flyHand.mouse, dx, dy, bindsNow().mouse))
        : looking || orbits
          ? (dx, dy) => {
              if (orbits) {
                [orbit.yaw, orbit.pitch] = [orbit.yaw - dx * LOOKS, Math.min(1.4, Math.max(-0.35, orbit.pitch + dy * LOOKS))];
                orbitMoved = performance.now();
              }
              else head = lookMoved(head, dx, dy, LOOKS);
            }
          : null;
      // (Kept turned once let go; its key tapped, back ahead: lookRound.ts.)
      head = lookStep(head, looking, dt);
      if (!piloting) flyHand.mouse = { x: 0, y: 0 };
      // (Flown over to this world in place: the stick where he left it, once he is seated again.)
      else if (stickHanded) [flyHand.mouse, stickHanded] = [stickHanded, null];
      // (Back to the middle by itself as the mouse rests, flying: the owner, "make the mouse auto-recenter in flight"; binds.ts `recenter`.)
      else if (!looking) flyHand.mouse = recentred(flyHand.mouse, dt, binds.recenter);
      // (Seated, Left Alt is not the walk key: it would toggle his walking.)
      if (sitting) controls.keys = { ...binds.foot, walk: '' };
      const flight = flightOf(binds, flyNow, flyRamps, dt, reversed);
      flyRamps = flight.ramps;
      if (ship) {
        const was = ship;
        // (In flight mode, its throttle's setting kept where it is left: binds.ts throttleOf.)
        if (ship.flies && piloting) throttle = throttleOf(binds, flyNow, throttle, dt);
        const asks = { ...(piloting ? flight.asks : NO_RAMPS), ...(ship.flies ? { throttle: throttle.set } : {}) };
        // (Newton's, docs/jumper-plan/12 phase 1: its planet's pull as the square of how far it is, the planet turning under it; no cap but its air's.
        // From where space begins up, by its air, its highest land and its pull (airSpeed.ts spaceFrom), kept from the planet's middle (jumperFly.ts
        // flownAloft), on the chart again ALOFT_BACK of that lower.)
        const gravity = gravityHere() * G;
        // (Its own limits growing no further past there, m over its sea: out there its drive's part carries it, phase 2.)
        const top = spaceFrom(airHere(), orbitOf(gravity, RADIUS), highestLand());
        const space = planet().sea + top;
        /** Flight mode's highest speed and space mode's lowest, m/s: where the one gives way to the other (jumperSpace.ts handsAt; the owner, 2026-12-15). */
        const hands = handsAt(top);
        /** Each body as space mode meets it: this world by its air, its land and its pull; another by its pull alone, near it flown as near its ground (`flownByMoon`). */
        const meets = (b: Pick<SpaceBody, 'kind' | 'mass' | 'radius'>): Meets =>
          b.kind === 'home' ? { top, ground: planet().sea, own: ownMost(top) } : { top: spaceFrom(null, Math.sqrt((GM_EARTH * b.mass) / b.radius)), ground: 0, own: ownMost(0) };
        /** The same of the moon that carries it (`moonWorld`). */
        const meetsMoon = (c: Carry): Meets => ({ top: spaceFrom(null, Math.sqrt(c.mu / c.radius)), ground: 0, own: ownMost(0) });
        /** How fast its own speed closes on the world it comes in to while its drive carries it, in flight mode (jumperFly.ts World `closes`). */
        const closing = (c: Carry | null): number | undefined => {
          if (!ship?.flies) return undefined;
          if (!c) return closesAt(throttle.set, top, hands);
          const moon = meetsMoon(c);
          return closesAt(throttle.set, 0, handsAt(moon.top, moon.own));
        };
        const air = (altitude: number) => airLimit(airHere(), altitude);
        const spin = spinOf(latest.current.clock);
        const step = dt * slow;
        const along = (p: V3, way: V3, k: number): V3 => [p[0] + way[0] * k, p[1] + way[1] * k, p[2] + way[2] * k];
        const add3 = (way: V3, k: number): V3 => [way[0] * k, way[1] * k, way[2] * k];
        /** Flown here from another planet's page, not its own yet: as that page has it, this beat (docs/jumper-plan/12 phase 3). */
        const handedNow = cameShip && !shipOut ? ((cameBy!.follow?.()?.jumper as JumperHanded | undefined) ?? cameShip) : null;
        /** The other bodies about it in a frame (`frame` names it), each with how fast it goes there since last beat. */
        flownFor += step;
        // (Each other body where it is, how fast it goes and how far it moved this beat: none but when the sky is worked out again.)
        const moving = (frame: string, list: readonly { key: string; at: V3; radius: number }[]) => {
          const now = new Map<string, { at: V3; v: V3; since: number }>();
          const out = list.map((o) => {
            const key = `${frame}:${o.key}`;
            const was = bodiesWas.get(key);
            const moved: V3 = was ? [o.at[0] - was.at[0], o.at[1] - was.at[1], o.at[2] - was.at[2]] : [0, 0, 0];
            let [v, since] = was ? [was.v, was.since] : [[0, 0, 0] as V3, flownFor];
            if (was && (moved[0] !== 0 || moved[1] !== 0 || moved[2] !== 0)) {
              // (Weighed by how long it measures: two workings of the sky close together, or one at a new place, do not throw it.)
              const span = flownFor - was.since;
              const k = Math.min(1, span / 0.3);
              if (span > 0) v = [0, 1, 2].map((i) => v[i]! + (moved[i]! / span - v[i]!) * k) as unknown as V3;
              since = flownFor;
            }
            now.set(key, { at: o.at, v, since });
            return { at: o.at, radius: o.radius, v, moved };
          });
          bodiesWas = now;
          return out;
        };
        shipCarry = null;
        shipSpin = null;
        // (Near a moon, carried with its ground's turning as with its motion, about its middle, the more the nearer its ground: docs/real-sky-plan/11
        // phase 2. Each moon's ground kept as it lies, in the frame the jumper is kept in.)
        const spunWith = <A extends { p: V3; v: V3; q: Q }>(a: A, frame: string, heavens: Heavens, into: (v: V3) => V3): A => {
          const now = new Map<string, GroundFrame>();
          for (const [key, g] of moonGroundsOf(heavens)) now.set(`${frame}:${key}`, [into(g[0]), into(g[1]), into(g[2])]);
          const was = moonGroundsWas;
          moonGroundsWas = now;
          if (!shipCarry) return a;
          const [g0, g1] = [was.get(`${frame}:${shipCarry.key}`), now.get(`${frame}:${shipCarry.key}`)];
          if (!g0 || !g1) return a;
          const share = spinShare(Math.hypot(...along(a.p, shipCarry.at, -1)), shipCarry.radius);
          const whole = groundTurn(g0, g1, 1);
          shipSpin = { share, way: whole.way, rate: step > 0 ? whole.angle / step : 0 };
          return share > 0 ? turnedWith(a, shipCarry.at, { way: whole.way, angle: whole.angle * share }) : a;
        };
        // (Carried by a small moon at least half, its ground under it as the rock it is, by its body's ways as `spunWith` has just kept them: docs/real-sky-plan/11 phase 3.)
        shipRock = null;
        const rockUnder = (frame: string, heavens: Heavens): ((way: V3) => number) | null => {
          const c = moonWorld(shipCarry);
          const rock = c ? rocksOf(heavens).get(c.key) : undefined;
          const rows = rock && moonGroundsWas.get(`${frame}:${c!.key}`);
          shipRock = rock && rows ? (way: V3) => rockRadius(rock.shape, rows.map((r) => r[0] * way[0] + r[1] * way[1] + r[2] * way[2])) : null;
          return shipRock;
        };
        if (handedNow) {
          cameFollowed = true;
          // (As the page it leaves has it, each beat, drawn the same, till it goes over: from this planet's middle, as the stars see it; all else of it.)
          const heavens = heavensFor(beat);
          const bodies = bodiesOf(heavens, RADIUS);
          // (Its own copy: nothing of the page it leaves changed here.)
          const h = structuredClone(handedNow);
          const f: Far = { of: 'home', ...h.far };
          [farPull, farAxes] = [{ gravity, radius: RADIUS }, heavens.axes];
          aloft = aloftOfFar(f, heavens.axes, spin);
          shipFar = Math.hypot(...f.p) > FAR_TO * RADIUS ? f : null;
          const up = unitOf(aloft.p);
          const { x, z } = flatAt(up);
          ship = chartOfAloft({ ...ship, on: h.on, drive: h.power, flies: h.flies, pods: h.pods, asleep: false, touching: false }, aloft, x, z, frameAt(up), RADIUS);
          [drivePart, throttle, reversed, headOn, shipLamps, shipLampsWay, shipTo, shipWay] = [h.drivePart, h.throttle, h.reversed, h.head, h.lamps, h.lampsWay, h.ramp, h.rampWay];
          Object.assign(orbit, h.orbit);
          // (Its nav's target and picked body as they are on the page it leaves, till it goes over: docs/jumper-plan/13-nav.md phase 3.)
          if (h.nav) [nav.picked, nav.target] = [h.nav.picked, h.nav.target];
          const share = spaceShare(Math.hypot(...aloft.p) - RADIUS, space);
          shipSpace = share > 0 ? spaceMost(bodies, aloft.p, noseOf(aloft.q), meets) : null;
          shipSun = sunShown(aloft.p, bodies.find((b) => b.kind === 'sun')!, bodies.filter((b) => b.kind !== 'sun' && b.kind !== 'star'));
        } else if (shipFar || aloft) {
          // (Out of the air, the bodies where they are now (space.ts): docs/jumper-plan/12 phase 2.)
          const heavens = heavensFor(beat);
          const bodies = bodiesOf(heavens, RADIUS);
          let next: ReturnType<typeof flownAloft>;
          if (shipFar) {
            // (Out in space: from the body whose pull holds it, as the stars see it, its pull alone; then on by what its drive adds along its nose; a
            // sphere crossed, kept from the next body; never past the system's reach. Where that has it from the planet's middle: `aloft`.)
            const by = bodies.find((b) => b.key === shipFar!.of) ?? bodies[0]!;
            [farPull, farAxes] = [pullOf(by, gravity, RADIUS), heavens.axes];
            // (Every other body about it, its planet too, where it is from the one that holds it: never flown into, jumperSpace.ts keptOut.)
            const near = bodies.filter((b) => b.key !== by.key);
            const moved = moving(by.key, near.map((b) => ({ key: b.key, at: outOfLand(heavens, along(b.at, by.at, -1)), radius: b.radius })));
            // (Near a moon, carried with it: jumperSpace.ts carryOf.)
            shipCarry = carryOf(shipFar.p, moonsOf(bodies, near, moved));
            carryName = shipCarry ? nameOf(near.find((b) => b.key === shipCarry!.key)!) : '';
            const others = seenCarried(moved, shipCarry);
            // (Carried with it as it moved, before it is flown: flown by where the moon is now.)
            const byMoon = moonWorld(shipCarry);
            const from = spunWith({ ...shipFar, p: along(shipFar.p, carriedBy(shipCarry), 1) }, by.key, heavens, (v) => outOfLand(heavens, v));
            const rock = rockUnder(by.key, heavens);
            next = byMoon
              ? flownByMoon(ship, from, asks, byMoon, others, near.map((b) => b.key), [0, 0, 0], farPull.gravity * farPull.radius ** 2, add3(noseOf(shipFar.q), drivePart), step, { fastest: shipSpace?.most, closes: closing(byMoon) }, rock ?? undefined)
              : flownAloft(ship, from, asks, { ...farPull, spin: [0, 0, 0], top, fastest: shipSpace?.most, bodies: others, drift: add3(noseOf(shipFar.q), drivePart), ...pulledBy(shipCarry) }, levelFrame, step);
            let f: Far = { ...next.aloft, of: by.key, p: along(next.aloft.p, noseOf(next.aloft.q), drivePart * step) };
            const out = keptOut(f.p, f.v, keptFrom(others, near.map((b) => b.key), byMoon?.key, f.p, rock));
            if (out.hit) [f, drivePart] = [{ ...f, p: out.p, v: out.v }, 0];
            let at = along(by.at, intoLand(heavens, f.p), 1);
            const kept = withinReach(bodies, at);
            if (kept !== at) [f, at] = [{ ...f, p: outOfLand(heavens, along(kept, by.at, -1)) }, kept];
            const holds = frameOf(bodies, at);
            if (holds.key !== f.of) f = rebased(f, holds.key, by.at, holds.at, heavens.axes);
            shipFar = f;
            aloft = aloftOfFar(f.of === 'home' ? f : rebased(f, 'home', holds.at, [0, 0, 0], heavens.axes), heavens.axes, spin);
            // (Carried with a moon, kept as it is: its speeds are the moon's way of seeing it, in this frame.)
            if (f.of === 'home' && Math.hypot(...f.p) < FAR_TO * RADIUS && !shipCarry) [shipFar, farPull] = [null, null];
          } else {
            const near = bodies.filter((b) => b.kind !== 'home');
            const moved = moving('land', near.map((b) => ({ key: b.key, at: b.at, radius: b.radius })));
            shipCarry = carryOf(aloft!.p, moonsOf(bodies, near, moved));
            carryName = shipCarry ? nameOf(near.find((b) => b.key === shipCarry!.key)!) : '';
            const others = seenCarried(moved, shipCarry);
            const byMoon = moonWorld(shipCarry);
            const from = spunWith({ ...aloft!, p: along(aloft!.p, carriedBy(shipCarry), 1) }, 'land', heavens, (v) => v);
            const rock = rockUnder('land', heavens);
            next = byMoon
              ? flownByMoon(ship, from, asks, byMoon, others, near.map((b) => b.key), [0, 0, 0], gravity * RADIUS ** 2, add3(noseOf(aloft!.q), drivePart), step, { fastest: shipSpace?.most, closes: closing(byMoon) }, rock ?? undefined)
              : flownAloft(ship, from, asks, { gravity, radius: RADIUS, spin, sea: planet().sea, air, top, fastest: shipSpace?.most ?? hands, closes: closing(null), still: starsWay(aloft!.p, spin, RADIUS), bodies: others, drift: add3(noseOf(aloft!.q), drivePart), ...pulledBy(shipCarry) }, frameAt, step);
            // (Its own speed kept as the stars see it as its drive moves it; by a moon, as that has it.)
            aloft = movedBy(next.aloft, add3(noseOf(next.aloft.q), drivePart * step), byMoon ? [0, 0, 0] : spin);
            const out = keptOut(aloft.p, aloft.v, keptFrom(others, near.map((b) => b.key), byMoon?.key, aloft.p, rock));
            if (out.hit) [aloft, drivePart] = [{ ...aloft, p: out.p, v: out.v }, 0];
            const kept = withinReach(bodies, aloft.p);
            if (kept !== aloft.p) aloft = { ...aloft, p: kept };
            if (Math.hypot(...aloft.p) > FAR_FROM * RADIUS && !shipCarry) [shipFar, farPull] = [farOf(aloft, heavens.axes, spin), { gravity, radius: RADIUS }];
          }
          const up = unitOf(aloft!.p);
          const { x, z } = flatAt(up);
          ship = chartOfAloft(next.body, aloft!, x, z, frameAt(up), RADIUS);
          // (Space mode, by itself in flight mode out of the air: its drive going for its throttle's share of the most the bodies allow there, past its own
          // most, as far as that has come in by its height (jumperSpace.ts); powered off, its part gone at once.)
          const r = Math.hypot(...aloft!.p);
          // (By a moon as by its world: its space from its ground, by its size, no air.)
          const moonNow = moonWorld(shipCarry);
          const held = shipFar ?? aloft!;
          const over = moonNow ? along(held.p, moonNow.at, -1) : held.p;
          const share = moonNow ? spaceShare(Math.hypot(...over) - moonNow.radius, meetsMoon(moonNow).top) : spaceShare(r - space + top - RADIUS, top);
          const most = spaceMost(bodies, aloft!.p, noseOf(aloft!.q), meets);
          shipSpace = share > 0 ? most : null;
          const sunBody = bodies.find((b) => b.kind === 'sun')!;
          shipSun = sunShown(aloft!.p, sunBody, bodies.filter((b) => b.kind !== 'sun' && b.kind !== 'star'));
          // (Seated in it, nearing another planet: that planet's page made ahead, the jumper and all of it handed to it, as the free camera's eye is:
          // docs/jumper-plan/12 phase 3.)
          if (sitting && aloft) {
            // (Its speed as its frame has it, the moon's carrying it too.)
            const held = { ...aloft, v: along(aloft.v, carriedV(shipCarry), 1) };
            const farHeld = shipFar && { ...shipFar, v: along(shipFar.v, carriedV(shipCarry), 1) };
            const jumper = (to: SpaceBody): JumperHanded => {
              const home: Far = farHeld ? (farHeld.of === 'home' ? farHeld : rebased(farHeld, 'home', bodies.find((b) => b.key === farHeld.of)!.at, [0, 0, 0], heavens.axes)) : farOf(held, heavens.axes, spin);
              const there = rebased(home, to.key, [0, 0, 0], to.at, heavens.axes);
              return { far: { p: there.p, v: there.v, q: there.q, w: there.w }, drivePart, on: ship!.on, power: ship!.drive, flies: ship!.flies, pods: ship!.pods, throttle, reversed, head: headOn, lamps: shipLamps, lampsWay: shipLampsWay, ramp: shipTo, rampWay: shipWay, seat: sitting!.place, view: viewWas, orbit: { ...orbit }, nav: { picked: nav.picked, target: nav.target, scroll: nav.scroll, close: navClose && { ...navClose } }, dials: [...dials], looked: { ...head }, orbitMoved, ramps: { ...flyRamps }, held: { power: powerWas, lights: lightsWas, ramp: rampWas, mode: modeWas, reverse: reverseWas } };
            };
            const ways = waysIn(held.q);
            nearing(held.p, ways.nose, ways.up, viewWas, heavens, bodies, (to) => ({ flies: 0, pace: paceNow.current, cruise: null, wide: flyingNow.current, jumper: jumper(to) }), (to) => ({ jumper: jumper(to) }));
          }
          // (In space mode its drive brings its own speed round to its nose, the ground's turning matched with it: jumperSpace.ts squared. Not while he asks it aside.)
          if (ship.on && ship.flies && share > 0 && Math.abs(asks.strafe) < 0.02 && Math.abs(asks.lift) < 0.02) {
            aloft = { ...aloft!, v: squared(aloft!.v, noseOf(aloft!.q), moonNow ? [0, 0, 0] : starsWay(aloft!.p, spin, RADIUS), step) };
            if (shipFar) shipFar = { ...shipFar, v: squared(shipFar.v, noseOf(shipFar.q), [0, 0, 0], step) };
          }
          // (Coming in, its drive hands its speed on to its own engines, the two together as they were: jumperSpace.ts handedOver.)
          const own = dotV(held.v, noseOf(held.q));
          const given = ship.on && ship.flies ? handedOver(own, drivePart, share, -dotV(unitOf(over), noseOf(held.q)), closing(moonNow)!) : 0;
          if (given) {
            aloft = { ...aloft!, v: along(aloft!.v, noseOf(aloft!.q), given) };
            if (shipFar) shipFar = { ...shipFar, v: along(shipFar.v, noseOf(shipFar.q), given) };
          }
          drivePart = ship.on ? drivenOn(drivePart - given, ship.flies ? driveTo(throttle.set, most.most, own + given, share) : 0, own + given, share, most.by, step) : 0;
          if (!shipFar && r - RADIUS < space * (1 - ALOFT_BACK)) [aloft, drivePart, shipSpace] = [null, 0, null];
        } else {
          const up = wayTo(ship.at[0], ship.at[2]);
          ship = flownBody(ship, asks, { gravity, ground: groundAt, radio: radioAt, sea: planet().sea, air, top, fastest: hands, field: chartField(gravity, RADIUS, outOf(frameAt(up), spin)) }, step);
          if (ship.at[1] > space && !ship.touching) {
            const there = wayTo(ship.at[0], ship.at[2]);
            aloft = aloftOf(ship, there, frameAt(there), RADIUS);
          }
        }
        if (ship.at !== was.at || ship.q !== was.q) {
          const before = parked;
          parked = parkedOf(ship);
          // (Aboard on foot, carried with it: his place, his way, his speed and his view kept in its frame.)
          if (aboard && !sitting && before) {
            const [from, to] = [levelOf(before), levelOf(parked)];
            const [x, y, z] = carriedAboard([m.x - shift.x, m.y, m.z - shift.z], from, to);
            const [fx, , fz] = turnedAboard([Math.sin(m.facing), 0, Math.cos(m.facing)], from, to);
            const [vx, , vz] = turnedAboard([m.vx, 0, m.vz], from, to);
            m = { ...m, x: x + shift.x, y, z: z + shift.z, vx, vz, facing: Math.atan2(fx, fz) };
            const yawOf = (yaw: number) => {
              const [ax, , az] = turnedAboard([-Math.sin(yaw), 0, -Math.cos(yaw)], from, to);
              return Math.atan2(-ax, -az);
            };
            const [rx, ry, rz] = carriedAboard([rig.at.x, rig.at.y, rig.at.z], from, to);
            rig = { ...rig, at: { ...rig.at, x: rx, y: ry, z: rz }, yaw: yawOf(rig.yaw), yawTo: yawOf(rig.yawTo) };
          }
        }
      }
      // (Its HUD on its dashboard while it is powered, coming on as it powers up and going off as it powers down: jumperHud.ts, glHudPane.ts. Out of the
      // air its orbit, in space mode the most it may go there: docs/jumper-plan/12.)
      if (ship?.on && !hudWasOn) hudOn = now;
      if (ship && !ship.on && hudWasOn) hudOff = now;
      hudWasOn = !!ship?.on;
      // (Carried with a moon: its speed against the moon's as it comes to it, and once it is half carried its height over it and its orbit round it.)
      const keptAt = shipFar ?? aloft;
      const byMoon = shipCarry && keptAt ? { c: shipCarry, off: along3(keptAt.p, shipCarry.at, -1), v: along3(along3(keptAt.v, noseOf(keptAt.q), drivePart), shipCarry.v, -(1 - shipCarry.share)) } : null;
      const moonMatch = byMoon && keptAt ? moonMatching(byMoon.c, keptAt.p, along3(keptAt.v, noseOf(keptAt.q), drivePart), MATCHING_LEAST) : null;
      // (Then its ground's turning, as it nears it, not yet carrying it wholly: MATCHING GROUND SPIN, as by its planet: docs/real-sky-plan/11 phase 2.)
      const spinMatch = !moonMatch && byMoon && keptAt && shipSpin ? spinMatching(keptAt.p, along3(keptAt.v, noseOf(keptAt.q), drivePart), byMoon.c.at, byMoon.c.radius, shipSpin, shipSpin.share, MATCHING_LEAST) : null;
      const overMoon = byMoon && byMoon.c.share >= 0.5 ? byMoon : null;
      const moonApses = overMoon && apsesOf(overMoon.off, overMoon.v, overMoon.c.mu / overMoon.c.radius ** 2, overMoon.c.radius);
      hudNow = ship && (ship.on || now - hudOff < 400) ? hudOf(ship, heightOver(ship, radioAt), planet().sea, gravityHere() * G, { throttle: ship.flies ? throttle.set : piloting ? flight.asks.throttle : 0, reversed: fullRange && reversed && !ship.flies, air: airHere(), apses: moonApses ? { apo: moonApses.apo + planet().sea, peri: moonApses.peri + planet().sea } : shipFar && farPull ? apsesOf(shipFar.p, shipFar.v, farPull.gravity, farPull.radius) : apsesNow(ship, aloft, spinOf(latest.current.clock)), space: shipSpace && { drive: drivePart, most: shipSpace.most, by: shipSpace.by ? nameOf(shipSpace.by) : null }, seen: seenOf(ship, aloft, shipFar && farAxes ? { f: shipFar, axes: farAxes } : null), matching: moonMatch ? { what: carryName.toUpperCase(), ...moonMatch } : spinMatch ? { what: 'GROUND SPIN', ...spinMatch } : shipFar || shipCarry ? null : matchingNow(ship, aloft, spinOf(latest.current.clock)), ...(overMoon ? { over: Math.hypot(...overMoon.off) - (shipRock ? shipRock(overMoon.off) : overMoon.c.radius) } : {}), top: spaceFrom(airHere(), RADIUS) }) : null;
      if (stickDot.current) {
        stickRing.current!.hidden = !piloting;
        if (piloting) stickDot.current.style.transform = `translate(${(flyHand.mouse.x * 60).toFixed(1)}px, ${(flyHand.mouse.y * 60).toFixed(1)}px)`;
      }
      let way: Input = passes?.leaves ? goesIn : passes || held || mapHolds ? STILL : controls.read(!free);
      // (One step out of the event horizon on his own feet, and he stops right in front of it; anything the player asks for ends it at once.)
      if (comes.out && comes.steps && !held) {
        comes.for += dt;
        comes.steps = stepsOut(m.z - shift.z, comes.for, !!(way.x || way.z));
        if (comes.steps) way = { ...way, z: -1, pace: 'walk' };
      }
      // (The world ahead, the ship not its own yet: flying, whatever its own controller is pressed.)
      if (cameSpace && cameBy!.follow?.()) height.fly();
      const read = height.read(s);
      viewWas = read.view;
      // (Seated in the far view, the wheel brings the orbit round the jumper nearer or farther.)
      if (sitting && read.view === 'far' && read.wheel && !dhd.points) orbit.far = Math.min(90, Math.max(8, orbit.far * 1.15 ** read.wheel));
      if (height.pad !== padNow.current) setPad((padNow.current = height.pad));
      if (read.map !== mapWas) mapShown((mapWas = read.map));
      const asks = mapHolds ? { ...read, way: 0, turn: 0, drag: { x: 0, y: 0 }, wheel: 0, zoom: 0, roll: 0, faster: 0, here: false, level: false } : read;
      if (asks.book) setBook((b) => bookAfter(b, 'key'));
      // (His flashlight on or off, its switch heard: torch.ts.)
      // (In a pilot's seat, its key the headlight's if they share it: not his flashlight's too.)
      const switched = asks.torch && !passes && !(pilots && binds.buttons.lights.some((p) => p.kind === 'key' && p.code === torchKey));
      if (switched) torchLit = !torchLit;
      // The DHD, by hand: its key tapped beside it, the camera over its dial, or through his eyes the symbol one looks at pressed; held, the mouse where
      // one is, the view following it a little.
      const beside = !free && !passes && !asks.map && gateHere() && Math.hypot(him_.x - DHD_AT.x, him_.z - DHD_AT.z) < BESIDE_DHD;
      const atKeys = beside && atDhd(DHD_AT, { x: him_.x, y: him_.y - DHD_AT.y, z: him_.z });
      const eyes = rig.eyes > 0.5;
      // The puddle jumper's ramp and door (docs/jumper-plan/09-flight.md, phase 3): each on its way where it is asked to go, in its own time (ramp.ts
      // `rampOn`); what of them is in the middle of the view, within reach, its key tapped: asked to go the other way, unless it would close on him.
      const key = controls.using();
      if (parked) {
        const rampBefore = shipWay.ramp;
        shipWay = { ramp: rampOn(shipWay.ramp, shipTo.ramp, dt), door: rampOn(shipWay.door, shipTo.door, dt, DOORS) };
        // (Its ramp heard as it gets under way and as it comes to rest, as its drive is: jumperRampSounds.ts, lib/ambience/craftShots.ts.)
        for (const part of rampSounds(rampBefore, shipWay.ramp, shipTo.ramp)) audio.craftPlay(part === 'run' ? 'rampRun' : 'rampClunk');
        // (Its lamps lit stage by stage as he comes in, its dashboard once he sits in a pilot's seat, all out a few seconds after he leaves the ship:
        // jumperHere.ts `lampsAsked`, `lampsKept`. Powered, all lit but its dashboard, lit only while a pilot's seat is taken: jumperFly.ts.)
        const lampsWere = shipLamps.lamps;
        shipLamps = ship?.on ? { lamps: { ...LAMPS_ALL, dash: pilotSeat }, away: 0 } : lampsKept(shipLamps, lampsAsked(shipLamps.lamps, parked, { x: him_.x, y: m.y, z: him_.z }, pilotSeat), dt);
        // (Each group heard as it comes on, through the place: jumperLampSounds.ts.)
        for (const group of lampsLit(lampsWere, shipLamps.lamps)) audio.ambiencePlay(lampHit(group, ++lampHits));
        shipLampsWay = lampsOn(shipLampsWay, shipLamps.lamps, dt);
        const look = { ...PARKED_LOOK, ...lampsLook(lampsShown(shipLampsWay)), dials: [...dials] as const, drive: ship?.drive ?? 0, pods: ship?.pods.at ?? 0, head: headLit ? 1 : 0, turn: DOWN * shipWay.ramp.at, door: shipWay.door.at };
        if (look.turn !== shipLook.turn || look.door !== shipLook.door) {
          if (shipSolid) shipSolid.now = solidNow(shipSolid.solid, look);
        }
        shipLook = look;
        const forward = lastEye ? ([-Math.sin(lastEye.yaw) * Math.cos(lastEye.pitch), -Math.sin(lastEye.pitch), -Math.cos(lastEye.yaw) * Math.cos(lastEye.pitch)] as const) : null;
        shipAimed = shipSolid && lastEye && forward && !sitting && !free && !held && !passes && !asks.map && ship?.touching !== false ? lookedAt(shipSolid.solid, shipSolid.now, parked, lastEye, forward, { x: him_.x, y: m.y + 1.6, z: him_.z }) : null;
        // (Up only once it has landed: docs/jumper-plan/10-flying.md.)
        const landed_ = !ship || (ship.touching && Math.hypot(...ship.v) < 0.3);
        if (sitting && leaveNow && !landed_) say('Land first.', now + 2000);
        else if (sitting && leaveNow) {
          // (Up again: standing in the aisle by it, facing as he sat, seen as before.)
          const [x, , z] = outOfShip(levelOf(parked), PLACES[sitting.place]!.up);
          m = { ...start(x, z, sitting.seat.at.facing), y: parked.at[1] + STANDS + (shipSolid?.solid.floors[0]!.top0 ?? PLACES[sitting.place]!.up[1]) };
          aboard = true;
          w = null;
          // (Looking the way he sat: the jumper may have turned since.)
          const yaw = sitting.seat.at.facing + Math.PI;
          rig = { ...rig, yaw, yawTo: yaw };
          height.see(sitting.view);
          sitting = null;
        } else if (shipAimed !== null && key.pressed && model && w) {
          if (typeof shipAimed === 'number') {
            sitting = { t: 0, from: { at: { x: m.x, y: m.y, z: m.z, facing: m.facing }, hold: w.hold, feet: w.feet }, seat: seatOf(PLACES[shipAimed]!, levelOf(parked), STANDS, model.size, shift), place: shipAimed, view: asks.view };
            height.see('eyes');
          } else if (shipAimed === 'door' && inItsWay(shipAimed, shipSolid!.solid, parked, him_)) say('Step out of the doorway first.', now + 2500);
          // (Its ramp raised or lowered whether he stands on it or not: the owner, "remove the annoying "step off the ramp first" feature".)
          else shipTo = { ...shipTo, [shipAimed]: shipTo[shipAimed] > 0 ? 0 : 1 };
        }
        // (What its key does to what is looked at: among the key hints, the view's bottom right corner.)
        shipHintNow = sitting ? '' : shipAimed !== null ? doesTo(shipAimed, shipTo) : '';
        shipLanded = landed_;
      }
      // (Flying, its key brings the mouse for the address book alone. Its tap the jumper's, when it is looked at.)
      // (Wholly idle, the gate shut and nothing pressed on it: its key opens the address book, through his eyes.)
      const idle = (g.gate?.phase ?? 'idle') === 'idle' && pressedSoFar(g.gate ?? null, false) === 0;
      const open = () => setBook((b) => bookAfter(b, 'dhd'));
      // (Opened so, it is shut as one goes out of the DHD's reach.)
      if (book === 'dhd' && !beside && !atKeys) setBook((b) => bookAfter(b, 'away'));
      navList ??= navRows(systemMap(), GATE_NAME);
      const navShow: NavShow = { rows: navList, scroll: nav.scroll, hover: nav.hover, picked: nav.picked, target: nav.target, here: navHere.id, card: nav.picked ? (navCard?.card ?? null) : null };
      const navUnder = (at: { x: number; y: number }): NavHit | null => {
        const v = canvas.current;
        const p = v && r?.navAt(at.x, at.y, v.clientWidth, v.clientHeight);
        return p ? navHit(navShow, p.x, p.y) : null;
      };
      // (Its nav looked at, its look key held to look round: what the middle of the view rests on lit, a click or the interaction key picking it, the wheel
      // scrolling its list; the owner: "holding Alt should make you pan the view so you can select the menus by looking at it instead of having to use the
      // mouse".)
      const middle = canvas.current && { x: canvas.current.clientWidth / 2, y: canvas.current.clientHeight / 2 };
      // (One of its dimmers looked at so too, turned by the wheel, up brighter: ships/controls.ts DIMMERS; the nav none then. The owner: "add three knobs
      // ... scrollable with the mouse to dim the cockpit lights and control HUD brightness manually", turned as its nav is used, by looking.)
      const cv = canvas.current;
      dimmerOver = navOn && looking && middle && cv && r ? r.dimmerAt(middle.x, middle.y, cv.clientWidth, cv.clientHeight) : null;
      const gazed = navOn && looking && middle && dimmerOver === null ? navUnder(middle) : null;
      nav.hover = gazed;
      if (gazed && (asks.clicked || key.pressed)) {
        if (gazed.what === 'row') nav.picked = nav.picked === gazed.id ? null : gazed.id;
        else if (gazed.what === 'target' && nav.picked) nav.target = nav.target === nav.picked ? null : nav.picked;
        // (Its map icon: the star system map opened on that body, as its key opens it, at its planet's level.)
        else if (gazed.what === 'map' && nav.picked) {
          mapBodyNow.current = nav.picked;
          height.map = true;
        }
      }
      if (gazed && asks.wheel && (gazed.what === 'row' || gazed.what === 'list')) nav.scroll = scrolled(nav.scroll, asks.wheel, navList.length);
      if (dimmerOver !== null && asks.wheel) dials[dimmerOver!] = dimmerTurned(dials[dimmerOver!]!, asks.wheel);
      // (The wheel, the nav or a dimmer looked at, theirs alone: neither the speed nor the throttle then.)
      const wheelTaken = !!gazed || dimmerOver !== null;
      way = dhd.step({ now, dt, key: shipAimed !== null || sitting ? { ...key, pressed: false, down: false } : key, near: atKeys, beside, eyes, held, away: leaving.current || (!!free && !bookShown) || !!passes, way, ask: asks, keys: g.look.keys, idle, menu: bookShown, mouse: bookShown && book === 'dhd', open, press: g.press, say, other: shipAimed !== null ? doesTo(shipAimed, shipTo) : null});
      leaving.current = false;
      height.points = dhd.points;
      if (navOn && now - navHere.at > 1000) navHere = { at: now, id: youInSpace()?.of ?? null };
      if (navOn && nav.picked && (navCard?.id !== nav.picked || now - navCard.at > 1000)) navCard = { id: nav.picked, at: now, card: bodyCard(systemMap(), nav.picked, time, GATE_NAME) };
      // (The stick, the arrows and the triggers are the mouse's while it is there.)
      // (The wheel too, with the mouse out: only for what is under it, the nav or a dimmer.)
      const ask = dhd.points ? { ...asks, way: 0, turn: 0, drag: { x: 0, y: 0 }, faster: 0, wheel: 0 } : wheelTaken ? { ...asks, wheel: 0 } : asks;
      const placed = animation.place && !free;
      if (placed && !ask.keys) {
        if (ask.wheel) setAnimation((a) => ({ ...a, speed: Math.round(Math.min(FASTEST, Math.max(0, a.speed - ask.wheel * 0.1)) * 10) / 10 }));
      } else if (!free && ask.wheel) stride = wheeled(s, stride, -ask.wheel * NOTCH);
      const tilt = Math.hypot(way.x, way.z);
      const me = (placed && belt?.m) || m;
      cut?.lap('Walking');
      // (The ground over a couple of metres the way he goes, not its every bump.)
      const [gx, gz] = [Math.sin(me.facing), Math.cos(me.facing)];
      const grade = placed ? 0 : (groundAt(him_.x + gx * 1.5, him_.z + gz * 1.5) - groundAt(him_.x - gx, him_.z - gz)) / 2.5;
      steep = tooSteep(s, grade, steep);
      const dashes = way.pace === 'sprint' && !steep;
      Object.assign(JOGS, { from: s.jogs, above: true });
      MOVES.sprint = s.sprint;
      if (tilt === 0 || free || way.crouch) gear = [Math.hypot(me.vx, me.vz), 0];
      else {
        const asked = way.pace === 'sprint' ? Math.min(s.sprint * Math.min(1, tilt), steep ? s.fastest : Infinity) : speedFor(s, tilt, ask.keys ? stride : null, way.pace === 'walk' ? MOVES.walk : Infinity, Math.hypot(me.goX, me.goZ) > s.jogs);
        gear = shifted(gear, onSlope(s, asked, grade), s, dt);
        const speed = gear[0];
        const pace = speed > MOVES.run ? 'sprint' : 'run';
        const k = speed / MOVES[pace] / tilt;
        way = { ...way, x: way.x * k, z: way.z * k, pace };
      }
      if (ask.free && !free) {
        free = { ...eyeFor(rig, s, heightAt) };
        if (fly && !flyer) free = { ...free, ...fly };
        flyer = flyerAt(free);
        // (?moon=2: before the third of its moons, as near as four of its radii, between it and the planet; &away=16 so many of its radii; &back looking at the
        // planet: from where a moon's page &land=0,0&fly= sees the same, docs/real-sky-plan/11 phase 5.)
        const moon = asked.has('moon') && !there ? globe.moons[number('moon', 0)] : null;
        if (moon) {
          const far = Math.hypot(...moon.at);
          const away = number('away', 4);
          const at = moon.at.map((c) => c * (1 - (away * moon.radius) / far)) as unknown as V3;
          const from = [at[0], at[1] + RADIUS, at[2]] as const;
          const up = from.map((c) => c / Math.hypot(...from)) as unknown as V3;
          const look = outOf(frameAt(up), moon.at.map((c, i) => ((asked.has('back') ? -1 : 1) * (c - at[i]!)) / (away * moon.radius)) as unknown as V3);
          flyer = { up, y: Math.hypot(...from) - RADIUS, pitch: -Math.asin(look[1]), yaw: Math.atan2(-look[0], -look[2]) };
          free = { ...free, ...flatAt(up), y: flyer.y, yaw: flyer.yaw, pitch: flyer.pitch };
        }
        craft = craftOf(flyer, 0);
        // (Come down to it by ship: where the ship was from its middle, as the planet is turned now.)
        if (cameSpace && !there) {
          const heavens = heavensFor(skies!.time);
          craft = craftFrom(heavens, bodiesOf(heavens, RADIUS), { of: 'home', ...cameSpace });
        }
        // (?planet=3: out in space before the system's fourth planet, as near as six of its radii, its lit side ahead: docs/real-sky-plan/10 phase 6; and
        // &phase=90 so many degrees between its sun and the eye from it, its terminator across it: phase 7.)
        const p = asked.has('planet') && !there ? heavensFor(skies!.time).planets.find((q) => q.index === number('planet', 0)) : null;
        if (p) {
          const at = p.way.map((c) => c * p.far) as unknown as V3;
          const phase = (number('phase', 37) * Math.PI) / 180;
          const toward = -p.way.reduce((sum, w, k) => sum + w * p.sun[k]!, 0);
          const back = p.way.map((c, i) => -c - p.sun[i]! * toward);
          const across = Math.hypot(...back) || 1;
          const side = p.sun.map((c, i) => c * Math.cos(phase) + (back[i]! / across) * Math.sin(phase));
          const n = Math.hypot(...side);
          // (&away=3000: so many of its radii off, phase 8.)
          const away = number('away', 6);
          const from = at.map((c, i) => c + ((side[i]! / n) * away * p.radius)) as unknown as V3;
          const ahead = at.map((c, i) => c - from[i]!).map((c) => c / (away * p.radius)) as unknown as V3;
          const level = Math.abs(ahead[1]) < 0.99 ? ([0, 1, 0] as V3) : ([1, 0, 0] as V3);
          const side2 = [ahead[1] * level[2] - ahead[2] * level[1], ahead[2] * level[0] - ahead[0] * level[2], ahead[0] * level[1] - ahead[1] * level[0]];
          const k = Math.hypot(...side2);
          const right = side2.map((c) => c / k);
          const up = [right[1]! * ahead[2] - right[2]! * ahead[1], right[2]! * ahead[0] - right[0]! * ahead[2], right[0]! * ahead[1] - right[1]! * ahead[0]] as unknown as V3;
          craft = { at: from, ahead, up };
        }
      }
      // (Where there is land to stand on: anywhere on the planet terrain, on dry land, the shore a wall (docs/PLANET_TERRAIN_PLAN.md phase 6).)
      if (ask.here && free && (NEW_TERRAIN ? groundAt(free.x, free.z) > planet().sea + WADES : Math.hypot(free.x, free.z) < MADE)) {
        Object.assign(shift, { x: 0, z: FROM });
        m = start(free.x, free.z);
        w = null;
        rig = rigAt(chartOf(m), free.yaw, s);
      } else if (ask.here && free && NEW_TERRAIN) say('Water there: land on dry land.', now + 3000);
      if (!ask.free) [free, craft, far, cruise] = [null, null, null, null];
      const [sa, ca] = [Math.sin(rig.yaw), Math.cos(rig.yaw)];
      const input = free ? STILL : { ...way, x: way.x * ca + way.z * sa, z: way.z * ca - way.x * sa };
      const before = m.z;
      // (Flown here from another planet: in its seat as one was, seeing as one did, from the first beat: docs/jumper-plan/12 phase 3.)
      if (cameShip && !sitting && !pilotSat && model && parked) {
        pilotSat = true;
        // (His walker made at once, not a beat after on his feet: over to another world in place, that beat would be drawn: docs/ONE_SYSTEM_PLAN.md phase 3.)
        w ??= walkerAt(m, ground, model, WHO);
        sitting = { t: 1, from: { at: { x: m.x, y: m.y, z: m.z, facing: m.facing }, hold: w.hold, feet: w.feet }, seat: seatOf(PLACES[cameShip.seat]!, levelOf(parked), STANDS, model.size, shift), place: cameShip.seat, view: cameShip.view };
        height.see(cameShip.view);
        // (The camera where he sits from this beat too, in his eyes if one saw by them: eased there from the ground as it is after one who walks, the first
        // pictures over the next world were from over a million km under the jumper, nothing of its cockpit in them, all that stands near the ground made for
        // them: docs/ONE_SYSTEM_PLAN.md phase 3.)
        rig = { ...rig, at: chartOf(sitting.seat.at), ...(cameShip.view === 'eyes' ? { eyes: 1, far: 0 } : {}) };
      }
      // (?jumper&pilot: seated in its pilot's seat as the page opens, to fly it: docs/jumper-plan/10-flying.md.)
      if (PILOT_ASKED && !sitting && !pilotSat && model && w && parked && comes.out) {
        pilotSat = true;
        const place = PILOTS.find((i) => PLACES[i]!.name === 'Sit in the pilot’s seat') ?? PILOTS[0]!;
        sitting = { t: 0, from: { at: { x: m.x, y: m.y, z: m.z, facing: m.facing }, hold: w.hold, feet: w.feet }, seat: seatOf(PLACES[place]!, levelOf(parked), STANDS, model.size, shift), place, view: 'eyes' };
        height.see('eyes');
        // (&aloft=300: so many km up, unpowered, going its nose's way round as fast as an orbit there, or a share of it (&orbit=0.8): docs/jumper-plan/12
        // phase 1. The planet turning under it not counted: a clock held, as the shots' are, has none.)
        if (asked.has('aloft') && ship) {
          const high = number('aloft', 300) * 1000;
          const r = RADIUS + high;
          const speed = number('orbit', 1) * Math.sqrt((gravityHere() * G * RADIUS * RADIUS) / r) * (RADIUS / r);
          const nose = waysIn(ship.q).nose;
          const flat = Math.hypot(nose[0], nose[2]) || 1;
          // (&pitch=-90: its nose so many degrees up, or down at the planet: docs/jumper-plan/12 phase 2.)
          const lean = (-number('pitch', 0) * Math.PI) / 360;
          const [w0, x0, y0, z0] = ship.q;
          const [c, sn] = [Math.cos(lean), Math.sin(lean)];
          const q: Q = [w0 * c - x0 * sn, x0 * c + w0 * sn, y0 * c + z0 * sn, z0 * c - y0 * sn];
          ship = { ...ship, at: [ship.at[0], high, ship.at[2]], v: [(nose[0] / flat) * speed, 0, (nose[2] / flat) * speed], q, asleep: false, touching: false };
          // (&aim=moon: its nose at its planet's first moon instead; &aim=planet6, at that planet of its system: where it is this beat, as it is flown.)
          const aim = asked.get('aim');
          const moon = aim ? bodiesOf(heavensFor(beat), RADIUS).find((b) => (aim === 'moon' ? b.kind === 'moon' && b.of === undefined : b.key === aim)) : undefined;
          if (moon) {
            const up = wayTo(ship.at[0], ship.at[2]);
            const way = unitOf(moon.at.map((c, i) => c - up[i]! * r));
            const [right, high_, back] = frameAt(up);
            const ahead: V3 = [dotV(right!, way), dotV(high_!, way), dotV(back!, way)];
            const port = unitOf([ahead[2], 0, -ahead[0]]);
            const top: V3 = [ahead[1] * port[2] - ahead[2] * port[1], ahead[2] * port[0] - ahead[0] * port[2], ahead[0] * port[1] - ahead[1] * port[0]];
            ship = { ...ship, q: quatOf(port, top, ahead) };
            // (&near=km: so far from it, between it and the planet one is on, facing it.)
            if (asked.has('near')) {
              const out = unitOf(moon.at.map((c) => -c));
              const p = moon.at.map((c, i) => c + out[i]! * (moon.radius + number('near', 50_000) * 1000)) as unknown as V3;
              const to = unitOf(moon.at.map((c, i) => c - p[i]!));
              // (Its up as near the planet's way out as is across its nose: on the line between the two, any other.)
              const level: V3 = Math.abs(dotV(unitOf(p), to)) < 0.9 ? unitOf(p) : Math.abs(to[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
              const side = unitOf([level[1] * to[2] - level[2] * to[1], level[2] * to[0] - level[0] * to[2], level[0] * to[1] - level[1] * to[0]]);
              const over: V3 = [to[1] * side[2] - to[2] * side[1], to[2] * side[0] - to[0] * side[2], to[0] * side[1] - to[1] * side[0]];
              aloft = { p, v: [0, 0, 0], q: quatOf(side, over, to), w: [0, 0, 0] };
            }
          }
          // (&still: at rest among the stars, not on the turning ground: as it comes from space, the ground going under it: docs/jumper-plan/12.)
          if (asked.has('still') && !aloft) {
            const up = wayTo(ship.at[0], ship.at[2]);
            const a = aloftOf({ ...ship, v: [0, 0, 0] }, up, frameAt(up), RADIUS);
            const spin = spinOf(latest.current.clock);
            aloft = { ...a, v: [spin[2] * a.p[1] - spin[1] * a.p[2], spin[0] * a.p[2] - spin[2] * a.p[0], spin[1] * a.p[0] - spin[0] * a.p[1]] };
          }
          parked = parkedOf(ship);
        }
      }
      if (model && sitting) {
        // (Its seat where the jumper is now, as it flies.)
        // (Posed in it as if it stood level, round as it is: then turned with it as it is tilted, its frame his own: jumperFly.ts tiltOf.)
        if (parked && ship && !ship.asleep) sitting.seat = seatOf(PLACES[sitting.place]!, levelOf(parked), STANDS, model.size, shift);
        // In the pilot's seat: set down into it, then still there; nothing walks him (seated.ts).
        w ??= walkerAt(m, ground, model, WHO);
        sitting.t += (dt * slow) / SIT;
        w = seated(w, sitting.from, sitting.seat, sitting.t);
        m = { ...m, x: sitting.seat.at.x, y: sitting.seat.at.y, z: sitting.seat.at.z, vx: 0, vy: 0, vz: 0, goX: 0, goZ: 0, facing: sitting.seat.at.facing, grounded: true };
        bob = null;
      } else if (model) {
        w ??= walkerAt(m, ground, model, WHO);
        m = moved(driven(m, w), placed ? STILL : input, ground, dt * slow, 1, 'empty');
        w = walked(w, m, ground, dt * slow);
        // (What he did, heard: his steps, his landings, his breath; lib/ambience/foley.ts.)
        tellSteps(w, m, ground, WHO, shift, rocksRound);
        bob = !free && rig.eyes > 0.01 ? bobbed(bob, headFrom(pointOf(w, BONE.head, EYES), m), Math.hypot(m.vx, m.vz) > 0.4 || !m.grounded, dt * slow) : null;
        if (!animation.place) belt = null;
        else {
          const flat = belt?.ground ?? { ...ground, blocks: [], earth: () => m.y };
          belt ??= { m: standing({ x: m.x, y: m.y, z: FROM }, 0), w: walkerAt(standing({ x: m.x, y: m.y, z: FROM }, 0), flat, model, WHO), ground: flat };
          const steered = placed && tilt > 0;
          if (!steered) MOVES.sprint = Math.max(s.sprint, animation.speed);
          const pace = animation.speed > MOVES.run ? 'sprint' : 'run';
          const k = animation.speed / MOVES[pace];
          const on = moved(driven(belt.m, belt.w), steered ? input : { ...input, x: Math.sin(belt.m.facing) * k, z: Math.cos(belt.m.facing) * k, pace }, flat, dt * slow, 1, 'empty');
          belt = { m: on, w: walked(belt.w, on, flat, dt * slow), ground: flat };
        }
      }
      // The gate: what its dialling came to, its vortex kept clear of, stepped through.
      if (g.news.current) say(g.news.current, now + SAID);
      g.news.current = null;
      if (now > said.until) say('');
      cut?.lap('Hints and the camera');
      // (What the keys do beside the DHD: in the view's bottom right corner, as the map has it; what happens is said in its middle.)
      // (Or what it does to the puddle jumper looked at, its ramp, its door, a seat: jumperHere.ts doesTo.)
      const shipSays = parked ? shipHintNow : '';
      // (In a pilot's seat, its power's key too: binds.ts.)
      const powerKey = binds.buttons.power.find((p) => p.kind === 'key');
      const powerRow = pilots && ship && powerKey ? [{ how: 'Press' as const, key: codeName(powerKey.code), pad: 'Y', what: ship.on ? 'to power down' : 'to power up' }] : [];
      // (Its mode's key as it is ready: back to hover in flight, flight from 7 m up.)
      const modeKey = binds.buttons.mode.find((p) => p.kind === 'key');
      const modeReady = pilots && ship?.on && modeKey && (ship.flies || (!ship.touching && heightOver(ship, radioAt) >= FLIGHT.high.from));
      if (modeReady && ship) powerRow.push({ how: 'Press' as const, key: codeName(modeKey.code), pad: 'Left stick pressed', what: ship.flies ? 'for hover mode' : 'for flight mode' });
      // (Seated, the key to hold to stand up, its mark filling as it is held: binds.ts `leave`.)
      const leaveKey = binds.buttons.leave.find((p) => p.kind === 'key');
      const leavePad = binds.buttons.leave.find((p) => p.kind === 'button');
      const leaveRow = sitting && sitting.t >= 1 && shipLanded && leaveKey ? [{ how: 'Hold' as const, key: codeName(leaveKey.code), pad: leavePad ? sourceName(leavePad) : codeName(leaveKey.code), what: 'to stand up' }] : [];
      hintList.current?.style.setProperty('--held', Math.min(1, leaveHeld / LEAVE_HOLD).toFixed(2));
      // (Or flying freely clear of every body's edge, Supercruise: docs/real-sky-plan/10 phase 6.)
      const cruiseHints: Hint[] = !free
        ? []
        : cruise
          ? [
              { how: 'Hold', key: 'W or S', pad: 'a trigger', what: 'for more or less of it' },
              { how: 'Press', key: 'J', pad: 'X', what: 'to drop out of Supercruise' },
            ]
          : cruiseCan
            ? [{ how: 'Press', key: 'J', pad: 'X', what: 'to go into Supercruise' }]
            : [];
      hint(shipSays || powerRow.length || leaveRow.length ? [...powerRow, ...leaveRow, ...(shipSays ? [{ how: 'Press' as const, key: keyName(useKey), pad: 'X', what: `to ${shipSays.charAt(0).toLowerCase()}${shipSays.slice(1)}` }] : [])] : atKeys && !held && !dhd.points ? dhdHints({ eyes, idle, aimed: dhd.aimed, use: keyName(useKey) }) : cruiseHints);
      const ms = wormhole?.vortex?.clear ? serverNow() - wormhole.vortex.at : -1;
      if (ms > 0 && gateHere() && caught(chartOf(m), CENTRE, ms, ownOf(wormhole!.vortex!.at, VORTEX_DEFAULTS))) {
        g.dialler?.say('death');
        say('The kawoosh caught you. Only your boots would be left.', now + 5000);
        m = start(1.6, 13);
        w = null;
        rig = rigAt(chartOf(m));
      }
      const touch = () => {
        const [x, y] = [(m.x - shift.x) / HORIZON_RADIUS, (m.y + 1.1 - CENTRE) / HORIZON_RADIUS];
        ripples = [...ripples.filter((v) => now - v.at < WAVE_SECONDS * 1000), { x, y, at: now }].slice(-MAX_WAVES);
      };
      // (Through his eyes, as it fills the view: they would be past it before he is. Going in: not as he comes out of it.)
      if (!passes && gateHere() && wormhole?.ready && Math.abs(m.x - shift.x) < 2.4 && before > shift.z && m.z < before && m.z < shift.z + 0.12 + COMES.eyes * rig.eyes) {
        touch();
        // (A wormhole goes one way: into one that came from elsewhere, nobody is put back together. To another world: the tunnel, voyage.ts.)
        const lost = g.gate?.direction === 'inbound';
        const leaves = !lost && !!g.to && g.to.seed !== SEED;
        if (leaves) [leavesFor, goesIn] = [{ to: g.to!, aside: Math.max(-1.4, Math.min(1.4, m.x - shift.x)) }, way];
        else g.dialler?.say('travelWormhole');
        if (lost) say('A wormhole only goes one way. Nobody comes back from the wrong end of it.', now + 5000);
        passes = { for: 0, out: false, lost, leaves };
      }
      // Into its back: the end of him, as in the game.
      if (!passes && gateHere() && wormhole?.ready && Math.abs(m.x - shift.x) < 2.4 && before <= shift.z && m.z > shift.z - 0.12 && m.vz > 0.05) {
        touch();
        g.dialler?.say('travelWormhole');
        say('You went into the event horizon from behind. Nobody comes back from that.', now + 5000);
        passes = { for: 0, out: false, lost: true };
      }
      if (passes && !passes.leaves) {
        passes.for += dt;
        // (A gate that leads nowhere one can go: he comes back out of it.)
        if (passes.lost && !passes.out && passes.for > THROUGH.in) {
          m = start(1.6, 13);
          w = null;
          rig = rigAt(chartOf(m));
          passes.out = true;
        }
        if (!passes.out && passes.for > THROUGH.in) {
          const x = Math.max(-1.4, Math.min(1.4, -(m.x - shift.x)));
          m = start(x, 2.4, 0);
          w = null;
          rig = { ...rigAt(chartOf(m)), yaw: Math.PI, yawTo: Math.PI, far: 1.8 };
          touch();
          passes.out = true;
        }
        if (passes.for > THROUGH.in + THROUGH.out) passes = null;
      }
      if (dark.current) dark.current.style.opacity = String(!passes || passes.leaves ? 0 : passes.out ? 1 - smooth(0, THROUGH.out, passes.for - THROUGH.in) : smooth(0, THROUGH.in, passes.for));
      const doing_: GateNow = { ...motionAt(g.motion, now), lit: g.moves.lit, lockLit: g.moves.lockLit, passage: wormhole?.passage ?? null, vortex: wormhole?.vortex ?? null, ripples, ms: serverNow(), horizon: HORIZON_DEFAULTS, look: VORTEX_DEFAULTS, dhd: { ...g.look, down: dhd.down }, exposure: 1 };
      // (Seated, the camera on his eyes where they are, as low as he sits: the rig puts them so high over whom it follows.)
      // (Seated, the jumper his frame: what of him is posed level turned with it as it is tilted.)
      const shipTilt = (sitting || aboard) && parked?.m ? tiltOf(parked) : null;
      const eyesPosed = sitting && w ? pointOf(w, BONE.head, EYES) : null;
      const eyesNow = eyesPosed && shipTilt ? tilted(shipTilt, eyesPosed, shift) : eyesPosed;
      // (His eyes in the jumper's own frame once sat, the jumper at rest: the view from his seat goes with it as it flies.)
      if (sitting && eyesPosed && sitting.t >= 1 && !sitting.eye && parked) sitting.eye = intoShip(levelOf(parked), [eyesPosed[0] - shift.x, eyesPosed[1], eyesPosed[2] - shift.z]);
      const who = eyesNow ? chartOf({ x: eyesNow[0], y: eyesNow[1] - s.eyes, z: eyesNow[2] }) : chartOf(m);
      const speed = Math.hypot(m.vx, m.vz);
      // (The map's ground as high as its wheel asks, eased there.)
      if (!groundHigh.current || groundHigh.current.from !== s.mapFar) groundHigh.current = { to: s.mapFar, now: s.mapFar, from: s.mapFar };
      groundHigh.current.now = easedHigh(groundHigh.current.now, groundHigh.current.to, dt);
      const sMap = { ...s, mapFar: groundHigh.current.now };
      // The ground's view moved by hand, going back to him when asked (and as the map shuts); as far as the rig is up at its map.
      const pan = panNow.current;
      if (pan.homing) {
        const k = Math.exp(-dt * 7);
        [pan.x, pan.z] = [pan.x * k, pan.z * k];
        if (Math.hypot(pan.x, pan.z) < 0.5) [pan.x, pan.z, pan.homing] = [0, 0, false];
      }
      if (Math.hypot(pan.x, pan.z) > 5 !== pannedNow.current) setPanned((pannedNow.current = !pannedNow.current));
      rig = rigged(rig, sMap, { ...who, vx: m.vx, vz: m.vz, facing: Math.hypot(m.goX, m.goZ) > 0.05 ? Math.atan2(m.goX, m.goZ) : m.facing, sprints: dashes && speed > 4, crouches: m.crouched }, free ? { ...ask, way: 0, turn: 0, drag: { x: 0, y: 0 } } : ask, wormhole && gateHere() ? pastDisc(who.z) : heightAt, dt, shipStops);
      if (free && craft) {
        // The free camera (flight.ts): it turns about its own axes and goes straight wherever it looks, never carried round the planet; the wheel
        // and the triggers its speed, sprinting five times as fast; its view narrower or wider, rolled, levelled when asked.
        // (Out in space (space.ts, docs/real-sky-plan/10 phase 6): kept still among the stars from the body whose pull holds it; where that is in the
        // planet's frame as the sky has the planet turned now.)
        const heavens = heavensFor(beat);
        const bodies = bodiesOf(heavens, RADIUS);
        if (far) craft = craftFrom(heavens, bodies, far);
        // (Supercruise, J or X: in, clear of every body's edge; out again.)
        if (ask.cruise || (key.pressed && key.pad)) {
          const near = withinEdge(bodies, craft.at);
          if (cruise) {
            cruise = null;
            say('Out of Supercruise.', now + 2500);
          } else if (near) say(`Too near ${nameOf(near)} for Supercruise: out past ${told_(edgeOf(near) - near.radius)} over it first.`, now + 3500);
          else {
            cruise = { speed: Math.max(CRUISE_LEAST, flies), throttle: CRUISE_THROTTLE };
            say('Supercruise.', now + 2500);
          }
        }
        if (cruise) cruise.throttle = Math.min(1, Math.max(0, cruise.throttle - 0.1 * ask.wheel + 0.5 * (ask.faster - way.z) * dt));
        else if (ask.wheel || ask.faster) {
          paceNow.current = Math.min(FLIES[1], Math.max(FLIES[0], paceNow.current * (paceNow.current > 2000 ? 1.35 : 1.18) ** -ask.wheel * 8 ** (ask.faster * dt)));
          setPace(Math.round(paceNow.current));
        }
        if (ask.zoom) {
          flyingNow.current = Math.min(FLYING_WIDE[1], Math.max(FLYING_WIDE[0], flyingNow.current * s.zoom ** (-ask.zoom * dt)));
          setFlyingWide(Math.round(flyingNow.current * 2) / 2);
        }
        // (Looking round as slowly as the view is narrow: through a telescope, a stick's push goes as far on the screen as in a wide view.)
        const narrow = Math.min(1, flyingNow.current / 60);
        const yaw = (((ask.turn * s.turn * Math.PI) / 180) * dt - ask.drag.x * 0.004 * s.mouse) * narrow;
        const pitch = (ask.drag.y * 0.004 * s.mouse - ((ask.way * s.turnUp * Math.PI) / 180) * dt) * (s.invert ? -1 : 1) * narrow;
        const roll = ((ask.roll * s.roll * Math.PI) / 180) * dt;
        const ground = craft.at.map((c) => c / Math.hypot(...craft!.at)) as unknown as V3;
        craft = turned(craft, yaw, pitch, roll, s.horizon ? ground : null);
        if (ask.level) levelUntil = now + LEVELLING[0];
        if (now < levelUntil) craft = levelled(craft, 1 - Math.exp(-dt / LEVELLING[1]));
        // (How near the ground is, or a moon: it never goes faster than so much of that a second, unless told it may.)
        const at = flyerOf(craft);
        const under = flatAt(at.up);
        const from = at.up.map((c, i) => c * (RADIUS + at.y) - (i === 1 ? RADIUS : 0)) as unknown as V3;
        const near = Math.min(at.y - groundUnder(under.x, under.z), ...globe.moons.map((m) => Math.hypot(...m.at.map((c, i) => c - from[i]!)) - m.radius));
        const top = s.slows ? Math.min(LIGHT, Math.max(NEAR_GROUND, OF_HEIGHT * Math.abs(near))) : LIGHT;
        if (cruise) {
          // (In Supercruise: straight ahead, its speed growing towards its throttle's share of the most it may go here; out of it at a body's edge,
          // never into it, at the free camera's own pace.)
          cruiseNow = mostAt(bodies, craft.at, craft.ahead);
          cruise.speed = cruised(cruise.speed, cruise.throttle * cruiseNow.most, dt);
          flies = cruise.speed;
          craft = flown(craft, [0, 0, flies * dt]);
          const edge = withinEdge(bodies, craft.at);
          if (edge) {
            const off = craft.at.map((c, i) => c - edge.at[i]!);
            const k = (1.0001 * edgeOf(edge)) / Math.hypot(...off);
            craft = { ...craft, at: edge.at.map((c, i) => c + off[i]! * k) as unknown as V3 };
            cruise = null;
            say(`Out of Supercruise, by ${nameOf(edge)}.`, now + 3500);
          }
        } else {
          cruiseNow = null;
          flies = Math.min(top, paceNow.current * (way.pace === 'sprint' ? 5 : way.pace === 'walk' ? 0.3 : 1));
          const go = flies * dt;
          craft = flown(craft, [way.x * go, ((way.jump ? 1 : 0) - (way.crouch ? 1 : 0)) * go, -way.z * go]);
        }
        // (Never under the ground if told so, nor out past the system's reach (space.ts reachOf). Down to it, a hair over it (FLY_LEAST): 1.2 m over it till the owner's request, 2026-12-13.)
        let f = flyerOf(craft);
        const { x, z } = flatAt(f.up);
        // (Over the ground as it is drawn near, its finest pieces' (land.ts groundAt): the land's formula is a decimetre or two off them in places.)
        const least = Math.max(groundUnder(x, z), groundAt(x, z)) + FLY_LEAST + (NEW_TERRAIN ? 0 : LOW_AFAR * smooth(0.6 * MADE, MADE, Math.hypot(x, z)));
        if (s.over && f.y < least) {
          craft = atHeight(craft, least);
          f = flyerOf(craft);
        }
        // (In play, within its own world's sphere too: the other worlds by ship alone; `&roam`, a tool's word, out to the system's reach, docs/real-sky-plan/10
        // phase 9.)
        const reached = withinReach(bodies, craft.at);
        const kept = ROAM ? reached : withinSphere(reached, heavens.home.sphere);
        if (kept !== craft.at) {
          craft = { ...craft, at: kept };
          f = flyerOf(craft);
        }
        // (Past FAR_FROM of its radii, kept still among the stars from the next beat on; and whether Supercruise may be gone into here.)
        far = isFar(craft.at, RADIUS, far !== null) ? farFrom(heavens, bodies, craft) : null;
        const following = cameSpace ? (cameBy!.follow?.() ?? null) : null;
        if (following) {
          cameFollowed = true;
          // (The world ahead, made as the ship nears it, the ship not its own yet: where the world it leaves has it, as fast, its view as wide.)
          far = { of: 'home', at: following.at, ahead: following.ahead, up: following.up };
          craft = craftFrom(heavens, bodies, far);
          f = flyerOf(craft);
          far = isFar(craft.at, RADIUS, true) ? farFrom(heavens, bodies, craft) : null;
          cruise = following.cruise && { ...following.cruise };
          flies = following.flies;
          paceNow.current = following.pace;
          flyingNow.current = following.wide;
        } else if (ROAM) nearing(craft.at, craft.ahead, craft.up, ask.view, heavens, bodies, () => ({ flies, pace: paceNow.current, cruise: cruise && { ...cruise }, wide: flyingNow.current }));
        cruiseCan = !withinEdge(bodies, craft.at);
        flyer = { up: f.up, y: f.y, yaw: f.yaw, pitch: f.pitch };
        free = { x, z, yaw: f.yaw, pitch: f.pitch, level: 0.5, y: f.y, roll: f.roll };
      }
      // Elsewhere on the planet it is another hour: the sun is higher there, or it is night. (Walking there too, the planet terrain's.)
      whereNow.current = free && flyer ? flyer.up : wayTo(him_.x, him_.z);
      // (Or the jumper's, flown: where it is from the planet's middle, docs/jumper-plan/12 phase 1.)
      const shipAt = !free && ship && sitting ? (aloft ? aloft.p : (((up: V3) => up.map((c) => c * (RADIUS + ship!.at[1])) as unknown as V3)(wayTo(ship.at[0], ship.at[2])))) : null;
      eyeNow.current = { time, at: free && craft ? craft.at : shipAt, high: free && flyer ? flyer.y : shipAt && ship ? ship.at[1] : 0 };
      // The map's own views (MapScreen.tsx), drawn as the free camera's for this beat: from the planet down to the ground or back up (dive.ts), first
      // where it sees the planet as the map draws it, the map fading over it; or the ground from over the free camera.
      const level = mapNow.current;
      const realFree = free;
      /** The ground's view: over the free camera when flying, else the rig's own at its map; and how wide it sees, degrees. */
      const [px, pz] = [pan.x * rig.map, pan.z * rig.map];
      /** His view at the map moved by hand, as high over the land it looks at as over his. */
      const withPan = <E extends { x: number; y: number; z: number }>(e: E): E =>
        px || pz ? { ...e, x: e.x + px, z: e.z + pz, y: Math.max(groundUnder(e.x + px, e.z + pz) + 10, e.y + groundUnder(who.x + px, who.z + pz) - groundUnder(who.x, who.z)) } : e;
      const groundView = (): Craft => {
        if (!free || !flyer) return craftOf(flyerAt(withPan(eyeFor(rig, sMap, heightAt))), 0);
        const [x, z] = [free.x + pan.x, free.z + pan.z];
        return craftOf({ ...flyer, up: wayTo(x, z), y: groundUnder(x, z) + groundHigh.current!.now, pitch: (s.mapTilt * Math.PI) / 180 }, 0);
      };
      const groundWide = free ? flyingNow.current : wide + widened(rig, s) + eyesWider * rig.eyes;
      const fadeMaps = (k: number) => void (mapHooks.layer.current && (mapHooks.layer.current.style.opacity = k.toFixed(3)));
      let dived: Craft | null = null;
      const d = diveNow.current;
      if (d) {
        const basis = gateBasis(planet().place.latitude, planet().place.facing);
        // (The map's last picture of the planet; none where it drew it too small to go by.)
        const shot = shotNow.current && shotNow.current.shot.r > 20 ? shotNow.current.shot : null;
        const top = shot ? handoff(shot, basis, groundWide, size.w, size.h, RADIUS) : overhead(whereNow.current, basis.axis, ORBIT_HIGH * RADIUS, RADIUS);
        const t = performance.now() - d.start;
        if (d.dir === 'down') {
          const fade = d.from ? 0 : FADE_MS;
          if (t < fade) {
            dived = top;
            fadeMaps(1 - eased(t / fade));
          } else {
            d.from ??= top;
            if (!d.gone) {
              d.gone = true;
              setKeepMaps(false);
            }
            const u = (t - fade) / DIVE_MS;
            if (u < 1) dived = between(d.from, groundView(), u, RADIUS, DIVE_TURN);
            else stopDive();
          }
        } else {
          d.from ??= groundView();
          if (t < CLIMB_MS) {
            dived = between(d.from, top, t / CLIMB_MS, RADIUS, CLIMB_TURN);
            fadeMaps(0);
          } else if (t < CLIMB_MS + RISE_FADE_MS) {
            dived = top;
            fadeMaps(eased((t - CLIMB_MS) / RISE_FADE_MS));
          } else {
            fadeMaps(1);
            stopDive();
          }
        }
      }
      diveCraft.current = dived;
      if (dived) {
        seenAs = [free, flyer, craft];
        const f = flyerOf(dived);
        flyer = { up: f.up, y: f.y, yaw: f.yaw, pitch: f.pitch };
        free = { ...flatAt(f.up), y: f.y, yaw: f.yaw, pitch: f.pitch, level: 0.5, roll: f.roll };
      } else if (level === 'ground' && free && flyer) {
        seenAs = [free, flyer, craft];
        const [x, z] = [free.x + pan.x, free.z + pan.z];
        const y = groundUnder(x, z) + groundHigh.current.now;
        const pitch = (s.mapTilt * Math.PI) / 180;
        flyer = { ...flyer, up: wayTo(x, z), y, pitch };
        free = { ...free, x, z, y, pitch, roll: 0 };
      }
      const away = free && flyer ? { up: flyer.up, y: flyer.y, x: free.x, z: free.z } : !origin.atGate ? { up: wayTo(him_.x, him_.z), y: m.y, x: him_.x, z: him_.z } : null;
      const afar = away && gateOff(away.up) > 5000 ? away : null;
      if (afar) {
        if (there?.of !== home_ || (afar.y < 300_000 && Math.hypot(...there.up.map((c, i) => c - afar.up[i]!)) > ANEW * Math.max(1, (afar.y - groundUnder(afar.x, afar.z)) / 5000))) there = { up: afar.up, of: home_, sky: skyAt(time, weather, { up: afar.up, was: home_ }) };
      }
      let sky = afar && there ? skyPlaced(there.sky, beat, afar.up) : skyPlaced(home_, beat);
      // (In its pilot's seat while it is powered or moves: from his eyes, turned as the jumper is: its nose ahead, its roll his.)
      // (Seated in the far view: round the jumper, from behind it as it turns, level; never under the ground.)
      let piloted: { x: number; y: number; z: number; yaw: number; pitch: number; roll: number; level: number } | null = null;
      if (sitting && sitting.t >= 1 && parked && ship && ask.view === 'far') {
        // (Back behind it by itself as it goes ahead, once not moved round for a moment: jumperFly.ts orbitBack.)
        const ahead = dotV(ship.v, waysIn(ship.q).nose);
        Object.assign(orbit, orbitBack(orbit, ahead, (performance.now() - orbitMoved) / 1000, dt));
        // (Chasing it from behind as it turns, yaw, pitch and roll, a little after it, pushed back as it speeds up: jumperFly.ts followed.)
        chase = followed(chase, ship, roundAndDown(orbit.yaw, orbit.pitch), gravityHere() * G, dt, FOLLOWS.chase, inertia);
        const v = waysIn(chase.q);
        // (Round a point over it: it shows a little low in the view, the owner, "the camera should rotate around the jumper a bit higher, making the jumper
        // appear a bit lower on screen".)
        const [cx, cy, cz] = outOfShip(parked, [0, ORBIT_OVER, 0]);
        const [x, z] = [cx - v.nose[0] * orbit.far + chase.shove[0], cz - v.nose[2] * orbit.far + chase.shove[2]];
        const y = Math.max(cy - v.nose[1] * orbit.far + chase.shove[1], groundAt(x, z) + 1);
        piloted = { x, y, z, ...eyeTurn(v.nose, [-v.port[0], -v.port[1], -v.port[2]]), level: 0.5 };
        cockpit = null;
      } else if (sitting?.eye && parked && ship && (ship.on || !ship.asleep) && rig.eyes > 0.5) {
        // (From his eyes, the jumper's turn and speeding up felt, very faintly.)
        cockpit = followed(cockpit, ship, [1, 0, 0, 0], gravityHere() * G, dt, FOLLOWS.cockpit, inertia);
        const v = waysIn(cockpit.q);
        const along = ([a, b, c]: readonly [number, number, number]): V3 => [v.port[0] * a + v.up[0] * b + v.nose[0] * c, v.port[1] * a + v.up[1] * b + v.nose[1] * c, v.port[2] * a + v.up[2] * b + v.nose[2] * c];
        const [ex, ey, ez] = outOfShip(parked, sitting.eye);
        // (His head turned from ahead, in the jumper's own frame: its nose +z, its port +x.)
        const [hy, hp] = [head.yaw, head.pitch];
        const ahead = along([-Math.sin(hy) * Math.cos(hp), -Math.sin(hp), Math.cos(hy) * Math.cos(hp)]);
        const right = along([-Math.cos(hy), 0, -Math.sin(hy)]);
        piloted = { x: ex + cockpit.shove[0], y: ey + cockpit.shove[1], z: ez + cockpit.shove[2], ...eyeTurn(ahead, right), level: 0.5 };
        chase = null;
      } else [chase, cockpit] = [null, null];
      // (Its target: how far to its surface and how fast it closes on it, on its HUD (phase 3); marked on its windshield as Elite Dangerous does, from his
      // eyes, on its glass only (phase 2): docs/jumper-plan/13-nav.md, navMark.ts.)
      // (Set or let go on the star system map, its body's card, as with the nav's crosshair.)
      if (navTargetAsk.current) [nav.target, navTargetAsk.current] = [navTargetAsk.current.target, null];
      navTargetNow.current = nav.target;
      let markNow: MarkShow | null = null;
      let targetWords: readonly [string, string] | null = null;
      const marked = nav.target && parked && ship?.on && shipAt ? targetOf(heavensFor(beat), nav.target, RADIUS) : null;
      if (marked && nav.target && parked && ship && shipAt) {
        const to = marked.at.map((c, i) => c - shipAt[i]!) as unknown as V3;
        const far = Math.max(0, Math.hypot(...to) - marked.radius);
        if (navClose?.id !== nav.target) navClose = { id: nav.target, at: now, far, closing: 0 };
        else if (now - navClose.at > 500) navClose = { id: nav.target, at: now, far, closing: (navClose.far - far) / ((now - navClose.at) / 1000) };
        targetWords = markWords(navList?.find((row) => row.id === nav.target)?.name ?? '', far, navClose.closing);
        // (Its way, from the land's frame where it is to the chart's, then the jumper's own; his eyes in it, as its glass is drawn, unlifted.)
        if (cockpit && piloted) {
          const way = intoShip(parked, outOf(frameAt(wayTo(ship.at[0], ship.at[2])), to), true);
          const seen = intoShip(parked, [piloted.x, piloted.y, piloted.z]);
          const eye: V3 = [seen[0], seen[1] - shipLook.lift, seen[2]];
          // (Where he looks, his head turned, in the jumper's own frame: its nose +z, its port +x.)
          const look: V3 = [-Math.sin(head.yaw) * Math.cos(head.pitch), -Math.sin(head.pitch), Math.cos(head.yaw) * Math.cos(head.pitch)];
          const mark = markOf(eye, way, look, viewHalf);
          markNow = mark && { mark, words: targetWords, eye, wide: viewHalf * MARK_SHARE };
        }
      } else if (!nav.target) navClose = null;
      // (From high up, every body where it is from the eye: the sun as big and as bright as it is there, its other suns, its other planets, the planet
      // itself as they are far out: docs/real-sky-plan/10 phase 6, world.ts skyFrom.)
      // (The jumper's eye high up seen from as the free camera's is: docs/jumper-plan/12 phase 1.)
      const shipHigh = !free && piloted && piloted.y - groundUnder(piloted.x, piloted.z) > JUMPER_ALOFT ? { ...piloted, up: wayTo(piloted.x, piloted.z) } : null;
      if ((free && flyer && flyer.y > ORBIT_FROM) || (shipHigh && shipHigh.y > ORBIT_FROM)) {
        const [up, y] = free && flyer ? [flyer.up, flyer.y] : [shipHigh!.up, shipHigh!.y];
        sky = { ...sky, ...skyFrom(heavensFor(beat), up.map((c) => c * (RADIUS + y)) as unknown as V3, afar?.up ?? UP) };
      }
      const walking = bobEye(withPan(eyeFor(rig, sMap, heightAt, ask.back, shipStops)), bob, m.facing, headBob * rig.eyes);
      // (Aboard on foot, his view turned with it as it is tilted, as he is: jumperFly.ts tiltOf.)
      const own = free ?? piloted ?? (aboard && !sitting && shipTilt ? tiltedEye(shipTilt, walking) : walking);
      // (Over the DHD's dial, or on its way there and back; its key held, turned a little after the mouse.)
      // (Diving, as wide as the ground's view it goes to or comes from.)
      const { eye, focal, reaches, dial, stays } = dhd.see(own, Math.min(size.h, size.w * 0.95) / 2 / Math.tan(((dived ? groundWide : free ? flyingNow.current : wide + widened(rig, s) + eyesWider * rig.eyes) * Math.PI) / 360), size, dt, { eyes: rig.eyes > 0.5, there: origin.atGate, flies: !!free });
      viewHalf = Math.atan(Math.min(size.w, size.h) / 2 / focal);
      // (The grounds of the planets drawn big enough to be seen on, once the land round is loaded: docs/real-sky-plan/10 phase 6, world.ts askShownGrounds.)
      if (mapReady) askShownGrounds(sky.planets ?? [], focal);
      if (stays) rig = { ...rig, yaw: rig.yaw + stays[0], yawTo: rig.yawTo + stays[0], pitch: rig.pitch + stays[1], pitchTo: rig.pitchTo + stays[1] };
      lastEye = eye;
      // (Its drive's moments heard as they come: powered on, its pods setting off out or in: lib/ambience/craftShots.ts.)
      if (ship) for (const shot of craftShots(shipHeard, ship)) audio.craftPlay(shot);
      shipHeard = ship ? { on: ship.on, pods: { speed: ship.pods.speed } } : { on: false, pods: { speed: 0 } };
      // The ear where the camera is (lib/spatial/: the gate placed, the land's echoes, the air at that height), a few times a second.
      if (now - heardAt >= HEAR_EVERY) {
        heardAt = now;
        const h = hearingAt(eye, model ? chartOf(m) : null);
        ear.current = h;
        audio.hear3d(h);
        // (Its drive as it runs, the same wherever the ear is: powered, its power come up, its pods, its throttle; muffled with the eye in it:
        // lib/ambience/craft.ts.)
        const inside = !!ship && !!parked && cabinFor(parked, { cockpit: 0, aft: 0 }, eye).share > 0.5;
        audio.setCraft(ship ? { on: ship.on, drive: ship.drive, pods: ship.pods.at, throttle: throttle.set, inside, aloft: !ship.touching, speed: Math.hypot(...ship.v), flight: ship.flies } : null);
      }
      const inside = !free && rig.far < 0.6 && rig.map < 0.02;
      // (Diving down to him or up from him on foot, the land kept made round him: nothing made again at the bottom.)
      // (The ground's view moved by hand: the land made round where it looks.)
      const round = free && !(dived && !realFree) ? { x: free.x, y: groundUnder(free.x, free.z), z: free.z } : shipHigh ? { x: shipHigh.x, y: groundUnder(shipHigh.x, shipHigh.z), z: shipHigh.z } : (px || pz) && !dived ? { x: who.x + px, y: groundUnder(who.x + px, who.z + pz), z: who.z + pz } : who;
      const high = free ? free.y - round.y : shipHigh ? shipHigh.y - round.y : 0;
      // How much of him is there: none through his own eyes, none over the dial if he stands before it.
      const shown = ((from: number) => (dial ? from + ((inTheWay(dial, DHD_AT, who) ? 0 : 1) - from) * smooth(0.25, 0.7, reaches) : from))(inside ? 0 : 1);
      const over = nodesCanvas.current;
      if (nodesShown && over) {
        if (over.width !== size.w || over.height !== size.h) Object.assign(over, { width: size.w, height: size.h });
        const ctx = over.getContext('2d');
        if (ctx) nodes.draw(ctx, eye, size.w, size.h, focal, nearer(lodOf(detail), t_?.share ?? 1));
      }
      // (A program that will never compile: said in the page, once.)
      if (r.broken) setError(r.broken);
      // His flashlight: the lamp on his vest, its beam where he looks, or where he faces from behind him (torch.ts); its switch heard where it is.
      const lamp: V3 = w ? (([x, y, z]: V3): V3 => [x - shift.x, y, z - shift.z])(pointOf(w, BONE.upperChest, TORCH.onBody)) : [who.x, who.y + TORCH.onBody[1], who.z];
      beam = easedBeam(beam, beamOf(lamp, eye, m.facing, rig.eyes > 0.5), dt);
      if (switched) sayCue({ kind: 'switch', who: '', figure: WHO, x: lamp[0], y: lamp[1], z: lamp[2], behind: lamp[2] < 0, surface: 'soil', wet: 0, force: 0.3, side: 1, vx: m.vx, vz: m.vz, n: ++clicks });
      // (From outside it, the jumper's HUD low in the view: what is said goes up over it, camera.css.)
      if (stage.current) {
        stage.current.dataset.hud = hudNow && shown > 0 ? 'below' : '';
        const top = `${Math.round(onScreenTop(size.w, size.h))}px`;
        if (stage.current.style.getPropertyValue('--hud-top') !== top) stage.current.style.setProperty('--hud-top', top);
      }
      cut?.lap('Scene: its view');
      // (The small moons near as the rocks they are, from out of its air: placed from the jumper flown, else from the eye. docs/real-sky-plan/11 phase 3.)
      const eyeUp = wayTo(eye.x, eye.z);
      const eyeLand = eyeUp.map((c) => c * (RADIUS + eye.y)) as unknown as V3;
      const rockAnchor = aloft && ship && !free ? { land: aloft.p, chart: ship.at, frame: frameAt(unitOf(aloft.p)) } : { land: eyeLand, chart: [eye.x, eye.y, eye.z] as V3, frame: frameAt(eyeUp) };
      const rocks = eye.y > ROCKS_OVER * BODY.scaleHeight * 1000 ? rocksSeen(heavensFor(beat), eyeLand, rockAnchor) : [];
      // (The drawing's origin: far from the page's own, the eye's place, what is near it given from there. farOrigin.ts.)
      const drawnFrom = originFor(eye);
      r.draw({
        rocks,
        // (Made ahead, unseen: the eye as open as the page the ship leaves has it, till it takes the ship; then its own: docs/real-sky-plan/11 phase 5.
        // &eye=11.1, held so open, to set two pages' drawings side by side.)
        eyeHeld: cameByShip ? (cameBy!.follow?.()?.seen ?? null) : asked.has('eye') ? number('eye', 1) : null,
        // (A moon's land from high up lit as its dust is, as the other pages' ball of it.)
        dust: DUST,
        // (The galaxy's own stars round the system, worked out once: docs/real-sky-plan/12.)
        galaxy: galaxySky(),
        // (Away from the gate's country the land and its air are the planet's own even near the ground.)
        detail,
        tint: tinted,
        freeze: frozen,
        grid: gridded,
        aloft: free && flyer ? { up: flyer.up, y: free.y, high, space: Math.max(spaceAt(high), 1 - homeAt(Math.hypot(round.x, round.z))), globe } : shipHigh ? { up: shipHigh.up, y: shipHigh.y, high, space: Math.max(spaceAt(high), 1 - homeAt(Math.hypot(round.x, round.z))), globe, near: 0.08 } : null,
        width: size.w,
        height: size.h,
        // (At the share of the window's resolution the Graphics ask for: detail.ts `scale`.)
        dpr: Math.min(2, window.devicePixelRatio || 1) * detail.scale,
        eye,
        focal,
        who: free ? { x: free.x, y: -9999, z: free.z } : who,
        round,
        up: free ? 1 : 0.35,
        // (The jumper high up drawn from above as the free camera is, its cockpit near: docs/jumper-plan/12 phase 1.)
        close: !free && !shipHigh && (rig.far < 3.4 || reaches > 0) && rig.map < 0.02,
        eyes: shown <= 0,
        there: shown,
        map: free ? 0.5 : rig.map,
        model,
        // (Far out, his bones given from the drawing's origin, the eye's place: else 32-bit numbers tear him apart. farOrigin.ts; the owner: "the character
        // basically bugged out (coordinates issue probably)", then "switch the reference to the ship itself so it becomes 0,0,0".)
        skin: (sitting || aboard) && w && shipTilt ? tiltedSkin({ ...shipTilt, at: fromIt(shipTilt.at, drawnFrom) }, skinFrom(w, drawnFrom), shift) : ((k) => (k ? skinFrom(k, drawnFrom) : null))(belt?.w ?? w),
        origin: drawnFrom,
        from: belt ? belt.m.z - who.z : shift.z,
        aside: belt ? belt.m.x - who.x : shift.x,
        light: sky.light,
        wind: sky.wind,
        sky,
        globe,
        gate: doing_,
        // (The jumper's headlight in its stead while it is on: jumperHere.ts HEADLAMP, from its lens along its beam.)
        torch: headLit && parked ? { at: outOfShip(parked, [HEADLIGHT.at[0], HEADLIGHT.at[1] + STANDS, HEADLIGHT.at[2]]), to: outOfShip({ ...parked, at: [0, 0, 0] }, HEADLIGHT.way), seen: 1, lamp: HEADLAMP } : torchLit ? { at: lamp, to: beam, seen: 1 } : null,
        now,
        colors: COLORS,
        jumper: parked ? { parked, look: shipLook, presses: !ship || heightOver(ship, groundAt) < 0.3, flies: !!ship?.on, hud: hudNow ? { data: targetWords ? { ...hudNow, target: targetWords } : hudNow, show: { since: (now - hudOn) / 1000, off: ship?.on ? null : (now - hudOff) / 1000 } } : null, sky: airOver(airHere(), parked.at[1] - radioAt(parked.at[0], parked.at[2])), out: !!aloft, sun: shipSun, mark: markNow, nav: navOn && sitting ? { show: { rows: navList ?? [], scroll: nav.scroll, hover: nav.hover, picked: nav.picked, target: nav.target, here: navHere.id, card: nav.picked ? (navCard?.card ?? null) : null } } : null } : null,
      });
      cut?.lap('After the scene');
      // (The view turns white from this very picture on. The next one is kept for the tunnel: taking it holds Firefox up for some 25 ms, which would hold the white
      // up; the tunnel breaks it into pieces, so no larger than it needs. This page's world is gone a moment later.)
      if (takes) {
        takes = false;
        const c = canvas.current!;
        const trips = voyages();
        const small = Math.min(1, SEEN / Math.max(1, c.width));
        createImageBitmap(c, small < 1 ? { resizeWidth: Math.round(c.width * small), resizeHeight: Math.round(c.height * small) } : {}).then((p) => trips.picture(p), () => trips.picture(null));
      }
      if (leavesFor) {
        const { to, aside } = leavesFor;
        [leavesFor, takes] = [null, true];
        const { settings } = useStore.getState();
        // (A world one came to by a trip is a frame with a sound of its own, gone in a moment: let go of first, or it would end in a click.)
        if (cameBy) audio.hold(true);
        voyages().depart({ from: gateOfSeed(SEED), to: to.address, seed: to.seed, aside, handed: { ...latest.current.kept, view: ask.view, torch: torchLit }, volume: heardVolume(settings), fps: settings.fpsLimit });
      }
      // (At the end of a trip: how long this world should still take, then that it is there.)
      if (cameBy && !comes.told && now - comes.saidAt > 250) {
        comes.saidAt = now;
        if (r.firstDrawn) comes.drawn ||= now;
        const drawnFor = comes.drawn ? (now - comes.drawn) / 1000 : 0;
        // (Come by ship: its own ground on its disc too, as the world it leaves draws it.)
        if (comes.drawn && landShown({ calm, missing: t_?.counts.missing ?? 0, drawnFor, stillFor: still }) && (!cameByShip || homeGroundReady())) {
          comes.told = true;
          cameBy.ready();
        } else cameBy.expect(comes.drawn ? Math.max(0.5, 3.5 - drawnFor) : 3.5 + Math.min(40, (performance.now() / 1000) * (1 / Math.max(0.05, r.loading) - 1)));
      }
      // (Where he is on the map, coming in softly once the view is his own again.)
      pinShown += ((free ? 0 : smooth(0.3, 0.8, rig.map)) - pinShown) * (1 - Math.exp(-dt * 10));
      if (pin.current) {
        pin.current.style.opacity = pinShown.toFixed(3);
        // (Where he is in the view, wherever it has been moved to.)
        const at = pinShown > 0.01 ? onScreen(eye, { x: who.x, y: who.y + 1.5, z: who.z }, focal, size.w, size.h) : null;
        pin.current.style.transform = at ? `translate(${at.x.toFixed(1)}px, ${at.y.toFixed(1)}px)` : 'translate(-99px, -99px)';
      }
      if (level === 'ground' && !dived) lookNow.current = { yaw: eye.yaw, pitch: eye.pitch, far: Math.max(30, (eye.y - groundUnder(eye.x, eye.z)) / Math.max(0.2, Math.sin(eye.pitch))), focal };
      // The compass on foot (Compass.tsx): where the view looks, the place picked on the map; the map's marks and figures.
      {
        axis ??= gateBasis(planet().place.latitude, planet().place.facing).axis;
        const here = whereNow.current;
        const real = seenAs ? seenAs[0] : free;
        const target = POIS.find((p) => p.id === pickedNow.current);
        if (!real && !level) {
          const looks = wayTo(eye.x, eye.z);
          compassDrive.current?.(bearingOf(looks, lookAt(looks, eye.yaw, eye.pitch), axis), target ? { name: target.name, ...wayTowards(here, target.way, axis) } : null);
        } else compassDrive.current?.(null, null);
        const often = now - factsAt >= 250;
        if (level && often) for (const p of POIS) {
          const far = mapHooks.far.get(p.id);
          if (far) far.textContent = farWords(wayTowards(here, p.way, axis).distance);
        }
        if (level === 'ground') {
          const place = (el: HTMLElement | undefined, at: { x: number; y: number } | null) => {
            if (!el) return;
            const kept = keptOn(at, size.w, size.h, 28);
            el.hidden = !kept;
            if (!kept) return;
            el.style.transform = `translate(${kept.x.toFixed(1)}px, ${kept.y.toFixed(1)}px)`;
            el.dataset.off = kept.off ? 'yes' : '';
          };
          for (const p of POIS) {
            const c = flatAt(p.way);
            place(mapHooks.marks.get(p.id), onScreen(eye, { x: c.x, y: groundUnder(c.x, c.z) + 4, z: c.z }, focal, size.w, size.h));
          }
          const facts = mapHooks.facts.current;
          if (facts && often) {
            factsAt = now;
            const words = (way: V3) => ((p) => `${Math.abs(p.latitude).toFixed(2)}° ${p.latitude < 0 ? 'S' : 'N'}, ${Math.abs(p.longitude).toFixed(2)}° ${p.longitude < 0 ? 'W' : 'E'}`)(((c) => latLonAt(c.x, c.z))(flatAt(way)));
            const rows: [string, string][] = [['You', words(here)], ['Over the sea', `${farWords(Math.max(0, (real ? real.y : who.y) - planet().sea))}`], ['The view from', `${farWords(groundHigh.current.now)} up`]];
            facts.replaceChildren(...rows.flatMap(([name, value]) => ([['dt', name], ['dd', value]] as const).map(([tag, text]) => Object.assign(document.createElement(tag), { textContent: text }))));
          }
        }
      }
      if (where.current) where.current.textContent = `${told_(gateOff(wayTo(round.x, round.z)))} from the gate, ${free ? `flying at ${told_(flies)}/s, ${told_(high)} up, a view ${Math.round(flyingNow.current)}° wide${Math.abs(free.roll ?? 0) > 0.01 ? `, rolled ${degrees(free.roll ?? 0)}°` : ''}` : ask.view === 'eyes' ? 'first person' : `the ${ask.view} view`}${free ? '' : `, going ${speed.toFixed(1)} m/s (the keys: ${speedFor(s, 1, stride).toFixed(1)})`}`;
      const real = { m, w };
      beats = [...beats.filter((t) => t > now - 1000), now];
      // (What the log keeps of the flight: each second where the eye and the jumper are and how fast; at once, its phase changed or a number gone wrong.)
      if (playLog?.isOn) {
        const wrongIn = (v: readonly number[] | null | undefined) => !!v && v.some((c) => !Number.isFinite(c));
        const phase = [aloft ? 'in space' : 'in the air', shipFar ? `far of ${shipFar.of}` : 'near', approaching === null ? 'no page ahead' : `page of ${approaching} ahead`, sitting ? 'seated' : 'on foot', free ? 'free camera' : '', cruise ? 'supercruise' : ''].filter(Boolean).join(', ');
        const wrong = [[eye.x, eye.y, eye.z], ship?.at, ship?.v, aloft?.p, aloft?.v, shipFar?.p, shipFar?.v].some(wrongIn) || !Number.isFinite(drivePart);
        if (now - logged.at >= 1000 || phase !== logged.phase || wrong !== logged.wrong) {
          playLog.note(wrong && !logged.wrong ? 'not a number' : phase !== logged.phase ? 'phase' : 'state', {
            phase,
            eye: [eye.x, eye.y, eye.z],
            flies,
            ship: ship && { at: ship.at, v: ship.v, on: ship.on, flies: ship.flies, touching: ship.touching },
            aloft: aloft && { p: aloft.p, v: aloft.v, speed: Math.hypot(...aloft.v) },
            far: shipFar && { of: shipFar.of, p: shipFar.p, v: shipFar.v, speed: Math.hypot(...shipFar.v) },
            drive: drivePart,
            throttle: throttle.set,
            most: shipSpace?.most ?? null,
            cruise,
            him: real.m,
            fps: beats.length,
          });
          logged = { at: now, phase, wrong };
        }
        playLog.beat(now);
      }
      cut?.lap('Debug panel');
      if (figures.current && now - told.at >= FIGURES) {
        const gone = (now - told.at) / 1000;
        // (On the spot, what he does there.)
        const { m, w } = belt ?? real;
        const speed = Math.hypot(m.vx, m.vz);
        const [fx, fz] = [Math.sin(m.facing) / 2, Math.cos(m.facing) / 2];
        const n = (v: number, d = 1) => (Math.abs(v) < 0.5 * 10 ** -d ? 0 : v).toFixed(d);
        // (In groups, each under its heading (a string alone): the world and where one is in it; him on foot, or the flight; the camera; the card; the
        // sound. Each value a line or two at most: the panel's width is clamped, camera.css.)
        const p = latLonAt(round.x, round.z);
        const under = groundAt(round.x, round.z);
        const shares = coversAt(round.x, round.z, under, 8).shares;
        const biome = COVERS[shares.reduce((best, s, k) => (s > shares[best]! ? k : best), 0)]!;
        const where =
          free && high > SPACE_FROM
            ? 'in space'
            : free
              ? `in the air, ${told_(high)} over ${biome}`
              : under < planet().sea && who.y < planet().sea
                ? `under the sea, over ${biome}`
                : gateHere() && Math.hypot(who.x, who.z) < AT_GATE
                  ? `at the gate, ${biome}`
                  : biome;
        // (The planet's time where one is, by where its sun stands from one's own meridian (the planet's axis, heavens.ts gateBasis): anywhere on it, on a world
        // that keeps one face to its sun too; the gate's hour beside it, the game's clock (skyClock), what a moment is opened at (?hour=), and the planet's
        // day, so a moment one tells of can be found again.)
        const hhmm = (hour: number) => {
          const minutes = Math.floor((((hour % 24) + 24) % 24) * 60);
          return `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`;
        };
        const timeNow = skies ? (() => {
          const { time, globe: g } = skies;
          const { axis } = gateBasis(planet().place.latitude, planet().place.facing);
          const up = wayTo(round.x, round.z);
          const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
          const meridian = up.map((c, i) => c - axis[i]! * dot(axis, up));
          const east = [axis[1] * up[2] - axis[2] * up[1], axis[2] * up[0] - axis[0] * up[2], axis[0] * up[1] - axis[1] * up[0]];
          const local = 12 - (Math.atan2(dot(g.sun, east), dot(g.sun, meridian)) * 12) / Math.PI;
          const day = Math.floor(time / (ENV.day.minutes * 60_000) + ENV.day.offset);
          return `${hhmm(local)}, the gate's ${hhmm(skyClock(ENV, SEED, time).hour)}, day ${day}`;
        })() : '';
        const t = (globalThis as { terrainNow?: Terrain }).terrainNow;
        const h = audio.heard3d();
        const dB = (gain: number) => `${n(20 * Math.log10(Math.max(1e-6, gain)))} dB`;
        const rows: (string | [string, string])[] = [
          'The world',
          ['Planet', GATED ? `${WORLD_NAME}, seed ${SEED}` : `${WORLD_NAME}, its seed ${SEED}`],
          ['Where', where],
          ['On the planet', `${n(Math.abs(p.latitude), 3)}° ${p.latitude < 0 ? 'S' : 'N'}, ${n(Math.abs(p.longitude), 3)}° ${p.longitude < 0 ? 'W' : 'E'}`],
          ['Local time', timeNow],
          ['From the gate', origin.atGate && !free ? `${n(Math.hypot(who.x, who.z))} m` : told_(gateOff(wayTo(round.x, round.z)))],
          // (The world made ahead here, `?ahead`: its map's first level in how long, its tiles round where the ship is over it.)
          ...(madeAhead ? [((pr) => ['World ahead', `${madeAhead!.name}: its map ${pr.planetIn === null ? `coming, ${n((performance.now() - pr.since) / 1000)} s` : `in ${n(pr.planetIn / 1000, 1)} s`}, ${pr.tiles} tiles`] as [string, string])(madeAhead.made.progress())] : []),
          ...(free
            ? ([
                'The flight',
                ['Height', told_(high)],
                ['Flying at', speedWords(flies)],
                ...(far ? [['Out in space', `kept from ${nameOf(bodiesOf(heavensFor(time), RADIUS).find((b) => b.key === far!.of)!)}, still among the stars`]] : []),
                ...(cruise && cruiseNow ? [['Supercruise', `${Math.round(cruise.throttle * 100)} % of ${speedWords(cruiseNow.most)}${cruiseNow.by ? `, held by ${nameOf(cruiseNow.by)}` : ''}`]] : []),
                ['View', `${n(flyingNow.current)}° wide, rolled ${degrees(free.roll ?? 0)}°`],
              ] as (string | [string, string])[])
            : ([
                'Him',
                ['Doing', doing(m, w, dashes)],
                ['Speed', `${n(speed, 2)} m/s (${n(speed * 3.6)} km/h), asked ${n(Math.hypot(m.goX, m.goZ), 2)}`],
                ['Legs', w?.recorded ? `${n(Math.hypot(w.recorded.goes.x, w.recorded.goes.z) * w.model.size, 2)} m/s, played × ${n(w.recorded.rate, 2)}` : 'not recorded'],
                ['Speeding up', `${n((speed - Math.hypot(told.vx, told.vz)) / gone)} m/s², up and down ${n(m.grounded ? 0 : m.vy)} m/s`],
                ['Keys, stick', `${n(speedFor(s, 1, stride), 2)} m/s, ${Math.round(Math.min(1, tilt) * 100)} %`],
                ['Heading', `${round360(180 - degrees(m.facing))}°, on a slope of ${degrees(Math.atan(heightAt(who.x + fx, who.z + fz) - heightAt(who.x - fx, who.z - fz)))}°`],
                ['Place', `${n(who.x)}, ${n(who.z)}, ${n(who.y)} m high`],
              ] as (string | [string, string])[])),
          'The camera',
          ['Camera', free ? 'flying' : `${ask.view === 'eyes' ? 'first person' : ask.view}, ${n(rig.far)} m back, shoulder ${n(rig.side[0], 2)} m, drift ${n(rig.slack[0], 2)} m`],
          ['Looking', `${round360(-degrees(eye.yaw))}°, ${degrees(eye.pitch)}° down`],
          'The card',
          ['Frames', `${beats.length} a second, the longest ${Math.round(beats.reduce((most, b, i) => Math.max(most, i ? b - beats[i - 1]! : 0), 0))} ms`],
          // (How its time is split: the processor's beat in laps, the card's frame by its passes. Its programs' readiness only as ?timing asked: frameSplit.ts.)
          ...splitRows(split.split(), r.timer ? (r.timer.ok ? r.timer.medians(RECENT) : null) : { all: NaN }),
          ...(r.timer && asked.has('timing') ? ([['Ready after', `${n((r.timer.readyIn ?? 0) / 1000, 1)} s`]] as [string, string][]) : []),
          ...(t
            ? ([
                ['Terrain', `${t.counts.nodes} nodes, ${t.counts.patches} patches, ${Math.round((t.counts.quarters * 512) / 1000)}k triangles, ${Math.round(t.megabytes)} MB, ${(t.ms.chosen + t.ms.made + t.ms.placed).toFixed(1)} ms`],
                ['Its making', `${t.counts.made} made, ${t.counts.missing} waiting, ${t.counts.tiles} map tiles waiting${t.share < 1 ? `; detail to ${Math.round(100 * t.share)} % of its distances` : ''}; shadow ${t.shadowCount} quarters`],
              ] as [string, string][])
            : []),
          ...(nodesShown ? ([['Terrain nodes', `${nodes.counts.nodes} nodes, ${nodes.counts.quarters} quarters`]] as [string, string][]) : []),
          ...(h
            ? ([
                'The sound',
                ['The gate', `${told_(h.gate?.direct.distance ?? 0)}, ${n((h.gate?.direct.delay ?? 0) * 1000, 0)} ms late, ${dB(h.gate?.direct.gain ?? 0)}${(h.gate?.direct.over ?? 0) > 0 ? `, behind ${n(h.gate!.direct.over)} m of land` : ''}`],
                ['The DHD', `${told_(h.dhd?.direct.distance ?? 0)}, ${dB(h.dhd?.direct.gain ?? 0)}`],
                ['His steps', h.me ? `${told_(h.me.direct.distance)}, ${dB(h.me.direct.gain)}` : 'not walking'],
                ['The land answering', `${h.land.length} slopes, the nearest ${told_(Math.min(Infinity, ...h.land.map((a) => a.distance)))}`],
                ['The air', `${n(ear.current?.sea ?? 0, 0)} m over the sea, ${n(ear.current?.over ?? 0, 0)} m over the ground`],
              ] as (string | [string, string])[])
            : []),
        ];
        figures.current.replaceChildren(
          ...rows.flatMap((row) =>
            typeof row === 'string'
              ? [Object.assign(document.createElement('dt'), { textContent: row, className: 'head' })]
              : ([['dt', row[0]], ['dd', row[1]]] as const).map(([tag, text]) => Object.assign(document.createElement(tag), { textContent: text })),
          ),
        );
        told = { at: now, vx: m.vx, vz: m.vz };
      }
      cut?.finish();
    }, 'camera trial');
    return () => {
      stop();
      stopGrounds();
      dhd.dispose();
      page.dispose();
      Object.assign(JOGS, { from: 2.1, above: false });
      MOVES.sprint = MOVES_DEFAULTS.sprint;
      controls.dispose();
      flyHand.dispose(true);
      height.dispose();
      if (passScene) sceneKept.current = r;
      else r.dispose();
    };
  }, [worldRun]);

  // The groups of a category of the panel, in it; `extra`: what its flying group has after its rows.
  const groupsIn = (where: Where, extra: ReactNode = null) => (
    <>
      {GROUPS.filter((g) => g.in === where).map((g) => (
        <Section key={g.title} id={`camera:${g.title}`} title={g.title} className="camera-trial-group" closed>
          {g.boxes.map(({ key, label }) => (
            <label key={key}>
              <input type="checkbox" checked={settings[key]} onChange={(e) => setSettings({ ...settings, [key]: e.target.checked })} /> {label}
            </label>
          ))}
          {g.rows.map(({ key, label, min, max, step, unit }) => (
            <label key={key}>
              <span>
                {label} <output>{settings[key] + unit}</output>
              </span>
              {key.startsWith('curve') && <Curve power={settings[key]} />}
              <input type="range" className="ui-range" min={min} max={max} step={step} value={settings[key]} style={rangeFill(settings[key], min, max)} onChange={(e) => setSettings({ ...settings, [key]: e.target.valueAsNumber })} />
            </label>
          ))}
          {g.in === 'flying' && extra}
        </Section>
      ))}
    </>
  );
  return (
    <div className={over ? 'camera-trial dial' : 'camera-trial'}>
      <div className="camera-trial-stage" ref={stage}>
        <canvas ref={canvas} aria-label="The land" />
        {preparing && !error && (
          <div className="camera-trial-preparing" role="status">
            <p>Preparing the 3D view…</p>
            <div className="camera-trial-loading" aria-hidden="true">
              <div ref={loadingBar} />
            </div>
          </div>
        )}
        <div className="camera-trial-pin" ref={pin} aria-hidden="true" />
        <div className="camera-stick" ref={stickRing} aria-hidden="true" hidden>
          <span ref={stickDot} />
        </div>
        <div className="camera-trial-dark" ref={dark} aria-hidden="true" />
        <p className="camera-trial-told" role="status">
          {told}
        </p>
        {/* What the keys do here: the view's bottom right corner, as the map's (docs/LOOK_RULES.md, "Control hints"). */}
        {hints.length > 0 && (
          <ul className="camera-trial-hints" aria-label="Controls" ref={hintList}>
            {hints.map((h) => (
              <li key={`${h.how} ${h.what}`} className={h.what === 'to stand up' ? 'holds' : undefined}>
                {h.how} <kbd>{pad ? h.pad : h.key}</kbd> {h.what}
              </li>
            ))}
          </ul>
        )}
        {showNodes && <canvas className="camera-trial-nodes" ref={nodesCanvas} aria-hidden="true" />}
        {debug && <dl className={bookShown || (menu && menu !== 'main') ? 'camera-trial-figures aside' : 'camera-trial-figures'} ref={figures} />}
        {debug && <FpsCounter />}
        {error && <p className="camera-trial-error">{error}</p>}
      </div>
      {bookAt && (
        <div className="camera-trial-book" style={bookAt}>
          {bookShown && !over && (
            <p>
              {/* (Opened at the DHD, the mouse is there already.) */}
              <span>{book === 'dhd' ? 'Pick an address' : <>Hold <kbd>{keyIs}</kbd> to use it</>}</span>
              <button type="button" onClick={() => setBook('shut')} title={`Close the address book (${bookIs})`}>
                Close <kbd>{bookIs}</kbd>
              </button>
            </p>
          )}
          {/* (An address picked, the book closes: the owner's request, 2026-12-13.) */}
          <AddressBook place="beside" open={bookShown} style={{}} canonOnly onPick={() => setBook('shut')} />
        </div>
      )}
      <Compass drive={compassDrive} />
      {mapLevel && (
        <MapScreen
          level={mapLevel}
          go={toLevel}
          close={shutMap}
          situation={situation}
          shown={marked}
          show={setMarked}
          picked={picked}
          pick={setPicked}
          hooks={mapHooks}
          zoom={(n) => void (groundHigh.current && (groundHigh.current.to = zoomed(groundHigh.current.to, n, GROUND_HIGH)))}
          marks={surfaceMarks}
          you={youInSpace}
          navTarget={navTarget}
          body={mapBody}
          onTarget={setNavTarget}
          keepMaps={keepMaps}
          diving={diving}
          pan={panBy}
          recenter={recenter}
          panned={panned}
          pad={pad}
          onShot={(shot) => (shotNow.current = { shot, at: performance.now() })}
          moment={moment}
        />
      )}
      {/* (At the DHD, the way back from it. No "Menu Esc" in the corner otherwise: the owner, 2026-12-14, "remove this hint at the top right corner too";
          Esc opens the menu.) */}
      {over && !menu && !mapLevel && !preparing && !asked.has('bare') && (
        <button type="button" className="camera-menu-open" onClick={() => (leaving.current = true)} title={`Back (${keyIs}, or Esc)`}>
          Back <kbd>{keyIs}</kbd>
        </button>
      )}
      <div className="camera-trial-cursor" ref={pointer} hidden aria-hidden="true">
        <CursorShapes />
        <span />
      </div>
      <PauseMenu
        menu={menu}
        go={toMenu}
        resume={resume}
        quit={() => (window.top ?? window).location.assign('/')}
        pages={{
          game: (
            <>
              <label>
                <span>
                  Head bob <output>{headBob ? `${Math.round((headBob / MAX_HEAD_BOB) * 100)} %` : 'none'}</output>
                  <HelpTip label="Head bob">In first person, how much the view moves with his head, in step with his feet, as he walks, jogs, sprints or lands: not at all at 0&nbsp;%. Kept in this browser.</HelpTip>
                </span>
                <input type="range" className="ui-range" min={0} max={1} step={0.05} value={headBob / MAX_HEAD_BOB} style={rangeFill(headBob / MAX_HEAD_BOB)} onChange={(e) => setGameSettings({ headBob: e.target.valueAsNumber * MAX_HEAD_BOB })} />
              </label>
              <label>
                <span>
                  Camera inertia in flight <output>{flightInertia ? `${Math.round(flightInertia * 100)} %` : 'none'}</output>
                  <HelpTip label="Camera inertia in flight">
                    Flying the puddle jumper, how much the views from it lag after it: from outside, chasing it, a little behind it as it turns and pushed back
                    as it speeds up; from the cockpit, very faintly, to feel what it does. Rigid at 0&nbsp;%. Kept in this browser.
                  </HelpTip>
                </span>
                <input type="range" className="ui-range" min={0} max={1} step={0.05} value={flightInertia} style={rangeFill(flightInertia)} onChange={(e) => setGameSettings({ flightInertia: e.target.valueAsNumber })} />
              </label>
            </>
          ),
          controls: (
            <ControlsPage
              others={keptKeys}
              foot={
                <>
              <div className="camera-menu-key">
                <span>
                  Interaction key
                  <HelpTip label="Interaction key">What uses the DHD you stand at (X on a controller): pressed, the view goes over its dial, or in first person the symbol in the middle of your view is pressed (its red button, the gate shut and nothing pressed yet: the address book opens); the puddle jumper's ramp or door in the middle of your view, within reach, opens or shuts, a seat or a bench of it sits you there (to stand up, hold {leaveIs}: Leave the seat, in Options, Controls); held, anywhere, the mouse appears where you are, for the DHD and the address book, and the view follows it a little, or stays still with the address book open; in a pilot's seat of the powered jumper, its nav on the dashboard is used by looking at it instead: hold the look-round key (Options, Controls) and look about with the mouse, and what the middle of your view rests on lights up, a click or this key picking it. It lists every body of the system, each under what it goes round (the wheel scrolls it); one picked shows its card beside the list, with two icons under it: the crosshair sets it as your target or lets the target go, the orbit opens the star system map on it. The target is marked on the windshield where you see it, with how far it is and, as you close on it, how long; out of your view, an arrow on the glass out from where you look shows the way to turn. Its name, how far and how long are on the HUD too, it is marked on the star system map, on its body and in its list, where a body's card can set it or let it go too, and it is kept as you fly on to another planet; looked at so too, its three dimmers by the brown marks at the outer end of the port seat's desk, the wheel turning the one looked at, clockwise up (top: its holographic displays, the HUD and the nav, fading till they are gone; then its cockpit's lamps overhead, down to dark; lowest: its lit desks and side lamps), kept till you leave the page. Click it, then press the key you want; Esc keeps the one there was. Kept in this browser.</HelpTip>
                </span>
                <KeyChoice label="Interaction key" value={useKey} others={notUse} onChange={pickKey} />
              </div>
              <div className="camera-menu-key">
                <span>
                  Address book key
                  <HelpTip label="Address book key">What opens the address book on the side, and closes it (RB on a controller), wherever you are: you walk and look round as ever meanwhile. The interaction key held brings the mouse to use it, the view held still. Click it, then press the key you want; Esc keeps the one there was. Kept in this browser.</HelpTip>
                </span>
                <KeyChoice label="Address book key" value={bookKey} others={notBook} onChange={pickBookKey} />
              </div>
              <div className="camera-menu-key">
                <span>
                  Flashlight key
                  <HelpTip label="Flashlight key">What turns his flashlight on and off (the left trigger on a controller, on foot), anywhere: T at first. Click it, then press the key you want; Esc keeps the one there was. Kept in this browser.</HelpTip>
                </span>
                <KeyChoice label="Flashlight key" value={torchKey} others={notTorch} onChange={pickTorchKey} />
              </div>
                </>
              }
            />
          ),
          graphics: (
          <>
            <div className="camera-trial-presets">
              {(Object.keys(PRESETS) as (keyof typeof PRESETS)[]).map((name) => (
                <button key={name} type="button" onClick={() => setDetail({ ...detail, ...PRESETS[name] })}>
                  {name}
                </button>
              ))}
              <HelpTip label="Presets">
                The land's detail and the terrain's set at once, quality against speed: Low for a weak graphics card (fewer and coarser pieces, {Math.round((PRESETS.Low.memory * PIECE_BYTES) / 1e6)} MB of them held instead of {Math.round((PRESETS.High.memory * PIECE_BYTES) / 1e6)}, no land shadow, no finest relief pixel by pixel, the land from 3 km up coloured at one sample a pixel, the view drawn at 75 %), High as it comes, Ultra for a strong one. Kept only if saved.
              </HelpTip>
            </div>
            <label>
              <span>
                Drawn at <output>{`${Math.round(detail.scale * 100)} %`}</output>
                <HelpTip label="Drawn at">
                  How much of the window&apos;s resolution the view is drawn at, along each side, the picture then stretched to the window: at{' '}
                  {Math.round(detail.scale * 100)} % the graphics card colours {Math.round(detail.scale * detail.scale * 100)} % of the pixels. Faster
                  where the land fills the view (most of a frame&apos;s cost), for a softer picture. 100 % but in Low. Kept only if saved.
                </HelpTip>
              </span>
              <input type="range" className="ui-range" min={DETAIL_RANGES.scale[0]} max={DETAIL_RANGES.scale[1]} step={DETAIL_RANGES.scale[2]} value={detail.scale} style={rangeFill(detail.scale, DETAIL_RANGES.scale[0], DETAIL_RANGES.scale[1])} onChange={(e) => setDetail({ ...detail, scale: e.target.valueAsNumber })} />
            </label>
            <Section
              id="camera:How far the land is detailed"
              title="How far the land is detailed"
              className="camera-trial-group"
              closed
              tip={`Quality against speed. The ground's fine look: ${NEW_TERRAIN ? 'how far round you it is (its colours and light the same as from afar: only its detail fades); its textures (grass, earth, rock, snow...), painted for each world, are laid on it, fading out to where a pixel is some ' + GROUND_PX.toFixed(1) + ' m wide' : 'how far round you the land is made in full detail'}.${NEW_TERRAIN ? ` The ground's depth: how far round you its textures' stones, grit and ripples stand out, hide what lies behind them as you move and shade themselves from the sun, and the ground pushed up round the gate's legs, the DHD and the rocks shows; none, ${PRESETS.Medium.parallax}, ${PRESETS.High.parallax} or ${PRESETS.Ultra.parallax} m from Low to Ultra.` : ''} The sun through the leaves: how strong its light is through the gaps of the crowns and round their edges, spread from the bright sky round it while it is in view or near it; none on Low. Grass: how far it is drawn, each blade to ${GRASS_NEAR} m, then flat pictures of whole tufts, each kind of grass its own with its seed heads and straw, bigger the farther, melting into the ground's colour towards the end. Trees: how far they are drawn: models near you, then pictures of them, smaller and simpler the farther, then far off fewer of them each standing for its neighbours as a small group of its wood's trees, always where trees really stand; to ${PRESETS.Low.trees}, ${PRESETS.Medium.trees}, ${PRESETS.High.trees} or ${PRESETS.Ultra.trees} km from Low to Ultra (some 10 km off one is about a pixel high), and beyond, their woods are painted in their colour. Rocks and plants: the same for each rock, bush and log, no farther than where it is about a pixel wide (a big bush some ${(BUSH_TO / 1000).toFixed(1)} km away, a big boulder farther); ferns, berry shrubs, lichen, stones and flowers go to ${SMALL_REACH} m, whatever this says.${NEW_TERRAIN ? ` The terrain itself is drawn finer the nearer it is, from orbit down to a point every ${(nodeSide(LEAF, RADIUS) / GRID).toFixed(1)} m round you.` : ` Terrain detail: how far round you the terrain's finest relief reaches (its valleys and ridges, in four levels from ${Math.round(cellKm(1, RADIUS / 1000))} km to ${(cellKm(LEVELS, RADIUS / 1000) * 1000).toFixed(0)} m), times its own (${Math.round(REACH * cellKm(LEVELS, RADIUS / 1000))} km for the finest at 1); beyond, coarser.`}`}
            >
              {DETAIL_SHOWN.map(({ key, label, unit }) => {
                const [min, max, step] = DETAIL_RANGES[key];
                return (
                  <label key={key}>
                    <span>
                      {label} <output>{`${detail[key]}${unit}`}</output>
                    </span>
                    <input type="range" className="ui-range" min={min} max={max} step={step} value={detail[key]} style={rangeFill(detail[key], min, max)} onChange={(e) => setDetail({ ...detail, [key]: e.target.valueAsNumber })} />
                  </label>
                );
              })}
            </Section>
            {NEW_TERRAIN && (
              <Section
                id="camera:The terrain"
                title="The terrain"
                className="camera-trial-group"
                closed
                tip={`Quality against speed, the land drawn in pieces, finer the nearer. How fine far off: a piece splits into four once you are nearer than so many times its side (more, finer farther, more triangles). As fine as can be: how far round you the land is drawn at its finest, a point every ${(nodeSide(LEAF, RADIUS) / GRID).toFixed(1)} m. Turning into the coarser: how much of each piece's reach it takes to blend into the next coarser, so that no jump shows. Made a beat: how many new pieces at most (more: the land comes in faster as you fly, longer frames meanwhile). Pieces held: how many the graphics card keeps (some ${Math.round(PIECE_BYTES / 1000)} kB each, both its heights and its slopes, kept at twice its resolution); where the view would take more of them, the detail stops nearer, so that none is left out (the planet is mapped on a cube: by its edges and corners the pieces are smaller, and more are needed). The land's shadow: how far round the ground under you the hills cast theirs, from any height (0: none). The finest relief: the hills and the craters finer than the pieces lighting the land pixel by pixel, the whole way out; from high up most of the terrain's cost on the graphics card (off: the far land smoother). The land from 3 km up: up there only the land, the sky and the gate are drawn, and as before each pixel of the land is coloured again for each of its triangles and each of the card's four samples; at one sample a pixel, the land is coloured at one sample and laid into the view; once a pixel, its colour is worked out once for each pixel, the squares of four pixels on its edges as at one sample (the most saved; some ${Math.round((1920 * 1088 * ONCE_BYTES.once) / 1e6)} MB more of the graphics card's memory at 1920 by 1080, ${Math.round((1920 * 1088 * ONCE_BYTES.one) / 1e6)} MB at one sample). Its edges: the card's samples keep them as smooth as before, each taking the colour of the nearest pixel of its own land; a smoothing filter blends them after, along their length (a far ridge thinner than a pixel may shimmer). Under 3 km it is drawn as before.`}
              >
                {TERRAIN_ROWS.map(({ key, label, unit }) => {
                  const [min, max, step] = DETAIL_RANGES[key];
                  return (
                    <label key={key}>
                      <span>
                        {label} <output>{`${detail[key]}${unit}`}</output>
                      </span>
                      <input type="range" className="ui-range" min={min} max={max} step={step} value={detail[key]} style={rangeFill(detail[key], min, max)} onChange={(e) => setDetail({ ...detail, [key]: e.target.valueAsNumber })} />
                    </label>
                  );
                })}
                {TERRAIN_SWITCHES.map(({ key, label }) => (
                  <label key={key}>
                    <input type="checkbox" checked={detail[key] > 0} onChange={(e) => setDetail({ ...detail, [key]: e.target.checked ? 1 : 0 })} /> {label}
                  </label>
                ))}
                {TERRAIN_CHOICES.map(({ key, label, values }) => (
                  <label key={key}>
                    <span>{label}</span>
                    <select aria-label={label} value={detail[key]} onChange={(e) => setDetail({ ...detail, [key]: Number(e.target.value) })}>
                      {values.map((name, i) => (
                        <option key={name} value={i}>
                          {name}
                        </option>
                      ))}
                    </select>
                  </label>
                ))}
              </Section>
            )}
            <Section id="camera:The view" title="The view" className="camera-trial-group">
              <label>
                <span>
                  How wide the view is <output>{`${wide}°`}</output>
                </span>
                <input type="range" className="ui-range" min={35} max={95} step={1} value={wide} style={rangeFill(wide, 35, 95)} onChange={(e) => setWide(e.target.valueAsNumber)} />
              </label>
              <label>
                <span>
                  First person, wider by <output>{`+${eyesWider}°`}</output>
                </span>
                <input
                  type="range"
                  className="ui-range"
                  min={0}
                  max={EYES_WIDER}
                  step={1}
                  value={eyesWider}
                  style={rangeFill(eyesWider, 0, EYES_WIDER)}
                  onChange={(e) => setEyesWider(e.target.valueAsNumber)}
                />
              </label>
            </Section>
          </>
          ),
          sound: (
          <>
            <VolumeControl className="camera-menu-volume" />
          <label>
            <input type="checkbox" checked={sound} onChange={(e) => setSound(e.target.checked)} /> The gate’s sounds
          </label>
          <label>
            <input type="checkbox" checked={ambience} onChange={(e) => setAmbience(e.target.checked)} /> The planet’s sound
          </label>
            <label>
              <span>
                The planet’s sound, its volume <output>{`${Math.round(ambienceVolume * 100)} %`}</output>
              </span>
              <input type="range" className="ui-range" min={0} max={1} step={0.01} value={ambienceVolume} style={rangeFill(ambienceVolume)} disabled={!ambience} onChange={(e) => setGameSettings({ ambienceVolume: e.target.valueAsNumber })} />
            </label>
          </>
          ),
          debug: (
          <>
          <label>
            <input type="checkbox" checked={debug} onChange={(e) => setDebug(e.target.checked)} /> Debug info
            <HelpTip label="Debug info">
              The figures in the view&apos;s corner: where you are, how you move, the camera, the sound, the frame rate. And how each frame&apos;s time is split: the
              processor&apos;s between what it does each beat, the graphics card&apos;s between what it draws (each pass timed on a frame of its own in turn; not
              in Firefox, which gives no timer). What none of the card&apos;s passes takes is mostly the card waiting for the processor to send it more: a
              frame the processor holds up. Timed only while this is on. On the computer the game is made on (its dev server), the page&apos;s errors and its
              flight each second are written to a file of logs/play3d while this is on, a file a page.
            </HelpTip>
          </label>
            <p className="camera-menu-where" ref={where} />
            <Section id="camera:On the planet" title="On the planet" className="camera-trial-group">
              <BiomesHere
                go={(cover) => {
                  toBiome.current?.(cover);
                  resume();
                }}
              />
            </Section>
            <Section id="camera:The terrain, debug" title="The terrain, debug" className="camera-trial-group" closed>
              <label>
                <input type="checkbox" checked={showNodes} onChange={(e) => setShowNodes(e.target.checked)} /> Show the terrain's nodes
                <HelpTip label="Show the terrain's nodes">The pieces the terrain is drawn in round you, outlined over the view, finer the nearer, coloured by how fine. Not kept.</HelpTip>
              </label>
              <label>
                <input type="checkbox" checked={tintLevels} onChange={(e) => setTintLevels(e.target.checked)} /> Tint the terrain's levels
                <HelpTip label="Tint the terrain's levels">Each piece of the terrain coloured by how fine it is, blending into the next coarser as it turns into it: a jump between two shows as a sudden change of colour. Not kept.</HelpTip>
              </label>
              <label>
                <input type="checkbox" checked={gridShown} onChange={(e) => setGridShown(e.target.checked)} /> Show the terrain's grid
                <HelpTip label="Show the terrain's grid">Each piece's grid drawn on the land, its edges red: how far apart its points are, where one piece meets another. Not kept.</HelpTip>
              </label>
              <label>
                <input type="checkbox" checked={freeze} onChange={(e) => setFreeze(e.target.checked)} /> Freeze the terrain's pieces
                <HelpTip label="Freeze the terrain's pieces">The pieces chosen where you are kept as they are, none made or dropped, wherever you go: fly off to see them from outside. Not kept.</HelpTip>
              </label>
            </Section>
          <JumperFlightTuner />
          <Section id="camera:Character" title="Character" className="camera-trial-group" closed>
            {groupsIn('character')}
            <Section id="camera:Animations" title="Animations" className="camera-trial-group" closed>
              <AnimationSliders value={animation} onChange={setAnimation} />
            </Section>
          </Section>
          <Section id="camera:Camera" title="Camera" className="camera-trial-group" closed>
            {groupsIn('camera')}
            {groupsIn(
              'flying',
              <>
                <label>
                  <span>
                    Flying, how wide the view is <output>{`${flyingWide}°`}</output>
                  </span>
                  <input
                    type="range"
                    className="ui-range"
                    min={FLYING_WIDE[0]}
                    max={FLYING_WIDE[1]}
                    step={0.5}
                    value={flyingWide}
                    style={rangeFill(flyingWide, FLYING_WIDE[0], FLYING_WIDE[1])}
                    onChange={(e) => {
                      flyingNow.current = e.target.valueAsNumber;
                      setFlyingWide(e.target.valueAsNumber);
                    }}
                  />
                </label>
                <label>
                  <span>
                    Flying speed, at most <output>{`${told_(pace)}/s`}</output>
                  </span>
                  <input
                    type="range"
                    className="ui-range"
                    min={0}
                    max={100}
                    step={1}
                    value={(100 * Math.log(pace / FLIES[0])) / Math.log(FLIES[1] / FLIES[0])}
                    style={rangeFill(Math.log(pace / FLIES[0]), 0, Math.log(FLIES[1] / FLIES[0]))}
                    onChange={(e) => {
                      paceNow.current = FLIES[0] * (FLIES[1] / FLIES[0]) ** (e.target.valueAsNumber / 100);
                      setPace(Math.round(paceNow.current));
                    }}
                  />
                </label>
              </>,
            )}
          </Section>
          <Section id="camera:Controls" title="Controls" className="camera-trial-group" closed>
            {groupsIn('controls')}
          </Section>
          <Section id="camera:World" title="World" className="camera-trial-group" closed>
            <label>
              <span>
                World
                <HelpTip label="World">Which world: its seed, as the game numbers worlds; {DEFAULT_SEED} at first. Another opens it afresh, at its gate. Not kept.</HelpTip>
              </span>
              <input
                type="number"
                className="ui-input"
                min={0}
                step={1}
                defaultValue={SYSTEM_SEED}
                onKeyDown={(e) => {
                  const seed = e.currentTarget.valueAsNumber;
                  if (e.key !== 'Enter' || !Number.isInteger(seed) || seed < 0 || seed === SYSTEM_SEED) return;
                  const to = new URLSearchParams(location.search);
                  to.set('seed', String(seed));
                  for (const p of ['at', 'body', 'land']) to.delete(p);
                  location.search = to.toString();
                }}
              />
            </label>
            <label>
              <span>
                Time <output>{`${isLive(clock) ? 'live' : clock.speed === 0 ? 'held' : clock.speed === 1 ? 'set by hand' : 'faster'}${clock.speed > 0 ? `, a day in ${dayWords(clock.speed, dayMsOf(ENV))}` : ''}`}</output>
                <HelpTip label="Time">
                  Its time runs by itself: the planet turns on its leaning axis once a day ({dayWords(1, dayMsOf(ENV))} of ours here, as the star map says) and goes round its sun in its year, so the sun, its moons and the stars rise, cross the sky and set as they would where you stand, the seasons going by. Live, its own pace from now, it is the same moment for every player, the 2D game's and the star map's. Held, it stays; faster, 10, 60 or 300 times, but a day never passes in under {DAY_LEAST / 1000} s. A world locked to its sun keeps its sun where it stands, its moons and stars still going round. An hour or a day set by hand goes on from there at the pace picked; Now goes back to the live moment. Through the gate the moment goes on: the world you come to shows its own hour then. Not kept.
                </HelpTip>
              </span>
              <select aria-label="Its time's pace" value={clock.asked} onChange={(e) => setClock((c) => paced(c, Number(e.target.value), dayMsOf(ENV), serverNow()))}>
                {PACES.map((p) => (
                  <option key={p} value={p}>
                    {p === 0 ? 'Held' : p === 1 ? 'Its own pace' : `${p} times faster`}
                  </option>
                ))}
              </select>
            </label>
            <button type="button" disabled={isLive(clock)} onClick={() => setClock(liveClock(serverNow()))}>
              Now
            </button>
            <label>
              <span>
                Hour <output>{ENV.day.locked !== undefined ? 'its sun stands still' : `${Math.floor(hour)}:${String(Math.floor((hour % 1) * 60)).padStart(2, '0')}`}</output>
              </span>
              <input type="range" className="ui-range" min={0} max={23.75} step={0.25} value={hour} disabled={ENV.day.locked !== undefined} style={rangeFill(hour, 0, 23.75)} onChange={(e) => setClock((c) => setHourDay(c, ENV, serverNow(), { hour: e.target.valueAsNumber }))} />
            </label>
            <label>
              <span>
                Day <output>{days === 0 ? 'today' : `today + ${days} of its ${yearDays}`}</output>
                <HelpTip label="Day">
                  How many of its days from today: the planet going round its sun in its year, turning on its leaning axis, its moons going round it on their own orbits. The sun's path through the seasons, the moons' phases and eclipses, the stars: all where they really are then; the land in its season's colours, its south half a year from its north, snow lying wherever it is cold enough then (a world whose axis is hardly tilted has no seasons: it stays as it is). Its time goes on from there. Not kept.
                </HelpTip>
              </span>
              <input type="range" className="ui-range" min={0} max={yearDays} step={1} value={Math.min(yearDays, Math.max(0, days))} style={rangeFill(Math.min(yearDays, Math.max(0, days)), 0, yearDays)} onChange={(e) => setClock((c) => setHourDay(c, ENV, serverNow(), { days: e.target.valueAsNumber }))} />
            </label>
            <select aria-label="Weather" value={weather} onChange={(e) => setWeather(e.target.value as WeatherKind)}>
              {WEATHERS.map(([kind, label]) => (
                <option key={kind} value={kind}>
                  {label}
                </option>
              ))}
            </select>
            <HelpTip label="Weather">
              The weather here, as the game has it. Its fog and its blown dust lie in the air near the ground, thinner higher up: in a thick fog the land is lost within some {MIST.fogSees} m, in a severe dust storm within some {MIST.dustSees} m, the sky veiled too; the sun dimmed through them, its shadows going, its light softened, white in a fog, the dust's colour in a storm. Clear, the air still fades the far land into the sky's colour at the horizon, more the farther, by what the air is made of: bluish on an Earth.
            </HelpTip>
            <button type="button" onClick={dialling.byItself}>
              {gate?.phase === 'idle' ? 'Dial the gate' : 'Close the gate'}
            </button>
            <button
              type="button"
              onClick={() => {
                home.current = true;
              }}
            >
              Back to the gate
            </button>
          </Section>
            <div className="camera-menu-keep">
            <SaveDefaults
              editors={() => ({ camera: { ...settings, wide, flying: flyingWide, eyesWide: eyesWider, detail }, style: toSave(animation) })}
              onSaved={() => {
                Object.assign(RIG_DEFAULTS, settings);
                WIDE.wide = wide;
                WIDE.flying = flyingWide;
                WIDE.eyesWide = eyesWider;
                Object.assign(DETAIL_DEFAULTS, detail);
                nowSaved(animation);
              }}
            />
            <button type="button" onClick={() => {
                setSettings(RIG_DEFAULTS);
                setWide(WIDE.wide);
                setFlyingWide((flyingNow.current = WIDE.flying));
                setEyesWider(WIDE.eyesWide);
                setDetail({ ...DETAIL_DEFAULTS });
                setAnimation(ANIMATION);
              }}>
              Settings as they were
            </button>
            <button type="button" onClick={() => void navigator.clipboard.writeText(JSON.stringify({ ...Object.fromEntries(Object.entries(settings).filter(([k, v]) => v !== RIG_DEFAULTS[k as keyof RigSettings])), ...changed(animation), wide, flying: flyingWide, eyesWide: eyesWider, detail }))}>
              Copy my settings
            </button>
            </div>
          </>
          ),
        }}
      />
    </div>
  );
}
