// Clouds of real kinds, as the sky makes them: low puffy cumulus with flat bases, towering congestus and
// cumulonimbus with their anvils, stratocumulus rolls, flat stratus, the grey nimbostratus sheet that
// brings steady rain, mackerel-sky altocumulus, high wispy cirrus, smooth lenticular lenses over
// mountains; and other worlds' own: the amber haze bands of a Titan, the faint ice cirrus of a thin
// Martian air. Each planet has a seeded set of them for its biome; the weather of the moment decides
// how much of each kind shows (fair-weather cumulus on clear days, sheets when overcast, anvils in a
// storm). Each cloud is three paths: its body, its shaded underside and its sunlit top (both clipped to
// the body when drawn). Pure.
import { normalizedGases, type Biome, type Environment, type Weather } from '@stargate/shared';

export const CLOUD_KINDS = ['cumulus', 'congestus', 'cumulonimbus', 'stratocumulus', 'altocumulus', 'cirrus', 'stratus', 'nimbostratus', 'lenticular', 'haze'] as const;
export type CloudKind = (typeof CLOUD_KINDS)[number];

export type Cloud = {
  kind: CloudKind;
  body: string;
  shade: string;
  light: string;
  /** Its box (px): the paths are drawn in 0..width, 0..height. */
  width: number;
  height: number;
  /** Where its box's top is (px), and where across the sky it starts (0..1 of its drift). */
  y: number;
  x: number;
  /** Seconds to cross the sky; 0: it does not drift (a sheet over the whole sky). */
  duration: number;
  delay: number;
  opacity: number;
  /** Its place in its kind's queue, 0..1: it shows once the weather wants more of its kind than that. */
  rank: number;
  /** Softness of its edges, px. */
  blur: number;
  /** A colour of its own: amber haze (Titan), iridescent (crystal worlds), icy blue (thin cold air). */
  tint?: 'amber' | 'iris' | 'ice';
};

/** How many of each kind a biome's sky holds (at full cloudiness, on a wide screen). */
const SKIES: Record<Biome, Partial<Record<CloudKind, number>>> = {
  forest: { cumulus: 7, stratocumulus: 3, altocumulus: 2, cirrus: 3, nimbostratus: 1, stratus: 1, cumulonimbus: 1 },
  jungle: { cumulus: 6, congestus: 4, cumulonimbus: 2, stratocumulus: 2, cirrus: 2, nimbostratus: 1, stratus: 1 },
  plains: { cumulus: 8, altocumulus: 2, cirrus: 3, cumulonimbus: 1, stratocumulus: 2, nimbostratus: 1 },
  savanna: { cumulus: 6, congestus: 3, cumulonimbus: 2, cirrus: 3, altocumulus: 1, nimbostratus: 1 },
  desert: { cirrus: 4, altocumulus: 1, cumulus: 2, cumulonimbus: 1 },
  beach: { cumulus: 9, stratocumulus: 2, cirrus: 2, cumulonimbus: 1, nimbostratus: 1, stratus: 1 },
  swamp: { stratus: 2, stratocumulus: 3, cumulus: 4, nimbostratus: 1, cumulonimbus: 1 },
  mediterranean: { cumulus: 4, cirrus: 4, altocumulus: 2, cumulonimbus: 1, nimbostratus: 1 },
  taiga: { stratocumulus: 4, cumulus: 4, altocumulus: 2, cirrus: 2, nimbostratus: 1, stratus: 1, lenticular: 1 },
  tundra: { stratus: 2, stratocumulus: 4, altocumulus: 1, cirrus: 2, nimbostratus: 1 },
  ice: { cirrus: 4, lenticular: 2, stratus: 1, stratocumulus: 2, nimbostratus: 1 },
  volcanic: { cumulus: 3, stratocumulus: 3, cumulonimbus: 1, nimbostratus: 1 },
  rocky: { cirrus: 3, lenticular: 1, altocumulus: 1 },
  crystal: { altocumulus: 4, cirrus: 3, lenticular: 1, cumulus: 2 },
  fungal: { stratus: 3, stratocumulus: 4, nimbostratus: 1, altocumulus: 1 },
  frond: { cumulus: 7, congestus: 3, cumulonimbus: 1, cirrus: 2, stratocumulus: 1 },
  lantern: { stratus: 3, stratocumulus: 3, cumulus: 2, nimbostratus: 1, altocumulus: 1 },
  heath: { stratocumulus: 5, stratus: 2, cumulus: 3, nimbostratus: 1, cirrus: 1 },
  saltflat: { cirrus: 5, altocumulus: 1, cumulus: 1, lenticular: 1 },
  geothermal: { cumulus: 4, stratocumulus: 3, altocumulus: 2, cirrus: 2, lenticular: 1, nimbostratus: 1 },
  floaters: { cumulus: 6, altocumulus: 3, cirrus: 2, stratocumulus: 1 },
  spires: { cumulus: 4, cirrus: 3, altocumulus: 2, congestus: 1 },
  // No clouds seen from under the sea or underground (a cave's shaft shows a little sky: its clouds are the decks').
  undersea: {},
  cavern: {},
  icecave: {},
};

