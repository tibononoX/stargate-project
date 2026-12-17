// The hands on a model's stage: a drag turns it, two fingers (or the right button, or Shift) slide it, the wheel or a pinch comes nearer, the arrows, +
// and - too; a click is told apart from a drag (`clicked`, px in the stage).
import { useEffect, useRef, type KeyboardEvent, type PointerEvent, type RefObject } from 'react';
import { nearer, slid, turned, type Orbit, type Stage } from './orbit.ts';

/** How far a hand may tremble and still click, px; how far a wheel may (a fine one rests between two ticks, and sends both by turns). */
const STILL = 5, WHEEL_STILL = 3;

export function useHands(box: RefObject<HTMLDivElement | null>, orbit: RefObject<Orbit>, stage: Stage | null, reach: readonly [number, number], low: number, clicked?: (x: number, y: number) => void) {
  const hands = useRef(new Map<number, { x: number; y: number }>());
  const press = useRef<{ x: number; y: number; still: boolean } | null>(null);
  // (Not passive: the page doesn't zoom or scroll with it.)
  useEffect(() => {
    const el = box.current!;
    let turnedBy = 0;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      turnedBy += e.deltaY;
      if (Math.abs(turnedBy) < WHEEL_STILL) return;
      orbit.current = nearer(orbit.current, Math.exp(Math.max(-60, Math.min(60, turnedBy)) * 0.0022), reach);
      turnedBy = 0;
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, [box, orbit, reach]);
  const lift = (e: PointerEvent<HTMLDivElement>) => {
    const still = hands.current.delete(e.pointerId) && e.type === 'pointerup' && press.current?.still;
    press.current = null;
    const at = e.currentTarget.getBoundingClientRect();
    if (still) clicked?.(e.clientX - at.left, e.clientY - at.top);
  };
  return {
    onPointerDown: (e: PointerEvent<HTMLDivElement>) => {
      e.currentTarget.setPointerCapture(e.pointerId);
      press.current = { x: e.clientX, y: e.clientY, still: hands.current.size === 0 && e.button === 0 };
      hands.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
    },
    onPointerMove: (e: PointerEvent<HTMLDivElement>) => {
      const was = hands.current.get(e.pointerId);
      if (!was || !stage) return;
      const to = { x: e.clientX, y: e.clientY };
      const pressed = press.current;
      if (pressed?.still && Math.hypot(to.x - pressed.x, to.y - pressed.y) < STILL) return;
      if (pressed) pressed.still = false;
      const [dx, dy] = [to.x - was.x, to.y - was.y];
      const other = [...hands.current].find(([id]) => id !== e.pointerId)?.[1];
      if (other) {
        const apart = (p: { x: number; y: number }) => Math.max(20, Math.hypot(p.x - other.x, p.y - other.y));
        orbit.current = slid(nearer(orbit.current, apart(was) / apart(to), reach), dx / 2, dy / 2, stage);
      } else if (e.buttons & 6 || e.shiftKey) orbit.current = slid(orbit.current, dx, dy, stage);
      else orbit.current = turned(orbit.current, dx, dy, low);
      hands.current.set(e.pointerId, to);
    },
    onPointerUp: lift,
    onPointerCancel: lift,
    onContextMenu: (e: { preventDefault(): void }) => e.preventDefault(),
    onKeyDown: (e: KeyboardEvent) => {
      const o = orbit.current;
      const to: Record<string, () => Orbit> = {
        ArrowLeft: () => turned(o, -18, 0, low),
        ArrowRight: () => turned(o, 18, 0, low),
        ArrowUp: () => turned(o, 0, -18, low),
        ArrowDown: () => turned(o, 0, 18, low),
        '+': () => nearer(o, 0.9, reach),
        '=': () => nearer(o, 0.9, reach),
        '-': () => nearer(o, 1.1, reach),
      };
      if (!to[e.key]) return;
      e.preventDefault();
      orbit.current = to[e.key]!();
    },
  };
}
