// A sound is heard a while after it is started (the browser's buffers, the speakers, much more with wireless headphones), the
// picture seen a frame or two after it is drawn: what is to be heard with what is seen starts that much sooner, if it still can.

/** How long after it is drawn a picture is seen, s: about a frame and a half at 60 a second. */
export const SEEN = 0.025;
/** How much sooner to start a sound for it to be heard with the picture, s. */
export function startsSooner(ctx: { readonly baseLatency?: number; readonly outputLatency?: number }): number {
  const late = ctx.outputLatency || ctx.baseLatency || 0;
  return Math.min(0.5, Math.max(0, late - SEEN));
}
