// The flora of the alien worlds (the column forest, `fungal`; the frond forest, the lantern marsh), as SVG path data
// in px, like shapes.ts. Each returns its parts by what they are painted with: the body in the light of
// the day, its darker side, and what glows of its own (drawn again over the body, brighter at night).
// Things that could be (the owner's rule: no giant mushrooms): columns of Prototaxites, the fungus that
// stood taller than anything on Earth's early land, glowing where they rot; mushrooms of their real size,
// whose gills and caps glow as foxfire does; fronds like Earth's sea
// pens grown tall on land, glowing along their midribs and polyps; pitcher plants whose lips glow, as some
// do under ultraviolet light; stalks hung with glowing fruit.
import { circle, ellipse, f, footBack, poly } from './shapes.ts';
import { rooted, rootedAll } from './sway.ts';

/** A plant's parts: `body` lit by the day, `shade` its darker side, `glow` its own light. */
export type Parts = { body: string; shade: string; glow: string };

const join = (parts: Parts[]): Parts => ({ body: parts.map((p) => p.body).join(''), shade: parts.map((p) => p.shade).join(''), glow: parts.map((p) => p.glow).join('') });
export const mergeParts = join;

export type MushroomKind = 'parasol' | 'dome' | 'bell' | 'shelf';

/**
 * A mushroom: a stem (leaning a little, wider at its foot) and its cap, with the gills under it. `parasol`
 * tall with a wide flat cap and a ring on the stem, `dome` thick-stemmed with a round cap (a bolete),
 * `bell` slender with a conical cap (Mycena, the foxfire kind, in clusters).
 * Glowing: the gills, and spots on the cap; `glows` 0 none.
 */
export function mushroom(x: number, y: number, h: number, random: () => number, kind: MushroomKind = 'parasol', glows = 1): Parts {
  const dims = { parasol: { w: 0.055, cw: 0.78, ch: 0.17 }, dome: { w: 0.13, cw: 0.62, ch: 0.32 }, bell: { w: 0.04, cw: 0.36, ch: 0.3 }, shelf: { w: 0.1, cw: 0.5, ch: 0.2 } }[kind];
  const w = h * dims.w * (0.85 + random() * 0.3);
  const cw = h * dims.cw * (0.85 + random() * 0.3);
  const ch = h * dims.ch * (0.85 + random() * 0.3);
  const lean = (random() - 0.5) * 0.18 * h;
  const tx = x + lean;
  const rim = y - h + ch * 0.6; // the cap's rim, where the stem meets it
  const xl = tx - cw / 2;
  const xr = tx + cw / 2;
  const apex = rim - ch;
  // The stem: a bulb at its foot, thinning upwards, bent with the lean.
  const stem = `M${f(x - w * 0.9)},${f(y + 2)}C${f(x - w * 0.9)},${f(y - h * 0.08)} ${f(x - w * 0.55 + lean * 0.3)},${f(y - h * 0.4)} ${f(tx - w * 0.45)},${f(rim)}L${f(tx + w * 0.45)},${f(rim)}C${f(x + w * 0.55 + lean * 0.3)},${f(y - h * 0.4)} ${f(x + w * 0.9)},${f(y - h * 0.08)} ${f(x + w * 0.9)},${f(y + 2)}${footBack(x - w * 0.9, y + 2, x + w * 0.9, y + 2, w * 0.2)}Z`;
  let cap: string;
  if (kind === 'bell') {
    cap = `M${f(xl)},${f(rim + ch * 0.1)}C${f(xl + cw * 0.1)},${f(rim - ch * 0.5)} ${f(tx - cw * 0.18)},${f(apex)} ${f(tx)},${f(apex)}C${f(tx + cw * 0.18)},${f(apex)} ${f(xr - cw * 0.1)},${f(rim - ch * 0.5)} ${f(xr)},${f(rim + ch * 0.1)}Q${f(tx)},${f(rim - ch * 0.15)} ${f(xl)},${f(rim + ch * 0.1)}Z`;
  } else if (kind === 'dome') {
    cap = `M${f(xl)},${f(rim)}C${f(xl - cw * 0.02)},${f(apex + ch * 0.1)} ${f(tx - cw * 0.3)},${f(apex)} ${f(tx)},${f(apex)}C${f(tx + cw * 0.3)},${f(apex)} ${f(xr + cw * 0.02)},${f(apex + ch * 0.1)} ${f(xr)},${f(rim)}Q${f(tx)},${f(rim + ch * 0.12)} ${f(xl)},${f(rim)}Z`;
  } else {
    // A parasol: flat, a little domed, its rim turned down.
    cap = `M${f(xl)},${f(rim + ch * 0.2)}C${f(xl + cw * 0.06)},${f(rim - ch * 0.7)} ${f(tx - cw * 0.28)},${f(apex)} ${f(tx)},${f(apex)}C${f(tx + cw * 0.28)},${f(apex)} ${f(xr - cw * 0.06)},${f(rim - ch * 0.7)} ${f(xr)},${f(rim + ch * 0.2)}Q${f(tx)},${f(rim - ch * 0.25)} ${f(xl)},${f(rim + ch * 0.2)}Z`;
  }
  // The gills: a thin lens under the cap's rim.
  const gills = `M${f(xl + cw * 0.04)},${f(rim + ch * 0.12)}Q${f(tx)},${f(rim - ch * 0.2)} ${f(xr - cw * 0.04)},${f(rim + ch * 0.12)}Q${f(tx)},${f(rim + ch * 0.32)} ${f(xl + cw * 0.04)},${f(rim + ch * 0.12)}Z`;
  // A parasol's ring, the torn veil hanging round its stem.
  const ring = kind === 'parasol' ? ellipse(x + lean * 0.8, rim + h * 0.1, w * 1.5, w * 0.45) : '';
  let glow = '';
  if (glows > 0) {
    glow += gills;
    // Spots on the cap (scales that glow brighter), more on a big cap.
    const spots = kind === 'bell' ? 0 : 2 + Math.floor(random() * 4);
    for (let i = 0; i < spots; i++) {
      const t = (random() - 0.5) * 0.7;
      const sx = tx + t * cw;
      const sy = apex + ch * (0.25 + Math.abs(t) * 0.9 + random() * 0.15);
      glow += circle(sx, sy, Math.max(0.6, cw * (0.025 + random() * 0.025)));
    }
    // A bell glows whole, its cap paler than its stem.
    if (kind === 'bell') glow += cap;
  }
  return { body: stem + cap + ring, shade: gills, glow };
}

