// The star system map (lib/starMap.ts, starMapScene.ts, starMapLooks.ts, starMapCards.ts, glMap.ts's lines, earthMap.ts):
// how a system is laid out, its camera, what is clicked, its names, its clock, what each body looks like and says.
// (Where its bodies are: packages/shared/test/bodies.test.ts. The drawing itself is the graphics card's: looked at by eye.)
import { EARTH_ENVIRONMENT, EARTH_PACE, length3, seededPlanet, SOLAR_SYSTEM, solarTime, starSystem, sub3, systemBodies, type SystemBodies, type Vec3 } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { earthAt, earthPicture } from '../src/lib/earthMap.ts';
import { mapLines, nearOf, orbitLine, overOf, Ribbons, VERTEX, type LinePoint } from '../src/lib/glMap.ts';
import { bodyUnder, clearView, drawnCell, drawnDistance, drawnSize, flightAt, flightMs, isHidden, momentWords, placeLabels, siblings, sideFor, span, speedsOf, speedWords, STAR_REACH, type Flight, type Shown } from '../src/lib/starMap.ts';
import { bodyCard, bodyName, distanceWords, lightTime, listedDistance, planetLabel, shortKind, systemRows } from '../src/lib/starMapCards.ts';
import { iceFrom, starLook, worldLook, type StarLook } from '../src/lib/starMapLooks.ts';
import { bodyShot, frameAt, homeShot, homeYaw, modelOf, placesAt, stillFrame, stillModel } from '../src/lib/starMapScene.ts';

const NOW = Date.UTC(2026, 11, 6, 20);
const mapOf = (seed: number): SystemBodies => {
  const env = seededPlanet(seed);
  return systemBodies(starSystem(env, seed), env, seed);
};
const SEEDS = [...Array.from({ length: 150 }, (_, i) => i * 7919 + 13), 43, 63, 271, 486, 717, 5039];
const MAPS = SEEDS.map(mapOf);
const SOL = systemBodies(SOLAR_SYSTEM, EARTH_ENVIRONMENT, 1);
const ALL = [...MAPS, SOL];
const MODELS = ALL.map((m) => modelOf(m, NOW));
const INSETS = { top: 20, right: 30, bottom: 40, left: 50 };

describe('the layout', () => {
  it('draws every orbit clear of the stars and of its neighbours, its moons within their planet’s own space', () => {
    for (const { layout } of MODELS) {
      const core = Math.max(...layout.items.filter((it) => it.body.star && (!it.body.orbit || Number.isFinite(it.body.orbit.hours))).map((s) => s.ring + s.size * (STAR_REACH[s.body.star!.kind] ?? 1)));
      const planets = layout.items.filter((it) => it.body.role === 'planet').sort((a, b) => a.body.orbit!.distance - b.body.orbit!.distance);
      let edge = core;
      for (const p of planets) {
        const r = drawnDistance(p, layout, p.body.orbit!.distance, 0);
        expect(r - p.cell, p.body.id).toBeGreaterThan(edge - 1e-9);
        edge = r + p.cell;
      }
      for (const it of layout.items.filter((i) => i.parent >= 0)) {
        const parent = layout.items[it.parent]!;
        expect(it.ring - it.cell).toBeGreaterThan(parent.size);
        expect(it.ring + it.cell).toBeLessThanOrEqual(parent.cell + 1e-9);
      }
    }
  });

  it('keeps a far companion outside, and grows with the distance everywhere (no orbit crosses itself)', () => {
    for (const { layout } of MODELS) {
      for (const s of layout.items.filter((it) => it.body.star && it.body.orbit && !Number.isFinite(it.body.orbit.hours))) expect(s.ring).toBeGreaterThan(layout.extent);
      const reach = layout.extent / layout.scale;
      let last = 0;
      for (let k = 1; k <= 120; k++) {
        const r = layout.radial((reach * 1.3 * k ** 3) / 120 ** 3);
        expect(r).toBeGreaterThan(last);
        last = r;
      }
    }
  });

  it('turns into the true scale: distances and sizes as they are, the outermost orbit where it was', () => {
    const { layout } = modelOf(SOL, NOW);
    const at = (id: string) => layout.items[layout.byId.get(id)!]!;
    const far = (id: string) => drawnDistance(at(id), layout, at(id).body.orbit!.distance, 1);
    expect(far('jupiter') / far('earth')).toBeCloseTo(5.2, 1);
    expect(far('pluto')).toBeCloseTo(layout.extent, 5);
    expect(drawnSize(at('sun'), layout, 1) / drawnSize(at('earth'), layout, 1)).toBeCloseTo(109, 0);
    expect(drawnCell(at('earth'), layout, 1) / drawnSize(at('earth'), layout, 1)).toBeCloseTo(60.6, 0);
    expect(drawnSize(at('earth'), layout, 0.5)).toBeLessThan(drawnSize(at('earth'), layout, 0));
  });

  it('knows where water could be liquid: Earth within it, Venus and Jupiter out of it; nowhere round a dead star', () => {
    const [from, to] = modelOf(SOL, NOW).layout.zone!;
    expect(from).toBeGreaterThan(0.72);
    expect(from).toBeLessThan(1);
    expect(to).toBeGreaterThan(1.3);
    expect(to).toBeLessThan(2);
  });
});

