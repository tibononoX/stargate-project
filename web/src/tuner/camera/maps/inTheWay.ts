// Play in 3D's star system map at its planet level (StarMap.tsx `close`: framed close on one body): what is over the body framed in view, before it or
// right behind it, is gone while it is, and comes back only as they part. At the map's readable sizes a sister moon is about as big as the moon framed
// and right against it, a second ball round it (the owner, 2026-12-14, of world 3000's Moon b, with Moon c before it, and Moon c, with Moon b behind:
// "Yes, fix it"); the 2D game's map (lib/starMap.ts clearView, kept as it is) fades what is before it by how far its middle is from the body's, one over
// its edge half there, see-through. What it goes round is kept behind it, its backdrop as it really is; its own moons are left as the 2D game's map has
// them: they are what the planet level shows round it. Pure, tested (test/mapInTheWay.test.ts).
import type { MapLayout, Shown } from '../../../lib/starMap.ts';

const smooth = (a: number, b: number, x: number) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** The bodies as drawn (`shown`), those over the one framed (`focus`) gone while their discs are over its, back as they part: before it any, behind it all but what it goes round. */
export function clearInTheWay(layout: MapLayout, shown: readonly Shown[], focus: number): Shown[] {
  const at = shown[focus];
  if (!at || at.depth <= 0 || at.show <= 0) return [...shown];
  return shown.map((s, i) => {
    if (i === focus || layout.items[i]!.parent === focus || s.show <= 0 || s.depth <= 0 || (s.depth >= at.depth && i === layout.items[focus]!.parent)) return s;
    const show = s.show * smooth(s.r + at.r, s.r + 1.25 * at.r + 4, Math.hypot(s.x - at.x, s.y - at.y));
    return show === s.show ? s : { ...s, show };
  });
}
