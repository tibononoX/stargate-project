// The 3D model viewer (web/models.html via modelsMain.tsx; on the hub at /tools/models): the game's 3D models, each as the game draws it, turned
// round by hand and seen from any side: our own gate (all round: gateBack.ts), the DHD, the SGC's keyboard, the characters, the forest's trees (trees/), the rocks (rocks/), the puddle jumper (ships/; &flying, &unlit (&unlit=cockpit, &unlit=aft: only that room's lamps out), &ramp: its ramp down, &ramp=0.5: half way; &pods: its drive pods out, the same; &door=0: the door between its rooms shut, &door=0.5 half open; &headlight: its headlight on; &weapons: its weapon bays out, &weapons=0.5 half way; &lod=0 to 3: drawn at that level of detail whatever the distance, which chooses it otherwise). One finger or the left
// button turns, two fingers or the right button slides, the wheel or a pinch comes nearer; the arrows, + and - too. ?model=dhd&view=2&lit=9, or
// &eye=180,20,2,0,3,0: how far round and how high (degrees), how far off, what it looks at (m). At /tools/textures (here: ?textures) it opens on the gate's textures
// (Textures.tsx), the only thing it keeps. A tree: &variant=0 to 2, &drawn=full, mid, impostor, three (side by side) or distance (each level as far as the eye is). The flora's
// trees, by age and season (trees/KindModel.tsx): ?model=flora&kind=larch&age=0&season=2&show=wood. The gate can be lit as on a real world (WorldLight.tsx): &world=1&hour=18&weather=storm.
import { GLYPHS, WEATHERS, WEATHER_LABELS, type Figure, type WeatherKind } from '@stargate/shared';
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import '../../app.css';
import { walkerAt, walked, type Walker } from '../../lib/character/anim/body.ts';
import { PersonRenderer } from '../../lib/character/glPerson.ts';
import { groundOf } from '../../lib/character/ground.ts';
import { characterLight } from '../../lib/character/light.ts';
import { modelFor } from '../../lib/character/models.ts';
import { standing } from '../../lib/character/moves.ts';
import { DhdRenderer } from '../../lib/dhd/glDhd.ts';
import { dhdKeys } from '../../lib/dhd/layout.ts';
import { panelLight } from '../../lib/dhd/look.ts';
import { upright } from '../../lib/dhd/mesh.ts';
import { GateModelRenderer, gateMeshes, type Round } from '../../lib/gate3d/glGate3d.ts';
import { RADIUS } from '../../lib/gate3d/layout.ts';
import { IRIS, LOCK } from '../../lib/gateMotion.ts';
import { boardOf } from '../../lib/keyboard/layout.ts';
import { KeyboardRenderer } from '../../lib/keyboard/glKeyboard.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { rangeFill } from '../../features/rangeFill.ts';
import { useGlCanvas } from '../../features/useGlCanvas.ts';
import { backMesh, sideMesh } from './gateBack.ts';
import { before, eyeOf, focalOf, lightFrom, nearer, poseOf, rayAt, skinBefore, slid, turned, type Orbit, type Stage } from './orbit.ts';
import { stoneAt } from './pick.ts';
import { WORLDS } from '../gateWorlds.ts';
import { TexturePanel, useTextures } from './Textures.tsx';
import { WorldLight, firstHour, type WorldLook } from './WorldLight.tsx';
import { FRAMES, FRAME_PX, TreeRenderer, levelsAt, type Planted, type TreeLevel } from '../trees/glTrees.ts';
import { growTree } from '../trees/grow.ts';
import { TREE_NAMES, VARIANTS, type Tree as TreeMesh, type TreeName } from '../trees/make.ts';
import { KindModel, KindPanel, floraAsked, floraView } from '../trees/KindModel.tsx';
import { DOORS } from '../ships/bulkhead.ts';
import { ShipRenderer } from '../ships/glShip.ts';
import { makeJumper, type Jumper } from '../ships/jumper.ts';
import { LEVELS, levelFor, type Level } from '../ships/detail.ts';
import { STRIDE as SHIP_STRIDE } from '../ships/mesh.ts';
import { podsOn } from '../ships/pods.ts';
import { weaponsOn } from '../ships/weapons.ts';
import { rampDown, rampOn } from '../ships/ramp.ts';
import { JUMPER } from '../ships/shape.ts';
import { rockAsked, RockModel, RockPanel } from '../rocks/RockModel.tsx';
import './models.css';

type V3 = [number, number, number];
type ModelName = 'gate' | 'dhd' | 'keyboard' | Figure | TreeName | 'flora' | 'rocks' | 'jumper';
type GateShow = { lit: number; iris: number; ring: number; locked: boolean };
type Shown = { orbit: RefObject<Orbit>; stage: Stage; from: (o: Orbit) => V3 };
/**
 * The jumper flying or on the grass, its cockpit's lamps lit and its aft cabin's (each apart), how far down its ramp is to go (0 shut, 1 down), how far out its pods (0 in, 1 out: only flying,
 * as the show opens them), how far open the door between its rooms (0 shut, 1 open), its headlight lit, how far out its weapon bays (0 in, 1 out).
 */
