// The main page, laid out as the live app's StargatePage + Stargate: the planet's landscape, the volume,
// the SGC display (EARTH-mode planets), what happens at the gate, the gate, the DHD and the menu.
import type { OnHorizon, Rgb } from '@stargate/shared';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { characterGate, crossedOf } from '../lib/character/crossing.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import { RAISED } from '../lib/gate3d/layout.ts';
import type { GateSky } from '../lib/gate3d/look.ts';
import { lockChevron } from '../lib/gateGeometry.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { navigate } from '../lib/router.ts';
import { MOBILE_MAX } from '../lib/settings.ts';
import { send, tellCharacter, tellTouch } from '../lib/socket.ts';
import { gateAlert, pageAlert, warningOf } from '../lib/gateAlert.ts';
import { sgcDisplay } from '../lib/state.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';
import type { DhdLink, SceneDhd } from '../lib/dhd/link.ts';
import { Dhd, useDhdLook } from './Dhd.tsx';
import { Gate } from './gate/Gate.tsx';
import { GateStrip, useStrip } from './GateAlert.tsx';
import { Menu } from './Menu.tsx';
import { useGateBox } from './useGateBox.ts';
import { useKeyName } from './useKeyName.ts';
import { PlanetScene, useViewportWidth } from './PlanetScene.tsx';
import { useAmbience } from './useAmbience.ts';
import { useSounds } from './useSounds.ts';
import { CompositorContext } from './useGlCanvas.ts';
import { prepareChart } from '../lib/galaxy/places.ts';
import { prepareSystems } from '../lib/galaxyMap.ts';
import { prepareMap } from '../lib/mapRenderers.ts';
import { VolumeControl } from './VolumeControl.tsx';
import { Sign } from './OwnSign.tsx';

/** The experimental character has walked into the event horizon, as a click on it; into its back, at that place of it; or the vortex has caught him. */
const stepThrough = (how?: OnHorizon | 'vortex') => send('gate:enter', how === 'vortex' ? { vortex: true } : how ? { at: how, behind: true } : {}).then(crossedOf);

export function GatePage() {
  const planet = useStore(currentPlanet);
  const planets = useStore((s) => s.planets);
  const gate = useStore((s) => s.world.gate);
  const connection = useStore((s) => s.world.connection);
  const me = useStore((s) => s.me);
  const dhdOpen = useStore((s) => s.ui.dhdOpen);
  // The land, sky parts and particles drawn by the graphics card (the player's setting, on by default).
  const graphicsCard = useStore((s) => s.settings.graphicsCard);
  // The experimental character (Settings > Experimental).
  const character = useStore((s) => s.settings.character);
  const as = useStore((s) => `${s.world.you?.id}@${s.world.planetId}`);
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
  // Whether the graphics card draws the scene (the DHD with it).
  const [card, setCard] = useState(graphicsCard);
  // Our own gate, as long as the card draws the scene and can draw it; it stands a little higher than the art's.
  const [gateLost, setGateLost] = useState(false);
  const ours = card && !gateLost;
  const [sky, setSky] = useState<GateSky | null>(null);
  const stands = useMemo(() => gateBox && (ours ? { ...gateBox, raised: RAISED } : gateBox), [gateBox, ours]);
  const gateSize = width >= MOBILE_MAX ? 650 : width;
  // The DHD standing by the gate, and the panel (docs/DHD_PLAN.md).
  const [dhdLost, setDhdLost] = useState(false);
  const dhd = useDhdLook(card && !dhdLost);
  const link = useRef<DhdLink>({ light: null }).current;
  const [standsAt, setStandsAt] = useState<{ x: number; y: number; w: number; h: number } | null>(null);
  const placed = useCallback((at: typeof standsAt) => setStandsAt((was) => (was && at && was.x === at.x && was.y === at.y && was.w === at.w && was.h === at.h ? was : at)), []);
  const [near, setNear] = useState(false);
  const useKey = useKeyName(useStore((s) => s.settings.useKey));
  const setUi = useStore((s) => s.setUi);
  const toggleDhd = useCallback(() => setUi((ui) => ({ ...ui, dhdOpen: !ui.dhdOpen })), [setUi]);
  const sceneDhd = useMemo<SceneDhd | null>(() => dhd && { ...dhd, link, onPlaced: placed, onNear: setNear, onUse: toggleDhd }, [dhd, link, placed, toggleDhd]);
  const alert = pageAlert(connection, gateAlert(gate, planets, width < MOBILE_MAX), me != null && me.planetId === null);
  const createPlanet = () => navigate('/signup');
  // (A gate dialling Earth: the room says it, its warning light, its alarm and its display.)
  const strip = useStrip(alert) && !(alert?.tone === 'incoming' && planet?.alarm && card);
  // The star system's and the galaxy's maps ready before they are opened.
  useEffect(() => {
    prepareMap(true);
    prepareChart(6000);
  }, []);
  useEffect(() => prepareSystems(planets, 6500), [planets]);

  return (
    <div className="page">
      {planet && (
        <PlanetScene
          planet={planet}
          gate={stands}
          onGateSky={setSky}
          onLight={(l, v) => {
            setLight(l);
            setVeil(v);
          }}
          lights={lights}
          gl={graphicsCard}
          onCompositor={setCompositor}
          onCard={setCard}
          dhd={sceneDhd}
          warning={warningOf(gate)}
          character={character ? { ...characterGate(gate, stepThrough), shared: { as, say: tellCharacter, touch: tellTouch } } : null}
        />
      )}
      {width >= MOBILE_MAX && (
        <VolumeControl />
      )}
      <GateStrip alert={alert} up={strip} onAct={createPlanet} />
      {planet && (
        <div className="gameContainer">
          {planet.dialMode === 'earth' && (
            <div className={`displayContainer ${dhdOpen ? '' : 'dhdClosed'}`}>
              <div className="inputSequence">
                {sgcDisplay(gate, lockChevron(gate, planet.dialMode, serverNow()).lit).map((box, i) => (
                  <p key={i} className={`symbolLetter ${box.state}`}>
                    <Sign letter={box.letter} address={planet.address} />
                  </p>
                ))}
              </div>
            </div>
          )}
          <div className="stargate" ref={gateRef}>
            <div className="gateContainer gateSpot" style={{ width: gateSize, height: gateSize }} />
            <CompositorContext.Provider value={compositor}>
              <Gate ours={ours} symbols={planet} size={gateSize} light={light} veil={veil} sky={sky} footing={planet.alarm ? 'sgc' : planet.environment.mount} onLights={setLights} onLost={() => setGateLost(true)} />
            </CompositorContext.Provider>
          </div>
          <CompositorContext.Provider value={compositor}>
            <Dhd dhd={dhd} card={card && !dhdLost} link={link} stone={light} onLost={() => setDhdLost(true)} alert={strip ? null : alert} onAct={createPlanet} />
          </CompositorContext.Provider>
          {/* The one standing by the gate, clicked ("Show DHD" does the same: the keyboard and screen readers have that). */}
          {standsAt && (
            <div className="dhdStanding" style={{ left: standsAt.x, top: standsAt.y, width: standsAt.w, height: standsAt.h }} title={dhdOpen ? 'Put the DHD away' : 'Use the DHD'} onClick={toggleDhd} aria-hidden="true">
              {near && <span className="dhdHint">{`${useKey}: ${dhdOpen ? 'step back' : 'use the DHD'}`}</span>}
            </div>
          )}
        </div>
      )}
      <Menu />
    </div>
  );
}