const SHEETS: CloudKind[] = ['stratus', 'nimbostratus', 'haze'];

const f = (n: number) => Math.round(n * 10) / 10;
// Every part of a cloud is drawn clockwise: a body is many overlapping parts in one path, and with the
// nonzero fill rule two parts turning opposite ways cancel where they overlap (holes in the cloud).
const circle = (x: number, y: number, r: number) => `M${f(x - r)},${f(y)}a${f(r)},${f(r)} 0 1,1 ${f(2 * r)},0a${f(r)},${f(r)} 0 1,1 ${f(-2 * r)},0Z`;
const ellipse = (x: number, y: number, rx: number, ry: number) => `M${f(x - rx)},${f(y)}a${f(rx)},${f(ry)} 0 1,1 ${f(2 * rx)},0a${f(rx)},${f(ry)} 0 1,1 ${f(-2 * rx)},0Z`;
const rect = (x: number, y: number, w: number, h: number) => `M${f(x)},${f(y)}h${f(w)}v${f(h)}h${f(-w)}Z`;
/** A bar with round ends (a cloud's flat base, never a square corner). */
const capsule = (x: number, y: number, w: number, h: number) => {
  const r = h / 2;
  return `M${f(x + r)},${f(y)}h${f(w - 2 * r)}a${f(r)},${f(r)} 0 0,1 0,${f(h)}h${f(-(w - 2 * r))}a${f(r)},${f(r)} 0 0,1 0,${f(-h)}Z`;
};

type Shape = { body: string; shade: string; light: string; width: number; height: number };

/** Puffs along a flat base: the body of every cumuliform cloud. `tall`: how high the middle domes rise. */
function heap(w: number, h: number, random: () => number, tall = 1): Shape {
  const base = h * 0.94;
  let body = capsule(w * 0.1, base - h * 0.2, w * 0.8, h * 0.2);
  let light = '';
  const n = 5 + Math.floor(random() * 4);
  for (let i = 0; i < n; i++) {
    const t = (i + 0.5) / n;
    const bell = Math.sin(Math.PI * t);
    // Domes no wider than the cloud allows: a tall heap is a tower, not a ball.
    const r = Math.min(w * 0.17, h * (0.18 + 0.32 * bell * tall) * (0.8 + random() * 0.4));
    const x = w * (0.08 + 0.84 * t) + (random() - 0.5) * w * 0.05;
    // No dome hangs below the flat base.
    const y = Math.min(base - r, base - r * 0.7 - (random() * 0.15 + 0.1 * bell) * h * Math.min(1, tall));
    body += circle(x, y, r);
    light += circle(x - r * 0.18, y - r * 0.22, r * 0.72);
    // A second, smaller dome on top of the middle ones.
    if (bell > 0.6 && random() < 0.7) {
      const r2 = r * (0.5 + random() * 0.3);
      body += circle(x + (random() - 0.5) * r, y - r * 0.75, r2);
      light += circle(x + (random() - 0.5) * r - r2 * 0.15, y - r * 0.8, r2 * 0.75);
    }
  }
  // Under a flat base, the cloud is in its own shadow.
  const shade = rect(0, base - h * 0.34, w, h * 0.34 + 4);
  return { body, shade, light, width: w, height: h };
}

/**
 * A towering cloud: a wide base of domes, then domes stacked upward, narrowing. A cumulonimbus (`anvilTop`)
 * spreads at the top into a flat anvil against the tropopause; only its top catches the light, the rest is
 * the storm's dark grey.
 */
