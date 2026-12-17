// The gate's art as pictures for the graphics card (docs/GL_PLAN.md phase 3; lib/glGate.ts draws them): the live
// art (./art, unchanged) rendered once, hidden, into the page, measured and written out part by part as SVG, each
// with the gradients it uses; then each part drawn by the browser itself, at the screen's resolution, in the pose it
// rests in (the ring at its angle, the lock chevron in or out, a blade open or closed). The pictures are the art as
// the browser draws it; the graphics card only lays them, and turns or moves those that are on their way.
import type { GateSymbols } from '@stargate/shared';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { ChevEight, ChevFive, ChevFour, ChevNine, ChevOne, ChevSeven, ChevSix, ChevThree, ChevTwo } from './art/Chevrons.tsx';
import GateBg from './art/GateBg.tsx';
import GateFrame from './art/GateFrame.tsx';
import Iris from './art/Iris.tsx';
import Ring from './art/Ring.tsx';
import SvgDef from './art/SvgDef.tsx';
import Wormhole from './art/Wormhole.tsx';
import { RING_CENTRE } from '../../lib/gateMotion.ts';

/** A box in the art's units (its 800 × 800 view box). */
export type Box = { x: number; y: number; w: number; h: number };

/** A part of the art: its gradients, its shapes in a pose (degrees or units, as the part moves), its box in that pose. */
export type Part = { defs: string; at(pose: number): string; boxAt(pose: number): Box };

/** A blade of the iris also turns about a point of its own (the art's units). */
export type Blade = Part & { origin: [number, number] };

export type GateParts = {
  wormhole: Part;
  /** The dark rings behind the glyph ring. */
  bg: Part;
  /** The glyph ring: its pose is its angle, its box holds it at any angle. */
  ring: Part;
  /** The frame under the lock chevron's moving parts, and over them. */
  frameBelow: Part;
  frameAbove: Part;
  /** The lock chevron's top and bottom parts (pose: how far down, units), and the lit ones (ChevNine). */
  lockTop: Part;
  lockBottom: Part;
  nineTop: Part;
  nineBottom: Part;
  /** The lit chevrons 1 to 8. */
  chevrons: Part[];
  /** The iris's blades (pose: their angle). */
  blades: Blade[];
};

/** A part drawn: its pixels, and where its top left lies in pixels of the art at `scale` (whole pixels). */
export type Raster = { canvas: HTMLCanvasElement; x: number; y: number; scale: number };

const CHEVRONS = [ChevOne, ChevTwo, ChevThree, ChevFour, ChevFive, ChevSix, ChevSeven, ChevEight];
/** Room round a part for its strokes (a miter at a sharp corner reaches out twice its width) and their edges. */
const MARGIN = 4;
const NS = 'http://www.w3.org/2000/svg';

let parts: { key: string; parts: GateParts } | null = null;

/** The art's parts, the ring with this gate's symbols: measured once on the page, the first time they are asked for (the art never changes), the last gate's kept. */
export function gateParts(symbols?: GateSymbols): GateParts {
  const key = symbols ? `${symbols.address} ${symbols.poo}` : '';
  if (parts?.key === key) return parts.parts;
  const holder = document.createElement('div');
  holder.style.cssText = 'position:fixed;left:-10000px;top:0;width:800px;height:800px;visibility:hidden;pointer-events:none;contain:strict';
  document.body.append(holder);
  const root = createRoot(holder);
  try {
    flushSync(() =>
      root.render(
        <svg xmlns={NS} width={800} height={800} viewBox="0 0 800 800">
          <SvgDef />
          <g data-part="wormhole">
            <Wormhole onEnter={() => undefined} />
          </g>
          <g data-part="iris">
            <Iris irisAnim={false} />
          </g>
          <g data-part="bg">
            <GateBg />
          </g>
          <g data-part="ring">
            <Ring angle={0} durationMs={0} symbols={symbols} />
          </g>
          <g data-part="frame">
            <GateFrame locking={false} />
          </g>
          {CHEVRONS.map((Chevron, i) => (
            <g key={i} data-part={`chev${i}`}>
              <Chevron />
            </g>
          ))}
          <g data-part="nine">
            <ChevNine locking={false} />
          </g>
        </svg>,
      ),
    );
    parts = { key, parts: measure(holder.querySelector('svg')!) };
  } finally {
    root.unmount();
    holder.remove();
  }
  return parts.parts;
}

