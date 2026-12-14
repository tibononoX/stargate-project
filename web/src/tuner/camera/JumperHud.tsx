// The puddle jumper's HUD while it is flown (jumperHud.ts): low in the middle of the view, its artificial horizon, its 3D diagram and its numbers, set each beat
// by the page through `set` (no React drawing a beat: CameraTrial.tsx `hudSet`); none while it is not flown.
import { useEffect, useRef } from 'react';
import type { Hud } from './jumperHud.ts';
import { LIGHT } from './space.ts';

const R = 40;
/** The horizon's scale: so many px a degree of pitch (45 degrees to its circle's edge). */
const PER_DEGREE = R / 45;
/** Its pitch's marks, degrees: up solid, down dashed. */
const MARKS = [-60, -45, -30, -15, 15, 30, 45, 60] as const;
/** Half its throttle bar's height, px. */
const BAR = 40;
const at = ([x, y]: readonly [number, number]) => [(x * R).toFixed(1), (-y * R).toFixed(1)] as const;

export function JumperHud({ set }: { /** Where the page finds how to show it, or hide it (null). */ set: { current: ((hud: Hud | null) => void) | null } }) {
  const box = useRef<HTMLDivElement>(null);
  const ball = useRef<SVGGElement>(null);
  const axes = useRef<(SVGLineElement | null)[]>([]);
  const going = useRef<SVGLineElement>(null);
  const pushed = useRef<SVGLineElement>(null);
  const mode = useRef<HTMLParagraphElement>(null);
  /** What it is busy with that one should know: matching the ground's turning (jumperHud.ts matchingOf). */
  const note = useRef<HTMLParagraphElement>(null);
  const noteLeft = useRef<HTMLSpanElement>(null);
  const rows = useRef<(HTMLElement | null)[]>([]);
  const bar = useRef<SVGRectElement>(null);
  useEffect(() => {
    const text = (el: Element | null | undefined, s: string) => {
      if (el && el.textContent !== s) el.textContent = s;
    };
    set.current = (hud) => {
      const el = box.current;
      if (!el) return;
      el.hidden = !hud;
      if (!hud) return;
      // (The horizon turned against its roll, moved down as its nose goes up.)
      ball.current?.setAttribute('transform', `rotate(${(-hud.roll).toFixed(1)}) translate(0 ${(hud.pitch * PER_DEGREE).toFixed(1)})`);
      hud.axes.forEach((a, i) => {
        const [x, y] = at(a);
        const [bx, by] = at([-a[0], -a[1]]);
        const line = axes.current[i];
        line?.setAttribute('x1', bx);
        line?.setAttribute('y1', by);
        line?.setAttribute('x2', x);
        line?.setAttribute('y2', y);
      });
      for (const [line, way] of [[going.current, hud.going], [pushed.current, hud.pushed]] as const) {
        const [x, y] = at(way);
        line?.setAttribute('x2', x);
        line?.setAttribute('y2', y);
      }
      text(mode.current, hud.reversed ? `${hud.mode} · REVERSE` : hud.mode);
      // (Coming down from space onto a planet whose ground turns fast: so much speed left to match, so long: docs/jumper-plan/12.)
      if (note.current) note.current.hidden = !hud.matching;
      if (hud.matching) {
        const s = Math.ceil(hud.matching.seconds);
        const v = hud.matching.speed;
        text(noteLeft.current, `${v < 1000 ? `${Math.round(v)} m/s` : `${(v / 1000).toFixed(1)} km/s`} · ${s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${s % 60} s`}`);
      }
      // (Out in space, as light's speed goes once it is a hundredth of it: docs/jumper-plan/12 phase 2.)
      const speedOf = (v: number) =>
        v < 1000 ? `${v.toFixed(1)} m/s` : v < 0.01 * LIGHT ? `${(v / 1000).toLocaleString('en', { maximumFractionDigits: v < 100_000 ? 2 : 0 })} km/s` : `${(v / LIGHT).toFixed(v < LIGHT ? 3 : v < 100 * LIGHT ? 1 : 0)} c`;
      const fast = speedOf(hud.speed);
      const high = (m: number) => (m < 100 ? `${m.toFixed(1)} m` : m < 10_000 ? `${Math.round(m)} m` : `${(m / 1000).toFixed(1)} km`);
      const air = hud.pressure === null ? 'none' : hud.pressure >= 10 ? `${Math.round(hud.pressure)} hPa` : `${hud.pressure.toFixed(hud.pressure >= 1 ? 1 : 3)} hPa`;
      // (Out of the air, its orbit: how high it goes and how low, km; off for good, none high; under the ground, it falls.)
      const km = (m: number) => `${Math.round(m / 1000).toLocaleString('en')}`;
      const orbit = hud.orbit ? `${Number.isFinite(hud.orbit.apo) ? km(hud.orbit.apo) : '∞'} / ${km(hud.orbit.peri)} km` : '';
      // (In space mode, the most it may go there and what holds it back: its name, none in open space.)
      const most = hud.space ? `${speedOf(hud.space.most)}${hud.space.by ? `, ${hud.space.by}` : ''}` : '';
      [fast, high(hud.altitude), high(hud.radio), air, hud.g.toFixed(1), `${Math.round(hud.throttle * 100)} %`, orbit, most].forEach((s, i) => text(rows.current[i], s));
      for (const [i, shown] of [[6, !!hud.orbit], [7, !!hud.space]] as const) {
        const row = rows.current[i]?.parentElement;
        if (row) row.hidden = !shown;
      }
      // (Its throttle's bar: in flight from the bottom, its setting; in hover from the middle, ahead up and back down.)
      const [from, to] = hud.mode !== 'HOVER' ? [BAR, BAR - hud.throttle * 2 * BAR] : [0, -hud.throttle * BAR];
      bar.current?.setAttribute('y', Math.min(from, to).toFixed(1));
      bar.current?.setAttribute('height', Math.abs(to - from).toFixed(1));
    };
    return () => void (set.current = null);
  }, [set]);
  return (
    <div className="camera-hud" ref={box} hidden aria-hidden="true">
      <svg viewBox="-48 -48 96 96" className="camera-hud-horizon">
        <defs>
          <clipPath id="camera-hud-ball">
            <circle r={R} />
          </clipPath>
        </defs>
        <circle r={R} />
        <g clipPath="url(#camera-hud-ball)">
          <g ref={ball}>
            <rect className="camera-hud-ground" x={-150} y={0} width={300} height={150} />
            <line className="camera-hud-line" x1={-150} y1={0} x2={150} y2={0} />
            {MARKS.map((d) => (
              <line key={d} className={d > 0 ? 'camera-hud-mark' : 'camera-hud-mark below'} x1={-10} y1={-d * PER_DEGREE} x2={10} y2={-d * PER_DEGREE} />
            ))}
          </g>
        </g>
        {/* Its own mark, fixed: its wings and its nose. */}
        <path className="camera-hud-plane" d="M -20 0 H -7 L -3 4 L 0 0 L 3 4 L 7 0 H 20" />
      </svg>
      <svg viewBox="-48 -48 96 96">
        <circle r={R} />
        {[0, 1, 2].map((i) => (
          <line key={i} className="camera-hud-axis" ref={(l) => void (axes.current[i] = l)} />
        ))}
        <line className="camera-hud-going" ref={going} x1={0} y1={0} />
        <line className="camera-hud-pushed" ref={pushed} x1={0} y1={0} />
      </svg>
      <svg viewBox={`-5 ${-BAR - 2} 10 ${2 * BAR + 4}`} className="camera-hud-throttle">
        <rect className="camera-hud-slot" x={-3} y={-BAR} width={6} height={2 * BAR} />
        <rect className="camera-hud-thrust" ref={bar} x={-3} y={0} width={6} height={0} />
        <line className="camera-hud-axis" x1={-5} y1={0} x2={5} y2={0} />
      </svg>
      <div className="camera-hud-numbers">
        <p className="camera-hud-mode" ref={mode} />
        <p className="camera-hud-note" ref={note} hidden>
          MATCHING GROUND SPIN
          <span ref={noteLeft} />
        </p>
        <dl>
          {['SPD', 'ALT', 'RAD', 'AIR', 'G', 'THR', 'ORB', 'MAX'].map((name, i) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd ref={(d) => void (rows.current[i] = d)} />
            </div>
          ))}
        </dl>
      </div>
    </div>
  );
}
