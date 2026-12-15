// The scene's shader programs, compiled without holding the page (the owner's request, 2026-12-06: the first load of
// a planet froze the page while its shaders compiled, 2.7 s in Edge, 4.5 s in Floorp). Every renderer asks here for
// its programs, and draws once they are ready. Asking how a program went waits until the graphics process has done
// it (and whatever it is compiling meanwhile), so it is asked only once it is known to be done:
// - With KHR_parallel_shader_compile (Chrome, Edge) the browser compiles them aside, several at a time: each is
//   compiled at once, and `get` asks whether it is done (COMPLETION_STATUS_KHR, which never waits).
// - Without it (Firefox) they go in waves: those asked for meanwhile, up to WAVE_CHARS of sources, are compiled
//   together after the frame being drawn, a fence behind them (a WebGL2 sync object, whose status never waits); once
//   it is passed they are all read at once, nothing else compiling then, and the next wave goes after the next frame
//   (Floorp 161: 27 programs read in 3 ms of the page's time, against 3 s of waits read one by one). Meanwhile the
//   scene holds still (`compiling`, lib/glCompositor.ts): in Firefox, drawing while programs compile waits for them
//   (a frame into the canvas, and every frame of the page with it; draws into textures, the page itself).
// One program per sources per context: the scene's canvases share one context (lib/glCompositor.ts), and those that
// draw the same things (the land and the ground's passes of each GlScene) share their programs, compiled once.
// A program found in error is said in the console once, and its renderer draws nothing (`failed`).

/**
 * GLSL: an int always 0 (a uniform never set: 0 from the link on). A loop to `N + u_zero` runs N times, but the shader
 * compiler can't tell, so it keeps it a loop. For the octaves of a noise: Windows' compiler copied them out one after
 * the other, which made the clouds' shaders most of the scene's compile time (over a second in Floorp). The other loops
 * it keeps already, or they compile no faster so (and the smoke's points drew slower). Never for a loop that takes a
 * derivative (fwidth, dFdx) or reads texture(): those before it, or textureLod (on Windows the browsers make
 * derivatives 0, and texture() reads its sharpest level, in a loop with a `break` or a `continue`).
 */
// (Guarded, on lines of its own: a shader may take it from several of its parts.)
export const ZERO_GLSL = '\n#ifndef ZERO_ONCE\n#define ZERO_ONCE\nuniform highp int u_zero;\n#endif\n';

export type Program = { program: WebGLProgram; u: Record<string, WebGLUniformLocation | null> };

type Parallel = { COMPLETION_STATUS_KHR: number };

type Entry = {
  vs: string;
  fs: string;
  program: WebGLProgram | null;
  shaders: WebGLShader[];
  /** `waiting`: for its wave (without the extension); `compiling`: sent to the graphics process. */
  state: 'waiting' | 'compiling' | 'ready' | 'failed';
  value: Program | null;
  /** Run once when it is ready (its samplers' units, its constant uniforms). */
  setups: ((p: Program) => void)[];
  /** What its vertex shader gives back into a buffer, in their order (transform feedback), if anything. */
  feedback: readonly string[] | null;
  /** Not waited for: after all others, where few compile at once. */
  last: boolean;
};

/** Without the extension: programs compiled together, and the fence behind them. */
type Wave = { entries: Entry[]; sync: WebGLSync | null; since: number };

type Context = {
  parallel: Parallel | null;
  entries: Map<string, Entry>;
  /** Asked for, waiting for the next wave. */
  waiting: Entry[];
  wave: Wave | null;
  /** The next wave is to go once this task and the frame being drawn are done. */
  starting: boolean;
  /** With the extension: how many compile at once (`fewAtOnce`), those on their way, those waiting for one to be done. */
  most: number;
  running: Entry[];
  queue: Entry[];
};

const contexts = new WeakMap<WebGL2RenderingContext, Context>();

/** A wave whose fence still isn't passed after this long (ms) is read anyway, waiting if it must. */
export const WAVE_LIMIT = 10_000;
/**
 * About how much source a wave takes at most (characters; a program bigger goes alone): the scene holds still while a
 * wave compiles, some 1.5 s in Floorp on the owner's machine; fewer waves, less time between them.
 */
export const WAVE_CHARS = 24_000;

