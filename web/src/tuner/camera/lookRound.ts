// Free view from the puddle jumper's pilots' seats (the owner, 2026-12-14: "Holding alt while panning the mouse in cockpit view should let you pan the camera
// around"; 2026-12-15: "when letting go of leftAlt, the view recenters itself (without needing a tap). Simple tapping Lalt should toggle the "Free view"
// instead"): its key held (binds.ts `look`), the mouse turns his head, easing back ahead once let go; tapped, the mouse turns it from then on, till it is
// tapped again, or held and let go. The mouse is not the jumper's stick meanwhile, and the stick is in its middle (CameraTrial.tsx). From outside, the
// view round the jumper so too. Pure, tested (test/lookRound.test.ts).

/** Let go within so long, s: a tap. */
export const LOOK_TAP = 0.25;
/** How fast his head eases back ahead, a share a second (as e to the minus so much a second). */
export const LOOK_BACK = 8;
/** How far round he turns, and how far down or up, radians. */
export const LOOK_MOST = { yaw: 2.6, pitch: 1.3 } as const;

/** His head turned from ahead (radians, right and down); its key held so long (s; null, not held); free view on by a tap; easing back ahead. */
export type Look = { yaw: number; pitch: number; held: number | null; on: boolean; back: boolean };
export const LOOK_AHEAD: Look = { yaw: 0, pitch: 0, held: null, on: false, back: false };
/** Free view zoomed in while the right button is held (the owner, 2026-12-15: "holding right click in free view mode zooms in"): so many times, eased (a second). */
export const LOOK_ZOOM = { by: 3, ease: 10 } as const;
/** How far zoomed in a beat later, 0 (not) to 1. */
export function zoomStep(zoom: number, held: boolean, dt: number): number {
  const to = held ? 1 : 0;
  const z = to + (zoom - to) * Math.exp(-dt * LOOK_ZOOM.ease);
  return Math.abs(z - to) < 1e-3 ? to : z;
}
/** How many times as big all is so far zoomed in; the mouse turns the view as many times less. */
export const zoomBy = (zoom: number): number => LOOK_ZOOM.by ** zoom;
/** Whether the mouse turns the view now, its key held or tapped, and not the jumper. */
export const lookFree = (l: Look): boolean => l.on || l.held !== null;

/**
 * His head turned as he looks this way as he is sat in the pilot's seat (`way`: in the jumper's own frame, a unit long: its port +x, up, its nose +z), easing
 * ahead from there: his view held by the seat from then on, powered or not (the owner, 2026-12-15: "Getting into the pilot seat should lock your view").
 */
export const lookFrom = (way: readonly [number, number, number]): Look => ({ yaw: Math.atan2(-way[0], way[2]), pitch: -Math.asin(Math.max(-1, Math.min(1, way[1]))), held: null, on: false, back: true });

/**
 * A beat on: its key `down` or not, `dt` s. Let go after a tap, free view on, or off if it was; let go after longer, off. Off, his head eases ahead. `cut`:
 * let go by the window losing the keys (Alt+Tab), no tap.
 */
export function lookStep(l: Look, down: boolean, dt: number, cut = false): Look {
  if (down) return { ...l, held: (l.held ?? 0) + dt, back: false };
  if (l.held !== null) {
    if (!cut && !l.on && l.held < LOOK_TAP) return { ...l, held: null, on: true, back: false };
    l = { ...l, held: null, on: false, back: true };
  }
  if (!l.back) return l;
  const { yaw, pitch, there } = homed(l, { yaw: 0, pitch: 0 }, dt);
  return { ...l, yaw, pitch, back: !there };
}
/** A view turned so eased home, `dt` s on (the short way round), and whether it is there: his head ahead, or the view from outside behind the jumper. */
export function homed(at: { yaw: number; pitch: number }, home: { yaw: number; pitch: number }, dt: number): { yaw: number; pitch: number; there: boolean } {
  const k = Math.exp(-dt * LOOK_BACK);
  const [yaw, pitch] = [Math.atan2(Math.sin(at.yaw - home.yaw), Math.cos(at.yaw - home.yaw)) * k, (at.pitch - home.pitch) * k];
  const there = Math.abs(yaw) < 1e-3 && Math.abs(pitch) < 1e-3;
  return there ? { ...home, there } : { yaw: home.yaw + yaw, pitch: home.pitch + pitch, there };
}

/** The mouse moved so far (px) in free view, turning his head so much a pixel (radians). */
export function lookMoved(l: Look, dx: number, dy: number, per: number): Look {
  return {
    ...l,
    yaw: Math.min(LOOK_MOST.yaw, Math.max(-LOOK_MOST.yaw, l.yaw + dx * per)),
    pitch: Math.min(LOOK_MOST.pitch, Math.max(-LOOK_MOST.pitch, l.pitch + dy * per)),
  };
}
