// Looking round from the puddle jumper's cockpit (the owner, 2026-12-14: "Holding alt while panning the mouse in cockpit view should let you pan the camera
// around. Quick press of Alt recenters it"): its key held (binds.ts `look`), the mouse turns his head and it stays turned once let go; the key tapped (let
// go soon, the mouse hardly moved meanwhile), his head eases back ahead. Pure, tested (test/lookRound.test.ts).

/** Let go within so long, s, the mouse moved less than so far meanwhile, px: a tap. */
export const LOOK_TAP = { held: 0.25, moved: 6 } as const;
/** How fast his head eases back ahead once tapped, a share a second (as e to the minus so much a second). */
export const LOOK_BACK = 8;
/** How far round he turns, and how far down or up, radians. */
export const LOOK_MOST = { yaw: 2.6, pitch: 1.3 } as const;

/** His head turned from ahead (radians, right and down); its key held so long (s; null, not held), the mouse moved so far meanwhile (px); easing back ahead. */
export type Look = { yaw: number; pitch: number; held: number | null; moved: number; back: boolean };
export const LOOK_AHEAD: Look = { yaw: 0, pitch: 0, held: null, moved: 0, back: false };

/** A beat on: its key `down` or not, `dt` s. Let go after a tap, back ahead, easing; let go after a look round, kept turned. */
export function lookStep(l: Look, down: boolean, dt: number): Look {
  if (down) return { ...l, held: (l.held ?? 0) + dt, back: false };
  const tapped = l.held !== null && l.held < LOOK_TAP.held && l.moved < LOOK_TAP.moved;
  const back = l.back || tapped;
  if (!back) return { ...l, held: null, moved: 0 };
  const k = Math.exp(-dt * LOOK_BACK);
  const [yaw, pitch] = [l.yaw * k, l.pitch * k];
  // (Ahead once hardly off it.)
  const there = Math.abs(yaw) < 1e-3 && Math.abs(pitch) < 1e-3;
  return { yaw: there ? 0 : yaw, pitch: there ? 0 : pitch, held: null, moved: 0, back: !there };
}

/** The mouse moved so far (px) while its key is held, turning his head so much a pixel (radians). */
export function lookMoved(l: Look, dx: number, dy: number, per: number): Look {
  return {
    ...l,
    yaw: Math.min(LOOK_MOST.yaw, Math.max(-LOOK_MOST.yaw, l.yaw + dx * per)),
    pitch: Math.min(LOOK_MOST.pitch, Math.max(-LOOK_MOST.pitch, l.pitch + dy * per)),
    moved: l.moved + Math.abs(dx) + Math.abs(dy),
  };
}
