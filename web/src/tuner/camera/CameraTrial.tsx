// A trial of a free camera (web/camera.html via cameraMain.tsx; on the hub at /tools/camera; the owner's requests, 2026-12-08: a camera that rose as one walked away,
// then one "more like a GTA would", and first person): walk away from the gate in any direction, endlessly. A real
// world's sky and light, all round, our gate, the DHD and the character; the land is rough, only made for this. Nothing of it is in the game,
// nothing is kept but which of its sections are open (lib/sections.ts). ?hour=18&x=60&z=-40&turn=90&view=eyes (near, middle, far)&who=woman&bare (the panel shut)&fly=400000&tilt=60 (the free camera, m up, degrees down; &moon=0: before its first moon): as it opens.
import type { WeatherKind } from '@stargate/shared';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import '../../app.css';
import kept from '../../defaults/camera.ts';
import { SaveDefaults } from '../../features/SaveDefaults.tsx';
import { Section } from '../../features/Section.tsx';
import { saved } from '../../lib/saved.ts';
import { rangeFill } from '../../features/rangeFill.ts';
import { driven, walked, walkerAt, type Walker } from '../../lib/character/anim/body.ts';
import { motionNow } from '../../lib/character/anim/motion.ts';
import { Controls } from '../../lib/character/controls.ts';
import type { Ground, Solid } from '../../lib/character/ground.ts';
import { modelFor } from '../../lib/character/models.ts';
import { JOGS, MOVES, MOVES_DEFAULTS, STILL, moved, standing, type Input, type Mover } from '../../lib/character/moves.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { audio } from '../../lib/audio.ts';
import { soundWorld } from '../../lib/ambience/world.ts';
import { domeOf } from '../../lib/dhd/look.ts';
import { atDhd } from '../../lib/dhd/place.ts';
import { HORIZON_DEFAULTS, MAX_WAVES, WAVE_SECONDS, type Wave } from '../../lib/eventHorizon.ts';
import { HORIZON_RADIUS } from '../../lib/gateShine.ts';
import { dhdButton } from '../../lib/state.ts';
import { serverNow } from '../../lib/store.ts';
import { VORTEX_DEFAULTS, caught, ownOf } from '../../lib/vortex.ts';
import { motionAt, useGateMotion, useGateMoves } from '../../features/gate/useGateMoves.ts';
import { Dialler } from '../dialler.ts';
import { timeAt } from '../../lib/look.ts';
import { TrialRenderer } from './glTrial.ts';
import { COLORS, ENV, GATE, SEED, faceTo, globeAt, skyAt } from './world.ts';
import { LOOKS, MADE, RADIUS, flatAt, flown, flyerAt, frameAt, globeHeight, homeAt, outOf, planet, spaceAt, type Flyer, type V3 } from './globe.ts';
import { CENTRE, DHD_AT, KEYS, type GateNow } from './gateWorld.ts';
import { ANIMATION, AnimationSliders, FASTEST, changed, nowSaved, toSave, type Animation } from './Animation.tsx';
import { CameraHand } from './hand.ts';
import { groundAt, heightAt } from './land.ts';
import { onSlope, tooSteep, RIG_DEFAULTS, VIEWS, eyeFor, rigAt, rigged, shifted, smooth, speedFor, wheeled, widened, type Rig, type RigSettings, type Sprung, type View } from './rig.ts';
import './camera.css';

const WEATHERS = [['few', 'A few clouds'], ['scattered', 'Scattered clouds'], ['cloudy', 'Cloudy'], ['clear', 'Clear'], ['storm', 'Storm (its clouds only)']] as const;
/** The character's own rules end at the gate and the screen's sides: he walks this far in front of it, where there are none. */
const FROM = 4000;
const asked = new URLSearchParams(location.search);
/** Stepping through, s: the view goes dark, then he is out again. */
const THROUGH = { in: 0.28, out: 0.6 };
/** The land as the camera has it while the event horizon is there: it never goes to the other side of it from him. */
const pastDisc = (side: number) => (x: number, z: number) => (Math.abs(x) < 2.6 && z * Math.sign(side) < 0.12 ? 99 : heightAt(x, z));
/** Nobody goes into the event horizon before it is calm. */
const SHUT: Solid = { x0: -2.5, x1: 2.5, z0: FROM - 0.06, z1: FROM + 0.06, top0: 99, top1: 99 };
const WHO = asked.get('who') === 'woman' ? 'woman' : 'man';
const number = (name: string, or: number) => (Number.isFinite(Number(asked.get(name) ?? NaN)) ? Number(asked.get(name)) : or);

