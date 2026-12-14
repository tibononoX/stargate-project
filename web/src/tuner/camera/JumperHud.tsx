// The puddle jumper's HUD while it is flown (jumperHud.ts): low in the middle of the view, in the style of the jumper's own in the show (the owner, 2026-12-14,
// with a still of it: "Rework the Hud to be in this style. It shouldn't obscure the view tho"): a thin glowing blue frame notched above and below, its panels
// cut at the corners, faintly tinted, outlined pale, their figures gold, their graphics cyan, each labelled on a small tab under it; nothing dark behind it,
// the view seen through. Drawn here, not copied: its artificial horizon, its 3D diagram, its throttle's level and its numbers, set each beat by the page
// through `set` (no React drawing a beat: CameraTrial.tsx `hudSet`); none while it is not flown.
import { useEffect, useRef, type ReactNode } from 'react';
import type { Hud } from './jumperHud.ts';

const R = 38;
/** The horizon's scale: so many px a degree of pitch (45 degrees to its circle's edge). */
const PER_DEGREE = R / 45;
/** Its pitch's marks, degrees: up solid, down dashed. */
const MARKS = [-60, -45, -30, -15, 15, 30, 45, 60] as const;
/** Half its throttle's level's height, px; how many segments it has. */
const BAR = 38;
const SEGMENTS = 19;
const at = ([x, y]: readonly [number, number]) => [(x * R).toFixed(1), (-y * R).toFixed(1)] as const;

/** A panel's outline, its corners cut, filling it (its fill faint, its line pale). */
const Cut = () => (
  <svg className="camera-hud-cut" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M10 0 H90 L100 10 V90 L90 100 H10 L0 90 V10 Z" vectorEffect="non-scaling-stroke" />
  </svg>
);
/** A panel and the tab under it saying what it is. */
const Panel = ({ name, wide, children }: { name: string; wide?: boolean; children: ReactNode }) => (
  <figure className={wide ? 'camera-hud-panel wide' : 'camera-hud-panel'}>
    <div className="camera-hud-in">
      <Cut />
      {children}
    </div>
    <figcaption className="camera-hud-tab">{name}</figcaption>
  </figure>
);

