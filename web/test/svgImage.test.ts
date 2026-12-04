// Shapes drawn once as an image (lib/svgImage.ts): the same SVG, with room for what showed past the inline one.
import { describe, expect, it } from 'vitest';
import { svgImage } from '../src/lib/svgImage.ts';

describe('svgImage', () => {
  it('draws the same shapes in an image a margin wider, placed so they stay where they were', () => {
    const { src, box } = svgImage(100, 50, 4, '<path d="M10,10h0" stroke="#fff"/>');
    expect(box).toEqual({ left: -4, top: -4, width: 108, height: 58 });
    expect(src.startsWith('data:image/svg+xml,')).toBe(true);
    const svg = decodeURIComponent(src.slice('data:image/svg+xml,'.length));
    // Its user units are the inline SVG's: the box's origin is the inline one's, the margin around it.
    expect(svg).toBe('<svg xmlns="http://www.w3.org/2000/svg" width="108" height="58" viewBox="-4 -4 108 58"><path d="M10,10h0" stroke="#fff"/></svg>');
  });

  it('is a URL the page may load (no character left that would end it)', () => {
    const { src } = svgImage(10, 10, 1, '<path d="M1 1#x" title="a \'b\' <c>"/>');
    // A # would end it (the rest a fragment); quotes and brackets are encoded, ' is allowed in a URL.
    expect(src).not.toMatch(/[\s"<>#]/);
  });
});
