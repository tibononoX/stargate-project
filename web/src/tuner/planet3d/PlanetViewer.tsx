// The 3D planet viewer (web/planet3d.html via planet3dMain.tsx; on the hub at /tools/planet3d; docs/PLANET_VIEWER_PLAN.md, the owner's request,
// 2026-12-09): a world's 3D map step by step as it is made (src/tuner/system/made.ts): its body, its plates, where they meet, its continents, its
// relief, volcanoes and craters, its history, its sea, its mountains, its warmth, its rain, its climate, its rivers, valleys and their shapes, its biomes, its
// gate; each map flat or a globe turned by hand, what is under the pointer, the numbers that made it; zoomed in, the map's finer levels (camera/lod.ts),
// made in a worker as the 3D planet's are (camera/mapWorker.ts). The numbers it is made from can be set by hand, in the 2D scene viewer's look
// (Tuning.tsx, camera/tuning.ts): to test the generation. ?seed=3000&step=plates&view=globe, and what is set by hand. Its star system is the star
// system viewer's (/tools/system). Nothing kept in the browser but which of its panel's groups are open (as every panel's).
import { seededAddress } from '@stargate/shared';
import { useEffect, useMemo, useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';
import '../../app.css';
import type { Planet } from '../../lib/api.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { planetDetails } from '../../lib/planetDetails.ts';
import { cellKm, type V3 } from '../camera/globeMap.ts';
import { jetsOf } from '../camera/climate.ts';
import { Lod } from '../camera/lod.ts';
import { MapClient, prepareMap } from '../camera/mapClient.ts';
import { finerThanBaked, GlobeGl } from '../system/globeGl.ts';
import { SurfaceBake } from '../system/surfaceBake.ts';
import { LEVEL as BAKED_LEVEL, SIDE as BAKED_SIDE, type Baked } from '../system/surfaceTexture.ts';
import { Back } from '../system/Back.tsx';
import { BodyCut } from '../system/Body.tsx';
import { meridian, parallel, Painter, pieces, pixelOf, ringRound, wayAt, globeRadius, type View } from '../system/draw.ts';
import { cellOf, iceEdges, latOf, legendOf, lonOf, madeOf, overLand, paintOf, readout, rowsOf, STEPS, viewOf, wayOf, WATER_COLOURS, SHAPE_COLOURS, type Legend, type Made, type StepId } from '../system/made.ts';
import { FACE } from '../camera/globeMap.ts';
import { paletteOf } from '../system/surface.ts';
import { seasonNow, yearOfMade, type SeasonNow } from '../system/season.ts';
import { momentOf, SeasonBar, SEASONAL, sliderFrom } from './SeasonBar.tsx';
import { tuningFrom, tuningQuery, TuningPanel } from './Tuning.tsx';
import type { Tuning } from '../camera/tuning.ts';
import '../../features/world/world.css';
import { WATER } from '../camera/water.ts';
import { PATTERNS } from '../camera/shapes.ts';
import '../system/system.css';
import './planet3d.css';

const asked = new URLSearchParams(location.search);
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** The 3D planet's world (camera/planet.ts). */
const THE_3D_WORLD = 3000;
/** How far the arrow of the gate's view goes, km. */
const VIEW_ARROW = 400;
const MAPS = new Set<StepId>(['plates', 'meet', 'crust', 'relief', 'history', 'sea', 'mountains', 'warmth', 'rain', 'climate', 'shapes', 'marks', 'biomes', 'gate', 'space']);
/** The steps whose maps are the planet's map itself, finer as it is zoomed in. */
const MAPPED = new Set<StepId>(['sea', 'mountains', 'warmth', 'rain', 'biomes', 'gate', 'space']);
/** The steps whose maps a world locked to its sun has in rings round it: where that stands overhead and its twilight are drawn over them. */
const ROUND_ITS_SUN = new Set<StepId>(['warmth', 'rain', 'climate', 'biomes', 'gate', 'space']);
/** How far round the globe's middle its finer levels reach, in their cells; how many tiles it keeps. */
const LOD_REACH = 120;
const LOD_SLOTS = 200;
/** A level shows once its cells are no smaller than some half a pixel (lod.ts SEEN against its reach). */
const SHARP = LOD_REACH * 1.5;
/** Its steps: the star system viewer's map is its own tool. */
const SHOWN = STEPS.filter((s) => s.id !== 'system');
const firstStep = (SHOWN.find((s) => s.id === asked.get('step'))?.id ?? 'body') as StepId;

/** The game's planet info (planetDetails.ts) wants a planet: this seed's, as a new one would be. */
function planetOf(made: Made): Planet {
  const { address, poo } = seededAddress(made.seed);
  return {
    id: 0,
    name: `Seed ${made.seed}`,
    seed: made.seed,
    colors: { front: '', mid: '', sky: '' },
    address,
    poo,
    dialMode: 'dhd',
    hasIris: false,
    alarm: false,
    environment: made.env,
    environmentChosen: false,
    privateIris: false,
    lore: null,
    gone: false,
    hidden: false,
    about: null,
    goneWhy: null,
  };
}

export function PlanetViewer() {
  const [seed, setSeed] = useState(() => Math.max(1, Math.round(Number(asked.get('seed') ?? THE_3D_WORLD)) || THE_3D_WORLD));
  const [typed, setTyped] = useState(String(seed));
  const [tuning, setTuning] = useState<Tuning>(() => tuningFrom(asked));
  const [making, setMaking] = useState(false);
  const [made, setMade] = useState<Made | null>(null);
  const [step, setStep] = useState<StepId>(firstStep);
  const [view, setView] = useState<View>(asked.get('view') === 'globe' ? { kind: 'globe', lat: 0, lon: 0 } : { kind: 'flat', lon: 0 });
  const [under, setUnder] = useState<{ label: string; value: string }[] | null>(null);
  // The moment of its year its maps show (SeasonBar.tsx): none, its whole year.
  const [slider, setSlider] = useState<number | null>(() => sliderFrom(asked.get('season')));
  const year = useMemo(() => (made ? yearOfMade(made) : null), [made]);
  const season = useMemo(() => (made && year && slider !== null && SEASONAL.has(step) ? seasonNow(year, momentOf(slider)) : null), [made, year, slider, step]);
  // The map's finer levels, round the globe's middle, as fine as its pixels; how many tiles have come.
  const [lod, setLod] = useState<Lod | null>(null);
  const [tiles, setTiles] = useState(0);
  // (How many of its own pixels the map's box is across: how fine a level its pixels show.)
  const [px, setPx] = useState(GLOBE);
  // (Its map's worker, whose graphics card makes its tiles, the baked ground's too: the page's one card, camera/glTiles.ts.)
  const mapClient = useRef<MapClient | null>(null);
  useEffect(() => {
    if (!made) return;
    const l = new Lod(made.map, true, { reach: LOD_REACH, slots: LOD_SLOTS });
    const client = new MapClient(made.seed, made.tuning);
    mapClient.current = client;
    l.onWant = (keys) => client.want(keys);
    client.onTile = (key, data, water) => {
      if (!l.add(key, data, -Infinity, water)) return;
      l.tick(performance.now());
      setTiles((n) => n + 1);
    };
    setLod(l);
    return () => {
      client.close();
      mapClient.current = null;
      setLod(null);
    };
  }, [made]);
  useEffect(() => {
    if (!lod || !made) return;
    if (view.kind === 'flat') return lod.follow(lod.focus, Infinity, performance.now());
    const pixelKm = made.map.radiusKm / globeRadius(px, px, view.zoom);
    lod.follow(wayOf(view.lat, view.lon), SHARP * pixelKm * 1000, performance.now());
  }, [lod, view, made, px]);
  // Its ground from space (From space), baked once a world as it is made, on loading it and on Apply: apart from the page, each face shown as it comes.
  const [bake, setBake] = useState<SurfaceBake | null>(null);
  const [baking, setBaking] = useState({ progress: 0, faces: 0, fed: 0 });
  // (Its map's worker made as the page opens: its card's program compiles while the world is made.)
  useEffect(prepareMap, []);
  useEffect(() => {
    if (!made) return;
    const b = new SurfaceBake(made, mapClient.current);
    b.onChange = () => setBaking({ progress: b.progress, faces: b.baked.count, fed: b.fed });
    setBake(b);
    setBaking({ progress: 0, faces: 0, fed: 0 });
    return () => {
      b.close();
      setBake(null);
    };
  }, [made]);
  const middle = lod && made && view.kind === 'globe' ? lod.finest(wayOf(view.lat, view.lon)) : 0;
  const coming = lod && view.kind === 'globe' ? lod.missing : 0;
  /** Nearer or further by so much, about the globe's middle. */
  const zoomBy = (k: number) => view.kind === 'globe' && setView({ ...view, zoom: Math.min(ZOOM_MOST, Math.max(1, (view.zoom ?? 1) * k)) });

  useEffect(() => {
    // (A second's work on the page's thread: after the page has said so. A new seed: its gate in the middle of its map; numbers set by hand: the
    // same view.)
    const fresh = made?.seed !== seed;
    if (fresh) setMade(null);
    setMaking(true);
    const t = setTimeout(() => {
      const next = madeOf(seed, FACE, tuning);
      setMade(next);
      setMaking(false);
      if (!fresh) return;
      const at = viewOf(next).up;
      setView((v) => (v.kind === 'flat' ? { kind: 'flat', lon: Math.round(lonOf(at)) } : { kind: 'globe', lat: Math.round(latOf(at)), lon: Math.round(lonOf(at)) }));
    }, 30);
    return () => clearTimeout(t);
    // (Made again only for a new seed or new numbers.)
  }, [seed, tuning]);
  useEffect(() => {
    const q = new URLSearchParams({ seed: String(seed), step, ...(view.kind === 'globe' ? { view: 'globe' } : {}), ...(slider === null ? {} : { season: String(slider) }), ...tuningQuery(tuning) });
    // (A moment after the last change: a browser lets a page change its address only so many times a minute, and the slider runs.)
    const t = setTimeout(() => history.replaceState(null, '', `${location.pathname}?${q}`), 200);
    return () => clearTimeout(t);
  }, [seed, step, view.kind, slider, tuning]);

  const go = (next: number) => {
    const s = Math.max(1, Math.min(2 ** 31 - 1, Math.round(next) || 1));
    setSeed(s);
    setTyped(String(s));
    setTuning({});
  };
  const info = useMemo(() => (made ? planetDetails(planetOf(made), Date.now()) : []), [made]);
  const now = SHOWN.find((s) => s.id === step)!;
  // (Not again as the map is turned: the biomes' key adds up the whole map.)
  const rows = useMemo(() => (made ? rowsOf(made, step) : []), [made, step]);
  const legend = useMemo(() => (made ? legendOf(made, step) : null), [made, step]);
  const sections = info.filter((s) => (step === 'body' ? s.title === 'The world' || s.title === 'Atmosphere' : false));

  return (
    <div className="sv pv">
      <nav className="sv-steps" aria-label="What made the planet">
        <Back up={{ href: `/tools/system?seed=${seed}`, label: 'Its star system' }} />
        <h1>3D planet viewer</h1>
        <form
          className="sv-seed"
          onSubmit={(e) => {
            e.preventDefault();
            go(Number(typed));
          }}
        >
          <label>
            Seed <input type="number" min={1} value={typed} onChange={(e) => setTyped(e.target.value)} />
          </label>
          <button type="submit">Show</button>
          <button type="button" onClick={() => go(Math.floor(Math.random() * 2_000_000_000) + 1)} title="Another seed, at random">
            Another
          </button>
          <button type="button" onClick={() => go(THE_3D_WORLD)} disabled={seed === THE_3D_WORLD} title="The world of Stargate Galaxy">
            The 3D world
          </button>
        </form>
        <ol>
          {SHOWN.map((s, i) => (
            <li key={s.id}>
              <button
                type="button"
                aria-pressed={s.id === step}
                onClick={() => {
                  setStep(s.id);
                  // (From space: on its globe.)
                  if (s.id === 'space' && view.kind === 'flat' && made) setView({ kind: 'globe', lat: Math.round(latOf(viewOf(made).up)), lon: view.lon });
                }}
              >
                <span>{i + 1}</span> {s.title}
              </button>
            </li>
          ))}
        </ol>
        <p className="sv-note">Each step as the 3D planet makes it, from its seed and what is set by hand on the right: nothing here is kept.</p>
      </nav>

      <main className="sv-stage">
        {making && made && <p className="pv-making">Making it again…</p>}
        {!made ? (
          <p className="sv-wait">Making seed {seed}…</p>
        ) : step === 'body' ? (
          <BodyCut body={made.body} pressure={made.env.atmosphere.pressure} />
        ) : (
          <>
            <MapCanvas made={made} step={step} view={view} lod={lod} tiles={tiles} baked={bake?.baked ?? null} faces={baking.faces} season={season} onView={setView} onUnder={setUnder} onSize={setPx} />
            {year && SEASONAL.has(step) && <SeasonBar made={made} year={year} now={season} step={step} slider={slider} onSlider={setSlider} />}
            <div className="sv-bar">
              <div className="sv-views" role="group" aria-label="How the map is laid out">
                <button type="button" aria-pressed={view.kind === 'flat'} onClick={() => setView({ kind: 'flat', lon: view.lon })}>
                  Flat
                </button>
                <button type="button" aria-pressed={view.kind === 'globe' && (view.zoom ?? 1) === 1} onClick={() => setView({ kind: 'globe', lat: view.kind === 'globe' ? view.lat : Math.round(made.env.day.latitude), lon: view.lon })}>
                  Globe
                </button>
                <button type="button" aria-pressed={view.kind === 'globe' && (view.zoom ?? 1) > 1} onClick={() => setView({ kind: 'globe', lat: latOf(viewOf(made).up), lon: lonOf(viewOf(made).up), zoom: made.map.radiusKm / 70 })} title="Some 70 km round the gate, as its map has it: the wheel goes nearer or further">
                  The gate up close
                </button>
                {view.kind === 'globe' && (
                  <>
                    <button type="button" onClick={() => zoomBy(1 / 2)} disabled={(view.zoom ?? 1) <= 1} title="Further (the wheel too)" aria-label="Further">
                      −
                    </button>
                    <button type="button" onClick={() => zoomBy(2)} disabled={(view.zoom ?? 1) >= ZOOM_MOST} title="Nearer (the wheel too, towards the pointer)" aria-label="Nearer">
                      +
                    </button>
                  </>
                )}
              </div>
              <Key legend={legend} />
              {view.kind === 'globe' && MAPPED.has(step) && (
                <span className="sv-detail" title="The map's finer levels come in as the globe is zoomed in: each made in a worker, round its middle">
                  Detail in the middle: {middle ? `level ${middle}` : 'the first map'}, cells of some {Math.round(cellKm(middle, made.map.radiusKm) * 10) / 10} km
                  {coming > 0 && `; ${coming} more piece${coming === 1 ? '' : 's'} coming`}
                </span>
              )}
              {step === 'space' && (
                <span className="sv-detail" title="Its ground from space, baked once a world in workers apart from the page: each face as it comes, then drawn by the graphics card, sharp as it is turned; nearer, once it is still, its finer levels over it. Its pieces are made by the graphics card where it can, by the processor while the card's program is not ready yet or where there is none">
                  {baking.faces < 6
                    ? `Baking its ground: ${Math.round(baking.progress * 100)} %`
                    : `Its ground baked: ${BAKED_SIDE.toLocaleString('en')} texels a face, from level ${BAKED_LEVEL} everywhere; ${baking.fed} of its ${bake?.total ?? 0} pieces made by the graphics card`}
                </span>
              )}
            </div>
            {under && (
              <dl className="sv-under">
                {under.map((r) => (
                  <div key={r.label}>
                    <dt>{r.label}</dt>
                    <dd>{r.value}</dd>
                  </div>
                ))}
              </dl>
            )}
          </>
        )}
      </main>

      <aside className="vw-panel world-panel pv-panel">
        <TuningPanel seed={seed} made={made} tuning={tuning} onTuning={setTuning} />
        <div className="sv-about pv-about">
        <h2>{now.title}</h2>
        <p>{now.how}</p>
        {made && (
          <>
            <Rows rows={rows} />
            {step === 'warmth' && <LatChart made={made} line={made.steps.warmthAt} dots={overLand(made, 'warmth', season)} unit="°C" />}
            {step === 'rain' && <LatChart made={made} line={made.steps.rainAt} dots={overLand(made, 'rain', season)} unit="m a year" floor={0} />}
            {sections.map((s) => (
              <section key={s.title}>
                <h3>{s.title === 'About' ? 'The planet in words' : s.title}</h3>
                {s.text?.map((t, i) => (
                  <p key={i}>{t}</p>
                ))}
                <Rows rows={s.rows} />
              </section>
            ))}
            {MAPS.has(step) && <p className="sv-hint">Drag to turn it; on the globe, the wheel goes nearer towards the pointer, its finer levels coming in; a double click puts a place in the middle; point at a place for what is there.</p>}
          </>
        )}
        </div>
      </aside>
    </div>
  );
}

function Rows({ rows }: { rows: readonly { label: string; value: string; href?: string }[] }) {
  if (!rows.length) return null;
  return (
    <dl className="sv-rows">
      {rows.map((r, i) => (
        <div key={i}>
          <dt>{r.label}</dt>
          <dd>{r.href ? <a href={r.href}>{r.value}</a> : r.value}</dd>
        </div>
      ))}
    </dl>
  );
}

const rgb = (c: readonly number[]) => `rgb(${Math.round(c[0]!)}, ${Math.round(c[1]!)}, ${Math.round(c[2]!)})`;

function Key({ legend }: { legend: Legend | null }) {
  if (!legend) return null;
  if (legend.ramp && legend.swatches?.length)
    return (
      <>
        <Key legend={{ ramp: legend.ramp }} />
        <Key legend={{ swatches: legend.swatches }} />
      </>
    );
  if (legend.swatches)
    return (
      <ul className="sv-key">
        {legend.swatches.map((s) => (
          <li key={s.label}>
            <i style={{ background: rgb(s.colour) }} /> {s.label}
          </li>
        ))}
      </ul>
    );
  const { stops, from, to } = legend.ramp!;
  const [a, b] = [stops[0]![0], stops[stops.length - 1]![0]];
  const gradient = `linear-gradient(to right, ${stops.map(([v, c]) => `${rgb(c)} ${(((v - a) / (b - a)) * 100).toFixed(1)}%`).join(', ')})`;
  return (
    <div className="sv-ramp">
      <span>{from}</span>
      <i style={{ background: gradient }} />
      <span>{to}</span>
    </div>
  );
}

/** A value by latitude, from the south pole to the north: the line by latitude alone, the dots over its land. On a world locked to its sun, by how
 * high that stands: from the middle of its night to the place under it. */
function LatChart({ made, line, dots, unit, floor }: { made: Made; line: (lat: number) => number; dots: number[]; unit: string; floor?: number }) {
  const [w, h, pad] = [300, 150, 26];
  const values = [...Array.from({ length: 91 }, (_, i) => line(-90 + i * 2)), ...dots.filter((v) => !Number.isNaN(v))];
  const lo = floor ?? Math.floor(Math.min(...values) / 10) * 10;
  const hi = Math.max(lo + 1, Math.ceil(Math.max(...values) * (floor === undefined ? 0.1 : 1)) / (floor === undefined ? 0.1 : 1));
  const x = (lat: number) => pad + ((lat + 90) / 180) * (w - pad - 6);
  const y = (v: number) => h - 18 - ((v - lo) / (hi - lo)) * (h - 30);
  const band = 180 / dots.length;
  const { tropics } = made.steps;
  const { sunward } = made.map;
  return (
    <svg className="sv-chart" viewBox={`0 0 ${w} ${h}`} role="img" aria-label={`By ${sunward ? 'its sun’s height' : 'latitude'}, ${unit}`}>
      {(sunward ? [0] : [-tropics, tropics]).map((t) => (
        <line key={t} x1={x(t)} x2={x(t)} y1={8} y2={h - 18} stroke="rgba(255,255,255,0.25)" strokeDasharray="3 3" />
      ))}
      <line x1={pad} x2={w - 6} y1={h - 18} y2={h - 18} stroke="rgba(255,255,255,0.3)" />
      <polyline fill="none" stroke="rgb(240, 150, 60)" strokeWidth="1.6" points={Array.from({ length: 91 }, (_, i) => `${x(-90 + i * 2).toFixed(1)},${y(line(-90 + i * 2)).toFixed(1)}`).join(' ')} />
      {dots.map((v, k) => (Number.isNaN(v) ? null : <circle key={k} cx={x(-90 + (k + 0.5) * band)} cy={y(v)} r="2.2" fill="rgb(140, 200, 255)" />))}
      {[-90, -45, 0, 45, 90].map((lat) => (
        <text key={lat} x={x(lat)} y={h - 4} fill="rgb(150,150,150)" fontSize="10" textAnchor="middle">
          {sunward ? { '-90': 'midnight', 0: 'twilight', 90: 'noon' }[lat] : lat === 0 ? '0°' : `${Math.abs(lat)}° ${lat > 0 ? 'N' : 'S'}`}
        </text>
      ))}
      <text x={2} y={y(hi) + 4} fill="rgb(150,150,150)" fontSize="10">
        {+hi.toFixed(1)}
      </text>
      <text x={2} y={y(lo) + 4} fill="rgb(150,150,150)" fontSize="10">
        {+lo.toFixed(1)}
      </text>
      <text x={w - 6} y={12} fill="rgb(150,150,150)" fontSize="10" textAnchor="end">
        {unit}
      </text>
    </svg>
  );
}

/** How big the map's picture is at most, pixels (its box's own pixels when smaller): a globe's side, and while it is turned (from its first level alone). */
const GLOBE = 1024;
const GLOBE_TURNING = 320;
/** How near the globe goes: some 40 m a pixel on an Earth. */
const ZOOM_MOST = 400;
/** How long its picture is made each beat (ms), the rest of the beat the page's; how often again while the finer levels come in (ms). */
const SLICE = 8;
const AGAIN = 400;

function MapCanvas({ made, step, view, lod, tiles, baked, faces, season, onView, onUnder, onSize }: { made: Made; step: StepId; view: View; lod: Lod | null; tiles: number; baked: Baked | null; faces: number; season: SeasonNow | null; onView: (v: View) => void; onUnder: (rows: { label: string; value: string }[] | null) => void; onSize: (px: number) => void }) {
  const base = useRef<HTMLCanvasElement>(null);
  const over = useRef<HTMLCanvasElement>(null);
  // (From space, its baked ground drawn by the graphics card at once, turned or still: system/globeGl.ts.)
  const card = useRef<HTMLCanvasElement>(null);
  const globe = useRef<GlobeGl | null>(null);
  useEffect(() => {
    if (!card.current) return;
    const g = new GlobeGl(card.current);
    globe.current = g;
    return () => {
      g.close();
      globe.current = null;
    };
  }, []);
  // (Again as its finer levels' tiles and its baked ground's faces come.)
  const colours = useMemo(() => paintOf(made, step, MAPPED.has(step) ? lod : null, baked, season), [made, step, lod, tiles, baked, faces, season]);
  // (While it is turned: its first level alone, or its baked ground, quick.)
  const quick = useMemo(() => paintOf(made, step, null, baked, season), [made, step, baked, faces, season]);
  const snow = useMemo(() => paletteOf(made).snow, [made]);
  const live = useRef({ made, step, view, colours, quick, baked, lod, season, snow, dirty: true, turning: false, painted: -Infinity, drawn: '' });
  // (Drawn again only when what it shows changes: not as the pointer moves over it.)
  const l = live.current;
  if (l.made !== made || l.step !== step || l.view !== view || l.colours !== colours) live.current = { ...l, made, step, view, colours, quick, dirty: true };
  // (As its season's slider moves: quick too, as when it is turned.)
  if (l.season !== season) live.current.turning = true;
  Object.assign(live.current, { baked, lod, season, snow });
  // Its own pixels across, told as its box changes.
  useEffect(() => {
    const o = over.current;
    if (!o) return;
    const seen = new ResizeObserver(() => onSize(Math.max(64, Math.round(o.clientWidth * (window.devicePixelRatio || 1)))));
    seen.observe(o);
    return () => seen.disconnect();
  }, [onSize]);
  // The picture being made, a few rows a beat.
  const job = useRef<{ painter: Painter; image: ImageData; view: View } | null>(null);
  const drag = useRef<{ x: number; y: number; view: View } | null>(null);
  const settle = useRef(0);
  // (A moment after the globe is turned or the wheel stops, drawn again at its full size.)
  const settled = () => {
    clearTimeout(settle.current);
    settle.current = window.setTimeout(() => {
      live.current.turning = false;
      live.current.dirty = true;
    }, 150);
  };

  useEffect(settled, [season]);

  useEffect(
    () =>
      onBeat((now) => {
        const l = live.current;
        const [b, o] = [base.current, over.current];
        if (!b || !o || o.clientWidth === 0) return;
        const flat = l.view.kind === 'flat';
        // (Which picture shows: the processor's or the graphics card's. The card's is drawn again only for another view or size (`drawn`), so the
        // processor's, once put over it, stays until then.)
        const shown = (c: HTMLCanvasElement | null, on: boolean) => c && (c.style.visibility = on ? '' : 'hidden');
        const put = (image: ImageData) => {
          if (b.width !== image.width || b.height !== image.height) [b.width, b.height] = [image.width, image.height];
          b.getContext('2d')!.putImageData(image, 0, 0);
          shown(b, true);
          shown(card.current, false);
          overlay(o, l.made, l.step, l.view);
        };
        const side = Math.min(flat ? 2 * GLOBE : GLOBE, Math.round(o.clientWidth * (window.devicePixelRatio || 1)));
        const [w, h] = flat ? [side, Math.round(side / 2)] : [side, side];
        // From space, once its ground is baked: the graphics card's picture at once, turned or still, the box's pixels (system/globeGl.ts).
        const g = globe.current;
        if (l.step === 'space' && g?.ready(l.baked)) {
          const key = `${JSON.stringify(l.view)} ${w} ${h} ${l.season?.at ?? ''}`;
          if (l.drawn !== key) {
            g.draw(l.view, w, h, l.season && { now: l.season, snow: l.snow });
            l.drawn = key;
            shown(card.current, true);
            shown(b, false);
            job.current = null;
            overlay(o, l.made, l.step, l.view);
          }
          // Still, the processor's picture over it only where its finer levels add what its baked texels are too big to show (surface.ts: from
          // 0.6 of a pixel); meanwhile the card's stays, sharp.
          if (l.dirty && (l.turning || !finerThanBaked(l.view, w, h, l.baked, l.lod))) {
            l.dirty = false;
            job.current = null;
            return;
          }
        } else if (l.drawn) {
          shown(card.current, false);
          shown(b, true);
          l.drawn = '';
        }
        if (l.dirty && l.turning) {
          // Turned by hand: a small picture at once, from its first level alone.
          l.dirty = false;
          job.current = null;
          const [tw, th] = flat ? [2 * GLOBE_TURNING, GLOBE_TURNING] : [GLOBE_TURNING, GLOBE_TURNING];
          const image = new ImageData(tw, th);
          new Painter(image.data, tw, th, l.view, l.quick).rows(Infinity);
          put(image);
          return;
        }
        // Still: its whole picture at its box's own pixels, made a few rows a beat; again at most every so often as its finer levels come in.
        const j = job.current;
        if (l.dirty && (!j || j.view !== l.view || now - l.painted >= AGAIN)) {
          l.dirty = false;
          l.painted = now;
          const image = new ImageData(w, h);
          job.current = { painter: new Painter(image.data, w, h, l.view, l.colours), image, view: l.view };
        }
        const doing = job.current;
        if (doing && doing.painter.rows(performance.now() + SLICE)) {
          job.current = null;
          put(doing.image);
        }
      }, 'system viewer'),
    [],
  );

  const pointAt = (e: { currentTarget: HTMLCanvasElement; clientX: number; clientY: number }) => {
    const r = e.currentTarget.getBoundingClientRect();
    return wayAt(view, e.clientX - r.left, e.clientY - r.top, r.width, r.height);
  };
  return (
    <div className={view.kind === 'flat' ? 'sv-canvas sv-flat' : 'sv-canvas sv-globe'}>
      <canvas ref={card} style={{ visibility: 'hidden' }} />
      <canvas ref={base} />
      <canvas
        ref={over}
        className="sv-over"
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = { x: e.clientX, y: e.clientY, view };
        }}
        onPointerMove={(e) => {
          const d = drag.current;
          if (d) {
            const r = e.currentTarget.getBoundingClientRect();
            const [dx, dy] = [e.clientX - d.x, e.clientY - d.y];
            live.current.turning = true;
            if (d.view.kind === 'flat') onView({ kind: 'flat', lon: d.view.lon - (dx / r.width) * 360 });
            else {
              const k = 57.3 / globeRadius(r.width, r.height, d.view.zoom);
              onView({ ...d.view, lon: d.view.lon - dx * k, lat: Math.max(-89, Math.min(89, d.view.lat + dy * k)) });
            }
            return;
          }
          const at = pointAt(e);
          onUnder(at ? readout(made, at, lod, season) : null);
        }}
        onPointerUp={() => {
          drag.current = null;
          settled();
        }}
        onWheel={(e) => {
          if (view.kind !== 'globe') return;
          // (Towards the pointer: the place under it stays under it.)
          const r = e.currentTarget.getBoundingClientRect();
          const [x, y] = [e.clientX - r.left, e.clientY - r.top];
          const zoomed: View = { ...view, zoom: Math.min(ZOOM_MOST, Math.max(1, (view.zoom ?? 1) * Math.exp(-e.deltaY * 0.0015))) };
          const [before, after] = [wayAt(view, x, y, r.width, r.height), wayAt(zoomed, x, y, r.width, r.height)];
          const wrap = (deg: number) => ((((deg + 180) % 360) + 360) % 360) - 180;
          live.current.turning = true;
          onView(before && after ? { ...zoomed, lat: Math.max(-89, Math.min(89, zoomed.lat + latOf(before) - latOf(after))), lon: zoomed.lon + wrap(lonOf(before) - lonOf(after)) } : zoomed);
          settled();
        }}
        onDoubleClick={(e) => {
          // (The place there in the middle.)
          const at = pointAt(e);
          if (!at) return;
          onView(view.kind === 'flat' ? { kind: 'flat', lon: lonOf(at) } : { ...view, lat: Math.max(-89, Math.min(89, latOf(at))), lon: lonOf(at) });
        }}
        onPointerLeave={() => onUnder(null)}
      />
    </div>
  );
}

