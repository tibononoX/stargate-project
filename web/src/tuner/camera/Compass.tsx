// Play in 3D's compass (mapLevels.ts; the owner's request, 2026-12-13): at the top of the view on foot, a band of the cardinal points and the degrees
// sliding as one turns, where one looks in the middle; the place picked on the map on it, how far it is under it, at its edge when it is behind.
// The 3D view moves it a beat at a time (`drive`), so nothing here renders again as one turns.
import { useEffect, useRef } from 'react';
import { BAND, POIS, farWords, marks, offHeading } from './mapLevels.ts';
import { PoiIcon } from './PoiIcon.tsx';

/** The band's width, px: so many for each of its degrees. */
const WIDE = 360;
const PER = WIDE / BAND;
const MARKS = marks();

/** Where one looks (degrees from the north), and the place picked; no heading: the compass hidden (in the air, over the map). */
export type CompassDrive = (heading: number | null, to: { name: string; bearing: number; distance: number } | null) => void;

export function Compass({ drive }: { drive: { current: CompassDrive | null } }) {
  const root = useRef<HTMLDivElement>(null);
  const strip = useRef<HTMLDivElement>(null);
  const at = useRef<HTMLOutputElement>(null);
  const poi = useRef<HTMLDivElement>(null);
  const poiFar = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    let was = { heading: NaN, label: '' };
    drive.current = (heading, to) => {
      if (root.current && root.current.hidden !== (heading === null)) root.current.hidden = heading === null;
      if (heading === null) return;
      if (strip.current) strip.current.style.transform = `translateX(${(WIDE / 2 - (heading + 360) * PER).toFixed(1)}px)`;
      const deg = Math.round(heading) % 360;
      if (deg !== was.heading && at.current) at.current.textContent = `${deg}°`;
      const p = poi.current;
      if (!p) return;
      p.hidden = !to;
      if (!to) return;
      const off = offHeading(to.bearing, heading);
      const edge = Math.abs(off) > BAND / 2;
      p.style.transform = `translateX(${(WIDE / 2 + Math.max(-BAND / 2, Math.min(BAND / 2, off)) * PER).toFixed(1)}px)`;
      p.dataset.off = edge ? (off < 0 ? 'left' : 'right') : '';
      const label = farWords(to.distance);
      if (label !== was.label && poiFar.current) poiFar.current.textContent = label;
      was = { heading: deg, label };
    };
    return () => void (drive.current = null);
  }, [drive]);
  return (
    <div className="camera-compass" ref={root} hidden style={{ width: WIDE }} role="img" aria-label="Compass">
      <div className="camera-compass-band">
        <div className="camera-compass-strip" ref={strip}>
          {[-360, 0, 360].flatMap((by) =>
            MARKS.map((m) => (
              <span key={by + m.deg} className={m.big ? 'big' : m.label ? 'mid' : undefined} style={{ left: (m.deg + by + 360) * PER }}>
                {m.label && <b>{m.label}</b>}
              </span>
            )),
          )}
        </div>
      </div>
      <div className="camera-compass-poi" ref={poi} hidden>
        <PoiIcon kind={POIS[0]!.kind} />
        <span ref={poiFar} />
      </div>
      <output className="camera-compass-at" ref={at} />
    </div>
  );
}