/**
 * A Prototaxites: the fungus that stood over Earth's land 400 million years ago, a smooth unbranched column
 * up to eight metres tall, a little swollen, rounded at the top, wider at its foot. Its shaded flank in
 * `shade`, bracket fungi on its side in the body; glowing: patches of foxfire along it (as rotting wood
 * glows) and the brackets' undersides.
 */
export function prototaxites(x: number, y: number, h: number, random: () => number, glows = 1): Parts {
  const w = h * (0.07 + random() * 0.05);
  const lean = (random() - 0.5) * 0.08 * h;
  const tx = x + lean;
  const top = y - h;
  // Its girth along it: a foot, a slight swelling, a round head.
  const half = (t: number) => w * (1 + 0.35 * Math.pow(1 - t, 4)) * (0.92 + 0.12 * Math.sin(t * 5 + w));
  const left: [number, number][] = [];
  const right: [number, number][] = [];
  for (let i = 0; i <= 10; i++) {
    const t = i / 10;
    const cx = x + lean * t * t;
    const yy = y + 2 - (h - w * 0.8) * t;
    left.push([cx - half(t), yy]);
    right.unshift([cx + half(t), yy]);
  }
  const outline = `M${left.map(([px, py]) => `${f(px)},${f(py)}`).join('L')}Q${f(tx - w)},${f(top - w * 0.15)} ${f(tx)},${f(top - w * 0.15)}Q${f(tx + w)},${f(top - w * 0.15)} ${f(right[0]![0])},${f(right[0]![1])}L${right.map(([px, py]) => `${f(px)},${f(py)}`).join('L')}${footBack(left[0]![0], left[0]![1], right[right.length - 1]![0], right[right.length - 1]![1], w * 0.25)}Z`;
  // The shaded flank: the right third of the column.
  // Its inner edge curves, as the light wraps round a cylinder.
  const flank = `M${right.map(([px, py]) => `${f(px)},${f(py)}`).join('L')}L${[...right].reverse().map(([px, py], i) => `${f(px - half(i / 10) * (0.45 + 0.15 * Math.sin(i * 1.3 + w)))},${f(py)}`).join('L')}Z`;
  let body = outline;
  let shade = flank;
  let glow = '';
  const shelves = Math.floor(random() * 3);
  for (let i = 0; i < shelves; i++) {
    const t = 0.15 + random() * 0.55;
    const side = random() < 0.5 ? -1 : 1;
    const by = y - h * t;
    const bx = x + lean * t * t + side * half(t) * 0.9;
    const bw = w * (0.9 + random() * 0.7);
    body += `M${f(bx - bw * 0.1 * side)},${f(by)}Q${f(bx + side * bw * 0.5)},${f(by - bw * 0.35)} ${f(bx + side * bw)},${f(by + bw * 0.05)}Q${f(bx + side * bw * 0.5)},${f(by + bw * 0.12)} ${f(bx - bw * 0.1 * side)},${f(by)}Z`;
    const under = `M${f(bx)},${f(by + bw * 0.04)}Q${f(bx + side * bw * 0.5)},${f(by + bw * 0.14)} ${f(bx + side * bw * 0.95)},${f(by + bw * 0.06)}Q${f(bx + side * bw * 0.5)},${f(by + bw * 0.07)} ${f(bx)},${f(by + bw * 0.04)}Z`;
    shade += under;
    if (glows > 0) glow += under;
  }
  if (glows > 0) {
    // Foxfire: a few patches where the column rots, mostly low, each a scatter of specks.
    const patches = 1 + Math.floor(random() * 3);
    for (let i = 0; i < patches; i++) {
      const t = Math.pow(random(), 1.6) * 0.7;
      const px = x + lean * t * t + (random() - 0.5) * w * 0.7;
      const py = y - h * t;
      const specks = 4 + Math.floor(random() * 6);
      for (let j = 0; j < specks; j++) {
        glow += circle(px + (random() - 0.5) * w * 0.8, py + (random() - 0.5) * w * 1.6, Math.max(0.5, w * (0.04 + random() * 0.07)));
      }
    }
  }
  return { body, shade, glow };
}

