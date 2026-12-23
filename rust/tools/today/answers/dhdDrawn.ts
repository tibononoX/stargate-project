// What today's Play in 3D tells the graphics card as it draws its DHD (web/src/tuner/camera/gateWorld.ts `GateWorld.drawDhd`): which corners, with which
// uniform numbers. `dhdDrawn/<seed>.jsonl`: a line a draw call, each uniform by its name as the card keeps it (the 32 bits of a float);
// `dhdDrawn/<seed>Cases.jsonl`: what each of the twenty drawings of that world was asked with, a seeded chance's. A world a process (main.ts): where the DHD
// stands (`DHD_AT`, its ground's height) and its keys (the planet's own symbol among them) are the page's world's, read as the modules load.
// How: `GateWorld` is not made whole. Its `drawDhd` is called on a `GateWorld` made of nothing but what `drawDhd` reads: its program, its lights (a real
// `DhdLights`, stepped once a drawing as `prepare` does, never made anew: a light on its way stays on its way), its keys' places, its foot's numbers (made
// up), anything for its symbols' picture. The card (`Card`) draws nothing and writes down what it is told.
// Its program's uniforms: every one its sources name (the third program its making asks for). The program's uniforms are forgotten before each drawing.
// `lights` false: as `draw` calls it, `strong` and `whole` worked out as there (its two lines, copied); true: as `spread` does, `strong` 0.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { DhdLights, keyPlaces } from '../../../../web/src/lib/dhd/glDhd.ts';
import type { DhdLook } from '../../../../web/src/lib/dhd/look.ts';
import { dhdMesh } from '../../../../web/src/lib/dhd/mesh.ts';
import { toWorld } from '../../../../web/src/lib/dhd/place.ts';
import type { Sources } from '../../../../web/src/lib/glProgram.ts';
import type { DhdButton } from '../../../../web/src/lib/state.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
type Made = { table: Map<string, number[]> };
type Where = { of: Made; name: string };
type Drawn = { first: number; count: number; told: [string, number[]][] };

/** The bits the card keeps of a number: a float's. */
const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);

/** A card that draws nothing: what `drawDhd` asks of a WebGL2 context, no more. */
class Card {
  readonly drawn: Drawn[] = [];
  /** Uniforms told to a place that is not the program's in use: none. */
  lost = 0;
  readonly program: Made = { table: new Map() };
  private now: Made | null = null;

  forget() {
    this.program.table.clear();
    this.drawn.length = 0;
    this.now = null;
  }
  private tell(at: Where, values: ArrayLike<number>) {
    if (at.of !== this.now) return void this.lost++;
    at.of.table.set(at.name, Array.from(values, bitsOf));
  }

