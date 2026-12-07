// Many real beaches at once (web/seas.html in development, /tools/seas for admins), to look at their sea (lib/sea.ts, lib/glSea.ts) as the
// worlds really have it, not a scene set by hand (the owner's rule for the skies: web/skies.html): each a world by its
// seed at a moment of its own day, its own weather, the whole scene drawn by the game: one filling the window, the next at a
// click (the owner's request, 2026-12-07: the sheet's were too small); or, with ?sheet or anything below, one after the
// other on one stage, each then laid on the sheet.
// ?seeds=54,4 (&ats=mxav7cry,...: at those moments, as the labels have them; or &from=1: the first `count` beaches from there) &count=12 &hour=6 (none: the hours in turn) &day=0
// &wind=8,20 (each world at its first moment with such a wind at the gate, m/s) &sun=-4,12 (and its sun that high) &lamp=sun or moon (and the sun, or a bright moon at night, up in the middle of the view) &weather=storm (that
// one for all) &film=700 (one place, then again every so many ms, `count` times) &variant=cliffs &tweaks=wind:0.8,rain:0.5 (lib/weatherTweaks.ts) &gate &bare (without what stands round the gate) &view=390,844 (a screen of that size: a phone, a big one) &stage (the first one, as that screen shows it) &svg (as the browser draws it) &cols=2 &crop=x,y,w,h (of 1920 x 1080) &settle=900 (ms each)
import { biomeColors, seededPlanet, skyClock, variantOf, weatherAt, windAt, type Environment, type Rgb, type WeatherKind } from '@stargate/shared';
import { useEffect, useMemo, useState, type CSSProperties } from 'react';
import { createRoot } from 'react-dom/client';
import '../app.css';
import { GateArt } from '../features/gate/GateArt.tsx';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { SceneStage } from '../features/SceneStage.tsx';
import { CompositorContext } from '../features/useGlCanvas.ts';
import type { Veil } from '../lib/gateLight.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import type { WeatherTweaks } from '../lib/weatherTweaks.ts';
import { skyPoint } from '../lib/skyProjection.ts';
import { timeAt } from '../viewer/conditions.ts';

const q = new URLSearchParams(location.search);
/** The screen, and the scene on it (at least 1920 by 1080, as the game's). */
const [VIEW_W, VIEW_H] = (q.get('view') ?? '1920,1080').split(',').map(Number) as [number, number];
const [WIDTH, HEIGHT] = [Math.max(1920, VIEW_W), Math.max(1080, VIEW_H)];
const pair = (name: string) => q.get(name)?.split(',').map(Number) as [number, number] | undefined;
const count = Number(q.get('count') ?? 12);
const cols = Number(q.get('cols') ?? 2);
const settle = Number(q.get('settle') ?? 900);
const weather = (q.get('weather') ?? undefined) as WeatherKind | undefined;
const tweaks = q.get('tweaks') ? (Object.fromEntries(q.get('tweaks')!.split(',').map((t) => t.split(':')).map(([k, v]) => [k, Number(v)])) as WeatherTweaks) : undefined;
const [wind, sun] = [pair('wind'), pair('sun')];
const [x0, y0, w0, h0] = (q.get('crop') ?? '0,330,1920,480').split(',').map(Number) as [number, number, number, number];
/** A fixed day, so that a sheet shows the same seas again after a change. */
const TODAY = 1_796_500_000_000;
const GATE = { cx: VIEW_W / 2, top: Math.round(VIEW_H * 0.05), size: Math.min(650, VIEW_W) };

type Place = { seed: number; env: Environment; at: number; label: string };

