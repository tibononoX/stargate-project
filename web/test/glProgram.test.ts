// The scene's shader programs compiled without holding the page (lib/glProgram.ts), on a fake WebGL2 context that
// says when each program and each fence is done and counts what the page would have waited on.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Ahead, compilesFor, compiling, fewAtOnce, requestProgram, resolveAll, WAVE_CHARS, WAVE_LIMIT, type Program } from '../src/lib/glProgram.ts';
import { TORCH_BINDING } from '../src/tuner/camera/torch.ts';

type FakeProgram = { id: number; shaders: string[]; done: boolean; ok: boolean };
type FakeSync = { signaled: boolean; deleted: boolean };

class FakeGl {
  static count = 0;
  readonly VERTEX_SHADER = 1;
  readonly FRAGMENT_SHADER = 2;
  readonly LINK_STATUS = 3;
  readonly ACTIVE_UNIFORMS = 4;
  readonly CURRENT_PROGRAM = 5;
  readonly SYNC_GPU_COMMANDS_COMPLETE = 6;
  readonly SYNC_STATUS = 7;
  readonly SIGNALED = 8;
  readonly UNSIGNALED = 9;
  readonly canvas = new EventTarget();
  programs: FakeProgram[] = [];
  syncs: FakeSync[] = [];
  /** How many times the page asked whether a program linked (each waits while the graphics process is busy). */
  linkQueries = 0;
  current: FakeProgram | null = null;
  uniforms: [number, string, number][] = [];
  lost = false;
  constructor(private parallel: boolean) {}
  getExtension(name: string) {
    return name === 'KHR_parallel_shader_compile' && this.parallel ? { COMPLETION_STATUS_KHR: 99 } : null;
  }
  createProgram(): FakeProgram {
    const p = { id: ++FakeGl.count, shaders: [] as string[], done: false, ok: true };
    this.programs.push(p);
    return p;
  }
  createShader(type: number) {
    return { type, src: '' };
  }
  shaderSource(s: { src: string }, src: string) {
    s.src = src;
  }
  compileShader() {}
  attachShader(p: FakeProgram, s: { src: string }) {
    p.shaders.push(s.src);
  }
  readonly INTERLEAVED_ATTRIBS = 10;
  readonly INVALID_INDEX = 0xffffffff;
  /** Its uniform blocks (a fragment shader whose source names one has it), and where each program's were bound. */
  bindings: [FakeProgram, string, number][] = [];
  getUniformBlockIndex(p: FakeProgram, name: string) {
    return p.shaders.some((s) => s.includes(`uniform ${name}`)) ? 3 : this.INVALID_INDEX;
  }
  uniformBlockBinding(p: FakeProgram, index: number, binding: number) {
    this.bindings.push([p, index === 3 ? 'block' : '?', binding]);
  }
  linkProgram() {}
  /** What each program was asked to give back, before it was linked. */
  feedbacks = new Map<FakeProgram, readonly string[]>();
  transformFeedbackVaryings(p: FakeProgram, names: readonly string[]) {
    this.feedbacks.set(p, names);
  }
  fenceSync(): FakeSync {
    const s = { signaled: false, deleted: false };
    this.syncs.push(s);
    return s;
  }
  getSyncParameter(s: FakeSync, name: number) {
    return name === this.SYNC_STATUS ? (s.signaled ? this.SIGNALED : this.UNSIGNALED) : null;
  }
  deleteSync(s: FakeSync) {
    s.deleted = true;
  }
  flush() {}
  getProgramParameter(p: FakeProgram, name: number) {
    if (name === 99) return p.done;
    if (name === this.LINK_STATUS) {
      this.linkQueries++;
      p.done = true;
      return p.ok;
    }
    if (name === this.ACTIVE_UNIFORMS) return 2;
    return null;
  }
  getActiveUniform(_: FakeProgram, i: number) {
    return { name: ['u_box', 'u_list[0]'][i] };
  }
  getUniformLocation(p: FakeProgram, name: string) {
    return { program: p.id, name };
  }
  getShaderInfoLog() {
    return 'ERROR: 0:1: oops';
  }
  getProgramInfoLog() {
    return '';
  }
  getParameter(name: number) {
    return name === this.CURRENT_PROGRAM ? this.current : null;
  }
  useProgram(p: FakeProgram | null) {
    this.current = p;
  }
  uniform1i(loc: { program: number; name: string }, v: number) {
    this.uniforms.push([loc.program, loc.name, v]);
  }
  isContextLost() {
    return this.lost;
  }
}

