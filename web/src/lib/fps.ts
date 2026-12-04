// The frame rate the scene's counter shows (features/PlanetScene.tsx, the owner's request): the browser's own
// frames (requestAnimationFrame) counted over windows of a second. A pause (the tab hidden, the window minimised:
// no frames at all) is not a slow second: the count starts again after it. Pure, tested.

/** How long each count lasts, ms. */
export const FPS_WINDOW = 1000;
/** A gap between two frames this long is a pause, not a slow frame. */
const PAUSE = 2000;

export class FrameCounter {
  private frames = 0;
  private since: number | null = null;
  private last: number | null = null;

  /** One frame at `now` (ms); the frames per second when a window ends, else null. */
  tick(now: number): number | null {
    if (this.last !== null && now - this.last > PAUSE) this.since = null;
    this.last = now;
    if (this.since === null) {
      this.since = now;
      this.frames = 0;
      return null;
    }
    this.frames++;
    const elapsed = now - this.since;
    if (elapsed < FPS_WINDOW) return null;
    const rate = Math.round((this.frames * 1000) / elapsed);
    this.since = now;
    this.frames = 0;
    return rate;
  }
}

/** The counter's colours by frame rate (the owner's request): red at 10 or less, then orange, yellow, white at 60. */
export const FPS_COLORS: [fps: number, rgb: [number, number, number]][] = [
  [10, [255, 59, 48]],
  [26.7, [255, 149, 0]],
  [43.3, [255, 214, 10]],
  [60, [255, 255, 255]],
];

/** The colour the counter shows a rate in: blended between the nearest two of FPS_COLORS. */
export function fpsColor(rate: number): string {
  const [first] = FPS_COLORS;
  const last = FPS_COLORS[FPS_COLORS.length - 1]!;
  let c = rate <= first![0] ? first![1] : last[1];
  for (let i = 1; i < FPS_COLORS.length; i++) {
    const [f0, c0] = FPS_COLORS[i - 1]!;
    const [f1, c1] = FPS_COLORS[i]!;
    if (rate > f0 && rate <= f1) {
      const t = (rate - f0) / (f1 - f0);
      c = c0.map((v, k) => v + (c1[k]! - v) * t) as [number, number, number];
      break;
    }
  }
  return `rgb(${c.map((v) => Math.round(v)).join(', ')})`;
}
