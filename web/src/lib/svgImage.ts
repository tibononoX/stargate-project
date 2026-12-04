// Shapes drawn once as an image (an SVG as a data: URL, which the CSP's img-src allows): a layer that only turns or
// fades is then a picture the browser moves whole. Firefox otherwise draws an inline SVG's vector shapes again at
// every step of a turn: the star field's dim stars alone took a night on Mentula volcanica from 26% to 73% of the
// graphics card (the Floorp bench of 2026-12-04). Pure, tested.

/** The same shapes as an inline `<svg width height>` with `inner`, as an image `pad` wider on every side (an
 * image clips to its box, where the inline SVG let the strokes' round ends show past it). */
export function svgImage(width: number, height: number, pad: number, inner: string): { src: string; box: { left: number; top: number; width: number; height: number } } {
  const w = width + 2 * pad;
  const h = height + 2 * pad;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="${-pad} ${-pad} ${w} ${h}">${inner}</svg>`;
  return { src: `data:image/svg+xml,${encodeURIComponent(svg)}`, box: { left: -pad, top: -pad, width: w, height: h } };
}
