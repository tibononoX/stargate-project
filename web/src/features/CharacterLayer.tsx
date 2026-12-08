// The experimental character in the scene (Settings > Experimental, docs/CHARACTER_PLAN.md): a layer of the scene's one
// canvas (WebGL2 only), over what stands in front of the gate. On each beat of the game clock (lib/frameClock.ts) it
// reads the player's keys or controller, moves him, and draws him if he moved. He walks into an open gate, and out of
// the one he comes to (lib/character/crossing.ts). In the game the players on the planet who have theirs on see him, and
// he them (lib/character/others.ts, features/OtherCharacters.tsx); he is kept nowhere. The sun casts their shadows in a
// layer under them all (lib/character/glShadow.ts); the gate's lights fall on them (lib/gateShine.ts); the near rain,
// snow and fog are drawn over them (features/PlanetScene.tsx).
import type { Biome, CharacterState, Figure, Pace } from '@stargate/shared';
import { useEffect, useMemo, useRef, type RefObject } from 'react';
import { driven, walkerAt, walked, type Scene, type Walker } from '../lib/character/anim/body.ts';
import { sayCue } from '../lib/character/cues.ts';
import { bodyLeft, forgetBoots, leaveBoots } from '../lib/character/boots.ts';
import { Controls } from '../lib/character/controls.ts';
import { comingOut, entryOf, intoItsBack, onDisc, stillHeld, wayOf, type CharacterGate, type Crossed, type Entry } from '../lib/character/crossing.ts';
import { PersonRenderer } from '../lib/character/glPerson.ts';
import { modelFor } from '../lib/character/models.ts';
import { gripKind, surfaceKind, type Under } from '../lib/character/surfaces.ts';
import { ShadowRenderer, type Side } from '../lib/character/glShadow.ts';
import { OPENING, RING_FRONT, THROUGH, groundOf, isBehind, seen, standAt, surfaceAt, type Footing, type Ground, type Props } from '../lib/character/ground.ts';
import { CLOCK, STILL, moved, settled, standing, type Input, type Mover } from '../lib/character/moves.ts';
import { stateOf, worthSaying } from '../lib/character/others.ts';
import type { DhdKey } from '../lib/dhd/layout.ts';
import type { NearDhd } from '../lib/dhd/link.ts';
import { atDhd, dhdBlock, dhdCover } from '../lib/dhd/place.ts';
import { touchHorizon } from '../lib/eventHorizon.ts';
import { serverNow, useStore } from '../lib/store.ts';
import { WHEN, caught, inSea, ownOf, type Vortex } from '../lib/vortex.ts';
import { centreOf } from '../lib/gateShine.ts';
import { shineOn, type Shine } from '../lib/gateShine.ts';
import { cast, characterLight, lightKey, sunlightOf, uncast, type Casters, type CharacterAir, type CharacterSun } from '../lib/character/light.ts';
import type { GateBox } from '../lib/mount.ts';
import { realmOf } from '../lib/realms.ts';
import { SEA_REACH } from '../lib/sea.ts';
import { groundEdge } from '../lib/terrain.ts';
import type { Traced } from '../lib/character/effects.ts';
import { BootsLeft } from './BootsLeft.tsx';
import { CharacterTraces } from './CharacterTraces.tsx';
import { OtherCharacters } from './OtherCharacters.tsx';
import { useGlCanvas } from './useGlCanvas.ts';

/** A beat counts for no more than this, s (on a slow page he goes slower); after longer than `AWAY` (the page was hidden), he has stood still meanwhile. */
const LONGEST = 0.1;
const AWAY = 1;
/** As he stands, he is drawn again this often, for his breath, ms. */
const BREATH = 90;
/** Where he stands to begin with: by the foot of the steps, aside from the gate (across from the DHD), turned a little towards it; on Earth clear of what holds it. */
const START = { x: 2.6, z: 4.4, facing: -0.35 };
const SGC_START = { x: -2.75, z: 6, facing: 0.45 };
/** His feet stay this far under the horizon, px. */
const SKYLINE = 12;
/** Out of the gate he walks this far by himself, m. */
const OUT = 0.95;
/** Lost (he went in the wrong way, or the iris was shut at the other end): another stands there after a while; no answer at all: he comes back out. ms. */
const LOST = 1800;
const NO_ANSWER = 6000;
/** Where he touches the event horizon, over his feet, m: his chest; from there on he is in it (he can't turn back), m past its plane. */
const CHEST_UP = 1.25;
const IN = -0.05;