const fakes: FakeGl[] = [];
/** The fake, and it as the context the helper takes. */
const fake = (parallel: boolean): [FakeGl, WebGL2RenderingContext] => {
  const f = new FakeGl(parallel);
  fakes.push(f);
  return [f, f as unknown as WebGL2RenderingContext];
};
/** This task and its frame done: a wave asked for goes. */
const endOfTask = () => new Promise((done) => setTimeout(done, 0));
let clock = 1000;

beforeEach(() => {
  clock += 1000;
  vi.spyOn(performance, 'now').mockImplementation(() => clock);
});
afterEach(() => {
  // (A wave one test leaves on its way would hold the next one's canvas.)
  for (const f of fakes.splice(0)) f.lost = true;
  vi.restoreAllMocks();
});

describe('programs wanted later', () => {
  const sources = [['vs', 'a'], ['vs', 'b'], ['vs', 'c']] as const;

  it('are made ready one at a time once the scene has settled, each a while after the last was ready', async () => {
    // (Firefox: in waves, the scene held still while one compiles.)
    const [f, gl] = fake(false);
    const ahead = new Ahead(gl, sources, 8000, 1500);
    const at = async (ms: number) => {
      ahead.step(ms, false);
      await endOfTask();
      return f.programs.length;
    };
    expect([await at(0), await at(7999), await at(8000), await at(8100)]).toEqual([0, 0, 1, 1]);
    // (The scene holds still while it compiles: nothing asked meanwhile, however long, then ready at the next beat.)
    f.syncs[0]!.signaled = true;
    expect([await at(20_000), await at(21_499), await at(21_500)]).toEqual([1, 1, 2]);
    // One that fails holds none back.
    f.programs[1]!.ok = false;
    vi.spyOn(console, 'error').mockImplementation(() => undefined);
    f.syncs[1]!.signaled = true;
    expect([await at(40_000), await at(41_500), await at(60_000)]).toEqual([2, 3, 3]);
    f.syncs[2]!.signaled = true;
    expect([60_100, 61_500, 61_600, 61_700].map((ms) => ahead.step(ms, false))).toEqual([false, false, true, true]);
  });

  it('are all asked for at once when they are wanted before, none twice', async () => {
    const [f, gl] = fake(true);
    const ahead = new Ahead(gl, sources, 8000, 1500);
    ahead.step(0, false);
    ahead.step(8000, false);
    expect(f.programs).toHaveLength(1);
    ahead.step(8100, true);
    ahead.step(8200, true);
    expect(f.programs.map((p) => p.shaders[1])).toEqual(['a', 'b', 'c']);
    expect(ahead.step(8300, true)).toBe(false);
    for (const p of f.programs) p.done = true;
    expect(ahead.step(8400, true)).toBe(true);
  });
});

