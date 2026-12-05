// The WebGL2 land against the SVG land, pixel by pixel (a dev tool, not built; from the console of web/land.html:
// `(await import('/src/tuner/glCompare.ts')).sweep()`): each biome and variant loaded in a frame as the gallery draws
// it with SVG, its layers drawn again by lib/glLand.ts from the same shapes and colours, the two compared. Edges
// differ a little (the browser's SVG covers a pixel exactly, the card with four samples): the mean stays near 1-2
// levels in 255; a missing shape or a wrong colour shows as much more.
import { BIOMES, VARIANTS, biomeColors, seasonalTemperature, seededWorld, type Biome, type Environment } from '@stargate/shared';
import type { Box } from '../lib/bounds.ts';
import { GiantRenderer, type GiantLight } from '../lib/glGiant.ts';
import { LandRenderer, type GlLayer } from '../lib/glLand.ts';
import { buildScene } from '../lib/scene.ts';

const W = 1920;
const H = 1080;

export type Diff = { meanDiff: number; bigPct: number; drawn: number };

/** The layer's SVGs in `doc` drawn as images (colours resolved), and the same layers drawn by the card; compared. */
export async function compareLayer(doc: Document, layerClass: string, layers: GlLayer[], keep?: { svg: HTMLCanvasElement; gl: HTMLCanvasElement }): Promise<Diff> {
  const scene = doc.querySelector<HTMLElement>('.planet-scene')!;
  const view = doc.defaultView!;
  const vars: Record<string, string> = {};
  for (const k of Array.from(scene.style)) if (k.startsWith('--')) vars[k] = scene.style.getPropertyValue(k);
  const svgCanvas = keep?.svg ?? document.createElement('canvas');
  svgCanvas.width = W;
  svgCanvas.height = H;
  const sctx = svgCanvas.getContext('2d', { willReadFrequently: true })!;
  const svgs = Array.from(scene.querySelectorAll<SVGSVGElement>(`svg.${layerClass}, .${layerClass} svg`));
  for (const svg of svgs) {
    const clone = svg.cloneNode(true) as SVGSVGElement;
    const src = Array.from(svg.querySelectorAll('*'));
    const dst = Array.from(clone.querySelectorAll('*'));
    src.forEach((el, i) => {
      const cs = view.getComputedStyle(el);
      const d = dst[i]!;
      if (el.tagName === 'path') {
        // A path's own drop-shadow (the glow layer's), kept: its colour resolved.
        d.setAttribute('style', cs.filter && cs.filter !== 'none' ? `filter: ${cs.filter}` : '');
        d.setAttribute('fill', cs.fill);
        d.setAttribute('stroke', cs.stroke);
        d.setAttribute('stroke-width', cs.strokeWidth);
        d.setAttribute('stroke-linecap', cs.strokeLinecap);
        d.setAttribute('opacity', cs.opacity);
      }
      if (el.tagName === 'stop') {
        d.setAttribute('style', '');
        d.setAttribute('stop-color', cs.stopColor);
        d.setAttribute('stop-opacity', cs.stopOpacity);
      }
    });
    clone.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
    // Moving runs at rest (the card's are, with less motion); a glowing step and the glow layer at their opacity.
    const moving = /scene-pulse|scene-shimmer/.test(svg.getAttribute('class') ?? '');
    const own = moving ? 1 : Number(view.getComputedStyle(svg).opacity);
    const parent = svg.parentElement && svg.parentElement !== scene ? Number(view.getComputedStyle(svg.parentElement).opacity) : 1;
    const img = new Image();
    img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(clone))}`;
    await img.decode();
    sctx.globalAlpha = own * parent;
    // A run's drop-shadows (a glowing plant's halo), as the page draws them.
    const filter = view.getComputedStyle(svg).filter;
    sctx.filter = filter && filter !== 'none' ? filter : 'none';
    sctx.drawImage(img, parseFloat(svg.style.left) || 0, parseFloat(svg.style.top) || 0);
    sctx.filter = 'none';
  }
  const c = document.createElement('canvas');
  c.style.position = 'absolute';
  document.body.append(c);
  const r = LandRenderer.create(c)!;
  r.still = true;
  r.setScene(layers, [], W, H, 0, 1);
  r.setVars(vars);
  r.draw(performance.now());
  const glCanvas = keep?.gl ?? document.createElement('canvas');
  glCanvas.width = W;
  glCanvas.height = H;
  const gctx = glCanvas.getContext('2d', { willReadFrequently: true })!;
  gctx.drawImage(c, parseFloat(c.style.left) || 0, parseFloat(c.style.top) || 0);
  r.dispose();
  c.remove();
  return difference(sctx, gctx);
}

/** How far two drawings are apart, premultiplied, as they are composited. */
function difference(sctx: CanvasRenderingContext2D, gctx: CanvasRenderingContext2D): Diff {
  const a = sctx.getImageData(0, 0, W, H).data;
  const b = gctx.getImageData(0, 0, W, H).data;
  let sum = 0;
  let big = 0;
  let drawn = 0;
  for (let i = 0; i < a.length; i += 4) {
    if (a[i + 3] === 0 && b[i + 3] === 0) continue;
    drawn++;
    // Premultiplied, as they are composited (an almost transparent pixel's colour read back means little).
    const pa = a[i + 3]! / 255;
    const pb = b[i + 3]! / 255;
    const d = Math.max(Math.abs(a[i]! * pa - b[i]! * pb), Math.abs(a[i + 1]! * pa - b[i + 1]! * pb), Math.abs(a[i + 2]! * pa - b[i + 2]! * pb), Math.abs(a[i + 3]! - b[i + 3]!));
    sum += d;
    if (d > 24) big++;
  }
  return { meanDiff: +(sum / Math.max(1, drawn)).toFixed(2), bigPct: +((100 * big) / Math.max(1, drawn)).toFixed(2), drawn };
}

/**
 * The gas giant's light drawn by the card (lib/glGiant.ts) against its SVG (features/GasGiant.tsx and the rim), in
 * land.html's `&compare` mode: the `n`th pair of tiles, the SVG one's light layer drawn as an image, the card's
 * drawn again from what it last drew from.
 */
export async function compareGiant(n = 0, keep?: { svg: HTMLCanvasElement; gl: HTMLCanvasElement }): Promise<Diff> {
  const svg = Array.from(document.querySelectorAll<SVGSVGElement>('svg.scene-giant')).filter((s) => s.style.mixBlendMode === 'screen')[n];
  const holder = Array.from(document.querySelectorAll<HTMLElement>('div.scene-giant')).filter((h) => 'giantDrawn' in h)[n] as (HTMLElement & { giantDrawn: { box: Box; light: GiantLight } }) | undefined;
  if (!svg || !holder) throw new Error('no giant drawn both ways here');
  const { box, light } = holder.giantDrawn;
  const svgCanvas = keep?.svg ?? document.createElement('canvas');
  svgCanvas.width = W;
  svgCanvas.height = H;
  const sctx = svgCanvas.getContext('2d', { willReadFrequently: true })!;
  const clone = svg.cloneNode(true) as SVGSVGElement;
  clone.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
  const img = new Image();
  img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(clone))}`;
  await img.decode();
  sctx.drawImage(img, box.x, box.y);
  const c = document.createElement('canvas');
  c.style.position = 'absolute';
  document.body.append(c);
  const r = GiantRenderer.create(c)!;
  r.set(box, light, 1);
  r.draw();
  const glCanvas = keep?.gl ?? document.createElement('canvas');
  glCanvas.width = W;
  glCanvas.height = H;
  const gctx = glCanvas.getContext('2d', { willReadFrequently: true })!;
  gctx.drawImage(c, box.x, box.y);
  r.dispose();
  c.remove();
  return difference(sctx, gctx);
}

