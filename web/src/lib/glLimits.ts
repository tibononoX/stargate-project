// What the graphics card allows, asked once a context and kept. Asking waits for the graphics process, which may be
// busy with the scene's programs (lib/glProgram.ts: in Firefox, a second for the clouds' alone), so the renderers ask
// as they are made, before their programs go.

const samples = new WeakMap<WebGL2RenderingContext, number>();

/** The most samples a multisampled render target may have (MAX_SAMPLES; 0 while the context is lost). */
export function maxSamples(gl: WebGL2RenderingContext): number {
  let n = samples.get(gl);
  if (n === undefined) {
    const asked = gl.getParameter(gl.MAX_SAMPLES) as number | null;
    if (asked === null) return 0;
    n = asked;
    samples.set(gl, n);
  }
  return n;
}
