// Play in 3D's copy of the game's star system map (features/StarMap.tsx: the 2D game is a game of its own, the owner's rule of 2026-12-13, and
// keeps its own). The same, and: the gate's world shows its real ground (ground.ts, glMap.ts), and its system's other rocky planets theirs once made; a body can be framed close (`close`: the map's
// planet level, the owner's request, 2026-12-13: "a zoomed in, accurate version of the system map focused on one planet"), picked from outside
// (`pickId`), and places marked on the gate's world's ground (`marks`: the gate, the player), each on its ball where it is as it turns.
// The star system map (the owner's request, 2026-12-06: "better visuals, live visualisation of bodies positions, ability to
// click on a planet (including moons) to visualise their specific informations, and other QoL"), in the game's star
// system panel, over the scene viewer's stage and in the planet editor's preview. Every body where it really is now
// (shared bodies.ts: the gate's sky's own clocks), drawn by the graphics card (lib/glMap.ts) on the game clock's beat,
// and only when something moved. Drag or one finger turns it, the wheel or two fingers come nearer, a click picks a body:
// the camera goes to it (a planet with its moons), its card says what it is. The clock runs faster, back, or returns to
// now; Esc goes up a step, the arrows from body to body. It opens over the whole window (a <dialog>: the same canvas in
// the page's top layer, so nothing is made again). In the game it is one of two levels, the galaxy's map over it
// (features/MapPanel.tsx: `stage`): zoomed out past the whole system, it goes back up there. Nothing of it is kept in the browser.
import { starSystem, systemBodies, type Environment, type GasGiant, type StarSystem, type SystemBodies, type Vec3 } from '@stargate/shared';
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react';
import { onBeat } from '../../../lib/frameClock.ts';
import type { SystemShot } from '../../../lib/galaxyMap.ts';
import { sweeps, type MapRenderer } from './glMap.ts';
import { giveMapRenderer, takeMapRenderer } from './renderers.ts';
import { focal, project, viewOf } from '../../../lib/starMap.ts';
import { HelpTip } from '../../../features/HelpTip.tsx';
import { pinned, youPlace, type YouInSpace } from './you.ts';
import { fromNow, runOn, speedsOf, speedWords } from './mapSpeeds.ts';
import { slid, slides } from './slide.ts';
import { clearInTheWay } from './inTheWay.ts';
import { groundIf, groundOf, neighbourGroundOf, onGround, type Ground } from './ground.ts';
import { REAL, realMoment } from '../dayClock.ts';
import { PoiIcon } from '../PoiIcon.tsx';
import type { PlanetShot } from '../dive.ts';
import { bodyUnder, drawnSize, flightAt, flightMs, focusDistance, insetsOf, isHidden, PITCH, placeLabels, siblings, sizeOf, type Flight, type MapSize, type Shown } from '../../../lib/starMap.ts';
import { bodyKind, bodyName, shortKind } from '../../../lib/starMapCards.ts';
import { bodyCard } from '../lightWords.ts';
import { bodyShot, frameAt, homeShot, homeYaw, modelOf, placesAt, type MapModel } from '../../../lib/starMapScene.ts';
import { serverNow } from '../../../lib/store.ts';
import '../../../features/starMap.css';

/** The world whose system a map shows. */
export type MapWorld = {
  env: Environment;
  seed: number;
  /** A real system, given whole (Earth's); else the world's own. */
  system?: StarSystem | undefined;
  /** The giant its sky shows, when it isn't the world's own (the scene viewer's, set by hand). */
  giant?: GasGiant | null | undefined;
};

export function useSystemBodies({ env, seed, system, giant }: MapWorld): SystemBodies {
  return useMemo(() => systemBodies(system ?? starSystem(env, seed), env, seed, giant), [system, env, seed, giant]);
}

/** What holds a map that is one of two levels (features/MapPanel.tsx): the window it opens over, the canvas both draw in. */
/** A place on a world's ground: where on its ball (a unit way: its prime meridian, east, north), what it is, whether it is on the compass. */
export type SurfaceMark = { id: string; name: string; kind: string; at: readonly [number, number, number]; picked?: boolean; title?: string };

export type MapStage = {
  full: boolean;
  open(): void;
  close(): void;
  renderer(): MapRenderer | null;
  /** What the system's map shows now, for the way up from it. */
  shot: { current: (() => SystemShot | null) | null };
  /** A step back, as Esc does on the level shown. */
  back: { current: (() => void) | null };
};

type Camera = { yaw: number; pitch: number; distance: number; want: number; cx: number; cy: number; offset: Vec3 };

