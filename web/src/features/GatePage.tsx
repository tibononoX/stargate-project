// The main page, laid out as the live app's StargatePage + Stargate: the planet's landscape, the volume,
// the SGC display (EARTH-mode planets), the headline, the gate, the DHD and the menu.
import type { Rgb } from '@stargate/shared';
import { useState } from 'react';
import { lockChevron, wormholeVisible } from '../lib/gateGeometry.ts';
import { gateLights, type Veil } from '../lib/gateLight.ts';
import { navigate } from '../lib/router.ts';
import { MOBILE_MAX } from '../lib/settings.ts';
import { sgcDisplay, topInfo } from '../lib/state.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';
import { Dhd } from './Dhd.tsx';
import { GateArt } from './gate/GateArt.tsx';
import { Menu } from './Menu.tsx';
import { useGateBox } from './useGateBox.ts';
import { PlanetScene, useViewportWidth } from './PlanetScene.tsx';
import { useSounds } from './useSounds.ts';

/** Phases in which the lock chevron is lit (the address locked, the gate opening or open). */
const LOCKED = new Set(['sealing', 'locked', 'opening', 'open', 'closing']);

export function GatePage() {
  const planet = useStore(currentPlanet);
  const planets = useStore((s) => s.planets);
  const gate = useStore((s) => s.world.gate);
  const connection = useStore((s) => s.world.connection);
  const me = useStore((s) => s.me);
  const dhdOpen = useStore((s) => s.ui.dhdOpen);
  const volume = useStore((s) => s.settings.volume);
  const setSettings = useStore((s) => s.setSettings);
  const width = useViewportWidth();
  useSounds();
  const [gateRef, gateBox] = useGateBox();
  const [light, setLight] = useState<Rgb | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  const head = topInfo(gate, planet, planets);

  return (
    <div className="page">
      {planet && (
        <PlanetScene
          planet={planet}
          gate={gateBox}
          onLight={(l, v) => {
            setLight(l);
            setVeil(v);
          }}
          lights={gateLights(gate?.chevrons ?? 0, !!gate && (LOCKED.has(gate.phase) || lockChevron(gate, planet.dialMode, serverNow()).lit), wormholeVisible(gate))}
        />
      )}
      {width >= MOBILE_MAX && (
        <div className="volumeControl">
          <label className="volumeRange">
            {Math.floor(volume * 100)}%
            <input type="range" title="Volume slider" min={0} max={1} step={0.02} value={volume} onChange={(e) => setSettings({ volume: e.target.valueAsNumber })} />
          </label>
        </div>
      )}
      {(connection !== 'online' || (me && me.planetId === null)) && (
        <p className="notice">
          {connection === 'connecting' && 'Connecting...'}
          {connection === 'offline' && 'Connection lost, retrying...'}
          {connection === 'online' && (
            <>
              Your account has no planet yet.{' '}
              <button type="button" className="noticeLink" onClick={() => navigate('/signup')}>
                Create it
              </button>
            </>
          )}
        </p>
      )}
      {planet && (
        <div className="gameContainer">
          {planet.dialMode === 'earth' && (
            <div className={`displayContainer ${dhdOpen ? '' : 'dhdClosed'}`}>
              <div className="inputSequence">
                {sgcDisplay(gate, lockChevron(gate, planet.dialMode, serverNow()).lit).map((box, i) => (
                  <p key={i} className={`symbolLetter ${box.state}`}>
                    {box.letter}
                  </p>
                ))}
              </div>
            </div>
          )}
          <p className="topInfo">
            <span className={`headText ${head.kind}`}>{head.text}</span>
          </p>
          <div className="stargate" ref={gateRef}>
            <GateArt size={width >= MOBILE_MAX ? 650 : width} light={light} veil={veil} />
          </div>
          <Dhd />
        </div>
      )}
      <Menu />
    </div>
  );
}
