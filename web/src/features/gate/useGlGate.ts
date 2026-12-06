// The gate drawn by the graphics card (lib/glGate.ts, docs/GL_PLAN.md phase 3), as two layers of the scene's canvas
// (`back`: the wormhole's gradient; `front`: the iris, the stone, the lit chevrons; the event horizon between them).
// The art's parts are drawn by the browser into pictures (./gateRaster.tsx) at the gate's size on this screen: first
// those the gate shows at rest, then those it may come to (the lock chevron pulled in, the iris closed, the ring
// turning); the ring again at each angle it stops at. What moves, moves as the art's CSS transitions move it
// (lib/gateMotion.ts), on the game clock's beat. The gate is drawn once the pictures it shows at rest are in (then,
// at a new size, with those it has, scaled, until the new ones come). `onLost`: the card cannot draw it (the page
// then shows the browser's art). `enabled`: drawn by the card at all. `onShown`: told once the card has drawn it
// (until then the page shows the browser's art: the gate never blinks out as the scene's canvas comes in).
import { useContext, useEffect, useLayoutEffect, useRef, type RefObject } from 'react';
import { IRIS, LOCK, RING_EASE, Tween, linear } from '../../lib/gateMotion.ts';
import { GateRenderer, frontBox, type GatePose, type PartName, type Tint } from '../../lib/glGate.ts';
import { CompositorContext } from '../useGlCanvas.ts';
import { gateParts, rasterize, type GateParts, type Part } from './gateRaster.tsx';

/** What the gate shows, as the art's props say it (the targets its parts move to). */
export type GateShown = {
  ring: { angle: number; durationMs: number };
  locking: boolean;
  lit: number;
  lockLit: boolean;
  open: boolean;
  irisClosed: boolean;
  stone: Tint;
  iris: Tint;
  lights: Tint;
};

/** A picture to draw: `base`, one the gate needs to be shown at all. */
type Job = { name: PartName; part: Part; pose: number; motion?: boolean; base?: boolean };