type ShipShow = { flying: boolean; power: { cockpit: boolean; aft: boolean; sides: boolean; dash: boolean }; ramp: number; pods: number; door: number; head: boolean; weapons: number };

const DEG = Math.PI / 180;
/** `ship`: how the jumper is to be shown, seen from there. */
const view = (label: string, round: number, lift: number, far: number, at: V3 = [0, 0, 0], ship?: Partial<ShipShow>) => ({ label, orbit: { round: round * DEG, lift: lift * DEG, far, at }, ship });
/** Each model: its name, the views to start from (the first as it opens), how near and how far one can go, m, and how low (radians: not under the ground it is on). */
/** A tree's views: whole, its trunk's foot, where it forks (`fork` m up), under its crown, from far off. */
function treeViews(tall: number, fork: number) {
  return [
    view('Aslant', 32, 6, tall * 1.9, [0, tall * 0.48, 0]),
    view('Its trunk', 24, 4, 3.2, [0, 1.3, 0]),
    view('Where it forks', 36, 6, 3.6, [0, fork, 0]),
    view('Under its crown', 20, -42, 3.4, [0, fork + 1.5, 0]),
    view('Far off', 32, 3, tall * 4.5, [0, tall * 0.45, 0]),
  ];
}
const MODELS: Record<ModelName, { label: string; views: readonly ReturnType<typeof view>[]; reach: readonly [number, number]; low?: number }> = {
  gate: {
    label: 'Our own gate',
    views: [
      view('Aslant', 32, 8, 11),
      view('In front', 0, 0, 10.5),
      view('Its side', 90, 0, 10.5),
      view('Behind', 180, 0, 10.5),
      view('The top chevron', 0, -14, 2, [0, 3.1, 0.2]),
      view('A shoulder', 24, 12, 1.5, [0.5, 3.22, 0.2]),
      view('The inner side', -90, 6, 1.5, [2.57, 0, 0]),
      view('The ring', -8, 4, 1.7, [0, 2.75, 0.1]),
    ],
    reach: [0.4, 16],
  },
  dhd: { label: 'The DHD', views: [view('Aslant', 28, 24, 2.6, [0, -0.28, 0]), view('In front', 0, 10, 2.5, [0, -0.28, 0]), view('Behind', 180, 14, 2.6, [0, -0.28, 0]), view('Its keys', 0, 58, 1.1)], reach: [0.4, 6], low: 0 },
  keyboard: { label: "The SGC's keyboard", views: [view('Aslant', 24, 34, 0.85), view('From above', 0, 80, 0.8), view('Along its keys', 62, 14, 0.55)], reach: [0.32, 3], low: 0.05 },
  man: { label: 'The man', views: [view('Aslant', 24, 4, 3.4, [0, 0.95, 0]), view('Behind', 180, 4, 3.4, [0, 0.95, 0]), view('His face', 14, 0, 0.8, [0, 1.68, 0])], reach: [0.5, 8], low: -0.2 },
  woman: { label: 'The woman', views: [view('Aslant', 24, 4, 3.4, [0, 0.9, 0]), view('Behind', 180, 4, 3.4, [0, 0.9, 0]), view('Her face', 14, 0, 0.8, [0, 1.57, 0])], reach: [0.5, 8], low: -0.2 },
  spruce: {
    label: 'Tree: the spruce',
    views: [view('Aslant', 32, 6, 21, [0, 5.4, 0]), view('Its boughs', 28, 4, 6.5, [0, 3.2, 0]), view('Its top', 30, 10, 4.5, [0, 9.6, 0]), view('Far off', 32, 3, 50, [0, 5, 0])],
    reach: [0.6, 60],
    low: -0.9,
  },
  oak: { label: 'Tree: the oak', views: treeViews(10.5, 3.4), reach: [0.6, 60], low: -0.9 },
  beech: { label: 'Tree: the beech', views: treeViews(11, 4.4), reach: [0.6, 60], low: -0.9 },
  birch: { label: 'Tree: the birch', views: treeViews(12, 6.2), reach: [0.6, 60], low: -0.9 },
  flora: { label: "Trees: the flora's, by age and season", views: [view('Aslant', 32, 6, 42, [0, 10.5, 0]), view('Its foot', 24, 4, 4.5, [0, 1.3, 0]), view('Under its crown', 20, -42, 4, [0, 6, 0]), view('Far off', 32, 3, 160, [0, 10, 0])], reach: [0.6, 400], low: -0.9 },
  rocks: {
    label: 'The rocks',
    views: [view('All of them', 0, 30, 8.8, [0, 0, 0.1]), view('One, aslant', 30, 14, 2.6, [0, 0.3, 0]), view('One, close up', 30, 24, 1.1, [0, 0.4, 0]), view('Standing by it', 20, 30, 4.2, [0, 0.2, 0]), view('From above', 0, 70, 3.6, [0, 0.2, 0])],
    reach: [0.5, 30],
    low: 0.02,
  },
  jumper: {
    label: 'The puddle jumper',
    views: [
      view('Aslant', 38, 16, 15, [0, 1.4, 0]),
      view('In front', 0, 10, 11, [0, 1.5, 2]),
      view('Its side', 90, 3, 14, [0, 1.5, 0]),
      view('Behind', 180, 8, 10, [0, 1.5, -2.5]),
      view('Behind, aslant', 148, 14, 14, [0, 1.4, 0]),
      view('Its ramp', 152, 9, 8, [0, 0.9, -3.6], { flying: false, pods: 0, ramp: 1 }),
      view('Up its ramp', 180, 2, 4.2, [0, 1.3, -1.8], { flying: false, pods: 0, ramp: 1 }),
      view('Its cockpit', 14, 30, 2.6, [-0.1, 0.85, 1]),
      view('Inside, to its window', 179, -1.5, 3, [0.03, 1.5, 2.85]),
      view('Inside, the wall that leans', -29, 16, 2.5, [0.55, 1, -0.2]),
      view('Inside, its aft cabin', -140, 10, 2.3, [0.75, 0.95, 0]),
      view('From above', 0, 72, 15, [0, 1.5, 0.5]),
      view('The windshield', 20, 38, 5.5, [0, 1.9, 2.6]),
      view('A pod, in', 100, 6, 7, [1.8, 1.2, -1.5], { pods: 0 }),
      view('A pod, out', 122, 17, 8.5, [2.1, 0.6, -1.5], { flying: true, pods: 1 }),
      view('How a pod is held', 58, 38, 6.5, [2.4, 0.4, -1.3], { flying: true, pods: 1 }),
      view('Its engines, from behind', 168, 7, 10.5, [0, 0.9, -2.2], { flying: true, pods: 1 }),
      view('From under', 150, -9, 16, [0, 1.5, 0], { flying: true }),
      view('Its belly', -40, -28, 4.6, [0, -0.1, 1.6], { flying: true }),
    ],
    reach: [0.8, 60],
    low: -1.2,
  },
};
const asked = new URLSearchParams(location.search);
const number = (name: string, or: number) => (Number.isFinite(Number(asked.get(name) ?? NaN)) ? Number(asked.get(name)) : or);
const dprNow = () => window.devicePixelRatio || 1;
/** It was opened for the gate's textures. */
const TEXTURES = asked.has('textures') || /\/tools\/textures/i.test(location.pathname);
/** A press that moves less is a click, px. */
const STILL = 5;
let madeAround: { side: ReturnType<typeof sideMesh>; back: ReturnType<typeof backMesh> } | null = null;
/** The gate's side and back, made once. */
const gateAround = () => (madeAround ??= { side: sideMesh(), back: backMesh() });
/** The view the address asks for, if it does. */
const askedView = (): Orbit | null => {
  const [round, lift, far, x, y, z] = (asked.get('eye') ?? '').split(',').map(Number);
  return z !== undefined && [round, lift, far, x, y, z].every(Number.isFinite) ? view('', round!, lift!, far!, [x!, y!, z]).orbit : null;
};
const boxOn = ({ width, height }: Stage) => ({ x: 0, y: 0, w: width, h: height });

