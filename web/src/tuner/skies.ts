// Many real skies at once (web/skies.html in development, /tools/skies for admins), to look at the clouds (lib/skyDecks.ts, lib/heaps.ts)
// as the worlds really have them (the owner, 2026-12-06: a sky set by hand looked good, what the weather made of the
// same world did not): each a world by its seed at a moment of its own day, its own weather, drawn by the game's own
// renderer, the land left out. One canvas draws them in turn.
// ?seeds=54,19 (or &from=1: the first `count` worlds from there whose sky has clouds that rise) &count=24 &hour=15 (none:
// the hours of the day in turn) &day=0 &kinds=scattered,few (only those weathers) &weather=storm (that one for all)
// &towering=0.5 (only skies that build up that much) &cols=4 &crop=x,y,w,h (a part of each, of 1920 x 560)
import { planetBody, seededPlanet, skyClock, weatherAt, type WeatherKind } from '@stargate/shared';
import { skyLook } from '../lib/atmosphere.ts';
import { DeckRenderer, cloudColors, type DeckFrame } from '../lib/glDecks.ts';
import { toweringOf } from '../lib/heaps.ts';
import { decksOf } from '../lib/skyDecks.ts';
import { skyPoint } from '../lib/skyProjection.ts';
import { weatherAir, weatherLook } from '../lib/weather.ts';
import { timeAt } from '../viewer/conditions.ts';

const [WIDTH, HORIZON] = [1920, 560];
const q = new URLSearchParams(location.search);
const count = Number(q.get('count') ?? 24);
const cols = Number(q.get('cols') ?? 4);
const kinds = q.get('kinds')?.split(',');
const forced = (q.get('weather') ?? undefined) as WeatherKind | undefined;
const [x0, y0, w0, h0] = (q.get('crop') ?? `0,0,${WIDTH},${HORIZON}`).split(',').map(Number) as [number, number, number, number];
/** A fixed day, so that a sheet shows the same skies again after a change. */
const TODAY = 1_796_500_000_000;

function sky(seed: number, nth: number) {
  const env = seededPlanet(seed);
  if (env.atmosphere.pressure < 0.05 || ['undersea', 'cavern', 'icecave'].includes(env.biome)) return null;
  const hour = q.has('hour') ? Number(q.get('hour')) : 8 + ((nth * 37) % 100) / 10;
  const at = timeAt(env, hour, Number(q.get('day') ?? 0), TODAY);
  const clock = skyClock(env, seed, at);
  const w = weatherAt(env, seed, at, forced);
  const body = planetBody(env, seed);
  const decks = decksOf(w, env, seed, body);
  const look = weatherLook(skyLook(weatherAir(env, w), clock), w);
  const c = cloudColors(look, { altitude: clock.sun.altitude, hidden: 0, planet: body.radiusKm });
  const css = (v: { r: number; g: number; b: number }) => `rgb(${Math.round(v.r)}, ${Math.round(v.g)}, ${Math.round(v.b)})`;
  const frame: DeckFrame = {
    decks,
    colors: { lit: css(c.lit), body: css(c.body), shade: css(c.shade), haze: css(look.horizon), sunset: look.sun.cast },
    sun: [clock.sun.across, Math.sin((clock.sun.altitude * Math.PI) / 180), clock.sun.ahead, look.sun.opacity * look.sun.reach],
    planet: body.radiusKm,
    veil: { color: look.overcast.color, opacity: look.overcast.opacity * 0.3 },
  };
  return { env, hour, clock, w, decks, look, frame };
}

const seeds = q.get('seeds')?.split(',').map(Number) ?? [];
for (let seed = Number(q.get('from') ?? 1); seeds.length < count && !q.has('seeds') && seed < 1e6; seed++) {
  const s = sky(seed, seeds.length);
  if (s && s.clock.sun.altitude > 2 && s.decks.convection.share > 0.02 && s.decks.low.cover < 0.9 && (!kinds || kinds.includes(s.w.kind)) && toweringOf(s.decks.convection) >= Number(q.get('towering') ?? 0)) seeds.push(seed);
}

const tile = { w: Math.floor(innerWidth / cols) - 3, h: 0 };
tile.h = Math.round((tile.w * h0) / w0);
const sheet = document.body.appendChild(document.createElement('canvas'));
sheet.width = innerWidth;
sheet.height = Math.ceil(seeds.length / cols) * (tile.h + 3);
const out = sheet.getContext('2d')!;
const canvas = document.createElement('canvas');
const renderer = DeckRenderer.create(canvas)!;
renderer.place(WIDTH, HORIZON, WIDTH, devicePixelRatio || 1);
let picked = 0;

function draw(seed: number, nth: number) {
  const s = sky(seed, nth);
  if (!s) return;
  const [tx, ty] = [(nth % cols) * (tile.w + 3), Math.floor(nth / cols) * (tile.h + 3)];
  renderer.draw(performance.now(), s.frame, ++picked);
  out.save();
  out.beginPath();
  out.rect(tx, ty, tile.w, tile.h);
  out.clip();
  out.translate(tx, ty);
  out.scale(tile.w / w0, tile.h / h0);
  out.translate(-x0, -y0);
  const fill = out.createLinearGradient(0, 0, 0, HORIZON);
  for (const stop of s.look.stops) fill.addColorStop(Math.min(1, stop.at / 100), stop.color);
  out.fillStyle = fill;
  out.fillRect(0, 0, WIDTH, HORIZON);
  const sun = skyPoint(s.clock.sun, WIDTH, HORIZON);
  out.fillStyle = s.look.sun.core;
  out.globalAlpha = s.look.sun.opacity;
  out.beginPath();
  out.arc(sun.x, sun.y, 22, 0, 2 * Math.PI);
  out.fill();
  out.globalAlpha = 1;
  out.drawImage(canvas, 0, 0, WIDTH, HORIZON + 2);
  out.restore();
  const cv = s.decks.convection;
  out.fillStyle = '#fff';
  out.strokeStyle = '#000';
  out.font = '11px sans-serif';
  const label = `${seed} ${s.env.biome} ${s.w.kind} ${s.hour.toFixed(0)}h · cell ${cv.cell.toFixed(1)} top ${cv.top.toFixed(1)} base ${cv.base.toFixed(1)} share ${cv.share.toFixed(2)} · low ${s.decks.low.cover.toFixed(2)} mid ${s.decks.mid.cover.toFixed(2)} high ${s.decks.high.cover.toFixed(2)}`;
  out.strokeText(label, tx + 4, ty + 12);
  out.fillText(label, tx + 4, ty + 12);
}

// (Again once the shaders are compiled: lib/glProgram.ts hands them out when they are.)
const ready = () => (renderer as unknown as { heaps: unknown }).heaps !== null;
const drawAll = () => {
  const was = ready();
  seeds.forEach(draw);
  document.title = was ? 'Real skies (drawn)' : 'Real skies (compiling)';
  if (!was) setTimeout(drawAll, 500);
};
drawAll();