export function JumperHud({ set }: { /** Where the page finds how to show it, or hide it (null). */ set: { current: ((hud: Hud | null) => void) | null } }) {
  const box = useRef<HTMLDivElement>(null);
  const ball = useRef<SVGGElement>(null);
  const axes = useRef<(SVGLineElement | null)[]>([]);
  const going = useRef<SVGLineElement>(null);
  const pushed = useRef<SVGLineElement>(null);
  const mode = useRef<HTMLParagraphElement>(null);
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
      text(mode.current, `${hud.mode} MODE${hud.reversed ? ' · REVERSE' : ''}`);
      const fast = hud.speed < 1000 ? `${hud.speed.toFixed(1)} m/s` : `${(hud.speed / 1000).toFixed(2)} km/s`;
      const high = (m: number) => (m < 100 ? `${m.toFixed(1)} m` : m < 10_000 ? `${Math.round(m)} m` : `${(m / 1000).toFixed(1)} km`);
      const air = hud.pressure === null ? 'none' : hud.pressure >= 10 ? `${Math.round(hud.pressure)} hPa` : `${hud.pressure.toFixed(hud.pressure >= 1 ? 1 : 3)} hPa`;
      [fast, high(hud.altitude), high(hud.radio), air, hud.g.toFixed(1), `${Math.round(hud.throttle * 100)} %`].forEach((s, i) => text(rows.current[i], s));
      // (Its throttle's level: in flight from the bottom, its setting; in hover from the middle, ahead up and back down.)
      const [from, to] = hud.mode === 'FLIGHT' ? [BAR, BAR - hud.throttle * 2 * BAR] : [0, -hud.throttle * BAR];
      bar.current?.setAttribute('y', Math.min(from, to).toFixed(1));
      bar.current?.setAttribute('height', Math.abs(to - from).toFixed(1));
    };
    return () => void (set.current = null);
  }, [set]);
  return (
    <div className="camera-hud" ref={box} hidden aria-hidden="true">
      <svg className="camera-hud-frame" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
        <path d="M2 8 H34 L38 0 H62 L66 8 H98 L100 14 V86 L98 92 H66 L62 100 H38 L34 92 H2 L0 86 V14 Z" vectorEffect="non-scaling-stroke" />
        <path className="inner" d="M3 12 H34.5 L38.5 5 H61.5 L65.5 12 H97 L98 16 V84 L97 88 H65.5 L61.5 95 H38.5 L34.5 88 H3 L2 84 V16 Z" vectorEffect="non-scaling-stroke" />
      </svg>
      <div className="camera-hud-row">
        <Panel name="Attitude">
          <svg viewBox="-44 -44 88 88" className="camera-hud-dial">
            <defs>
              <clipPath id="camera-hud-ball">
                <circle r={R} />
              </clipPath>
            </defs>
            <g clipPath="url(#camera-hud-ball)">
              <g ref={ball}>
                <rect className="camera-hud-ground" x={-150} y={0} width={300} height={150} />
                <line className="camera-hud-line" x1={-150} y1={0} x2={150} y2={0} />
                {MARKS.map((d) => (
                  <line key={d} className={d > 0 ? 'camera-hud-mark' : 'camera-hud-mark below'} x1={-9} y1={-d * PER_DEGREE} x2={9} y2={-d * PER_DEGREE} />
                ))}
              </g>
            </g>
            <circle className="camera-hud-ring" r={R} />
            {/* Its own mark, fixed: its wings and its nose. */}
            <path className="camera-hud-plane" d="M -19 0 H -7 L -3 4 L 0 0 L 3 4 L 7 0 H 19" />
          </svg>
        </Panel>
        <Panel name="Vector">
          <svg viewBox="-44 -44 88 88" className="camera-hud-dial">
            <circle className="camera-hud-ring" r={R} />
            {[0, 1, 2].map((i) => (
              <line key={i} className="camera-hud-axis" ref={(l) => void (axes.current[i] = l)} />
            ))}
            <line className="camera-hud-going" ref={going} x1={0} y1={0} />
            <line className="camera-hud-pushed" ref={pushed} x1={0} y1={0} />
            <circle className="camera-hud-hub" r={2} />
          </svg>
        </Panel>
        <figure className="camera-hud-panel thin">
          <svg viewBox={`-6 ${-BAR - 3} 12 ${2 * BAR + 6}`} className="camera-hud-level">
            <defs>
              <pattern id="camera-hud-segments" width="12" height={(2 * BAR) / SEGMENTS} patternUnits="userSpaceOnUse" y={-BAR}>
                <rect width="12" height={(2 * BAR) / SEGMENTS - 1.2} fill="white" />
              </pattern>
              <mask id="camera-hud-cuts">
                <rect x={-6} y={-BAR} width={12} height={2 * BAR} fill="url(#camera-hud-segments)" />
              </mask>
              <linearGradient id="camera-hud-heat" x1="0" y1={BAR} x2="0" y2={-BAR} gradientUnits="userSpaceOnUse">
                <stop offset="0" stopColor="rgb(230, 110, 40)" />
                <stop offset="1" stopColor="rgb(240, 215, 90)" />
              </linearGradient>
            </defs>
            <rect className="camera-hud-slot" x={-4} y={-BAR} width={8} height={2 * BAR} />
            <rect className="camera-hud-thrust" ref={bar} x={-4} y={0} width={8} height={0} mask="url(#camera-hud-cuts)" />
          </svg>
          <figcaption className="camera-hud-tab">Thr</figcaption>
        </figure>
        <Panel name="Flight data" wide>
          <p className="camera-hud-mode" ref={mode} />
          <dl>
            {['SPD', 'ALT', 'RAD', 'AIR', 'G', 'THR'].map((name, i) => (
              <div key={name}>
                <dt>{name}</dt>
                <dd ref={(d) => void (rows.current[i] = d)} />
              </div>
            ))}
          </dl>
        </Panel>
      </div>
    </div>
  );
}
