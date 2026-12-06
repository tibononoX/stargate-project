// The scene viewer's picture: the planet's scene and its gate, at the moment held or playing (play.ts). On its own, so that
// only it is drawn again as the time plays, not the panel's hundred controls.
import type { GasGiant } from '@stargate/shared';
import { useState, type ComponentProps } from 'react';
import { GateArt } from '../features/gate/GateArt.tsx';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { CompositorContext } from '../features/useGlCanvas.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { usePlayTime, type Play } from './play.ts';

type Scene = Omit<ComponentProps<typeof PlanetScene>, 'gate' | 'lights' | 'onLight' | 'onCompositor' | 'time' | 'giant'>;

export function Stage({ play, dayMs, time, gate, open, chevrons, giant, ...scene }: Scene & { play: Play | null; dayMs: number; /** The moment held; undefined: live. */ time: number | undefined; gate: { cx: number; top: number; size: number }; open: boolean; chevrons: number; giant: GasGiant | null | undefined }) {
  const playing = usePlayTime(play, dayMs);
  const at = playing ?? time;
  const [light, setLight] = useState<{ r: number; g: number; b: number } | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  // What the gate art draws lit (its own report): the halos and the light on the ground follow it.
  const [lights, setLights] = useState<GateLights>(() => gateLights(0, false, false));
  // The scene's canvas, the gate drawn in it too, when the graphics card draws the scene.
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  return (
    <>
      <PlanetScene
        // Never keyed by the seed or the screen: a new scene in the same component keeps its graphics card's contexts
        // (a remount made them all again, every shader compiled anew: slow, and very slow in Firefox).
        {...scene}
        gate={gate}
        giant={giant}
        onLight={(l, v) => {
          setLight(l);
          setVeil(v);
        }}
        lights={lights}
        {...(at === undefined ? {} : { time: at })}
        onCompositor={setCompositor}
      />
      <div className="designer-gate" style={{ position: 'absolute', left: gate.cx - gate.size / 2, top: gate.top, width: gate.size, height: gate.size }}>
        <CompositorContext.Provider value={compositor}>
          <GateArt size={gate.size} still light={light} veil={veil} show={{ chevrons: open ? 7 : chevrons, lock: open || chevrons >= 7, open }} onLights={setLights} />
        </CompositorContext.Provider>
      </div>
    </>
  );
}
