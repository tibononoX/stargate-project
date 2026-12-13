// The icons of the places Play in 3D's map marks, and of the player (the owner's request, 2026-12-13: "prefer symbols/icons with a menu for legends
// instead" of names written on the map): the same on the ground, on the planet and on the compass; what each is, in the map's legend (MapScreen.tsx).
import { POIS } from './mapLevels.ts';

/** What each kind of mark is, for the legend: the places' kinds, then the player. */
export const LEGEND: readonly { kind: string; name: string }[] = [...new Map(POIS.map((p) => [p.kind, { kind: p.kind, name: p.name }])).values(), { kind: 'you', name: 'You' }];

export function PoiIcon({ kind }: { kind: string }) {
  if (kind === 'you')
    return (
      <svg className="poi-icon" data-kind="you" viewBox="0 0 16 16" aria-hidden="true">
        <circle cx="8" cy="8" r="5.5" fill="rgb(238, 127, 79)" stroke="#fff" strokeWidth="2" />
      </svg>
    );
  // The gate: its ring, its nine chevrons.
  return (
    <svg className="poi-icon" data-kind={kind} viewBox="0 0 16 16" aria-hidden="true">
      <circle cx="8" cy="8" r="6.6" fill="rgba(20, 30, 50, 0.75)" stroke="#fff" strokeWidth="1.6" />
      <circle cx="8" cy="8" r="3.6" fill="rgb(110, 170, 240)" />
      {Array.from({ length: 9 }, (_, i) => {
        const a = (i / 9) * 2 * Math.PI - Math.PI / 2;
        return <circle key={i} cx={8 + Math.cos(a) * 6.6} cy={8 + Math.sin(a) * 6.6} r="1.05" fill="rgb(238, 127, 79)" />;
      })}
    </svg>
  );
}