/** On his way through a gate: past the event horizon, what became of him once it is known (`caught`: the vortex has him, since when); then walking out of one. */
type Trip = { kind: 'gone'; at: number; crossed: Crossed | null; behind: boolean; caught?: number } | { kind: 'out'; pace: Pace };

/** The world he was last on, in this page: he comes to another through its gate, as he went into the last one. */
let lastWorld: number | null = null;
let lastEntry: Entry | null = null;

/** The weather where he stands: the wind (m/s, the way it blows), the warmth, what beats on him, 0 to 1; the ground now (none in the gate room), whether water stands there at a place of the screen, px. */
export type Around = Pick<Scene, 'wind' | 'celsius' | 'beaten'> & { under: Under | null; pooled?: ((x: number, y: number) => boolean) | null; /** What they throw up and leave is this colour here (none: nothing is). */ traced: Traced | null };
const INDOORS: Around = { wind: { x: 0, z: 0 }, celsius: 18, beaten: 0, under: null, traced: null };

let cues = 0;
/** What someone did since the last beat, told to whoever plays it or draws its traces. */
export function tellCues(w: Walker, m: Mover, g: Ground, around: Around, who: string, figure: Figure) {
  for (const { at, ...d } of w.did) {
    const [x, y, z] = at;
    const spot = seen(g.eye, { x, y: g.earth(x, z), z });
    const on = d.kind === 'grab' || d.kind === 'release' || d.kind === 'bump' ? { kind: gripKind(g), wet: around.under?.wet ?? 0 } : surfaceKind(g, { x, y: d.kind === 'step' || d.kind === 'push' || d.kind === 'scuff' ? y : m.y, z }, around.under, around.pooled?.(spot.x, spot.y) ?? false);
    sayCue({ ...d, who, figure, x, y, z, behind: isBehind(m), surface: on.kind, wet: on.wet, vx: m.vx, vz: m.vz, n: ++cues });
  }
}
/** What he looks at: an open gate, or whoever is near. */
export function lookFor(through: CharacterGate, m: Mover, casters: Casters, who: string): Scene['look'] {
  if ((through.filled || through.bursts) && !isBehind(m) && m.z > 1) return [0, 3.2, 0];
  let best: Scene['look'] = null;
  let near = 3.4;
  for (const [id, c] of casters.all) {
    const far = Math.hypot(c.at.x - m.x, c.at.z - m.z);
    if (id === who || far > near) continue;
    near = far;
    best = [c.at.x, c.at.y + 1.62 * c.model.size, c.at.z];
  }
  return best;
}

