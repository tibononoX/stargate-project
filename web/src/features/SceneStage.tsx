// A planet's scene and its gate as the scene viewer, the editor and sign-up show them, kept loaded while the star system map
// is shown in their place (`away`; the owner's request, 2026-12-06: coming back from the map made the scene, its canvas and
// every shader again, over a second). Meanwhile it is hidden, asleep (lib/glCompositor.ts `sleep`: nothing drawn) and as it
// was left: a world changed on the map is only made when one comes back to it.
import { memo, useEffect, useMemo, useRef, useState, type ComponentProps, type ComponentType } from 'react';
import type { Compositor } from '../lib/glCompositor.ts';
import { RAISED } from '../lib/gate3d/layout.ts';
import type { GateSky } from '../lib/gate3d/look.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { serverNow } from '../lib/store.ts';
import { Gate } from './gate/Gate.tsx';
import type { GateModel } from './gate/GateModel.tsx';
import type { Played } from './gate/useGateMoves.ts';
import { PlanetScene } from './PlanetScene.tsx';
import { CompositorContext } from './useGlCanvas.ts';
import type { GateSymbols } from '@stargate/shared';

type Scene = Omit<ComponentProps<typeof PlanetScene>, 'gate' | 'lights' | 'onLight' | 'onCompositor' | 'time'> & {
  /** The moment shown; undefined: live. */
  time: number | undefined;
  gate: { cx: number; top: number; size: number };
  /** What is lit on the gate (none: at rest). */
  show?: ComponentProps<typeof GateModel>['show'];
  /** A gate a tool plays, in the server's place. */
  played?: Played | null;
  /** The live app's art, even where the card draws ours (the tool that compares them: docs/GATE_PLAN.md); in ours' place, a tool's; its ring turned by hand. */
  art?: boolean;
  model?: ComponentType<ComponentProps<typeof GateModel>> | undefined;
  turned?: number;
  /** The gate whose symbols its ring has; none: Earth's. */
  symbols?: GateSymbols | undefined;
};

/** Opened on the map: the scene is made ready behind it after this long, ms. */
const BEHIND = 1500;

export function SceneStage({ away, ...now }: Scene & { away: boolean }) {
  const [met, meet] = useState(!away);
  useEffect(() => {
    if (met) return;
    const timer = setTimeout(() => meet(true), away ? BEHIND : 0);
    return () => clearTimeout(timer);
  }, [met, away]);
  // As it was left: the same props, so nothing of it is drawn again (but the time, held where it was).
  const left = useRef<Scene | null>(null);
  if (!away) left.current = null;
  else if (met) left.current ??= { ...now, time: now.time ?? serverNow() };
  if (away && !met) return null;
  return <Kept {...(left.current ?? now)} away={away} />;
}

const Kept = memo(function Kept({ away, time, gate, show, played = null, art = false, model, turned = 0, symbols, ...scene }: Scene & { away: boolean }) {
  const [light, setLight] = useState<{ r: number; g: number; b: number } | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  const [sky, setSky] = useState<GateSky | null>(null);
  // Our own gate, as long as the graphics card draws the scene and can draw it.
  const [card, setCard] = useState(!!scene.gl);
  const [lost, setLost] = useState(false);
  const ours = card && !lost && !art;
  // What the gate art draws lit (its own report): the halos and the light on the ground follow it.
  const [lights, setLights] = useState<GateLights>(() => gateLights(0, false, false));
  // (Our own gate stands higher.)
  const stands = useMemo(() => (ours ? { ...gate, raised: RAISED } : gate), [gate, ours]);
  // The scene's canvas, the gate drawn in it too, when the graphics card draws the scene.
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  // (After its layers' own effects: back in view, what changed is drawn before the page paints.)
  useEffect(() => {
    compositor?.sleep(away);
  }, [compositor, away]);
  return (
    <div className={away ? 'scene-away' : undefined} aria-hidden={away || undefined}>
      <PlanetScene
        // Never keyed by the seed or the screen: a new scene in the same component keeps its graphics card's contexts
        // (a remount made them all again, every shader compiled anew: slow, and very slow in Firefox).
        {...scene}
        gate={stands}
        onLight={(l, v) => {
          setLight(l);
          setVeil(v);
        }}
        onGateSky={setSky}
        onCard={setCard}
        lights={lights}
        {...(time === undefined ? {} : { time })}
        onCompositor={setCompositor}
      />
      <div className="designer-gate" style={{ left: gate.cx - gate.size / 2, top: gate.top, width: gate.size, height: gate.size }}>
        <CompositorContext.Provider value={compositor}>
          <Gate ours={ours} symbols={symbols} model={model} size={gate.size} light={light} veil={veil} sky={sky} footing={scene.planet.alarm ? 'sgc' : (scene.environment?.mount ?? scene.planet.environment?.mount ?? 'ramp')} turned={turned} still played={played} {...(show ? { show } : {})} onLights={setLights} onLost={() => setLost(true)} />
        </CompositorContext.Provider>
      </div>
    </div>
  );
});