function tower(w: number, h: number, random: () => number, anvilTop: boolean): Shape {
  const base = h * 0.95;
  const cx = w / 2;
  let body = '';
  let light = '';
  // The base: a row of domes along the flat bottom.
  const row = 5 + Math.floor(random() * 3);
  for (let i = 0; i < row; i++) {
    const t = (i + 0.5) / row;
    const r = w * (0.1 + 0.08 * Math.sin(Math.PI * t)) * (0.85 + random() * 0.3);
    body += circle(w * (0.05 + 0.9 * t), base - r * 0.8, r);
  }
  // The column, rising to the top (to the anvil's underside).
  const columnTop = anvilTop ? h * 0.2 : h * 0.12;
  const levels = 6 + Math.floor(random() * 3);
  let x = cx;
  for (let j = 0; j < levels; j++) {
    const u = j / (levels - 1);
    const y = base - w * 0.15 - u * (base - w * 0.15 - columnTop);
    const r = w * (0.2 - 0.07 * u) * (0.85 + random() * 0.3);
    x += (random() - 0.5) * w * 0.06;
    body += circle(x - r * 0.55, y, r * 0.85) + circle(x + r * 0.5, y + r * 0.1, r * 0.8) + circle(x, y - r * 0.3, r);
    if (!anvilTop && j >= levels - 2) light += circle(x - r * 0.3, y - r * 0.55, r * 0.6);
  }
  let width = w;
  if (anvilTop) {
    const top = h * 0.03;
    const thick = h * 0.1;
    const left = -w * (0.35 + random() * 0.25);
    const right = w * (1.35 + random() * 0.35);
    body += `M${f(cx - w * 0.15)},${f(columnTop + thick)}Q${f(left + w * 0.2)},${f(top + thick * 1.1)} ${f(left)},${f(top + thick * 0.8)}L${f(left + w * 0.08)},${f(top + thick * 0.2)}Q${f(cx)},${f(top - thick * 0.25)} ${f(right)},${f(top + thick * 0.15)}L${f(right + w * 0.05)},${f(top + thick * 0.7)}Q${f(right - w * 0.3)},${f(top + thick * 1.1)} ${f(cx + w * 0.15)},${f(columnTop + thick)}Z`;
    light += `M${f(left + w * 0.08)},${f(top + thick * 0.2)}Q${f(cx)},${f(top - thick * 0.25)} ${f(right)},${f(top + thick * 0.15)}L${f(right)},${f(top + thick * 0.4)}Q${f(cx)},${f(top + thick * 0.15)} ${f(left + w * 0.1)},${f(top + thick * 0.5)}Z`;
    // Shift so the anvil's left end is inside the box.
    const dx = -left;
    const shift = (d: string) => d.replace(/([ML])(-?[\d.]+),(-?[\d.]+)/g, (_, c, px, py) => `${c}${f(Number(px) + dx)},${py}`).replace(/Q(-?[\d.]+),(-?[\d.]+) (-?[\d.]+),(-?[\d.]+)/g, (_, a1, b1, a2, b2) => `Q${f(Number(a1) + dx)},${b1} ${f(Number(a2) + dx)},${b2}`);
    body = shift(body);
    light = shift(light);
    width = right + dx + w * 0.05;
  }
  return { body, shade: rect(0, h * 0.45, width, h * 0.6), light, width, height: h };
}

/** Stratocumulus: a band of flattened lumps in rolls, with gaps of sky between some. */
function rolls(w: number, h: number, random: () => number): Shape {
  let body = '';
  let light = '';
  let x = 0;
  while (x < w) {
    const rx = h * (0.6 + random() * 0.9);
    const ry = h * (0.3 + random() * 0.18);
    const y = h * 0.55 + (random() - 0.5) * h * 0.2;
    body += ellipse(x + rx, y, rx, ry);
    light += ellipse(x + rx * 0.85, y - ry * 0.35, rx * 0.7, ry * 0.5);
    x += rx * (1.5 + random() * (random() < 0.25 ? 1.4 : 0.4));
  }
  return { body, shade: rect(0, h * 0.62, w + h * 3, h), light, width: w + h * 3, height: h };
}