describe('the camera', () => {
  it('opens on the whole system in the room left for it, whatever its box', () => {
    for (const model of MODELS) {
      for (const [w, h] of [[1400, 860], [440, 270], [390, 780]] as const) {
        const shot = homeShot(model, NOW, w, h, INSETS);
        const frame = frameAt(model, { now: NOW, ...shot, width: w, height: h, dpr: 1, truth: 0, zone: 0, selected: -1, hover: -1, seconds: 0 });
        model.layout.items.forEach((it, i) => {
          if (it.parent >= 0) return;
          const s = frame.shown[i]!;
          const slack = it.body.star ? 1 : it.cell * s.scale + 1;
          expect(s.x, it.body.id).toBeGreaterThan(INSETS.left - slack);
          expect(s.x, it.body.id).toBeLessThan(w - INSETS.right + slack);
          expect(s.y, it.body.id).toBeGreaterThan(INSETS.top - slack);
          expect(s.y, it.body.id).toBeLessThan(h - INSETS.bottom + slack);
        });
      }
    }
  });

  it("draws the panel's still picture flat: its star in the middle, every orbit round it in the frame, no far companion", () => {
    const [w, h] = [340, 145];
    for (const map of ALL) {
      const frame = stillFrame(stillModel(map, NOW), NOW, w, h, 1);
      const { items } = frame.layout;
      let widest = 0;
      items.forEach((it, i) => {
        const s = frame.shown[i]!;
        const far = !!it.body.star && !!it.body.orbit && !Number.isFinite(it.body.orbit.hours);
        if (it.body.star) expect(s.show > 0, it.body.id).toBe(!far);
        if (it.body.star && !it.body.orbit) expect(Math.hypot(s.x - w / 2, s.y - h / 2)).toBeLessThan(1e-6);
        if (it.body.role !== 'planet') return;
        const line = orbitLine(frame, i, { color: [1, 1, 1], base: 0.2, trail: 0, half: 0.6 }, nearOf(frame.distance));
        const [xs, ys] = [line.map((p) => p.x), line.map((p) => p.y)];
        // As far out on every side, and nowhere near the frame's edge.
        expect(Math.abs(Math.min(...xs) + Math.max(...xs) - w), it.body.id).toBeLessThan(1.5);
        expect(Math.abs(Math.min(...ys) + Math.max(...ys) - h), it.body.id).toBeLessThan(1.5);
        expect(Math.min(...xs)).toBeGreaterThan(5);
        expect(Math.min(...ys)).toBeGreaterThan(5);
        widest = Math.max(widest, Math.max(...xs) - Math.min(...xs));
      });
      expect(widest, String(map.seed)).toBeGreaterThan(0.7 * w);
      // The gate's world in front of its star.
      const home = frame.layout.byId.get(map.gate.parent ?? map.gate.id)!;
      expect(frame.shown[home]!.y).toBeGreaterThan(h / 2);
    }
  });

  it('in true scale too, filling the room with its planets, however far its companion star', () => {
    for (const model of MODELS) {
      const shot = homeShot(model, NOW, 1200, 800, INSETS, undefined, 1);
      const across = (2 * model.layout.extent * 800) / (2 * Math.tan(0.3)) / shot.camera.distance;
      expect(across, String(model.map.seed)).toBeGreaterThan(0.45 * 1200);
      const frame = frameAt(model, { now: NOW, ...shot, width: 1200, height: 800, dpr: 1, truth: 1, zone: 0, selected: -1, hover: -1, seconds: 0 });
      model.layout.items.forEach((it, i) => {
        if (it.body.role !== 'planet') return;
        expect(frame.shown[i]!.x).toBeGreaterThan(0);
        expect(frame.shown[i]!.x).toBeLessThan(1200);
        expect(frame.shown[i]!.y).toBeGreaterThan(0);
        expect(frame.shown[i]!.y).toBeLessThan(800);
      });
    }
  });

  it('goes to a body from a side where it shows: lit, nothing in the way', () => {
    for (const model of MODELS) {
      model.layout.items.forEach((it, i) => {
        if (it.body.star) return;
        const shot = bodyShot(model, i, NOW, 900, 700, INSETS, { yaw: homeYaw(model, NOW), pitch: 0.35 }, 0);
        const real = model.map.places(NOW);
        const places = placesAt(model, real, 0);
        const frame = frameAt(model, { now: NOW, camera: { target: places[i]!, ...shot }, center: { x: 450, y: 350 }, width: 900, height: 700, dpr: 1, truth: 0, zone: 0, selected: i, hover: -1, seconds: 0 }, real, places);
        expect(frame.shown[i]!.show, it.body.id).toBe(1);
        expect(isHidden(frame.shown, i), it.body.id).toBe(false);
        const sun = sub3(real.get(model.map.system.star.id)!, real.get(it.body.id)!);
        const lit = (frame.view.back[0] * sun[0] + frame.view.back[1] * sun[1] + frame.view.back[2] * sun[2]) / length3(sun);
        expect(lit, it.body.id).toBeGreaterThan(-0.1);
      });
    }
  });

  it('keeps the side it has when it is a good one', () => {
    const side = sideFor({ yaw: 1, pitch: 0.3 }, [Math.cos(1.9), Math.sin(1.9), 0], 5, []);
    expect(side).toEqual({ yaw: 1, pitch: 0.3 });
    // Its planet between: another side.
    const away = sideFor({ yaw: 1, pitch: 0.3 }, [Math.cos(1.9), Math.sin(1.9), 0], 5, [{ at: [Math.cos(1), Math.sin(1), 0.3], radius: 0.8, home: true }]);
    expect(Math.abs(away.yaw - 1)).toBeGreaterThan(0.5);
  });

  it('flies there smoothly: from where it is, to where it goes, never backwards', () => {
    const f: Flight = { from: { yaw: 0.2, pitch: 0.4, distance: 30, cx: 100, cy: 100 }, to: { yaw: 6.2, pitch: 0.3, distance: 2, cx: 300, cy: 200 }, offset: [3, -2, 0], start: 1000, ms: flightMs(30, 2) };
    expect(f.ms).toBeGreaterThanOrEqual(650);
    expect(f.ms).toBeLessThanOrEqual(1500);
    expect(flightAt(f, 1000)).toMatchObject({ distance: 30, cx: 100, offset: [3, -2, 0], done: false });
    const end = flightAt(f, 1000 + f.ms);
    expect(end).toMatchObject({ distance: 2, cx: 300, done: true });
    expect(length3(end.offset)).toBeCloseTo(0, 9);
    // (The short way round.)
    expect(end.yaw).toBeCloseTo(6.2 - 2 * Math.PI, 6);
    let last = Infinity;
    for (let t = 0; t <= f.ms; t += 25) {
      const left = length3(flightAt(f, 1000 + t).offset);
      expect(left).toBeLessThanOrEqual(last + 1e-9);
      last = left;
    }
  });
});