/** Three to six bell-capped mushrooms from one foot, the outer ones bent outwards. */
export function mushroomCluster(x: number, y: number, h: number, random: () => number, glows = 1): Parts {
  const n = 3 + Math.floor(random() * 4);
  const out: Parts[] = [];
  for (let i = 0; i < n; i++) {
    const t = n === 1 ? 0 : i / (n - 1) - 0.5;
    out.push(mushroom(x + t * h * 0.35, y + Math.abs(t) * 2, h * (0.55 + random() * 0.45) * (1 - Math.abs(t) * 0.5), random, 'bell', glows));
  }
  return join(out);
}

/** A puffball: a round, slightly flattened ball on the ground, with a dimple on top. */
export function puffball(x: number, y: number, r: number, random: () => number): Parts {
  const rx = r * (1 + random() * 0.3);
  const body = `M${f(x - rx)},${f(y + 1)}C${f(x - rx)},${f(y - r * 1.5)} ${f(x + rx)},${f(y - r * 1.5)} ${f(x + rx)},${f(y + 1)}${footBack(x - rx, y + 1, x + rx, y + 1, rx * 0.2)}Z`;
  return { body, shade: ellipse(x, y - r * 0.05, rx * 0.85, r * 0.18), glow: '' };
}

/**
 * Bracket fungi stepping up a stump or a fallen trunk: half-discs, the lowest widest. `glows`: their
 * undersides.
 */
export function brackets(x: number, y: number, h: number, random: () => number, glows = 1): Parts {
  const n = 2 + Math.floor(random() * 3);
  let body = '';
  let shade = '';
  for (let i = 0; i < n; i++) {
    const by = y - (i / n) * h;
    const bw = h * (0.5 - i * 0.08) * (0.8 + random() * 0.4);
    const side = i % 2 ? -1 : 1;
    const bx = x + side * bw * 0.15;
    body += `M${f(bx - bw / 2)},${f(by)}Q${f(bx)},${f(by - bw * 0.45)} ${f(bx + bw / 2)},${f(by)}Q${f(bx)},${f(by + bw * 0.08)} ${f(bx - bw / 2)},${f(by)}Z`;
    shade += `M${f(bx - bw * 0.44)},${f(by)}Q${f(bx)},${f(by + bw * 0.12)} ${f(bx + bw * 0.44)},${f(by)}Q${f(bx)},${f(by + bw * 0.03)} ${f(bx - bw * 0.44)},${f(by)}Z`;
  }
  return { body, shade, glow: glows > 0 ? shade : '' };
}