/** Altocumulus: rows of small puffs (a mackerel sky), some missing. */
function mackerel(w: number, h: number, random: () => number): Shape {
  let body = '';
  let light = '';
  const rows = 3 + Math.floor(random() * 3);
  const cols = 8 + Math.floor(random() * 7);
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (random() < 0.2) continue;
      const rx = (w / cols) * (0.32 + random() * 0.15);
      const ry = (h / rows) * (0.28 + random() * 0.12);
      const x = ((c + 0.5 + (r % 2) * 0.5) * w) / (cols + 0.5) + (random() - 0.5) * rx * 0.5;
      const y = ((r + 0.5) * h) / rows + (random() - 0.5) * ry;
      // Each puff a little heap: a round middle and two smaller sides.
      body += circle(x, y - ry * 0.2, ry * 1.05) + circle(x - rx * 0.55, y + ry * 0.15, ry * 0.75) + circle(x + rx * 0.55, y + ry * 0.1, ry * 0.8);
      light += circle(x - ry * 0.25, y - ry * 0.45, ry * 0.6);
    }
  }
  return { body, shade: '', light, width: w, height: h };
}

/** Cirrus: high strands of ice crystals, swept along, hooked at their ends (mares' tails). */
function wisps(w: number, h: number, random: () => number): Shape {
  let body = '';
  const strands = 5 + Math.floor(random() * 5);
  for (let i = 0; i < strands; i++) {
    const x0 = random() * w * 0.4;
    const len = w * (0.4 + random() * 0.55);
    const y0 = h * (0.2 + random() * 0.6);
    const lift = (random() - 0.5) * h * 0.6;
    const t = h * (0.025 + random() * 0.04);
    const hook = h * (0.1 + random() * 0.15);
    const x1 = Math.min(w, x0 + len);
    body += `M${f(x0)},${f(y0)}Q${f((x0 + x1) / 2)},${f(y0 + lift - t)} ${f(x1)},${f(y0 + lift - hook)}Q${f((x0 + x1) / 2)},${f(y0 + lift + t)} ${f(x0)},${f(y0 + t * 0.5)}Z`;
  }
  return { body, shade: '', light: '', width: w, height: h };
}

/** A flat sheet (stratus near the ground, nimbostratus overhead): an undulating band, ragged below. */
function sheet(w: number, h: number, random: () => number, ragged: boolean): Shape {
  // A band with a gently undulating top (a stratus) or flat against the overcast above (nimbostratus),
  // its underside lumpy: rounded masses, and under a rain cloud ragged fragments of scud.
  const top: string[] = [];
  const steps = 24;
  for (let i = 0; i <= steps; i++) top.push(`${f((i / steps) * w)},${f(ragged ? -h * 0.2 : h * (0.15 + random() * 0.15))}`);
  let body = `M${top.join('L')}L${f(w)},${f(h * 0.6)}L0,${f(h * 0.6)}Z`;
  let shade = '';
  for (let x = 0; x < w; ) {
    const r = h * (ragged ? 0.16 + random() * 0.18 : 0.12 + random() * 0.1);
    const y = h * (0.6 + (random() - 0.3) * 0.12);
    body += ellipse(x + r, y, r * (1.2 + random() * 0.8), r);
    shade += ellipse(x + r, y + r * 0.45, r * 1.2, r * 0.6);
    x += r * (1.6 + random() * 0.8);
  }
  if (ragged) for (let i = 0; i < 12; i++) body += ellipse(random() * w, h * (0.86 + random() * 0.12), h * (0.06 + random() * 0.1), h * 0.035);
  return { body, shade, light: '', width: w, height: h };
}

/** A lenticular cloud: smooth stacked lenses, standing still over a ridge. */
function lens(w: number, h: number, random: () => number): Shape {
  let body = '';
  let light = '';
  const stack = 1 + Math.floor(random() * 3);
  for (let i = 0; i < stack; i++) {
    const lw = w * (1 - i * 0.18);
    const x0 = (w - lw) / 2 + (random() - 0.5) * w * 0.05;
    const y = h * (0.75 - i * 0.28);
    const th = h * 0.16;
    body += `M${f(x0)},${f(y)}Q${f(x0 + lw / 2)},${f(y - th * 2)} ${f(x0 + lw)},${f(y)}Q${f(x0 + lw / 2)},${f(y + th * 0.9)} ${f(x0)},${f(y)}Z`;
    light += `M${f(x0 + lw * 0.1)},${f(y - th * 0.2)}Q${f(x0 + lw / 2)},${f(y - th * 1.85)} ${f(x0 + lw * 0.9)},${f(y - th * 0.2)}Q${f(x0 + lw / 2)},${f(y - th * 0.9)} ${f(x0 + lw * 0.1)},${f(y - th * 0.2)}Z`;
  }
  return { body, shade: '', light, width: w, height: h };
}