function contextOf(gl: WebGL2RenderingContext): Context {
  let c = contexts.get(gl);
  if (!c) {
    const made: Context = {
      parallel: gl.getExtension('KHR_parallel_shader_compile') as Parallel | null,
      entries: new Map(),
      waiting: [],
      wave: null,
      starting: false,
      most: Infinity,
      running: [],
      queue: [],
    };
    // A lost context takes its programs with it: made again when they are asked for once it is back (asking the
    // context whether an old one still is one could wait on the graphics process).
    (gl.canvas as EventTarget | null)?.addEventListener?.('webglcontextlost', () => {
      made.entries.clear();
      made.waiting = [];
      made.wave = null;
      [made.running, made.queue] = [[], []];
    });
    contexts.set(gl, made);
    c = made;
  }
  return c;
}

/**
 * From now on no more than `most` of the context's programs compile at once where the browser compiles aside: the longest first, so that the last is done as soon
 * as if all went together (the few longest decide it), those asked for with `last` after the others. All at once they took every core of the player's computer,
 * which froze for some fifteen seconds (Play in 3D's 62; the owner, 2026-12-15: "it doesn't freeze up the whole computer by using its maximum amount of cpu").
 */
export function fewAtOnce(gl: WebGL2RenderingContext, most: number): void {
  contextOf(gl).most = Math.max(1, most);
}
/** How many programs a computer of so many threads compiles at once, left usable meanwhile. */
export const compilesFor = (threads: number): number => Math.max(3, Math.floor(threads / 4));
/** How often those waiting are looked at, ms, besides each time one is asked about. */
const QUEUE_EVERY = 100;
/** Those done taken off, the next sent. */
function pump(gl: WebGL2RenderingContext, c: Context) {
  if (gl.isContextLost()) return;
  c.running = c.running.filter((e) => e.state === 'compiling' && !gl.getProgramParameter(e.program!, c.parallel!.COMPLETION_STATUS_KHR));
  while (c.queue.length > 0 && c.running.length < c.most) {
    c.queue.sort((a, b) => Number(a.last) - Number(b.last) || b.vs.length + b.fs.length - a.vs.length - a.fs.length);
    const e = c.queue.shift()!;
    compile(gl, e);
    c.running.push(e);
  }
}
/** The same once this task is done (all it asks for sorted together), and again while any waits. */
function soon(gl: WebGL2RenderingContext, c: Context, after = 0) {
  if (c.starting) return;
  c.starting = true;
  setTimeout(() => {
    c.starting = false;
    pump(gl, c);
    if (c.queue.length > 0) soon(gl, c, QUEUE_EVERY);
  }, after);
}

/** A program on its way: the same for every renderer of the context that asks for the same sources. */
export class ProgramRef {
  constructor(
    private gl: WebGL2RenderingContext,
    private entry: Entry,
  ) {}

  /** The program once it is compiled and linked, else null (meanwhile, never waiting). */
  get(): Program | null {
    return resolve(this.gl, contextOf(this.gl), this.entry);
  }

  /** It will never be ready: its sources did not compile or link (said in the console). */
  get failed(): boolean {
    return this.entry.state === 'failed';
  }
}

/**
 * The program of `vs` and `fs` in `gl`, on its way (compiled without waiting, at once or in the next wave), or the
 * one already made for the same sources. `setup` runs once when it is ready, with it in use (the samplers' units and
 * other uniforms that never change): the same for whoever asks for the same sources. `feedback`: what its vertex shader
 * gives back into a buffer, interleaved in that order (transform feedback: Play in 3D's grass tufts, tuner/camera/turf.ts). `last`: drawn without till it is ready,
 * compiled after the others (`fewAtOnce`).
 */
export function requestProgram(gl: WebGL2RenderingContext, vs: string, fs: string, setup?: (p: Program) => void, feedback: readonly string[] | null = null, last = false): ProgramRef {
  const c = contextOf(gl);
  const key = `${vs}\u0000${fs}${feedback ? `\u0000${feedback.join(',')}` : ''}`;
  let e = c.entries.get(key);
  if (!e) {
    e = { vs, fs, program: null, shaders: [], state: 'waiting', value: null, setups: [], feedback, last };
    c.entries.set(key, e);
    if (c.parallel && c.most === Infinity) compile(gl, e);
    else if (c.parallel) {
      c.queue.push(e);
      soon(gl, c);
    }
    else {
      c.waiting.push(e);
      nextWave(gl, c);
    }
  }
  if (setup) {
    if (e.state === 'ready') runSetup(gl, e.value!, setup);
    else if (e.state !== 'failed' && !e.setups.includes(setup)) e.setups.push(setup);
  }
  return new ProgramRef(gl, e);
}