function placeOf(seed: number, nth: number): Place | null {
  const own = seededPlanet(seed);
  if (own.biome !== 'beach') return null;
  const env = q.has('variant') ? ({ ...own, variant: q.get('variant')! } as Environment) : own;
  let at = timeAt(env, q.has('hour') ? Number(q.get('hour')) : 6 + ((nth * 37) % 130) / 10, Number(q.get('day') ?? 0), TODAY);
  const lamp = q.get('lamp');
  if (wind || sun || lamp) {
    const within = (v: number, range?: [number, number]) => !range || (v >= range[0] && v <= range[1]);
    const step = (env.day.minutes * 60_000) / 97;
    let found = false;
    for (let k = 0; k < 4000 && !found; k++) {
      at = TODAY + k * step;
      const clock = skyClock(env, seed, at);
      found = within(windAt(env, seed, at).mean, wind) && within(clock.sun.altitude, sun);
      const shows = (b: { altitude: number; across: number }) => b.altitude > 0.5 && Math.abs(skyPoint(b, WIDTH, 464).x - WIDTH / 2) < 700;
      if (found && lamp) found = weatherAt(env, seed, at).cover < 0.5 && (lamp === 'sun' ? shows(clock.sun) : clock.sun.altitude < -10 && clock.moons.some((m) => shows(m) && m.altitude < 45 && m.illumination > 0.5));
    }
    if (!found) return null;
  }
  const asked = q.get('ats')?.split(',')[nth];
  at = asked ? parseInt(asked, 36) : Math.round(at);
  const w = weatherAt(env, seed, at, weather);
  const label = `${seed} ${variantOf(env, seed)} · ${w.kind} · wind ${windAt(env, seed, at, w).mean.toFixed(1)} m/s · sun ${skyClock(env, seed, at).sun.altitude.toFixed(0)}° · ${at.toString(36)}`;
  return { seed, env, at, label };
}

const film = Number(q.get('film') ?? 0);
const places: Place[] = [];
if (q.has('seeds')) q.get('seeds')!.split(',').forEach((s, n) => ((p) => p && places.push(p))(placeOf(Number(s), n)));
else for (let seed = Number(q.get('from') ?? 1); places.length < count && seed < 1e6; seed++) ((p) => p && places.push(p))(placeOf(seed, places.length));

if (film) places.splice(0, places.length, ...Array.from({ length: count }, (_, i) => ({ ...places[0]!, label: `+${((i * film) / 1000).toFixed(1)} s` })));

const tile = { w: Math.floor(innerWidth / cols) - 3, h: 0 };
tile.h = Math.round((tile.w * h0) / w0);

/** Lays the scene's picture on the sheet; false: its canvas holds none in this frame (it was not drawn in it). */
function lay(sheet: HTMLCanvasElement, nth: number): boolean {
  const canvas = document.querySelector<HTMLCanvasElement>('.planet-scene canvas');
  const out = sheet.getContext('2d');
  if (!canvas || !out) return false;
  const dot = new OffscreenCanvas(1, 1).getContext('2d')!;
  dot.drawImage(canvas, canvas.width / 2, canvas.height - 4, 1, 1, 0, 0, 1, 1);
  if (dot.getImageData(0, 0, 1, 1).data[3] === 0) return false;
  const [tx, ty] = [(nth % cols) * (tile.w + 3), Math.floor(nth / cols) * (tile.h + 3)];
  const k = canvas.width / WIDTH;
  out.imageSmoothingQuality = 'high';
  out.drawImage(canvas, x0 * k, y0 * k, w0 * k, h0 * k, tx, ty, tile.w, tile.h);
  out.font = '11px sans-serif';
  out.lineWidth = 3;
  out.strokeStyle = 'rgba(0, 0, 0, 0.7)';
  out.fillStyle = '#fff';
  out.strokeText(places[nth]!.label, tx + 4, ty + 12);
  out.fillText(places[nth]!.label, tx + 4, ty + 12);
  return true;
}

