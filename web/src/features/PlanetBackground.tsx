// The sky and the two hill layers behind the gate. Earth (the planet with the SGC alarm) has none, as in
// the live app: the gate room's plain background shows instead.
import { useSyncExternalStore } from 'react';
import type { Planet } from '../lib/api.ts';
import { frontClipPath, midClipPath } from '../lib/landscape.ts';

const subscribe = (onChange: () => void) => {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
};
export const useViewportWidth = () => useSyncExternalStore(subscribe, () => window.innerWidth);

export function PlanetBackground({ planet }: { planet: Planet }) {
  const width = useViewportWidth();
  if (planet.alarm) return null;
  return (
    <>
      <div className="planet-background-sky" style={{ background: planet.colors.sky }} />
      <div className="planet-background-mid" style={{ clipPath: midClipPath(planet.seed, width), background: planet.colors.mid }} />
      <div
        className="planet-background-front"
        style={{ clipPath: frontClipPath(planet.seed, width), background: planet.colors.front, zIndex: 1 }}
      />
    </>
  );
}