/** The scene the gallery draws for a biome (web/src/tuner/Land.tsx). */
export function geometryOf(biome: Biome, seed: number, variant?: string) {
  const world = seededWorld(seed, biome);
  const env: Environment = { biome, detail: 1, mount: 'ramp', ...(variant ? { variant } : {}), ...world };
  return buildScene({ seed, environment: env, colors: { ...biomeColors(env, seed), sky: '#87ceeb' }, width: W, height: H, viewportWidth: W, viewportHeight: H, temperature: seasonalTemperature(env, seed) });
}

/** Every biome and variant (or those given), at an hour: each layer's difference. */
export async function sweep(hour = 10, seed = 4242, only?: Biome[]): Promise<string> {
  const rows: string[] = [];
  for (const biome of only ?? BIOMES) {
    for (const variant of VARIANTS[biome] ?? [undefined]) {
      const frame = document.createElement('iframe');
      Object.assign(frame.style, { position: 'fixed', left: '0', top: '0', width: `${W}px`, height: `${H}px`, opacity: '0.01', pointerEvents: 'none' });
      frame.src = `/land.html?biomes=${biome}&seeds=${seed}&hour=${hour}&scale=1&cols=1${variant ? `&variant=${variant}` : ''}`;
      document.body.append(frame);
      await new Promise((ok) => frame.addEventListener('load', ok, { once: true }));
      await new Promise((ok) => setTimeout(ok, 600));
      const doc = frame.contentDocument!;
      const g = geometryOf(biome, seed, variant);
      const parts: string[] = [];
      const parts3: [string, string, GlLayer[]][] = [
        ['far', 'scene-far', [{ shapes: g.far }]],
        ['hills', 'scene-hills', [{ shapes: g.hills }]],
        ['near', 'scene-details', [{ shapes: g.details }, { shapes: g.glow, glow: true }]],
      ];
      for (const [name, cls, layers] of parts3) {
        const d = await compareLayer(doc, cls, layers);
        parts.push(`${name} ${d.meanDiff.toFixed(2)}/${d.bigPct.toFixed(1)}%`);
      }
      rows.push(`${`${biome} ${variant ?? ''}`.padEnd(22)} ${parts.join('  ')}`);
      frame.remove();
    }
  }
  return rows.join('\n');
}

