// The faces the SGC's ramp and the gate's clamps are made of (lib/sgcRamp.ts), for a viewer who never moves: none is
// made that looks away from him. In metres. Pure.

export type V3 = readonly [number, number, number];
export type Rgb = readonly [number, number, number];

/** What a face is made of: plain steel, steel round (two tones, an even line between), the grating, a light box's pane, the floor (its shade alone). */
export const KIND = { steel: 0, round: 1, grating: 2, lamp: 3, floor: 4 } as const;
type Kind = (typeof KIND)[keyof typeof KIND];

/** Numbers a corner: its place, its way out, its colour, what it is made of. */
export const FACE_CORNER = 10;

export const hex = (c: string): Rgb => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255) as unknown as Rgb;
const minus = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const plus = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const unit = (a: V3): V3 => {
  const n = Math.hypot(...a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};

export class Faces {
  corners: number[] = [];
  triangles: number[] = [];

  /** `eye`: where they are seen from. */
  constructor(private eye: V3) {}

  private corner(p: V3, out: V3, color: Rgb, kind: Kind): number {
    this.corners.push(...p, ...out, ...color, kind);
    return this.corners.length / FACE_CORNER - 1;
  }

  /** A flat face (no hollows), its corners in order round it; `way`: the way it looks, none made if that is away, else whichever way shows. */
  face(points: readonly V3[], color: Rgb, kind: Kind = KIND.steel, way?: V3) {
    let out = way ?? unit(cross(minus(points[1]!, points[0]!), minus(points[2]!, points[0]!)));
    if (dot(out, minus(this.eye, points[0]!)) < 0) {
      if (way) return;
      out = [-out[0], -out[1], -out[2]];
    }
    const ids = points.map((p) => this.corner(p, out, color, kind));
    for (let i = 2; i < ids.length; i++) this.triangles.push(ids[0]!, ids[i - 1]!, ids[i]!);
  }

  /** A piece cut from plate: its front as given (looking at the viewer), `deep` m thick behind it. */
  prism(front: readonly V3[], deep: number, color: Rgb, side: Rgb) {
    for (const t of triangles(front)) this.face(t, color);
    const turn = Math.sign(front.reduce((sum, p, i) => sum + p[0] * front[(i + 1) % front.length]![1] - p[1] * front[(i + 1) % front.length]![0], 0));
    front.forEach((p, i) => {
      const q = front[(i + 1) % front.length]!;
      this.face([p, q, plus(q, [0, 0, -deep]), plus(p, [0, 0, -deep])], side, KIND.steel, unit([(q[1] - p[1]) * turn, (p[0] - q[0]) * turn, 0]));
    });
  }

  /** A round plate that looks at the viewer. */
  disc(at: V3, r: number, color: Rgb, sides = 28) {
    this.face(Array.from({ length: sides }, (_, j): V3 => [at[0] + r * Math.cos((j / sides) * Math.PI * 2), at[1] + r * Math.sin((j / sides) * Math.PI * 2), at[2]]), color);
  }

  /** A tube along a line of points, its ends closed; `flat`: square to the plane the line lies in. */
  tube(path: readonly V3[], r: number, color: Rgb, sides = 12, flat: V3 = [1, 0, 0]) {
    const way = path.map((_, i) => unit(minus(path[Math.min(path.length - 1, i + 1)]!, path[Math.max(0, i - 1)]!)));
    const round = (i: number, j: number): V3 => {
      const a = (j / sides) * Math.PI * 2;
      return plus(plus([0, 0, 0], flat, Math.cos(a)), cross(way[i]!, flat), Math.sin(a));
    };
    const rings = path.map((p, i) => Array.from({ length: sides }, (_, j) => this.corner(plus(p, round(i, j), r), round(i, j), color, KIND.round)));
    for (let i = 1; i < rings.length; i++)
      for (let j = 0; j < sides; j++) {
        const k = (j + 1) % sides;
        this.triangles.push(rings[i - 1]![j]!, rings[i - 1]![k]!, rings[i]![k]!, rings[i - 1]![j]!, rings[i]![k]!, rings[i]![j]!);
      }
    for (const end of [0, path.length - 1]) this.face(Array.from({ length: sides }, (_, j) => plus(path[end]!, round(end, j), r)), color, KIND.steel, end ? way[end]! : minus([0, 0, 0], way[end]!));
  }
}

/** A flat outline facing the viewer cut into triangles, ear by ear (it may have hollows). */
function triangles(points: readonly V3[]): [V3, V3, V3][] {
  const side = (a: V3, b: V3, c: V3) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
  const turn = Math.sign(points.reduce((sum, p, i) => sum + p[0] * points[(i + 1) % points.length]![1] - p[1] * points[(i + 1) % points.length]![0], 0));
  const left = [...points];
  const out: [V3, V3, V3][] = [];
  while (left.length > 3) {
    const n = left.length;
    const ear = left.findIndex((b, i) => {
      const a = left[(i + n - 1) % n]!;
      const c = left[(i + 1) % n]!;
      if (side(a, b, c) * turn <= 0) return false;
      return !left.some((p) => p !== a && p !== b && p !== c && side(a, b, p) * turn >= 0 && side(b, c, p) * turn >= 0 && side(c, a, p) * turn >= 0);
    });
    const i = Math.max(0, ear);
    out.push([left[(i + n - 1) % n]!, left[i]!, left[(i + 1) % n]!]);
    left.splice(i, 1);
  }
  out.push([left[0]!, left[1]!, left[2]!]);
  return out;
}
