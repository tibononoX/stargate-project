// The planet's quadtree drawn over Play in 3D's view (docs/PLANET_TERRAIN_PLAN.md phase 1: "in the browser, the nodes' outlines over the land"): the
// nodes it would draw for the eye where it is, each quarter's outline on the ground, coloured by its depth. A debug view, never kept; its outlines
// worked out once a node is chosen, only projected each beat.
import { flatAt, globeHeight, frameAt, outOf, planet, RADIUS, wayTo, type V3 } from './globe.ts';
import { onMap } from './globeMap.ts';
import { boundsOf, GRID, LEAF, MapBounds, TERRAIN_DEFAULTS, rangesOf, selected, wayAt, type Culling, type Node, type TerrainLod } from './quadtree.ts';

/** What the relief may add over the map, m, until each node's own is worked out (phase 2). */
const LIFT = [-1500, 4000] as const;
/** Points along each edge of a quarter. */
const ALONG = 6;

export type NodesEye = { x: number; y: number; z: number; yaw: number; pitch: number; level: number; roll?: number };

export class NodesView {
  private bounds: MapBounds | null = null;
  /** Each quarter's outline, in the gate's land's frame (m from the planet's middle), by its node and quarter. */
  private outlines = new Map<string, { depth: number; points: V3[] }>();
  /** What was drawn last: how many nodes and quarters. */
  counts = { nodes: 0, quarters: 0 };

  /** The way of the gate's land (its frame) to the map's, and back. */
  private toMap(d: V3): V3 {
    return onMap(planet().turn, d);
  }
  private fromMap(q: V3): V3 {
    const t = planet().turn;
    return [0, 1, 2].map((k) => t[3 * k]! * q[0] + t[3 * k + 1]! * q[1] + t[3 * k + 2]! * q[2]) as unknown as V3;
  }

  /** Drawn on a 2D canvas the size of the view (CSS pixels), for an eye in the gate's land (as glTrial.ts has it), its focal length, m. */
  draw(ctx: CanvasRenderingContext2D, eye: NodesEye, width: number, height: number, focal: number, lod: TerrainLod = TERRAIN_DEFAULTS) {
    const p = planet();
    this.bounds ??= boundsOf(p.map);
    const bounds = this.bounds;
    // (The map's sphere: its sea's; the gate's land's heights over the gate's ground, its sea under it.)
    const radius = RADIUS + p.sea;
    const up = wayTo(eye.x, eye.z);
    const eyeAt: V3 = [up[0] * (RADIUS + eye.y), up[1] * (RADIUS + eye.y), up[2] * (RADIUS + eye.y)];
    const ground = globeHeight(eye.x, eye.z) - p.sea;
    const cull: Culling = { heights: (n) => [bounds.of(n).low + LIFT[0], bounds.of(n).high + LIFT[1]], lowest: bounds.lowest + LIFT[0] };
    const drawn = selected(this.toMap(eyeAt), radius, ground, rangesOf(radius, lod), cull);
    this.counts = { nodes: drawn.length, quarters: drawn.reduce((s, x) => s + [1, 2, 4, 8].filter((b) => x.quarters & b).length, 0) };
    // (The eye's own axes, as glTrial.ts draw has them, in the land's frame there.)
    const frame = frameAt(up);
    const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
    const [sa, ca] = [Math.sin(eye.yaw), Math.cos(eye.yaw)];
    const [right0, up0] = [[ca, 0, -sa], [-sa * s, c, -ca * s]];
    const [cr, sr] = [Math.cos(eye.roll ?? 0), Math.sin(eye.roll ?? 0)];
    const axes = [right0.map((v, i) => v * cr - up0[i]! * sr), up0.map((v, i) => v * cr + right0[i]! * sr), [sa * c, s, ca * c]];
    const project = (q: V3): [number, number] | null => {
      const local = outOf(frame, [q[0] - eyeAt[0], q[1] - eyeAt[1], q[2] - eyeAt[2]]);
      const [vx, vy, vz] = axes.map((a) => a[0]! * local[0] + a[1]! * local[1] + a[2]! * local[2]) as [number, number, number];
      if (vz > -0.5) return null;
      return [width / 2 + (focal * vx) / -vz, height / 2 - (focal * vy) / -vz - (1 - 2 * eye.level) * (height / 2)];
    };
    const seen = new Set<string>();
    ctx.clearRect(0, 0, width, height);
    ctx.lineWidth = 1;
    for (const { node, quarters } of drawn)
      for (let q = 0; q < 4; q++) {
        if (!(quarters & (1 << q))) continue;
        const id = `${node.face},${node.depth},${node.i},${node.j},${q}`;
        seen.add(id);
        let outline = this.outlines.get(id);
        if (!outline) this.outlines.set(id, (outline = this.outline(node, q)));
        ctx.strokeStyle = `hsla(${(node.depth / LEAF) * 300}, 90%, 60%, 0.8)`;
        ctx.beginPath();
        let open = false;
        for (const point of outline.points) {
          const at = project(point);
          if (!at) {
            open = false;
            continue;
          }
          if (open) ctx.lineTo(...at);
          else ctx.moveTo(...at);
          open = true;
        }
        ctx.stroke();
      }
    // (Those no longer drawn let go once there are many.)
    if (this.outlines.size > 4 * seen.size + 2000) for (const id of [...this.outlines.keys()]) if (!seen.has(id)) this.outlines.delete(id);
  }

  /** A quarter's outline on the ground, a little over it, in the gate's land's frame. */
  private outline(n: Node, q: number): { depth: number; points: V3[] } {
    const [a0, b0] = [(q & 1) * (GRID / 2), (q >> 1) * (GRID / 2)];
    const h = GRID / 2;
    const corners = [[a0, b0], [a0 + h, b0], [a0 + h, b0 + h], [a0, b0 + h], [a0, b0]] as const;
    const points: V3[] = [];
    for (let k = 0; k < 4; k++)
      for (let m = 0; m < ALONG; m++) {
        const [a, b] = [corners[k]![0] + ((corners[k + 1]![0] - corners[k]![0]) * m) / ALONG, corners[k]![1] + ((corners[k + 1]![1] - corners[k]![1]) * m) / ALONG];
        const d = this.fromMap(wayAt(n, a, b));
        const { x, z } = flatAt(d);
        const r = RADIUS + globeHeight(x, z) + 3;
        points.push([d[0] * r, d[1] * r, d[2] * r]);
      }
    points.push(points[0]!);
    return { depth: n.depth, points };
  }
}