/** Haze bands: wide soft layers of smog (a Titan's orange sky). */
function bands(w: number, h: number, random: () => number): Shape {
  let body = '';
  for (let i = 0; i < 3; i++) body += ellipse(w / 2 + (random() - 0.5) * w * 0.2, h * (0.25 + i * 0.25), w * (0.45 + random() * 0.1), h * 0.08);
  return { body, shade: '', light: '', width: w, height: h };
}

type CloudInput = { env: Environment; random: () => number; horizon: number; visible: number; scale: number; perScreen: (n: number) => number };

/**
 * A planet's clouds, all kinds its sky can hold, seeded. Low clouds are drawn smaller and flatter towards
 * the horizon (they are further away), bigger overhead; high cirrus near the top of the sky.
 */
export function buildClouds({ env, random, horizon, visible, scale, perScreen }: CloudInput): Cloud[] {
  const air = env.atmosphere;
  if (air.pressure < 0.003) return [];
  const x = normalizedGases(air);
  const titan = x.ch4 > 0.01 && air.haze > 0.3;
  const thin = air.pressure < 0.05;
  const kinds: Partial<Record<CloudKind, number>> = titan ? { haze: 3, cumulus: 2, stratus: 1 } : thin ? { cirrus: 3 } : SKIES[env.biome];
  const amount = titan ? 1 : thin ? 0.6 : 0.4 + Math.min(1.2, air.clouds * 1.4);
  const k = 0.6 + 0.4 * scale;
  const out: Cloud[] = [];
  const add = (kind: CloudKind, shape: Shape, y: number, duration: number, blur: number, opacity: number) => {
    const tint: Cloud['tint'] = titan && kind === 'haze' ? 'amber' : env.biome === 'crystal' && (kind === 'altocumulus' || kind === 'lenticular') ? 'iris' : thin ? 'ice' : undefined;
    out.push({ kind, ...shape, y, x: random(), duration, delay: -random() * duration, opacity, rank: random(), blur, ...(tint ? { tint } : {}) });
  };
  for (const [kind, count] of Object.entries(kinds) as [CloudKind, number][]) {
    const n = SHEETS.includes(kind) ? count : Math.max(count > 0 ? 1 : 0, perScreen(count * amount * 2.2));
    for (let i = 0; i < n; i++) {
      // Height in the sky: 0 at the top of the screen, 1 at the horizon.
      const low = (lo: number, hi: number) => lo + random() * (hi - lo);
      switch (kind) {
        case 'cumulus': {
          const at = low(0.3, 0.85);
          const near = 1.6 - at; // overhead: bigger; towards the horizon: smaller and flatter
          const w = (160 + random() * 180) * near * k;
          add(kind, heap(w, w * (0.42 + random() * 0.18) * (0.6 + 0.4 * near), random), horizon * at - w * 0.3, 160 + random() * 160, 1.2, 0.85 + random() * 0.15);
          break;
        }
        case 'congestus': {
          const w = (130 + random() * 120) * k;
          const h = w * (1.1 + random() * 0.5);
          add(kind, tower(w, h, random, false), horizon - h + 14 * k, 260 + random() * 200, 1.2, 0.9);
          break;
        }
        case 'cumulonimbus': {
          const w = (200 + random() * 150) * k;
          const h = w * (1.8 + random() * 0.6);
          add(kind, tower(w, h, random, true), horizon - h + 18 * k, 420 + random() * 300, 1.5, 0.95);
          break;
        }
        case 'stratocumulus': {
          const at = low(0.25, 0.75);
          const h = (36 + random() * 30) * (1.5 - at) * k;
          add(kind, rolls((500 + random() * 500) * k, h, random), horizon * at - h / 2, 220 + random() * 140, 1.5, 0.85);
          break;
        }
        case 'altocumulus': {
          const at = low(0.1, 0.5);
          add(kind, mackerel((260 + random() * 260) * k, (70 + random() * 60) * k, random), horizon * at, 300 + random() * 200, 1.2, 0.75);
          break;
        }
        case 'cirrus': {
          add(kind, wisps((320 + random() * 360) * k, (80 + random() * 90) * k, random), horizon * low(0.03, 0.4), 420 + random() * 300, 1.6, 0.55 + random() * 0.3);
          break;
        }
        case 'lenticular': {
          const w = (200 + random() * 160) * k;
          add(kind, lens(w, w * 0.3, random), horizon * low(0.3, 0.6), 0, 0.6, 0.9);
          break;
        }
        case 'stratus': {
          const h = (60 + random() * 50) * k;
          add(kind, sheet(visible * 1.6, h, random, false), horizon * low(0.55, 0.85) - h / 2, 0, 6, 0.8);
          break;
        }
        case 'nimbostratus': {
          const h = horizon * (0.45 + random() * 0.2);
          add(kind, sheet(visible * 1.6, h, random, true), -h * 0.15, 0, 4, 0.95);
          break;
        }
        case 'haze': {
          const h = (120 + random() * 120) * k;
          add(kind, bands(visible * 1.6, h, random), horizon * low(0.1, 0.7), 0, 10, 0.55);
          break;
        }
      }
    }
  }
  // Far clouds first, overhead ones last (they pass in front); sheets at the back.
  return out.sort((a, b) => (SHEETS.includes(a.kind) ? -1 : 0) - (SHEETS.includes(b.kind) ? -1 : 0) || a.y + a.height - (b.y + b.height));
}

