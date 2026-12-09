// The event horizon's tool's timeline, across the foot of the page: the gate's sound (how loud it is, its spectrum), the moments of
// the opening or the closing as keys over it, moved by hand (dragged, or the arrows once picked), and where it is now (pressed or
// dragged along the spectrum). What it works out is in timeline.ts.
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import type { Passage } from '../lib/vortex.ts';
import { fileOf } from './gateSound.ts';
import { KEYS, RATE, ROWS, SPAN, STEP, pitchOf, rowOf, shadeOf, spectrumOf, type Key, type Spectrum } from './timeline.ts';

/** Its parts' heights, px: a line of names (there are three: close keys don't hide each other's), its loudness, the spectrum, the seconds. */
const NAME = 21;
const LINES = 3;
/** The deep water's own names, a line under them. */
const MORE = '#8fb4f2';
const WAVE = 34;
const BANDS = 110;
const RULER = 16;
const NAMES = (LINES + 1) * NAME;
const HEIGHT = NAMES + WAVE + BANDS + RULER;
/** The pitches written beside the spectrum, Hz. */
const PITCHES = [100, 1000, 10000];
const ORANGE = '#f08a24';

const sounds = new Map<Passage['kind'], Promise<Spectrum>>();
/** Each sound's, worked out once. */
function soundOf(kind: Passage['kind']): Promise<Spectrum> {
  let found = sounds.get(kind);
  if (!found) {
    found = fileOf(kind)
      .then((bytes) => new OfflineAudioContext(1, 1, RATE).decodeAudioData(bytes))
      .then((heard) => {
        const sides = Array.from({ length: heard.numberOfChannels }, (_, c) => heard.getChannelData(c));
        return spectrumOf(sides[0]!.map((_, i) => sides.reduce((sum, side) => sum + side[i]!, 0) / sides.length));
      });
    sounds.set(kind, found);
    found.catch(() => sounds.delete(kind));
  }
  return found;
}

/** How loud it is over its spectrum, a pixel a column. */
function paint(canvas: HTMLCanvasElement, { columns, levels, loud }: Spectrum) {
  canvas.width = columns;
  canvas.height = WAVE + BANDS;
  const ctx = canvas.getContext('2d')!;
  const image = ctx.createImageData(columns, WAVE + BANDS);
  const put = (x: number, y: number, [r, g, b]: readonly [number, number, number]) => image.data.set([r, g, b, 255], 4 * (y * columns + x));
  for (let x = 0; x < columns; x++) {
    for (let y = 0; y < WAVE; y++) put(x, y, WAVE - y <= Math.max(1, loud[x]! * (WAVE - 3)) ? [150, 190, 235] : [22, 25, 31]);
    // (The spectrum's lowest at the bottom.)
    for (let y = 0; y < BANDS; y++) put(x, WAVE + y, shadeOf(levels[x * ROWS + Math.round(((BANDS - 1 - y) / (BANDS - 1)) * (ROWS - 1))]!));
  }
  ctx.putImageData(image, 0, 0);
}

type Props = {
  kind: Passage['kind'];
  keys: readonly Key[];
  /** The default ones: a moved one is marked. */
  defaults: readonly Key[];
  picked: string | null;
  /** More moments, each a setting of its own, on a line of theirs: moved freely. */
  more: readonly (Key & { name: string; about: string; moved: boolean })[];
  onMore: (key: string, ms: number) => void;
  /** Where the playbar was last put, ms from the sound's start: a small mark under the spectrum. */
  mark: number;
  /** Where it is now, ms from the sound's start; null: nowhere (nothing is played or held). Read at each beat. */
  now: () => number | null;
  onPick: (key: string) => void;
  onMove: (key: string, ms: number) => void;
  onSeek: (ms: number) => void;
};