/** Threads of mycelium crossing the ground from a point, forking: to be stroked, faint. */
export function mycelium(x: number, y: number, size: number, random: () => number): string {
  let d = '';
  const branch = (bx: number, by: number, a: number, len: number, depth: number) => {
    const ex = bx + Math.cos(a) * len;
    const ey = by + Math.sin(a) * len * 0.25;
    d += `M${f(bx)},${f(by)}Q${f((bx + ex) / 2 + (random() - 0.5) * len * 0.3)},${f((by + ey) / 2)} ${f(ex)},${f(ey)}`;
    if (depth > 0) {
      branch(ex, ey, a - 0.4 - random() * 0.4, len * 0.65, depth - 1);
      branch(ex, ey, a + 0.4 + random() * 0.4, len * 0.6, depth - 1);
    }
  };
  for (let i = 0; i < 3; i++) branch(x, y, random() * Math.PI * 2, size * (0.6 + random() * 0.5), 2);
  return d;
}

export type FrondKind = 'pen' | 'whip' | 'tuft';
type Frond = { body: string; ribs: string; polyps: string };

/**
 * A frond like a sea pen grown on land: a short stalk and a long feathered blade, curving as it leans, its
 * side branches in a herringbone (`ribs`, to be stroked, reaching a little past the blade: a feathered
 * edge), its midrib among them. `pen` a feather nearly from the foot, `whip` a tall bare stem with a plume
 * at its top third, `tuft` two to four fronds fanning out from one foot. Glowing: the polyps at the ends of
 * the branches.
 */
export function frond(x: number, y: number, h: number, random: () => number, lean = 0, glows = 1, kind?: FrondKind): Frond {
  const form = kind ?? (random() < 0.55 ? 'pen' : random() < 0.6 ? 'whip' : 'tuft');
  if (form === 'tuft') {
    const n = 2 + Math.floor(random() * 3);
    const parts: Frond[] = [];
    for (let i = 0; i < n; i++) {
      const t = i / (n - 1) - 0.5;
      parts.push(frond(x + t * h * 0.08, y, h * (0.6 + random() * 0.35) * (1 - Math.abs(t) * 0.4), random, lean + t * 1.3, glows, 'pen'));
    }
    return { body: parts.map((p) => p.body).join(''), ribs: parts.map((p) => p.ribs).join(''), polyps: parts.map((p) => p.polyps).join('') };
  }
  const whip = form === 'whip';
  // The axis: a curve from the foot to the tip, bending the way it leans.
  const tx = x + lean * h * 0.4 + (random() - 0.5) * h * 0.06;
  const ty = y - h * (1 - Math.abs(lean) * 0.12);
  const cx = x + lean * h * 0.05;
  const cy = y - h * 0.55;
  const axis = (t: number): [number, number] => [(1 - t) * (1 - t) * x + 2 * t * (1 - t) * cx + t * t * tx, (1 - t) * (1 - t) * y + 2 * t * (1 - t) * cy + t * t * ty];
  const normal = (t: number): [number, number] => {
    const dx = 2 * (1 - t) * (cx - x) + 2 * t * (tx - cx);
    const dy = 2 * (1 - t) * (cy - y) + 2 * t * (ty - cy);
    const len = Math.hypot(dx, dy) || 1;
    return [-dy / len, dx / len];
  };
  const from = whip ? 0.6 + random() * 0.12 : 0.08 + random() * 0.12; // where the blade starts
  const bw = h * (whip ? 0.07 + random() * 0.04 : 0.06 + random() * 0.05);
  // Widest a third of the way up the blade, tapering to a point.
  const width = (u: number) => bw * Math.pow(Math.sin(Math.PI * Math.min(1, 0.08 + u * 0.95)), 0.7) * (1 - 0.4 * u);
  const edge = (t: number, side: number, k = 1): [number, number] => {
    const u = (t - from) / (1 - from);
    const [ax, ay] = axis(t);
    const [nx, ny] = normal(t);
    return [ax + nx * width(u) * side * k, ay + ny * width(u) * side * k];
  };
  const left: [number, number][] = [];
  const right: [number, number][] = [];
  for (let i = 0; i <= 14; i++) {
    const t = from + ((1 - from) * i) / 14;
    left.push(edge(t, -1));
    right.unshift(edge(t, 1));
  }
  const sw = Math.max(0.8, h * (whip ? 0.011 : 0.015));
  // The stalk: along the axis up to the blade.
  const stalkL: [number, number][] = [];
  const stalkR: [number, number][] = [];
  for (let i = 0; i <= 6; i++) {
    const t = (from * i) / 6;
    const [ax, ay] = axis(t);
    const [nx, ny] = normal(t);
    const k = sw * (1.3 - 0.5 * (i / 6));
    stalkL.push([ax - nx * k, ay - ny * k + (i === 0 ? 2 : 0)]);
    stalkR.unshift([ax + nx * k, ay + ny * k + (i === 0 ? 2 : 0)]);
  }
  const body = poly([...stalkL, ...stalkR]) + poly([...left, ...right]);
  let ribs = '';
  let polyps = '';
  const n = 10 + Math.floor(random() * 8);
  for (let i = 1; i < n; i++) {
    const t = from + ((1 - from) * i) / n;
    const [ax, ay] = axis(t);
    for (const side of [-1, 1]) {
      const [ex, ey] = edge(Math.min(1, t + 0.06), side, 1.12);
      ribs += `M${f(ax)},${f(ay)}L${f(ex)},${f(ey)}`;
      if (glows > 0 && random() < 0.7) polyps += circle(ex, ey, Math.max(0.5, bw * 0.08));
    }
  }
  // The midrib along the blade, with the branches. It doesn't glow: a sea pen's light is in its polyps.
  let midrib = `M${axis(from).map(f).join(',')}`;
  for (let i = 1; i <= 8; i++) midrib += `L${axis(from + ((1 - from) * i) / 8).map(f).join(',')}`;
  return rootedAll('stalk', x, y, h, { body, ribs: ribs + midrib, polyps });
}

