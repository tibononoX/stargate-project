// The puddle jumper's HUD while it is flown (jumperHud.ts): beside the stick's circle, its 3D diagram and its numbers, set each beat by the page through `set`
// (no React drawing a beat: CameraTrial.tsx `hudSet`); none while it is not flown.
import { useEffect, useRef } from 'react';
import type { Hud } from './jumperHud.ts';

const R = 40;
const at = ([x, y]: readonly [number, number]) => [(x * R).toFixed(1), (-y * R).toFixed(1)] as const;

export function JumperHud({ set }: { /** Where the page finds how to show it, or hide it (null). */ set: { current: ((hud: Hud | null) => void) | null } }) {
  const box = useRef<HTMLDivElement>(null);
  const axes = useRef<(SVGLineElement | null)[]>([]);
  const going = useRef<SVGLineElement>(null);
  const pushed = useRef<SVGLineElement>(null);
  const rows = useRef<(HTMLElement | null)[]>([]);
  useEffect(() => {
    set.current = (hud) => {
      const el = box.current;
      if (!el) return;
      el.hidden = !hud;
      if (!hud) return;
      hud.axes.forEach((a, i) => {
        const [x, y] = at(a);
        axes.current[i]?.setAttribute('x2', x);
        axes.current[i]?.setAttribute('y2', y);
        const [bx, by] = at([-a[0], -a[1]]);
        axes.current[i]?.setAttribute('x1', bx);
        axes.current[i]?.setAttribute('y1', by);
      });
      for (const [line, way] of [[going.current, hud.going], [pushed.current, hud.pushed]] as const) {
        const [x, y] = at(way);
        line?.setAttribute('x2', x);
        line?.setAttribute('y2', y);
      }
      const said = [`${hud.speed.toFixed(1)} m/s`, `${Math.round(hud.altitude)} m`, `${hud.radio < 100 ? hud.radio.toFixed(1) : Math.round(hud.radio)} m`, hud.g.toFixed(1)];
      said.forEach((s, i) => {
        const row = rows.current[i];
        if (row && row.textContent !== s) row.textContent = s;
      });
    };
    return () => void (set.current = null);
  }, [set]);
  return (
    <div className="camera-hud" ref={box} hidden aria-hidden="true">
      <svg viewBox="-48 -48 96 96">
        <circle r={R} />
        {[0, 1, 2].map((i) => (
          <line key={i} className="camera-hud-axis" ref={(l) => void (axes.current[i] = l)} />
        ))}
        <line className="camera-hud-going" ref={going} x1={0} y1={0} />
        <line className="camera-hud-pushed" ref={pushed} x1={0} y1={0} />
      </svg>
      <dl>
        {['SPD', 'ALT', 'RAD', 'G'].map((name, i) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd ref={(d) => void (rows.current[i] = d)} />
          </div>
        ))}
      </dl>
    </div>
  );
}
