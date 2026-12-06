// The experimental character in the scene (Settings > Experimental, docs/CHARACTER_PLAN.md): a layer of the scene's one
// canvas (WebGL2 only), over what stands in front of the gate. On each beat of the game clock (lib/frameClock.ts) it
// reads the player's keys or controller, moves him, and draws him if he moved. He walks into an open gate, and out of
// the one he comes to (lib/character/crossing.ts). In the game the players on the planet who have theirs on see him, and
// he them (lib/character/others.ts, features/OtherCharacters.tsx); he is kept nowhere.
import type { Biome, CharacterState } from '@stargate/shared';
import { useEffect, useMemo, useRef } from 'react';
import { walkerAt, walked, type Walker } from '../lib/character/body.ts';
import { Controls } from '../lib/character/controls.ts';
import { onDisc, stillHeld, type CharacterGate, type Crossed } from '../lib/character/crossing.ts';
import { CharacterRenderer, type CharacterLight } from '../lib/character/glCharacter.ts';
import { RING_FRONT, THROUGH, groundOf, standAt, surfaceAt, type Footing, type Ground } from '../lib/character/ground.ts';
import { STILL, WALK, moved, settled, standing, type Input, type Mover } from '../lib/character/moves.ts';
import { stateOf, worthSaying } from '../lib/character/others.ts';
import { touchHorizon } from '../lib/eventHorizon.ts';
import { useStore } from '../lib/store.ts';
import { gateShade, type Veil } from '../lib/gateLight.ts';
import type { GateBox } from '../lib/mount.ts';
import { SEA_REACH } from '../lib/sea.ts';
import { groundEdge } from '../lib/terrain.ts';
import { OtherCharacters } from './OtherCharacters.tsx';
import { useGlCanvas } from './useGlCanvas.ts';

/** A beat counts for no more than this, s (on a slow page he goes slower); after longer than `AWAY` (the page was hidden), he has stood still meanwhile. */
const LONGEST = 0.1;
const AWAY = 1;
/** As he stands, he is drawn again this often, for his breath, ms. */
const BREATH = 90;
/** Where he stands to begin with: by the foot of the steps, aside from the gate, turned a little towards it; on Earth clear of what holds it. */
const START = { x: -2.6, z: 4.4, facing: 0.35 };
const SGC_START = { x: -2.75, z: 6, facing: 0.45 };
/** Out of the gate he walks this far by himself, m. */
const OUT = 0.95;
/** Lost (he went in the wrong way, or the iris was shut at the other end): another stands there after a while; no answer at all: he comes back out. ms. */
const LOST = 1800;
const NO_ANSWER = 6000;
/** Where he touches the event horizon, over the ground, m: his chest. */
const CHEST_UP = 1.25;

/** On his way through a gate: past the event horizon, what became of him once it is known; then walking out of one. */
type Trip = { kind: 'gone'; at: number; crossed: Crossed | null } | { kind: 'out' };

/** The sun over the land: where it is (as lib/glSky.ts has it: across, up, ahead of the view), and how much of it shows, 0 to 1. */
export type CharacterSun = { across: number; up: number; ahead: number; shows: number };

/** The world he was last on, in this page: he comes to another through its gate. */
let lastWorld: number | null = null;

type V3 = [number, number, number];
const unit = ([x, y, z]: V3): V3 => {
  const n = Math.hypot(x, y, z) || 1;
  return [x / n, y / n, z / n];
};

/**
 * His light, as the gate's stone has it (lib/gateLight.ts gateShade: the hour's, never quite black), from where the
 * sun is, else from the open sky above; indoors (`light` null: Earth's gate room), from over the viewer's shoulder.
 */