/** A sea fan grown on land: a flat fan of forking branches, to be stroked. */
export function fan(x: number, y: number, h: number, random: () => number): string {
  let d = '';
  const grow = (bx: number, by: number, a: number, len: number, depth: number) => {
    const ex = bx + Math.sin(a) * len;
    const ey = by - Math.cos(a) * len;
    d += `M${f(bx)},${f(by)}Q${f((bx + ex) / 2 + (random() - 0.5) * len * 0.2)},${f((by + ey) / 2)} ${f(ex)},${f(ey)}`;
    if (depth > 0) {
      const spread = 0.35 + random() * 0.25;
      grow(ex, ey, a - spread, len * (0.68 + random() * 0.15), depth - 1);
      grow(ex, ey, a + spread, len * (0.68 + random() * 0.15), depth - 1);
    }
  };
  grow(x, y + 2, (random() - 0.5) * 0.2, h * 0.3, 4);
  return rooted('stalk', x, y + 2, h, d);
}

/**
 * A clump of tubes: upright, a little flared, open at the top (the dark mouths in `shade`); glowing rims.
 */
export function tubes(x: number, y: number, h: number, random: () => number, glows = 1): Parts {
  const n = 3 + Math.floor(random() * 4);
  let body = '';
  let shade = '';
  let glow = '';
  for (let i = 0; i < n; i++) {
    const t = n === 1 ? 0 : i / (n - 1) - 0.5;
    const th = h * (0.45 + random() * 0.55) * (1 - Math.abs(t) * 0.6);
    const tw = h * (0.07 + random() * 0.04);
    const cx = x + t * h * 0.5;
    const lean = t * th * 0.25;
    const top = y - th;
    body += `M${f(cx - tw * 0.8)},${f(y + 2)}C${f(cx - tw * 0.7)},${f(y - th * 0.5)} ${f(cx + lean - tw)},${f(top + th * 0.2)} ${f(cx + lean - tw * 1.2)},${f(top)}L${f(cx + lean + tw * 1.2)},${f(top)}C${f(cx + lean + tw)},${f(top + th * 0.2)} ${f(cx + tw * 0.7)},${f(y - th * 0.5)} ${f(cx + tw * 0.8)},${f(y + 2)}${footBack(cx - tw * 0.8, y + 2, cx + tw * 0.8, y + 2, tw * 0.25)}Z`;
    shade += ellipse(cx + lean, top, tw * 1.1, tw * 0.32);
    if (glows > 0) glow += `M${f(cx + lean - tw * 1.2)},${f(top)}a${f(tw * 1.2)},${f(tw * 0.36)} 0 1,0 ${f(tw * 2.4)},0a${f(tw * 1.2)},${f(tw * 0.36)} 0 1,0 ${f(-tw * 2.4)},0Z`;
  }
  return { body, shade, glow };
}

