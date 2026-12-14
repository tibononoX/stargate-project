// Through his eyes, the view moves with his head (the owner's request, 2026-12-12: "head bob when moving", how much in Options > Game): not a wave made
// up, his own head as he walks, jogs, sprints and lands (lib/character/anim: people's recorded steps), so in step with his feet and what is heard of them.
// What it does about its usual place over his feet, nothing of its slow leaning; none as he stands. Pure, tested (test/cameraBob.test.ts).
type V3 = readonly [number, number, number];

/** Where his eyes are, in the average man standing straight (lib/character/anim/body.ts pointOf). */
export const EYES: V3 = [0, 1.68, 0.09];
/** Its usual place follows his head in so long, s. */
const USUAL = 0.5;
/** The further from it, the less of it, never as far as this, m (he lands from high up, his knees bent deep; a sprint swings wide). */
const MOST = 0.09;
/** How fast it comes as he sets off, and goes as he stops, a second. */
const COMES = 6;
const GOES = 3;
/** One keeps looking at the same place so far ahead as one's head moves, m; how much the view leans to the side his head goes to, radians a metre. */
const LOOKS = 6;
const LEANS = 0.12;

/** His head's place over his own (m): ahead of it, to his right as he faces, up; its usual one, how far it is from that now; how much of it shows (0 to 1). */
export type Bob = { usual: V3; off: V3; on: number };

/** His head `dt` s later at `head` (from where he stands, as he faces: ahead, to his right, up; m); `moves`: he goes somewhere, or comes down. */
export function bobbed(b: Bob | null, head: V3, moves: boolean, dt: number): Bob {
  if (!b) return { usual: head, off: [0, 0, 0], on: 0 };
  const follows = 1 - Math.exp(-dt / USUAL);
  const usual = b.usual.map((v, i) => v + (head[i]! - v) * follows) as unknown as V3;
  const off = head.map((v, i) => v - usual[i]!) as unknown as V3;
  const far = Math.hypot(...off);
  const kept = far > 0 ? (MOST * Math.tanh(far / MOST)) / far : 1;
  return { usual, off: off.map((v) => v * kept) as unknown as V3, on: b.on + ((moves ? 1 : 0) - b.on) * (1 - Math.exp(-dt * (moves ? COMES : GOES))) };
}

/** His eye's place from where he stands, as he faces: what `bobbed` is told. */
export function headFrom(eyes: V3, him: { x: number; y: number; z: number; facing: number }): V3 {
  const [dx, dz] = [eyes[0] - him.x, eyes[2] - him.z];
  const [s, c] = [Math.sin(him.facing), Math.cos(him.facing)];
  return [dx * s + dz * c, dz * s - dx * c, eyes[1] - him.y];
}

/** An eye moved with his head, `much` of it (1: as his head is); `facing`: the way he faces. */
export function bobEye<E extends { x: number; y: number; z: number; pitch: number; yaw: number }>(eye: E, b: Bob | null, facing: number, much: number): E & { roll?: number } {
  const k = b ? b.on * much : 0;
  if (!b || k < 1e-3) return eye;
  const [s, c] = [Math.sin(facing), Math.cos(facing)];
  const [ahead, right, up] = b.off.map((v) => v * k) as unknown as V3;
  const [dx, dz] = [ahead * s - right * c, ahead * c + right * s];
  // (To the view's own right.)
  const aside = dx * Math.cos(eye.yaw) - dz * Math.sin(eye.yaw);
  return { ...eye, x: eye.x + dx, y: eye.y + up, z: eye.z + dz, yaw: eye.yaw + aside / LOOKS, pitch: eye.pitch + up / LOOKS, roll: aside * LEANS };
}
