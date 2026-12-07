// The symbols on the DHD's keys as one picture for the graphics card, a cell each, white on black. A symbol is a letter of
// the glyph font, or a shape of its own: what a planet's point of origin will be once each gate has its own, drawn from
// its seed (docs/BACKLOG.md). Nothing else of the DHD knows which.
import type { Glyph } from '@stargate/shared';

/** A letter of the `sg1Glyph` font, or an SVG path in a square 100 units wide. */
export type KeySymbol = { letter: string } | { path: string };

/** What is drawn on a symbol's key. */
export const symbolOf = (glyph: Pick<Glyph, 'letter'>): KeySymbol => ({ letter: glyph.letter });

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
  for (const [i, s] of symbols.entries()) {
    if (i % 6 === 5) await new Promise((done) => setTimeout(done));
    const [x, y] = [(i % across) * cell, Math.floor(i / across) * cell];
    c.save();
    c.translate(x + cell / 2, y + cell / 2);
    if ('letter' in s) {
      // Its ink in the middle of the cell, as big as fits.
      const m = c.measureText(s.letter);
      const w = m.actualBoundingBoxLeft + m.actualBoundingBoxRight;
      const h = m.actualBoundingBoxAscent + m.actualBoundingBoxDescent;
      const k = Math.min(1.5, (FILL * cell) / Math.max(w, h, 1));
      c.scale(k, k);
      c.fillText(s.letter, (m.actualBoundingBoxLeft - m.actualBoundingBoxRight) / 2, (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2);
    } else {
      c.scale((FILL * cell) / 100, (FILL * cell) / 100);
      c.translate(-50, -50);
      c.fill(new Path2D(s.path), 'evenodd');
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