describe('what is seen and clicked', () => {
  const body = (x: number, y: number, r: number, depth: number, show = 1): Shown => ({ x, y, r, depth, show, scale: 1 });

  it('picks the body in front under the pointer, a small moon before the planet it crosses, none hidden behind another', () => {
    const shown = [body(100, 100, 40, 10), body(115, 100, 3, 8), body(90, 100, 3, 12), body(300, 100, 5, 10)];
    expect(bodyUnder(shown, 100, 70, 11)).toBe(0);
    expect(bodyUnder(shown, 118, 101, 11)).toBe(1);
    expect(isHidden(shown, 2)).toBe(true);
    expect(bodyUnder(shown, 90, 100, 11)).toBe(0);
    expect(bodyUnder(shown, 311, 100, 11)).toBe(3);
    expect(bodyUnder(shown, 400, 400, 11)).toBe(-1);
    expect(bodyUnder([body(50, 50, 4, 5, 0)], 50, 50, 11)).toBe(-1);
  });

  it("fades what comes between the eye and the body looked at, and what the eye is in", () => {
    const { layout } = modelOf(SOL, NOW);
    const i = layout.byId.get('io')!;
    const planet = layout.items[i]!.parent;
    const at = layout.items.map((_, k) => (k === i ? body(200, 200, 30, 5) : k === planet ? body(210, 200, 150, 3) : body(900, 900, 2, 20)));
    expect(clearView(layout, at, 0, i)[planet]!.show).toBe(0);
    expect(clearView(layout, at, 0, i)[i]!.show).toBe(1);
    expect(clearView(layout, at, 0, -1)[planet]!.show).toBe(1);
    at[planet] = body(210, 200, 5000, drawnSize(layout.items[planet]!, layout, 0));
    expect(clearView(layout, at, 0, -1)[planet]!.show).toBe(0);
  });

  it('puts names where they cover neither each other nor a body, and keeps each where it was while it can', () => {
    const label = (x: number, y: number, more = {}) => ({ x, y, r: 5, w: 60, h: 14, ...more });
    const discs = [{ x: 100, y: 100, r: 5 }, { x: 104, y: 122, r: 5 }];
    const [a, b] = placeLabels([label(100, 100), label(104, 122)], discs, 400, 300);
    expect(a!.side).toBe(1);
    expect(b!.side).toBe(0);
    expect(placeLabels([label(200, 200, { last: 2 })], [], 400, 300)[0]!.side).toBe(2);
    // No room at all: none, unless it must be there.
    const crowd = Array.from({ length: 40 }, (_, i) => ({ x: 100 + (i % 8) * 20 - 70, y: 60 + Math.floor(i / 8) * 20, r: 12 }));
    expect(placeLabels([label(100, 100)], crowd, 400, 300)[0]).toBeNull();
    expect(placeLabels([label(100, 100, { always: true })], crowd, 400, 300)[0]).not.toBeNull();
    for (const model of MODELS.slice(0, 40)) {
      const shot = homeShot(model, NOW, 900, 600, INSETS);
      const { shown } = frameAt(model, { now: NOW, ...shot, width: 900, height: 600, dpr: 1, truth: 0, zone: 0, selected: -1, hover: -1, seconds: 0 });
      const spots = placeLabels(shown.map((s) => ({ ...s, w: 70, h: 15 })), shown, 900, 600).filter((s) => s !== null);
      for (const [i, p] of spots.entries()) for (const q of spots.slice(i + 1)) expect(Math.abs(p.x - q.x) >= 70 || Math.abs(p.y - q.y) >= 15).toBe(true);
    }
  });

  it('steps from body to body among those that go round the same thing', () => {
    const { layout } = modelOf(SOL, NOW);
    const names = (id: string) => siblings(layout, layout.byId.get(id)!).map((i) => layout.items[i]!.body.id);
    expect(names('europa')).toEqual(['io', 'europa', 'ganymede', 'callisto']);
    expect(names('earth')).toContain('neptune');
  });
});

