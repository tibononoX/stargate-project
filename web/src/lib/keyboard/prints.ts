// What is printed on the SGC's keyboard, as one picture for the graphics card, a cell a key (lib/keyboard/layout.ts `caps`), white on black:
// the symbols in outline, as the stickers on the owner's are, the plain keys' words.
import { OWN_ORIGIN, originPath } from '@stargate/shared';
import type { Board, Cap } from './layout.ts';

/** The picture: cells across and down, a cell's width in px; how many key widths a cell is. */
export const PRINTS = { across: 12, down: 9, cell: 144, wide: 0.82 } as const;

/** What the iris's key says: the spare one's dash for who may not work it. */
export const printOf = (cap: Cap, iris: boolean): readonly string[] => (cap.does === 'iris' && iris ? ['IRIS'] : cap.print);

/** The picture of this keyboard's keys, once the font is there. */
export async function boardPrints(board: Board, iris: boolean): Promise<HTMLCanvasElement> {
  const { across, down, cell } = PRINTS;
  await Promise.all([document.fonts.load(`${cell}px sg1Glyph`, 'A'), document.fonts.load('600 20px "Exo 2"', 'A')]);
  const canvas = document.createElement('canvas');
  canvas.width = across * cell;
  canvas.height = down * cell;
  const c = canvas.getContext('2d')!;
  c.fillStyle = 'black';
  c.fillRect(0, 0, canvas.width, canvas.height);
  c.fillStyle = c.strokeStyle = 'white';
  c.lineJoin = 'round';
  board.caps.forEach((cap, i) => {
    c.save();
    c.beginPath();
    c.rect((i % across) * cell, Math.floor(i / across) * cell, cell, cell);
    c.clip();
    c.translate(((i % across) + 0.5) * cell, (Math.floor(i / across) + 0.5) * cell);
    draw(c, cap, printOf(cap, iris), cell);
    c.restore();
  });
  // The lamps' labels, after them.
  if (board.lamps)
    ['Num Lock', 'Caps Lock', 'Scroll Lock'].forEach((label, k) => {
      const i = board.caps.length + k;
      c.font = `italic ${0.17 * cell}px Arial, Helvetica, sans-serif`;
      c.textAlign = 'left';
      c.textBaseline = 'middle';
      c.fillText(label, ((i % across) + 0.02) * cell, (Math.floor(i / across) + 0.5) * cell, 0.9 * cell);
    });
  return canvas;
}

/** A letter's ink in the middle, `size` px at its widest. */
function symbol(c: CanvasRenderingContext2D, letter: string, size: number, bold: number) {
  c.font = '100px sg1Glyph';
  const m = c.measureText(letter);
  const [w, h] = [m.actualBoundingBoxLeft + m.actualBoundingBoxRight, m.actualBoundingBoxAscent + m.actualBoundingBoxDescent];
  const k = Math.min(1.35, size / Math.max(w, h, 1));
  c.save();
  c.scale(k, k);
  const [x, y] = [(m.actualBoundingBoxLeft - m.actualBoundingBoxRight) / 2, (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2];
  c.lineWidth = bold / k;
  c.fillText(letter, x, y);
  c.strokeText(letter, x, y);
  c.restore();
}

/** The gate's own point of origin (shared origin.ts), in outline as the others: its line, then what is inside it left black. */
function ownSymbol(c: CanvasRenderingContext2D, address: string, size: number) {
  const path = new Path2D(originPath(address));
  c.save();
  c.scale(size / 100, size / 100);
  c.translate(-50, -50);
  c.lineWidth = 8;
  c.stroke(path);
  c.fillStyle = 'black';
  c.fill(path);
  c.restore();
}

function draw(c: CanvasRenderingContext2D, cap: Cap, print: readonly string[], cell: number) {
  if (cap.glyph?.id === OWN_ORIGIN && cap.glyph.origin !== undefined) return ownSymbol(c, cap.glyph.origin, 0.8 * cell);
  if (cap.does === 'glyph') return symbol(c, print[0]!, 0.88 * cell, 0.3);
  if (!print.length) return;
  c.textAlign = 'center';
  c.textBaseline = 'middle';
  if (print[0] === '—') {
    c.fillRect(-0.34 * cell, -0.015 * cell, 0.68 * cell, 0.03 * cell);
    return;
  }
  if (cap.does === 'iris' || cap.does === 'enter') {
    c.font = cap.does === 'iris' ? `600 ${0.34 * cell}px "Exo 2"` : `${0.7 * cell}px Arial`;
    c.fillText(print[0]!, 0, 0);
    return;
  }
  // The plain keys': small, leaning, at the top left, a line under the other.
  const long = Math.max(...print.map((l) => l.length));
  const size = (long > 4 ? 0.21 : long > 1 ? 0.27 : 0.34) * cell;
  c.font = `italic ${size}px Arial, Helvetica, sans-serif`;
  c.textAlign = 'left';
  print.forEach((line, i) => c.fillText(line, -0.42 * cell, (long > 1 ? -0.26 : -0.24) * cell + i * (long > 1 ? 1.15 : 1.45) * size, 0.9 * cell));
}
