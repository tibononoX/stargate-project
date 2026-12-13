// The wormhole one travels through, on its own (web/wormhole.html, /tools/wormhole on the hub; the owner's request, 2026-12-12; docs/WORMHOLE_PLAN.md): a
// trip from one canon world to another as Play in 3D makes it (lib/wormhole/), played, held, or moved along by hand; beside it the galaxy from above, with
// the way its address draws (the galaxy explorer's white line), the tube as it follows it, and where one is on it; a slider for each of its numbers.
// With its sound (lib/wormhole/sound.ts; 2026-12-13), heard from the first click on the page as it plays, its levels on sliders too.
// Nothing is kept but which sections are open, and what "Save as new defaults" writes in the code. ?from=Earth&to=Chulak&load=8&at=6.2 (held there)&bare.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import '../../app.css';
import { SaveDefaults } from '../../features/SaveDefaults.tsx';
import { Check, Group, Pick, Slider } from '../../features/world/controls.tsx';
import { audio } from '../../lib/audio.ts';
import { chart } from '../../lib/galaxy/atlas.ts';
import { GALAXY_RADIUS, apart, fromLetters, wormholeWay, type Vec3 } from '../../lib/galaxy/system.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { heardVolume } from '../../lib/settings.ts';
import { WormholeRenderer } from '../../lib/wormhole/glWormhole.ts';
import { OFF_DB, WORMHOLE_SOUND, WORMHOLE_SOUND_DEFAULTS, type WormholeSound } from '../../lib/wormhole/sound.ts';
import { ARRIVAL, Trip, WORMHOLE, WORMHOLE_DEFAULTS, seedOf, type WormholeParams } from '../../lib/wormhole/trip.ts';
import { PLACES } from '../../lib/wormhole/tunnel.ts';
import { useStore } from '../../lib/store.ts';
import './wormhole.css';

const { system, worlds: CANON } = chart();
const asked = new URLSearchParams(location.search);
const world = (name: string | null, or: string) => (CANON.find((w) => w.name === name) ?? CANON.find((w) => w.name === or))!.name;
const numberAsked = (name: string, or: number) => (Number.isFinite(Number(asked.get(name) ?? NaN)) ? Number(asked.get(name)) : or);
/** A step of the trip, s, as it is worked out up to a moment. */
const STEP = 1 / 120;