function Gate({ orbit, stage, from, show, world }: Shown & { show: GateShow; world: WorldLook | null }) {
  const holder = useRef<HTMLDivElement>(null);
  const around = gateAround();
  useGlCanvas(
    holder,
    GateModelRenderer.create,
    (r, now) => {
      const o = orbit.current;
      const round: Round = { ...before(o, stage), box: boxOn(stage), ...around, behind: world?.behind ?? null };
      const look = world?.front ?? { light: [1, 1, 1] as V3, from: from(o), relief: 0.85, shadow: 0.55, veil: [0, 0, 0, 0] as [number, number, number, number] };
      r.draw(0, 'floor', dprNow(), { ring: show.ring, lockTop: show.locked ? LOCK.top : 0, lockBottom: show.locked ? LOCK.bottom : 0, iris: show.iris * IRIS.closed, lit: Math.min(8, show.lit), lockLit: show.lit > 8, filled: 0, look }, now, round);
    },
    'model viewer',
  );
  return <div ref={holder} />;
}

const KEYS = dhdKeys(GLYPHS.filter((g) => !g.exclusive));
function Dhd({ orbit, stage, from, lit }: Shown & { lit: boolean }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(
    holder,
    DhdRenderer.create,
    (r, now) => {
      const o = orbit.current;
      const way = upright(from(o));
      r.draw(KEYS, { pose: poseOf(o, stage, upright), box: boxOn(stage) }, dprNow(), { keys: KEYS.map((_, i) => (lit && i % 6 === 0 ? 'active' : 'idle')), dome: lit ? 'lit' : 'dark', domeNext: false, down: null, over: null, light: { ...panelLight(null, false), from: way, sun: way } }, now);
    },
    'model viewer',
  );
  return <div ref={holder} />;
}

