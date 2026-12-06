// The world's stage in the game's planet editor and at sign-up (the scene viewer's, in its light version): the real
// scene, scaled to its box, at the hour picked (or now) and in the weather picked (or the planet's own); or its star
// system's map (features/StarMap.tsx), the stage's other mode (the owner's request, 2026-12-05). What is picked here is only looked at:
// nothing of it is saved. Two layouts: stacked (the settings window: `WorldStage`, the render sticking to the top of
// what scrolls while the panel under it scrolls, so its parent must hold the whole panel) and split (sign-up, as the
// viewer: `WorldRender` filling the left of the screen, `PreviewControls` in the panel on the right; the owner's
// requests, 2026-12-05).
import { WEATHERS, WEATHER_LABELS, biomeColors, climate, weatherAt, type Environment, type Rgb, type WeatherKind } from '@stargate/shared';
import { useEffect, useMemo, useRef, useState } from 'react';
import type { Veil } from '../../lib/gateLight.ts';
import { serverNow, useStore } from '../../lib/store.ts';
import type { Compositor } from '../../lib/glCompositor.ts';
import { CompositorContext, webgl2Available } from '../useGlCanvas.ts';
import { GateArt } from '../gate/GateArt.tsx';
import { PlanetScene } from '../PlanetScene.tsx';
import { StarMap } from '../StarMap.tsx';
import { Group, Pick, Slider } from './controls.tsx';

/** The scene's height, in the game's pixels: its width follows the box's shape (wider than 16:9 shows more land). */
const HEIGHT = 1080;
/** The width is rounded up to this many pixels, so a window resized a pixel at a time doesn't rebuild the land each time. */
const STEP = 16;

/** What the stage shows and when: the planet or its system's map, the hour picked (null: now), the weather picked. */
export type Preview = {
  mode: 'planet' | 'system';
  setMode: (mode: 'planet' | 'system') => void;
  hour: number | null;
  setHour: (hour: number | null) => void;
  weather: WeatherKind | '';
  setWeather: (weather: WeatherKind | '') => void;
};

export function usePreview(): Preview {
  const [mode, setMode] = useState<'planet' | 'system'>('planet');
  const [hour, setHour] = useState<number | null>(null);
  const [weather, setWeather] = useState<WeatherKind | ''>('');
  return { mode, setMode, hour, setHour, weather, setWeather };
}

/** The moment the stage shows (server time, ms): the hour picked today, or now (undefined). */
function timeOf(env: Environment, hour: number | null): number | undefined {
  if (hour === null) return undefined;
  const dayMs = env.day.minutes * 60_000;
  const days = serverNow() / dayMs + env.day.offset;
  return (Math.floor(days) + hour / 24 - env.day.offset) * dayMs;
}

/**
 * The render: the scene drawn at its box's shape (a screen 1080 game pixels high, as wide as the box makes it), scaled
 * to fill it, the gate where the viewer puts it; or the star system map. Nothing cut but up to a step of land on the right, so
 * the fps counter keeps its corner. `className` places the box.
 */
