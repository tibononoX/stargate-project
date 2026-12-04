// The performance overlay (the owner's request): the performance log's figures of the last second over the game, in
// the frame rate counter's corner (it replaces the counter while shown), with a graph of the last minute. Shown
// while the log records and the player has it on (Settings > Display). Updated once a second, with each sample
// (lib/sessionRecorder.ts): it moves nothing on the frame clock. Its headline is what moves the picture, as the
// counter's: the game clock's beats, or the browser's frames when the browser runs the animations (pictureRate).
import { useEffect, useState } from 'react';
import { fpsColor } from '../lib/fps.ts';
import { layerCount, pictureRate, STALL_MS, type Sample } from '../lib/sessionLog.ts';
import { recentSamples, sessionLogState, subscribeSessionLog } from '../lib/sessionRecorder.ts';
import { overlayShown } from '../lib/settings.ts';
import { useStore } from '../lib/store.ts';

/** The graph: the last minute, a sample a second. */
const GRAPH_SECONDS = 60;
const W = 180;
const H = 34;
/** The page's work per frame the graph's top stands for, ms. */
const MAIN_TOP = 33;

const clock = (h: number) => `${String(Math.floor(h)).padStart(2, '0')}:${String(Math.floor((h % 1) * 60)).padStart(2, '0')}`;

/** A line through the samples' `value`s, `top` at the graph's top, the newest at its right edge. */
function line(samples: readonly Sample[], value: (s: Sample) => number, top: number): string {
  const step = W / (GRAPH_SECONDS - 1);
  const start = GRAPH_SECONDS - samples.length;
  return samples.map((s, i) => `${((start + i) * step).toFixed(1)},${(H - (H * Math.min(Math.max(value(s), 0), top)) / top).toFixed(1)}`).join(' ');
}

export function PerfOverlay() {
  const show = useStore((s) => overlayShown(s.settings));
  const [, setVersion] = useState(0);
  useEffect(() => (show ? subscribeSessionLog(() => setVersion((n) => n + 1)) : undefined), [show]);
  if (!show) return null;
  const last = sessionLogState().last;
  if (!last) return <div className="perfOverlay">Performance log starting...</div>;

  const recent = recentSamples(GRAPH_SECONDS);
  const top = Math.max(60, last.fpsLimit ?? 0, ...recent.map((s) => s.fps));
  const stalls = recent.filter((s) => s.gap.max >= STALL_MS).length;
  const heaviest = Object.entries(last.beatBy).sort((a, b) => b[1] - a[1])[0];
  const picture = pictureRate(last);
  const browser = picture.by === 'browser';
  const animations = last.animations.held + last.animations.running;
  return (
    <div className="perfOverlay" aria-hidden="true">
      <div>
        <b style={{ color: fpsColor(picture.rate) }}>{picture.rate} fps</b>{' '}
        {browser ? `drawn (the browser runs the animations) · ${last.beats} game beats` : `game · ${Math.round(last.fps)} drawn`} · limit {last.fpsLimit ?? 'none'}
      </div>
      <div>
        frames {last.gap.median} ms apart · p95 {last.gap.p95} · worst {last.gap.max}
        {stalls > 0 && <span className="perfBad"> · {stalls} s stalled/min</span>}
      </div>
      <div>
        page {last.main.mean} ms/frame · p95 {last.main.p95} · worst {last.main.max}
      </div>
      <div>
        {browser ? `browser runs ${animations} anims` : `clock ${last.hold} ms/s holding ${animations} anims`} · beats {last.beatWork} ms/s
        {heaviest && heaviest[1] > 0 ? ` (${heaviest[0]} ${heaviest[1]})` : ''}
      </div>
      <div>
        scene {last.scene.renders} redraws {last.scene.ms} ms · {last.nodes} el · {layerCount(last.layers)} layers{last.canvases > 0 ? ` · ${last.canvases} canvas` : ''}
      </div>
      {last.planet !== null && (
        <div>
          planet #{last.planet}
          {last.hour !== null && ` · ${clock(last.hour)} · sun ${last.sun}° ${last.phase}`}
          {last.weather && ` · ${last.weather.kind}`} · gate {last.gate ?? '-'}
        </div>
      )}
      <div>
        {last.width}×{last.height} @{last.dpr} · {last.transport ?? last.connection}
        {last.heap !== undefined && ` · ${last.heap} MB`}
        {!last.focused && ' · unfocused'}
      </div>
      <svg className="perfGraph" width={W} height={H} viewBox={`0 0 ${W} ${H}`}>
        <line x1={0} x2={W} y1={H - (H * (last.fpsLimit ?? top)) / top} y2={H - (H * (last.fpsLimit ?? top)) / top} className="perfLimit" />
        <polyline points={line(recent, (s) => s.fps, top)} className="perfDrawn" />
        <polyline points={line(recent, (s) => s.beats, top)} className="perfBeats" />
        <polyline points={line(recent, (s) => s.main.p95, MAIN_TOP)} className="perfMain" />
      </svg>
      <div className="perfLegend">
        <span className="perfBeats">game beats</span> <span className="perfDrawn">drawn</span> <span className="perfMain">page p95 (0-{MAIN_TOP} ms)</span>
      </div>
    </div>
  );
}
