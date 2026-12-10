// The baked ground drawn by the graphics card (the owner, 2026-12-10: "when panning the globe view, the texture becomes blurry until it becomes
// clearer again"): turned by hand, the From space step was drawn by the processor at 320 pixels from its baked ground (some 40 ms a picture), then
// again at the box's own pixels a few rows a beat. Its baked ground (surfaceTexture.ts) is a cube of six faces and their smaller copies, as the
// graphics card's own cube maps are laid out (globeMap.ts `faceWay`: the map's cells are read by the shaders so, glSky360.ts): uploaded once, it is
// drawn at any size at once, each pixel between two of its copies as `Baked.sample` reads them (their bytes as they are, no light). Over it, where
// its texels are bigger than the pixels, the processor's picture still adds its finer levels once the globe is still (PlanetViewer.tsx). None where
// the browser has no WebGL2: the processor's then, as before.
import type { Lod } from '../camera/lod.ts';
import { globeRadius, type View } from './draw.ts';
import { wayOf } from './made.ts';
import type { Baked } from './surfaceTexture.ts';

const RAD = Math.PI / 180;

const VS = `#version 300 es
in vec2 a_at;
out vec2 v_px;
uniform vec2 u_size;
void main() {
  v_px = (a_at * 0.5 + 0.5) * u_size;
  gl_Position = vec4(a_at, 0.0, 1.0);
}`;

// (Pixels from the top left as draw.ts counts them; a globe's way at a pixel as wayAt finds it, a flat map's as wayOf does: made.ts.)
const FS = `#version 300 es
precision highp float;
in vec2 v_px;
out vec4 o_colour;
uniform vec2 u_size;
uniform int u_flat;
uniform float u_r;
uniform float u_lon;
uniform vec3 u_out;
uniform vec3 u_east;
uniform vec3 u_north;
uniform samplerCube u_ground;
const float RAD = 0.017453292519943295;
void main() {
  vec2 px = vec2(v_px.x, u_size.y - v_px.y);
  vec3 d;
  if (u_flat == 1) {
    float lat = (90.0 - 180.0 * px.y / u_size.y) * RAD;
    float lon = (u_lon - 180.0 + 360.0 * px.x / u_size.x) * RAD;
    d = vec3(cos(lat) * cos(lon), sin(lat), -cos(lat) * sin(lon));
  } else {
    vec2 uv = vec2(px.x - 0.5 * u_size.x, 0.5 * u_size.y - px.y) / u_r;
    float far = 1.0 - dot(uv, uv);
    if (far < 0.0) {
      o_colour = vec4(0.0);
      return;
    }
    d = u_east * uv.x + u_north * uv.y + u_out * sqrt(far);
  }
  o_colour = vec4(texture(u_ground, d).rgb, 1.0);
}`;

type GL = WebGL2RenderingContext;

export class GlobeGl {
  private readonly gl: GL | null;
  private program: WebGLProgram | null = null;
  private texture: WebGLTexture | null = null;
  private readonly loc = new Map<string, WebGLUniformLocation | null>();
  /** The baked ground its texture holds, and how many of its faces it had then. */
  private holds: { baked: Baked; count: number } | null = null;

  constructor(readonly canvas: HTMLCanvasElement) {
    this.gl = canvas.getContext('webgl2', { antialias: false, depth: false, stencil: false, premultipliedAlpha: true, preserveDrawingBuffer: true });
  }

  /** Whether it can draw this baked ground: the card there, its program compiled, all its faces come. */
  ready(baked: Baked | null): baked is Baked {
    const gl = this.gl;
    if (!gl || gl.isContextLost() || !baked || baked.count < 6) return false;
    if (!this.program && !this.compile(gl)) return false;
    if (this.holds?.baked !== baked || this.holds.count !== baked.count) this.upload(gl, baked);
    return true;
  }

