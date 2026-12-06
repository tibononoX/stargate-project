// Where a renderer of the scene draws (docs/GL_PLAN.md phase 3): a canvas of its own (the tuners, the benches, the
// comparisons), or a texture in the one WebGL2 context the scene shares (lib/glCompositor.ts), which lays every layer's
// texture on one canvas in the scene's order. A renderer sizes and places its surface, binds it to draw, and needs
// nothing else of where it ends up.
export type Rect = { x: number; y: number; w: number; h: number };

/** The context's attributes, the same for every renderer (premultiplied colours over a transparent canvas). */
export const GL_ATTRIBUTES: WebGLContextAttributes = { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, preserveDrawingBuffer: false };

export interface Surface {
  readonly gl: WebGL2RenderingContext;
  /** Its size in device pixels. */
  readonly width: number;
  readonly height: number;
  /** Where it lies in the scene (px). */
  readonly box: Rect;
  /** Its framebuffer (null: the canvas's own). */
  readonly fbo: WebGLFramebuffer | null;
  /** Its own canvas, or null in a shared context (its events and styles are the compositor's then). */
  readonly canvas: HTMLCanvasElement | null;
  /** Gives it a size (device pixels) and a place in the scene (px). */
  place(width: number, height: number, box: Rect): void;
  /** Makes it the target, the viewport its size, the state a draw starts from: what is drawn next shows. */
  bind(): void;
  /**
   * In the scene's one canvas: the texture its renderer draws its lights into, for the bloom (lib/glBloom.ts), half its
   * size over the same box; `lit` says whether it holds any. None on a canvas of its own (no bloom there).
   */
  lights?(): Lights;
  /** In the scene's one canvas: its order among the layers (as `data-gl-z`), for what moves in depth (the characters). */
  order?(z: number): void;
  /** In the scene's one canvas: how much of it is laid, 0 to 1 (a light that flickers, without being drawn again). */
  gain?(k: number): void;
  /**
   * In the scene's one canvas: what lies behind this layer, for its water to mirror (lib/glCover.ts), drawn while
   * `used` says so. None on a canvas of its own.
   */
  mirror?(): Mirror;
}

/** What lies behind a layer, drawn small (`scale` texels a px of the scene, `width` × `height` px), with smaller copies for a blur; `version` goes up as it changes. */
export type Mirror = { tex: WebGLTexture | null; width: number; height: number; scale: number; version: number; used: boolean };

/** A layer's lights' texture: whether it holds any, and how much brighter than its colours they are (default 1). */
export type Lights = Surface & { lit: boolean; weight: number };

/** A renderer's own canvas. */
export class CanvasSurface implements Surface {
  readonly gl: WebGL2RenderingContext;
  readonly canvas: HTMLCanvasElement;
  readonly fbo = null;
  box: Rect = { x: 0, y: 0, w: 0, h: 0 };

  /** A surface on `canvas`, or null without WebGL2 (or with too many contexts open: the browser keeps about 16). */
  static on(canvas: HTMLCanvasElement, attributes: WebGLContextAttributes = GL_ATTRIBUTES): CanvasSurface | null {
    const gl = canvas.getContext('webgl2', attributes);
    if (!gl || gl.isContextLost()) return null;
    return new CanvasSurface(canvas, gl);
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
  }

  get width() {
    return this.canvas.width;
  }

  get height() {
    return this.canvas.height;
  }

  place(width: number, height: number, box: Rect) {
    if (this.canvas.width !== width) this.canvas.width = width;
    if (this.canvas.height !== height) this.canvas.height = height;
    if (box.x !== this.box.x || box.y !== this.box.y || box.w !== this.box.w || box.h !== this.box.h) {
      this.box = { ...box };
      Object.assign(this.canvas.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px` });
    }
  }

  bind() {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
  }
}

/** A renderer's or a surface's canvas: what to listen to for a lost context. */
export const canvasOf = (target: HTMLCanvasElement | Surface): HTMLCanvasElement | null => (target instanceof HTMLCanvasElement ? target : target.canvas);

/** A surface for `target`: the surface itself, or one on a canvas (null without WebGL2). */
export function surfaceFor(target: HTMLCanvasElement | Surface, attributes?: WebGLContextAttributes): Surface | null {
  return target instanceof HTMLCanvasElement ? CanvasSurface.on(target, attributes) : target;
}

/**
 * Loses a renderer's context when it has a canvas of its own (to free the card's memory at once); in a shared context
 * the compositor's, never one renderer's.
 */
export function releaseSurface(surface: Surface) {
  if (surface.canvas) surface.gl.getExtension('WEBGL_lose_context')?.loseContext();
}