export { LandRenderer };

/** The last comparison's two pictures and their difference (brighter: more), side by side round (x, y), z times. */
export function show(svg: HTMLCanvasElement, gl: HTMLCanvasElement, x: number, y: number, w = 120, h = 80, z = 4): HTMLCanvasElement {
  document.getElementById('diffview')?.remove();
  const v = document.createElement('canvas');
  v.id = 'diffview';
  v.width = w * z * 3 + 20;
  v.height = h * z;
  Object.assign(v.style, { position: 'fixed', left: '0', top: '0', zIndex: '99', background: '#f0f' });
  const ctx = v.getContext('2d')!;
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(svg, x, y, w, h, 0, 0, w * z, h * z);
  ctx.drawImage(gl, x, y, w, h, w * z + 10, 0, w * z, h * z);
  const a = svg.getContext('2d')!.getImageData(x, y, w, h).data;
  const b = gl.getContext('2d')!.getImageData(x, y, w, h).data;
  const d = new ImageData(w, h);
  for (let i = 0; i < a.length; i += 4) {
    const m = Math.max(Math.abs((a[i]! * a[i + 3]!) / 255 - (b[i]! * b[i + 3]!) / 255), Math.abs(a[i + 3]! - b[i + 3]!));
    d.data[i] = Math.min(255, m * 3);
    d.data[i + 3] = 255;
  }
  const t = document.createElement('canvas');
  t.width = w;
  t.height = h;
  t.getContext('2d')!.putImageData(d, 0, 0);
  ctx.drawImage(t, 0, 0, w, h, 2 * (w * z + 10), 0, w * z, h * z);
  document.body.append(v);
  return v;
}

/** Where two pictures differ most: cells of `cell` px, the worst first. */
export function hotspots(svg: HTMLCanvasElement, gl: HTMLCanvasElement, cell = 100): [number, number, number][] {
  const a = svg.getContext('2d')!.getImageData(0, 0, W, H).data;
  const b = gl.getContext('2d')!.getImageData(0, 0, W, H).data;
  const cells = new Map<string, number>();
  for (let i = 0; i < a.length; i += 4) {
    const m = Math.max(Math.abs((a[i]! * a[i + 3]!) / 255 - (b[i]! * b[i + 3]!) / 255), Math.abs(a[i + 3]! - b[i + 3]!));
    if (m < 24) continue;
    const p = i / 4;
    const k = `${Math.floor((p % W) / cell)},${Math.floor(p / W / cell)}`;
    cells.set(k, (cells.get(k) ?? 0) + m);
  }
  return [...cells].sort((x, y) => y[1] - x[1]).slice(0, 6).map(([k, v]) => [...(k.split(',').map((n) => Number(n) * cell) as [number, number]), Math.round(v)]);
}