/** The relief step's rings of its big craters: young (bright, rayed), old (worn, filled). */
const CRATER_COLOURS = { young: 'rgba(170, 235, 255, 0.95)', old: 'rgba(80, 130, 230, 0.75)' } as const;
/** The ring so far round the way `at` on its ball (`far`, radians), closed. */
function rimOf(at: V3, far: number, steps = 64): V3[] {
  const t1 = cross(at, Math.abs(at[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]);
  const l = Math.hypot(t1[0], t1[1], t1[2]);
  const a: V3 = [t1[0] / l, t1[1] / l, t1[2] / l];
  const b = cross(at, a);
  const [c, s] = [Math.cos(far), Math.sin(far)];
  return Array.from({ length: steps + 1 }, (_, i) => {
    const [x, y] = [Math.cos((2 * Math.PI * i) / steps) * s, Math.sin((2 * Math.PI * i) / steps) * s];
    return [at[0] * c + a[0] * x + b[0] * y, at[1] * c + a[1] * x + b[1] * y, at[2] * c + a[2] * x + b[2] * y] as V3;
  });
}
/** What is drawn over the map: its latitudes and longitudes, and the step's own (its plates' ways, its volcanoes, the tropics, the gate and its view). */
function overlay(canvas: HTMLCanvasElement, made: Made, step: StepId, view: View) {
  const dpr = window.devicePixelRatio || 1;
  const [w, h] = [Math.round(canvas.clientWidth * dpr), Math.round(canvas.clientHeight * dpr)];
  if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
  const g = canvas.getContext('2d')!;
  g.clearRect(0, 0, w, h);
  g.lineWidth = dpr;
  const stroke = (ways: V3[], style: string, dash: number[] = []) => {
    g.strokeStyle = style;
    g.setLineDash(dash.map((v) => v * dpr));
    for (const p of pieces(view, ways, w, h)) {
      g.beginPath();
      p.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
      g.stroke();
    }
    g.setLineDash([]);
  };
  for (let lat = -60; lat <= 60; lat += 30) stroke(parallel(lat), lat === 0 ? 'rgba(255,255,255,0.3)' : 'rgba(255,255,255,0.12)');
  for (let lon = -180; lon < 180; lon += 30) stroke(meridian(lon), 'rgba(255,255,255,0.12)');
  if (view.kind === 'globe') {
    g.strokeStyle = 'rgba(255,255,255,0.35)';
    g.beginPath();
    g.arc(w / 2, h / 2, globeRadius(w, h, view.zoom), 0, 2 * Math.PI);
    g.stroke();
    // Its scale at its middle, in the corner: some 80 to 200 of the page's pixels.
    const kmPx = made.map.radiusKm / globeRadius(w, h, view.zoom);
    const want = 100 * dpr * kmPx;
    const ten = 10 ** Math.floor(Math.log10(want));
    const km = [1, 2, 5, 10].map((k) => k * ten).find((k) => k >= want * 0.8)!;
    const [x0, y0, len] = [14 * dpr, h - 14 * dpr, km / kmPx];
    g.strokeStyle = 'rgba(255,255,255,0.85)';
    g.lineWidth = 2 * dpr;
    g.beginPath();
    g.moveTo(x0, y0 - 5 * dpr);
    g.lineTo(x0, y0);
    g.lineTo(x0 + len, y0);
    g.lineTo(x0 + len, y0 - 5 * dpr);
    g.stroke();
    g.lineWidth = dpr;
    g.font = `${11 * dpr}px 'Exo 2', sans-serif`;
    g.textAlign = 'left';
    g.fillStyle = 'rgba(255,255,255,0.9)';
    g.fillText(`${km >= 1 ? km.toLocaleString('en') : km} km`, x0 + 4 * dpr, y0 - 7 * dpr);
  }
  const { steps } = made;
  const size = made.map.size;
  const arrow = (from: V3, to: V3, style: string, head = 4) => {
    const [a, b] = [pixelOf(view, from, w, h), pixelOf(view, to, w, h)];
    if (!a || !b || (view.kind === 'flat' && Math.abs(b[0] - a[0]) > w / 2)) return;
    const t = Math.atan2(b[1] - a[1], b[0] - a[0]);
    g.strokeStyle = style;
    g.beginPath();
    g.moveTo(a[0], a[1]);
    g.lineTo(b[0], b[1]);
    g.moveTo(b[0] - head * dpr * Math.cos(t - 0.5), b[1] - head * dpr * Math.sin(t - 0.5));
    g.lineTo(b[0], b[1]);
    g.lineTo(b[0] - head * dpr * Math.cos(t + 0.5), b[1] - head * dpr * Math.sin(t + 0.5));
    g.stroke();
  };
  const near = (d: V3, by: V3, k: number): V3 => {
    const v: V3 = [d[0] + by[0] * k, d[1] + by[1] * k, d[2] + by[2] * k];
    const n = Math.hypot(...v);
    return [v[0] / n, v[1] / n, v[2] / n];
  };
  if ((step === 'plates' || step === 'meet') && steps.plates.length) {
    // How each plate moves, over it (its spin about its axis: the arrows a few hundred km of its travel, much sped up).
    const fastest = Math.max(...steps.plates.map((p) => Math.hypot(...p.spin)));
    for (let lat = -75; lat <= 75; lat += 15)
      for (let i = 0, count = Math.max(1, Math.round(24 * Math.cos((lat * Math.PI) / 180))); i < count; i++) {
        const d = wayOf(lat, -180 + (360 * (i + (lat / 15) * 0.5)) / count);
        const p = steps.plates[steps.plate[cellOf(size, d)]!]!;
        arrow(d, near(d, cross(p.spin, d), 0.07 / fastest), step === 'plates' ? 'rgba(255,255,255,0.75)' : 'rgba(255,255,255,0.45)');
      }
    if (step === 'plates') {
      g.font = `${11 * dpr}px 'Exo 2', sans-serif`;
      g.textAlign = 'center';
      steps.plates.forEach((p, k) => {
        const at = pixelOf(view, p.at, w, h);
        if (!at) return;
        g.fillStyle = 'rgba(0,0,0,0.55)';
        g.beginPath();
        g.arc(at[0], at[1], (p.major ? 8 : 6) * dpr, 0, 2 * Math.PI);
        g.fill();
        g.fillStyle = 'white';
        g.fillText(String(k + 1), at[0], at[1] + 4 * dpr);
      });
    }
  }
  if (step === 'relief') {
    // Its big craters (mapCraters.ts), under its volcanoes, each a ring on its rim, on the ball (as the land is drawn: foreshortened, cut at the globe's
    // edge); one too small for that a dot's ring. Pale if young and still bright, deep blue if old.
    for (const v of steps.craters) {
      const colour = v.age === 0 ? CRATER_COLOURS.young : CRATER_COLOURS.old;
      const r = view.kind === 'flat' ? (v.crater * 180 * w) / (Math.PI * 360) : v.crater * globeRadius(w, h, view.zoom);
      if (r > 3 * dpr) {
        stroke(rimOf(v.at, v.crater), colour);
        continue;
      }
      const at = pixelOf(view, v.at, w, h);
      if (!at) continue;
      g.setLineDash([]);
      g.strokeStyle = colour;
      g.beginPath();
      g.arc(at[0], at[1], 2 * dpr, 0, 2 * Math.PI);
      g.stroke();
    }
    // Its big volcanoes, by their state; each chain joined from its youngest.
    const STATE_COLOURS = { active: 'rgba(255, 70, 40, 0.95)', dormant: 'rgba(255, 170, 60, 0.9)', extinct: 'rgba(200, 200, 200, 0.35)' } as const;
    steps.volcanoes.forEach((v, i) => {
      const at = pixelOf(view, v.at, w, h);
      const next = steps.volcanoes[i + 1];
      if (next && next.chain >= 0 && next.chain === v.chain) stroke([v.at, next.at], 'rgba(255, 120, 60, 0.6)', [2, 2]);
      if (!at) return;
      const r = view.kind === 'flat' ? (v.wide * 180 * w) / (Math.PI * 360) : v.wide * globeRadius(w, h, view.zoom);
      g.strokeStyle = STATE_COLOURS[v.state];
      g.beginPath();
      g.arc(at[0], at[1], Math.max(2 * dpr, r), 0, 2 * Math.PI);
      g.stroke();
    });
  }
  if (step === 'water' || step === 'valleys' || step === 'shapes') {
    // Its rivers: from each place to where its water goes, as wide as their water (from 1,000 m³/s and some 25 of its cells drained, as their
    // basins have had room to gather their streams; none drawn across a lake).
    const water = steps.water;
    const wide = (25 * 4 * Math.PI * made.map.radiusKm ** 2) / water.flow.length;
    g.lineCap = 'round';
    // (In its own step, each its pattern's colour.)
    const patterns = step === 'shapes' ? [2, 3, 4, 1] : [-1];
    for (const pattern of patterns)
    for (const [from, to] of [[1000, 5000], [5000, 25_000], [25_000, 125_000], [125_000, Infinity]] as const) {
      g.strokeStyle = `rgb(${(pattern < 0 ? WATER_COLOURS.river : SHAPE_COLOURS[PATTERNS[pattern] as 'meandering']).join(',')})`;
      g.lineWidth = dpr * (0.8 + 0.8 * Math.log(from / 1000) / Math.log(5));
      g.beginPath();
      for (let c = 0; c < water.flow.length; c++) {
        const [q, d] = [water.flow[c]!, water.down[c]!];
        if (q < from || q >= to || d < 0 || water.ocean[c] || water.drains[c]! < wide || made.map.water[c * WATER]! > 0) continue;
        if (pattern >= 0 && steps.shapes.pattern[c] !== pattern) continue;
        const [a, b] = [pixelOf(view, made.ways[c]!, w, h), pixelOf(view, made.ways[d]!, w, h)];
        if (!a || !b || (view.kind === 'flat' && Math.abs(b[0] - a[0]) > w / 2)) continue;
        g.moveTo(a[0], a[1]);
        g.lineTo(b[0], b[1]);
      }
      g.stroke();
    }
    g.lineWidth = dpr;
    g.lineCap = 'butt';
  }
  // Its last ice age's reach.
  const ice = step === 'history' ? iceEdges(made) : null;
  const { sunward } = made.map;
  if (ice) for (const line of sunward ? [ringRound(sunward, 90 - ice.iceAge)] : [parallel(ice.iceAge), parallel(-ice.iceAge)]) stroke(line, 'rgba(230, 245, 255, 0.85)', [8, 5]);
  // (A world locked to its sun: where that stands overhead, its twilight ring.)
  if (sunward && ROUND_ITS_SUN.has(step)) for (const height of [85, 0]) stroke(ringRound(sunward, height), 'rgba(255,255,255,0.6)', [4, 4]);
  else if (step === 'warmth' || step === 'rain')
    for (const lat of [steps.tropics, ...jetsOf(steps.tropics, steps.climate.jets)].flatMap((l) => [l, -l])) stroke(parallel(lat), Math.abs(lat) === steps.tropics ? 'rgba(255,255,255,0.6)' : 'rgba(255,255,255,0.35)', [6, 4]);
  // The gate: where it stands on every map; in its own step, which way its view looks.
  const { up, ahead } = viewOf(made);
  const gate = pixelOf(view, up, w, h);
  if (step === 'gate') arrow(up, near(up, ahead, VIEW_ARROW / made.map.radiusKm), 'rgba(255, 210, 120, 0.95)', 7);
  if (gate) {
    g.strokeStyle = 'rgb(255, 160, 40)';
    g.lineWidth = 2 * dpr;
    g.beginPath();
    g.arc(gate[0], gate[1], (step === 'gate' ? 7 : 5) * dpr, 0, 2 * Math.PI);
    g.stroke();
    g.lineWidth = dpr;
  }
}