export function SoundTimeline({ kind, keys, defaults, picked, more, onMore, mark, now, onPick, onMove, onSeek }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const head = useRef<HTMLDivElement>(null);
  const [spectrum, setSpectrum] = useState<Spectrum | null>(null);
  const [failed, setFailed] = useState(false);
  const [from, to] = SPAN[kind];
  const share = (ms: number) => (100 * (ms - from)) / (to - from);
  const lasts = spectrum ? spectrum.columns * STEP : 0;

  useEffect(() => {
    let gone = false;
    setSpectrum(null);
    setFailed(false);
    soundOf(kind).then((s) => gone || setSpectrum(s), () => gone || setFailed(true));
    return () => {
      gone = true;
    };
  }, [kind]);
  useEffect(() => {
    if (spectrum && canvas.current) paint(canvas.current, spectrum);
  }, [spectrum]);

  const latest = useRef({ now, share });
  latest.current = { now, share };
  useEffect(
    () =>
      onBeat(() => {
        const el = head.current;
        if (!el) return;
        const ms = latest.current.now();
        el.style.display = ms === null ? 'none' : '';
        if (ms !== null) el.style.left = `${Math.min(100, latest.current.share(ms))}%`;
      }, 'sound timeline'),
    [],
  );

  /** Where the pointer is, ms from the sound's start. */
  const msAt = (x: number) => {
    const r = box.current!.getBoundingClientRect();
    return Math.min(to, Math.max(from, from + ((x - r.left) / r.width) * (to - from)));
  };
  // A key is held by where it was taken: pressing it doesn't move it.
  const held = useRef<{ key: string; off: number; x: number; moved: boolean } | null>(null);
  const take = (e: PointerEvent<HTMLElement>, { key, ms }: Key) => {
    e.stopPropagation();
    e.currentTarget.setPointerCapture(e.pointerId);
    held.current = { key, off: ms - msAt(e.clientX), x: e.clientX, moved: false };
    onPick(key);
  };
  const drag = (e: PointerEvent<HTMLElement>) => {
    const h = held.current;
    if (!h) return;
    h.moved ||= Math.abs(e.clientX - h.x) > 2;
    if (h.moved) onMove(h.key, msAt(e.clientX) + h.off);
  };
  const drop = () => {
    held.current = null;
  };
  const nudge = (e: KeyboardEvent, { key, ms }: Key) => {
    const way = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!way) return;
    e.preventDefault();
    onMove(key, ms + way * (e.shiftKey ? 100 : 10));
  };
  const seek = (e: PointerEvent<HTMLElement>) => {
    if (e.type === 'pointerdown') e.currentTarget.setPointerCapture(e.pointerId);
    if (e.buttons & 1) onSeek(msAt(e.clientX));
  };

  return (
    <div style={{ padding: '0 44px 0 14px' }}>
      <div ref={box} style={{ position: 'relative', height: HEIGHT, userSelect: 'none' }}>
        <div style={{ position: 'absolute', left: 0, right: 0, top: NAMES, height: WAVE + BANDS, background: 'rgb(14, 16, 22)', cursor: 'crosshair', touchAction: 'none' }} title="Press or drag: go to that moment" onPointerDown={seek} onPointerMove={seek}>
          {spectrum && <canvas ref={canvas} aria-label="How loud the sound is, and its spectrum" style={{ position: 'absolute', left: `${share(0)}%`, width: `${share(lasts) - share(0)}%`, height: '100%', clipPath: `inset(0 ${Math.max(0, 100 - (100 * to) / lasts)}% 0 0)` }} />}
          {!spectrum && <span style={{ position: 'absolute', left: `${share(0)}%`, top: 12, paddingLeft: 8, color: '#9aa0aa' }}>{failed ? 'The sound could not be read.' : 'Reading the sound…'}</span>}
        </div>
        {PITCHES.map((hz) => (
          <span key={hz} style={{ position: 'absolute', left: '100%', top: NAMES + WAVE + BANDS * (1 - rowOf(hz) / rowOf(pitchOf(ROWS - 1))) - 7, paddingLeft: 5, fontSize: 10, color: '#7d838d', whiteSpace: 'nowrap' }}>
            {hz >= 1000 ? `${hz / 1000} kHz` : `${hz} Hz`}
          </span>
        ))}
        {Array.from({ length: Math.floor(to / 500) - Math.ceil(from / 500) + 1 }, (_, i) => (Math.ceil(from / 500) + i) * 500).map((ms) => (
          <span key={ms} style={{ position: 'absolute', left: `${share(ms)}%`, bottom: 0, height: RULER, borderLeft: '1px solid #4a505a', paddingLeft: 3, fontSize: 10, lineHeight: `${RULER}px`, color: ms === 0 ? ORANGE : '#7d838d', whiteSpace: 'nowrap', pointerEvents: 'none' }}>
            {ms === 0 ? 'sound' : ms % 1000 === 0 ? `${ms / 1000} s` : ''}
          </span>
        ))}
        {keys.map((k, i) => {
          const { name, about } = KEYS[kind][i]!;
          const on = picked === k.key;
          const moved = k.ms !== defaults[i]!.ms;
          const color = on ? ORANGE : moved ? '#7fc4ff' : '#c9ced6';
          const top = (i % LINES) * NAME;
          // (The last ones are written to the left of their line, so as not to run off the page.)
          const left = share(k.ms) > 92;
          return (
            <div key={k.key} style={{ position: 'absolute', left: `${share(k.ms)}%`, top, height: NAMES + WAVE + BANDS - top, zIndex: on ? 2 : 1, pointerEvents: 'none' }}>
              <div style={{ position: 'absolute', left: -0.5, top: 0, bottom: 0, width: on ? 2 : 1, background: color, opacity: on ? 1 : 0.75 }} />
              <button
                type="button"
                title={`${name}: ${about}. Drag it, or the left and right arrows (with Shift, ten times as far)`}
                aria-pressed={on}
                onPointerDown={(e) => take(e, k)}
                onPointerMove={drag}
                onPointerUp={drop}
                onPointerCancel={drop}
                onKeyDown={(e) => nudge(e, k)}
                onFocus={() => picked === k.key || onPick(k.key)}
                style={{ position: 'absolute', [left ? 'right' : 'left']: 0, top: 0, height: NAME - 2, padding: '0 6px', border: 0, borderRadius: left ? '3px 0 0 3px' : '0 3px 3px 0', background: color, color: '#16181c', fontSize: 11, fontWeight: 600, whiteSpace: 'nowrap', cursor: 'ew-resize', touchAction: 'none', pointerEvents: 'auto' }}
              >
                {name}
              </button>
            </div>
          );
        })}
        {more.map((k, i) => (
          <div key={k.key} style={{ position: 'absolute', left: `${share(k.ms)}%`, top: LINES * NAME, height: NAME + WAVE + BANDS, zIndex: 2, pointerEvents: 'none' }}>
            <div style={{ position: 'absolute', left: -0.5, top: 0, bottom: 0, width: 1, background: MORE, opacity: 0.75 }} />
            <button
              type="button"
              title={`${k.name}: ${k.about}. Drag it, or the left and right arrows (with Shift, ten times as far)`}
              onPointerDown={(e) => {
                e.stopPropagation();
                e.currentTarget.setPointerCapture(e.pointerId);
                held.current = { key: k.key, off: k.ms - msAt(e.clientX), x: e.clientX, moved: false };
              }}
              onPointerMove={(e) => {
                const h = held.current;
                if (!h) return;
                h.moved ||= Math.abs(e.clientX - h.x) > 2;
                if (h.moved) onMore(h.key, msAt(e.clientX) + h.off);
              }}
              onPointerUp={drop}
              onPointerCancel={drop}
              onKeyDown={(e) => {
                const way = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
                if (!way) return;
                e.preventDefault();
                onMore(k.key, k.ms + way * (e.shiftKey ? 100 : 10));
              }}
              // (The first of two that are close is written to the left of its line.)
              style={{ position: 'absolute', [more[i + 1] && more[i + 1]!.ms - k.ms < 700 ? 'right' : 'left']: 0, top: 0, height: NAME - 2, padding: '0 6px', border: 0, borderRadius: 3, background: k.moved ? '#7fc4ff' : MORE, color: '#16181c', fontSize: 11, fontWeight: 600, whiteSpace: 'nowrap', cursor: 'ew-resize', touchAction: 'none', pointerEvents: 'auto' }}
            >
              {k.name}
            </button>
          </div>
        ))}
        <div title="Plays from here" style={{ position: 'absolute', left: `${share(mark)}%`, top: NAMES + WAVE + BANDS, marginLeft: -5, borderLeft: '5px solid transparent', borderRight: '5px solid transparent', borderBottom: '8px solid #fff', zIndex: 3 }} />
        <div ref={head} style={{ position: 'absolute', top: NAMES, height: WAVE + BANDS, width: 2, marginLeft: -1, background: '#fff', boxShadow: '0 0 4px #000', pointerEvents: 'none', zIndex: 3 }} />
      </div>
    </div>
  );
}