describe('the scene’s shader programs, compiled aside', () => {
  it('compiles each pair of sources once per context, shared by every renderer that asks for it', () => {
    const [f, gl] = fake(true);
    const a = requestProgram(gl, 'vs', 'fs');
    const b = requestProgram(gl, 'vs', 'fs');
    requestProgram(gl, 'vs', 'other');
    expect(f.programs).toHaveLength(2);
    expect(f.programs[0]!.shaders).toEqual(['vs', 'fs']);
    f.programs[0]!.done = true;
    expect(a.get()!.program).toBe(b.get()!.program);
    // Another context makes its own.
    const [g, other] = fake(true);
    requestProgram(other, 'vs', 'fs');
    expect(g.programs).toHaveLength(1);
  });

  it("binds Play in 3D's flashlight's block where it is written (tuner/camera/torch.ts), and no other program's", () => {
    const [f, gl] = fake(true);
    const lit = requestProgram(gl, 'vs', 'layout(std140) uniform Torch_ { vec4 torchAt_; };');
    const plain = requestProgram(gl, 'vs', 'fs');
    for (const p of f.programs) p.done = true;
    expect(lit.get() && plain.get()).toBeTruthy();
    expect(f.bindings.map(([p, what, at]) => [f.programs.indexOf(p), what, at])).toEqual([[0, 'block', TORCH_BINDING]]);
  });

  it('keeps programs that give their vertices back apart from the same sources that do not, told so before they are linked', () => {
    const [f, gl] = fake(true);
    const plain = requestProgram(gl, 'tuft', 'none');
    const back = requestProgram(gl, 'tuft', 'none', undefined, ['t_root', 't_look']);
    expect(f.programs.length).toBe(2);
    expect([...f.feedbacks.values()]).toEqual([['t_root', 't_look']]);
    // (The same asked for again: the one already made.)
    requestProgram(gl, 'tuft', 'none', undefined, ['t_root', 't_look']);
    expect(f.programs.length).toBe(2);
    expect(plain.failed || back.failed).toBe(false);
  });
  it('with the browser compiling aside, gives one out only once it is done, never asking before (which would wait)', () => {
    const [f, gl] = fake(true);
    const setup = vi.fn((p: Program) => f.uniform1i(p.u.u_box as unknown as { program: number; name: string }, 3));
    const was = f.createProgram();
    f.useProgram(was);
    const ref = requestProgram(gl, 'vs', 'fs', setup);
    expect(ref.get()).toBeNull();
    expect(f.linkQueries).toBe(0);
    expect(setup).not.toHaveBeenCalled();
    f.programs[1]!.done = true;
    const p = ref.get()!;
    expect(Object.keys(p.u)).toEqual(['u_box', 'u_list']);
    // Its constant uniforms set once, with it in use, the program in use before given back.
    expect(setup).toHaveBeenCalledTimes(1);
    expect(f.uniforms).toEqual([[(p.program as unknown as FakeProgram).id, 'u_box', 3]]);
    expect(f.current).toBe(was);
    ref.get();
    expect(setup).toHaveBeenCalledTimes(1);
    // Asked for again once ready: the setup of the one who asks runs at once.
    const later = vi.fn();
    requestProgram(gl, 'vs', 'fs', later);
    expect(later).toHaveBeenCalledTimes(1);
  });

  it('without that, compiles those asked for together behind a fence, read only once it is passed', async () => {
    const [f, gl] = fake(false);
    const refs = { a: requestProgram(gl, 'vs', 'a'), b: requestProgram(gl, 'vs', 'b') };
    // Sent once the task (and its frame) is done: what the rest of the scene asks for meanwhile goes with them.
    expect(f.programs).toHaveLength(0);
    expect(resolveAll(refs).programs).toBeNull();
    expect(compiling(gl)).toBe(false);
    await endOfTask();
    expect(f.programs.map((p) => p.shaders[1])).toEqual(['a', 'b']);
    expect(f.syncs).toHaveLength(1);
    // On their way: never asked how they went (that would wait for the graphics process); the canvas holds still.
    expect(resolveAll(refs).programs).toBeNull();
    expect(compiling(gl)).toBe(true);
    expect(f.linkQueries).toBe(0);
    // One asked for meanwhile waits for the next wave: nothing new compiling while the first is read.
    const c = requestProgram(gl, 'vs', 'c');
    await endOfTask();
    expect(f.programs).toHaveLength(2);
    // The fence passed: asking about any program reads the whole wave; the next goes after the frame drawn with it.
    f.syncs[0]!.signaled = true;
    expect(c.get()).toBeNull();
    expect(f.linkQueries).toBe(2);
    expect(f.syncs[0]!.deleted).toBe(true);
    expect(Object.keys(resolveAll(refs).programs!)).toEqual(['a', 'b']);
    expect(compiling(gl)).toBe(false);
    expect(f.programs).toHaveLength(2);
    await endOfTask();
    expect(f.programs).toHaveLength(3);
    expect(f.syncs).toHaveLength(2);
    expect(c.get()).toBeNull();
    f.syncs[1]!.signaled = true;
    expect(compiling(gl)).toBe(false);
    expect(c.get()).not.toBeNull();
    expect(f.linkQueries).toBe(3);
  });

  it('sends a wave of about WAVE_CHARS of sources at most, a bigger program alone', async () => {
    const [f, gl] = fake(false);
    const third = Math.floor(WAVE_CHARS / 3);
    requestProgram(gl, 'vs', 'a'.repeat(third));
    requestProgram(gl, 'vs', 'b'.repeat(third));
    requestProgram(gl, 'vs', 'c'.repeat(third));
    requestProgram(gl, 'vs', 'd'.repeat(WAVE_CHARS * 2));
    await endOfTask();
    // Two thirds and their vertex shaders, then the third would pass the limit.
    expect(f.programs).toHaveLength(2);
    // (The scene's canvas asks each frame whether one is compiling: that reads one done.)
    f.syncs[0]!.signaled = true;
    expect(compiling(gl)).toBe(false);
    await endOfTask();
    expect(f.programs).toHaveLength(3);
    f.syncs[1]!.signaled = true;
    expect(compiling(gl)).toBe(false);
    await endOfTask();
    expect(f.programs).toHaveLength(4);
    expect(f.programs[3]!.shaders[1]).toHaveLength(WAVE_CHARS * 2);
  });

  it('holds every canvas of the page while one compiles (in Firefox they share the graphics process), till its context is lost', async () => {
    const [, scene] = fake(false);
    const [map, mapGl] = fake(false);
    requestProgram(mapGl, 'vs', 'fs');
    await endOfTask();
    expect(compiling(scene)).toBe(true);
    map.syncs[0]!.signaled = true;
    expect(compiling(scene)).toBe(false);
    requestProgram(mapGl, 'vs', 'another');
    await endOfTask();
    expect(compiling(scene)).toBe(true);
    map.lost = true;
    expect(compiling(scene)).toBe(false);
  });

  it('never holds the canvas where the browser compiles aside', () => {
    const [, gl] = fake(true);
    requestProgram(gl, 'vs', 'fs');
    expect(compiling(gl)).toBe(false);
  });

  it('reads a wave whose fence never says it is passed after WAVE_LIMIT', async () => {
    const [f, gl] = fake(false);
    const ref = requestProgram(gl, 'vs', 'slow');
    await endOfTask();
    clock += WAVE_LIMIT - 1;
    expect(ref.get()).toBeNull();
    clock += 1;
    expect(ref.get()).not.toBeNull();
    expect(f.linkQueries).toBe(1);
  });

  it('says a program that will not compile in the console once, and never gives it out', () => {
    const [f, gl] = fake(true);
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    const ref = requestProgram(gl, 'vs', 'broken');
    f.programs[0]!.done = true;
    f.programs[0]!.ok = false;
    expect(ref.get()).toBeNull();
    expect(ref.failed).toBe(true);
    expect(ref.get()).toBeNull();
    expect(error).toHaveBeenCalledTimes(1);
    expect(String(error.mock.calls[0]![0])).toContain('oops');
    expect(resolveAll({ ref }).failed).toBe(true);
  });

  it.each([
    ['compiling aside', true],
    ['in waves', false],
  ])('gives nothing out while its context is lost, and makes the programs again once it is back (%s)', async (_, parallel) => {
    const [f, gl] = fake(parallel);
    const ref = requestProgram(gl, 'vs', 'fs');
    await endOfTask();
    f.lost = true;
    f.canvas.dispatchEvent(new Event('webglcontextlost'));
    f.programs[0]!.done = true;
    for (const s of f.syncs) s.signaled = true;
    expect(ref.get()).toBeNull();
    f.lost = false;
    const again = requestProgram(gl, 'vs', 'fs');
    await endOfTask();
    expect(f.programs).toHaveLength(2);
    f.programs[1]!.done = true;
    for (const s of f.syncs) s.signaled = true;
    expect(again.get()).not.toBeNull();
  });
});

