// Play in 3D's Debug tab, "On the planet": this world's biomes as its land is painted near one (coverMap.ts; docs/biomes-plan/05, phase 0), each with
// its share of the land, a click taking one to its nearest place; those it has none of, said so.
import { HelpTip } from '../../features/HelpTip.tsx';
import { COVERS, coverShares, NOT_ON_MAPS } from './coverMap.ts';
import { planetMade } from './globe.ts';

export function BiomesHere({ go }: { go: (cover: number) => void }) {
  const made = planetMade();
  const shares = made ? coverShares(made.map) : null;
  return (
    <div className="camera-biomes">
      <span>
        Its biomes
        <HelpTip label="Its biomes">
          This world's biomes as its land is painted near you, each with how much of its land it covers. A click takes you to its nearest place, flying or on
          foot; one it has none of can't be clicked. Beaches, wet ground and lava are not listed, narrower than its map's squares: beaches lie along its coasts; lava, ash and hot springs round its live volcanoes; marsh, swamp, bog and mangrove by its lakes and its quiet shores; a dry land's green banks along its rivers.
        </HelpTip>
      </span>
      {shares ? (
        COVERS.map((name, k) => NOT_ON_MAPS.includes(name) ? null : (
          <button key={name} type="button" disabled={!(shares[k]! > 0)} onClick={() => go(k)} title={shares[k]! > 0 ? `To the nearest ${name}` : `This world has no ${name}`}>
            {name} <output>{shares[k]! > 0 ? `${shares[k]! < 0.01 ? (shares[k]! * 100).toFixed(1) : Math.round(shares[k]! * 100)} %` : 'none'}</output>
          </button>
        ))
      ) : (
        <output>Its planet is still being made.</output>
      )}
    </div>
  );
}
