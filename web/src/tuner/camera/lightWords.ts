// Play in 3D's distances out in space as far as light goes: light-seconds, then light-years (the owner, 2026-12-15: "Replace the AU unit display for distanc
// with ls and ly"): the nav's target mark (navMark.ts) and the bodies' cards (the nav's, the star system map's). The cards are the 2D game's
// (lib/starMapCards.ts), which keeps its astronomical units: their distances said again here. Pure.
import { AU_KM, length3, sub3, type SystemBodies } from '@stargate/shared';
import { bodyCard as cardOf, type BodyCard } from '../../lib/starMapCards.ts';
import { LIGHT } from './space.ts';

/** A light-year, m (a Julian year's). */
export const LIGHT_YEAR = LIGHT * 365.25 * 86_400;
/** Up to so many light-seconds, in kilometres: a moon's and its planet's ways. */
const KM_TO = 5;
/** How far, said: "384,400 km", "195 ls", "30,400 ls", from a tenth of a light-year "4.24 ly". */
export function lightWords(m: number): string {
  const ls = m / LIGHT;
  if (ls < KM_TO) return `${Math.round(m / 1000).toLocaleString('en')} km`;
  if (m >= 0.1 * LIGHT_YEAR) return `${(m / LIGHT_YEAR).toLocaleString('en', { maximumFractionDigits: m < 100 * LIGHT_YEAR ? 2 : 0 })} ly`;
  return `${ls < 100 ? ls.toFixed(1) : Math.round(ls).toLocaleString('en')} ls`;
}
const ofAu = (au: number) => lightWords(au * AU_KM * 1000);

/** A body's card (lib/starMapCards.ts), its distances across the system so said. */
export function bodyCard(map: SystemBodies, id: string, now: number, gateName?: string): BodyCard {
  const card = cardOf(map, id, now, gateName);
  const body = map.byId.get(id)!;
  const rows = card.rows.map((row) => {
    // (From the body's own figures where they are known; else from those the card says, to their last figure.)
    if (row.label === 'From the gate') {
      const places = map.places(now);
      return { ...row, value: `${ofAu(length3(sub3(places.get(body.id)!, places.get(map.gate.id)!)))} now` };
    }
    if ((row.label === 'From its star' || row.label === 'From its stars') && body.orbit) return { ...row, value: ofAu(body.orbit.distance) };
    return { ...row, value: row.value.replace(/([\d.,]+) AU\b/g, (_, au: string) => ofAu(Number(au.replaceAll(',', '')))) };
  });
  return { ...card, rows };
}