export function characterLight(light: { r: number; g: number; b: number } | null, veil: Veil | null, sun: CharacterSun | null, distance: number): CharacterLight {
  const k = gateShade(light) ?? [1, 1, 1];
  const shows = sun ? Math.min(1, Math.max(0, sun.shows)) * Math.min(1, Math.max(0, sun.up * 8 + 0.4)) : 0;
  const open: V3 = sun ? [0, 1, 0.25] : [-0.45, 0.75, 0.5];
  const from = sun ? unit([open[0] + (sun.across * 1.6 - open[0]) * shows, open[1] + (Math.max(0.05, sun.up) * 1.6 - open[1]) * shows, open[2] + (-sun.ahead * 1.6 - open[2]) * shows]) : unit(open);
  // The shaded side: darker and bluer under a clear sun, hardly under an even sky.
  const dark = 0.76 - 0.14 * shows;
  // The air in front of him: less of it the nearer he is.
  const amount = veil ? 1 - (1 - veil.amount) ** Math.max(0, distance / 12) : 0;
  return {
    light: [k[0], k[1], k[2]],
    shade: [k[0] * dark, k[1] * (dark + 0.015), k[2] * (dark + 0.06)],
    from,
    veil: veil && amount > 0.002 ? { color: [veil.color.r / 255, veil.color.g / 255, veil.color.b / 255], amount } : null,
  };
}

