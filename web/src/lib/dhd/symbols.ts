// The symbols on the DHD's keys as one picture for the graphics card, a cell each, white on black. A symbol is a letter of
// the glyph font, or a shape of its own: a gate's own point of origin, drawn from its address (shared origin.ts). Nothing else of the DHD knows which.
import { OWN_ORIGIN, originPath } from '@stargate/shared';
import type { DhdKey } from './layout.ts';

/** A letter of the `sg1Glyph` font, turned so far (degrees clockwise), or an SVG path in a square 100 units wide. */
export type KeySymbol = { letter: string; turn: number } | { path: string };

/** What is drawn on a key. */
export const symbolOf = ({ glyph, turn }: Pick<DhdKey, 'glyph' | 'turn'>): KeySymbol =>
  glyph.id === OWN_ORIGIN && glyph.origin !== undefined ? { path: originPath(glyph.origin) } : { letter: glyph.letter, turn };

/** The picture: cells across and down, a cell's width in px. */
export const ATLAS = { across: 8, down: 5, cell: 128 } as const;
/** How much of its cell the widest symbol takes. */
const FILL = 0.94;

/**
 * A symbol drawn in outline (as the font's are) made solid, in place: `ink` its cover, 0 to 255, `size` px square. Seen
 * from outside, its line, what the line holds (filled), the line round a hole, the hole (left empty). A shape with no
 * hollow in it stays as it is.
 */
export function solid(ink: Uint8ClampedArray, size: number): void {
  const inked = (i: number) => ink[i]! >= 128;
  // How many times one crosses from line to no line and back, from the outside in: a region at a time.
  const depth = new Int16Array(size * size).fill(-1);
  let edge = [0];
  depth[0] = 0;
  for (let level = 0; edge.length; level++) {
    const next: number[] = [];
    const todo = edge;
    while (todo.length) {
      const i = todo.pop()!;
      const x = i % size;
      for (const j of [x > 0 ? i - 1 : -1, x < size - 1 ? i + 1 : -1, i - size, i + size]) {
        if (j < 0 || j >= depth.length || depth[j] !== -1) continue;
        if (inked(j) === (level % 2 === 1)) {
          depth[j] = level;
          todo.push(j);
        } else next.push(j);
      }
    }
    edge = [];
    for (const j of next)
      if (depth[j] === -1) {
        depth[j] = level + 1;
        edge.push(j);
      }
  }
  for (let i = 0; i < depth.length; i++) {
    if (depth[i]! % 4 === 2) ink[i] = 255;
    // (The line's soft inner edge with it.)
    else if (depth[i]! % 2 === 1 && [i - 1, i + 1, i - size, i + size].some((j) => depth[j]! % 4 === 2)) ink[i] = 255;
  }
}

/** Where the ink is in a picture `size` px square (four numbers a pixel, its cover the last): its middle, its width and height. */
export function inkBox(data: Uint8ClampedArray, size: number): { x: number; y: number; w: number; h: number } {
  let [x0, x1, y0, y1] = [size, 0, size, 0];
  for (let i = 0; i < size * size; i++) {
    if (data[4 * i + 3]! < 64) continue;
    const [x, y] = [i % size, Math.floor(i / size)];
    x0 = Math.min(x0, x);
    x1 = Math.max(x1, x + 1);
    y0 = Math.min(y0, y);
    y1 = Math.max(y1, y + 1);
  }
  return x1 > x0 ? { x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 } : { x: size / 2, y: size / 2, w: 0, h: 0 };
}

const pictures = new Map<string, Promise<HTMLCanvasElement>>();
/** The picture of these symbols, kept: the panel and the DHD in the scene have the same. */
export function symbolPicture(symbols: readonly KeySymbol[]): Promise<HTMLCanvasElement> {
  const key = JSON.stringify(symbols);
  const had = pictures.get(key);
  if (had) return had;
  const picture = symbolAtlas(symbols);
  pictures.clear();
  pictures.set(key, picture);
  return picture;
}

/** The picture of these symbols, once the font is there (worked out a few at a time, not to hold the page). */
export async function symbolAtlas(symbols: readonly KeySymbol[]): Promise<HTMLCanvasElement> {
  const { across, down, cell } = ATLAS;
  const font = `${cell}px sg1Glyph`;
  await document.fonts.load(font, 'A');
  const canvas = document.createElement('canvas');
  canvas.width = across * cell;
  canvas.height = down * cell;
  const c = canvas.getContext('2d', { willReadFrequently: true })!;
  c.fillStyle = 'black';
  c.fillRect(0, 0, canvas.width, canvas.height);
  c.fillStyle = 'white';
  c.font = font;
  // Where each letter is measured once turned.
  const trial = document.createElement('canvas');
  trial.width = trial.height = 2 * cell;
  const t = trial.getContext('2d', { willReadFrequently: true })!;
  t.font = font;
  for (const [i, s] of symbols.entries()) {
    if (i % 6 === 5) await new Promise((done) => setTimeout(done));
    const [x, y] = [(i % across) * cell, Math.floor(i / across) * cell];
    c.save();
    c.translate(x + cell / 2, y + cell / 2);
    if ('letter' in s) {
      // Its ink in the middle of the cell, as big as fits.
      const m = c.measureText(s.letter);
      const turned = (on: CanvasRenderingContext2D) => {
        on.rotate((s.turn * Math.PI) / 180);
        on.fillText(s.letter, (m.actualBoundingBoxLeft - m.actualBoundingBoxRight) / 2, (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2);
      };
      t.clearRect(0, 0, 2 * cell, 2 * cell);
      t.save();
      t.translate(cell, cell);
      turned(t);
      t.restore();
      const box = inkBox(t.getImageData(0, 0, 2 * cell, 2 * cell).data, 2 * cell);
      const k = Math.min(1.5, (FILL * cell) / Math.max(box.w, box.h, 1));
      c.scale(k, k);
      c.translate(cell - box.x, cell - box.y);
      turned(c);
    } else {
      c.scale((FILL * cell) / 100, (FILL * cell) / 100);
      c.translate(-50, -50);
      c.fill(new Path2D(s.path));
    }
    c.restore();
    if (!('letter' in s)) continue;
    const picture = c.getImageData(x, y, cell, cell);
    const ink = new Uint8ClampedArray(cell * cell).map((_, p) => picture.data[4 * p]!);
    solid(ink, cell);
    ink.forEach((v, p) => (picture.data[4 * p] = v));
    c.putImageData(picture, x, y);
  }
  return canvas;
}