const BOARD = boardOf('full', GLYPHS.filter((g) => !g.exclusive));
function Keyboard({ orbit, stage, from, lit }: Shown & { lit: boolean }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(
    holder,
    KeyboardRenderer.create,
    (r, now) => {
      const o = orbit.current;
      r.draw(BOARD, -0.3, { pose: poseOf(o, stage), box: boxOn(stage) }, dprNow(), { keys: BOARD.keys.map((_, i) => (lit && i % 6 === 0 ? 'active' : 'idle')), down: null, over: null, iris: lit, shut: false, lamps: [lit, lit, false], light: { ...panelLight(null, false), from: from(o) } }, now);
    },
    'model viewer',
  );
  return <div ref={holder} />;
}

/** He stands where nothing is, 5 m before a gate that isn't there. */
const FLOOR = groundOf({ gate: { cx: 960, top: 60, size: 650 }, footing: 'floor', view: { width: 1920, height: 1080 } });
const SPOT = standing({ x: 0, y: 0, z: 5 });
function Person({ figure, orbit, stage, from }: Shown & { figure: Figure }) {
  const holder = useRef<HTMLDivElement>(null);
  const him = useRef<{ w: Walker; last: number } | null>(null);
  useGlCanvas(
    holder,
    PersonRenderer.create,
    (r, now) => {
      const model = modelFor(figure);
      if (!model) return;
      const was = him.current?.w.model === model ? him.current : { w: walkerAt(SPOT, FLOOR, model, figure), last: now };
      const w = walked(was.w, SPOT, FLOOR, Math.min(0.1, (now - was.last) / 1000));
      him.current = { w, last: now };
      const o = orbit.current;
      const { eye, place } = before({ ...o, at: [o.at[0], o.at[1], o.at[2] + SPOT.z] }, stage);
      const { right, up, back } = eyeOf(o);
      const way = from(o);
      const seen = [right, up, back].map((a) => a[0] * way[0] + a[1] * way[1] + a[2] * way[2]) as V3;
      r.draw({ model, skin: skinBefore(w.skin, place), ground: { x: 0, y: -50, z: 0 }, eye, view: stage, dpr: dprNow(), cover: null, light: { ...characterLight(null, null, null, 0), from: seen, under: 0 }, filled: false });
    },
    'model viewer',
  );
  return <div ref={holder} />;
}

/** How the trees are shown: one level of them, the three side by side (full, middle, impostor), or each as far as the eye is from it. */
type DrawnAs = TreeLevel | 'three' | 'distance';
const DRAWN_AS: Record<DrawnAs, string> = { full: 'In full', mid: 'Its middle level', impostor: 'Its impostor', three: 'The three side by side', distance: 'By how far it is' };
const LEVEL_NAMES: Record<TreeLevel, string> = { full: 'in full', mid: 'its middle level', impostor: 'its impostor' };
/** What the panel says it is drawn as now: a level, or the fade from one to the next. */
const nowDrawn = (levels: readonly { level: TreeLevel }[]) => (levels.length > 1 ? `fading from ${LEVEL_NAMES[levels[0]!.level]} to ${LEVEL_NAMES[levels[1]!.level]}` : LEVEL_NAMES[levels[0]!.level]);