export function CharacterLayer({
  world,
  gate,
  footing,
  view,
  edge,
  land,
  props = null,
  through,
  vortex = null,
  undersea = false,
  gravity = 1,
  light,
  air,
  sun,
  shine,
  flicker,
  around = INDOORS,
  dhd,
  onLost,
}: {
  /** Which world it is (its seed): he comes out of the gate on a new one. */
  world: number;
  gate: GateBox;
  footing: Footing;
  view: { width: number; height: number };
  /** The near ground's far edge, px (lib/mount.ts PuddleSite); the scene whose land lies behind it, up to its horizon (px). None on Earth's floor. */
  edge?: readonly (readonly [number, number])[];
  land?: { seed: number; width: number; height: number; biome: Biome; horizon: number };
  /** What else stands there. */
  props?: Props | null;
  /** The gate, for him to walk through. */
  through: CharacterGate;
  /** The vortex of the gate's opening, which kills whom it catches; under the sea it comes less far. */
  vortex?: Vortex | null;
  undersea?: boolean;
  /** The planet's, in Earth's. */
  gravity?: number;
  light: { r: number; g: number; b: number } | null;
  air: CharacterAir | null;
  sun: CharacterSun | null;
  /** The gate's own lights, and how bright the event horizon is now, 0 to 1 (read at each beat). */
  shine: Shine | null;
  flicker: RefObject<number>;
  around?: Around;
  /** The DHD there, to bump into, to be hidden by and to use. */
  dhd?: NearDhd & { keys: readonly DhdKey[] };
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const { seed, width = 0, height = 0, biome, horizon = 0 } = land ?? {};
  const ground = useMemo(() => {
    // (On a beach he keeps out of the waves: lib/sea.ts.)
    const wet = biome === 'beach' ? SEA_REACH * Math.min(1, view.width / 638) : 0;
    // (Behind the gate he walks on the land up to the horizon; but not on a sea, nor through a cave's walls.)
    const ends = biome === 'beach' || (biome && realmOf({ biome })) ? Infinity : horizon + SKYLINE;
    const behind = seed === undefined ? undefined : groundEdge(seed, view.width, biome, height).map((p): [number, number] => [(p.x / 100) * width, Math.min(ends, (p.y / 100) * height + wet)]);
    return groundOf({ gate, footing, view, ...(edge ? { edge } : {}), ...(behind ? { land: behind } : {}), ...(dhd ? { stands: { block: dhdBlock(dhd.place), cover: dhdCover(dhd.place, dhd.keys) } } : {}), props });
  }, [gate, footing, view, edge, seed, width, height, biome, horizon, dhd?.place, dhd?.keys, props]);
  // Who the player picked.
  const figure = useStore((s) => s.settings.figure);
  const burst = useRef(-Infinity);
  const latest = useRef({ ground, through, vortex, undersea, gravity, light, air, sun, shine, flicker, world, figure, around, burst, traced: around.traced, dhd });
  latest.current = { ground, through, vortex, undersea, gravity, light, air, sun, shine, flicker, world, figure, around, burst, traced: around.traced, dhd };
  // At the DHD, within reach of it: the page is told as that changes.
  const near = useRef(false);
  useEffect(() => () => (near.current ? latest.current.dhd?.onNear?.(false) : undefined), []);
  // The gate flares and bursts open: those before it start.
  useEffect(() => {
    const ms = vortex?.clear ? serverNow() - vortex.at : Infinity;
    if (ms < WHEN.burst) burst.current = performance.now() + WHEN.flare - ms;
  }, [vortex]);
  const casters = useRef<Casters>({ all: new Map(), moved: 0 });
  const controls = useRef<Controls | null>(null);
  // What the others were last told of him, when, and as whom.
  const said = useRef<{ state: CharacterState; at: number; as: string } | null>(null);
  const him = useRef<{ m: Mover; w: Walker; ground: Ground; world: number; trip: Trip | null; held: Input | null; last: number; by: PersonRenderer; drawn: number; key: string } | null>(null);
  useEffect(() => {
    const c = new Controls();
    controls.current = c;
    // The page is hidden, so nothing moves him on: the others are told he stands where he is.
    const hidden = () => {
      const h = him.current;
      const { shared } = latest.current.through;
      if (!document.hidden || !h || !shared || !said.current || h.trip?.kind === 'gone') return;
      const state = stateOf({ ...h.m, vx: 0, vz: 0 }, STILL, h.ground, latest.current.figure);
      shared.say(state);
      said.current = { state, at: performance.now(), as: shared.as };
    };
    document.addEventListener('visibilitychange', hidden);
    return () => {
      document.removeEventListener('visibilitychange', hidden);
      controls.current = null;
      c.dispose();
      if (said.current) latest.current.through.shared?.say(null);
      said.current = null;
    };
  }, []);

  useGlCanvas(
    holder,
    PersonRenderer.create,
    (r, now) => {
      const l = latest.current;
      const g = l.ground;
      const model = modelFor(l.figure);
      if (!model) return;
      const asked = controls.current?.read() ?? STILL;
      /** Him standing where he begins, or coming out of the gate, on his way already. */
      const begin = (out: boolean) => {
        const start = g.footing === 'sgc' ? SGC_START : START;
        const m = out ? comingOut(lastEntry, g) : standing(standAt(g, start.x, start.z), start.facing);
        const pace = lastEntry?.pace ?? 'walk';
        lastEntry = null;
        return { m, w: walkerAt(m, g, model, l.figure, 7), ground: g, world: l.world, trip: out ? ({ kind: 'out', pace } as const) : null, held: out ? asked : null, last: now, by: r, drawn: -Infinity, key: '' };
      };
      let h = him.current;
      if (!h || h.world !== l.world) {
        // On another world than the last: through its gate, if it is open.
        h = begin(lastWorld !== null && lastWorld !== l.world && l.through.open);
        lastWorld = l.world;
        if (!l.through.shared) forgetBoots();
      } else if (h.trip?.kind === 'gone') {
        const { at, crossed } = h.trip;
        const lost = crossed === 'lost';
        if (lost ? now - at > LOST : crossed === 'back' || now - at > NO_ANSWER) {
          // (The wormhole let him back out of the same gate: where he went in.)
          if (lastEntry && l.through.shared) lastEntry = { ...lastEntry, x: -lastEntry.x, vx: -lastEntry.vx };
          h = begin(!lost && !h.trip.behind && l.through.open);
        }
      } else if (h.ground !== g) {
        // The screen or the ground changed: he stays if he still can.
        const m = settled(h.m, g);
        h = { ...h, m, w: m === h.m ? h.w : walkerAt(m, g, model, l.figure, 7), ground: g, drawn: -Infinity };
      }
      if (h.w.model !== model) h = { ...h, w: walkerAt(h.m, g, model, l.figure, 7), drawn: -Infinity };
      let { trip, held } = h;
      if (trip?.kind === 'gone') {
        // (He dissolves in the vortex, as it rolls over him.)
        const left = trip.caught === undefined || h.by !== r ? 0 : bodyLeft(now - trip.caught);
        if (left > 0) r.fade(left);
        else {
          r.hide();
          uncast(casters.current, ME);
        }
        him.current = { ...h, by: r, last: now };
        return;
      }
      held = stillHeld(held, asked);
      const mine = held ? STILL : asked;
      if (trip && (h.m.z >= OUT || !l.through.open || (h.m.z > RING_FRONT && (mine.x !== 0 || mine.z !== 0)))) trip = null;
      // Out of the gate by himself; into it too, once he is halfway.
      const input = trip ? { ...STILL, z: 1, pace: trip.pace } : l.through.open && h.m.z < IN && !isBehind(h.m) ? { ...mine, x: 0, z: -1 } : mine;
      const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      const gone = Math.max(0, (now - h.last) / 1000);
      // (Nor does he go on before he can be drawn: the scene's programs are still compiling.)
      const dt = CLOCK.speed * (gone > AWAY || (trip && h.drawn === -Infinity && h.m.z === THROUGH) ? 0 : Math.min(gone, LONGEST));
      const was = h.m;
      const m = dt > 0 ? moved(driven(h.m, h.w), input, g, dt, l.gravity, wayOf(l.through)) : h.m;
      const w = dt > 0 ? walked(h.w, m, g, dt, still, { ...l.around, burst: (now - l.burst.current) / 1000, look: lookFor(l.through, m, casters.current, ME) }) : h.w;
      if (dt > 0) tellCues(w, m, g, l.around, '', l.figure);
      const there = !!l.dhd && !trip && atDhd(l.dhd.place, m);
      if (there !== near.current) l.dhd?.onNear?.(there);
      near.current = there;
      if (controls.current?.used() && there) l.dhd?.onUse?.();
      if (l.through.filled && Math.abs(m.x) <= OPENING + 0.01 && !isBehind(m)) {
        const at = onDisc(m.x, m.y - surfaceAt(g, m.x, 0) + CHEST_UP);
        if (was.z > 0.1 !== m.z > 0.1) {
          touchHorizon(at.x, at.y);
          if (trip) l.through.shared?.touch('out', at);
        }
        if (!trip && l.through.open && was.z >= IN && m.z < IN) l.through.shared?.touch('in', at);
      }
      // Through it; or into its back, the end of him.
      const behind = !trip && l.through.deadly && intoItsBack(m, input);
      // The vortex has him: nothing is left of him but his boots, where he stood (in the game, the server tells everyone there).
      if (l.vortex?.clear && caught(m, centreOf(g.footing), serverNow() - l.vortex.at, inSea(ownOf(l.vortex.at), l.undersea))) {
        const left: Trip = { kind: 'gone', at: now, crossed: null, behind: true, caught: now };
        lastEntry = null;
        const stood = stateOf({ ...m, vx: 0, vz: 0 }, STILL, g, l.figure);
        if (l.through.shared) l.through.shared.say(stood);
        else leaveBoots([{ id: Math.round(now), by: ME, x: stood.x, z: stood.z, facing: stood.facing, figure: l.figure, since: serverNow() }]);
        void l.through.enter('vortex').then((crossed) => Object.assign(left, { crossed, at: performance.now() }));
        l.through.shared?.say(null);
        said.current = null;
        him.current = { ...h, m, w, trip: left, held, last: now, by: r };
        return;
      }
      if (behind || (!trip && l.through.open && m.z <= THROUGH && !isBehind(m))) {
        const left: Trip = { kind: 'gone', at: now, crossed: null, behind };
        lastEntry = behind ? null : entryOf(m, was, g, input.pace);
        const place = onDisc(m.x, m.y - surfaceAt(g, m.x, 0) + CHEST_UP);
        if (behind) touchHorizon(place.x, place.y);
        void l.through.enter(behind ? place : undefined).then((crossed) => Object.assign(left, { crossed, at: performance.now() }));
        r.hide();
        him.current = { ...h, m, w, trip: left, held, last: now, by: r };
        return;
      }
      if (l.through.shared) {
        const { as, say } = l.through.shared;
        const last = said.current?.as === as ? said.current : null;
        const state = stateOf(m, input, g, l.figure);
        if (worthSaying(last?.state ?? null, state, last ? now - last.at : 0)) {
          say(state);
          said.current = { state, at: now, as };
        }
      }
      // Drawn as he moves; as he stands, now and then, for his breath; when his light changes.
      const busy = m.x !== was.x || m.y !== was.y || m.z !== was.z || m.facing !== was.facing || !w.atRest;
      const lit = characterLight(l.light, l.air, l.sun, g.eye.distance - m.z, shineOn(l.shine, m, l.flicker.current, serverNow()));
      const key = lightKey(lit, l.through.filled);
      // (A new canvas, its context lost and made again: drawn on it at once.)
      let drawn = h.by === r ? h.drawn : -Infinity;
      if (busy || key !== h.key || drawn === -Infinity || (!still && now - drawn >= BREATH)) {
        r.fade(1);
        const done = r.draw({ model, skin: w.skin, ground: { x: m.x, y: g.earth(m.x, m.z), z: m.z }, eye: g.eye, view: g.view, dpr: window.devicePixelRatio || 1, cover: g.cover, light: lit, filled: l.through.filled });
        drawn = done ? now : -Infinity;
        cast(casters.current, ME, { model, skin: w.skin, at: m, facing: m.facing });
      }
      him.current = { m, w, ground: g, world: l.world, trip, held, last: now, by: r, drawn, key };
    },
    'character',
    onLost,
  );
  return (
    <>
      {sun && <Shadows side="behind" casters={casters} here={latest} {...(onLost ? { onLost } : {})} />}
      {sun && <Shadows side="front" casters={casters} here={latest} {...(onLost ? { onLost } : {})} />}
      {around.traced && <CharacterTraces here={latest} casters={casters} {...(onLost ? { onLost } : {})} />}
      <div ref={holder} className="scene-layer scene-character" aria-hidden="true" />
      <BootsLeft here={latest} casters={casters} {...(onLost ? { onLost } : {})} />
      {through.shared && <OtherCharacters here={latest} casters={casters} {...(onLost ? { onLost } : {})} />}
    </>
  );
}

const ME = 'me';
/** Everyone's shadow under the sun, in front of the gate or behind it: drawn once they have moved, or the sun has. */
function Shadows({ side, casters, here, onLost }: { side: Side; casters: RefObject<Casters>; here: RefObject<{ ground: Ground; through: CharacterGate; light: { r: number; g: number; b: number } | null; sun: CharacterSun | null }>; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const drawn = useRef<{ by: ShadowRenderer; key: string; ground: Ground } | null>(null);
  useGlCanvas(
    holder,
    (target) => ShadowRenderer.create(target, side),
    (r) => {
      const l = here.current;
      const sun = sunlightOf(l.sun, l.light);
      const key = sun ? [casters.current.moved, l.through.filled, ...[...sun.from, sun.strength, ...sun.color].map((v) => v.toFixed(3))].join() : '';
      if (drawn.current?.by === r && drawn.current.key === key && drawn.current.ground === l.ground) return;
      const all = [...casters.current.all.values()];
      const done = sun && all.length > 0 ? r.draw(all, l.ground, sun, window.devicePixelRatio || 1, l.through.filled) : (r.hide(), true);
      drawn.current = done ? { by: r, key, ground: l.ground } : null;
    },
    'character shadows',
    onLost,
    { last: true },
  );
  return <div ref={holder} className="scene-layer scene-character" data-gl-z={side === 'front' ? undefined : 0.9} aria-hidden="true" />;
}
