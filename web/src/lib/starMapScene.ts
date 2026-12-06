// The star system map put together for a moment: the system's bodies (shared bodies.ts), their layout (lib/starMap.ts),
// their looks (lib/starMapLooks.ts) and a camera, as the frame lib/glMap.ts draws. Pure: the same system, moment and
// camera make the same picture for everyone. Tested (test/starMap.test.ts).
import { add3, giantEclipse, length3, orbitAt, scale3, sub3, unit3, type SystemBodies, type SystemBody, type Vec3 } from '@stargate/shared';
import type { MapFrame } from './glMap.ts';
import { clearView, drawnSize, focusDistance, homePitch, homeView, layoutOf, scenePlaces, shownBodies, sideFor, turnBetween, viewOf, type Insets, type MapCamera, type MapLayout } from './starMap.ts';
import { heatColor, markColor, starLook, worldLook, type C3, type StarLook, type WorldLook } from './starMapLooks.ts';

export type MapModel = {
  map: SystemBodies;
  layout: MapLayout;
  looks: (StarLook | WorldLook)[];
  colors: C3[];
  lights: MapFrame['lights'];
  /** The gate's world's place in the list. */
  gate: number;
};

/** A system ready to be drawn (`now`: the season its gate's world is shown in). */
export function modelOf(map: SystemBodies, now: number): MapModel {
  const layout = layoutOf(map);
  const looks = layout.items.map((it) => (it.body.star ? starLook(it.body.star, map.seed) : worldLook(map, it.body, now)));
  const colors = layout.items.map((it): C3 => {
    const c = markColor(map, it.body);
    return [c.r / 255, c.g / 255, c.b / 255];
  });
  // What lights its worlds: its star, or a close pair's two, each by its share, a little of its colour in its light.
  const near = layout.items.map((it, index) => ({ it, index })).filter(({ it }) => it.body.star && it.body.star.luminosity > 0 && (!it.body.orbit || Number.isFinite(it.body.orbit.hours)));
  const total = near.reduce((sum, { it }) => sum + it.body.star!.luminosity, 0) || 1;
  const lights = near
    .map(({ it, index }) => {
      const share = it.body.star!.luminosity / total;
      const c = heatColor(it.body.star!.temperature);
      const k = near.length > 1 ? 0.2 + 0.95 * share : 1.06;
      return { index, color: [c.r, c.g, c.b].map((v) => k * (0.62 + (0.38 * v) / 255)) as C3 };
    })
    .sort((a, b) => b.color[1] - a.color[1])
    .slice(0, 2);
  return { map, layout, looks, colors, lights: lights.length ? lights : [{ index: 0, color: [0.5, 0.52, 0.58] }], gate: layout.byId.get(map.gate.id)! };
}

/** A far companion star. */
const isFar = (b: SystemBody) => !!b.star && !!b.orbit && !Number.isFinite(b.orbit.hours);
/** How far round from straight in front the gate's world is put: half of it lit. */
const ASIDE = 1.1;

/** The side the whole system is first seen from: the gate's world in front, off to one side (half of it lit), a far companion star behind. */
export function homeYaw(model: MapModel, now: number): number {
  const { map } = model;
  const places = map.places(now);
  const home = places.get(map.gate.parent ?? map.gate.id)!;
  const gate = Math.atan2(home[1], home[0]);
  const far = map.bodies.find(isFar);
  if (!far) return gate - ASIDE;
  const at = places.get(far.id)!;
  const back = Math.atan2(at[1], at[0]) + Math.PI;
  return [gate - ASIDE, gate + ASIDE, back - 0.45, back + 0.45].find((yaw) => Math.abs(turnBetween(yaw, back)) < 0.95) ?? back;
}

export type Shot = {
  /** The map's moment (server time, ms). */
  now: number;
  camera: MapCamera;
  center: { x: number; y: number };
  width: number;
  height: number;
  dpr: number;
  truth: number;
  zone: number;
  selected: number;
  hover: number;
  seconds: number;
};

/** Where every body is drawn at a moment (scene units), from where it really is. */
export const placesAt = (model: MapModel, real: Map<string, Vec3>, truth: number) => scenePlaces(model.layout, real, truth);

/** The frame of a moment. `real`: where everything is (AU), when already worked out. */
export function frameAt(model: MapModel, shot: Shot, real: Map<string, Vec3> = model.map.places(shot.now), places: Vec3[] = placesAt(model, real, shot.truth)): MapFrame {
  const { map, layout } = model;
  const view = viewOf(shot.camera, shot.width, shot.height, shot.center);
  const shown = clearView(layout, shownBodies(layout, places, view, shot.truth), shot.truth, shot.selected);
  const gate = real.get(map.gate.id)!;
  return {
    width: shot.width,
    height: shot.height,
    dpr: shot.dpr,
    view,
    distance: shot.camera.distance,
    layout,
    truth: shot.truth,
    places,
    shown,
    looks: model.looks,
    colors: model.colors,
    real: layout.items.map((it) => real.get(it.body.id)!),
    // A black hole's disc seen face on from the gate's world (shared stars.ts `view`) turns its face to it.
    axes: layout.items.map((it) => (it.body.star?.view === 'face' ? unit3(add3(scale3(unit3(sub3(gate, real.get(it.body.id)!)), 0.82), [0, 0, 0.57])) : it.body.axis)),
    facings: layout.items.map((it) => it.body.facing(shot.now)),
    lights: model.lights,
    angles: layout.items.map((it) => it.body.orbit?.at(shot.now) ?? 0),
    eclipse: map.gate.parent && !map.gate.name ? giantEclipse(map.env, map.seed, shot.now) : 0,
    zone: shot.zone,
    selected: shot.selected,
    hover: shot.hover,
    gate: model.gate,
    seconds: shot.seconds,
    seed: map.seed,
  };
}

