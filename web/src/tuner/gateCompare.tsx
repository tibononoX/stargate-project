// The gate drawn by the graphics card (lib/glGate.ts) against the browser's own drawing of the art, pixel by pixel
// (a dev tool, not built; from the console of any page of the game in development:
// `(await import('/src/tuner/gateCompare.tsx')).compareGate({ ring: 37, lit: 5 })`). The browser's side: GateArt
// as the page renders it without the card (its SVG layers), each layer drawn by the browser as an image and its CSS
// filter applied as feColorMatrix defines it (sRGB, unpremultiplied); the card's: the gate's two layers in a
// compositor of their own, read back. A pose the art takes by CSS (the ring's angle, the lock chevron, the iris) is set
// on the browser's side by hand, as its transitions leave it.
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { GateArt } from '../features/gate/GateArt.tsx';
import { gateParts, rasterize } from '../features/gate/gateRaster.tsx';
import { gateShade, gateTint, LIGHTS_THROUGH_VEIL, type Veil } from '../lib/gateLight.ts';
import { IRIS, LOCK } from '../lib/gateMotion.ts';
import { Compositor } from '../lib/glCompositor.ts';
import { GateRenderer, frontBox, type PartName } from '../lib/glGate.ts';

/**
 * A pose: the ring's angle, lit chevrons, the lock chevron pulled in (`lock`: 0-1 of the way), the iris's angle (0 open,
 * -60 closed). `moving`: the card draws it as it does on the way (from the pictures at rest, turned or slid).
 */
export type GateCase = { size?: number; ring?: number; lit?: number; lockLit?: boolean; lock?: number; open?: boolean; iris?: number; moving?: boolean; light?: { r: number; g: number; b: number } | null; veil?: Veil | null };
export type GateDiff = { meanDiff: number; bigPct: number; maxDiff: number; drawn: number; svg: HTMLCanvasElement; gl: HTMLCanvasElement };

async function image(svg: string, size: number): Promise<HTMLCanvasElement> {
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const c = document.createElement('canvas');
    c.width = c.height = size;
    c.getContext('2d')!.drawImage(img, 0, 0, size, size);
    return c;
  } finally {
    URL.revokeObjectURL(url);
  }
}