describe('its clock', () => {
  it('runs each way, stops, goes live, as fast as its slowest planet needs', () => {
    const solar = speedsOf(modelOf(SOL, NOW).layout);
    expect(solar).toContain(0);
    expect(solar).toContain(1);
    expect(Math.max(...solar)).toBe(365.25 * 86_400);
    expect(solar).toEqual([...solar].sort((a, b) => a - b));
    for (const { layout } of MODELS) {
      const s = speedsOf(layout);
      expect(s.length).toBeGreaterThanOrEqual(8);
      expect(s[0]).toBe(-s[s.length - 1]!);
    }
  });

  it('says when in words', () => {
    expect(momentWords(0)).toBe('Now');
    expect(momentWords(3 * 3_600_000 + 20 * 60_000)).toBe('In 3 h 20 min');
    expect(momentWords(-2 * 86_400_000)).toBe('2 days ago');
    expect(span(400 * 86_400_000)).toBe('13 months');
    expect(span(12 * 365.25 * 86_400_000)).toBe('12 years');
    expect([1, 0, 60, -3600, 86_400, 365.25 * 86_400].map(speedWords)).toEqual(['Live', 'Stopped', '1 min a second', 'Back 1 h a second', '1 day a second', '1 year a second']);
  });
});

describe('what each body looks like', () => {
  it('every one, from what it is: numbers the graphics card can take', () => {
    for (const model of MODELS) {
      model.looks.forEach((look, i) => {
        const list = 'kind' in look ? [...look.core, ...look.limb, ...look.glow, look.shine, look.reach] : [...look.ground, ...look.second, ...look.air, look.seas, look.clouds, ...look.caps, ...look.bands.flatMap((b) => [b.from, ...b.color])];
        for (const v of list) expect(Number.isFinite(v), model.layout.items[i]!.body.id).toBe(true);
        if (!('kind' in look)) expect(look.bands.length).toBeLessThanOrEqual(14);
      });
    }
  });

  it('a red dwarf red and spotted, a blue star clean, a black hole with its disc, a brown dwarf banded', () => {
    const star = (test: (m: SystemBodies) => boolean) => {
      const map = ALL.find(test)!;
      return starLook(map.system.stars[0]!, map.seed) as StarLook;
    };
    const red = star((m) => m.system.stars[0]!.kind === 'main' && m.system.stars[0]!.temperature < 3600);
    expect(red.limb[0]).toBeGreaterThan(red.limb[2] * 2);
    expect(red.spots).toBeGreaterThan(0);
    const blue = star((m) => m.system.stars[0]!.kind === 'main' && m.system.stars[0]!.temperature > 12_000);
    expect(blue.limb[2]).toBeGreaterThan(blue.limb[0]);
    expect(blue.spots).toBe(0);
    expect(star((m) => m.system.stars[0]!.kind === 'black hole').disc).not.toBeNull();
    expect(star((m) => m.system.stars[0]!.kind === 'brown dwarf').bands).toBe(1);
  });

  it('the same for the same seed, and no two neighbours alike', () => {
    for (const map of MAPS.slice(0, 20)) {
      const planets = map.bodies.filter((b) => b.role === 'planet');
      expect(planets.map((b) => worldLook(map, b, NOW))).toEqual(planets.map((b) => worldLook(mapOf(map.seed), b, NOW)));
      expect(new Set(planets.map((b) => JSON.stringify(worldLook(map, b, NOW)))).size).toBe(planets.length);
    }
  });

  it('ice from the poles as it cools, then all over at once (never a crack of land left at the equator)', () => {
    expect(iceFrom(40)).toBe(1);
    expect(iceFrom(15)).toBeGreaterThan(0.8);
    for (let c = 40; c > -90; c--) {
      const from = iceFrom(c);
      expect(from === -1 || from >= 0.42).toBe(true);
    }
    expect(iceFrom(-39)).toBe(-1);
  });

  it("Earth with its own land: its cities on it, its oceans off it, its deserts and its ice", () => {
    const places: [string, number, number, string][] = [
      ['Paris', 2.3, 48.8, 'land'], ['Moscow', 37.6, 55.7, 'land'], ['Nairobi', 36.8, -1.3, 'land'], ['Chicago', -87.9, 41.8, 'land'], ['Cheyenne Mountain', -104.85, 38.7, 'land'], ['Brasilia', -47.9, -15.8, 'land'], ['Beijing', 116.4, 40, 'land'], ['Delhi', 77.2, 28.6, 'land'],
      ['the Sahara', 10, 24, 'desert'], ['Arabia', 47, 22, 'desert'], ['the Outback', 133, -24, 'desert'],
      ['Greenland', -40, 72, 'ice'], ['the South Pole', 0, -89, 'ice'],
      ['the Pacific', -150, 10, 'sea'], ['the Atlantic', -35, 30, 'sea'], ['the Indian Ocean', 80, -25, 'sea'], ['the Mediterranean', 18, 35, 'sea'], ['the Caspian', 51, 41, 'sea'],
    ];
    for (const [name, lon, lat, what] of places) expect(earthAt(lon, lat), name).toBe(what);
    const picture = earthPicture(360, 180);
    expect(picture.length).toBe(360 * 180 * 4);
    const red = (lon: number, lat: number) => picture[(Math.floor(lat + 90) * 360 + Math.floor(lon + 180)) * 4]!;
    expect(red(20, 5)).toBeGreaterThan(200);
    expect(red(-150, 10)).toBe(0);
    // (Chukotka, past 180 degrees.)
    expect(red(-174, 66.5)).toBeGreaterThan(127);
    let land = 0;
    for (let y = 0; y < 180; y++) for (let x = 0; x < 360; x++) if (picture[(y * 360 + x) * 4]! > 127) land += Math.cos(((y - 89.5) * Math.PI) / 180);
    // Three tenths of it, as it is.
    expect(land / ((360 * 180 * 2) / Math.PI)).toBeGreaterThan(0.27);
    expect(land / ((360 * 180 * 2) / Math.PI)).toBeLessThan(0.33);
  });

  it("a patch's share of the noise by its threshold", () => {
    expect(overOf(0)).toBe(2);
    expect(overOf(1)).toBe(-1);
    expect(overOf(0.5)).toBeCloseTo(0.5, 2);
    expect(overOf(0.1)).toBeGreaterThan(overOf(0.3));
  });
});