const clamp = (v: number) => Math.min(1, Math.max(0, v));

/**
 * How much of each kind's clouds show in this weather, 0..1 (the share of them in the sky, not their
 * transparency): none in a clear sky but a rare thin cirrus or a lens over the mountains; a few cumulus
 * with few clouds; many, with mackerel skies, when scattered; stratocumulus under an overcast, with some
 * cumulus below it; the nimbostratus sheet with steady rain or snow; cumulonimbus with lightning; stratus
 * in fog. The weather's layers lead: cirrus thickening ahead of a low (`high`), the mackerel sky as it nears
 * (`mid`), the low deck and its rain (`low`), the day's cumulus building into towers (`convective`).
 */
export function cloudWeights(w: Weather): Record<CloudKind, number> {
  const wet = clamp(w.rain + w.snow);
  const c = w.cover;
  const { high, mid, low, convective } = w.layers;
  const fair = c <= 0.55 ? clamp((c - 0.08) * 2.2) : clamp(0.8 - (c - 0.55) * 1.6);
  const misty = 1 - w.fog * 0.6;
  return {
    cumulus: clamp(Math.max(fair, convective * 0.9) * (1 - wet * 0.8) * misty),
    congestus: clamp(Math.max((c - 0.4) * 1.2, convective * 1.2 - 0.35) + w.lightning) * misty,
    cumulonimbus: clamp(w.lightning * 1.3 + Math.max(0, convective - 0.8) * 1.5),
    stratocumulus: clamp(Math.max((c - 0.45) * 2, low * 0.9)) * (1 - wet * 0.3),
    altocumulus: clamp(Math.max((c - 0.25) * 1.8 * (1 - clamp((c - 0.7) * 3)), mid * (1 - clamp((low - 0.6) * 2.5)))) * (1 - wet) * (1 - w.fog),
    cirrus: clamp(Math.max(c < 0.45 ? 0.08 + c * 0.6 : 0.3 - (c - 0.45), high) * (1 - clamp((low - 0.7) * 3))),
    stratus: clamp(w.fog * 1.3 + (c > 0.85 ? 0.3 : 0)),
    nimbostratus: clamp(wet * 1.3),
    lenticular: c < 0.5 ? 0.2 + c * 0.6 : 0,
    haze: 1,
  };
}

/** How visible a cloud is under these weights: its kind's share decides whether it is in the sky, fading in at the edge. */
export function cloudShows(cloud: Cloud, weights: Record<CloudKind, number>): number {
  return cloud.opacity * clamp((weights[cloud.kind] - cloud.rank) * 6);
}