function Seas() {
  const [nth, setNth] = useState(0);
  const [sheet, setSheet] = useState<HTMLCanvasElement | null>(null);
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  const [light, setLight] = useState<{ light: Rgb | null; veil: Veil | null }>({ light: null, veil: null });
  const place = places[film ? 0 : Math.min(nth, places.length - 1)]!;
  const colors = useMemo(() => ({ ...biomeColors(place.env, place.seed), sky: '#87ceeb' }), [place]);
  useEffect(() => {
    if (!sheet || !compositor || nth >= places.length) return;
    let frame = 0;
    // Right after the scene's own frame, while its canvas still holds it: each frame until one was drawn.
    const grab = () => {
      if (lay(sheet, nth)) {
        document.title = nth + 1 < places.length ? `Real seas (${nth + 1} of ${places.length})` : 'Real seas (drawn)';
        setNth(nth + 1);
        // Not an animation: the next frame's picture.
      } else frame = requestAnimationFrame(grab);
    };
    // (The first waits for the shaders, lib/glProgram.ts.)
    // Not an animation: the next frame's picture.
    const timer = setTimeout(() => (frame = requestAnimationFrame(grab)), nth === 0 ? Number(q.get('first') ?? 9000) : film || settle);
    return () => {
      clearTimeout(timer);
      cancelAnimationFrame(frame);
    };
  }, [sheet, compositor, nth]);
  const keep = q.has('stage');
  const left = places.length - nth;
  return (
    <>
      <div style={{ position: 'fixed', left: 0, top: 0, width: WIDTH, height: HEIGHT, transform: `scale(${keep ? innerWidth / VIEW_W : 0.05})`, transformOrigin: '0 0', zIndex: keep ? 2 : 0 }}>
        <PlanetScene
          planet={{ seed: place.seed, colors, alarm: false }}
          environment={place.env}
          time={place.at}
          frame={{ width: WIDTH, height: HEIGHT, viewportWidth: VIEW_W, viewportHeight: VIEW_H }}
          gate={q.has('bare') ? null : GATE}
          gl={!q.has('svg')}
          {...(weather ? { weather } : {})}
          {...(tweaks ? { tweaks } : {})}
          onLight={(l, v) => setLight({ light: l, veil: v })}
          onCompositor={setCompositor}
        />
        {q.has('gate') && (
          <div style={{ position: 'absolute', left: GATE.cx - GATE.size / 2, top: GATE.top }}>
            <CompositorContext.Provider value={compositor}>
              <GateArt size={GATE.size} still light={light.light} veil={light.veil} />
            </CompositorContext.Provider>
          </div>
        )}
      </div>
      <canvas ref={setSheet} width={innerWidth} height={Math.ceil(places.length / cols) * (tile.h + 3)} style={{ position: 'relative', zIndex: 1, background: '#111', display: keep ? 'none' : 'block' }} />
      {!keep && (
        <div style={BAR}>
          <a href={location.pathname} style={{ color: '#ee7f4f' }}>
            One at a time
          </a>
          {left > 0 && <span>Drawing {places.length - left + 1} of {places.length}</span>}
        </div>
      )}
    </>
  );
}

const BAR: CSSProperties = { position: 'fixed', zIndex: 3, left: '50%', bottom: 12, transform: 'translateX(-50%)', display: 'flex', alignItems: 'center', gap: 12, padding: '6px 12px', background: 'rgba(30, 28, 28, 0.85)', color: '#e6dcd2', font: "14px 'Exo 2', sans-serif", whiteSpace: 'nowrap' };
const BUTTON: CSSProperties = { padding: '4px 12px', font: 'inherit', color: 'white', background: 'rgb(83, 81, 81)', border: 'solid 2px rgb(61, 45, 37)', borderRadius: 4, cursor: 'pointer' };

/** One beach filling the window, as the game shows it, its sea moving; the others at a click. */
function OneSea() {
  const [nth, setNth] = useState(0);
  const [[w, h], setSize] = useState([innerWidth, innerHeight]);
  useEffect(() => {
    const measure = () => setSize([innerWidth, innerHeight]);
    addEventListener('resize', measure);
    return () => removeEventListener('resize', measure);
  }, []);
  const place = places[nth]!;
  const planet = useMemo(() => ({ seed: place.seed, colors: { ...biomeColors(place.env, place.seed), sky: '#87ceeb' }, alarm: false }), [place]);
  const go = (by: number) => setNth((nth + by + places.length) % places.length);
  return (
    <div style={{ position: 'fixed', inset: 0, overflow: 'hidden' }}>
      <SceneStage away={false} planet={planet} environment={place.env} time={place.at} frame={{ width: Math.max(1920, w), height: Math.max(1080, h), viewportWidth: w, viewportHeight: h }} gate={{ cx: w / 2, top: Math.round(h * 0.05), size: Math.min(650, w) }} gl />
      <div style={BAR}>
        <button type="button" style={BUTTON} onClick={() => go(-1)}>
          Previous
        </button>
        <span>
          {nth + 1} of {places.length}: seed {place.label.split(' · ').slice(0, -1).join(', ')}
        </span>
        <button type="button" style={BUTTON} onClick={() => go(1)}>
          Next
        </button>
        <a href="?sheet" style={{ color: '#ee7f4f' }}>
          All at once
        </a>
      </div>
    </div>
  );
}

createRoot(document.getElementById('root')!).render(q.size > 0 ? <Seas /> : <OneSea />);