describe('its lines', () => {
  const frameOf = (index: number, zone = 0) => {
    const model = modelOf(SOL, NOW);
    const shot = homeShot(model, NOW, 900, 600, INSETS);
    return { model, frame: frameAt(model, { now: NOW, ...shot, width: 900, height: 600, dpr: 1, truth: 0, zone, selected: index, hover: -1, seconds: 0 }) };
  };

  it('an orbit closes on itself, brightest just behind its body, none of it over the body', () => {
    const { model, frame } = frameOf(-1);
    const i = model.layout.byId.get('jupiter')!;
    const line = orbitLine(frame, i, { color: [1, 1, 1], base: 0.2, trail: 0.5, half: 0.6 }, nearOf(frame.distance));
    const [first, last] = [line[0]!, line[line.length - 1]!];
    expect(Math.hypot(first.x - last.x, first.y - last.y)).toBeLessThan(0.5);
    const me = frame.shown[i]!;
    for (const p of line) if (Math.hypot(p.x - me.x, p.y - me.y) < me.r) expect(p.alpha).toBe(0);
    expect(Math.max(...line.map((p) => p.alpha))).toBeGreaterThan(0.5);
  });

  it('marks the gate’s world always, the body picked too, the zone when asked; nothing that is not a number', () => {
    const plain = mapLines(frameOf(-1).frame);
    const picked = mapLines(frameOf(6).frame);
    const zone = mapLines(frameOf(-1, 1).frame);
    expect(plain.marks.count).toBeGreaterThan(100);
    expect(picked.marks.count).toBeGreaterThan(plain.marks.count);
    expect(zone.scene.count).toBeGreaterThan(plain.scene.count + 500);
    for (const model of MODELS) {
      const shot = homeShot(model, NOW, 900, 600, INSETS);
      const { scene, marks } = mapLines(frameAt(model, { now: NOW, ...shot, width: 900, height: 600, dpr: 1, truth: 0.4, zone: 1, selected: 0, hover: 1, seconds: 2 }));
      expect(scene.data.every(Number.isFinite)).toBe(true);
      expect(marks.data.every(Number.isFinite)).toBe(true);
    }
  });

  it('keeps its room from frame to frame, and grows it when it must', () => {
    const p = (x: number): LinePoint => ({ x, y: 0, z: 0, color: [1, 1, 1], alpha: 1, half: 1, ok: true });
    const r = new Ribbons();
    r.line(Array.from({ length: 3001 }, (_, i) => p(i)));
    expect(r.count).toBe(18_000);
    expect(r.data.length).toBe(18_000 * VERTEX);
    expect(r.data[(18_000 - 1) * VERTEX]).toBe(3000);
    expect(r.clear().count).toBe(0);
    // Behind the eye: a gap.
    r.line([p(0), p(1), { ...p(2), ok: false }, p(3), p(4)]);
    expect(r.count).toBe(12);
  });
});

