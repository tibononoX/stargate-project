// Where the gate is on the page (its centre, top and size), kept up to date on resize, so the landscape
// can stand it on a platform or in the ground.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { GateBox } from '../lib/mount.ts';

export function useGateBox(): [(el: HTMLElement | null) => void, GateBox | null] {
  const [box, setBox] = useState<GateBox | null>(null);
  const element = useRef<HTMLElement | null>(null);
  const measure = useCallback(() => {
    // Where it is drawn, whichever gate is: its container is absolutely placed and has no size of its own.
    const el = element.current?.querySelector('.gateSpot') ?? null;
    if (!el) return setBox(null);
    const r = el.getBoundingClientRect();
    if (r.width === 0) return;
    setBox((old) => {
      const next = { cx: Math.round(r.left + r.width / 2), top: Math.round(r.top), size: Math.round(r.width) };
      return old && old.cx === next.cx && old.top === next.top && old.size === next.size ? old : next;
    });
  }, []);
  const observer = useRef<ResizeObserver | null>(null);
  const ref = useCallback(
    (el: HTMLElement | null) => {
      observer.current?.disconnect();
      element.current = el;
      const art = el?.querySelector('.gateSpot');
      if (art) {
        observer.current = new ResizeObserver(measure);
        observer.current.observe(art);
      }
      measure();
    },
    [measure],
  );
  useEffect(() => {
    window.addEventListener('resize', measure);
    return () => window.removeEventListener('resize', measure);
  }, [measure]);
  return [ref, box];
}