/** A barrel sponge: a squat rounded vase, ribbed (`shade`, to be stroked), its mouth dark. */
export function barrel(x: number, y: number, h: number, random: () => number): Parts {
  const w = h * (0.45 + random() * 0.25);
  const top = y - h;
  const body = `M${f(x - w * 0.35)},${f(y + 2)}C${f(x - w * 0.75)},${f(y - h * 0.3)} ${f(x - w * 0.6)},${f(top + h * 0.1)} ${f(x - w * 0.42)},${f(top)}L${f(x + w * 0.42)},${f(top)}C${f(x + w * 0.6)},${f(top + h * 0.1)} ${f(x + w * 0.75)},${f(y - h * 0.3)} ${f(x + w * 0.35)},${f(y + 2)}${footBack(x - w * 0.35, y + 2, x + w * 0.35, y + 2, w * 0.12)}Z`;
  let ribs = '';
  for (let i = 1; i < 5; i++) {
    const t = i / 5 - 0.5;
    ribs += `M${f(x + t * w * 0.7)},${f(y)}Q${f(x + t * w * 1.25)},${f(y - h * 0.5)} ${f(x + t * w * 0.85)},${f(top + 1)}`;
  }
  return { body, shade: ribs + ellipse(x, top, w * 0.4, h * 0.06), glow: '' };
}

/**
 * A lantern stalk: a tall thin stem curling over at the top like a shepherd's crook, a glowing fruit
 * hanging from the end, smaller crooks and fruit along it. `body` to be stroked (the stems, `width`),
 * the fruit in `shade` (its skin, lit by the day) and `glow`.
 */
export function lanternStalk(x: number, y: number, h: number, random: () => number, glows = 1): Parts {
  let stems = '';
  let fruit = '';
  let glow = '';
  const lean = (random() - 0.5) * 0.25;
  const crook = (sx: number, sy: number, len: number, dir: number, size: number) => {
    const tx = sx + lean * len + dir * len * 0.08;
    const ty = sy - len;
    const r = len * 0.09 * size;
    const ex = tx + dir * r * 2;
    stems += `M${f(sx)},${f(sy)}Q${f(sx + lean * len * 0.2)},${f(sy - len * 0.6)} ${f(tx)},${f(ty)}A${f(r)},${f(r)} 0 0,${dir > 0 ? 1 : 0} ${f(ex)},${f(ty + r * 0.4)}`;
    // The fruit hangs from the crook's end: a drop, narrow at its stalk.
    const fy = ty + r * 0.4;
    // A fruit the size of a hand or two, whatever the stalk's height.
    const fh = Math.min(len * 0.12, 22 + len * 0.02) * size;
    const fw = fh * 0.42;
    const drop = `M${f(ex)},${f(fy)}C${f(ex + fw * 1.3)},${f(fy + fh * 0.45)} ${f(ex + fw)},${f(fy + fh)} ${f(ex)},${f(fy + fh)}C${f(ex - fw)},${f(fy + fh)} ${f(ex - fw * 1.3)},${f(fy + fh * 0.45)} ${f(ex)},${f(fy)}Z`;
    fruit += drop;
    if (glows > 0) glow += drop;
  };
  crook(x, y + 2, h, random() < 0.5 ? -1 : 1, 1);
  const sides = Math.floor(random() * 3);
  for (let i = 0; i < sides; i++) {
    const t = 0.3 + random() * 0.35;
    const dir = i % 2 ? -1 : 1;
    crook(x + lean * h * t * 0.5, y - h * t, h * (0.3 + random() * 0.2), dir, 0.8);
  }
  return rootedAll('stalk', x, y + 2, h, { body: stems, shade: fruit, glow });
}

/**
 * A pitcher plant: a tall cup on a short foot, swelling, narrowing to its neck, a flared lip and a lid
 * held up over the mouth. Glowing: the lip (as some pitchers' do under ultraviolet light).
 */