type Row = { key: keyof WormholeParams; label: string; min: number; max: number; step: number; unit: string; /** What it says at 0. */ none: string | undefined };
const row = (key: keyof WormholeParams, label: string, min: number, max: number, step: number, unit = '', none?: string): Row => ({ key, label, min, max, step, unit, none });
const GROUPS: readonly { title: string; tip?: string; rows: readonly Row[] }[] = [
  {
    title: 'The tube',
    tip: 'Lengths are in the tube’s own radii. It makes every turn of the way the address draws, in order, each a bend no sharper than this, with its straight stretches between them: the more the way winds, the longer the trip. Past the longest it may last, the way’s smallest zigzags are eased first. The eye leans into the bends as a flier does; none of that, and no trembling, for who asks their system for less motion.',
    rows: [
      row('speed', 'Speed', 4, 40, 0.5, ' radii/s'),
      row('least', 'Shortest time in it', 2, 20, 0.5, ' s'),
      row('most', 'Longest its turns make it', 4, 40, 0.5, ' s'),
      row('tightest', 'Sharpest bend', 6, 60, 1, ' radii'),
      row('straights', 'Straight between its bends', 0, 400, 5, ' radii in all'),
      row('swayFar', 'Its own sway', 0, 3, 0.05, ' radii'),
      row('swayLong', 'Its sway, how long', 15, 120, 1, ' radii'),
      row('turns', 'The eye turns after it', 0.05, 1.5, 0.01, ' s'),
      row('leans', 'Leans into the sharpest bend', 0, 45, 1, '°'),
      row('trembles', 'Trembles', 0, 1, 0.05, '°'),
      row('wide', 'How wide the view is', 35, 100, 1, '°'),
    ],
  },
  {
    title: 'The bands of light',
    tip: 'Light running through the wall, some of it overtaking you, some coming at you. One passing lights the whole view: never more often than one and a half times a second, for players sensitive to flashes; and none for who asks their system for less motion.',
    rows: [row('apartLeast', 'Between two, at least', 0.67, 4, 0.05, ' s'), row('apartMost', 'Between two, at most', 0.7, 6, 0.05, ' s'), row('bright', 'How bright', 0, 2.5, 0.05), row('long', 'How long', 0.3, 5, 0.05, ' radii'), row('comes', 'Coming at you', 2, 30, 0.5, ' radii/s'), row('overtakes', 'Overtaking you', 2, 30, 0.5, ' radii/s')],
  },
  {
    title: 'The stars and the blue bands',
    tip: 'As in the 1994 movie and in season 1: the tunnel opens on the dark, stars close in round a hole, which is squeezed flat into a slit, then a band of blue cloud comes above you and one below, more stars streaming out of the slit between them. All of it follows the way, its bends wider meanwhile. The tunnel closes round you again, and they come back after a while; or the world is there, and the light at the end comes between the bands. None of it for who asks their system for less motion.',
    rows: [
      row('slitAt', 'The first star, soonest', 0, 20, 0.1, ' s after stepping in', 'never'),
      row('slitPace', 'How fast they close in', 0.5, 2, 0.05, ' × the show'),
      row('slitBright', 'How bright the stars are', 0, 2, 0.05),
      row('slitThick', 'How thick', 0.4, 2.5, 0.05, ' ×'),
      row('stream', 'Streaming on', 0, 2, 0.05, ' ×', 'none'),
      row('bandsLast', 'The bands last', 1, 15, 0.5, ' s'),
      row('bandsBends', 'The way’s bends meanwhile', 1, 4, 0.05, ' × wider'),
      row('bandsWide', 'How wide they are', 0.2, 2.5, 0.05, ' ×'),
      row('bandsGlow', 'How bright they are', 0, 2.5, 0.05),
      row('bandsPale', 'How pale a blue', 0, 1, 0.05, ' (1: season 1)'),
      row('slitAgain', 'Once more after', 5, 60, 1, ' s of tunnel'),
    ],
  },
  {
    title: 'The wall',
    rows: [row('glow', 'Its own glow', 0, 1.5, 0.01), row('thick', 'How thick it is', 0.1, 1, 0.01), row('ribs', 'Its folds across', 0.5, 5, 0.1, ' ×'), row('exposure', 'Drawn out by the speed', 0, 0.12, 0.002, ' s'), row('stars', 'The stars outside', 0, 2.5, 0.05), row('specks', 'Specks rushing past', 0, 2, 0.05, '', 'none')],
  },
];

/** Its sound's sliders, dB over what each part is as made. */
const LEVELS: readonly { key: Exclude<keyof WormholeSound, 'falls'>; label: string }[] = [
  { key: 'whole', label: 'All of it' },
  { key: 'rumble', label: 'The rumble' },
  { key: 'body', label: 'The roar' },
  { key: 'air', label: 'The air' },
  { key: 'glints', label: 'The glassy streaks' },
  { key: 'bands', label: 'Bands passing' },
  { key: 'entry', label: 'Stepping in' },
  { key: 'stars', label: 'The stars closing in' },
  { key: 'clouds', label: 'The clouds between the bands' },
  { key: 'voices', label: 'The far voices' },
  { key: 'arrival', label: 'Coming out' },
];
const dB = (v: number) => (v <= OFF_DB ? 'off' : `${v > 0 ? '+' : ''}${v} dB`);

/** The trip as it is `at` seconds in, its world there after `load`. */
function tripAt(way: readonly Vec3[], seed: number, load: number, params: WormholeParams, calm: boolean, at: number): Trip {
  const trip = new Trip(way, seed, load, params, calm);
  while (trip.time < at && !trip.over) onBy(trip, load, Math.min(STEP, at - trip.time));
  return trip;
}
function onBy(trip: Trip, load: number, dt: number): void {
  if (trip.time >= load) trip.ready();
  trip.step(dt);
}
/** Then so long before it starts again, s. */
const REST = 0.6;
/** How long it lasts in all, s, as its trip has it as it begins (a little more where its world is there as the stars close in once more). */
const lasts = (trip: Trip) => trip.endsAt + ARRIVAL.held + ARRIVAL.out + REST;

