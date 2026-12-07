// The galaxy map (the owner's request, 2026-12-07): the star systems of the address book, and only those (its filters are the
// book's own, lib/state.ts `addressBook`; the hidden worlds once found), each where its address says. A click picks one: its
// card says what it is, sets it as the destination (its symbols lit on the DHD, as the book does) or goes down into its star
// system, as a double click or the wheel does: one movement from the whole galaxy to its planets (lib/galaxyMap.ts
// `diveAt`), in the one canvas the two maps share (features/MapPanel.tsx). Drag turns it, the right button or two fingers
// move it, the wheel nears what is under the pointer; the arrows go from system to system. Drawn on the game clock's beat, only
// when something moved. Nothing of it is kept in the browser but whether its panel is open.
import { systemBodies, type Vec3 } from '@stargate/shared';
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent as ReactPointerEvent } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import { CLIMB_MS, DIVE_MS, HOME_YAW, NEAREST, diveAt, heldTarget, homeCamera, keptUnder, knownSystems, pickDistance, planeUnder, scaleBar, searched, shortLightYears, systemCard, systemUnder, toward, zoomedTarget, type KnownSystem, type SystemShot } from '../lib/galaxyMap.ts';
import type { Mark } from '../lib/glGalaxy.ts';
import { ORANGE, PICKED, Ribbons, gateMark, ringMark, type LinePoint, type MapFrame } from '../lib/glMap.ts';
import { worldOf } from '../lib/planetDetails.ts';
import { flightAt, flightMs, focal, insetsOf, placeLabels, project, sizeOf, viewOf, type Flight, type MapCamera, type MapSize, type Shown, type View } from '../lib/starMap.ts';
import type { C3 } from '../lib/starMapLooks.ts';
import { frameAt, homeShot, modelOf, type MapModel } from '../lib/starMapScene.ts';
import { addressBook } from '../lib/state.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';
import { AddressFilters, Star, setDestination } from './AddressBook.tsx';
import type { MapStage } from './StarMap.tsx';

/** What the map keeps while one of its systems is visited: where it was seen from (null: whole), what was picked, the search. */
export type GalaxyMemory = { camera: MapCamera | null; selected: number | null; query: string };

type Camera = MapCamera & {
  want: number;
  /** What stays put on the screen as it nears, and where. */
  pivot: { at: Vec3; x: number; y: number } | null;
  cx: number;
  cy: number;
};
/** The way into a system, or out of it: how far along (0 the galaxy, 1 the system), both its ends. */
type Dive = { id: number; u: number; at: Vec3; model: MapModel; from: { camera: MapCamera; center: { x: number; y: number } }; to: SystemShot };

/** Nearer than that to a system picked or pointed at, light years: into it. */
const INTO = 700;
const PALE: C3 = [0.72, 0.8, 1];
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

let pen: CanvasRenderingContext2D | null = null;
const widths = new Map<string, number>();
/** A name's width, px, measured without touching the page. */
function widthOf(text: string, bold: boolean): number {
  const key = `${bold}${text}`;
  let w = widths.get(key);
  if (w === undefined) {
    pen ??= document.createElement('canvas').getContext('2d');
    if (!pen) return text.length * 7;
    pen.font = `${bold ? 600 : 400} 12px 'Exo 2', Arial, sans-serif`;
    w = Math.ceil(pen.measureText(text).width) + 5;
    widths.set(key, w);
  }
  return w;
}

