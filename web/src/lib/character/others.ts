// The other players' characters on this planet (the owner's request, 2026-12-06; docs/CHARACTER_PLAN.md). Each page moves its
// own and tells the server where he is and what he is asked to do (`stateOf`, `worthSaying`), which passes it on; the
// other pages go on from there by the same rules (lib/character/moves.ts), so he walks, runs, jumps and stops there as on
// his player's, a moment later. What differs is eased out; too far off, he is put where he is. On a screen that shows less
// of the ground in front, one who stands below its edge is shown at it: he would fill the view. One the vortex has (boots.ts) is
// there a moment more, dissolving in it. Pure, but for who is here.
import type { CharacterState, CharactersMessage, Figure } from '@stargate/shared';
import { driven, walkerAt, walked, type Scene, type Walker } from './anim/body.ts';
import { onScreen, sidesAt, surfaceAt, type Ground } from './ground.ts';
import { MOVES, standing, moved, type Input, type Mover, type Way } from './moves.ts';
import type { Act } from './acts.ts';
import type { Model } from './rig/model.ts';

const round = (v: number) => Math.round(v * 1000) / 1000;
const held = (v: number, most: number) => round(Math.min(most, Math.max(-most, v)));

const told = (a: Act): Act => ({ ...a, t: round(a.t), long: round(a.long), along: held(a.along, 60), from: round(a.from), x: held(a.x, 60), z: held(a.z, 12), way: round(a.way), base: round(a.base), top: round(a.top), rail: round(a.rail) });

/** Him as the other pages are told of him: at the edge of his player's screen he is asked to go no further, as theirs may show more. */
export function stateOf(m: Mover, asked: Input, g: Ground, figure: Figure = 'man'): CharacterState {
  const over = m.grounded ? 0 : Math.min(60, Math.max(0, m.y - surfaceAt(g, m.x, m.z, m.y + 0.05)));
  const [left, right] = sidesAt(g, m.z);
  const aside = (asked.x > 0 && m.x > right - AT_EDGE) || (asked.x < 0 && m.x < left + AT_EDGE);
  const near = m.z + AT_EDGE;
  const below = asked.z > 0 && m.grounded && !onScreen(g, { x: m.x, y: surfaceAt(g, m.x, near, m.y + 0.3), z: near });
  return {
    x: held(m.x, 60),
    z: round(Math.min(12, Math.max(-5, m.z))),
    over: round(over),
    vx: held(m.vx, 12),
    // (His knees bending for a jump: there, he is off the ground as the news comes.)
    vy: m.wind > 0 ? held(MOVES.jump, 60) : m.grounded ? 0 : held(m.vy, 60),
    vz: held(m.vz, 12),
    facing: held(m.facing, 4),
    goX: aside ? 0 : held(asked.x, 1),
    goZ: below ? 0 : held(asked.z, 1),
    pace: asked.pace,
    jump: asked.jump,
    crouch: asked.crouch,
    act: m.act && told(m.act),
    figure,
  };
}

/** No further than this from his screen's edge, he is at it, m. */
const AT_EDGE = 0.04;

/** The others are told of him at most this often, and as he goes on the same way, this often, ms. */
const SOONEST = 70;
const STEADY = 400;

/** Whether to tell the others of him now: something else asked of him, someone else picked, off the ground or on it again, on his way a while, or come to a stop. */
export function worthSaying(last: CharacterState | null, now: CharacterState, since: number): boolean {
  if (!last) return true;
  if (since < SOONEST) return false;
  if (last.pace !== now.pace || last.jump !== now.jump || last.crouch !== now.crouch || last.figure !== now.figure) return true;
  if (last.act?.kind !== now.act?.kind || last.act?.clings !== now.act?.clings) return true;
  if (now.act) return since >= STEADY && (!now.act.clings || now.act.along !== last.act!.along);
  if (Math.hypot(last.goX - now.goX, last.goZ - now.goZ) > 0.08 || (last.goX === 0 && last.goZ === 0) !== (now.goX === 0 && now.goZ === 0)) return true;
  if ((last.vy === 0 && last.over === 0) !== (now.vy === 0 && now.over === 0)) return true;
  if (now.vx !== 0 || now.vz !== 0 || now.over !== 0) return since >= STEADY;
  return last.x !== now.x || last.z !== now.z || last.vx !== 0 || last.vz !== 0 || Math.abs(last.facing - now.facing) > 0.01;
}

/** Another's character as this page moves him; `x`, `y`, `z` how far from there he is still shown, eased out; `quiet`: how long since the last news of him, s. */
export type Other = { m: Mover; w: Walker; asked: Input; x: number; y: number; z: number; quiet: number };

const askedOf = (s: CharacterState): Input => ({ x: s.goX, z: s.goZ, pace: s.pace, jump: s.jump, crouch: s.crouch });
function moverOf(s: CharacterState, g: Ground): Mover {
  const grounded = s.over === 0 && s.vy === 0 && !s.act;
  // (In the air, he has jumped already: what is still held doesn't make him jump again.)
  return { ...standing({ x: s.x, y: surfaceAt(g, s.x, s.z) + s.over, z: s.z }, s.facing), vx: s.vx, vy: s.vy, vz: s.vz, grounded, crouched: s.crouch && grounded, leap: s.jump && s.vy > 0, held: s.jump, off: grounded ? 0 : 1, act: s.act };
}

