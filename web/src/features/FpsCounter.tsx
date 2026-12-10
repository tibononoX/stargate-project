// The frame rate counter (the owner's request), the 2D scene's (features/PlanetScene.tsx) and Play in 3D's (tuner/camera/CameraTrial.tsx, the owner's
// request, 2026-12-10: its debug info).
import { useEffect, useRef } from 'react';
import { FrameCounter, fpsColor } from '../lib/fps.ts';
import { onBeat } from '../lib/frameClock.ts';
import { useStore } from '../lib/store.ts';

/**
 * The page's frame rate (the owner's request), small in the scene's top left corner, outlined in black and
 * coloured by the rate (red at 10 or less to white at 60, lib/fps.ts), counted each second and written straight into
 * its text, so it costs no render. What it counts is what moves the picture: the game clock's beats, or, when the
 * player lets the browser run the animations (lib/settings.ts), the frames the browser draws (the beats stay at the
 * limit while the browser moves the particles and clouds at the screen's rate).
 */
export function FpsCounter() {
  const el = useRef<HTMLDivElement>(null);
  const browser = useStore((s) => s.settings.browserAnimations);
  useEffect(() => {
    const counter = new FrameCounter();
    const show = (now: number) => {
      const rate = counter.tick(now);
      const box = el.current;
      if (rate !== null && box) {
        box.textContent = `${rate} fps`;
        box.style.color = fpsColor(rate);
        // In a scaled preview (the editor, the viewer), the same size on the screen as in the game.
        const shown = box.getBoundingClientRect().width / (parseFloat(box.style.getPropertyValue('--fps-scale')) || 1);
        const scale = box.offsetWidth > 0 && shown > 0 ? box.offsetWidth / shown : 1;
        box.style.setProperty('--fps-scale', Math.abs(scale - 1) < 0.02 ? '1' : scale.toFixed(3));
      }
    };
    // The game clock's beats (lib/frameClock.ts): the frames the game draws, at most the frame rate limit.
    if (!browser) return onBeat(show, 'fps counter');
    let id = 0;
    const frame = (t: number) => {
      show(t);
      // Not an animation: counts the frames the browser draws (it moves the animations itself; this moves nothing).
      id = requestAnimationFrame(frame);
    };
    // Not an animation: the counter's first frame.
    id = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(id);
  }, [browser]);
  return <div ref={el} className="scene-fps" aria-hidden="true" />;
}