function measure(svg: SVGSVGElement): GateParts {
  const origin = svg.getBoundingClientRect();
  const serializer = new XMLSerializer();
  const write = (el: Element) => serializer.serializeToString(el);
  const part = (name: string) => svg.querySelector(`[data-part="${name}"]`)!;
  // The box of some shapes, in the art's units (the hidden art is drawn a unit to a pixel).
  const boxOf = (els: Element[]): Box => {
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    for (const el of els) {
      const r = el.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) continue;
      x0 = Math.min(x0, r.left - origin.left);
      y0 = Math.min(y0, r.top - origin.top);
      x1 = Math.max(x1, r.right - origin.left);
      y1 = Math.max(y1, r.bottom - origin.top);
    }
    if (x0 > x1) return { x: 0, y: 0, w: 0, h: 0 };
    return { x: x0 - MARGIN, y: y0 - MARGIN, w: x1 - x0 + 2 * MARGIN, h: y1 - y0 + 2 * MARGIN };
  };
  // The gradients the shapes use, and those these build on, from the art's defs.
  const defsOf = (markup: string): string => {
    const seen = new Set<string>();
    const out: string[] = [];
    const visit = (text: string) => {
      for (const m of text.matchAll(/url\(#([^)"'\s]+)\)|href="#([^"]+)"/g)) {
        const id = m[1] ?? m[2]!;
        if (seen.has(id)) continue;
        seen.add(id);
        const el = svg.querySelector(`#${CSS.escape(id)}`);
        if (!el) continue;
        const s = write(el);
        visit(s);
        out.push(s);
      }
    };
    visit(markup);
    return out.length ? `<defs>${out.join('')}</defs>` : '';
  };
  const still = (els: Element[]): Part => {
    const markup = els.map(write).join('');
    const box = boxOf(els);
    return { defs: defsOf(markup), at: () => markup, boxAt: () => box };
  };
  // A part moved up or down as a whole (the lock chevron's): its CSS transform made a plain one, in units.
  const sliding = (group: Element): Part => {
    const copy = group.cloneNode(true) as SVGGElement;
    copy.removeAttribute('style');
    const markup = write(copy);
    const box = boxOf([group]);
    return { defs: defsOf(markup), at: (dy) => (dy ? `<g transform="translate(0 ${dy})">${markup}</g>` : markup), boxAt: (dy) => ({ ...box, y: box.y + Math.min(0, dy), h: box.h + Math.abs(dy) }) };
  };

  const frame = [...part('frame').children];
  // The lock chevron's two parts: the groups that move (LockChev.tsx), between the frame's other shapes.
  const lock = frame.findIndex((el) => el instanceof SVGGElement && el.style.transitionDuration !== '');
  const nine = [...part('nine').children];

  // The ring: what turns (Ring.tsx's group), turned about the art's centre; its box holds it at any angle (it is
  // round: the farthest its box reaches from the centre, all round).
  const turning = part('ring').firstElementChild!;
  const ringMarkup = [...turning.children].map(write).join('');
  const rest = boxOf([turning]);
  const [cx, cy] = RING_CENTRE;
  const reach = Math.max(cx - rest.x, rest.x + rest.w - cx, cy - rest.y, rest.y + rest.h - cy);
  const ringBox = { x: cx - reach, y: cy - reach, w: 2 * reach, h: 2 * reach };
  const ring: Part = { defs: defsOf(ringMarkup), at: (a) => (a ? `<g transform="rotate(${a} ${cx} ${cy})">${ringMarkup}</g>` : ringMarkup), boxAt: () => ringBox };

  // The blades: each turns about its own point (iris.css: `transform-box: fill-box`, its origin from its box's
  // corner), inside the iris's group (moved and scaled).
  const irisGroup = part('iris').firstElementChild as SVGGElement;
  const irisTransform = irisGroup.getAttribute('transform') ?? '';
  const ctm = irisGroup.getCTM()!;
  const blades = [...irisGroup.children].map((el): Blade => {
    const path = el as SVGPathElement;
    const bbox = path.getBBox();
    const [ox, oy] = path.style.transformOrigin.split(/\s+/).map((v) => parseFloat(v) || 0) as [number, number];
    const local = { x: bbox.x + ox, y: bbox.y + oy };
    const copy = path.cloneNode(true) as SVGPathElement;
    copy.removeAttribute('style');
    const shape = write(copy);
    const box = boxOf([path]);
    const centre: [number, number] = [ctm.a * local.x + ctm.c * local.y + ctm.e, ctm.b * local.x + ctm.d * local.y + ctm.f];
    return {
      defs: defsOf(shape),
      at: (a) => `<g transform="${irisTransform}">${a ? `<g transform="rotate(${a} ${local.x} ${local.y})">${shape}</g>` : shape}</g>`,
      boxAt: (a) => turnedBox(box, centre, a),
      origin: centre,
    };
  });

  return {
    wormhole: still([...part('wormhole').children]),
    bg: still([...part('bg').children]),
    ring,
    frameBelow: still(frame.slice(0, lock)),
    lockTop: sliding(frame[lock]!),
    lockBottom: sliding(frame[lock + 1]!),
    frameAbove: still(frame.slice(lock + 2)),
    nineTop: sliding(nine[0]!),
    nineBottom: sliding(nine[1]!),
    chevrons: CHEVRONS.map((_, i) => still([...part(`chev${i}`).children])),
    blades,
  };
}

/** A box turned by `angle` degrees (clockwise on the screen, as CSS) about `centre`: the box round its corners. */
export function turnedBox(box: Box, centre: [number, number], angle: number): Box {
  if (!angle) return box;
  const r = (angle * Math.PI) / 180;
  const cos = Math.cos(r);
  const sin = Math.sin(r);
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (const [x, y] of [
    [box.x, box.y],
    [box.x + box.w, box.y],
    [box.x, box.y + box.h],
    [box.x + box.w, box.y + box.h],
  ] as const) {
    const dx = x - centre[0];
    const dy = y - centre[1];
    const px = centre[0] + dx * cos - dy * sin;
    const py = centre[1] + dx * sin + dy * cos;
    x0 = Math.min(x0, px);
    y0 = Math.min(y0, py);
    x1 = Math.max(x1, px);
    y1 = Math.max(y1, py);
  }
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

/**
 * A part in a pose drawn by the browser at `scale` pixels per unit, its pixels on the art's own grid (so a part at
 * rest lands on whole pixels, as the browser would have drawn it in place).
 */
export async function rasterize(part: Part, pose: number, scale: number): Promise<Raster> {
  const box = part.boxAt(pose);
  const x0 = Math.floor(box.x * scale);
  const y0 = Math.floor(box.y * scale);
  const w = Math.max(1, Math.ceil((box.x + box.w) * scale) - x0);
  const h = Math.max(1, Math.ceil((box.y + box.h) * scale) - y0);
  const svg =
    `<svg xmlns="${NS}" xmlns:xlink="http://www.w3.org/1999/xlink" width="${w}" height="${h}" ` +
    `viewBox="${x0 / scale} ${y0 / scale} ${w / scale} ${h / scale}" preserveAspectRatio="none">${part.defs}${part.at(pose)}</svg>`;
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const canvas = document.createElement('canvas');
    canvas.width = w;
    canvas.height = h;
    canvas.getContext('2d')!.drawImage(img, 0, 0, w, h);
    return { canvas, x: x0, y: y0, scale };
  } finally {
    URL.revokeObjectURL(url);
  }
}