/** Compiled and linked, without asking how it went. */
function compile(gl: WebGL2RenderingContext, e: Entry) {
  const program = gl.createProgram()!;
  e.shaders = [
    [gl.VERTEX_SHADER, e.vs],
    [gl.FRAGMENT_SHADER, e.fs],
  ].map(([type, src]) => {
    const shader = gl.createShader(type as number)!;
    gl.shaderSource(shader, src as string);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
    return shader;
  });
  if (e.feedback) gl.transformFeedbackVaryings(program, [...e.feedback], gl.INTERLEAVED_ATTRIBS);
  gl.linkProgram(program);
  e.program = program;
  e.state = 'compiling';
}

/**
 * The next wave sent once this task and the frame being drawn are done (unless one is on its way: it goes after it):
 * those asked for together go together, and the frame's canvas goes to the screen before the compiles.
 */
function nextWave(gl: WebGL2RenderingContext, c: Context) {
  if (c.wave || c.starting || c.waiting.length === 0) return;
  c.starting = true;
  setTimeout(() => {
    c.starting = false;
    startWave(gl, c);
  }, 0);
}

/** Waiting programs sent together, up to WAVE_CHARS of sources, a fence behind them. */
function startWave(gl: WebGL2RenderingContext, c: Context) {
  if (c.wave || c.waiting.length === 0 || gl.isContextLost()) return;
  const entries: Entry[] = [];
  let chars = 0;
  while (c.waiting.length > 0) {
    const size = c.waiting[0]!.vs.length + c.waiting[0]!.fs.length;
    if (entries.length > 0 && chars + size > WAVE_CHARS) break;
    entries.push(c.waiting.shift()!);
    chars += size;
  }
  for (const e of entries) compile(gl, e);
  const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
  gl.flush();
  waves.set(gl, c);
  c.wave = { entries, sync, since: performance.now() };
}

function runSetup(gl: WebGL2RenderingContext, p: Program, setup: (p: Program) => void) {
  const was = gl.getParameter(gl.CURRENT_PROGRAM) as WebGLProgram | null;
  gl.useProgram(p.program);
  setup(p);
  gl.useProgram(was);
}

function resolve(gl: WebGL2RenderingContext, c: Context, e: Entry): Program | null {
  if (e.state === 'ready') return e.value;
  if (e.state === 'failed' || gl.isContextLost()) return null;
  if (c.parallel) {
    // (Waiting for one of the few on their way to be done: `fewAtOnce`.)
    if (e.state === 'waiting' || !gl.getProgramParameter(e.program!, c.parallel.COMPLETION_STATUS_KHR)) return null;
    read(gl, e);
    return e.value;
  }
  // Whichever wave is on its way, asked about by any of its programs or those waiting after it.
  advance(gl, c);
  // (Set only once it is ready.)
  return e.value;
}

/** The wave on its way read once its fence is passed (or after WAVE_LIMIT), and the next sent. */
function advance(gl: WebGL2RenderingContext, c: Context) {
  const wave = c.wave;
  if (!wave) return;
  const passed = !wave.sync || gl.getSyncParameter(wave.sync, gl.SYNC_STATUS) === gl.SIGNALED;
  if (!passed && performance.now() - wave.since < WAVE_LIMIT) return;
  if (wave.sync) gl.deleteSync(wave.sync);
  c.wave = null;
  for (const w of wave.entries) read(gl, w);
  nextWave(gl, c);
}

/** The contexts with a wave on its way. */
const waves = new Map<WebGL2RenderingContext, Context>();

/**
 * Without the browser compiling aside: whether a wave is compiling now (one done is read first), in this context or
 * another of the page (the star system map's: lib/mapRenderers.ts). The scene holds still meanwhile, nothing drawn
 * (lib/glCompositor.ts): in Firefox drawing would wait for the compiles, whichever context they are in, and hold the page
 * until they are done.
 */