export function GalaxyMap({
  stage,
  memory,
  enter,
  out,
  onEnter,
  onArrived,
}: {
  stage: MapStage;
  memory: GalaxyMemory;
  /** The system to go down into (null: none, or back up from it). */
  enter: number | null;
  /** The system it comes up from, as its map showed it. */
  out: { id: number; shot: SystemShot } | null;
  onEnter: (id: number) => void;
  onArrived: (id: number) => void;
}) {
  const planets = useStore((s) => s.planets);
  const planet = useStore(currentPlanet);
  const filters = useStore((s) => s.ui.addressFilters);
  const bookmarks = useStore((s) => s.bookmarks);
  const lit = useStore((s) => s.ui.selected);
  const systems = useMemo(() => (planet ? knownSystems(addressBook(planets, planet, filters, bookmarks)) : []), [planets, planet, filters, bookmarks]);
  const [query, setQuery] = useState(memory.query);
  const found = useMemo(() => searched(systems, query), [systems, query]);
  const [selected, setSelected] = useState(memory.selected);
  const [size, setSize] = useState<MapSize>('small');
  const [listOpen, setListOpen] = useState(false);
  const [failed, setFailed] = useState(false);
  /** On the way into a system or out of one: the list and the card out of the way over the whole window. */
  const [diving, setDiving] = useState(out !== null || enter !== null);
  const [, tick] = useState(0);
  const picked = systems.find((s) => s.id === selected) ?? null;
  const { full } = stage;
  const root = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const holder = useRef<HTMLDivElement>(null);
  const labels = useRef<HTMLDivElement>(null);
  const bar = useRef<HTMLDivElement>(null);
  const destination = lit ? (systems.find((s) => s.entry.sequence === lit)?.id ?? null) : null;

  const live = useRef({
    camera: null as Camera | null,
    flight: null as { way: Flight; to: Vec3 } | null,
    dive: null as Dive | null,
    home: null as ReturnType<typeof homeCamera> | null,
    view: null as View | null,
    width: 0,
    height: 0,
    last: -1,
    ticked: 0,
    dirty: true,
    hover: -1,
    shown: [] as Shown[],
    mouse: null as { x: number; y: number } | null,
    pointers: new Map<number, { x: number; y: number }>(),
    moved: 0,
    /** The last click: another right after it is a double click. */
    click: { at: -1e9, x: 0, y: 0 },
    pinch: null as { apart: number; x: number; y: number } | null,
    names: new Map<number, { el: HTMLSpanElement; on: boolean; side: number | undefined }>(),
    /** Where the list was scrolled to as a system was picked. */
    scrolled: 0,
    ways: new Ribbons(),
    marks: new Ribbons(),
  });
  const now = useRef({ systems, found, selected, destination, size, full, enter, onEnter, onArrived });
  now.current = { systems, found, selected, destination, size, full, enter, onEnter, onArrived };
  useEffect(() => {
    live.current.dirty = true;
    live.current.hover = -1;
  }, [systems, found, selected, destination]);

  const insets = useCallback(() => {
    const l = live.current;
    const n = now.current;
    const ins = insetsOf(n.size, 'panel', n.full, n.selected !== null, l.height > l.width * 1.1);
    return n.full ? { ...ins, left: n.size === 'wide' ? 282 : ins.left, bottom: 30 } : { ...ins, top: 8, bottom: 8 };
  }, []);
  /** The system under a point of the map. */
  const under = useCallback((p: { x: number; y: number }, slack: number) => {
    const n = now.current;
    return systemUnder(live.current.shown, p.x, p.y, slack, (i) => {
      const s = n.systems[i]!;
      return s.entry.kind === 'self' || s.id === n.selected || s.id === n.destination;
    });
  }, []);
  /** Where what is looked at goes on the screen: the middle of the room there is; the whole galaxy, fitted in it. */
  const centerAt = useCallback((distance: number) => {
    const l = live.current;
    const ins = insets();
    const k = smooth(0.45, 1, distance / l.home!.camera.distance);
    const [x, y] = [ins.left + (l.width - ins.left - ins.right) / 2, ins.top + (l.height - ins.top - ins.bottom) / 2];
    return { x: x + (l.home!.center.x - x) * k, y: y + (l.home!.center.y - y) * k };
  }, []);

  /** The camera on its way to a place, or back to the whole galaxy. */
  const fly = useCallback((to: Vec3 | null, distance = Infinity) => {
    const l = live.current;
    const cam = l.camera;
    if (!cam || !l.home || l.dive) return;
    const whole = l.home.camera;
    const far = Math.min(distance, whole.distance);
    const goal = heldTarget(to ?? whole.target, far, whole.distance);
    const at = centerAt(far);
    l.flight = {
      to: goal,
      way: {
        from: { yaw: cam.yaw, pitch: cam.pitch, distance: cam.distance, cx: cam.cx, cy: cam.cy },
        to: { yaw: to ? cam.yaw : HOME_YAW, pitch: to ? Math.max(0.35, cam.pitch) : whole.pitch, distance: far, cx: at.x, cy: at.y },
        offset: [cam.target[0] - goal[0], cam.target[1] - goal[1], cam.target[2] - goal[2]],
        start: performance.now(),
        ms: flightMs(cam.distance, far),
      },
    };
    l.dirty = true;
  }, []);

  const pick = useCallback((system: KnownSystem | null) => {
    const l = live.current;
    if (l.dive) return;
    const body = root.current?.closest('.detailsBody');
    if (system && now.current.selected === null && body) l.scrolled = body.scrollTop;
    now.current.selected = system?.id ?? null;
    setSelected(system?.id ?? null);
    setListOpen(false);
    l.dirty = true;
    if (system) fly(system.at, pickDistance(l.flight?.way.to.distance ?? l.camera?.want ?? Infinity, system.far, l.width, l.height, insets()));
  }, []);
  // (The list back where it was left once the card is closed; the card from its top.)
  useEffect(() => {
    const body = root.current?.closest('.detailsBody');
    if (body) body.scrollTop = selected === null ? live.current.scrolled : 0;
  }, [selected]);

  /** Down into a system. */
  const go = useCallback((id: number) => {
    now.current.selected = id;
    setSelected(id);
    setListOpen(false);
    now.current.onEnter(id);
  }, []);

  /** Both ends of the way into a system: the galaxy as it is seen now, the system's map as it opens (or as it was: `shot`). */
  const diveFor = useCallback((id: number, u: number, shot: SystemShot | null): Dive | null => {
    const l = live.current;
    const n = now.current;
    const system = n.systems.find((s) => s.id === id);
    const cam = l.camera;
    if (!system || !cam || !l.width) return null;
    const { env, system: stars } = worldOf(system.entry.planet);
    const t = serverNow();
    const model = modelOf(systemBodies(stars, env, system.entry.planet.seed), shot?.now ?? t);
    const open = homeShot(model, t, l.width, l.height, insetsOf(n.size, 'panel', n.full, false, l.height > l.width * 1.1));
    return { id, u, at: system.at, model, from: { camera: { target: cam.target, yaw: cam.yaw, pitch: cam.pitch, distance: cam.distance }, center: { x: cam.cx, y: cam.cy } }, to: shot ?? { ...open, truth: 0, now: t } };
  }, []);

  // Its box, as it changes: the whole galaxy fitted again, or what it looks at back in the middle.
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const fit = () => {
      const l = live.current;
      const [w, h] = [el.clientWidth, el.clientHeight];
      if (w < 20 || h < 20 || (w === l.width && h === l.height)) return;
      const whole = !l.home || !l.camera || l.camera.want > l.home.camera.distance * 0.97;
      [l.width, l.height] = [w, h];
      now.current.size = sizeOf(w, h);
      setSize(now.current.size);
      l.home = homeCamera(w, h, insets());
      const camera = (l.camera ? (whole ? null : l.camera) : memory.camera) ?? l.home.camera;
      const distance = Math.min(camera.distance, l.home.camera.distance);
      const at = centerAt(distance);
      l.camera = { target: camera.target, yaw: camera.yaw, pitch: camera.pitch, distance, want: distance, pivot: null, cx: at.x, cy: at.y };
      l.flight = null;
      if (l.dive) l.dive = diveFor(l.dive.id, l.dive.u, now.current.enter === null ? l.dive.to : null);
      l.dirty = true;
    };
    fit();
    if (out) live.current.dive = diveFor(out.id, 1, out.shot);
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // A card opened or closed over it: the whole galaxy fitted in the room left.
  useEffect(() => {
    const l = live.current;
    if (!l.home || !l.camera) return;
    const whole = l.camera.want > l.home.camera.distance * 0.97;
    l.home = homeCamera(l.width, l.height, insets());
    if (whole && !l.dive && !l.flight) fly(null);
  }, [picked === null, full, size]);

  // Into a system (turned back halfway, back the same way: the beat's part).
  useEffect(() => {
    const l = live.current;
    if (enter === null || l.dive?.id === enter) return;
    l.flight = null;
    l.dive = stage.renderer() ? diveFor(enter, 0, null) : null;
    setDiving(l.dive !== null);
    l.dirty = true;
    // (Not on the map, the book's filters hiding it, or no map: there at once.)
    if (!l.dive) queueMicrotask(() => now.current.onArrived(enter));
  }, [enter]);

  // ---------------------------------------------------------------------------------------- drawn on the beat

  useEffect(() => {
    const renderer = stage.renderer();
    if (!renderer) {
      setFailed(true);
      return;
    }
    holder.current!.append(renderer.canvas);
    live.current.dirty = true;

    /** The ways: from here to what is picked, to the destination (an arc over the galaxy); how high over its plane they are. */
    const drawWays = (camera: MapCamera, view: View, here: number, small: boolean, show: number) => {
      const l = live.current;
      const n = now.current;
      l.ways.clear();
      l.marks.clear();
      if (show <= 0.01) return;
      const least = camera.distance * 0.02;
      const point = (p: Vec3, color: C3, alpha: number, half: number): LinePoint => {
        const at = project(view, p);
        return { x: at.x, y: at.y, z: -1, color, alpha: alpha * show, half, ok: at.depth > least && Math.abs(at.x) < 30_000 && Math.abs(at.y) < 30_000 };
      };
      const from = n.systems[here];
      const stem = (s: KnownSystem | undefined, color: C3) => {
        if (!s || Math.abs(s.at[2]) / camera.distance < 0.004) return;
        l.ways.line([0, 0.5, 1].map((t) => point([s.at[0], s.at[1], s.at[2] * (1 - t)], color, 0.5 - 0.3 * t, 0.45)));
        const foot = camera.distance * 0.006;
        l.ways.line([-1, 1].map((k) => point([s.at[0] + k * foot, s.at[1], 0], color, 0.45, 0.45)));
        l.ways.line([-1, 1].map((k) => point([s.at[0], s.at[1] + k * foot, 0], color, 0.45, 0.45)));
      };
      const way = (to: KnownSystem | undefined, color: C3, alpha: number, half: number, glow: number) => {
        if (!from || !to || to === from) return;
        const high = 0.13 * to.far;
        const line = Array.from({ length: 65 }, (_, k) => {
          const t = k / 64;
          return point([from.at[0] + (to.at[0] - from.at[0]) * t, from.at[1] + (to.at[1] - from.at[1]) * t, from.at[2] + (to.at[2] - from.at[2]) * t + 4 * t * (1 - t) * high], color, alpha, half);
        });
        if (glow) l.ways.line(line.map((p) => ({ ...p, alpha: glow * show, half: 5 })), true);
        l.ways.line(line);
      };
      const byId = (id: number | null) => (id === null ? undefined : n.systems.find((s) => s.id === id));
      const hover = n.systems[l.hover];
      const chosen = byId(n.selected);
      const goal = byId(n.destination);
      if (chosen !== goal) way(chosen, PALE, chosen?.shut ? 0.22 : 0.5, 0.5, 0);
      way(goal, ORANGE, 0.95, 0.8, 0.3);
      for (const s of new Set([from, hover, chosen, goal])) stem(s, s === goal || s === from ? ORANGE : PALE);
      const spot = (s: KnownSystem | undefined) => {
        const at = s && l.shown[n.systems.indexOf(s)];
        return at && at.show > 0 ? at : null;
      };
      const [a, b, c, d] = [spot(from), spot(goal), spot(chosen), spot(hover)];
      if (a) gateMark(l.marks, a, small, show);
      if (b) {
        ringMark(l.marks, b, small ? 3.4 : 4.4, ORANGE, 0.95 * show, 0.8);
        ringMark(l.marks, b, small ? 6 : 7.6, ORANGE, 0.5 * show, 0.5);
      }
      if (c && chosen !== goal && chosen !== from) ringMark(l.marks, c, 4.5, PICKED, 0.9 * show, 0.6);
      if (d && hover !== chosen && hover !== goal && hover !== from) ringMark(l.marks, d, 4.5, PICKED, 0.5 * show, 0.6);
    };

    /** The names that fit: what matters first, then the nearest; one that shows keeps its place while it can. */
    const names = (show: number, small: boolean, here: number, keep: Set<number> | null) => {
      const l = live.current;
      const n = now.current;
      const host = labels.current;
      if (!host) return;
      const many = small ? (l.camera!.distance < 16_000 || (keep && keep.size < 30) ? 14 : 0) : Math.min(70, Math.max(12, Math.round((l.width * l.height) / 21_000)));
      // (None behind the list or the card.)
      const ins = insets();
      const [x0, x1] = n.full && !small ? [n.size === 'wide' ? ins.left : 0, n.selected !== null ? l.width - ins.right + 14 : l.width] : [0, l.width];
      const ranked = n.systems
        .map((s, i) => ({ s, i, at: l.shown[i]!, had: l.names.get(s.id), rank: i === l.hover ? 0 : s.id === n.selected ? 1 : s.id === n.destination ? 2 : i === here ? 3 : s.entry.favourite ? 4 : s.id === 1 ? 5 : s.shut ? 7 : 6 }))
        .filter(({ at, rank }) => show > 0 && at.show === 1 && at.x > x0 && at.y > 0 && at.x < x1 && at.y < l.height && (rank < 5 || many > 0))
        .sort((a, b) => a.rank - b.rank || Number(b.had?.on ?? false) - Number(a.had?.on ?? false) || a.i - b.i)
        .slice(0, 8 + many * 2);
      const words = ranked.map(({ s, rank, i }) => (rank === 0 && i !== here ? `${s.name} · ${shortLightYears(s.far)}` : s.name));
      const spots = placeLabels(
        ranked.map(({ at, rank, had, i }, k) => ({ x: at.x, y: at.y, r: at.r + (rank < 4 ? (i === here ? 8 : 7) : 2), w: widthOf(words[k]!, i === here), h: 15, always: rank < 4, last: had?.side })),
        l.shown.filter((s) => s.show === 1),
        l.width,
        l.height,
      );
      const on = new Set<number>();
      let left = 8 + many;
      ranked.forEach(({ s, i, rank }, k) => {
        const spot = spots[k];
        if (!spot || left <= 0) return;
        left--;
        on.add(s.id);
        let name = l.names.get(s.id);
        if (!name) {
          name = { el: document.createElement('span'), on: false, side: undefined };
          host.append(name.el);
          l.names.set(s.id, name);
        }
        name.on = true;
        name.side = spot.side;
        if (name.el.textContent !== words[k]) name.el.textContent = words[k]!;
        const style = i === here ? 'sm-label sm-here' : s.id === n.destination ? 'sm-label sm-goal' : rank < 2 ? 'sm-label sm-on' : s.shut ? 'sm-label sm-shut' : 'sm-label';
        if (name.el.className !== style) name.el.className = style;
        name.el.style.opacity = String(show);
        name.el.style.transform = `translate(${Math.round(spot.x)}px, ${Math.round(spot.y)}px)`;
      });
      for (const [id, name] of l.names) {
        if (on.has(id) || !name.on) continue;
        name.on = false;
        name.el.style.opacity = '0';
      }
    };

    const scale = (camera: MapCamera, show: number) => {
      const el = bar.current;
      if (!el) return;
      const { ly, width } = scaleBar(focal(live.current.height) / camera.distance);
      el.style.width = `${width.toFixed(1)}px`;
      el.style.opacity = show < 1 ? '0' : '1';
      const text = shortLightYears(ly);
      if (el.textContent !== text) el.textContent = text;
    };

    const draw = (beat: number) => {
      const l = live.current;
      const n = now.current;
      // (A beat that comes late never jumps the way on.)
      const dt = l.last < 0 ? 0 : Math.min(50, beat - l.last);
      l.last = beat;
      const cam = l.camera;
      if (!cam || !l.home || !l.width) return;
      if (renderer.failed) {
        setFailed(true);
        if (n.enter !== null) n.onArrived(n.enter);
        return;
      }
      if (beat - l.ticked > 5000) {
        l.ticked = beat;
        tick((k) => k + 1);
      }
      let moving = false;
      if (l.dive) moving = true;
      else if (l.flight) {
        const f = flightAt(l.flight.way, performance.now());
        const { to, way } = l.flight;
        Object.assign(cam, { yaw: f.yaw, pitch: f.pitch, distance: Math.min(f.distance, l.home.camera.distance * 1.05), cx: f.cx, cy: f.cy, want: way.to.distance, pivot: null, target: [to[0] + f.offset[0], to[1] + f.offset[1], to[2] + f.offset[2]] });
        if (f.done) l.flight = null;
        moving = true;
      } else {
        if (Math.abs(cam.want / cam.distance - 1) > 1e-4) {
          const next = cam.distance * Math.pow(cam.want / cam.distance, 1 - Math.exp(-dt / 85));
          if (cam.pivot) cam.target = zoomedTarget(cam.target, cam.pivot.at, next / cam.distance);
          cam.distance = next;
          moving = true;
        }
        const at = centerAt(cam.distance);
        if (Math.abs(at.x - cam.cx) + Math.abs(at.y - cam.cy) > 0.3) {
          const k = 1 - Math.exp(-dt / 110);
          cam.cx += (at.x - cam.cx) * k;
          cam.cy += (at.y - cam.cy) * k;
          moving = true;
        }
        if (moving) {
          if (cam.pivot) cam.target = keptUnder(cam, l.width, l.height, { x: cam.cx, y: cam.cy }, cam.pivot.at, cam.pivot);
          cam.target = heldTarget(cam.target, cam.distance, l.home.camera.distance);
        }
      }
      if (!moving && !l.dirty) return;

      const { dive } = l;
      if (dive) dive.u = Math.min(1, Math.max(0, dive.u + (n.enter === dive.id ? dt / DIVE_MS : -dt / CLIMB_MS)));
      const d = dive ? diveAt(dive.u, dive.from, dive.at, dive.to) : null;
      const camera = d?.galaxy ?? cam;
      const center = d?.center ?? { x: cam.cx, y: cam.cy };
      const view = viewOf(camera, l.width, l.height, center);
      l.view = view;
      const small = n.size === 'small';
      const here = n.systems.findIndex((s) => s.entry.kind === 'self');
      const keep = n.found.length === n.systems.length ? null : new Set(n.found.map((s) => s.id));
      const near = 1 - smooth(1200, 40_000, camera.distance);
      l.shown = n.systems.map((s, i): Shown => {
        const p = project(view, s.at);
        const main = i === here || s.id === n.selected || s.id === n.destination;
        const r = (small ? 1.55 : 2.2) + (small ? 1.1 : 1.8) * near + (main ? 0.9 : s.entry.favourite ? 0.5 : 0);
        return { ...p, r, show: p.depth < camera.distance * 0.02 ? 0 : keep && !keep.has(s.id) && !main ? 0.3 : 1 };
      });
      if (l.mouse && l.pointers.size === 0 && !dive) hoverAt(under(l.mouse, small ? 9 : 12));

      const show = d?.galaxyShow ?? 1;
      const marks: Mark[] = n.systems
        .map((s, i) => ({ s, at: l.shown[i]! }))
        .filter(({ at }) => at.show > 0 && at.x > -40 && at.y > -40 && at.x < l.width + 40 && at.y < l.height + 40)
        .sort((a, b) => b.at.depth - a.at.depth)
        .map(({ s, at }) => {
          // (The one gone into grows into its star, which then takes its place.)
          const grown = d && dive?.id === s.id ? d.mark : 0;
          const r = at.r + (6.2 - at.r) * grown;
          const alpha = d && dive?.id === s.id ? d.markShow : show * (at.show < 1 ? 0.22 : s.shut ? 0.6 : 1);
          return { x: at.x, y: at.y, r, halo: r * (small ? 4 : 5), color: s.color, alpha, hollow: s.shut && grown === 0 };
        });
      // (Falling into a system, the ways between them are left behind.)
      drawWays(camera, view, here, small, dive ? show * smooth(700, 5000, camera.distance) : 1);
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      // The system it opens into, its sky first.
      let system: MapFrame | null = null;
      if (d && dive && d.sky > 0) {
        const t = n.enter === dive.id ? serverNow() : dive.to.now;
        system = { ...frameAt(dive.model, { now: t, camera: d.system, center, width: l.width, height: l.height, dpr, truth: dive.to.truth, zone: 0, selected: -1, hover: -1, seconds: (t / 1000) % 3600 }), star: d.star, appear: d.appear, sky: d.sky };
      }
      const drawn = renderer.drawGalaxy({ width: l.width, height: l.height, dpr, view, target: camera.target, distance: camera.distance, show, marks }, l.ways, l.marks, system);
      l.dirty = !drawn;
      if (!drawn) {
        // (Its programs still on their way: the movement waits for them.)
        if (dive) dive.u = n.enter === dive.id ? 0 : 1;
        return;
      }
      names(dive ? Math.max(0, 1 - 5 * dive.u) : 1, small, here, keep);
      scale(camera, dive ? 0 : 1);
      if (!dive) return;
      if (dive.u >= 1 && n.enter === dive.id) {
        // (As it was before the way down, for the way back.)
        memory.camera = dive.from.camera.distance > l.home.camera.distance * 0.97 ? null : dive.from.camera;
        memory.selected = dive.id;
        n.onArrived(dive.id);
      } else if (dive.u <= 0 && n.enter !== dive.id) {
        l.dive = null;
        l.dirty = true;
        setDiving(false);
      }
    };
    const stop = onBeat(draw, 'galaxy map');
    // (Where the system's map left the picture: no beat without one.)
    draw(performance.now());
    const { names: kept } = live.current;
    return () => {
      stop();
      for (const { el } of kept.values()) el.remove();
      kept.clear();
    };
  }, []);

  // ---------------------------------------------------------------------------------------- what the player does

  const hoverAt = (index: number) => {
    const l = live.current;
    if (l.hover === index) return;
    l.hover = index;
    l.dirty = true;
    if (holder.current) holder.current.style.cursor = index >= 0 ? 'pointer' : '';
  };

  /** Nearer or farther, what is under the pointer staying there; near enough to a system, into it. */
  const zoomBy = useCallback((factor: number, at: { x: number; y: number } | null) => {
    const l = live.current;
    const n = now.current;
    const cam = l.camera;
    if (!cam || !l.home || !l.view || l.dive) return;
    if (l.flight) {
      cam.want = l.flight.way.to.distance;
      l.flight = null;
    }
    const chosen = n.systems.findIndex((s) => s.id === n.selected);
    const there = at ? under(at, 24) : -1;
    const c = l.shown[chosen];
    const seen = c && c.show > 0 && c.x > 0 && c.y > 0 && c.x < l.width && c.y < l.height && (!at || Math.hypot(c.x - at.x, c.y - at.y) < 90);
    const aim = there >= 0 ? there : seen ? chosen : -1;
    const want = cam.want * factor;
    if (factor < 1 && aim >= 0 && want < INTO) return go(n.systems[aim]!.id);
    cam.want = Math.min(l.home.camera.distance, Math.max(NEAREST, want));
    const ground = aim < 0 && at ? planeUnder(l.view, at.x, at.y, cam.target[2]) : null;
    cam.pivot = aim >= 0 ? { at: n.systems[aim]!.at, x: l.shown[aim]!.x, y: l.shown[aim]!.y } : ground && at ? { at: ground, ...at } : null;
  }, []);
  useEffect(() => {
    const el = holder.current;
    if (!el) return;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      const px = e.deltaY * (e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? 400 : 1);
      const r = el.getBoundingClientRect();
      zoomBy(Math.exp(Math.max(-300, Math.min(300, px)) * (e.ctrlKey ? 0.009 : 0.003)), { x: e.clientX - r.left, y: e.clientY - r.top });
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, []);

  const point = (e: { clientX: number; clientY: number }) => {
    const r = holder.current!.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };
  const down = (e: ReactPointerEvent) => {
    const l = live.current;
    e.currentTarget.setPointerCapture(e.pointerId);
    if (l.pointers.size === 0) l.moved = 0;
    l.pointers.set(e.pointerId, point(e));
    l.pinch = null;
  };
  /** The galaxy moved under the pointer. */
  const slide = (was: { x: number; y: number }, p: { x: number; y: number }) => {
    const l = live.current;
    const cam = l.camera!;
    const high = cam.target[2];
    const a = l.view && planeUnder(l.view, was.x, was.y, high);
    const b = l.view && planeUnder(l.view, p.x, p.y, high);
    if (!a || !b || !l.home) return;
    // (Never in leaps, by the horizon.)
    const k = Math.min(1, (0.2 * cam.distance) / Math.max(1, Math.hypot(a[0] - b[0], a[1] - b[1])));
    cam.target = heldTarget([cam.target[0] + (a[0] - b[0]) * k, cam.target[1] + (a[1] - b[1]) * k, high], cam.distance, l.home.camera.distance);
    l.view = viewOf(cam, l.width, l.height, { x: cam.cx, y: cam.cy });
  };
  const move = (e: ReactPointerEvent) => {
    const l = live.current;
    const p = point(e);
    const was = l.pointers.get(e.pointerId);
    if (e.pointerType !== 'touch') {
      l.mouse = p;
      if (!was && !l.dive) hoverAt(under(p, size === 'small' ? 9 : 12));
    }
    if (!was) return;
    l.pointers.set(e.pointerId, p);
    l.moved += Math.abs(p.x - was.x) + Math.abs(p.y - was.y);
    const cam = l.camera;
    if (!cam || l.moved < 5 || l.dive) return;
    if (l.flight) {
      cam.want = cam.distance;
      l.flight = null;
    }
    cam.pivot = null;
    l.dirty = true;
    const touches = [...l.pointers.values()];
    if (touches.length === 2) {
      const [a, b] = touches as [{ x: number; y: number }, { x: number; y: number }];
      const next = { apart: Math.hypot(a.x - b.x, a.y - b.y), x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
      if (l.pinch) {
        slide(l.pinch, next);
        zoomBy(l.pinch.apart / Math.max(1, next.apart), next);
      }
      l.pinch = next;
    } else if (e.buttons & 6 || e.shiftKey) slide(was, p);
    else {
      cam.yaw -= (p.x - was.x) * 0.0058;
      cam.pitch = Math.min(1.5, Math.max(-0.2, cam.pitch + (p.y - was.y) * 0.0058));
    }
  };
  const lift = (e: ReactPointerEvent) => {
    const l = live.current;
    if (!l.pointers.delete(e.pointerId) || l.pointers.size > 0 || l.moved >= 5 || e.type === 'pointercancel' || e.button !== 0 || l.dive) return;
    const p = point(e);
    const again = e.timeStamp - l.click.at < 420 && Math.hypot(p.x - l.click.x, p.y - l.click.y) < 14;
    l.click = { at: again ? -1e9 : e.timeStamp, ...p };
    // A double click goes into what its first click picked, wherever it is by now: the camera is on its way there.
    const { selected: first } = now.current;
    if (again) return void (first !== null && go(first));
    const system = systems[under(p, e.pointerType === 'touch' ? 22 : 12)];
    if (system) pick(system);
    else if (selected !== null) pick(null);
  };

  stage.back.current = () => {
    if (live.current.dive) return;
    if (selected !== null) pick(null);
    else stage.close();
  };

  const keys = (e: KeyboardEvent) => {
    const el = e.target as HTMLElement;
    const act = ((): (() => void) | undefined => {
      if (e.ctrlKey || e.metaKey || e.altKey) return undefined;
      if (el.tagName === 'INPUT') {
        // In the search: Esc empties it, then closes the window; Enter picks the first found.
        if (e.key === 'Enter' && query.trim() && found[0]) return () => pick(found[0]!);
        if (e.key === 'Escape') return query ? () => setQuery('') : full ? stage.close : undefined;
        return undefined;
      }
      const arrow = (dx: number, dy: number) => () => {
        const from = systems.findIndex((s) => s.id === selected);
        const next = from < 0 ? systems[0] : systems[toward(live.current.shown, from, dx, dy)];
        if (next) pick(next);
      };
      const acts: Record<string, (() => void) | undefined> = {
        ArrowRight: arrow(1, 0),
        ArrowLeft: arrow(-1, 0),
        ArrowUp: arrow(0, -1),
        ArrowDown: arrow(0, 1),
        Enter: el.tagName !== 'BUTTON' && picked ? () => go(picked.id) : undefined,
        Home: () => fly(null),
        '+': () => zoomBy(0.6, null),
        '=': () => zoomBy(0.6, null),
        '-': () => zoomBy(1 / 0.6, null),
        Escape: selected !== null ? () => pick(null) : full ? stage.close : undefined,
      };
      return acts[e.key];
    })();
    if (!act) return;
    e.preventDefault();
    e.stopPropagation();
    act();
  };

  // ---------------------------------------------------------------------------------------- the page's part

  const card = useMemo(() => {
    if (!picked) return null;
    const { env, system } = worldOf(picked.entry.planet);
    return systemBodies(system, env, picked.entry.planet.seed);
  }, [picked?.entry.planet]);
  useEffect(() => {
    memory.query = query;
  }, [query]);
  const here = systems[0]?.entry.kind === 'self' ? systems[0] : null;

  return (
    <div ref={root} className="star-map" data-level="galaxy" data-place="panel" data-full={full || undefined} data-size={size} data-picked={picked ? true : undefined} data-diving={diving || undefined} role="group" aria-label="The galaxy map" onKeyDown={keys}>
      <div className="sm-view" ref={box}>
        <div
          ref={holder}
          className="sm-canvas"
          tabIndex={0}
          role="application"
          aria-label="The galaxy: drag to turn it, the right button to move it, the wheel to zoom, click a system to pick it, double click to go into it; the arrows go from system to system, Enter goes into it, Escape goes back"
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={lift}
          onPointerCancel={lift}
          onContextMenu={(e) => e.preventDefault()}
          onPointerLeave={() => {
            live.current.mouse = null;
            hoverAt(-1);
          }}
        />
        {failed && <p className="sm-failed">This browser can&apos;t draw the map (it has no WebGL2). Its systems are in the list.</p>}
        <div className="sm-labels" ref={labels} aria-hidden />
        <div className="sm-scale" ref={bar} aria-hidden />
        <div className="sm-tools">
          <button type="button" className="sm-listed" aria-pressed={listOpen} onClick={() => setListOpen((o) => !o)}>
            Systems
          </button>
          {here && (
            <button type="button" onClick={() => fly(here.at, 9000)} title="To where you are">
              Here
            </button>
          )}
          <button type="button" onClick={() => fly(null)} title="The whole galaxy (Home)">
            Whole galaxy
          </button>
          <button type="button" onClick={full ? stage.close : stage.open} title={full ? 'Back to the page (Esc)' : 'Open it over the whole window'}>
            {full ? 'Close' : 'Enlarge'}
          </button>
        </div>
      </div>
      <div className="sm-list" data-open={listOpen || undefined}>
        <div className="sm-find">
          <input type="search" className="addressSearch" placeholder="Search a system or an address" aria-label="Search the galaxy map" value={query} maxLength={60} onChange={(e) => setQuery(e.target.value)} />
          <AddressFilters />
        </div>
        <ul className="sm-bodies">
          {found.map((s) => (
            <li key={s.id}>
              <button type="button" className={s.id === selected ? 'sm-on' : undefined} data-gate={s.entry.kind === 'self' || undefined} data-goal={s.id === destination || undefined} data-shut={s.shut || undefined} aria-current={s.id === selected || undefined} onClick={() => pick(s)}>
                <i style={{ background: `rgb(${s.color.map((c) => Math.round(c * 255)).join(', ')})` }} />
                <span>{s.name}</span>
                <small>{s.entry.kind === 'self' ? 'here' : s.id === destination ? 'destination' : shortLightYears(s.far)}</small>
              </button>
            </li>
          ))}
          {found.length === 0 && <li className="sm-none">No system matches.</li>}
        </ul>
      </div>
      {picked && card && <SystemCard system={picked} info={systemCard(picked, card, serverNow())} full={full} set={picked.id === destination} onClose={() => pick(null)} onEnter={() => go(picked.id)} onDhd={stage.close} />}
    </div>
  );
}

/** What is known of the system picked, and what one can do about it. */
function SystemCard({ system, info, full, set, onClose, onEnter, onDhd }: { system: KnownSystem; info: ReturnType<typeof systemCard>; full: boolean; set: boolean; onClose: () => void; onEnter: () => void; onDhd: () => void }) {
  const { entry } = system;
  const here = entry.kind === 'self';
  return (
    <section className="sm-card">
      <header>
        <div>
          <h3 className={here ? 'sm-gate-title' : undefined}>{system.name}</h3>
          <p>{info.kind}</p>
        </div>
        <div className="sm-corner">
          <Star entry={entry} />
          <button type="button" className="sm-close" onClick={onClose} title="Back to every system (Esc)" aria-label="Back to every system">
            ×
          </button>
        </div>
      </header>
      <div className="sm-go">
        {!here && <Destination entry={entry} set={set} />}
        <button type="button" onClick={onEnter} title="Down into its star system (or double click it, or zoom in)">
          Star system
        </button>
        {set && full && (
          <button type="button" onClick={onDhd} title="Close the map: its symbols are lit on the DHD">
            To the DHD
          </button>
        )}
      </div>
      {entry.planet.about && <p className="sm-about">{entry.planet.about}</p>}
      <dl>
        <div>
          <dt>Address</dt>
          <dd className="sm-glyphs">{entry.planet.address}</dd>
        </div>
        {info.rows.map((r) => (
          <div key={r.label}>
            <dt>{r.label}</dt>
            <dd>{r.value}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}

/** Sets a system as the destination, its symbols lit on the DHD, or clears it: what a click in the address book does. */
export function Destination({ entry, set }: { entry: KnownSystem['entry']; set: boolean }) {
  const unreachable = entry.kind === 'unreachable';
  return (
    <button
      type="button"
      className="sm-dest"
      aria-pressed={set}
      disabled={unreachable}
      title={unreachable ? "Your point of origin is in its address: it can't be dialled from here" : set ? 'Its symbols are lit on the DHD: click to clear them' : `Light its symbols on the DHD${entry.planet.gone ? ' (its gate is gone: dialling it fails)' : ''}`}
      onClick={() => setDestination(entry)}
    >
      {set ? 'Destination set' : 'Set destination'}
    </button>
  );
}
