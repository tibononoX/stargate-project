// The old gate, for players whose graphics card doesn't draw the scene (Gate.tsx; else it is our own, GateModel.tsx), drawn with the live app's art (./art), layered as its SG1Render.jsx: gradients, wormhole,
// iris, back rings, the glyph ring, the frame (with the moving lock chevron), then the lit chevrons. The
// wormhole's surface ripples (EventHorizon, the owner's request), over the art's flat gradient; it opens and closes as the
// show's does (lib/vortex.ts, the owner's request; its vortex in front of the gate is the scene's: GateVortex.tsx).
// Everything it shows comes from the server's gate state.
// In the scene's canvas (a compositor above it in the page: docs/GL_PLAN.md phase 3; the tool that compares the two gates alone), the graphics card draws it
// from the same art (./useGlGate.ts): the page keeps the art's shapes that catch clicks (the wormhole, the iris's
// blades), unseen, and shows the browser's drawing only until the card's is ready.
import type { GateSymbols } from '@stargate/shared';
import { useContext, useEffect, useId, useRef, useState, type MouseEvent } from 'react';
import { LIGHTS_THROUGH_VEIL, gateLights, gateMatrix, gateShade, gateTint, type GateLights, type Veil } from '../../lib/gateLight.ts';
import { send } from '../../lib/socket.ts';
import { serverNow } from '../../lib/store.ts';
import { ChevEight, ChevFive, ChevFour, ChevNine, ChevOne, ChevSeven, ChevSix, ChevThree, ChevTwo } from './art/Chevrons.tsx';
import GateBg from './art/GateBg.tsx';
import GateFrame from './art/GateFrame.tsx';
import Iris from './art/Iris.tsx';
import Ring from './art/Ring.tsx';
import SvgDef from './art/SvgDef.tsx';
import Wormhole from './art/Wormhole.tsx';
import { CompositorContext } from '../useGlCanvas.ts';
import { EventHorizon, type HorizonHandle } from './EventHorizon.tsx';
import { useGlGate } from './useGlGate.ts';
import { useGateMoves, type Played, type Shown } from './useGateMoves.ts';

const CHEVRONS = [ChevOne, ChevTwo, ChevThree, ChevFour, ChevFive, ChevSix, ChevSeven, ChevEight];

/**
 * `still`: the idle gate, not the planet's and not clickable (the planet editor's preview).
 * `light`: the light of the planet's hour (0-255 per channel), multiplied onto the stone: the gate darkens
 * at night like the land around it. The wormhole, the iris and lit chevrons keep their own light; what
 * they cast falls on the land around (PlanetScene), not on the gate's own stone (the owner's choice).
 * `veil`: the air in front of the gate (fog, a dust storm, ash haze): it hides the stone and the iris, and the
 * gate's lights less (they shine through it).
 * `show`: a state to draw instead of the server's (the scene viewer): lit chevrons, the lock chevron, open (it opens and
 * closes as it changes).
 * `played`: a gate a tool plays, in the server's place.
 * `onLights`: told which chevrons it draws lit and whether it is open, whenever that changes: what the
 * landscape lights the ground and the air with comes from here, so a halo never shows on an unlit chevron.
 */