export function CharacterLayer({
  world,
  gate,
  footing,
  view,
  edge,
  land,
  through,
  gravity = 1,
  light,
  veil,
  sun,
  onLost,
}: {
  /** Which world it is (its seed): he comes out of the gate on a new one. */
  world: number;
  gate: GateBox;
  footing: Footing;
  view: { width: number; height: number };
  /** The near ground's far edge, px (lib/mount.ts PuddleSite); the scene whose land lies behind it. None on Earth's floor. */
  edge?: readonly (readonly [number, number])[];
  land?: { seed: number; width: number; height: number; biome: Biome };
  /** The gate, for him to walk through. */
  through: CharacterGate;
  /** The planet's, in Earth's. */
  gravity?: number;
  light: { r: number; g: number; b: number } | null;
  veil: Veil | null;
  sun: CharacterSun | null;
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const { seed, width = 0, height = 0, biome } = land ?? {};
  const ground = useMemo(() => {
    // (On a beach he keeps out of the waves: lib/sea.ts.)
    const wet = biome === 'beach' ? SEA_REACH * Math.min(1, view.width / 638) : 0;
    const behind = seed === undefined ? undefined : groundEdge(seed, view.width, biome, height).map((p): [number, number] => [(p.x / 100) * width, (p.y / 100) * height + wet]);
    return groundOf({ gate, footing, view, ...(edge ? { edge } : {}), ...(behind ? { land: behind } : {}) });
  }, [gate, footing, view, edge, seed, width, height, biome]);
  // Who the player picked.
  const figure = useStore((s) => s.settings.figure);
  const latest = useRef({ ground, through, gravity, light, veil, sun, world, figure });
  latest.current = { ground, through, gravity, light, veil, sun, world, figure };
  const controls = useRef<Controls | null>(null);
  // What the others were last told of him, when, and as whom.
  const said = useRef<{ state: CharacterState; at: number; as: string } | null>(null);
  const him = useRef<{ m: Mover; w: Walker; ground: Ground; world: number; trip: Trip | null; held: Input | null; last: number; by: CharacterRenderer; drawn: number; key: string } | null>(null);
  useEffect(() => {
    const c = new Controls();
    controls.current = c;
    // The page is hidden, so nothing moves him on: the others are told he stands where he is.
    const hidden = () => {
      const h = him.current;
      const { shared } = latest.current.through;
      if (!document.hidden || !h || !shared || !said.current || h.trip?.kind === 'gone') return;
      const state = stateOf({ ...h.m, vx: 0, vz: 0 }, STILL, h.ground, h.w.figure);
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
    CharacterRenderer.create,
    (r, now) => {
      const l = latest.current;
      const g = l.ground;
      const asked = controls.current?.read() ?? STILL;
      /** Him standing where he begins, or coming out of the gate, on his way already. */
      const begin = (out: boolean) => {
        const start = g.footing === 'sgc' ? SGC_START : START;
        const m = out ? { ...standing({ x: 0, y: surfaceAt(g, 0, THROUGH), z: THROUGH }), vz: WALK } : standing(standAt(g, start.x, start.z), start.facing);
        return { m, w: walkerAt(m, g, l.figure), ground: g, world: l.world, trip: out ? ({ kind: 'out' } as const) : null, held: out ? asked : null, last: now, by: r, drawn: -Infinity, key: '' };
      };
      let h = him.current;
      if (!h || h.world !== l.world) {
        // On another world than the last: through its gate, if it is open.
        h = begin(lastWorld !== null && lastWorld !== l.world && l.through.open);
        lastWorld = l.world;
      } else if (h.trip?.kind === 'gone') {
        const { at, crossed } = h.trip;
        const lost = crossed === 'lost';
        if (lost ? now - at > LOST : crossed === 'back' || now - at > NO_ANSWER) h = begin(!lost && l.through.open);
      } else if (h.ground !== g) {
        // The screen or the ground changed: he stays if he still can.
        const m = settled(h.m, g);
        h = { ...h, m, w: m === h.m ? h.w : walkerAt(m, g, l.figure), ground: g, drawn: -Infinity };
      }
      if (h.w.figure !== l.figure) h = { ...h, w: walkerAt(h.m, g, l.figure), drawn: -Infinity };
      let { trip, held } = h;
      if (trip?.kind === 'gone') {
        if (h.by !== r) r.hide();
        him.current = { ...h, by: r, last: now };
        return;
      }
      held = stillHeld(held, asked);
      const mine = held ? STILL : asked;
      if (trip && (h.m.z >= OUT || !l.through.open || (h.m.z > RING_FRONT && (mine.x !== 0 || mine.z !== 0)))) trip = null;
      // Out of the gate by himself; into it too, once he is halfway.
      const input = trip ? { ...STILL, z: 1 } : l.through.open && h.m.z < -0.05 ? { ...mine, x: 0, z: -1 } : mine;
      const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      const gone = Math.max(0, (now - h.last) / 1000);
      // (Nor does he go on before he can be drawn: the scene's programs are still compiling.)
      const dt = gone > AWAY || (trip && h.drawn === -Infinity && h.m.z === THROUGH) ? 0 : Math.min(gone, LONGEST);
      const was = h.m;
      const m = dt > 0 ? moved(h.m, input, g, dt, l.gravity, l.through.open) : h.m;
      const w = dt > 0 ? walked(h.w, m, g, dt, still) : h.w;
      if (l.through.filled && was.z > 0.1 !== m.z > 0.1) {
        const at = onDisc(m.x, CHEST_UP);
        touchHorizon(at.x, at.y);
      }
      if (!trip && l.through.open && m.z <= THROUGH) {
        const left: Trip = { kind: 'gone', at: now, crossed: null };
        void l.through.enter().then((crossed) => Object.assign(left, { crossed, at: performance.now() }));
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
      const lit = characterLight(l.light, l.veil, l.sun, g.eye.distance - m.z);
      const key = [l.through.filled ? 1 : 0, ...lit.light, ...lit.from, lit.veil?.amount ?? 0, ...(lit.veil?.color ?? [])].map((v) => v.toFixed(3)).join();
      // (A new canvas, its context lost and made again: drawn on it at once.)
      let drawn = h.by === r ? h.drawn : -Infinity;
      if (busy || key !== h.key || drawn === -Infinity || (!still && now - drawn >= BREATH)) {
        const done = r.draw({ figure: w.figure, bones: w.bones, ground: { x: m.x, y: g.earth(m.x, m.z), z: m.z }, eye: g.eye, view: g.view, dpr: window.devicePixelRatio || 1, cover: g.cover, light: lit, filled: l.through.filled });
        drawn = done ? now : -Infinity;
      }
      him.current = { m, w, ground: g, world: l.world, trip, held, last: now, by: r, drawn, key };
    },
    'character',
    onLost,
  );
  return (
    <>
      <div ref={holder} className="scene-layer scene-character" aria-hidden="true" />
      {through.shared && <OtherCharacters here={latest} {...(onLost ? { onLost } : {})} />}
    </>
  );
}