export function WormholeTool() {
  const stage = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const map = useRef<HTMLCanvasElement>(null);
  const clock = useRef<HTMLInputElement>(null);
  const said = useRef<HTMLOutputElement>(null);
  /** One's last view, as one steps in. */
  const shows = useRef<(picture: ImageBitmap | HTMLCanvasElement) => void>(() => undefined);
  const [from, setFrom] = useState(() => world(asked.get('from'), 'Earth'));
  const [to, setTo] = useState(() => world(asked.get('to'), 'Chulak'));
  const [params, setParams] = useState<WormholeParams>({ ...WORMHOLE });
  const [load, setLoad] = useState(() => numberAsked('load', 8));
  const [plays, setPlays] = useState(!asked.has('at'));
  const [calm, setCalm] = useState(false);
  const [loud, setLoud] = useState<WormholeSound>({ ...WORMHOLE_SOUND });
  const [sounds, setSounds] = useState(true);
  const [error, setError] = useState('');
  const { way, seed, far } = useMemo(() => {
    const [a, b] = [from, to].map((name) => CANON.find((w) => w.name === name)!) as [(typeof CANON)[number], (typeof CANON)[number]];
    return { way: wormholeWay(system, a.at, fromLetters(b.address)).way, seed: seedOf(a.address, b.address), far: apart(a.at, b.at) };
  }, [from, to]);
  const long = useMemo(() => way.reduce((sum, p, i) => (i ? sum + apart(p, way[i - 1]!) : 0), 0), [way]);
  // (Where one is in the trip goes on when a number of it changes.)
  const at = useRef(numberAsked('at', 0));
  const trip = useRef<Trip | null>(null);
  const latest = useRef({ params, load, plays, calm, way, seed, sounds });
  latest.current = { params, load, plays, calm, way, seed, sounds };
  // (As loud as the game is set to be.)
  const volume = useStore((s) => heardVolume(s.settings));
  useEffect(() => audio.setVolume(volume), [volume]);
  // (Once the page has a sound: from the first click.)
  const sound = useCallback(() => {
    const tunnel = audio.tunnel();
    tunnel?.mix(loud);
    tunnel?.aim({ seed, calm, params });
    return tunnel;
  }, [loud, seed, calm, params]);
  const soundOf = useRef(sound);
  soundOf.current = sound;
  // (Not at every step of a slider: each trip's whooshes take a second or two to make.)
  useEffect(() => {
    audio.tunnel()?.mix(loud);
    const soon = setTimeout(sound, 250);
    return () => clearTimeout(soon);
  }, [sound, loud]);
  useMemo(() => {
    trip.current = tripAt(way, seed, load, params, calm, at.current);
  }, [way, seed, load, params, calm]);
  // (How long it lasts, when its stars come: as its trip has them as it begins.)
  const { span, starsAt } = useMemo(() => {
    const t = new Trip(way, seed, load, params, calm);
    return { span: lasts(t), starsAt: t.starsAt };
  }, [way, seed, load, params, calm]);

  useEffect(() => {
    let r: WormholeRenderer;
    try {
      r = new WormholeRenderer(canvas.current!);
    } catch (e) {
      setError(String(e));
      return;
    }
    shows.current = (picture) => r.setPicture(picture);
    r.setPicture(standIn());
    let last = 0;
    const stop = onBeat((now) => {
      const { params, load, plays, calm, way, seed, sounds } = latest.current;
      const dt = last ? Math.min(0.1, (now - last) / 1000) : 0;
      last = now;
      const box = stage.current!;
      let t = trip.current!;
      if (plays && r.ready) {
        at.current += dt;
        if (t.whiteAt !== null && at.current > t.whiteAt + ARRIVAL.held + ARRIVAL.out + REST) {
          at.current = 0;
          trip.current = t = tripAt(way, seed, load, params, calm, 0);
          audio.tunnel()?.stop();
        }
        // (By the time gone by, as in the game: in steps of its own, some pictures would show three of them and some one.)
        if (at.current > t.time) onBy(t, load, at.current - t.time);
        if (clock.current) clock.current.value = String(at.current);
      }
      // Heard as it plays, from wherever it is.
      const tunnel = audio.tunnel();
      if (tunnel?.playing && !(plays && r.ready && sounds)) tunnel.stop();
      else if (tunnel && plays && r.ready && sounds) {
        const clock = audio.clockAt(performance.timeOrigin + now);
        if (tunnel.playing) tunnel.at(t.time, clock, t.leans);
        else if (t.whiteAt === null) soundOf.current()?.play(t.time, clock);
        const { first, closes } = t.slitHeard;
        tunnel.closingIn(first, closes);
        if (t.whiteFrom !== null) tunnel.comes(t.whiteFrom);
      }
      if (said.current) said.current.textContent = `${at.current.toFixed(1)} s`;
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      r.draw(t.view(dt), params, Math.round(box.clientWidth * dpr), Math.round(box.clientHeight * dpr), dpr);
      drawMap(map.current, way, t);
      (globalThis as { wormholeDrawn?: number }).wormholeDrawn = r.ready ? at.current : -1;
    }, 'wormhole');
    return () => {
      stop();
      audio.tunnel()?.stop();
      r.dispose();
    };
  }, []);
  // (For the pictures a script takes of it: held at a moment.)
  useLayoutEffect(() => {
    Object.assign(globalThis, {
      wormholeAt: (s: number) => {
        setPlays(false);
        go(s);
      },
      wormholePicture: (picture: ImageBitmap) => shows.current(picture),
    });
  });
  const go = (s: number) => {
    at.current = s;
    trip.current = tripAt(way, seed, load, params, calm, s);
    audio.tunnel()?.stop();
    if (clock.current) clock.current.value = String(s);
  };
  const names = CANON.map((w) => [w.name, w.name] as const);
  return (
    <div className="wt">
      <div
        className="wt-stage"
        ref={stage}
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          e.preventDefault();
          const file = [...e.dataTransfer.files].find((f) => f.type.startsWith('image/'));
          if (file) void createImageBitmap(file).then((picture) => shows.current(picture));
        }}
      >
        <canvas ref={canvas} aria-label="The wormhole, from inside" />
        {error && <p className="wt-error">{error}</p>}
      </div>
      {!asked.has('bare') && (
        <div className="wt-panel world-panel">
          <Group id="wt-trip" title="The trip" tip="From one canon world to another, as their addresses place them. White on the map: the way the address draws (the galaxy explorer’s own line). Blue: the tube, every turn of it, its sharpest corners rounded. The end of the tunnel waits for the world to be there.">
            <Pick label="From" value={from} options={names} onChange={setFrom} />
            <Pick label="To" value={to} options={names} onChange={setTo} />
            <button
              type="button"
              onClick={() => {
                setFrom(to);
                setTo(from);
              }}
            >
              The way back
            </button>
            <canvas ref={map} className="wt-map" aria-label="The way through the galaxy, from above" />
            <p className="vw-note">
              {Math.round(far).toLocaleString('en')} light years apart, {Math.round(long).toLocaleString('en')} by the way it takes.
            </p>
          </Group>
          <Group id="wt-play" title="Play" tip="Drop a picture on the tunnel (a screenshot of the game): what you see last as you step in.">
            <label className="wt-clock">
              <input ref={clock} type="range" min={0} max={span} step={0.01} defaultValue={at.current} aria-label="Where in the trip" onChange={(e) => { setPlays(false); go(e.target.valueAsNumber); }} />
              <output ref={said} />
            </label>
            <div className="wt-buttons">
              <button type="button" onClick={() => setPlays(!plays)}>
                {plays ? 'Hold' : 'Play'}
              </button>
              <button type="button" onClick={() => { go(0); setPlays(true); }}>
                From the start
              </button>
              <button type="button" disabled={starsAt === null} onClick={() => { go(Math.max(0, (starsAt ?? 0) - 1.5)); setPlays(true); }}>
                From the stars
              </button>
            </div>
            <Slider label="The world takes" value={load} min={0} max={60} step={0.5} shown={`${load} s to load`} onChange={setLoad} />
            <Check label="Less motion" checked={calm} title="As for who asks their system for less motion: slower, no band of light passing, no stars closing in, no sway, no leaning, no specks" onChange={setCalm} />
          </Group>
          <Group id="wt-sound" title="Its sound" tip="Heard as the trip plays, from your first click on this page; silent while it is held. Made by code after the clips of the films and the show: each band of light whooshes as it passes you, higher as it comes than as it goes. Voices far off but loud all through it, as in the 1994 movie: tones that waver, moans, a whistle falling, louder round the stars and between the bands. Stepping in, a deep blow, a rush pulling you in, a zip and a whoom of low notes going by from left to right. Coming out, all flashes white as you step out of the arrival gate: a deep thump, a crack and the gate’s own recorded sound, as when you step in. Half way, as the movie has it: a low blow as the tunnel’s mouth goes by and its walls fall silent, a metallic swell as the first stars come, their sizzle, a rush as the bands close in; between the bands their clouds ring and sweep; the tube closing round you again sweeps from high to low.">
            <Check label="Sound" checked={sounds} title="Off: the tunnel plays in silence" onChange={setSounds} />
            {LEVELS.map(({ key, label }) => (
              <Slider key={key} label={label} value={loud[key]} min={OFF_DB} max={12} step={1} shown={dB(loud[key])} changed={loud[key] !== WORMHOLE_SOUND[key]} onReset={loud[key] === WORMHOLE_SOUND[key] ? undefined : () => setLoud((l) => ({ ...l, [key]: WORMHOLE_SOUND[key] }))} onChange={(v) => setLoud((l) => ({ ...l, [key]: v }))} />
            ))}
            <Slider label="A whoosh’s pitch falls" value={loud.falls} min={0} max={40} step={1} shown={`±${loud.falls} %`} changed={loud.falls !== WORMHOLE_SOUND.falls} onReset={loud.falls === WORMHOLE_SOUND.falls ? undefined : () => setLoud((l) => ({ ...l, falls: WORMHOLE_SOUND.falls }))} onChange={(v) => setLoud((l) => ({ ...l, falls: v }))} />
          </Group>
          {GROUPS.map((g) => (
            <Group key={g.title} id={`wt-${g.title}`} title={g.title} tip={g.tip}>
              {g.rows.map(({ key, label, min, max, step, unit, none }) => (
                <Slider key={key} label={label} value={params[key]} min={min} max={max} step={step} shown={none && !params[key] ? none : `${params[key]}${unit}`} changed={params[key] !== WORMHOLE[key]} onReset={params[key] === WORMHOLE[key] ? undefined : () => setParams((p) => ({ ...p, [key]: WORMHOLE[key] }))} onChange={(v) => setParams((p) => ({ ...p, [key]: v }))} />
              ))}
            </Group>
          ))}
          <div className="wt-buttons">
            <SaveDefaults editors={() => ({ wormhole: params, wormholeSound: loud })} onSaved={() => [Object.assign(WORMHOLE, params), Object.assign(WORMHOLE_SOUND, loud)]} />
            <button type="button" onClick={() => [setParams({ ...WORMHOLE }), setLoud({ ...WORMHOLE_SOUND })]}>As saved</button>
            <button type="button" onClick={() => [setParams({ ...WORMHOLE_DEFAULTS }), setLoud({ ...WORMHOLE_SOUND_DEFAULTS })]}>As first made</button>
            <button type="button" onClick={() => void navigator.clipboard.writeText(JSON.stringify({ ...params, sound: loud }))}>Copy</button>
          </div>
        </div>
      )}
    </div>
  );
}