export function WorldRender({ env, seed, sky, preview, className }: { env: Environment; seed: number; /** Its painted sky (CSS). */ sky: string; preview: Preview; className: string }) {
  const box = useRef<HTMLDivElement>(null);
  // Drawn by the graphics card as the game is (the player's setting, on by default; the owner's request,
  // 2026-12-05), by the browser where there is no WebGL2 or the setting is off.
  const setting = useStore((s) => s.settings.graphicsCard);
  const card = useMemo(() => setting && webgl2Available(), [setting]);
  const [fit, setFit] = useState({ scale: 0.25, width: 1920 });
  const [light, setLight] = useState<Rgb | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  // The scene's canvas, the gate drawn in it too, when the graphics card draws the scene.
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const measure = () => {
      if (el.clientWidth === 0 || el.clientHeight === 0) return;
      const scale = el.clientHeight / HEIGHT;
      const width = Math.max(STEP, Math.ceil(el.clientWidth / scale / STEP) * STEP);
      setFit((old) => (old.width === width && Math.abs(old.scale - scale) < 1e-4 ? old : { scale, width }));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const W = fit.width;
  const gate = useMemo(() => ({ cx: W / 2, top: Math.round(HEIGHT * 0.05), size: Math.min(650, W) }), [W]);
  const time = timeOf(env, preview.hour);
  return (
    <div className={className} ref={box}>
      <div className="vw-mode" role="radiogroup" aria-label="What the stage shows">
        <button type="button" className={preview.mode === 'planet' ? 'vw-mode-on' : undefined} onClick={() => preview.setMode('planet')}>
          Planet
        </button>
        <button type="button" className={preview.mode === 'system' ? 'vw-mode-on' : undefined} onClick={() => preview.setMode('system')}>
          Star system
        </button>
      </div>
      {preview.mode === 'system' ? (
        <StarMap env={env} seed={seed} at={time} place="stage" />
      ) : (
        <div style={{ transform: `scale(${fit.scale})`, transformOrigin: '0 0', width: W, height: HEIGHT, position: 'absolute', left: 0, top: 0 }}>
          <PlanetScene
            planet={{ seed, colors: { ...biomeColors(env, seed), sky }, alarm: false }}
            environment={env}
            {...(time === undefined ? {} : { time })}
            frame={{ width: W, height: HEIGHT, viewportWidth: W, viewportHeight: HEIGHT }}
            gate={gate}
            gl={card}
            onLight={(l, v) => {
              setLight(l);
              setVeil(v);
            }}
            {...(preview.weather ? { weather: preview.weather } : {})}
            onCompositor={setCompositor}
          />
          <div className="designer-gate" style={{ left: gate.cx - gate.size / 2, top: gate.top }}>
            <CompositorContext.Provider value={compositor}>
              <GateArt size={gate.size} still light={light} veil={veil} />
            </CompositorContext.Provider>
          </div>
        </div>
      )}
    </div>
  );
}

/** The hour and the weather to look at it in (only looked at), with the weather usual there. */
export function PreviewControls({ env, seed, preview, ids }: { env: Environment; seed: number; preview: Preview; ids: string }) {
  if (preview.mode !== 'planet') return null;
  const { hour, setHour, weather, setWeather } = preview;
  const time = timeOf(env, hour);
  const usual = Object.entries(climate(env))
    .sort((a, b) => b[1] - a[1])
    .filter(([, share]) => share >= 0.01)
    .map(([w, share]) => `${WEATHER_LABELS[w as WeatherKind].toLowerCase()} ${Math.round(share * 100)} %`)
    .join(', ');
  return (
    <Group id={`${ids}:preview`} title="Look at it">
      <Slider
        label="Hour"
        value={hour ?? 12}
        min={0}
        max={24}
        step={0.05}
        shown={hour === null ? 'now' : `${Math.floor(hour)}h${String(Math.floor((hour % 1) * 60)).padStart(2, '0')}`}
        onChange={setHour}
      />
      <Pick<WeatherKind | ''>
        label="Weather"
        value={weather}
        options={[['', `As it is now (${WEATHER_LABELS[weatherAt(env, seed, time ?? serverNow()).kind]})`], ...WEATHERS.map((w) => [w, WEATHER_LABELS[w]] as const)] as const}
        onChange={setWeather}
      />
      <p className="vw-note">Usual here: {usual}. Only looked at: the weather follows the biome and the air, the same for everyone on the planet.</p>
      <button type="button" className="vw-reset" onClick={() => setHour(null)} disabled={hour === null}>
        Now
      </button>
    </Group>
  );
}

/** The stacked stage (the settings window, /planet): the render on top, sticking as the panel scrolls, then its controls. */
export function WorldStage({ env, seed, sky, ids }: { env: Environment; seed: number; sky: string; ids: string }) {
  const preview = usePreview();
  return (
    <>
      <WorldRender env={env} seed={seed} sky={sky} preview={preview} className="world-frame" />
      <PreviewControls env={env} seed={seed} preview={preview} ids={ids} />
    </>
  );
}
