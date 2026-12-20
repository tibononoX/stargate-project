// A gate's own point of origin on the page, as the glyph font draws the others: in outline, in the colour of the text, as tall as a letter (shared origin.ts draws it).
import { OWN_ORIGIN, glyphById, originPath } from '@stargate/shared';

const OWN = glyphById(OWN_ORIGIN)!.letter;

/** Its outline alone, in a square 100 wide: its pieces, which lie over one another, as one. `line`: how thick. */
export function OwnOutline({ address, line = 5 }: { address: string; line?: number }) {
  const path = originPath(address);
  const id = `own-${address}`;
  return (
    <>
      <mask id={id} maskUnits="userSpaceOnUse" x="-14" y="-14" width="128" height="128">
        <path d={path} fill="none" stroke="#fff" strokeWidth={2 * line} strokeLinejoin="round" />
        <path d={path} fill="#000" stroke="none" />
      </mask>
      <rect x="-14" y="-14" width="128" height="128" fill="currentColor" stroke="none" mask={`url(#${id})`} />
    </>
  );
}

/** A glyph's letter, for the glyph font; a gate's own point of origin drawn, the gate at `address`. */
export function Sign({ letter, address }: { letter: string | undefined; address: string | undefined }) {
  if (letter !== OWN || address === undefined) return letter;
  return (
    <svg viewBox="-6 -6 112 112" role="img" aria-label="Its own point of origin" style={{ width: '0.86em', height: '0.86em', verticalAlign: '-0.08em', overflow: 'visible' }}>
      <OwnOutline address={address} />
    </svg>
  );
}