export function compiling(gl: WebGL2RenderingContext): boolean {
  if (contextOf(gl).parallel) return false;
  for (const [other, c] of waves) {
    if (!other.isContextLost()) advance(other, c);
    if (other.isContextLost() || !c.wave) waves.delete(other);
  }
  return waves.size > 0;
}

/** How it went (asked once it is done: no wait), its uniforms, its setups. */
/** The uniform blocks bound elsewhere than 0, and where (tuner/camera/torch.ts TORCH_BINDING, mounds.ts MOUNDS_BINDING, lamps.ts GATE_BINDING: this file imports none of the scene's). */
const BLOCKS: readonly (readonly [string, number])[] = [['Torch_', 1], ['Mounds_', 2], ['Gate_', 3]];
function read(gl: WebGL2RenderingContext, e: Entry) {
  const program = e.program!;
  if (!(gl.getProgramParameter(program, gl.LINK_STATUS) as boolean)) {
    e.state = 'failed';
    const logs = [...e.shaders.map((s) => gl.getShaderInfoLog(s)), gl.getProgramInfoLog(program)].filter((l) => l && l.trim());
    console.error(`A shader program did not compile: ${logs.join('\n') || 'no log'}`);
    return;
  }
  // (The uniform blocks read at a binding of their own: Play in 3D's flashlight, tuner/camera/torch.ts. A block left alone is at 0: the world's numbers.)
  for (const [name, binding] of BLOCKS) {
    const index = gl.getUniformBlockIndex(program, name);
    if (index !== gl.INVALID_INDEX) gl.uniformBlockBinding(program, index, binding);
  }
  const u: Program['u'] = {};
  const count = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) as number;
  for (let i = 0; i < count; i++) {
    const name = gl.getActiveUniform(program, i)!.name.replace(/\[0\]$/, '');
    u[name] = gl.getUniformLocation(program, name);
  }
  e.value = { program, u };
  e.state = 'ready';
  for (const s of e.setups) runSetup(gl, e.value, s);
  e.setups = [];
}

/** A program's sources. */
export type Sources = readonly [vs: string, fs: string];
/** Every program asked for in this context, its sources (the checks of how long each takes to compile: Play in 3D's landShot.sources). */
export function sourcesOf(gl: WebGL2RenderingContext): Sources[] {
  return [...contextOf(gl).entries.values()].map((e) => [e.vs, e.fs] as const);
}

/**
 * Programs that will be wanted, but not yet, made ready in the quiet once the scene shows: one at a time, the first `first` ms
 * after it began, each next one `apart` ms after the last was found ready (in Firefox the scene holds still while one compiles:
 * several short moments, spread out, not a long one as the page loads). `hurry`: all that is left, at once.
 * `step` runs on each beat the scene draws (none while one compiles in Firefox), and says when they are all ready, as long
 * after the last (what is then done with them is another such moment).
 */
export class Ahead {
  private asked: ProgramRef[] = [];
  private next: number | null = null;
  private done = false;

  constructor(
    private gl: WebGL2RenderingContext,
    private sources: readonly Sources[],
    private first: number,
    private apart: number,
  ) {}

  step(now: number, hurry: boolean): boolean {
    if (this.done) return true;
    const ask = () => this.asked.push(requestProgram(this.gl, ...this.sources[this.asked.length]!));
    if (hurry) while (this.asked.length < this.sources.length) ask();
    if (!this.asked.every((ref) => ref.get() || ref.failed)) return false;
    if (hurry) return (this.done = true);
    this.next ??= now + (this.asked.length > 0 ? this.apart : this.first);
    if (now < this.next) return false;
    this.next = null;
    if (this.asked.length === this.sources.length) return (this.done = true);
    ask();
    return false;
  }
}

/**
 * Every program in `refs` resolved, or null while one is still on its way; `failed` if one will never be ready.
 */
export function resolveAll<K extends string>(refs: Record<K, ProgramRef>): { programs: Record<K, Program> | null; failed: boolean } {
  const programs = {} as Record<K, Program>;
  let missing = false;
  let failed = false;
  for (const k of Object.keys(refs) as K[]) {
    const ref = refs[k];
    const p = ref.get();
    if (p) programs[k] = p;
    else {
      missing = true;
      if (ref.failed) failed = true;
    }
  }
  return { programs: missing ? null : programs, failed };
}