  // (Any numbers, each its own.)
  readonly TRIANGLES = 1;
  readonly UNSIGNED_SHORT = 3;
  readonly TEXTURE0 = 4;
  readonly TEXTURE_2D = 5;
  useProgram = (p: Made) => void (this.now = p);
  uniform1f = (at: Where, x: number) => this.tell(at, [x]);
  uniform3f = (at: Where, x: number, y: number, z: number) => this.tell(at, [x, y, z]);
  uniform4f = (at: Where, x: number, y: number, z: number, w: number) => this.tell(at, [x, y, z, w]);
  uniform1i = (at: Where, x: number) => this.tell(at, [x]);
  uniform3fv = (at: Where, v: ArrayLike<number>) => this.tell(at, v);
  uniform4fv = (at: Where, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix4fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix4x3fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  activeTexture = () => {};
  bindTexture = () => {};
  bindVertexArray = () => {};
  /** (Its corners are numbered in 16 bits: two bytes each.) */
  drawElements = (_mode: number, count: number, _type: number, offset: number) => void this.drawn.push({ first: offset / 2, count, told: [...this.program.table].map(([name, v]) => [name, [...v]]) });
}

/** Anything else asked of it is a fault: nothing is answered by chance. */
function strict<T extends object>(of: T, what: string): T {
  return new Proxy(of, {
    get(target, key, self) {
      if (typeof key === 'string' && !(key in target)) throw new Error(`${what} was asked for ${key}, which it has not`);
      return Reflect.get(target, key, self) as unknown;
    },
  });
}

const CASES = 20;
const BUTTONS: readonly DhdButton[] = ['idle', 'active', 'next', 'disabled'];
/** The uniforms a program's sources name. */
const named = ([vs, fs]: Sources) => [...new Set([...`${vs}\n${fs}`.matchAll(/^\s*uniform\s+(?:highp\s+|mediump\s+|lowp\s+)?\w+\s+(\w+)/gm)].map((m) => m[1]!))];
const sum = (c: V3) => c[0] + c[1] + c[2];

export async function dhdDrawn(out: Out, seed: number): Promise<void> {
  const { GateWorld, DHD_AT, KEYS } = await import('../../../../web/src/tuner/camera/gateWorld.ts');
  const { GATE } = await import('../../../../web/src/tuner/camera/planet.ts');
  // Its program's sources: the third its making asks for; stopped there.
  const sources: Sources[] = [];
  try {
    new GateWorld({} as WebGL2RenderingContext, (s) => {
      if (sources.length === 3) throw new Error('enough');
      sources.push(s);
      return { p: {}, u: {} };
    }, {} as never);
  } catch (e) {
    if ((e as Error).message !== 'enough') throw e;
  }
  const card = new Card();
  const uniforms = named(sources[2]!);
  const programs = { dhd: { p: card.program, u: Object.fromEntries(uniforms.map((name) => [name, { of: card.program, name }])) } };
  const random = seededRandom(seed, 67);
  const pick = <T>(of: readonly T[]) => of[Math.floor(random() * of.length)]!;
  const v3 = (lo: number, hi: number): V3 => [lo + (hi - lo) * random(), lo + (hi - lo) * random(), lo + (hi - lo) * random()];
  const cases = out.lines(`dhdDrawn/${seed}Cases`);
  const draws = out.lines(`dhdDrawn/${seed}`);
  const { dial, solid } = dhdMesh(KEYS);
  const at = toWorld(DHD_AT, [0, 0, 0]);
  const lights = new DhdLights();
  const places = keyPlaces(KEYS);
  const keys: DhdButton[] = KEYS.map(() => 'idle');
  let beat = 5000;
  for (let k = 0; k < CASES; k++) {
    // The look: a few keys change each time, so that some are on their way up while others go down; a key held, the keyboard on one, the dome's states.
    if (k > 0) for (let n = Math.floor(4 * random()); n > 0; n--) keys[Math.floor(random() * keys.length)] = pick(BUTTONS);
    const spot = (): number | 'dome' | null => (random() < 0.4 ? null : random() < 0.2 ? 'dome' : Math.floor(random() * keys.length));
    const look = { keys: [...keys], dome: pick(['dark', 'armed', 'lit'] as const), domeNext: random() < 0.3, down: spot(), over: spot() };
    beat += k === 0 ? 0 : pick([0, 7, 16, 16, 33, 50, 100, 200, 1000]);
    const moved = lights.step(look as unknown as DhdLook, beat);
    const far = k % 5 === 4 ? 40 + 300 * random() : 0.4 + 12 * random();
    const way = v3(-1, 1);
    const long = Math.hypot(...way);
    const eye: V3 = [at[0] + (way[0] / long) * far, at[1] + (way[1] / long) * far, at[2] + (way[2] / long) * far];
    const from = v3(-1, 1);
    const light = {
      from: from.map((c) => c / Math.hypot(...from)) as V3, direct: k % 7 === 3 ? ([0, 0, 0] as V3) : v3(0, 3), ambient: k % 11 === 5 ? ([0, 0, 0] as V3) : v3(0, 0.8),
      ground: k % 4 === 1 ? undefined : v3(0, 1.5), wash: { color: [0, 0, 0] as V3, amount: 0 },
    };
    const foot = { foot: v3(0, 1), aged: v3(0, 1), moss: v3(0, 1) };
    const see = Array.from({ length: 16 }, () => 2 * random() - 1);
    const lit = k % 3 === 2;
    // (`draw`'s own two lines; `spread`'s: `strong` 0.)
    const whole = light.ambient.map((a, i) => a + light.direct[i]!);
    const strong = lit ? 0 : Math.min(1, sum(light.direct) / Math.max(1e-4, whole[0]! + whole[1]! + whole[2]!) / 0.44);
    const world = Object.assign(Object.create(GateWorld.prototype) as object, { gl: strict(card, 'the card'), programs: strict(programs, 'its programs'), symbols: {}, keys: lights, places, dhd: { vao: {} }, ...foot });
    card.forget();
    (GateWorld.prototype as unknown as { drawDhd: (...all: unknown[]) => void }).drawDhd.call(strict(world, 'the gate'), see, eye, strict(light, 'the light'), strong, whole, lit);
    if (card.drawn.length !== 1) throw new Error(`drawing ${k} drew ${card.drawn.length} times`);
    cases({
      seed, k, gate: { address: GATE.address, poo: GATE.poo }, place: { x: DHD_AT.x, y: DHD_AT.y, z: DHD_AT.z, turn: DHD_AT.turn }, at, beat, look, moved, eye, see,
      light: { from: light.from, direct: light.direct, ambient: light.ambient, ground: light.ground ?? null }, foot, lights: lit, strong, whole,
      keys: KEYS.length, dial, solid, uniforms, draws: card.drawn.length,
    });
    card.drawn.forEach((d, n) => draws({ seed, k, n, ...d }));
  }
  if (card.lost) throw new Error(`${card.lost} uniforms told to a program not in use`);
}