/** Too far from where he was shown to walk there, m. */
const FAR = 1.5;
/** What differs is gone in about this long, s. */
const EASE = 0.12;
/** On his way, and no news of him for this long, s (his page is hidden, or its connection is gone): he stops where he is. */
const QUIET = 1;

export function otherAt(state: CharacterState, g: Ground, model: Model, seed = 1): Other {
  const m = moverOf(state, g);
  return { m, w: walkerAt(m, g, model, state.figure, seed), asked: askedOf(state), x: 0, y: 0, z: 0, quiet: 0 };
}

/** News of him: he goes on from there, shown from where he was. */
export function otherTold(o: Other, state: CharacterState, g: Ground, model: Model = o.w.model): Other {
  const m = moverOf(state, g);
  const [x, y, z] = [o.m.x + o.x - m.x, o.m.y + o.y - m.y, o.m.z + o.z - m.z];
  return Math.hypot(x, z) > FAR || model !== o.w.model ? otherAt(state, g, model) : { ...o, m, asked: askedOf(state), x, y: m.grounded && o.m.grounded ? 0 : y, z, quiet: 0 };
}

/**
 * Him `dt` s later, and as this screen shows him. `g`: the ground without the screen's limits (ground.ts `boundless`), `screen`:
 * with them. `gate`: whether it lets him through.
 */
export function otherMoved(o: Other, g: Ground, screen: Ground, dt: number, gravity: number, gate: Way, still: boolean, scene?: Scene): Other & { shown: Mover } {
  const quiet = o.quiet + dt;
  const asked = quiet > QUIET ? { ...o.asked, x: 0, z: 0, jump: false } : o.asked;
  const m = dt > 0 ? moved(driven(o.m, o.w), asked, g, dt, gravity, gate) : o.m;
  const k = Math.exp(-dt / EASE);
  const [x, y, z] = [o.x * k, o.y * k, o.z * k].map((v) => (Math.abs(v) < 1e-3 ? 0 : v)) as [number, number, number];
  let shown: Mover = x || y || z ? { ...m, x: m.x + x, y: m.y + y, z: m.z + z, vx: m.vx - x / EASE, vz: m.vz - z / EASE } : m;
  if (m.grounded && (x || z)) shown.y = surfaceAt(g, shown.x, shown.z, m.y + 0.3);
  const footed = (at: number) => onScreen(screen, { x: shown.x, y: surfaceAt(g, shown.x, at), z: at });
  if (!m.act && !footed(shown.z)) {
    let at = shown.z;
    while (at > 0.5 && !footed(at)) at -= 0.02;
    shown = { ...shown, z: at, vz: 0, y: m.grounded ? surfaceAt(g, shown.x, at) : shown.y };
  }
  return { m, w: dt > 0 ? walked(o.w, shown, g, dt, still, scene) : o.w, asked: o.asked, x, y, z, quiet, shown };
}

// ------------------------------------------------------------------------------------------ who is here

/** `caught`: since when the vortex has him (the page's clock). */
const here = new Map<string, { state: CharacterState; news: number; caught?: number }>();
let ids: readonly string[] = [];
let news = 0;
const listeners = new Set<() => void>();
/** Nothing is left of one the vortex has by then, ms (boots.ts `bodyLeft`). */
const GONE_BY = 700;
/** At most this many are drawn. */
const MOST = 24;

function listed() {
  const now = [...here.keys()].slice(0, MOST);
  if (now.length === ids.length && now.every((id, i) => id === ids[i])) return;
  ids = now;
  for (const listen of listeners) listen();
}

/** The server's news of them (a late message from the planet just left is dropped). */
export function takeCharacters(message: CharactersMessage, planetId: number | null) {
  if (message.planetId !== planetId) return;
  if (message.all) here.clear();
  for (const { id, state } of message.characters) {
    // (One the vortex has goes by himself; another may stand there later.)
    if (here.get(id)?.caught !== undefined) continue;
    if (state) here.set(id, { state, news: ++news });
    else here.delete(id);
  }
  listed();
}

/** Those the vortex has just caught: each stands still, and is gone once nothing is left of him. */
export function catchOthers(ids: readonly string[], now = performance.now()) {
  for (const id of ids) {
    const him = here.get(id);
    if (!him || him.caught !== undefined) continue;
    const caught = { ...him, state: { ...him.state, vx: 0, vy: 0, vz: 0, goX: 0, goZ: 0, jump: false }, caught: now };
    here.set(id, caught);
    setTimeout(() => {
      if (here.get(id) === caught) here.delete(id);
      listed();
    }, GONE_BY);
  }
}

/** Another planet, or one's own turned off: nobody. */
export function forgetOthers() {
  here.clear();
  listed();
}

export const otherIds = () => ids;
export const otherNews = (id: string) => here.get(id);
export function onOthers(listen: () => void): () => void {
  listeners.add(listen);
  return () => listeners.delete(listen);
}