export function GateArt({
  size,
  symbols,
  still = false,
  light = null,
  veil = null,
  show = null,
  played = null,
  onLights,
}: {
  size: number;
  symbols?: GateSymbols | undefined;
  still?: boolean;
  light?: { r: number; g: number; b: number } | null;
  veil?: Veil | null;
  show?: Shown | null;
  played?: Played | null;
  onLights?: (lights: GateLights) => void;
}) {
  const { ring, lit, lockLit, locking, wormhole, irisClosed } = useGateMoves(still, show, played);
  const uid = useId().replace(/:/g, '');
  // The stone: the hour's light and the veil; the iris: the veil; the lit chevrons and the event horizon: part of it.
  const filters = [
    [`gate-light-${uid}`, gateMatrix(gateShade(light), veil)],
    [`gate-iris-${uid}`, gateMatrix(null, veil)],
    [`gate-lights-${uid}`, gateMatrix(null, veil, LIGHTS_THROUGH_VEIL)],
  ] as const;
  const filterOf = (i: number) => (filters[i]![1] ? `url(#${filters[i]![0]})` : undefined);
  const horizonVeil = veil ? { color: veil.color, amount: veil.amount * LIGHTS_THROUGH_VEIL } : null;
  const open = wormhole !== null;
  const disc = wormhole?.disc ?? false;
  const vortex = wormhole?.vortex ?? null;
  const horizon = useRef<HorizonHandle>(null);
  const report = useRef(onLights);
  report.current = onLights;
  useEffect(() => {
    report.current?.(gateLights(lit, lockLit, open, vortex));
  }, [lit, lockLit, open, vortex]);
  useEffect(() => () => report.current?.(gateLights(0, false, false)), []);
  // On the graphics card when the scene's canvas is above it (and has not failed it): shown once its pictures are in,
  // the browser's drawing until then (`glShown`).
  const compositor = useContext(CompositorContext);
  const [failed, setFailed] = useState(false);
  const card = compositor !== null && !failed;
  const [glShown, setGlShown] = useState(false);
  // A new canvas (its context lost and made again): the browser's drawing until the card's gate is drawn on it.
  useEffect(() => setGlShown(false), [compositor]);
  const browser = !card || !glShown;
  const back = useRef<HTMLDivElement>(null);
  const front = useRef<HTMLDivElement>(null);
  const shade = gateShade(light);
  useGlGate(
    back,
    front,
    size,
    {
      ring,
      locking,
      lit,
      lockLit,
      open: disc,
      irisClosed,
      stone: gateTint(shade, veil),
      vortex,
      iris: gateTint(null, veil),
      lights: gateTint(null, veil, LIGHTS_THROUGH_VEIL),
    },
    () => setFailed(true),
    card,
    () => setGlShown(true),
    symbols,
  );

  const layer = { position: 'absolute', left: 0, top: 0, pointerEvents: 'none' } as const;
  const art = (children: React.ReactNode, style?: React.CSSProperties) => (
    <svg xmlns="http://www.w3.org/2000/svg" width={size} height={size} version="1.1" viewBox="0 0 800 800" aria-hidden="true" style={{ overflow: 'visible', ...style }}>
      {children}
    </svg>
  );
  // A layer of the scene's canvas: its place in the page, the gate's top left.
  const anchor = { position: 'absolute', left: 0, top: 0, width: 0, height: 0 } as const;
  // (Where it was clicked, for the other players' event horizon to ripple there.)
  const enter = (e: MouseEvent) => {
    if (still) return;
    const at = horizon.current?.placeOf(e.clientX, e.clientY);
    void send('gate:enter', at ? { at } : {});
  };
  const horizonOn = wormhole && <EventHorizon ref={horizon} size={size} veil={horizonVeil} passage={wormhole.passage} clock={serverNow} />;

  // One tree for both drawings, so that the browser's art stays put (not drawn again) while the card's gate comes:
  // - The browser's gate (`browser`): stacked layers, in the art's order: the wormhole (its rippling surface on a
  //   canvas over it), the iris, the stone, the lit chevrons. The stone's light is a filter applied from outside, to
  //   its own GPU layer: a filter inside the SVG made the browser redraw all of the gate's paths each time the hour's
  //   light changed; from outside, the drawn stone is only re-filtered. Clicks go through the upper layers to the
  //   wormhole.
  // - The graphics card's gate (`card`): its two layers (the event horizon between them), and the art's shapes that
  //   catch clicks, unseen: the wormhole (stepping through, rippling it), the iris's blades (which stop a click on
  //   it). It shows once its pictures are in (drawn by the browser, a fraction of a second; seconds in Firefox while
  //   the scene's shaders compile): the browser's drawing until then (the page no longer freezes as the scene comes
  //   in, so the gate would blink out). `data-gl-z`: between the scene behind the gate and what stands in front of it
  //   (app.css: the gate's z-index).
  return (
    <div className="gateContainer" data-gl-z={card ? '2' : undefined}>
      <div style={{ position: 'relative', width: size, height: size }}>
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width={size}
          height={size}
          version="1.1"
          viewBox="0 0 800 800"
          role="img"
          aria-label="The stargate"
          style={{ overflow: 'visible' }}
          // A press on the wormhole ripples its surface from there (the click itself steps through).
          onPointerDown={(e) => {
            if ((e.target as Element).classList?.contains('wormhole')) horizon.current?.ripple(e.clientX, e.clientY);
          }}
        >
          {browser && <SvgDef />}
          {browser &&
            filters.map(
              ([id, values]) =>
                values && (
                  <filter key={id} id={id} colorInterpolationFilters="sRGB">
                    <feColorMatrix type="matrix" values={values} />
                  </filter>
                ),
            )}
          {open && (
            // (Nothing to press until people may step through.)
            <g style={{ opacity: browser && disc ? 1 : 0, pointerEvents: wormhole.ready ? 'visible' : 'none' }}>
              <Wormhole onEnter={enter} />
            </g>
          )}
        </svg>
        {card && <div ref={back} className="scene-gate-gl" style={anchor} />}
        {/* The browser's gate: its event horizon on a canvas of its own, even with the scene's canvas above. */}
        {browser ? <CompositorContext.Provider value={null}>{horizonOn}</CompositorContext.Provider> : horizonOn}
        {art(
          // Only the blades catch clicks, as when they shared the wormhole's SVG.
          <g style={{ pointerEvents: browser ? 'visiblePainted' : 'visible' }}>
            <Iris irisAnim={irisClosed} />
          </g>,
          browser ? { ...layer, filter: filterOf(1) } : { ...layer, opacity: 0 },
        )}
        {browser && (
          <div style={{ ...layer, width: size, height: size, willChange: 'transform', filter: filterOf(0) }}>
            {art(
              <>
                <GateBg />
                <Ring angle={ring.angle} durationMs={ring.durationMs} symbols={symbols} />
                <GateFrame locking={locking} />
              </>,
            )}
          </div>
        )}
        {card && <div ref={front} className="scene-gate-gl" style={anchor} />}
        {browser &&
          (lit > 0 || lockLit) &&
          art(
            <>
              {CHEVRONS.map((Chevron, i) => (i < lit ? <Chevron key={i} /> : null))}
              {lockLit && <ChevNine locking={locking} />}
            </>,
            { ...layer, filter: filterOf(2) },
          )}
      </div>
    </div>
  );
}