/** A system with each planet on a plain circle in one plane, at its mean distance: the Solar System's are oval, and lean. */
function flatSystem(map: SystemBodies): SystemBodies {
  if (!map.bodies.some((b) => b.role === 'planet' && b.orbit!.e > 0)) return map;
  const bodies = map.bodies.map((b): SystemBody => {
    if (b.role !== 'planet') return b;
    const orbit = b.orbit!;
    const at = (now: number) => {
      const v = orbitAt(orbit, orbit.at(now));
      return Math.atan2(v[1], v[0]);
    };
    return { ...b, orbit: { ...orbit, e: 0, p: [1, 0, 0], q: [0, 1, 0], at } };
  });
  const byId = new Map(bodies.map((b) => [b.id, b]));
  const places = (now: number) => {
    const out = new Map<string, Vec3>();
    for (const b of bodies) {
      const rel: Vec3 = b.orbit ? orbitAt(b.orbit, b.orbit.at(now)) : [0, 0, 0];
      out.set(b.id, b.parent ? add3(out.get(b.parent)!, rel) : rel);
    }
    return out;
  };
  return { ...map, bodies, byId, gate: byId.get(map.gate.id)!, places };
}

/** A system ready for its still picture. */
export const stillModel = (map: SystemBodies, now: number): MapModel => modelOf(flatSystem(map), now);

/** How high over the planets' plane the still picture is seen from: its orbits a third as tall as wide. */
const STILL_PITCH = 0.35;
/** Its lens, so long that the near side of an orbit is drawn no bigger than the far one. */
const STILL_LENS = 60;

/**
 * The system at a glance, the still picture of the world panel (the owner's request, 2026-12-06: "flatter, better to
 * understand ... always keep the main star centered"): a plain diagram, its star (or close pair) in the middle, every orbit
 * round it at the same slant, the gate's world in front. A far companion star is left out: it would stand among the orbits.
 * `model`: from `stillModel`.
 */
export function stillFrame(model: MapModel, now: number, width: number, height: number, dpr: number): MapFrame {
  const { map, layout } = model;
  const places = map.places(now);
  const home = places.get(map.gate.parent ?? map.gate.id)!;
  const yaw = Math.atan2(home[1], home[0]) - ASIDE;
  const camera: MapCamera = { target: [0, 0, 0], yaw, pitch: STILL_PITCH, distance: 1, lens: STILL_LENS };
  // As big as it can be with the middle in the middle: the outermost orbit, and whatever its planet's moons and rings need.
  const drawn = placesAt(model, places, 0);
  const reach = layout.items.reduce((most, it, i) => (it.body.role === 'planet' ? Math.max(most, length3(drawn[i]!) + it.cell) : most), layout.extent);
  const room = Math.min(width / 2 - 6, (height / 2 - 6) / Math.sin(STILL_PITCH));
  camera.distance = (reach * viewOf(camera, width, height).f) / room;
  const frame = frameAt(model, { now, camera, center: { x: width / 2, y: height / 2 }, width, height, dpr, truth: 0, zone: 0, selected: -1, hover: -1, seconds: 1 }, places, drawn);
  return { ...frame, plain: true, eclipse: 0, shown: frame.shown.map((s, i) => (isFar(layout.items[i]!.body) ? { ...s, show: 0 } : s)) };
}

/** A body in a box, with all that goes round it: the side to see it from (the nearest to `from`), how far. */
export function bodyShot(model: MapModel, index: number, now: number, width: number, height: number, insets: Insets, from: { yaw: number; pitch: number }, truth: number): { yaw: number; pitch: number; distance: number } {
  const { map, layout } = model;
  const it = layout.items[index]!;
  const distance = focusDistance(it, layout, truth, width, height, insets);
  if (it.body.star) return { yaw: from.yaw, pitch: Math.min(0.5, Math.max(0.25, from.pitch)), distance };
  const real = map.places(now);
  const places = placesAt(model, real, truth);
  const here = places[index]!;
  const beside = layout.items.flatMap((b, i) => {
    const radius = drawnSize(b, layout, truth);
    return i === index || radius < 0.4 * drawnSize(it, layout, truth) ? [] : [{ at: sub3(places[i]!, here), radius, home: i === it.parent }];
  });
  return { ...sideFor(from, sub3(real.get(map.system.star.id)!, real.get(it.body.id)!), distance, beside), distance };
}

/** The whole system in a box, from its home side: where the map opens. */
export function homeShot(model: MapModel, now: number, width: number, height: number, insets: Insets, yaw = homeYaw(model, now), truth = 0): { camera: MapCamera; center: { x: number; y: number } } {
  const pitch = homePitch(width - insets.left - insets.right, height - insets.top - insets.bottom);
  const places = placesAt(model, model.map.places(now), truth);
  const { distance, center } = homeView(model.layout, places, yaw, pitch, width, height, insets, truth);
  return { camera: { target: [0, 0, 0], yaw, pitch, distance }, center };
}
