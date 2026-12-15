// Which of the system's worlds Play in 3D makes, holds and draws beside the one whose frame the ship is in, by where the ship is (docs/ONE_SYSTEM_PLAN.md
// phases 4 to 6; the owner, 2026-12-15: "Do 2 and 3", one scene for the whole system): the worlds one may come down to, each by how near it is of where its
// own pull takes the ship; which is made ahead, unseen; which has its scene on the graphics card; whose frame takes the ship; how far along each is as it
// comes, a dot, a disc, a ball, then its land. Pure: what holds them is heldWorlds.ts.
import { moonSphere, type Body } from './space.ts';
import type { V3 } from './heavens.ts';

const minus = (a: readonly number[], b: readonly number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;

/** A planet's frame takes the ship within so many of its radii, out of the sphere of the one it left: a disc there, as the sky draws them all (space.ts HOME_DISC). */
export const TAKEN_AT = 240;
/** A planet is made ahead within so many of its radii, the ship heading for it (some 20 s at full Supercruise before its frame takes it); given up past so many. */
export const PLANET = { from: 3000, anyway: 1000, until: 4000 } as const;
/** A big moon within so many of its spheres (space.ts moonSphere), the ship heading for it, or within its sphere whatever its way; given up past so many. */
export const MOON = { from: 3, anyway: 1, until: 4 } as const;
/** Out of a moon's frame: its planet made ahead past so much of the moon's sphere, the ship going out; taken by it past so much (never to and fro at its edge). */
export const LEAVING = { from: 0.6, kept: 0.5, over: 1.1 } as const;
/**
 * A world's land is drawn in its ball's stead once its relief, or a texel of its ball's baked ground, is so many pixels wide; it is made from a share of
 * that on, so that it is there by then. Under half a pixel neither is seen to change.
 */
export const LAND_PX = 0.5;
export const MADE_PX = 0.2;
/** How far a small world's land stands over and under its middle's round, m, before its map says. */
export const RELIEF = 8000;
/** A ball's baked ground's texels a face's side (glSky360.ts NEIGHBOUR_SIDE). */
export const BALL_TEXELS = 512;
/**
 * The most worlds held beside the page's own: their maps and their finer levels (some 25 MB each, a worker with each); and the most of those with a scene on
 * the graphics card (a terrain's pieces, 50 to 80 MB, its map's tiles, 20, its trees' pictures). The farthest let go of first.
 */
export const HELD_MOST = 4;
export const SCENES_MOST = 2;
/** A scene is made within so many times where its world's frame takes the ship, and let go of past twice that. */
export const SCENE_FROM = 2;

/** How a body is drawn from where the eye is. */
export type Stage = 'dot' | 'disc' | 'ball' | 'land';
/** How many pixels its relief is in view, or a texel of its ball if wider: `radius` its own, `off` its middle's from the eye, m; `perRadian` pixels. */
export const detailPx = (radius: number, off: number, perRadian: number, relief = RELIEF): number => (Math.max(relief, ((Math.PI / 2) * radius) / BALL_TEXELS) / Math.max(1, off - radius)) * perRadian;
/** Its stage: a point of light under a pixel or so, a disc with nothing to be seen on it, a ball with its ground on it, then its land. */
export function stageOf(radius: number, off: number, perRadian: number, relief = RELIEF): Stage {
  if (detailPx(radius, off, perRadian, relief) >= LAND_PX) return 'land';
  const wide = 2 * Math.asin(Math.min(1, radius / Math.max(radius, off))) * perRadian;
  return wide < 1.5 ? 'dot' : wide < 12 ? 'disc' : 'ball';
}

/** The page's own world: the moon it is (its id), the planet that moon goes round (its key among the bodies), how far its pull holds, m. */
export type Own = { moon: string | null; round: string | null; sphere: number };
/**
 * A world one may come down to, from where the ship is: how near (its radii from its middle), where its frame takes the ship (its radii; 0: not from here), how
 * near that is as a share of it (under 1 within), how straight the ship heads for it (a cosine), how many pixels its relief is; whether it is the jumper's target;
 * whether it is to be made ahead now, whether it may be given up, whether its frame takes the ship now.
 */
export type Near = { b: Body; id: string; near: number; over: number; share: number; heading: number; px: number; aimed: boolean; make: boolean; done: boolean; takes: boolean };

/**
 * Every world of the system one may come down to but the page's own, the one the ship is deepest in (or nearest to be in) first. `at`, `ahead`: where the ship is
 * (m, from the page's world's middle, in its land's frame), its way; `canLand`: a planet with ground (its place in the system); `bigAs`: how big a moon is a
 * world, m (rock.ts ROCK_UNDER); `perRadian`: how many pixels a radian of the view is; `target`: the jumper's, by its nav (its id): made ahead however far, as
 * soon as the ship is up where space begins. (Made from some 72,000 km off, a moon flown to at a tenth of light's speed had 3 s of the 10 it takes, its land
 * popping in when it was reached: the owner's video, 2026-12-15.)
 */
export function worldsNear(at: V3, ahead: V3, own: Own, bodies: readonly Body[], canLand: (index: number) => boolean, bigAs: number, perRadian: number, target: string | null = null): Near[] {
  const out = Math.hypot(...at);
  const outward = dot(at, ahead) > 0;
  // (Within the sphere of the page's own world's pull, only what goes round within it takes the ship; out of a moon's, its planet, a little past its edge.)
  const home = out < own.sphere * (own.moon ? LEAVING.over : 1);
  const near: Near[] = [];
  for (const b of bodies) {
    const planet = b.kind === 'planet' && b.index !== undefined && canLand(b.index);
    const moon = b.kind === 'moon' && b.id !== undefined && b.id !== own.moon && b.radius >= bigAs;
    if ((!planet && !moon) || !b.id) continue;
    const to = minus(b.at, at);
    const off = Math.hypot(...to);
    const radii = off / b.radius;
    const heading = dot(to, ahead) / Math.max(1, off);
    const over = moon ? moonSphere(b, bodies) / b.radius : TAKEN_AT;
    const share = radii / over;
    const inside = !home || Math.hypot(...b.at) <= own.sphere;
    const round = b.key === own.round;
    const px = detailPx(b.radius, off, perRadian);
    const aimed = b.id === target;
    const make = aimed || (moon
      ? inside && ((share < MOON.from && heading > 0.7) || share < MOON.anyway || (heading > 0.7 && px > MADE_PX))
      : round && home
        ? out > LEAVING.from * own.sphere && outward
        : inside && radii < PLANET.from && (heading > 0.7 || radii < PLANET.anyway));
    const done = !aimed && (moon ? share > MOON.until && px < MADE_PX : round && home ? out < LEAVING.kept * own.sphere : radii > PLANET.until);
    near.push({ b, id: b.id, near: radii, over: inside ? over : 0, share, heading, px, aimed, make, done, takes: inside && radii < over });
  }
  return near.sort((a, b) => a.share - b.share);
}

/** A world held, as the choice has it: its id, whether it is whole (its planet made and placed aside), whether it has a scene. */
export type HeldAs = { id: string; whole: boolean; scene: boolean };
/**
 * What to do this beat (`near`: worldsNear, the deepest in first; `held`): the world to begin making, if any (one at a time); those that are to have a scene;
 * those to let go of: one being made the ship turned away from, and past HELD_MOST the farthest. The target before any other.
 */
export function worldsWanted(near: readonly Near[], held: readonly HeldAs[]): { make: Near | null; scenes: string[]; leave: string[] } {
  const by = new Map(held.map((h) => [h.id, h]));
  near = [...near.filter((n) => n.aimed), ...near.filter((n) => !n.aimed)];
  const rank = new Map(near.map((n, i) => [n.id, i]));
  const leave = held.filter((h) => !h.whole && (near.find((n) => n.id === h.id)?.done ?? true)).map((h) => h.id);
  const making = held.some((h) => !h.whole && !leave.includes(h.id));
  const make = making ? null : (near.find((n) => n.make && !by.has(n.id)) ?? null);
  const kept = held.filter((h) => !leave.includes(h.id)).sort((a, b) => (rank.get(a.id) ?? Infinity) - (rank.get(b.id) ?? Infinity));
  while (kept.length + (make ? 1 : 0) > HELD_MOST) leave.push(kept.pop()!.id);
  const scenes = near
    .filter((n) => {
      const h = by.get(n.id);
      return h?.whole && !leave.includes(n.id) && (n.aimed || n.share < SCENE_FROM * (h.scene ? 2 : 1) || n.px > MADE_PX);
    })
    .slice(0, SCENES_MOST)
    .map((n) => n.id);
  return { make, scenes, leave };
}
