// How often the landscape's steady animations move (a drifting cloud, the turning stars, falling rain): each is
// stepped (CSS steps()) as often as it visibly moves and no more. A frame the browser draws costs the graphics
// card whatever lies under the moving thing; a cloud drifting 5 pixels a second, drawn 60 times a second, was
// drawn again for a twelfth of a pixel. Stepped by half a pixel (a quarter for the stars' fine points), it looks
// the same, a few times a second. Never more often than the frame rate limit (60 by default, the player's
// setting; lib/frameClock.ts). Pure, tested.

export const MAX_FPS = 60;
/** With no frame rate limit, the most steps a second (more than any screen shows). */
const UNLIMITED = 240;

/**
 * The timing function of a steady (linear) animation of `seconds` whose fastest point travels `px` pixels:
 * stepped every `step` pixels, at most `fps` times a second (null: no limit). Only for animations of two
 * keyframes: steps() apply to each stretch between keyframes.
 */
export function paced(seconds: number, px = Infinity, step = 0.5, fps: number | null = MAX_FPS): string {
  // A step each `step` pixels (rounded up: never longer, but not for a rounding error's sake), at most `fps` a second.
  const most = Math.max(1, Math.round(seconds * (fps ?? UNLIMITED)));
  return `steps(${Math.min(most, Math.max(1, Math.ceil(px / step - 1e-6)))}, end)`;
}

/** As fast as anything moves: `fps` steps a second (rain, a fast dust storm). */
export const atRate = (seconds: number, fps: number | null = MAX_FPS) => paced(seconds, Infinity, 0.5, fps);

/**
 * How far the farthest point of the screen is from a point (the star field's pole, which it turns about), px:
 * its stars travel that far times 2π in a turn.
 */
export function farthest(from: { x: number; y: number }, width: number, height: number): number {
  return Math.max(...[0, width].flatMap((x) => [0, height].map((y) => Math.hypot(x - from.x, y - from.y))));
}