/** The browser's gate: GateArt's SVG layers, each drawn as an image, its filter applied, laid in order. */
async function browserGate(c: Required<GateCase>): Promise<HTMLCanvasElement> {
  const holder = document.createElement('div');
  holder.style.cssText = 'position:fixed;left:-10000px;top:0;visibility:hidden';
  document.body.append(holder);
  const root = createRoot(holder);
  try {
    flushSync(() => root.render(<GateArt size={c.size} still light={c.light} veil={c.veil} show={{ chevrons: c.lit, lock: c.lockLit, open: c.open }} />));
    const svgs = [...holder.querySelectorAll('svg')];
    const defs = svgs[0]!.querySelector('defs')!.outerHTML;
    // The poses CSS gives the art (still: none of them), set by hand.
    const groups = [...holder.querySelectorAll<SVGGElement>('g')];
    const ringGroup = groups.find((g) => g.style.transitionTimingFunction.startsWith('cubic-bezier(0.12'));
    if (!ringGroup) throw new Error('no ring group');
    ringGroup.style.transform = `rotate(${c.ring}deg)`;
    // The lock chevron's moving parts (LockChev, ChevNine): the first of each pair goes up, the second down.
    for (const ms of ['400ms', '300ms']) {
      const pair = groups.filter((g) => g.style.transitionDuration === ms);
      pair.forEach((g, i) => (g.style.transform = c.lock ? `translateY(${(i % 2 === 0 ? -0.4 : 1.5) * c.lock}%)` : ''));
    }
    for (const p of holder.querySelectorAll<SVGPathElement>('.irisVisual path')) p.style.transform = `rotate(${c.iris}deg)`;
    const out = document.createElement('canvas');
    out.width = out.height = c.size;
    const ctx = out.getContext('2d')!;
    for (const svg of svgs) {
      const clone = svg.cloneNode(true) as SVGSVGElement;
      // The filter the page sets on it (or on its wrapper): its matrix, applied below.
      const filtered = (svg.style.filter || (svg.parentElement as HTMLElement).style.filter || '').match(/#([^")]+)/)?.[1];
      clone.removeAttribute('style');
      if (!clone.querySelector('defs')) clone.insertAdjacentHTML('afterbegin', defs);
      const layer = await image(new XMLSerializer().serializeToString(clone), c.size);
      if (filtered) {
        const values = holder.querySelector(`#${CSS.escape(filtered)} feColorMatrix`)!.getAttribute('values')!.split(/\s+/).map(Number);
        const lctx = layer.getContext('2d')!;
        const px = lctx.getImageData(0, 0, c.size, c.size);
        const d = px.data;
        for (let i = 0; i < d.length; i += 4) {
          if (d[i + 3] === 0) continue;
          const [r, g, b] = [d[i]! / 255, d[i + 1]! / 255, d[i + 2]! / 255];
          d[i] = Math.round(Math.min(1, Math.max(0, values[0]! * r + values[4]!)) * 255);
          d[i + 1] = Math.round(Math.min(1, Math.max(0, values[6]! * g + values[9]!)) * 255);
          d[i + 2] = Math.round(Math.min(1, Math.max(0, values[12]! * b + values[14]!)) * 255);
        }
        lctx.putImageData(px, 0, 0);
      }
      ctx.drawImage(layer, 0, 0);
    }
    return out;
  } finally {
    root.unmount();
    holder.remove();
  }
}

/** The card's gate: its renderer in a compositor of its own, every picture drawn as the game draws them, read back. */
async function cardGate(c: Required<GateCase>): Promise<HTMLCanvasElement> {
  const canvas = document.createElement('canvas');
  const compositor = Compositor.create(canvas)!;
  compositor.size(c.size, c.size, 1);
  const backHolder = document.createElement('div');
  const frontHolder = document.createElement('div');
  const back = compositor.add(backHolder);
  const front = compositor.add(frontHolder);
  const r = GateRenderer.create(back.surface, front.surface)!;
  const parts = gateParts();
  const scale = c.size / 800;
  r.setOrigins(parts);
  r.setSize(scale, 1, parts.wormhole.boxAt(0), frontBox(parts, IRIS.closed, LOCK.bottom, LOCK.top));
  const top = LOCK.top * c.lock;
  const bottom = LOCK.bottom * c.lock;
  // On the way: the pictures at rest (the ring's made for turning, twice as fine), each turned or slid by the shader.
  const at = (pose: number) => (c.moving ? 0 : pose);
  const jobs: [PartName, Parameters<typeof rasterize>[0], number, boolean?][] = [
    ['wormhole', parts.wormhole, 0],
    ['bg', parts.bg, 0],
    ['ring', parts.ring, at(c.ring), c.moving],
    ['frameBelow', parts.frameBelow, 0],
    ['lockTop', parts.lockTop, at(top)],
    ['lockBottom', parts.lockBottom, at(bottom)],
    ['frameAbove', parts.frameAbove, 0],
    ['nineTop', parts.nineTop, at(top)],
    ['nineBottom', parts.nineBottom, at(bottom)],
    ...parts.chevrons.map((p, i): [PartName, typeof p, number] => [`chevron${i}`, p, 0]),
    ...parts.blades.map((p, i): [PartName, typeof p, number] => [`blade${i}`, p, at(c.iris)]),
  ];
  for (const [name, part, pose, motion] of jobs) r.add(name, await rasterize(part, pose, motion ? scale * 2 : scale), pose, motion);
  // Its program compiled aside (lib/glProgram.ts): asked after each pause until it is ready.
  while (!r.ready) {
    if (r.failed) throw new Error('the gate program did not compile');
    await new Promise((done) => setTimeout(done, 20));
  }
  const shade = gateShade(c.light);
  r.draw({
    open: c.open,
    ring: c.ring,
    lockTop: top,
    lockBottom: bottom,
    nineTop: top,
    nineBottom: bottom,
    lit: c.lit,
    lockLit: c.lockLit,
    iris: c.iris,
    stone: gateTint(shade, c.veil),
    irisTint: gateTint(null, c.veil),
    lights: gateTint(null, c.veil, LIGHTS_THROUGH_VEIL),
  });
  compositor.composite();
  const gl = compositor.gl;
  const pixels = new Uint8Array(c.size * c.size * 4);
  gl.readPixels(0, 0, c.size, c.size, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  r.dispose();
  compositor.dispose();
  // Bottom-up rows, premultiplied: as the 2D canvas's image data.
  const out = document.createElement('canvas');
  out.width = out.height = c.size;
  const ctx = out.getContext('2d')!;
  const img = ctx.createImageData(c.size, c.size);
  for (let y = 0; y < c.size; y++)
    for (let x = 0; x < c.size; x++) {
      const s = ((c.size - 1 - y) * c.size + x) * 4;
      const d = (y * c.size + x) * 4;
      const a = pixels[s + 3]!;
      for (let k = 0; k < 3; k++) img.data[d + k] = a ? Math.round((pixels[s + k]! * 255) / a) : 0;
      img.data[d + 3] = a;
    }
  ctx.putImageData(img, 0, 0);
  return out;
}

/** The two drawings of a gate in a pose, and how far apart they are (levels of 255, over the pixels either covers). */
export async function compareGate(pose: GateCase = {}): Promise<GateDiff> {
  const c: Required<GateCase> = { size: 650, ring: 0, lit: 0, lockLit: false, lock: 0, open: false, iris: 0, moving: false, light: null, veil: null, ...pose };
  const svg = await browserGate(c);
  const gl = await cardGate(c);
  const a = svg.getContext('2d')!.getImageData(0, 0, c.size, c.size).data;
  const b = gl.getContext('2d')!.getImageData(0, 0, c.size, c.size).data;
  let sum = 0;
  let big = 0;
  let drawn = 0;
  let max = 0;
  for (let i = 0; i < a.length; i += 4) {
    if (a[i + 3] === 0 && b[i + 3] === 0) continue;
    drawn++;
    // Compared as premultiplied colour (what is seen over black), and alpha.
    let d = Math.abs(a[i + 3]! - b[i + 3]!);
    for (let k = 0; k < 3; k++) d = Math.max(d, Math.abs((a[i + k]! * a[i + 3]!) / 255 - (b[i + k]! * b[i + 3]!) / 255));
    sum += d;
    max = Math.max(max, d);
    if (d > 16) big++;
  }
  return { meanDiff: drawn ? sum / drawn : 0, bigPct: drawn ? (100 * big) / drawn : 0, maxDiff: max, drawn, svg, gl };
}

/** Several poses at once, each summed up (for the console). */
export async function sweepGate(): Promise<Record<string, { meanDiff: number; bigPct: number; maxDiff: number }>> {
  const veil: Veil = { color: { r: 150, g: 160, b: 170 }, amount: 0.4 };
  const cases: Record<string, GateCase> = {
    idle: {},
    'ring 37°': { ring: 37 },
    'ring -123.4°': { ring: -123.4 },
    'five lit': { lit: 5 },
    'locked, all lit': { lit: 8, lockLit: true, lock: 1 },
    open: { lit: 7, lockLit: true, open: true },
    'iris closed': { iris: IRIS.closed },
    'ring turning, at 37°': { ring: 37, moving: true },
    'ring turning, at -123.4°': { ring: -123.4, moving: true },
    'lock chevron on its way': { lit: 3, lockLit: true, lock: 0.37, moving: true },
    'iris on its way': { iris: -23.5, moving: true },
    'night light': { light: { r: 70, g: 80, b: 120 } },
    'fog, lit': { veil, lit: 7, lockLit: true, light: { r: 200, g: 190, b: 180 } },
  };
  const out: Record<string, { meanDiff: number; bigPct: number; maxDiff: number }> = {};
  for (const [name, c] of Object.entries(cases)) {
    const d = await compareGate(c);
    out[name] = { meanDiff: +d.meanDiff.toFixed(3), bigPct: +d.bigPct.toFixed(3), maxDiff: d.maxDiff };
  }
  return out;
}