export function StarMap({
  env,
  seed,
  system: given,
  giant,
  name,
  at,
  place,
  onClose,
  stage,
  away,
  elsewhere,
  onGalaxy,
  tools,
  lead,
  children,
  onCard,
  grounded,
  close: closeUp,
  pickId,
  onPicked,
  marks,
  you,
  navTarget,
  onTarget,
  onMark,
  onShot,
}: MapWorld & {
  /** The gate's world's name. */
  name?: string | undefined;
  /** The moment shown instead of now (server time, ms: the scene viewer's hour picked), or a clock read as it draws (Play in 3D's, dayClock.ts: its pace 1 follows it). */
  at?: number | (() => number) | undefined;
  /** In the game's column, its card under it; or over a stage, its card over it. */
  place: 'panel' | 'stage';
  /** Opened over the whole window at once, gone when it is closed. */
  onClose?: () => void;
  stage?: MapStage;
  /** Come to from the galaxy's map: Esc goes back up there. */
  away?: boolean;
  /** Not the system we are in. */
  elsewhere?: boolean;
  /** Back up to the galaxy's map. */
  onGalaxy?: () => void;
  /** More buttons over a big map; in the panel, what comes right under the map. */
  tools?: ReactNode;
  lead?: ReactNode;
  /** In the panel, under the list of bodies. */
  children?: ReactNode;
  /** What a body's card adds under its figures, by whether it is the gate's world (the star system viewer's "Open in the 3D planet viewer";
   * the game's map adds nothing). */
  onCard?: (gate: boolean) => ReactNode;
  /** Its gate's world's real ground drawn (not Earth's, which has its own map). */
  grounded?: boolean;
  /** The body picked framed close, filling the view: the planet level. */
  close?: boolean;
  /** A body picked from outside (its id; null: the whole system), and told when one is picked here. */
  pickId?: string | null;
  onPicked?: (id: string | null, role: string | null) => void;
  /** Places on the gate's world's ground, read each time it is drawn: each where it is on its ball (its prime meridian the gate's, its east, its north). */
  marks?: () => readonly SurfaceMark[];
  onMark?: (id: string) => void;
  /** Where the player is in the star system, read as it is drawn (you.ts): marked there, out in space too, and the body whose pull holds them named. */
  you?: () => YouInSpace | null;
  /** The jumper's nav's target, its map id (docs/jumper-plan/13-nav.md phase 3): a diamond round its body, as on the windshield. */
  navTarget?: () => string | null;
  /** Setting the jumper's target from a body's card, or letting it go (none: the card offers it not): the cockpit's nav the same (docs/jumper-plan/13-nav.md). */
  onTarget?: (id: string | null) => void;
  /** Told how the gate's world is drawn, each time it is (dive.ts: the 3D view put where it sees it so, to go down to its ground). */
  onShot?: (shot: PlanetShot) => void;
}) {
  const map = useSystemBodies({ env, seed, system: given, giant });
  const model = useMemo(() => modelOf(map, (typeof at === 'function' ? at() : at) ?? realMoment(serverNow())), [map]);
  const { layout } = model;
  const dialog = useRef<HTMLDialogElement>(null);
  const view = useRef<HTMLDivElement>(null);
  const holder = useRef<HTMLDivElement>(null);
  const labels = useRef<HTMLDivElement>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const closeNow = useRef(closeUp);
  /** Whether it has been told what to show from outside since it opened. */
  const opened = useRef(false);
  const framed = useRef(closeUp);
  closeNow.current = closeUp;
  const marksNow = useRef(marks);
  marksNow.current = marks;
  const shotTo = useRef(onShot);
  shotTo.current = onShot;
  const surface = useRef<HTMLDivElement>(null);
  const youNow = useRef(you);
  youNow.current = you;
  const targetNow = useRef(navTarget);
  targetNow.current = navTarget;
  const targetMark = useRef<HTMLDivElement>(null);
  /** The jumper's target as the card and the list show it: as the cockpit has it, read each time the map is looked at; at once as one sets it here. */
  const [targetShown, setTargetShown] = useState<string | null>(null);
  const targetShownNow = useRef<string | null>(null);
  /** The player's mark where they are in the system; the body whose pull holds them (its id), as last drawn. */
  const youMark = useRef<HTMLButtonElement>(null);
  const [heldBy, setHeldBy] = useState<string | null>(null);
  const heldNow = useRef<string | null>(null);
  const [ownFull, setFull] = useState(false);
  const full = stage ? stage.full : ownFull;
  const [size, setSize] = useState<MapSize>('small');
  const [listOpen, setListOpen] = useState(false);
  const [truth, setTruth] = useState(false);
  const [zone, setZone] = useState(false);
  const [speed, setSpeed] = useState(1);
  const [failed, setFailed] = useState(false);
  const [, tick] = useState(0);
  const picked = selected !== null ? (layout.byId.get(selected) ?? -1) : -1;
  const speeds = useMemo(() => speedsOf(layout), [layout]);

  const live = useRef({
    model,
    camera: null as Camera | null,
    /** What it follows (its place in the list; -1: the whole system). */
    focus: -1,
    flight: null as Flight | null,
    truth: 0,
    zone: 0,
    /** How far the map's clock has been run from now, ms of the game's clock (mapSpeeds.ts); its world's own moment when last looked at. */
    offset: 0,
    own: null as number | null,
    last: -1,
    ticked: 0,
    /** When it last looked whether anything moved, when it was last drawn. */
    looked: 0,
    painted: 0,
    width: 0,
    height: 0,
    hover: -1,
    /** The whole system, untouched: fitted again as its box changes. */
    home: true,
    shown: [] as Shown[],
    drawn: null as null | { shown: Shown[]; facings: Vec3[] },
    dirty: true,
    pointers: new Map<number, { x: number; y: number }>(),
    moved: 0,
    pinch: 0,
    /** How much farther back than it goes it was asked to: enough, and it is up to the galaxy's map. */
    out: 0,
    /** The names' boxes, measured once, and which side of its body each was last put. */
    widths: new Map<string, [number, number]>(),
    sides: new Map<string, number>(),
    /** Where the mouse is over the map: what moves under it is pointed at. */
    mouse: null as { x: number; y: number } | null,
  });
  const now = useRef({ at, picked, speed, full, size, place, truth, zone, onGalaxy });
  now.current = { at, picked, speed, full, size, place, truth, zone, onGalaxy };
  live.current.model = model;

  /** The map's moment: now (or the one picked), and how far its clock has been run from there. */
  /** Its world's own moment (none given: the real one), and the one it shows, run on from it. */
  const own = () => ((a) => (typeof a === 'function' ? a() : a) ?? realMoment(serverNow()))(now.current.at);
  const moment = () => own() + live.current.offset;
  const insets = () => {
    const l = live.current;
    return insetsOf(now.current.size, now.current.place, now.current.full, now.current.picked >= 0, l.height > l.width * 1.1);
  };

  /** The camera on its way to a body (with what goes round it), or to the whole system. */
  const fly = useCallback((index: number, ms?: number) => {
    const l = live.current;
    if (!l.width) return;
    const t = moment();
    const ins = insets();
    const was = l.camera;
    const goal = now.current.truth ? 1 : 0;
    let to: Flight['to'];
    if (index >= 0) {
      const shot = bodyShot(l.model, index, t, l.width, l.height, ins, was ?? { yaw: homeYaw(l.model, t), pitch: 0.35 }, goal);
      // (Close: the body itself across most of the room, its moons wherever they are; the gate's world turned to face the player, its first mark.)
      if (closeNow.current) {
        const it = l.model.layout.items[index]!;
        const room = Math.max(60, Math.min(l.width - ins.left - ins.right, (l.height - ins.top - ins.bottom) * 1.25));
        shot.distance = (drawnSize(it, l.model.layout, goal) * 1.35 * focal(l.height)) / (room / 2);
        const you = it.body.gate ? marksNow.current?.().find((m) => m.id === 'you') : undefined;
        if (you) {
          const [x, z] = [it.body.facing(t), it.body.axis];
          const y: Vec3 = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
          const d = [0, 1, 2].map((i) => x[i]! * you.at[0] + y[i]! * you.at[1] + z[i]! * you.at[2]);
          shot.yaw = Math.atan2(d[1]!, d[0]!);
          shot.pitch = Math.min(PITCH[1], Math.max(PITCH[0], Math.asin(Math.max(-1, Math.min(1, d[2]!)))));
        }
      }
      to = { ...shot, cx: ins.left + (l.width - ins.left - ins.right) / 2, cy: ins.top + (l.height - ins.top - ins.bottom) / 2 };
    } else {
      const home = homeShot(l.model, t, l.width, l.height, ins, was?.yaw ?? homeYaw(l.model, t), goal);
      to = { yaw: home.camera.yaw, pitch: home.camera.pitch, distance: home.camera.distance, cx: home.center.x, cy: home.center.y };
    }
    l.dirty = true;
    l.home = index < 0;
    if (!was) {
      l.camera = { ...to, want: to.distance, offset: [0, 0, 0] };
      l.focus = index;
      return;
    }
    // From where it looks now to where it will: the way between carried along as an offset that fades.
    const places = placesAt(l.model, l.model.map.places(t), l.truth);
    const a = places[l.focus] ?? [0, 0, 0];
    const b = places[index] ?? [0, 0, 0];
    l.flight = {
      from: { yaw: was.yaw, pitch: was.pitch, distance: was.distance, cx: was.cx, cy: was.cy },
      to,
      offset: [a[0] + was.offset[0] - b[0], a[1] + was.offset[1] - b[1], a[2] + was.offset[2] - b[2]],
      start: performance.now(),
      ms: ms ?? flightMs(was.distance, to.distance),
    };
    l.focus = index;
  }, []);

  const pick = useCallback(
    (index: number) => {
      setSelected(index >= 0 ? live.current.model.layout.items[index]!.body.id : null);
      setListOpen(false);
      now.current.picked = index;
      fly(index);
    },
    [fly],
  );
  /** A step up: a moon's planet, then the whole system; false when there already. */
  const up = useCallback(() => {
    const i = now.current.picked;
    if (i < 0) return false;
    pick(live.current.model.layout.items[i]!.parent);
    return true;
  }, [pick]);

  // Another system: seen whole, now; the same one changed (an editor's slider): the camera stays.
  const system = `${map.system.id}:${map.seed}`;
  useEffect(() => {
    const l = live.current;
    l.camera = null;
    l.focus = -1;
    l.flight = null;
    l.offset = 0;
    setSelected(null);
    setSpeed(1);
    now.current.picked = -1;
    fly(-1);
  }, [system, fly]);
  useEffect(() => {
    const l = live.current;
    l.dirty = true;
    l.widths.clear();
    // (What was picked may be gone: a moon fewer.)
    if (selected !== null && !layout.byId.has(selected)) pick(-1);
    else if (l.camera && l.home) fly(-1, 1);
    else l.focus = now.current.picked;
  }, [layout]);
  useEffect(() => {
    live.current.dirty = true;
  }, [zone, name]);
  // The scale turned: the camera goes where it sees the same thing.
  const scaled = useRef(truth);
  useEffect(() => {
    if (scaled.current === truth) return;
    scaled.current = truth;
    fly(now.current.picked, 1100);
  }, [truth, fly]);

  // Its box, as it changes: what it shows fitted in it again.
  useEffect(() => {
    const el = view.current;
    if (!el) return;
    const fit = () => {
      const l = live.current;
      const w = el.clientWidth;
      const h = el.clientHeight;
      if (w < 20 || h < 20 || (w === l.width && h === l.height)) return;
      l.width = w;
      l.height = h;
      now.current.size = sizeOf(w, h);
      setSize(now.current.size);
      fly(now.current.picked >= 0 ? now.current.picked : l.focus, 1);
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    return () => ro.disconnect();
  }, [fly]);

  // (After the system's own reset and its box's fit, as it opens.) Picked from outside, or framed close or not: the camera goes there. What is picked here, told.
  useEffect(() => {
    if (pickId === undefined) return;
    const index = pickId === null ? -1 : (layout.byId.get(pickId === 'gate' ? map.gate.id : pickId) ?? -1);
    // (The same body named otherwise, the gate's world by its id: nothing to do; framed close or not: there again.)
    if (index !== now.current.picked) pick(index);
    else if (framed.current !== closeUp) fly(index);
    framed.current = closeUp;
    // (Opened there: there at once, its first picture too, no flight down from the whole system.)
    if (!opened.current) {
      live.current.camera = null;
      live.current.flight = null;
      fly(index);
    }
    opened.current = true;
  }, [pickId, closeUp]);
  // (Told only when it changes: not as it opens, with nothing picked yet.)
  const told = useRef<string | null>(null);
  useEffect(() => {
    if (told.current === selected) return;
    told.current = selected;
    onPicked?.(selected, selected === null ? null : (layout.items[layout.byId.get(selected) ?? -1]?.body.role ?? null));
  }, [selected]);
  // Its ground come: drawn again.
  useEffect(() => onGround(() => void (live.current.dirty = true)), []);

  // The canvas, drawn on the beat.
  useEffect(() => {
    const renderer = stage ? stage.renderer() : takeMapRenderer();
    if (!renderer) {
      setFailed(true);
      return;
    }
    holder.current!.append(renderer.canvas);
    live.current.dirty = true;
    const draw = (beat: number) => {
      const l = live.current;
      const dt = l.last < 0 ? 0 : Math.min(250, beat - l.last);
      l.last = beat;
      const cam = l.camera;
      if (!cam || !l.width) return;
      if (renderer.failed) {
        setFailed(true);
        return;
      }
      const { speed: pace } = now.current;
      // Live, its clock is its world's, whatever its pace; else it runs at its own, times real life.
      const here = own();
      l.offset = runOn(l.offset, pace, dt, here - (l.own ?? here));
      l.own = here;
      const t = moment();
      let moving = false;
      if (l.flight) {
        const f = flightAt(l.flight, performance.now());
        Object.assign(cam, { yaw: f.yaw, pitch: f.pitch, distance: f.distance, want: l.flight.to.distance, cx: f.cx, cy: f.cy, offset: f.offset });
        if (f.done) l.flight = null;
        moving = true;
      } else if (Math.abs(cam.want / cam.distance - 1) > 1e-4) {
        cam.distance *= Math.pow(cam.want / cam.distance, 1 - Math.exp(-dt / 75));
        moving = true;
      }
      for (const [key, goal] of [['truth', now.current.truth ? 1 : 0], ['zone', now.current.zone ? 1 : 0]] as const) {
        if (l[key] === goal) continue;
        const step = dt / (key === 'truth' ? 1000 : 300);
        l[key] = goal > l[key] ? Math.min(goal, l[key] + step) : Math.max(goal, l[key] - step);
        moving = true;
      }
      // Live, its bodies hardly move from beat to beat: looked at 20 times a second.
      if (!moving && !l.dirty && pace === 1 && beat - l.looked < 45) return;
      l.looked = beat;
      const m = l.model;
      const real = m.map.places(t);
      const eased = l.truth * l.truth * (3 - 2 * l.truth);
      const places = placesAt(m, real, eased);
      // What it looks at: the body it follows where it is now, or the middle.
      const target = places[l.focus] ?? [0, 0, 0];
      const camera = { target: [target[0] + cam.offset[0], target[1] + cam.offset[1], target[2] + cam.offset[2]] as Vec3, yaw: cam.yaw, pitch: cam.pitch, distance: cam.distance };
      const seen = frameAt(
        m,
        { now: t, camera, center: { x: cam.cx, y: cam.cy }, width: l.width, height: l.height, dpr: Math.min(2, window.devicePixelRatio || 1), truth: eased, zone: l.zone, selected: now.current.picked, hover: l.hover, seconds: (t / 1000) % 3600 },
        real,
        places,
      );
      // (At the planet level, what is over the body framed, before it or right behind it, gone while it is, never half there: a sister moon as big as it
      // was a second ball round it. What it goes round kept behind it, its own moons as they are: inTheWay.ts.)
      const frame = closeNow.current && l.focus >= 0 ? { ...seen, shown: clearInTheWay(m.layout, seen.shown, l.focus) } : seen;
      l.shown = frame.shown;
      youAt(real, places, eased, camera);
      targetAt();
      if (l.mouse && l.pointers.size === 0) hoverAt(bodyUnder(l.shown, l.mouse.x, l.mouse.y, 11));
      // Drawn again only when something moved enough to see (a pulsar's beams, 25 times a second).
      if (moving || l.dirty || !l.drawn || !still(frame.shown, frame.facings, l.drawn, l.width, l.height) || (beat - l.painted > 39 && sweeps(frame))) {
        renderer.setGround(grounded ? groundOf(seed) : null);
        // (Not the Solar System's: its real planets are no worlds of ours.)
        renderer.setGrounds(grounded && env.world !== 'earth' ? neighbourGrounds(m, frame.shown, seed) : new Map());
        l.dirty = !renderer.draw(frame);
        if (l.dirty) return;
        l.painted = beat;
        l.drawn = { shown: frame.shown, facings: frame.facings };
        names();
        placed(frame, camera);
        // (Its ground fading in: drawn again next beat.)
        if (renderer.fading) l.dirty = true;
      }
      // The card's and the clock's figures: each second, oftener as the map's time runs.
      if (beat - l.ticked < (pace === 1 || pace === 0 ? 1000 : 200)) return;
      l.ticked = beat;
      tick((n) => n + 1);
    };
    // The places on the gate's world: each on its ball as it is drawn now (a flat disc facing the eye), hidden on its far side or too small to see.
    // The player where they are in the system (you.ts), each time it is looked at: out in space too, as they go. Where their mark on the gate's world's
    // ground shows, that one alone; behind the body that holds them, seen through it, faint; out of the room the panels leave, kept on its edge, an
    // arrow its way (you.ts pinned). And that body named, as it changes.
    const youAt = (real: Map<string, Vec3>, places: Vec3[], truth: number, camera: Parameters<typeof viewOf>[0]) => {
      const l = live.current;
      const el = youMark.current;
      const y = youNow.current?.() ?? null;
      const p = y ? youPlace(l.model.layout, real, places, truth, y) : null;
      const of = p && y ? y.of : null;
      if (of !== heldNow.current) setHeldBy((heldNow.current = of));
      if (!el) return;
      const ground = surface.current?.querySelector<HTMLElement>('[data-id="you"]');
      const s = p ? project(viewOf(camera, l.width, l.height, { x: l.camera!.cx, y: l.camera!.cy }), p) : null;
      el.hidden = !s || (!!ground && !ground.hidden);
      if (el.hidden || !s || !of) return;
      const b = l.shown[l.model.layout.byId.get(of) ?? -1];
      const pin = pinned(s.x, s.y, s.depth, { width: l.width, height: l.height, ...insets() });
      el.toggleAttribute('data-behind', !pin.off && !!b && Math.hypot(s.x - b.x, s.y - b.y) < b.r && s.depth > b.depth);
      el.toggleAttribute('data-off', pin.off);
      el.style.setProperty('--turn', `${pin.turn.toFixed(3)}rad`);
      el.style.transform = `translate(${pin.x.toFixed(1)}px, ${pin.y.toFixed(1)}px)`;
    };
    // The jumper's nav's target (docs/jumper-plan/13-nav.md phase 3), each time it is looked at: a diamond round its body as it is drawn now; out of the
    // room the panels leave, kept on its edge, an arrow its way, as the player's mark is (you.ts pinned).
    const targetAt = () => {
      const l = live.current;
      const el = targetMark.current;
      if (!el) return;
      const id = targetNow.current?.() ?? null;
      if (id !== targetShownNow.current) setTargetShown((targetShownNow.current = id));
      const b = id === null ? undefined : l.shown[l.model.layout.byId.get(id) ?? -1];
      el.hidden = !b;
      if (!b) return;
      const pin = pinned(b.x, b.y, b.depth, { width: l.width, height: l.height, ...insets() });
      el.toggleAttribute('data-off', pin.off);
      el.style.setProperty('--turn', `${pin.turn.toFixed(3)}rad`);
      el.style.setProperty('--r', `${Math.max(9, b.r + 6).toFixed(1)}px`);
      el.style.transform = `translate(${pin.x.toFixed(1)}px, ${pin.y.toFixed(1)}px)`;
    };
    const placed = (frame: ReturnType<typeof frameAt>, camera: Parameters<typeof viewOf>[0]) => {
      const box = surface.current;
      const all = marksNow.current?.() ?? [];
      if (!box) return;
      const g = frame.gate;
      const s = frame.shown[g];
      const view = viewOf(camera, live.current.width, live.current.height, { x: live.current.camera!.cx, y: live.current.camera!.cy });
      const inView = (v: Vec3): Vec3 => [v[0] * view.right[0] + v[1] * view.right[1] + v[2] * view.right[2], v[0] * view.up[0] + v[1] * view.up[1] + v[2] * view.up[2], v[0] * view.back[0] + v[1] * view.back[1] + v[2] * view.back[2]];
      const axis = frame.axes[g]!;
      const x = frame.facings[g]!;
      const [X, Y, Z] = [inView(x), inView([axis[1] * x[2] - axis[2] * x[1], axis[2] * x[0] - axis[0] * x[2], axis[0] * x[1] - axis[1] * x[0]]), inView(axis)];
      if (s && s.show > 0.5 && shotTo.current) {
        const at = box.getBoundingClientRect();
        shotTo.current({ x: s.x + at.left, y: s.y + at.top, r: s.r, X, Y, Z });
      }
      for (const el of box.children as HTMLCollectionOf<HTMLElement>) {
        const m = all.find((k) => k.id === el.dataset.id);
        if (!m || !s || s.r < 14 || s.show < 0.5) {
          el.hidden = true;
          continue;
        }
        const n = [0, 1, 2].map((i) => X[i]! * m.at[0] + Y[i]! * m.at[1] + Z[i]! * m.at[2]);
        el.hidden = n[2]! < 0.05;
        el.style.transform = `translate(${(s.x + n[0]! * s.r).toFixed(1)}px, ${(s.y - n[1]! * s.r).toFixed(1)}px)`;
      }
    };
    const names = () => {
      const l = live.current;
      const box = labels.current;
      if (!box) return;
      const { items } = l.model.layout;
      const small = now.current.size === 'small';
      const chosen = now.current.picked;
      const all = [...(box.children as HTMLCollectionOf<HTMLElement>)].map((el) => {
        const i = Number(el.dataset.index);
        const s = l.shown[i];
        const it = items[i];
        // Every star and planet; a planet's moons once it is near; on a small map only what matters.
        const near = it && it.parent >= 0 && ((l.shown[it.parent]?.r ?? 0) > 45 || it.parent === chosen);
        const on = !!s && !!it && s.depth > 0 && s.show > 0.6 && s.r < 0.32 * Math.min(l.width, l.height) && (i === chosen || i === l.hover || it.body.gate || (!small && (it.parent < 0 || near))) && !isHidden(l.shown, i);
        return { el, i, s, on, rank: i === l.hover ? 0 : i === chosen ? 1 : it?.body.gate ? 2 : it?.body.star ? 3 : it && it.parent < 0 ? 4 : 5 };
      });
      const shown = all.filter((w) => w.on).sort((a, b) => a.rank - b.rank || (b.s?.r ?? 0) - (a.s?.r ?? 0));
      const spots = placeLabels(
        shown.map((w) => {
          const key = w.el.dataset.name ?? '';
          let box2 = l.widths.get(key);
          if (!box2) {
            box2 = [w.el.offsetWidth, w.el.offsetHeight];
            if (box2[0]) l.widths.set(key, box2);
          }
          // (Clear of the gate's mark, of a planet's bright rings.)
          const rings = items[w.i]!.body.world?.rings?.ringlets.some((k) => k.opacity > 0.3) ? 1.55 : 1;
          return { x: w.s!.x, y: w.s!.y, r: w.s!.r * Math.max(rings, w.rank < 3 ? 1.1 : 1) + (w.rank < 3 ? 8 : 1), w: box2[0], h: box2[1], always: w.rank < 2, last: l.sides.get(key) };
        }),
        // (The gate's world with the mark round it; a moon only once its planet is near.)
        l.shown.map((s, i) => (i === l.model.gate ? { ...s, r: s.r * 1.1 + 8 } : s)).filter((s, i) => s.show > 0.5 && s.depth > 0 && (items[i]!.parent < 0 || items[i]!.body.gate || l.shown[items[i]!.parent]!.r > 45)),
        l.width,
        l.height,
      );
      const at = new Map(shown.map((w, k) => [w.el, spots[k] ?? null]));
      shown.forEach((w, k) => spots[k] && l.sides.set(w.el.dataset.name ?? '', spots[k].side));
      for (const { el, i } of all) {
        const spot = at.get(el);
        el.style.opacity = spot ? '1' : '0';
        if (spot) el.style.transform = `translate(${Math.round(spot.x)}px, ${Math.round(spot.y)}px)`;
        el.classList.toggle('sm-on', i === chosen);
      }
    };
    const stop = onBeat(draw, 'star map');
    // (Where the galaxy's map left the picture: no beat without one.)
    if (stage) draw(performance.now());
    return () => {
      stop();
      if (!stage) giveMapRenderer(renderer);
    };
  }, []);

  // ---------------------------------------------------------------------------------------- what the player does

  /** Up to the galaxy's map. */
  const galaxy = useCallback(() => {
    live.current.out = 0;
    now.current.onGalaxy?.();
  }, []);
  if (stage) {
    stage.back.current = () => void (up() || (away ? galaxy() : stage.close()));
    stage.shot.current = () => {
      const l = live.current;
      const cam = l.camera;
      if (!cam) return null;
      const t = moment();
      const eased = l.truth * l.truth * (3 - 2 * l.truth);
      const from = placesAt(l.model, l.model.map.places(t), eased)[l.focus] ?? [0, 0, 0];
      return { camera: { target: [from[0] + cam.offset[0], from[1] + cam.offset[1], from[2] + cam.offset[2]], yaw: cam.yaw, pitch: cam.pitch, distance: cam.distance }, center: { x: cam.cx, y: cam.cy }, truth: eased, now: t };
    };
  }

  const zoomBy = useCallback(
    (factor: number) => {
      const l = live.current;
      const cam = l.camera;
      if (!cam) return;
      if (l.flight) {
        cam.want = l.flight.to.distance;
        cam.offset = [0, 0, 0];
        l.flight = null;
      }
      const { layout: lay } = l.model;
      const goal = now.current.truth ? 1 : 0;
      const it = l.focus >= 0 ? lay.items[l.focus]! : null;
      const nearest = it ? drawnSize(it, lay, goal) * 5 : lay.items[0]!.cell * 4;
      // (Never much farther than where the whole system fits.)
      const farthest = 1.5 * homeShot(l.model, moment(), l.width, l.height, insets(), cam.yaw, goal).camera.distance;
      const want = cam.want * factor;
      // Past the whole system, and on: up to the galaxy.
      l.out = now.current.onGalaxy && l.focus < 0 && want > farthest ? l.out + Math.log(want / farthest) : 0;
      if (l.out > 0.45) return galaxy();
      cam.want = Math.min(farthest, Math.max(nearest, want));
      l.home = false;
      // Drawn far back from a body: back to what it goes round.
      if (it && factor > 1 && cam.want > focusDistance(it, lay, goal, l.width, l.height, insets()) * 7) up();
    },
    [up],
  );
  useEffect(() => {
    const el = holder.current;
    if (!el) return;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      const l = live.current;
      const px = e.deltaY * (e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? 400 : 1);
      // Nearing the whole system with a body under the pointer: to that body.
      if (px < 0 && l.hover >= 0 && now.current.picked < 0 && !l.flight) pick(l.hover);
      else zoomBy(Math.exp(Math.max(-400, Math.min(400, px)) * (e.ctrlKey ? 0.006 : 0.0015)));
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, [pick, zoomBy]);

  const point = (e: ReactPointerEvent) => {
    const r = holder.current!.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };
  const hoverAt = (index: number) => {
    const l = live.current;
    if (l.hover === index) return;
    l.hover = index;
    l.dirty = true;
    holder.current!.style.cursor = index >= 0 ? 'pointer' : '';
  };
  const down = (e: ReactPointerEvent) => {
    const l = live.current;
    e.currentTarget.setPointerCapture(e.pointerId);
    if (l.pointers.size === 0) l.moved = 0;
    l.pointers.set(e.pointerId, point(e));
    l.pinch = 0;
  };
  const move = (e: ReactPointerEvent) => {
    const l = live.current;
    const p = point(e);
    const was = l.pointers.get(e.pointerId);
    if (e.pointerType !== 'touch') l.mouse = p;
    if (!was) return;
    l.pointers.set(e.pointerId, p);
    const dx = p.x - was.x;
    const dy = p.y - was.y;
    l.moved += Math.abs(dx) + Math.abs(dy);
    const cam = l.camera;
    if (!cam || l.moved < 5) return;
    const touches = [...l.pointers.values()];
    // (The right or the middle button held, or Shift: the map moved under the pointer, not turned; slide.ts, as on the galaxy map.)
    if (touches.length === 1 && slides(e)) {
      if (l.flight) {
        cam.want = l.flight.to.distance;
        l.flight = null;
      }
      cam.offset = slid(cam.offset, cam, dx, dy, l.width, l.height);
      l.home = false;
      l.dirty = true;
      return;
    }
    if (touches.length === 2) {
      const apart = Math.hypot(touches[0]!.x - touches[1]!.x, touches[0]!.y - touches[1]!.y);
      if (l.pinch) zoomBy(l.pinch / Math.max(1, apart));
      l.pinch = apart;
    }
    const k = 0.0058 / touches.length;
    cam.yaw -= dx * k;
    cam.pitch = Math.min(PITCH[1], Math.max(PITCH[0], cam.pitch + dy * k));
    if (l.flight) {
      // Turned on its way: it keeps going there, from the side it is turned to.
      l.flight.from.yaw = l.flight.to.yaw = cam.yaw;
      l.flight.from.pitch = l.flight.to.pitch = cam.pitch;
    }
    l.home = false;
    l.dirty = true;
  };
  const lift = (e: ReactPointerEvent) => {
    const l = live.current;
    // (A body picked by the left button alone: the right one moves the map.)
    if (!l.pointers.delete(e.pointerId) || l.pointers.size > 0 || l.moved >= 5 || e.type === 'pointercancel' || e.button !== 0) return;
    const p = point(e);
    const i = bodyUnder(l.shown, p.x, p.y, e.pointerType === 'touch' ? 24 : 12);
    if (i >= 0 || now.current.picked >= 0) pick(i);
  };

  const step = (by: number) => setSpeed(speeds[Math.min(speeds.length - 1, Math.max(0, Math.max(0, speeds.indexOf(speed)) + by))]!);
  const backToNow = () => {
    live.current.offset = 0;
    live.current.dirty = true;
    setSpeed(1);
  };
  const open = () => {
    if (stage) return stage.open();
    const d = dialog.current;
    if (!d) return;
    d.close();
    d.showModal();
    setFull(true);
    holder.current?.focus();
  };
  const close = () => {
    if (stage) return stage.close();
    if (onClose) return onClose();
    const d = dialog.current;
    if (!d) return;
    if (d.open) d.close();
    d.setAttribute('open', '');
    setFull(false);
  };
  useEffect(() => {
    if (onClose) open();
  }, []);
  const keys = (e: KeyboardEvent) => {
    const i = now.current.picked;
    const button = (e.target as HTMLElement).tagName === 'BUTTON';
    const go = (by: number) => {
      if (i < 0) return pick(model.gate);
      const list = siblings(layout, i);
      pick(list[(list.indexOf(i) + by + list.length) % list.length]!);
    };
    const moon = i < 0 ? model.gate : layout.items.findIndex((it) => it.parent === i);
    const acts: Record<string, (() => void) | undefined> = {
      ArrowRight: () => go(1),
      ArrowLeft: () => go(-1),
      ArrowUp: () => void up(),
      ArrowDown: moon >= 0 ? () => pick(moon) : undefined,
      Home: () => pick(-1),
      '+': () => zoomBy(0.7),
      '=': () => zoomBy(0.7),
      '-': () => zoomBy(1 / 0.7),
      ' ': button ? undefined : () => setSpeed(speed === 0 ? 1 : 0),
      n: backToNow,
      // (A system come to from the galaxy: back up there.)
      Escape: full || i >= 0 || away ? () => void (up() || (away ? galaxy() : close())) : undefined,
    };
    const act = e.ctrlKey || e.metaKey || e.altKey ? undefined : acts[e.key];
    if (!act) return;
    e.preventDefault();
    e.stopPropagation();
    act();
  };

  // ---------------------------------------------------------------------------------------- the page's part

  const offset = live.current.offset;
  const atNow = speed === 1 && Math.abs(offset) < 1000 * REAL;
  const card = picked >= 0 ? bodyCard(map, selected!, moment(), name) : null;
  const parent = picked >= 0 ? layout.items[picked]!.parent : -1;
  const moons = picked >= 0 ? layout.items.map((it, i) => ({ it, i })).filter(({ it }) => it.parent === picked) : [];
  const nameOf = (i: number) => bodyName(map, layout.items[i]!.body, name);
  const here = picked >= 0 && layout.items[picked]!.body.gate;
  const heldIndex = heldBy ? (layout.byId.get(heldBy) ?? -1) : -1;

  const about = { className: 'star-map', 'data-place': place, 'data-full': full || undefined, 'data-size': size, 'data-picked': picked >= 0 || undefined, 'aria-label': 'The star system map', onKeyDown: keys };
  const inside = (
    <>
      <div className="sm-view" ref={view}>
        <div
          ref={holder}
          className="sm-canvas"
          tabIndex={0}
          role="application"
          aria-label="The star system: drag to turn it, with the right button or Shift to move it, the wheel to zoom, click a body to go to it; the arrows go from body to body, Escape goes back"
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
        {failed && <p className="sm-failed">This browser can&apos;t draw the map (it has no WebGL2). Its bodies are in the list.</p>}
        <div className="sm-surface" ref={surface}>
          {(marks?.() ?? []).map((m) => (
            <button key={m.id} type="button" data-id={m.id} data-kind={m.kind} data-picked={m.picked || undefined} hidden onClick={() => onMark?.(m.id)} title={m.title ?? m.name} aria-label={m.name}>
              <PoiIcon kind={m.kind} />
            </button>
          ))}
        </div>
        <div className="sm-surface">
          <button ref={youMark} type="button" data-kind="you" hidden onClick={() => onMark?.('you')} title={heldIndex >= 0 ? `You: in the pull of ${nameOf(heldIndex)}` : 'You'} aria-label="You">
            <PoiIcon kind="you" />
          </button>
          <div ref={targetMark} className="sm-target" hidden title="Your target" />
        </div>
        {heldIndex >= 0 && (
          <p className="sm-held">
            In the pull of <b>{nameOf(heldIndex)}</b>
            <HelpTip label="In the pull of">
              Where you are is counted from the body whose pull holds you, which carries you along as it goes round. Out past the edge of its pull, the next one
              out holds you: the giant its world goes round, else the star. Near a body you are marked among its moons as the map spreads them, out to the edge
              of its room; at true scale, where you are.
            </HelpTip>
          </p>
        )}
        <div className="sm-labels" ref={labels} aria-hidden>
          {layout.items.map((it, i) => (
            <span key={it.body.id} data-index={i} data-name={`${nameOf(i)}${it.body.gate ? '*' : ''}${it.body.role}`} className={it.body.gate ? 'sm-label sm-here' : it.body.role === 'moon' ? 'sm-label sm-moon' : 'sm-label'}>
              {nameOf(i)}
            </span>
          ))}
        </div>
        <div className="sm-tools">
          <button type="button" className="sm-listed" aria-pressed={listOpen} onClick={() => setListOpen((o) => !o)}>
            Bodies
          </button>
          {tools}
          {/* (No button up to the galaxy here: Play in 3D's map has its tab, the owner's request, 2026-12-13. Zooming out past the system still goes there.) */}
          {picked >= 0 && (
            <button type="button" className="sm-whole" onClick={() => pick(-1)}>
              Whole system
            </button>
          )}
          <button type="button" className="sm-extra" aria-pressed={zone} title="Where water could be liquid: neither too near its star nor too far" onClick={() => setZone((z) => !z)}>
            Habitable zone
          </button>
          <button type="button" className="sm-extra" aria-pressed={truth} title="Distances and sizes as they really are (a body is never drawn smaller than a dot)" onClick={() => setTruth((v) => !v)}>
            True scale
          </button>
          {/* (Not in Play in 3D, its map shut by Esc or Back, the hint in its corner: the owner's request, 2026-12-13.) */}
          {!stage && (
            <button type="button" onClick={full ? close : open} title={full ? 'Back to the page (Esc)' : 'Open it over the whole window'}>
              {full ? 'Close' : 'Enlarge'}
            </button>
          )}
        </div>
        <div className="sm-time" role="group" aria-label="The map's clock">
          <button type="button" onClick={() => step(-1)} disabled={speed === speeds[0]} title="Slower, then backwards" aria-label="Slower, then backwards">
            <i className="sm-i sm-back" />
          </button>
          <button type="button" onClick={() => setSpeed(speed === 0 ? 1 : 0)} title={speed === 0 ? 'Let it run' : 'Stop it here'} aria-label={speed === 0 ? 'Let it run' : 'Stop it here'}>
            <i className={speed === 0 ? 'sm-i sm-play' : 'sm-i sm-pause'} />
          </button>
          <button type="button" onClick={() => step(1)} disabled={speed === speeds[speeds.length - 1]} title="Faster" aria-label="Faster">
            <i className="sm-i sm-fast" />
          </button>
          <output className={atNow ? 'sm-live' : undefined}>
            {atNow ? (at === undefined ? 'Live' : "The scene's moment") : fromNow(offset)}
            {!atNow && <small>{speedWords(speed)}</small>}
          </output>
          <button type="button" className="sm-now" onClick={backToNow} disabled={atNow}>
            Now
          </button>
        </div>
      </div>
      {place === 'panel' && !full && !card && lead}
      <div className="sm-list" data-open={listOpen || undefined}>
        <BodyList model={model} name={name} picked={picked} here={elsewhere ? 'the gate' : 'here'} target={navTarget ? targetShown : null} onPick={pick} />
      </div>
      {card && (
        <section className="sm-card">
          <header>
            <div>
              <h3 className={here ? 'sm-gate-title' : undefined}>{card.title}</h3>
              <p>{here ? `${elsewhere ? 'The gate is here' : 'You are here'}. ${card.kind}` : card.kind}</p>
            </div>
            {onTarget && selected !== null && (
              <button
                type="button"
                className="sm-target-set"
                aria-pressed={targetShown === selected}
                onClick={() => {
                  const to = targetShown === selected ? null : selected;
                  setTargetShown((targetShownNow.current = to));
                  onTarget(to);
                }}
                title={targetShown === selected ? "Your jumper's target: click to let it go" : "Set as your jumper's target"}
              >
                <TargetIcon />
                {targetShown === selected ? 'Target' : 'Set target'}
              </button>
            )}
            <button type="button" className="sm-close" onClick={() => pick(parent)} title={parent >= 0 ? `Back to ${nameOf(parent)}` : 'Back to the whole system'} aria-label={parent >= 0 ? `Back to ${nameOf(parent)}` : 'Back to the whole system'}>
              {parent >= 0 ? `‹ ${nameOf(parent)}` : '×'}
            </button>
          </header>
          <dl>
            {card.rows.map((r) => (
              <div key={r.label}>
                <dt>{r.label}</dt>
                <dd>{r.value}</dd>
              </div>
            ))}
          </dl>
          {moons.length > 0 && (
            <p className="sm-moons">
              {moons.map(({ it, i }) => (
                <button key={it.body.id} type="button" className={it.body.gate ? 'sm-gate-title' : undefined} onClick={() => pick(i)} title={bodyKind(map, it.body)}>
                  {nameOf(i)}
                </button>
              ))}
            </p>
          )}
          {onCard?.(here)}
        </section>
      )}
      {place === 'panel' && !full && !card && children}
    </>
  );
  if (stage)
    return (
      <div {...about} role="group">
        {inside}
      </div>
    );
  return (
    <dialog
      ref={dialog}
      open
      {...about}
      role={full ? undefined : 'group'}
      // A phone's back gesture (Esc is the map's own: `keys`); closed by the browser whatever it was told: back in its box.
      onCancel={(e) => {
        e.preventDefault();
        if (!up()) close();
      }}
      onClose={() => {
        if (dialog.current && !dialog.current.open) close();
      }}
    >
      {inside}
    </dialog>
  );
}

/** Whether nothing in the picture moved enough to see since it was drawn: a third of a pixel, a world's turn under its light counted. */
function still(shown: readonly Shown[], facings: readonly Vec3[], drawn: { shown: Shown[]; facings: Vec3[] }, width: number, height: number): boolean {
  if (shown.length !== drawn.shown.length) return false;
  // (With the rings and the light round it.)
  const out = (s: Shown) => s.show < 0.02 || s.x + s.r * 4 + 20 < 0 || s.x - s.r * 4 - 20 > width || s.y + s.r * 4 + 20 < 0 || s.y - s.r * 4 - 20 > height;
  return shown.every((s, i) => {
    const d = drawn.shown[i]!;
    if (out(s) && out(d)) return true;
    const f = facings[i]!;
    const g = drawn.facings[i]!;
    const turned = s.r > 7 ? s.r * Math.hypot(f[0] - g[0], f[1] - g[1], f[2] - g[2]) : 0;
    return Math.abs(s.x - d.x) + Math.abs(s.y - d.y) + Math.abs(s.r - d.r) < 0.33 && Math.abs(s.show - d.show) < 0.02 && turned < 0.5;
  });
}

/** So big a planet is drawn (px, its radius) once its ground is asked for, if it has not come yet: big enough to see it (docs/real-sky-plan/08 phase 2). */
const GROUND_SEEN = 6;
/**
 * Its system's other rocky planets' grounds, each a world of ours (ground.ts, neighbours.ts), by their places in the layout: each one's once made, asked for
 * (the one on screen first) once it is drawn big enough to see it.
 */
function neighbourGrounds(model: MapModel, shown: Shown[], seed: number): Map<number, Ground> {
  const out = new Map<number, Ground>();
  const planets = model.map.system.planets;
  model.layout.items.forEach((it, i) => {
    const p = it.body.planet;
    if (it.body.role !== 'planet' || it.body.gate || !p || p.gate || p.kind === 'gas giant' || p.kind === 'ice giant') return;
    const index = planets.indexOf(p);
    const g = (shown[i]?.r ?? 0) >= GROUND_SEEN ? neighbourGroundOf(seed, index) : groundIf(seed, index);
    if (g) out.set(i, g);
  });
  return out;
}

/** Every body, to pick from: the stars, the planets from the star out, the moons of the one picked and of the gate's. */
/** The jumper's target's icon, as on its nav (navPicture.ts): a crosshair. */
function TargetIcon() {
  return (
    <svg viewBox="-12 -12 24 24" width="14" height="14" aria-hidden="true">
      <circle r="6.5" fill="none" stroke="currentColor" strokeWidth="2" />
      <path d="M0 -11V-4M0 4V11M-11 0H-4M4 0H11" stroke="currentColor" strokeWidth="2" />
      <circle r="1.8" fill="currentColor" />
    </svg>
  );
}

function BodyList({ model, name, picked, here, target, onPick }: { model: MapModel; name?: string | undefined; picked: number; /** What it says of the gate's world. */ here: string; /** The jumper's target, marked on its row. */ target: string | null; onPick: (index: number) => void }) {
  const { map, layout, colors } = model;
  const open = new Set<number>();
  for (let i = picked; i >= 0; i = layout.items[i]!.parent) open.add(i);
  for (let i = layout.items[model.gate]!.parent; i >= 0; i = layout.items[i]!.parent) open.add(i);
  const row = (i: number, depth: number): ReactNode => {
    const { body } = layout.items[i]!;
    const kids = layout.items.map((_, k) => k).filter((k) => layout.items[k]!.parent === i);
    const [r, g, b] = colors[i]!;
    return (
      <li key={body.id}>
        <button type="button" className={i === picked ? 'sm-on' : undefined} data-gate={body.gate || undefined} style={{ paddingLeft: 8 + depth * 14 }} aria-current={i === picked || undefined} onClick={() => onPick(i)}>
          <i style={{ background: `rgb(${Math.round(r * 255)}, ${Math.round(g * 255)}, ${Math.round(b * 255)})` }} data-role={body.role} />
          <span>{bodyName(map, body, name)}</span>
          <small>{body.gate ? here : shortKind(map, body)}</small>
          {body.id === target && <b className="sm-target-row" title="Your jumper's target" />}
        </button>
        {kids.length > 0 && open.has(i) && <ul>{kids.map((k) => row(k, depth + 1))}</ul>}
      </li>
    );
  };
  return <ul className="sm-bodies">{layout.items.map((it, i) => (it.parent < 0 ? row(i, 0) : null))}</ul>;
}