/** A last view to step in with: a sky, some land, a gate and its event horizon, roughly. */
function standIn(): HTMLCanvasElement {
  const el = Object.assign(document.createElement('canvas'), { width: 960, height: 540 });
  const c = el.getContext('2d')!;
  const sky = c.createLinearGradient(0, 0, 0, 330);
  sky.addColorStop(0, '#4f86c6');
  sky.addColorStop(1, '#dfe9ee');
  c.fillStyle = sky;
  c.fillRect(0, 0, 960, 330);
  c.fillStyle = '#6c7f3e';
  c.fillRect(0, 320, 960, 220);
  c.fillStyle = '#4d5c2c';
  c.beginPath();
  c.ellipse(720, 330, 420, 50, 0, Math.PI, 0);
  c.fill();
  const water = c.createRadialGradient(480, 270, 10, 480, 270, 190);
  water.addColorStop(0, '#f2fbff');
  water.addColorStop(0.5, '#79b4de');
  water.addColorStop(1, '#2d5f94');
  c.fillStyle = water;
  c.strokeStyle = '#4b4a44';
  c.lineWidth = 46;
  c.beginPath();
  c.arc(480, 270, 200, 0, 7);
  c.fill();
  c.stroke();
  return el;
}

/** The galaxy from above, Earth at its top as in the explorer: every canon world, the way, the tube along it, where one is. */
function drawMap(el: HTMLCanvasElement | null, way: readonly Vec3[], trip: Trip): void {
  if (!el?.clientWidth) return;
  const k = Math.min(2, window.devicePixelRatio || 1);
  const [w, h] = [el.clientWidth, el.clientHeight];
  if (el.width !== Math.round(w * k)) Object.assign(el, { width: Math.round(w * k), height: Math.round(h * k) });
  const c = el.getContext('2d')!;
  c.setTransform(k, 0, 0, k, 0, 0);
  c.clearRect(0, 0, w, h);
  // (As near as the way needs, the whole galaxy at most.)
  const xs = way.map((p) => p[0]);
  const ys = way.map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const across = Math.min(2.1 * GALAXY_RADIUS, Math.max(x1 - x0, y1 - y0, 2000) * 1.5);
  const whole = across >= 1.6 * GALAXY_RADIUS;
  const [cx, cy] = whole ? [0, 0] : [(x0 + x1) / 2, (y0 + y1) / 2];
  const s = Math.min(w, h) / (whole ? 2.1 * GALAXY_RADIUS : across);
  const at = (x: number, y: number) => [w / 2 + (y - cy) * s, h / 2 + (x - cx) * s] as const;
  c.strokeStyle = 'rgba(255, 255, 255, 0.16)';
  for (const r of [26_700, GALAXY_RADIUS]) {
    c.beginPath();
    c.arc(...at(0, 0), r * s, 0, 7);
    c.stroke();
  }
  c.fillStyle = 'rgba(255, 224, 138, 0.5)';
  for (const w of CANON) {
    const [x, y] = at(w.at[0], w.at[1]);
    c.fillRect(x - 0.8, y - 0.8, 1.6, 1.6);
  }
  const trace = (n: number, p: (i: number) => readonly [number, number], colour: string, wide: number) => {
    c.beginPath();
    for (let i = 0; i < n; i++) c.lineTo(...at(...p(i)));
    c.strokeStyle = colour;
    c.lineWidth = wide;
    c.stroke();
  };
  trace(way.length, (i) => [way[i]![0], way[i]![1]], 'rgba(255, 255, 255, 0.75)', 1.2);
  // (Where on the way each place of the tube is: the way, its sharpest corners eased, the longest eased more.)
  const { on } = trip.tunnel;
  const tube = (u: number) => {
    const i = Math.min(PLACES, Math.max(0, Math.round(u * PLACES)));
    return [on[3 * i]!, on[3 * i + 1]!] as const;
  };
  trace(PLACES + 1, (i) => tube(i / PLACES), '#4cc3ff', 2.2);
  c.fillStyle = '#ffffff';
  for (const [p, r] of [[way[0]!, 2.5], [way.at(-1)!, 2.5], [tube(trip.along), 4.5]] as const) {
    c.beginPath();
    c.arc(...at(p[0], p[1]), r, 0, 7);
    c.fill();
  }
}