export function pitcher(x: number, y: number, h: number, random: () => number, glows = 1): Parts {
  const w = h * (0.28 + random() * 0.1);
  const lean = (random() - 0.5) * 0.12 * h;
  const top = y - h;
  const tx = x + lean;
  const body = `M${f(x - w * 0.2)},${f(y + 2)}C${f(x - w * 0.8)},${f(y - h * 0.15)} ${f(x - w * 0.75)},${f(y - h * 0.55)} ${f(tx - w * 0.28)},${f(top + h * 0.2)}C${f(tx - w * 0.22)},${f(top + h * 0.12)} ${f(tx - w * 0.55)},${f(top + h * 0.05)} ${f(tx - w * 0.55)},${f(top)}L${f(tx + w * 0.55)},${f(top)}C${f(tx + w * 0.55)},${f(top + h * 0.05)} ${f(tx + w * 0.22)},${f(top + h * 0.12)} ${f(tx + w * 0.28)},${f(top + h * 0.2)}C${f(x + w * 0.75)},${f(y - h * 0.55)} ${f(x + w * 0.8)},${f(y - h * 0.15)} ${f(x + w * 0.2)},${f(y + 2)}${footBack(x - w * 0.2, y + 2, x + w * 0.2, y + 2, w * 0.1)}Z`;
  // The lid, raised at the back.
  const lid = `M${f(tx + w * 0.1)},${f(top)}Q${f(tx + w * 0.75)},${f(top - h * 0.22)} ${f(tx + w * 0.15)},${f(top - h * 0.3)}Q${f(tx - w * 0.2)},${f(top - h * 0.14)} ${f(tx + w * 0.1)},${f(top)}Z`;
  const mouth = ellipse(tx, top, w * 0.5, h * 0.035);
  // The lip: a ring (its inner edge turning the other way, so the mouth stays dark).
  const ring = (rx: number, ry: number, sweep: 0 | 1) => `M${f(tx - rx)},${f(top)}a${f(rx)},${f(ry)} 0 1,${sweep} ${f(2 * rx)},0a${f(rx)},${f(ry)} 0 1,${sweep} ${f(-2 * rx)},0Z`;
  const lip = ring(w * 0.58, h * 0.055, 1) + ring(w * 0.46, h * 0.032, 0);
  // Stripes down its side.
  let veins = '';
  for (let i = 0; i < 3; i++) {
    const t = (i - 1) * 0.3;
    veins += `M${f(tx + t * w)},${f(top + h * 0.08)}Q${f(x + t * w * 1.8)},${f(y - h * 0.4)} ${f(x + t * w * 0.6)},${f(y - h * 0.05)}`;
  }
  return { body: body + lid, shade: mouth + veins, glow: glows > 0 ? lip : '' };
}

/** A fiddlehead: a stalk ending in a tight spiral, to be stroked. */
export function fiddlehead(x: number, y: number, h: number, random: () => number): string {
  const dir = random() < 0.5 ? -1 : 1;
  const tx = x + dir * h * 0.12;
  const ty = y - h;
  let d = `M${f(x)},${f(y + 2)}Q${f(x - dir * h * 0.05)},${f(y - h * 0.6)} ${f(tx)},${f(ty)}`;
  // Spiral inwards: radius shrinking a quarter turn at a time.
  let r = h * 0.1;
  let cx = tx + dir * r;
  let a = Math.PI;
  for (let i = 0; i < 8; i++) {
    a += (dir * Math.PI) / 2;
    r *= 0.78;
    const px = cx + Math.cos(a) * r;
    const py = ty + Math.sin(a) * r;
    d += `L${f(px)},${f(py)}`;
    cx = cx * 0.9 + px * 0.1;
  }
  return rooted('stalk', x, y + 2, h, d);
}

/** Waves of glow along a shore line: short arcs, to be stroked (where the water moves, plankton lights). */
export function glowLap(points: [number, number][], random: () => number, every = 2): string {
  let d = '';
  for (let i = 0; i < points.length - 1; i += every) {
    if (random() < 0.35) continue;
    const [x0, y0] = points[i]!;
    const [x1, y1] = points[Math.min(points.length - 1, i + every)]!;
    d += `M${f(x0)},${f(y0)}Q${f((x0 + x1) / 2)},${f((y0 + y1) / 2 - 1.5)} ${f(x1)},${f(y1)}`;
  }
  return d;
}