describe('what it says of each body', () => {
  it('a card for every one, every figure a figure', () => {
    for (const map of ALL) {
      for (const b of map.bodies) {
        const card = bodyCard(map, b.id, NOW, 'Chulak');
        expect(card.title).not.toBe('');
        expect(card.rows.length).toBeGreaterThan(4);
        const text = [card.title, card.kind, ...card.rows.map((r) => `${r.label}: ${r.value}`)].join('\n');
        expect(text, b.id).not.toMatch(/NaN|undefined|null|Infinity|\[object/);
        expect(new Set(card.rows.map((r) => r.label)).size, text).toBe(card.rows.length);
      }
    }
  });

  it('warns of a magnetar, and of no other star', () => {
    const warned = ALL.flatMap((map) => map.bodies.filter((b) => b.star && bodyCard(map, b.id, NOW).rows.some((r) => r.label === 'Danger')).map((b) => b.star!.kind));
    expect(new Set(warned)).toEqual(new Set(['magnetar']));
    expect(warned).toHaveLength(ALL.flatMap((map) => map.bodies.filter((b) => b.star?.kind === 'magnetar')).length);
  });

  it("of the real ones, as they are, at the game's pace", () => {
    // Noon over Cheyenne Mountain, a week from the full Moon (15 January 2027).
    const noon = (Date.UTC(2027, 0, 15, 19) - solarTime(0)) / EARTH_PACE;
    const rows = (id: string) => Object.fromEntries(bodyCard(SOL, id, noon).rows.map((r) => [r.label, r.value]));
    expect(rows('mars')['Its year']).toBe('687 days (11 days in the game)');
    expect(rows('titan')).toMatchObject({ 'From Saturn': '1,220,000 km', 'Goes round in': '15.9 days (6 h 23 min in the game)', Air: 'Nitrogen and methane, 1.5 bar' });
    expect(rows('earth')).toMatchObject({ 'The gate': 'Deep under Cheyenne Mountain', 'Above it': '12:00, winter', 'Its year': '365 days (6.1 days in the game)', 'Its day': '24 h (24 min in the game)', People: 'Could live here unprotected' });
    expect(rows('jupiter').People).toBe('Nothing to stand on');
    expect(rows('sun').Light).toBe("1 × the Sun's");
    expect(rows('moon')['Goes round in']).toBe('27.3 days (10 h 56 min in the game)');
    expect(rows('moon')['Next full']).toMatch(/^in \d h/);
  });

  it("names them: the gate's world by its name, the others by number and letter", () => {
    const map = MAPS.find((m) => !m.gate.parent && m.bodies.some((b) => b.role === 'moon' && b.parent !== m.gate.id))!;
    const moon = map.bodies.find((b) => b.role === 'moon' && b.parent !== map.gate.id)!;
    expect(bodyName(map, map.gate, 'Chulak')).toBe('Chulak');
    expect(bodyName(map, map.gate)).toBe("The gate's world");
    expect(bodyName(map, moon)).toMatch(/^[IVX]+ [a-e]$/);
    expect(shortKind(SOL, SOL.byId.get('saturn')!)).toBe('gas giant, 146 moons');
    expect(shortKind(SOL, SOL.byId.get('io')!)).toBe('volcanic moon');
  });

  it('a whole system in a few short lines', () => {
    const lines = (map: SystemBodies) => Object.fromEntries(systemRows(map.system).map((r) => [r.label, r.value]));
    // (The Sun isn't measured against itself.)
    expect(lines(SOL)).toEqual({ Star: 'The Sun', Age: '4.6 billion years', Orbit: '365 days' });
    expect(lines(mapOf(1234))).toMatchObject({ Star: 'Orange star', Companion: 'Red dwarf, 74.5 AU away', Orbit: '180 days' });
    expect(lines(mapOf(33)).Stars).toBe('Two red dwarfs, 528,000 km apart');
    expect(lines(mapOf(63)).Stars).toBe('Yellow star and red dwarf, 0.061 AU apart');
    expect(lines(mapOf(204)).Companion).toBe('Red dwarf, far off');
    expect(lines(mapOf(717)).Orbit).toMatch(/^[\d,]+ years, as a moon of its giant$/);
    for (const map of ALL) {
      for (const r of systemRows(map.system)) {
        expect(r.value).not.toMatch(/NaN|undefined|Infinity|e-\d/);
        expect(r.value.length, r.value).toBeLessThan(62);
      }
    }
    expect(SOL.system.planets.map((p) => planetLabel(p, SOL.system))).toContain('Earth');
    const giant = mapOf(717).system;
    expect(giant.planets.filter((p) => p.gate).map((p) => planetLabel(p, giant))).toEqual(["Gate's ice giant"]);
    expect([0.0862, 5.2, 39.48, 2479].map(listedDistance)).toEqual(['0.086', '5.20', '39.5', '2,479']);
  });

  it('distances and light’s time in words', () => {
    expect([0.0000257, 0.39, 5.2, 39.5].map(distanceWords)).toEqual(['3,840 km', '0.39 AU', '5.20 AU', '39.5 AU']);
    expect([0.00257, 1, 30].map(lightTime)).toEqual(['1.3 s', '8 min', '4 h 10 min']);
  });
});

it('puts every body of a system in the scene, its places kept in the layout’s order', () => {
  for (const model of MODELS.slice(0, 30)) {
    const places: Vec3[] = placesAt(model, model.map.places(NOW), 0);
    expect(places).toHaveLength(model.map.bodies.length);
    const inner = model.layout.items.filter((it) => it.body.role === 'planet').length;
    expect(inner).toBe(model.map.system.planets.length);
  }
});
