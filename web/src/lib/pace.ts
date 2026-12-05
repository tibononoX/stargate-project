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

/** How often the land's colours follow the light at most (ms), unless they jump more than `COLOR_JUMP` (0-255). */
export const COLOR_EVERY = 250;
export const COLOR_JUMP = 8;

/**
 * Whether the scene's colours (`--slot: rgb(...)`) should follow the light now: the first time, a quarter of a second
 * after the last time, or at once if any changed by more than a few levels. Each change has the browser paint the land
 * again (Firefox on the processor); at a fast dusk the light changes 20 times a second, by a level or two, which no
 * one sees in a step every quarter of a second.
 */
export function colorsDue(shown: Record<string, string> | null, next: Record<string, string>, since: number): boolean {
  if (!shown || since >= COLOR_EVERY) return true;
  for (const [key, value] of Object.entries(next)) {
    const before = shown[key];
    if (before === undefined) return true;
    if (before === value) continue;
    const a = before.match(/-?[\d.]+/g)?.map(Number) ?? [];
    const b = value.match(/-?[\d.]+/g)?.map(Number) ?? [];
    if (a.length !== b.length) return true;
    // Plain numbers (--night, 0 to 1) count in 255ths too.
    const scale = value.startsWith('rgb') ? 1 : 255;
    if (a.some((v, i) => Math.abs(v - b[i]!) * scale > COLOR_JUMP)) return true;
  }
  return false;
}