  /** The baked ground at the canvas's own size (w by h pixels), as the view has it. */
  draw(view: View, w: number, h: number): void {
    const gl = this.gl!;
    if (this.canvas.width !== w || this.canvas.height !== h) [this.canvas.width, this.canvas.height] = [w, h];
    gl.viewport(0, 0, w, h);
    gl.useProgram(this.program);
    gl.uniform2f(this.at('u_size'), w, h);
    if (view.kind === 'flat') {
      gl.uniform1i(this.at('u_flat'), 1);
      gl.uniform1f(this.at('u_lon'), view.lon);
    } else {
      // (draw.ts frameOf and globeRadius.)
      const out = [Math.cos(view.lat * RAD) * Math.cos(view.lon * RAD), Math.sin(view.lat * RAD), -Math.cos(view.lat * RAD) * Math.sin(view.lon * RAD)];
      const east = [-Math.sin(view.lon * RAD), 0, -Math.cos(view.lon * RAD)];
      const north = [out[1]! * east[2]! - out[2]! * east[1]!, out[2]! * east[0]! - out[0]! * east[2]!, out[0]! * east[1]! - out[1]! * east[0]!];
      gl.uniform1i(this.at('u_flat'), 0);
      gl.uniform1f(this.at('u_r'), (Math.min(w, h) / 2) * 0.94 * (view.zoom ?? 1));
      gl.uniform3fv(this.at('u_out'), out);
      gl.uniform3fv(this.at('u_east'), east);
      gl.uniform3fv(this.at('u_north'), north);
    }
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /** Its texture and program let go. */
  close(): void {
    const gl = this.gl;
    if (!gl) return;
    if (this.texture) gl.deleteTexture(this.texture);
    if (this.program) gl.deleteProgram(this.program);
    [this.texture, this.program, this.holds] = [null, null, null];
  }

  private at(name: string) {
    if (!this.loc.has(name)) this.loc.set(name, this.gl!.getUniformLocation(this.program!, name));
    return this.loc.get(name)!;
  }

  private compile(gl: GL): boolean {
    const program = gl.createProgram()!;
    for (const [type, source] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.bindAttribLocation(program, 0, 'a_at');
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      console.warn('The globe’s program does not compile; the processor draws it:', gl.getProgramInfoLog(program));
      return false;
    }
    this.program = program;
    this.loc.clear();
    // (One triangle over the whole canvas.)
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.useProgram(program);
    gl.uniform1i(this.at('u_ground'), 0);
    return true;
  }

  private upload(gl: GL, baked: Baked) {
    if (this.texture) gl.deleteTexture(this.texture);
    const texture = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, texture);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    const levels = baked.faces[0]!.length;
    for (let f = 0; f < 6; f++)
      baked.faces[f]!.forEach((texels, level) => {
        const n = baked.side >> level;
        gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, level, gl.RGBA8, n, n, 0, gl.RGBA, gl.UNSIGNED_BYTE, texels);
      });
    // (Its smaller copies stop at some texels a side: the card told so, or the texture is incomplete.)
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MAX_LEVEL, levels - 1);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    this.texture = texture;
    this.holds = { baked, count: baked.count };
  }
}

/**
 * Whether the processor's picture would show more than the graphics card's baked one (surface.ts `colour`): where the baked ground's texels are
 * bigger than 0.6 of a pixel and a finer level is there. Asked at the view's middle, where a pixel sees the least of the ground.
 */
export function finerThanBaked(view: View, w: number, h: number, baked: Baked | null, lod: Pick<Lod, 'finest'> | null): boolean {
  if (!baked || !lod) return false;
  const middle = view.kind === 'flat' ? wayOf(0, view.lon) : wayOf(view.lat, view.lon);
  const pixel = view.kind === 'flat' ? (2 * Math.PI) / w : 1 / globeRadius(w, h, view.zoom);
  return baked.texelAt(middle) > 0.6 * pixel && lod.finest(middle) > 0;
}