const post = (x: number, z: number, r: number): Solid => ({ x0: x - r, x1: x + r, z0: z + FROM - r, z1: z + FROM + r, top0: 99, top1: 99 });
/** The ring where it goes into the ground, the DHD. */
const BUILT: readonly Solid[] = [...[-2.75, 2.75].map((x) => ({ ...post(x, 0, 0.3), x0: x - 0.75, x1: x + 0.75 })), post(DHD_AT.x, DHD_AT.z, 0.5)];
const ground: Ground = {
  eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 },
  footing: 'buried',
  raised: 0,
  view: { width: 2e6, height: 1e3 },
  free: false,
  solids: [],
  blocks: BUILT,
  cover: null,
  // (A little over it: on a slope the ground came up through his soles.)
  earth: (x, z) => groundAt(x, z - FROM) + 0.008,
  back: () => 1,
  line: 0,
  drawn: () => -4,
  round: false,
};

type Numbers = { [K in keyof RigSettings]: RigSettings[K] extends number ? K : never }[keyof RigSettings];
type Boxes = Exclude<keyof RigSettings, Numbers>;
type Row = { key: Numbers; label: string; min: number; max: number; step: number; unit: string };
const row = (key: Numbers, label: string, min: number, max: number, step: number, unit = ''): Row => ({ key, label, min, max, step, unit });
const GROUPS: readonly { title: string; boxes: readonly { key: Boxes; label: string }[]; rows: readonly Row[] }[] = [
  {
    title: 'The camera',
    boxes: [],
    rows: [row('far', 'How far behind', 2, 12, 0.1, ' m'), row('high', 'Height it looks at', 0.6, 2.5, 0.05, ' m'), row('rest', 'Default tilt', -10, 45, 1, '°'), row('up', 'As far as it looks up', 0, 85, 1, '°'), row('down', 'As far as it looks down', 10, 85, 1, '°'), row('eyes', 'First person, eye height', 1.2, 2, 0.01, ' m')],
  },
  {
    title: 'Sideways',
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
    boxes: [{ key: 'follows', label: 'Swing back as I move' }],
    rows: [row('wait', 'Wait before it does', 0, 6, 0.1, ' s'), row('follow', 'How strongly', 0.1, 5, 0.1, ''), row('followFrom', 'Only faster than', 0, 6, 0.1, ' m/s'), row('followAngle', 'Only going within this angle of the view', 0, 180, 5, '°'), row('back', 'Farther back in a sprint', 0, 4, 0.1, ' m'), row('widerJog', 'Wider in a jog', 0, 25, 1, '°'), row('wider', 'Wider still in a sprint', 0, 25, 1, '°'), row('widens', 'Time it takes to widen', 0.1, 6, 0.1, ' s')],
  },
  {
    title: 'Looking round',
    boxes: [{ key: 'invert', label: 'Up and down the other way' }],
    rows: [row('mouse', 'Mouse', 0.1, 4, 0.1, ' ×'), row('turn', 'Stick and arrows, across', 30, 400, 5, '°/s'), row('turnUp', 'Stick and arrows, up and down', 20, 300, 1, '°/s'), row('soft', 'Softness', 0.01, 0.6, 0.01, ' s')],
  },
  {
    title: 'My speed',
    boxes: [],
    rows: [row('slowest', 'Slowest', 0.3, 3, 0.1, ' m/s'), row('fastest', 'Fastest, not sprinting', 1, MOVES.sprint, 0.1, ' m/s'), row('jogs', 'Walks below, jogs above', 1.5, 2.8, 0.05, ' m/s'), row('jogLeast', 'Slowest jog', 1.5, MOVES.sprint, 0.1, ' m/s'), row('sprint', 'Sprint', 4, 8.4, 0.1, ' m/s'), row('uphill', 'Slower up a steep slope', 0, 80, 5, ' %'), row('downhill', 'Slower down one', 0, 80, 5, ' %'), row('level', 'Slopes that don’t slow me, up to', 0, 15, 0.5, '°'), row('sprintUp', 'No sprinting uphill from', 5, 60, 1, '°'), row('sprintDown', 'No sprinting downhill from', 5, 60, 1, '°'), row('shift', 'Time from one speed to another', 0.1, 4, 0.1, ' s')],
  },
  {
    title: 'Joystick curves',
    boxes: [],
    rows: [row('curveX', 'Right stick, across', 0.5, 4, 0.1), row('curveY', 'Right stick, up and down', 0.5, 4, 0.1), row('curveWalk', 'Left stick, my speed', 0.5, 4, 0.1), row('dead', 'Right stick, dead zone', 0, 40, 1, ' %')],
  },
  { title: 'The map', boxes: [], rows: [row('mapFar', 'How high', 100, 6000, 50, ' m'), row('mapTilt', 'How steep', 35, 89, 1, '°')] },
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
// The planet and the gate's place on it, worked out once (globe.ts): its sky turned as the gate faces there.
faceTo(planet().place.facing);
const groundUnder = (x: number, z: number) => (Math.hypot(x, z) < MADE ? Math.max(planet().sea, heightAt(x, z)) : globeHeight(x, z));
/** As the sky has it: right, up, ahead. */
const ahead = ([x, y, z]: V3): V3 => [x, y, -z];
const degrees = (radians: number) => Math.round((radians * 180) / Math.PI);
const round360 = (d: number) => ((d % 360) + 360) % 360;
/** The box of figures is written this often, ms. */
const FIGURES = 100;
/** How wide the view is, degrees. */
const WIDE = saved({ wide: 35 }, kept);
/** The free camera's speed, m/s: the slowest and the fastest it is set to; near the ground (or a moon's) it goes no faster than this, higher up so much of its height a second: it never falls on it. */
const FLIES = [2, 100_000_000] as const;
const NEAR_GROUND = 5000;
const OF_HEIGHT = 1.3;
/** Light's own. */
const LIGHT = 299_792_458;
/** As far as it goes, m; as low as it goes far from the gate, where no land is made yet but its shape. */
const OUT = 2_000_000_000;
const LOW_AFAR = 400;
/** The sky is worked out again for where it has flown to, each time it has gone so far round the planet (radians), more the higher it is. */
const ANEW = 0.0025;
const told_ = (m: number) => (m < 10_000 ? `${Math.round(m).toLocaleString('en')} m` : `${Math.round(m / 1000).toLocaleString('en')} km`);
/** A notch of the wheel, m/s. */
const NOTCH = 0.35;

export function CameraTrial() {
  const stage = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const pin = useRef<HTMLDivElement>(null);
  const where = useRef<HTMLParagraphElement>(null);
  const figures = useRef<HTMLDListElement>(null);
  const [debug, setDebug] = useState(!asked.has('bare'));
  const [room, setRoom] = useState<{ w: number; h: number } | null>(null);
  const [settings, setSettings] = useState<RigSettings>(RIG_DEFAULTS);
  const [hour, setHour] = useState(number('hour', 10));
  const [weather, setWeather] = useState<WeatherKind>((asked.get('weather') as WeatherKind | null) ?? 'scattered');
  const [wide, setWide] = useState(number('wide', WIDE.wide));
  const [pace, setPace] = useState(60);
  const [animation, setAnimation] = useState<Animation>(ANIMATION);
  const paceNow = useRef(60);
  const [open, setOpen] = useState(!asked.has('bare'));
  const [error, setError] = useState('');
  const home = useRef(false);
  const [told, setTold] = useState('');
  const [sound, setSound] = useState(true);
  const dark = useRef<HTMLDivElement>(null);
  const [dialler, setDialler] = useState<Dialler | null>(null);
  const [gate, setGate] = useState<Dialler['gate'] | null>(null);
  useEffect(() => {
    const d = new Dialler('dhd', setGate, GATE.poo, GATE.address);
    audio.setGatePlace(soundWorld(ENV, SEED, false));
    setGate(d.gate);
    setDialler(d);
    // (?dial: it dials by itself.)
    if (asked.has('dial')) d.dial();
    return () => {
      d.dispose();
      audio.setGatePlace(null);
    };
  }, []);
  if (dialler) dialler.sound = sound;
  const moves = useGateMoves(true, null, gate && { gate, dialMode: 'dhd' });
  const motion = useGateMotion(moves);
  const keys = useMemo(() => KEYS.map((k) => dhdButton(k.glyph, gate, '')), [gate]);
  const gateNow = { moves, motion, keys, dome: domeOf(gate), phase: gate?.phase ?? 'idle', dialler };
  const time = useMemo(() => timeAt(ENV, hour, 0), [hour]);
  const sky = useMemo(() => skyAt(time, weather), [time, weather]);
  const globe = useMemo(() => globeAt(time, weather), [time, weather]);
  const latest = useRef({ settings, room, sky, wide, animation, gateNow, globe, time, weather });
  latest.current = { settings, room, sky, wide, animation, gateNow, globe, time, weather };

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
    try {
      r = new TrialRenderer(canvas.current!);
    } catch (e) {
      setError(String(e));
      return;
    }
    const controls = new Controls();
    const height = new CameraHand(canvas.current!, VIEWS.find((v) => v === asked.get('view')) as View | undefined);
    const [x0, z0] = [number('x', 1.6), number('z', 4.5)];
    const start = (x: number, z: number): Mover => standing({ x, y: groundAt(x, z) + 0.008, z: z + FROM }, Math.PI);
    let m = start(x0, z0);
    let w: Walker | null = null;
    let rig: Rig = rigAt({ x: x0, y: m.y, z: z0 }, (number('turn', 0) * Math.PI) / 180);
    let free: ReturnType<typeof eyeFor> | null = null;
    let flyer: Flyer | null = null;
    /** The sky where it has flown to. */
    let there: { up: V3; of: typeof sky; sky: typeof sky } | null = null;
    const fly = asked.has('fly') || asked.has('moon') ? { y: number('fly', 1000), pitch: (number('tilt', 20) * Math.PI) / 180 } : null;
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
    let last = 0;
    /** How fast the free camera may go now, m/s. */
    let flies = 0;
    /** What touched the event horizon; his way through it: since when (s), whether he is out again; what is said of him, and until when. */
    let ripples: Wave[] = [];
    let passes: { for: number; out: boolean; lost: boolean } | null = null;
    let said = { text: '', until: Infinity };
    let heard = 1;
    const say = (text: string, until = Infinity) => {
      if (said.text !== text) setTold(text);
      said = { text, until };
    };
    const stop = onBeat((now) => {
      const { settings: s, room: size, sky: home_, wide, animation, gateNow: g, globe, time, weather } = latest.current;
      let sky = home_;
      const { slow } = animation;
      if (!size || size.w < 2) return;
      const dt = last ? Math.min(0.05, (now - last) / 1000) : 1 / 60;
      last = now;
      if (home.current) {
        home.current = false;
        m = start(1.6, 4.5);
        w = null;
        rig = rigAt({ x: m.x, y: m.y, z: m.z - FROM });
      }
      const model = modelFor(WHO);
      const { wormhole } = g.moves;
      const shut = wormhole && !wormhole.ready ? [SHUT] : [];
      ground.blocks = [...BUILT, ...shut, ...r.near(m.x, m.z - FROM).map((t) => post(t.x, t.z, t.r))];
      // (Walking goes by the view, however it is turned.)
      let way: Input = passes ? STILL : controls.read();
      const ask = height.read(s);
      const placed = animation.place && !free;
      if (placed && !ask.keys) {
        if (ask.wheel) setAnimation((a) => ({ ...a, speed: Math.round(Math.min(FASTEST, Math.max(0, a.speed - ask.wheel * 0.1)) * 10) / 10 }));
      } else if (!free && ask.wheel) stride = wheeled(s, stride, -ask.wheel * NOTCH);
      const tilt = Math.hypot(way.x, way.z);
      const me = (placed && belt?.m) || m;
      // (The ground over a couple of metres the way he goes, not its every bump.)
      const [gx, gz] = [Math.sin(me.facing), Math.cos(me.facing)];
      const grade = placed ? 0 : (groundAt(m.x + gx * 1.5, m.z - FROM + gz * 1.5) - groundAt(m.x - gx, m.z - FROM - gz)) / 2.5;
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
        // (?moon=2: before the third of its moons, as near as four of its radii.)
        const moon = asked.has('moon') && !there ? latest.current.globe.moons[number('moon', 0)] : null;
        if (moon) {
          const far = Math.hypot(...moon.at);
          const at = moon.at.map((c) => c * (1 - (4 * moon.radius) / far)) as unknown as V3;
          const from = [at[0], at[1] + RADIUS, at[2]] as const;
          const up = from.map((c) => c / Math.hypot(...from)) as unknown as V3;
          const look = outOf(frameAt(up), moon.at.map((c, i) => (c - at[i]!) / (4 * moon.radius)) as unknown as V3);
          flyer = { up, y: Math.hypot(...from) - RADIUS, pitch: -Math.asin(look[1]), yaw: Math.atan2(-look[0], -look[2]) };
          free = { ...free, ...flatAt(up), y: flyer.y, yaw: flyer.yaw, pitch: flyer.pitch };
        }
      }
      // (Where there is land to stand on.)
      if (ask.here && free && Math.hypot(free.x, free.z) < MADE) {
        m = start(free.x, free.z);
        w = null;
        rig = rigAt({ x: m.x, y: m.y, z: m.z - FROM }, free.yaw, s);
      }
      if (!ask.free) free = null;
      const [sa, ca] = [Math.sin(rig.yaw), Math.cos(rig.yaw)];
      const input = free ? STILL : { ...way, x: way.x * ca + way.z * sa, z: way.z * ca - way.x * sa };
      const before = m.z;
      if (model) {
        w ??= walkerAt(m, ground, model, WHO);
        m = moved(driven(m, w), placed ? STILL : input, ground, dt * slow, 1, 'empty');
        w = walked(w, m, ground, dt * slow);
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
      // The gate: dialled at its DHD, stepped through, its vortex kept clear of.
      const atKeys = !free && !passes && atDhd(DHD_AT, { x: m.x, y: m.y - DHD_AT.y, z: m.z - FROM });
      const used = controls.used();
      const busy = g.phase !== 'idle';
      if (atKeys && used) {
        if (busy) g.dialler?.close();
        else g.dialler?.dial();
      }
      if (now > said.until) say('');
      if (said.until === Infinity) say(atKeys ? (busy ? 'E, or X: close the gate' : 'E, or X: dial the gate') : '');
      const ms = wormhole?.vortex?.clear ? serverNow() - wormhole.vortex.at : -1;
      if (ms > 0 && caught({ x: m.x, y: m.y, z: m.z - FROM }, CENTRE, ms, ownOf(wormhole!.vortex!.at, VORTEX_DEFAULTS))) {
        g.dialler?.say('death');
        say('The kawoosh caught you. Only your boots would be left.', now + 5000);
        m = start(1.6, 13);
        w = null;
        rig = rigAt({ x: m.x, y: m.y, z: m.z - FROM });
      }
      const touch = () => {
        const [x, y] = [m.x / HORIZON_RADIUS, (m.y + 1.1 - CENTRE) / HORIZON_RADIUS];
        ripples = [...ripples.filter((v) => now - v.at < WAVE_SECONDS * 1000), { x, y, at: now }].slice(-MAX_WAVES);
      };
      if (!passes && wormhole?.ready && Math.abs(m.x) < 2.4 && before > FROM && m.z < FROM + 0.12) {
        touch();
        g.dialler?.say('travelWormhole');
        passes = { for: 0, out: false, lost: false };
      }
      // Into its back: the end of him, as in the game.
      if (!passes && wormhole?.ready && Math.abs(m.x) < 2.4 && before <= FROM && m.z > FROM - 0.12 && m.vz > 0.05) {
        touch();
        g.dialler?.say('travelWormhole');
        say('You went into the event horizon from behind. Nobody comes back from that.', now + 5000);
        passes = { for: 0, out: false, lost: true };
      }
      if (passes) {
        passes.for += dt;
        // (Only this world is made in 3D: he comes back out of the same gate.)
        if (passes.lost && !passes.out && passes.for > THROUGH.in) {
          m = start(1.6, 13);
          w = null;
          rig = rigAt({ x: m.x, y: m.y, z: m.z - FROM });
          passes.out = true;
        }
        if (!passes.out && passes.for > THROUGH.in) {
          const x = Math.max(-1.4, Math.min(1.4, -m.x));
          m = standing({ x, y: groundAt(x, 2.4) + 0.008, z: FROM + 2.4 }, 0);
          w = null;
          rig = { ...rigAt({ x: m.x, y: m.y, z: m.z - FROM }), yaw: Math.PI, yawTo: Math.PI, far: 1.8 };
          touch();
          passes.out = true;
        }
        if (passes.for > THROUGH.in + THROUGH.out) passes = null;
      }
      if (dark.current) dark.current.style.opacity = String(!passes ? 0 : passes.out ? 1 - smooth(0, THROUGH.out, passes.for - THROUGH.in) : smooth(0, THROUGH.in, passes.for));
      // (As loud as it is far.)
      const loud = Math.min(1, 14 / Math.max(14, Math.hypot(m.x, m.z - FROM)));
      if (g.dialler && Math.abs(loud - heard) > 0.02 * heard) g.dialler.hear((heard = loud));
      const doing_: GateNow = { ...motionAt(g.motion, now), lit: g.moves.lit, lockLit: g.moves.lockLit, passage: wormhole?.passage ?? null, vortex: wormhole?.vortex ?? null, ripples, ms: serverNow(), horizon: HORIZON_DEFAULTS, look: VORTEX_DEFAULTS, dhd: { keys: g.keys, dome: g.dome }, exposure: 0.2 + 0.8 * sky.look.night };
      const who = { x: m.x, y: m.y, z: m.z - FROM };
      const speed = Math.hypot(m.vx, m.vz);
      rig = rigged(rig, s, { ...who, vx: m.vx, vz: m.vz, facing: Math.hypot(m.goX, m.goZ) > 0.05 ? Math.atan2(m.goX, m.goZ) : m.facing, sprints: dashes && speed > 4, crouches: m.crouched }, free ? { ...ask, way: 0, turn: 0, drag: { x: 0, y: 0 } } : ask, wormhole ? pastDisc(who.z) : heightAt, dt);
      if (free) {
        // The free camera: it goes where it looks, the wheel its speed, sprinting five times as fast.
        if (ask.wheel) {
          paceNow.current = Math.min(FLIES[1], Math.max(FLIES[0], paceNow.current * (paceNow.current > 2000 ? 1.35 : 1.18) ** -ask.wheel));
          setPace(Math.round(paceNow.current));
        }
        const yaw = free.yaw + ((ask.turn * s.turn * Math.PI) / 180) * dt - ask.drag.x * 0.004 * s.mouse;
        const pitch = Math.min(LOOKS, Math.max(-LOOKS, free.pitch + (ask.drag.y * 0.004 * s.mouse - ask.way * 1.4 * dt) * (s.invert ? -1 : 1)));
        // (Round the planet, or straight out into space.)
        const from = flyer!.up.map((c, i) => c * (RADIUS + flyer!.y) - (i === 1 ? RADIUS : 0)) as unknown as V3;
        const near = Math.min(free.y - groundUnder(free.x, free.z), ...globe.moons.map((m) => Math.hypot(...m.at.map((c, i) => c - from[i]!)) - m.radius));
        const top = Math.min(LIGHT, Math.max(NEAR_GROUND, OF_HEIGHT * near));
        flies = Math.min(top, paceNow.current * (way.pace === 'sprint' ? 5 : way.pace === 'walk' ? 0.3 : 1));
        const go = flies * dt;
        const rise = (way.jump ? 1 : 0) - (way.crouch ? 1 : 0) + way.z * Math.sin(pitch);
        flyer = flown({ ...flyer!, yaw, pitch }, [(way.x * Math.cos(yaw) + way.z * Math.cos(pitch) * Math.sin(yaw)) * go, rise * go, (way.z * Math.cos(pitch) * Math.cos(yaw) - way.x * Math.sin(yaw)) * go]);
        const { x, z } = flatAt(flyer.up);
        const least = groundUnder(x, z) + 1.2 + LOW_AFAR * smooth(0.6 * MADE, MADE, Math.hypot(x, z));
        flyer.y = Math.max(least, Math.min(OUT, flyer.y));
        free = { x, z, yaw: flyer.yaw, pitch: flyer.pitch, level: 0.5, y: flyer.y };
      }
      // Elsewhere on the planet it is another hour: the sun is higher there, or it is night.
      if (free && flyer && Math.hypot(free.x, free.z) > 5000) {
        if (there?.of !== home_ || (flyer.y < 300_000 && Math.hypot(...there.up.map((c, i) => c - flyer!.up[i]!)) > ANEW * Math.max(1, (flyer.y - groundUnder(free.x, free.z)) / 5000))) there = { up: flyer.up, of: home_, sky: skyAt(time, weather, { up: flyer.up, was: home_ }) };
        sky = { ...there.sky, sun: ahead(outOf(frameAt(flyer.up), globe.sun)) };
      }
      const eye = free ?? eyeFor(rig, s, heightAt, ask.back);
      const inside = !free && rig.far < 0.6 && rig.map < 0.02;
      const round = free ? { x: free.x, y: groundUnder(free.x, free.z), z: free.z } : who;
      const high = free ? free.y - round.y : 0;
      const focal = Math.min(size.h, size.w * 0.95) / 2 / Math.tan(((wide + (free ? 0 : widened(rig, s))) * Math.PI) / 360);
      r.draw({
        // (Away from the gate's country the land and its air are the planet's own even near the ground.)
        aloft: free && flyer ? { up: flyer.up, y: free.y, high, space: Math.max(spaceAt(high), 1 - homeAt(Math.hypot(round.x, round.z))), globe } : null,
        width: size.w,
        height: size.h,
        dpr: Math.min(2, window.devicePixelRatio || 1),
        eye,
        focal,
        who: free ? { x: free.x, y: -9999, z: free.z } : who,
        round,
        up: free ? 1 : 0.35,
        close: !free && rig.far < 3.4 && rig.map < 0.02,
        eyes: inside,
        map: free ? 0.5 : rig.map,
        model,
        skin: (belt?.w ?? w)?.skin ?? null,
        from: belt ? belt.m.z - who.z : FROM,
        aside: belt ? belt.m.x - who.x : 0,
        light: sky.light,
        clouds: sky.shade,
        wind: sky.wind,
        sky,
        gate: doing_,
        now,
        colors: COLORS,
      });
      if (pin.current) pin.current.style.opacity = String(free ? 0 : smooth(0.3, 0.8, rig.map));
      if (where.current) where.current.textContent = `${told_(Math.hypot(round.x, round.z))} from the gate, ${free ? `flying at ${told_(flies)}/s, ${told_(high)} up` : ask.view === 'eyes' ? 'first person' : `the ${ask.view} view`}${free ? '' : `, going ${speed.toFixed(1)} m/s (the keys: ${speedFor(s, 1, stride).toFixed(1)})`}`;
      const real = { m, w };
      beats = [...beats.filter((t) => t > now - 1000), now];
      if (figures.current && now - told.at >= FIGURES) {
        const gone = (now - told.at) / 1000;
        // (On the spot, what he does there.)
        const { m, w } = belt ?? real;
        const speed = Math.hypot(m.vx, m.vz);
        const [fx, fz] = [Math.sin(m.facing) / 2, Math.cos(m.facing) / 2];
        const n = (v: number, d = 1) => (Math.abs(v) < 0.5 * 10 ** -d ? 0 : v).toFixed(d);
        const rows: [string, string][] = [
          ['Doing', doing(m, w, dashes)],
          ['Speed', `${n(speed, 2)} m/s, ${n(speed * 3.6)} km/h`],
          ['Asked for', `${n(Math.hypot(m.goX, m.goZ), 2)} m/s`],
          ['Legs', w?.recorded ? `${n(Math.hypot(w.recorded.goes.x, w.recorded.goes.z) * w.model.size, 2)} m/s, played × ${n(w.recorded.rate, 2)}` : 'not recorded'],
          ['Speeding up', `${n((speed - Math.hypot(told.vx, told.vz)) / gone)} m/s²`],
          ['Up and down', `${n(m.grounded ? 0 : m.vy)} m/s`],
          ['Keys, stick', `${n(speedFor(s, 1, stride), 2)} m/s, ${Math.round(Math.min(1, tilt) * 100)} %`],
          ['Heading', `${round360(180 - degrees(m.facing))}°`],
          ['Slope', `${degrees(Math.atan(heightAt(who.x + fx, who.z + fz) - heightAt(who.x - fx, who.z - fz)))}°`],
          ['Place', `${n(who.x)}, ${n(who.z)}, ${n(who.y)} m high`],
          ['From the gate', free ? told_(Math.hypot(round.x, round.z)) : `${n(Math.hypot(who.x, who.z))} m`],
          ...(free ? ([['Height', told_(high)], ['Flying at', `${told_(flies)}/s`]] as [string, string][]) : []),
          ['Camera', free ? 'flying' : `${ask.view === 'eyes' ? 'first person' : ask.view}, ${n(rig.far)} m back, shoulder ${n(rig.side[0], 2)} m, drift ${n(rig.slack[0], 2)} m`],
          ['Looking', `${round360(-degrees(eye.yaw))}°, ${degrees(eye.pitch)}° down`],
          ['Frames', `${beats.length} a second, the longest ${Math.round(beats.reduce((most, t, i) => Math.max(most, i ? t - beats[i - 1]! : 0), 0))} ms`],
        ];
        figures.current.replaceChildren(...rows.flatMap(([name, value]) => ([['dt', name], ['dd', value]] as const).map(([tag, text]) => Object.assign(document.createElement(tag), { textContent: text }))));
        told = { at: now, vx: m.vx, vz: m.vz };
      }
    }, 'camera trial');
    return () => {
      stop();
      Object.assign(JOGS, { from: 2.1, above: false });
      MOVES.sprint = MOVES_DEFAULTS.sprint;
      controls.dispose();
      height.dispose();
      r.dispose();
    };
  }, []);

  return (
    <div className="camera-trial">
      <div className="camera-trial-stage" ref={stage}>
        <canvas ref={canvas} aria-label="The land" />
        <div className="camera-trial-pin" ref={pin} aria-hidden="true" />
        <div className="camera-trial-dark" ref={dark} aria-hidden="true" />
        <p className="camera-trial-told" role="status">
          {told}
        </p>
        {debug && <dl className="camera-trial-figures" ref={figures} />}
        {error && <p className="camera-trial-error">{error}</p>}
      </div>
      <form className={open ? 'camera-trial-panel' : 'camera-trial-panel shut'} onSubmit={(e) => e.preventDefault()}>
        <button type="button" onClick={() => setOpen(!open)} aria-expanded={open}>
          {open ? 'Hide' : 'Settings'}
        </button>
        {open && (
          <>
            <h1>Play in 3D</h1>
            <Section id="camera:How to play" title="How to play" className="camera-trial-group" closed>
            <p>ZQSD (WASD) or a controller to run, Shift to sprint, Left Alt to walk, Space to jump. The wheel sets how fast the keys make you go.</p>
            <p>Click the view to look round with the mouse; Esc gives it back. Or the right stick, or the arrows. V (the View button): near, middle, far, then first person. The middle button (the right stick pressed), held: look back. M (Menu): the map.</p>
            <p>G, or Y: fly. It goes where you look; the wheel sets its speed, Shift is five times as fast, Space and C go up and down. Enter puts you there, near the gate’s country.</p>
            <p>Fly up and out into space: the planet is as big as it really is, its moons too. The higher you are, the faster you may go; coming back down, you slow by yourself.</p>
            <p>At the DHD, E (or X) dials the gate, and closes it. Stay out of the kawoosh’s way; once it is calm, walk in: you come back out of the same gate.</p>
            </Section>
            <button type="button" onClick={() => (gate?.phase === 'idle' ? dialler?.dial() : dialler?.close())}>
              {gate?.phase === 'idle' ? 'Dial the gate' : 'Close the gate'}
            </button>
            <label>
              <input type="checkbox" checked={sound} onChange={(e) => setSound(e.target.checked)} /> The gate’s sounds
            </label>
            {GROUPS.map((g) => (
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
              </Section>
            ))}
            <AnimationSliders value={animation} onChange={setAnimation} />
            <label>
              <span>
                Hour <output>{`${Math.floor(hour)}:${String(Math.round((hour % 1) * 60)).padStart(2, '0')}`}</output>
              </span>
              <input type="range" className="ui-range" min={0} max={23.75} step={0.25} value={hour} style={rangeFill(hour, 0, 23.75)} onChange={(e) => setHour(e.target.valueAsNumber)} />
            </label>
            <label>
              <span>
                How wide the view is <output>{`${wide}°`}</output>
              </span>
              <input type="range" className="ui-range" min={35} max={95} step={1} value={wide} style={rangeFill(wide, 35, 95)} onChange={(e) => setWide(e.target.valueAsNumber)} />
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
            <select aria-label="Weather" value={weather} onChange={(e) => setWeather(e.target.value as WeatherKind)}>
              {WEATHERS.map(([kind, label]) => (
                <option key={kind} value={kind}>
                  {label}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() => {
                home.current = true;
              }}
            >
              Back to the gate
            </button>
            <SaveDefaults
              editors={() => ({ camera: { ...settings, wide }, style: toSave(animation) })}
              onSaved={() => {
                Object.assign(RIG_DEFAULTS, settings);
                WIDE.wide = wide;
                nowSaved(animation);
              }}
            />
            <button type="button" onClick={() => {
                setSettings(RIG_DEFAULTS);
                setWide(WIDE.wide);
                setAnimation(ANIMATION);
              }}>
              Settings as they were
            </button>
            <button type="button" onClick={() => void navigator.clipboard.writeText(JSON.stringify({ ...Object.fromEntries(Object.entries(settings).filter(([k, v]) => v !== RIG_DEFAULTS[k as keyof RigSettings])), ...changed(animation), wide }))}>
              Copy my settings
            </button>
            <label>
              <input type="checkbox" checked={debug} onChange={(e) => setDebug(e.target.checked)} /> Debug info
            </label>
            <p ref={where} />
          </>
        )}
      </form>
    </div>
  );
}
