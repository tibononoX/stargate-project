// The main page, laid out as the live app's StargatePage + Stargate: the planet's landscape, the volume,
// the SGC display (EARTH-mode planets), the headline, the gate, the DHD and the menu.
import type { Rgb } from '@stargate/shared';
import { useState } from 'react';
import { characterGate, crossedOf } from '../lib/character/crossing.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import { lockChevron } from '../lib/gateGeometry.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { navigate } from '../lib/router.ts';
import { MOBILE_MAX } from '../lib/settings.ts';
import { send } from '../lib/socket.ts';
import { sgcDisplay, topInfo } from '../lib/state.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';
import { Dhd } from './Dhd.tsx';
import { GateArt } from './gate/GateArt.tsx';
import { Menu } from './Menu.tsx';
import { useGateBox } from './useGateBox.ts';
import { PlanetScene, useViewportWidth } from './PlanetScene.tsx';
import { useAmbience } from './useAmbience.ts';
import { useSounds } from './useSounds.ts';
import { CompositorContext } from './useGlCanvas.ts';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../lib/volume.ts';
import { rangeFill } from './rangeFill.ts';

/** The experimental character has walked into the event horizon: as a click on it. */
const stepThrough = () => send('gate:enter', {}).then(crossedOf);

export function GatePage() {
  const planet = useStore(currentPlanet);
  const planets = useStore((s) => s.planets);
  const gate = useStore((s) => s.world.gate);
  const connection = useStore((s) => s.world.connection);
  const me = useStore((s) => s.me);
  const dhdOpen = useStore((s) => s.ui.dhdOpen);
  const volume = useStore((s) => s.settings.volume);
  // The land, sky parts and particles drawn by the graphics card (the player's setting, on by default).
  const graphicsCard = useStore((s) => s.settings.graphicsCard);
  // The experimental character (Settings > Experimental).
  const character = useStore((s) => s.settings.character);
  const setSettings = useStore((s) => s.setSettings);
  const width = useViewportWidth();
  useSounds();
  useAmbience();
  const [gateRef, gateBox] = useGateBox();
  const [light, setLight] = useState<Rgb | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  // The gate's lights as the gate art draws them (its own report): the halos and the light on the ground follow.
  const [lights, setLights] = useState<GateLights>(() => gateLights(0, false, false));
  // The scene's canvas, the gate drawn in it too (docs/GL_PLAN.md phase 3), when the graphics card draws the scene.
  const [compositor, setCompositor] = useState<Compositor | null>(null);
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
          lights={lights}
          gl={graphicsCard}
          onCompositor={setCompositor}
          character={character ? characterGate(gate, stepThrough) : null}
        />
      )}
      {width >= MOBILE_MAX && (
        <div className="volumeControl">
          <label className="volumeRange">
            {volumeShown(volume)}%
            <input type="range" className="ui-range" title="Master volume" min={0} max={1} step={VOLUME_STEP} value={sliderPosition(volume)} style={rangeFill(sliderPosition(volume))} onChange={(e) => setSettings({ volume: gainOf(e.target.valueAsNumber) })} />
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
            <CompositorContext.Provider value={compositor}>
              <GateArt size={width >= MOBILE_MAX ? 650 : width} light={light} veil={veil} onLights={setLights} />
            </CompositorContext.Provider>
          </div>
          <Dhd />
        </div>
      )}
      <Menu />
    </div>
  );
}