describe('a few programs at once (the owner: "it doesn\'t freeze up the whole computer by using its maximum amount of cpu")', () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());
  it('sends the longest first, so many at a time, the next as one is done; those drawn without meanwhile after the others', () => {
    const gl = new FakeGl(true);
    const g = gl as unknown as WebGL2RenderingContext;
    fewAtOnce(g, 2);
    const body = (n: number) => 'x'.repeat(n);
    const last = requestProgram(g, 'v', body(900), undefined, null, true);
    const refs = [10, 500, 40, 300].map((n) => requestProgram(g, 'v', body(n)));
    const sent = () => gl.programs.map((p) => p.shaders[1]!.length);
    // (None before the task is done: all it asks for sorted together.)
    expect(sent()).toEqual([]);
    expect(refs[0]!.get()).toBeNull();
    vi.advanceTimersByTime(1);
    expect(sent()).toEqual([500, 300]);
    vi.advanceTimersByTime(1000);
    expect(sent()).toEqual([500, 300]);
    gl.programs[0]!.done = true;
    vi.advanceTimersByTime(150);
    expect(sent()).toEqual([500, 300, 40]);
    expect(refs[1]!.get()).not.toBeNull();
    for (let i = 0; i < 5; i++) {
      gl.programs.forEach((p) => (p.done = true));
      vi.advanceTimersByTime(150);
    }
    expect(sent()).toEqual([500, 300, 40, 10, 900]);
    expect([...refs, last].every((r) => r.get() !== null)).toBe(true);
  });
  it('leaves most of a computer\'s threads free', () => {
    expect([4, 8, 16, 32].map(compilesFor)).toEqual([3, 3, 4, 8]);
  });
});