export function useGlGate(
  back: RefObject<HTMLDivElement | null>,
  front: RefObject<HTMLDivElement | null>,
  size: number,
  shown: GateShown,
  onLost: () => void,
  enabled: boolean,
  onShown?: () => void,
) {
  const context = useContext(CompositorContext);
  const compositor = enabled ? context : null;
  const latest = useRef({ shown, onLost, onShown });
  latest.current = { shown, onLost, onShown };
  // The gate's size, and how the renderer is told of a new one (its pictures drawn again at it).
  const sizeRef = useRef(size);
  sizeRef.current = size;
  const resizeTo = useRef<((size: number) => void) | null>(null);
  // The moving parts, as the art's CSS transitions move them (each starts where the art's would: when React sets it).
  const motion = useRef<{ ring: Tween; lockTop: Tween; lockBottom: Tween; nineTop: Tween; nineBottom: Tween; iris: Tween } | null>(null);
  if (!motion.current) {
    const down = (to: number) => new Tween(shown.locking ? to : 0);
    motion.current = { ring: new Tween(shown.ring.angle), lockTop: down(LOCK.top), lockBottom: down(LOCK.bottom), nineTop: down(LOCK.top), nineBottom: down(LOCK.bottom), iris: new Tween(shown.irisClosed ? IRIS.closed : 0) };
  }
  const m = motion.current;
  useLayoutEffect(() => {
    m.ring.set(shown.ring.angle, performance.now(), shown.ring.durationMs, RING_EASE);
  }, [shown.ring.angle, shown.ring.durationMs]);
  useLayoutEffect(() => {
    const now = performance.now();
    m.lockTop.set(shown.locking ? LOCK.top : 0, now, LOCK.ms, linear);
    m.lockBottom.set(shown.locking ? LOCK.bottom : 0, now, LOCK.ms, linear);
    // The lit lock chevron is only in the art while lit: it comes in already where it is to be.
    const ms = shown.lockLit ? LOCK.litMs : 0;
    m.nineTop.set(shown.locking ? LOCK.top : 0, now, ms, linear);
    m.nineBottom.set(shown.locking ? LOCK.bottom : 0, now, ms, linear);
  }, [shown.locking, shown.lockLit]);
  useLayoutEffect(() => {
    m.iris.set(shown.irisClosed ? IRIS.closed : 0, performance.now(), IRIS.ms, IRIS.ease);
  }, [shown.irisClosed]);

  // The layers and the renderer, for as long as the scene's canvas is there.
  useEffect(() => {
    // None while the canvas's context is lost: made again on the new one.
    if (!compositor || compositor.lost || !back.current || !front.current) return;
    const backLayer = compositor.add(back.current, { anchored: true });
    const frontLayer = compositor.add(front.current, { anchored: true });
    const r = GateRenderer.create(backLayer.surface, frontLayer.surface);
    const lost = () => latest.current.onLost();
    if (!r) {
      backLayer.remove();
      frontLayer.remove();
      lost();
      return;
    }
    // Both layers drawn on the front one's beat.
    let failed = false;
    let told = false;
    frontLayer.setDraw((now) => {
      // Its program would not compile (lib/glProgram.ts): the gate goes back to the browser's art.
      if (r.failed) {
        if (!failed) lost();
        failed = true;
        return;
      }
      const s = latest.current.shown;
      const pose: GatePose = {
        open: s.open,
        ring: m.ring.value(now),
        lockTop: m.lockTop.value(now),
        lockBottom: m.lockBottom.value(now),
        nineTop: m.nineTop.value(now),
        nineBottom: m.nineBottom.value(now),
        lit: s.lit,
        lockLit: s.lockLit,
        iris: m.iris.value(now),
        stone: s.stone,
        irisTint: s.iris,
        lights: s.lights,
      };
      if (shownOnce) {
        r.draw(pose);
        // Drawn (laid into the canvas this frame): the browser's art can go.
        if (!told && r.ready) {
          told = true;
          latest.current.onShown?.();
        }
      }
      wants(pose, now);
    });

    // The pictures: drawn one at a time, in turn (the browser draws each on the page's thread).
    let parts: GateParts | null = null;
    let scale = 0;
    let queue: Job[] = [];
    let busy = false;
    let gone = false;
    let ready = false;
    let shownOnce = false;
    let asked = 0;
    const run = async () => {
      if (busy) return;
      busy = true;
      while (queue.length && !gone) {
        const job = queue.shift()!;
        const at = scale;
        try {
          const raster = await rasterize(job.part, job.pose, job.motion ? at * Math.max(1, 2 / (window.devicePixelRatio || 1)) : at);
          if (gone || at !== scale) continue;
          r.add(job.name, raster, job.pose, job.motion);
        } catch (e) {
          // A part the browser could not draw: the gate goes back to the browser's art.
          console.warn('gate picture:', e);
          if (!gone) lost();
          break;
        }
        if (!queue.some((q) => q.base) && !ready) ready = shownOnce = true;
      }
      busy = false;
    };
    const ask = (job: Job) => {
      if (queue.some((q) => q.name === job.name && q.pose === job.pose && !!q.motion === !!job.motion)) return;
      queue.push(job);
      void run();
    };
    // What the gate may come to next, once it shows what it is now: drawn ahead, so it is there when needed.
    const ahead = () => {
      if (!parts) return;
      ask({ name: 'lockTop', part: parts.lockTop, pose: LOCK.top });
      ask({ name: 'lockBottom', part: parts.lockBottom, pose: LOCK.bottom });
      ask({ name: 'nineTop', part: parts.nineTop, pose: LOCK.top });
      ask({ name: 'nineBottom', part: parts.nineBottom, pose: LOCK.bottom });
      ask({ name: 'ring', part: parts.ring, pose: 0, motion: true });
    };
    // On each beat: the ring at rest at an angle it has no picture for, the iris going where it has none.
    const wants = (pose: GatePose, now: number) => {
      if (!parts || !ready) return;
      if (!m.ring.moving(now) && !r.has('ring', pose.ring)) ask({ name: 'ring', part: parts.ring, pose: pose.ring });
      const irisTo = m.iris.target;
      parts.blades.forEach((b, i) => {
        if (!r.has(`blade${i}`, irisTo)) ask({ name: `blade${i}`, part: b, pose: irisTo });
      });
    };
    const resize = (gateSize: number) => {
      const dpr = window.devicePixelRatio || 1;
      const next = (gateSize / 800) * dpr;
      if (next === scale) return;
      const call = ++asked;
      // A fresh task: the art is measured by rendering it (gateParts), never while React renders.
      setTimeout(() => {
        if (gone || call !== asked) return;
        try {
          parts ??= gateParts();
        } catch (e) {
          // The art could not be measured: the gate goes back to the browser's.
          console.warn('gate parts:', e);
          lost();
          return;
        }
        r.setOrigins(parts);
        scale = next;
        r.setSize(scale, dpr, parts.wormhole.boxAt(0), frontBox(parts, IRIS.closed, LOCK.bottom, LOCK.top));
        // What it shows at rest first (the gate is shown once these are there), then what it may come to.
        queue = [];
        ready = false;
        const s = latest.current.shown;
        const base: Job[] = (
          [
          { name: 'bg', part: parts.bg, pose: 0 },
          { name: 'ring', part: parts.ring, pose: m.ring.value(performance.now()) },
          { name: 'frameBelow', part: parts.frameBelow, pose: 0 },
          { name: 'lockTop', part: parts.lockTop, pose: 0 },
          { name: 'lockBottom', part: parts.lockBottom, pose: 0 },
          { name: 'frameAbove', part: parts.frameAbove, pose: 0 },
          ...parts.blades.map((b, i): Job => ({ name: `blade${i}`, part: b, pose: s.irisClosed ? IRIS.closed : 0 })),
          { name: 'wormhole', part: parts.wormhole, pose: 0 },
          ...parts.chevrons.map((c, i): Job => ({ name: `chevron${i}`, part: c, pose: 0 })),
          { name: 'nineTop', part: parts.nineTop, pose: 0 },
          { name: 'nineBottom', part: parts.nineBottom, pose: 0 },
          ] satisfies Job[]
        ).map((j) => ({ ...j, base: true }));
        for (const j of base) ask(j);
        ahead();
      }, 0);
    };
    resizeTo.current = resize;
    resize(sizeRef.current);
    return () => {
      gone = true;
      resizeTo.current = null;
      r.dispose();
      backLayer.remove();
      frontLayer.remove();
    };
  }, [compositor]);

  // A new size (the gate's, or the screen's resolution as the window moves or zooms): the pictures drawn again at it.
  useEffect(() => {
    resizeTo.current?.(size);
  }, [size]);
  useEffect(() => {
    const onResize = () => resizeTo.current?.(sizeRef.current);
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);
  return compositor !== null;
}