/** A tree of the forest, grown in a worker the first time it is asked for (a second or so), on its grass in the sun. */
function TreeModel({ name, variant, orbit, stage, from, drawnAs, told }: Shown & { name: TreeName; variant: number; drawnAs: DrawnAs; told: (tree: TreeMesh | null, now: string | null) => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const [tree, setTree] = useState<TreeMesh | null>(null);
  const said = useRef<string | null>(null);
  useEffect(() => {
    let gone = false;
    setTree(null);
    void growTree(name, variant).then((t) => !gone && setTree(t));
    return () => {
      gone = true;
    };
  }, [name, variant]);
  useEffect(() => told(tree, said.current), [tree, told]);
  useGlCanvas(
    holder,
    TreeRenderer.create,
    (r) => {
      const o = orbit.current;
      const { eye, right, up, back } = eyeOf(o);
      let planted: Planted[] = [];
      if (tree) {
        if (drawnAs === 'three') {
          const apart = tree.radius * 1.6;
          planted = (['full', 'mid', 'impostor'] as const).map((level, i) => ({ tree, level, at: [(i - 1) * apart, 0] as const }));
        } else {
          const levels = drawnAs === 'distance' ? levelsAt(Math.hypot(eye[0] - tree.centre[0], eye[1] - tree.centre[1], eye[2] - tree.centre[2])) : [{ level: drawnAs, shown: [0, 1] as const }];
          const now = nowDrawn(levels);
          if (now !== said.current) {
            said.current = now;
            told(tree, now);
          }
          planted = levels.map(({ level, shown }) => ({ tree, level, shown, at: [0, 0] as const }));
        }
      }
      r.draw(planted, { eye, right, up, back, focal: focalOf(stage) }, stage, dprNow(), from(o));
    },
    'model viewer',
  );
  return (
    <>
      <div ref={holder} />
      {!tree && <p className="models-growing">Growing the tree…</p>}
    </>
  );
}
const isTree = (name: ModelName): name is TreeName => (TREE_NAMES as readonly string[]).includes(name);

const madeJumpers: (Jumper | null)[] = [null, null, null, null];
/** The puddle jumper at a level of detail (ships/detail.ts), each made once when it is first wanted (a second for all of it, less for the coarser ones). */
const jumper = (level: Level = 0) => (madeJumpers[level] ??= makeJumper(undefined, level));
/** A level of detail asked for (&lod=0 to 3), whatever the distance: to look at one. */
const PINNED: Level | null = asked.has('lod') ? (Math.max(0, Math.min(3, Math.round(number('lod', 0)))) as Level) : null;
/** How many triangles it is. */
const trianglesOf = ({ solid, ramp, pods, weapons, leaves }: Jumper) => [solid, ramp, ...pods.map((p) => p.data), ...weapons.map((w) => w.data), ...leaves.map((l) => l.data)].reduce((m, part) => m + part.length, 0) / SHIP_STRIDE / 3;
/** How high it flies when it is shown flying, m: seen from under. */
const FLYING = 2.4;
/** How high it stands on the grass, its floor over it, m: its belly just off it. */
const STANDS = JUMPER.hang + 0.03;
/** The puddle jumper on the grass, in the sun, or flying over it (until its pods are in); its ramp, its pods, its weapon bays and its door go where they are asked to in their own time. */
function Ship({ orbit, stage, from, flying, power, ramp, pods, door, head, weapons }: Shown & ShipShow) {
  const holder = useRef<HTMLDivElement>(null);
  const way = useRef({ ramp: { at: ramp, speed: 0 }, pods: { at: pods, speed: 0 }, door: { at: door, speed: 0 }, weapons: { at: weapons, speed: 0 }, last: 0 });
  // (The level of detail it is drawn at: as many pixels as a metre of it takes on the screen ask, from the one it had.)
  const level = useRef<Level>(0);
  useGlCanvas(
    holder,
    ShipRenderer.create,
    (r, now) => {
      const o = orbit.current;
      const was = way.current;
      const later = was.last ? Math.min(100, now - was.last) / 1000 : 0;
      const on = (way.current = { ramp: rampOn(was.ramp, ramp, later), pods: podsOn(was.pods, pods, later), door: rampOn(was.door, door, later, DOORS), weapons: weaponsOn(was.weapons, weapons, later), last: now });
      const flies = flying || on.pods.at > 0;
      const lift = flies ? FLYING : STANDS;
      const { eye, right, up, back } = eyeOf({ ...o, at: [o.at[0], o.at[1] + lift, o.at[2]] });
      const { centre } = jumper();
      const far = Math.max(0.1, Math.hypot(eye[0] - centre[0], eye[1] - centre[1] - lift, eye[2] - centre[2]));
      level.current = PINNED ?? levelFor((focalOf(stage) * dprNow()) / far, level.current);
      r.draw(jumper(level.current), { eye, right, up, back, focal: focalOf(stage) }, stage, dprNow(), from(o), { lift, power: { cockpit: power.cockpit ? 1 : 0, aft: power.aft ? 1 : 0 }, panels: { sides: power.sides ? 1 : 0, dash: power.dash ? 1 : 0 }, drive: flies ? 1 : 0, turn: rampDown(STANDS) * on.ramp.at, pods: on.pods.at, door: on.door.at, head: head ? 1 : 0, weapons: on.weapons.at });
    },
    'model viewer',
  );
  return <div ref={holder} />;
}

export function ModelViewer() {
  const [name, setName] = useState<ModelName>((asked.get('model') ?? '') in MODELS ? (asked.get('model') as ModelName) : 'gate');
    const model = MODELS[name];
  const [flora, setFlora] = useState(() => floraAsked(asked));
  const [floraFacts, setFloraFacts] = useState('');
  const orbit = useRef<Orbit>(askedView() ?? (name === 'flora' && !asked.has('view') ? floraView(flora) : null) ?? model.views[number('view', 0)]?.orbit ?? model.views[0]!.orbit);
  const [gate, setGate] = useState<GateShow>({ lit: number('lit', 0), iris: number('iris', 0), ring: number('ring', 0), locked: asked.has('locked') });
  const [lit, setLit] = useState(asked.has('lit'));
  const [light, setLight] = useState({ round: number('from', -35), up: number('up', 48), along: !asked.has('from') });
  // A real world's light on the gate: which (none: an even one), its hour, its weather; what it gives.
  const [world, setWorld] = useState(() => {
    const i = number('world', -1);
    const which = i in WORLDS ? i : -1;
    return { which, hour: which < 0 ? 12 : number('hour', firstHour(which)), weather: (WEATHERS as readonly string[]).includes(asked.get('weather') ?? '') ? (asked.get('weather') as WeatherKind) : ('' as const) } as { which: number; hour: number; weather: WeatherKind | '' };
  });
  const [worldLook, setWorldLook] = useState<WorldLook | null>(null);
  const inWorld = name === 'gate' && world.which >= 0;
  const [spins, setSpins] = useState(asked.has('spins'));
  const [variant, setVariant] = useState(Math.min(VARIANTS - 1, Math.max(0, Math.round(number('variant', 0)))));
  const [drawnAs, setDrawnAs] = useState<DrawnAs>(((asked.get('drawn') ?? '') in DRAWN_AS ? asked.get('drawn') : 'full') as DrawnAs);
  const [treeFacts, setTreeFacts] = useState<{ full: number; mid: number; now: string | null } | null>(null);
  const tell = useCallback((t: TreeMesh | null, now: string | null) => setTreeFacts(t && { full: t.full.length / 36, mid: t.mid.length / 36, now }), []);
  const [ship, setShip] = useState<ShipShow>(() => {
    const part = (name: string) => (asked.has(name) ? Math.min(1, Math.max(0, Number(asked.get(name) || 1) || 0)) : 0);
    // (?unlit: all its lamps out; ?unlit=cockpit, aft, sides or dash: those alone.)
    const lit = (lamps: string) => !['', lamps].includes(asked.get('unlit') ?? 'lit');
    return { flying: asked.has('flying') || part('pods') > 0, power: { cockpit: lit('cockpit'), aft: lit('aft'), sides: lit('sides'), dash: lit('dash') }, ramp: part('ramp'), pods: part('pods'), door: asked.has('door') ? part('door') : 1, head: asked.has('headlight'), weapons: part('weapons') };
  });
  const [rocks, setRocks] = useState(() => rockAsked(asked));
  const [rockTriangles, setRockTriangles] = useState<readonly number[]>([]);
  const [pale, setPale] = useState(asked.has('pale'));
  const textures = useTextures();
  const [texturing, setTexturing] = useState(TEXTURES);
  const box = useRef<HTMLDivElement>(null);
  const [stage, setStage] = useState<Stage | null>(null);
  useLayoutEffect(() => {
    const el = box.current!;
    const measure = () => setStage({ width: Math.max(1, el.clientWidth), height: Math.max(1, el.clientHeight) });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
    const choose = (next: ModelName) => {
    orbit.current = next === 'flora' ? floraView(flora) : MODELS[next].views[0]!.orbit;
    setName(next);
  };
  // Turning by itself, on the game clock.
  useEffect(() => {
    if (!spins) return;
    let last = 0;
    return onBeat((now) => {
      if (last) orbit.current = { ...orbit.current, round: orbit.current.round + (Math.min(100, now - last) / 1000) * 0.35 };
      last = now;
    }, 'model viewer');
  }, [spins]);

  // The hands: one turns, two slide and come nearer.
  const hands = useRef(new Map<number, { x: number; y: number }>());
  const press = useRef<{ x: number; y: number; still: boolean } | null>(null);
  const { reach, low } = model;
  const move = (e: React.PointerEvent) => {
    const was = hands.current.get(e.pointerId);
    if (!was || !stage) return;
    const to = { x: e.clientX, y: e.clientY };
    // (A hand that trembles still clicks.)
    const pressed = press.current;
    if (pressed?.still && Math.hypot(to.x - pressed.x, to.y - pressed.y) < STILL) return;
    if (pressed) pressed.still = false;
    const [dx, dy] = [to.x - was.x, to.y - was.y];
    const other = [...hands.current].find(([id]) => id !== e.pointerId)?.[1];
    if (other) {
      const apart = (p: { x: number; y: number }) => Math.max(20, Math.hypot(p.x - other.x, p.y - other.y));
      orbit.current = slid(nearer(orbit.current, apart(was) / apart(to), reach), dx / 2, dy / 2, stage);
    } else if (e.buttons & 6 || e.shiftKey) orbit.current = slid(orbit.current, dx, dy, stage);
    else orbit.current = turned(orbit.current, dx, dy, low);
    hands.current.set(e.pointerId, to);
  };
  const down = (e: React.PointerEvent<HTMLDivElement>) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    press.current = { x: e.clientX, y: e.clientY, still: hands.current.size === 0 && e.button === 0 };
    hands.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
  };
  // A click on the gate, its textures open: what is there.
  const lift = (e: React.PointerEvent<HTMLDivElement>) => {
    const clicked = hands.current.delete(e.pointerId) && e.type === 'pointerup' && press.current?.still;
    press.current = null;
    if (!clicked || !texturing || name !== 'gate' || !stage) return;
    const at = e.currentTarget.getBoundingClientRect();
    const { from: eye, way } = rayAt(orbit.current, stage, e.clientX - at.left, e.clientY - at.top);
    const { sector, ring } = gateMeshes();
    textures.pick(stoneAt({ from: [eye[0] / RADIUS, eye[1] / RADIUS, eye[2] / RADIUS], way }, { sector, ring, ...gateAround() }, gate.ring, gate.iris > 0.5));
  };
  // (Not passive: the page doesn't zoom or scroll with it.)
  useEffect(() => {
    const el = box.current!;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      orbit.current = nearer(orbit.current, Math.exp(Math.max(-60, Math.min(60, e.deltaY)) * 0.0022), reach);
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, [reach]);
  const keys = (e: React.KeyboardEvent) => {
    const by: Record<string, () => Orbit> = {
      ArrowLeft: () => turned(orbit.current, -18, 0, low),
      ArrowRight: () => turned(orbit.current, 18, 0, low),
      ArrowUp: () => turned(orbit.current, 0, -18, low),
      ArrowDown: () => turned(orbit.current, 0, 18, low),
      '+': () => nearer(orbit.current, 0.9, reach),
      '=': () => nearer(orbit.current, 0.9, reach),
      '-': () => nearer(orbit.current, 1.1, reach),
    };
    if (!by[e.key]) return;
    e.preventDefault();
    orbit.current = by[e.key]!();
  };

  const from = useCallback((o: Orbit): V3 => [...lightFrom(light.round, light.up, light.along ? o : null)] as V3, [light]);
  const shown = stage && { orbit, stage, from };
  const slider = (label: string, value: number, [min, max, step]: readonly [number, number, number], set: (v: number) => void) => (
    <label>
      {label}
      <input type="range" className="ui-range" min={min} max={max} step={step} value={value} style={rangeFill(value, min, max)} onChange={(e) => set(Number(e.target.value))} />
    </label>
  );
  const box_ = (label: ReactNode, value: boolean, set: (v: boolean) => void) => (
    <label>
      <input type="checkbox" checked={value} onChange={(e) => set(e.target.checked)} /> {label}
    </label>
  );
  return (
    <div className="models">
      <div className="models-stage" ref={box} data-pale={pale || undefined} tabIndex={0} role="application" aria-label={`${model.label}, in 3D: the arrows turn it, + and - come nearer and go back`} onKeyDown={keys} onPointerDown={down} onPointerMove={move} onPointerUp={lift} onPointerCancel={lift} onContextMenu={(e) => e.preventDefault()}>
        {shown && name === 'gate' && <Gate {...shown} show={gate} world={inWorld ? worldLook : null} />}
        {inWorld && <WorldLight world={world.which} hour={world.hour} weather={world.weather} lit={gate.lit} tell={setWorldLook} />}
        {shown && name === 'dhd' && <Dhd {...shown} lit={lit} />}
        {shown && name === 'keyboard' && <Keyboard {...shown} lit={lit} />}
        {shown && (name === 'man' || name === 'woman') && <Person key={name} {...shown} figure={name} />}
                {shown && isTree(name) && <TreeModel {...shown} name={name} variant={variant} drawnAs={drawnAs} told={tell} />}
        {shown && name === 'flora' && <KindModel {...shown} show={flora} told={setFloraFacts} />}
        {shown && name === 'jumper' && <Ship {...shown} {...ship} />}
        {shown && name === 'rocks' && <RockModel {...shown} show={rocks} told={setRockTriangles} />}
      </div>
      <form className="models-panel" onSubmit={(e) => e.preventDefault()}>
        <h1>3D models</h1>
        <label>
          Model
          <select value={name} onChange={(e) => choose(e.target.value as ModelName)}>
            {Object.entries(MODELS).map(([id, m]) => (
              <option key={id} value={id}>
                {m.label}
              </option>
            ))}
          </select>
        </label>
        <fieldset>
          <legend>The light</legend>
          {name === 'gate' && (
            <select aria-label="The light" value={world.which} onChange={(e) => setWorld({ ...world, which: Number(e.target.value), hour: Number(e.target.value) < 0 ? 12 : firstHour(Number(e.target.value)) })}>
              <option value={-1}>An even light</option>
              {WORLDS.map((label, i) => (
                <option key={label} value={i}>
                  {label}
                </option>
              ))}
            </select>
          )}
          {inWorld && world.which < WORLDS.length - 1 && (
            <>
              {slider(`Hour: ${Math.floor(world.hour)}:${String(Math.floor((world.hour % 1) * 60)).padStart(2, '0')}`, world.hour, [0, 24, 0.1], (v) => setWorld({ ...world, hour: v }))}
              <label>
                Weather
                <select value={world.weather} onChange={(e) => setWorld({ ...world, weather: e.target.value as WeatherKind | '' })}>
                  <option value="">Its own</option>
                  {WEATHERS.map((w) => (
                    <option key={w} value={w}>
                      {WEATHER_LABELS[w]}
                    </option>
                  ))}
                </select>
              </label>
            </>
          )}
          {!inWorld && slider(`From ${Math.abs(light.round)}° ${light.round < 0 ? 'left' : 'right'}`, light.round, [-180, 180, 1], (v) => setLight({ ...light, round: v }))}
          {!inWorld && slider(`${light.up}° up`, light.up, [-20, 90, 1], (v) => setLight({ ...light, up: v }))}
          {!inWorld && box_('It goes along with you', light.along, (v) => setLight({ ...light, along: v }))}
        </fieldset>
        {name === 'gate' && (
          <details className="models-textures" open={texturing} onToggle={(e) => setTexturing(e.currentTarget.open)}>
            <summary>Textures</summary>
            <TexturePanel textures={textures} />
          </details>
        )}
        <fieldset>
          <legend>Seen</legend>
          <div className="models-views">
            {model.views.map((v) => (
              <button
                key={v.label}
                type="button"
                onClick={() => {
                  orbit.current = v.orbit;
                  if (v.ship) setShip((s) => ({ ...s, ...v.ship }));
                }}
              >
                {v.label}
              </button>
            ))}
          </div>
        </fieldset>
        {isTree(name) && (
          <fieldset>
            <legend>The tree</legend>
            <label>
              Which
              <select value={variant} onChange={(e) => setVariant(Number(e.target.value))}>
                {Array.from({ length: VARIANTS }, (_, i) => (
                  <option key={i} value={i}>
                    {i === 0 ? 'The one chosen' : `Variant ${i}`}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Drawn
              <select
                value={drawnAs}
                onChange={(e) => {
                  const next = e.target.value as DrawnAs;
                  // (The three side by side: far enough to see them all.)
                  if (next === 'three') orbit.current = { ...model.views[0]!.orbit, round: 0, far: model.views[0]!.orbit.far * 2 };
                  setDrawnAs(next);
                }}
              >
                {Object.entries(DRAWN_AS).map(([id, label]) => (
                  <option key={id} value={id}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
            {treeFacts && (
              <p className="models-facts">
                {treeFacts.now && drawnAs === 'distance' && <>Now {treeFacts.now}. </>}
                In full {treeFacts.full.toLocaleString('en')} triangles, its middle level {treeFacts.mid.toLocaleString('en')}, its impostor 2 ({FRAMES}×{FRAMES} pictures of {FRAME_PX} px).
              </p>
            )}
          </fieldset>
        )}
        {name === 'rocks' && <RockPanel show={rocks} set={setRocks} triangles={rockTriangles} />}
        {name === 'flora' && <KindPanel show={flora} set={setFlora} orbit={orbit} facts={floraFacts} />}
        {name === 'jumper' && (
          <fieldset>
            <legend>The jumper</legend>
            {box_('Its ramp down', ship.ramp > 0, (v) => setShip({ ...ship, ramp: v ? 1 : 0 }))}
            {box_('Its pods out', ship.pods > 0, (v) => setShip({ ...ship, pods: v ? 1 : 0, flying: v || ship.flying }))}
            {box_('Flying', ship.flying, (v) => setShip({ ...ship, flying: v, pods: v ? ship.pods : 0 }))}
            {box_('Its weapon bays out', ship.weapons > 0, (v) => setShip({ ...ship, weapons: v ? 1 : 0 }))}
            {box_('Its door open', ship.door > 0, (v) => setShip({ ...ship, door: v ? 1 : 0 }))}
            {box_('Its headlight on', ship.head, (v) => setShip({ ...ship, head: v }))}
            {/* (Its lamps, each group on its own, as they come on as one goes in: camera/jumperHere.ts lampsAsked.) */}
            {box_('Its aft cabin’s lamps overhead lit', ship.power.aft, (v) => setShip({ ...ship, power: { ...ship.power, aft: v } }))}
            {box_('Its cockpit’s lamps overhead lit', ship.power.cockpit, (v) => setShip({ ...ship, power: { ...ship.power, cockpit: v } }))}
            {box_('Its side lamps lit', ship.power.sides, (v) => setShip({ ...ship, power: { ...ship.power, sides: v } }))}
            {box_('Its dashboard lit', ship.power.dash, (v) => setShip({ ...ship, power: { ...ship.power, dash: v } }))}
            <p className="models-facts">
              {JUMPER.long} m long, {JUMPER.wide} m wide, {JUMPER.tall} m tall, its pods in: {trianglesOf(jumper()).toLocaleString('en')} triangles; further away,
              coarser: {LEVELS.slice(1).map((k) => trianglesOf(jumper(k)).toLocaleString('en')).join(', ')}.
            </p>
          </fieldset>
        )}
        {box_('Turning by itself', spins, setSpins)}
        {name === 'gate' && (
          <fieldset>
            <legend>The gate</legend>
            {slider(`Chevrons lit: ${gate.lit}`, gate.lit, [0, 9, 1], (v) => setGate({ ...gate, lit: v }))}
            {slider(`Iris shut: ${Math.round(gate.iris * 100)}%`, gate.iris, [0, 1, 0.01], (v) => setGate({ ...gate, iris: v }))}
            {slider(`Ring turned by ${gate.ring}°`, gate.ring, [-180, 180, 1], (v) => setGate({ ...gate, ring: v }))}
            {box_('The top chevron locked', gate.locked, (v) => setGate({ ...gate, locked: v }))}
          </fieldset>
        )}
        {(name === 'dhd' || name === 'keyboard') && box_('Lit', lit, setLit)}
        {box_('On a pale background', pale, setPale)}
        <p>Drag to turn it, right-drag (or two fingers) to slide it, the wheel (or a pinch) to come nearer.</p>
      </form>
    </div>
  );
}
