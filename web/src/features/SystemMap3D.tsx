// The star system map in 3D (lib/systemMap3d.ts is its model): in the star system map mode, in place of the planet
// view (the viewer's stage, the editor's preview). Drag to turn it, the wheel (or + and −) to come nearer, a planet
// clicked to follow it and read what it is, the empty sky clicked (or "Back to the star") to come back. The planets
// go round their stars, the moons round their planets, a pulsar's beams sweep: drawn on a canvas on the frame
// clock's beat (lib/frameClock.ts), so at the player's frame rate limit, and not at all once it is gone.
import { averageColor, BIOME_LABELS, biomeColors, starSystem, survival, SURVIVAL_MESSAGES, type Environment, type StarSystem } from '@stargate/shared';
import { useEffect, useMemo, useRef, useState } from 'react';
import { onBeat } from '../lib/frameClock.ts';
import { orbitTime } from '../lib/planetDetails.ts';
import { bodyAt, bodyUnder, cameraFrame, DEFAULT_CAMERA, orbitPoint, project, projectDirection, systemScene, turned, zoomed, type Camera, type Projected, type V3 } from '../lib/systemMap3d.ts';

const KIND: Record<string, string> = { rocky: 'A rocky world', dwarf: 'A dwarf planet', 'gas giant': 'A gas giant', 'ice giant': 'An ice giant' };
const ORANGE = 'rgb(238, 127, 79)';
/** How far the camera stands from the star, in the system's outermost orbits. */
const HOME = 1.75;

/** `rgb(r, g, b)` lightened (k > 0) or darkened (k < 0). */
function shade(color: string, k: number): string {
  const [r, g, b] = (color.match(/[\d.]+/g) ?? ['0', '0', '0']).map(Number) as [number, number, number];
  const f = (v: number) => Math.round(k >= 0 ? v + (255 - v) * k : v * (1 + k));
  return `rgb(${f(r)}, ${f(g)}, ${f(b)})`;
}

/** `system`: a system given whole (Earth's, shared solar.ts), else the environment's. */
export function SystemMap3D({ environment, seed, system: given }: { environment: Environment; seed: number; system?: StarSystem }) {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const model = useMemo(() => {
    const system = given ?? starSystem(environment, seed);
    const { r, g, b } = averageColor(biomeColors(environment, seed).front);
    return { system, scene: systemScene(system, seed, `rgb(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)})`) };
  }, [environment, seed, given]);
  const { system, scene } = model;
  const [selected, setSelected] = useState(-1);
  const [hover, setHover] = useState<{ i: number; x: number; y: number } | null>(null);
  const [moving, setMoving] = useState(true);
  const live = useRef({
    t: 0,
    last: -1,
    cam: { ...DEFAULT_CAMERA, distance: scene.extent * HOME } as Camera,
    want: scene.extent * HOME,
    points: [] as (Projected & { r: number })[],
    drag: null as null | { x: number; y: number; moved: boolean },
    selected: -1,
    moving: true,
    size: { w: 1, h: 1, dpr: 1 },
  });
  live.current.selected = selected;
  live.current.moving = moving;

  // A new system: the camera back on its star.
  useEffect(() => {
    const l = live.current;
    l.cam = { ...DEFAULT_CAMERA, distance: scene.extent * HOME };
    l.want = l.cam.distance;
    setSelected(-1);
  }, [scene]);

  // The canvas as big as its box, at the screen's resolution (twice at most).
  useEffect(() => {
    const el = box.current;
    const c = canvas.current;
    if (!el || !c) return;
    const fit = () => {
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      const w = Math.max(1, el.clientWidth);
      const h = Math.max(1, el.clientHeight);
      live.current.size = { w, h, dpr };
      c.width = Math.round(w * dpr);
      c.height = Math.round(h * dpr);
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // The wheel zooms (a listener of its own: the page must not scroll under it).
  useEffect(() => {
    const c = canvas.current;
    if (!c) return;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      const l = live.current;
      l.want = zoomed({ ...l.cam, distance: l.want }, e.deltaY, 1.2, scene.extent * 6).distance;
    };
    c.addEventListener('wheel', wheel, { passive: false });
    return () => c.removeEventListener('wheel', wheel);
  }, [scene]);

  // Drawn on the beat.
  useEffect(() => {
    const draw = (now: number) => {
      const c = canvas.current;
      const ctx = c?.getContext('2d');
      if (!c || !ctx) return;
      const l = live.current;
      if (l.last >= 0 && l.moving) l.t += Math.min(0.25, (now - l.last) / 1000);
      l.last = now;
      // The camera eases towards what it follows, and to the distance asked for.
      const followed = l.selected >= 0 ? scene.bodies[l.selected] : undefined;
      const goal: V3 = followed ? bodyAt(followed, l.t) : [0, 0, 0];
      const ease = 0.12;
      l.cam = {
        ...l.cam,
        target: [l.cam.target[0] + (goal[0] - l.cam.target[0]) * ease, l.cam.target[1] + (goal[1] - l.cam.target[1]) * ease, l.cam.target[2] + (goal[2] - l.cam.target[2]) * ease],
        distance: l.cam.distance + (l.want - l.cam.distance) * ease,
      };
      const { w, h, dpr } = l.size;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);
      const cam = l.cam;
      const frame = cameraFrame(cam);
      // The far stars.
      for (const s of scene.sky) {
        const p = projectDirection(s.dir, cam, w, h, frame);
        if (!p) continue;
        ctx.globalAlpha = s.alpha;
        ctx.fillStyle = 'white';
        ctx.fillRect(p.x, p.y, s.size, s.size);
      }
      ctx.globalAlpha = 1;
      // The orbits.
      for (const b of scene.bodies) {
        ctx.beginPath();
        let first = true;
        for (let k = 0; k <= 128; k++) {
          const p = project(orbitPoint(b.orbit, b.tilt, b.node, (k / 128) * 2 * Math.PI), cam, w, h, frame);
          if (!p) {
            first = true;
            continue;
          }
          if (first) ctx.moveTo(p.x, p.y);
          else ctx.lineTo(p.x, p.y);
          first = false;
        }
        ctx.strokeStyle = b.gate ? 'rgba(238, 127, 79, 0.7)' : 'rgba(255, 255, 255, 0.16)';
        ctx.lineWidth = b.gate ? 1.5 : 1;
        ctx.stroke();
      }
      // Everything with a place, far first.
      type Item = { depth: number; paint: () => void };
      const items: Item[] = [];
      const starAt = scene.stars.map((s) => project(s.pos, cam, w, h, frame));
      const starScreen = starAt[0] ?? { x: w / 2, y: h / 2, depth: 1, scale: 1 };
      const drawStar = (s: (typeof scene.stars)[number], p: Projected) => {
        const r = Math.max(1.5, s.r * p.scale);
        if (s.kind === 'black hole') {
          // Its disc in its plane, the hole dark in it, a thin bright ring round the hole.
          const disc = (inner: number, outer: number, front: boolean) => {
            for (let k = 0; k < 48; k++) {
              const a0 = (k / 48) * 2 * Math.PI;
              const a1 = ((k + 1) / 48) * 2 * Math.PI;
              const pts = [orbitPoint(s.r * inner, 0, 0, a0), orbitPoint(s.r * outer, 0, 0, a0), orbitPoint(s.r * outer, 0, 0, a1), orbitPoint(s.r * inner, 0, 0, a1)].map((q) => project([q[0] + s.pos[0], q[1], q[2] + s.pos[2]], cam, w, h, frame));
              if (pts.some((q) => !q)) continue;
              const near = pts[0]!.depth < p.depth;
              if (near !== front) continue;
              ctx.beginPath();
              pts.forEach((q, i) => (i ? ctx.lineTo(q!.x, q!.y) : ctx.moveTo(q!.x, q!.y)));
              ctx.closePath();
              ctx.fillStyle = `rgba(255, ${150 + Math.round(60 * Math.sin(k))}, 80, 0.85)`;
              ctx.fill();
            }
          };
          if (s.disc) disc(1.6, 4, false);
          ctx.beginPath();
          ctx.arc(p.x, p.y, r * 1.25, 0, 2 * Math.PI);
          ctx.strokeStyle = 'rgba(255, 225, 190, 0.8)';
          ctx.lineWidth = 1;
          ctx.stroke();
          ctx.beginPath();
          ctx.arc(p.x, p.y, r, 0, 2 * Math.PI);
          ctx.fillStyle = 'black';
          ctx.fill();
          if (s.disc) disc(1.6, 4, true);
          return;
        }
        const glow = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, r * 4 + 8);
        glow.addColorStop(0, s.color.replace('rgb', 'rgba').replace(')', ', 0.6)'));
        glow.addColorStop(1, s.color.replace('rgb', 'rgba').replace(')', ', 0)'));
        ctx.fillStyle = glow;
        ctx.beginPath();
        ctx.arc(p.x, p.y, r * 4 + 8, 0, 2 * Math.PI);
        ctx.fill();
        if (s.kind === 'pulsar' || s.kind === 'magnetar') {
          // Its beams sweep round (slowed: a real one turns in a blink).
          const a = (l.t * 2 * Math.PI) / Math.min(8, Math.max(1.5, s.spin * 20));
          const axis: V3 = [Math.cos(a) * 0.5, 0.85, Math.sin(a) * 0.5];
          for (const sign of [1, -1]) {
            const end = project([s.pos[0] + sign * axis[0] * 3, s.pos[1] + sign * axis[1] * 3, s.pos[2] + sign * axis[2] * 3], cam, w, h, frame);
            if (!end) continue;
            const beam = ctx.createLinearGradient(p.x, p.y, end.x, end.y);
            beam.addColorStop(0, 'rgba(190, 220, 255, 0.8)');
            beam.addColorStop(1, 'rgba(190, 220, 255, 0)');
            ctx.strokeStyle = beam;
            ctx.lineWidth = 3;
            ctx.beginPath();
            ctx.moveTo(p.x, p.y);
            ctx.lineTo(end.x, end.y);
            ctx.stroke();
          }
        }
        ctx.beginPath();
        ctx.arc(p.x, p.y, r, 0, 2 * Math.PI);
        ctx.fillStyle = shade(s.color, 0.35);
        ctx.fill();
      };
      scene.stars.forEach((s, i) => {
        const p = starAt[i];
        if (p) items.push({ depth: p.depth, paint: () => drawStar(s, p) });
      });
      if (scene.companion) {
        const p = project(scene.companion.pos, cam, w, h, frame);
        if (p) items.push({ depth: p.depth, paint: () => drawStar(scene.companion!, p) });
      }
      const points: (Projected & { r: number })[] = [];
      scene.bodies.forEach((b, i) => {
        const pos = bodyAt(b, l.t);
        const p = project(pos, cam, w, h, frame);
        if (!p) {
          points.push({ x: -1e6, y: -1e6, depth: Infinity, scale: 0, r: 0 });
          return;
        }
        const r = Math.max(3, b.r * p.scale);
        points.push({ ...p, r });
        items.push({
          depth: p.depth,
          paint: () => {
            const ring = (front: boolean) => {
              if (!b.ring) return;
              for (const [radius, alpha] of [[b.ring.inner, 0.5], [(b.ring.inner + b.ring.outer) / 2, 1], [b.ring.outer, 0.6]] as const) {
                ctx.beginPath();
                let drawing = false;
                for (let k = 0; k <= 64; k++) {
                  const q = orbitPoint(radius, b.tilt + 0.35, b.node, (k / 64) * 2 * Math.PI);
                  const s = project([pos[0] + q[0], pos[1] + q[1], pos[2] + q[2]], cam, w, h, frame);
                  if (!s || s.depth < p.depth !== front) {
                    drawing = false;
                    continue;
                  }
                  if (drawing) ctx.lineTo(s.x, s.y);
                  else ctx.moveTo(s.x, s.y);
                  drawing = true;
                }
                ctx.strokeStyle = b.ring.color;
                ctx.globalAlpha = alpha;
                ctx.lineWidth = Math.max(1, (b.ring.outer - b.ring.inner) * p.scale * 0.45);
                ctx.stroke();
                ctx.globalAlpha = 1;
              }
            };
            ring(false);
            // Lit from its star: the bright side towards it.
            const dx = starScreen.x - p.x;
            const dy = starScreen.y - p.y;
            const d = Math.hypot(dx, dy) || 1;
            const lightX = p.x + (dx / d) * r * 0.5;
            const lightY = p.y + (dy / d) * r * 0.5;
            const body = ctx.createRadialGradient(lightX, lightY, r * 0.1, p.x, p.y, r * 1.15);
            body.addColorStop(0, shade(b.color, 0.25));
            body.addColorStop(0.55, b.color);
            body.addColorStop(1, 'rgb(10, 10, 14)');
            ctx.beginPath();
            ctx.arc(p.x, p.y, r, 0, 2 * Math.PI);
            ctx.fillStyle = body;
            ctx.fill();
            ring(true);
            for (const m of b.moons) {
              const q = orbitPoint(m.orbit, b.tilt, b.node, m.phase + (2 * Math.PI * l.t) / m.period);
              const s = project([pos[0] + q[0], pos[1] + q[1], pos[2] + q[2]], cam, w, h, frame);
              if (!s) continue;
              ctx.beginPath();
              ctx.arc(s.x, s.y, Math.max(1, m.r * s.scale), 0, 2 * Math.PI);
              ctx.fillStyle = 'rgb(205, 205, 210)';
              ctx.fill();
            }
            if (b.gate) {
              // A ring like the gate's over the world that holds it, its nine chevrons lit.
              const gy = p.y - r - 14;
              ctx.beginPath();
              ctx.arc(p.x, gy, 7, 0, 2 * Math.PI);
              ctx.strokeStyle = ORANGE;
              ctx.lineWidth = 2;
              ctx.stroke();
              ctx.fillStyle = 'rgb(255, 190, 140)';
              for (let k = 0; k < 9; k++) {
                const a = ((k * 40 - 90) * Math.PI) / 180;
                ctx.fillRect(p.x + 7 * Math.cos(a) - 1, gy + 7 * Math.sin(a) - 1, 2, 2);
              }
            }
            if (i === l.selected) {
              ctx.beginPath();
              ctx.arc(p.x, p.y, r + 5, 0, 2 * Math.PI);
              ctx.strokeStyle = 'rgba(255, 255, 255, 0.7)';
              ctx.setLineDash([3, 3]);
              ctx.stroke();
              ctx.setLineDash([]);
            }
          },
        });
      });
      items.sort((a, b) => b.depth - a.depth);
      for (const item of items) item.paint();
      l.points = points;
    };
    return onBeat(draw, 'system map');
  }, [scene]);

  const point = (e: React.PointerEvent) => {
    const rect = canvas.current!.getBoundingClientRect();
    return { x: e.clientX - rect.left, y: e.clientY - rect.top };
  };
  const zoomBy = (delta: number) => {
    const l = live.current;
    l.want = zoomed({ ...l.cam, distance: l.want }, delta, 1.2, scene.extent * 6).distance;
  };
  const focus = (i: number) => {
    setSelected(i);
    const l = live.current;
    l.want = i >= 0 ? Math.max(1.5, scene.bodies[i]!.r * 14) : scene.extent * HOME;
  };
  const chosen = selected >= 0 ? scene.bodies[selected] : undefined;
  const people = survival(environment, system.planet.gravity);

  return (
    <div className="system-3d" ref={box}>
      <canvas
        ref={canvas}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          live.current.drag = { ...point(e), moved: false };
        }}
        onPointerMove={(e) => {
          const p = point(e);
          const l = live.current;
          if (l.drag) {
            const dx = p.x - l.drag.x;
            const dy = p.y - l.drag.y;
            if (Math.abs(dx) + Math.abs(dy) > 2) l.drag.moved = true;
            l.cam = turned(l.cam, dx, dy);
            l.drag = { ...p, moved: l.drag.moved };
            return;
          }
          const i = bodyUnder(l.points, p.x, p.y, 12);
          setHover((old) => (i < 0 ? null : old && old.i === i ? old : { i, ...p }));
        }}
        onPointerUp={(e) => {
          const l = live.current;
          const drag = l.drag;
          l.drag = null;
          if (drag && !drag.moved) {
            const p = point(e);
            focus(bodyUnder(l.points, p.x, p.y, 12));
          }
        }}
        onPointerLeave={() => setHover(null)}
        aria-label="The star system in 3D: drag to turn it, the wheel to zoom, click a planet to follow it"
      />
      <div className="system-3d-controls">
        <button type="button" onClick={() => setMoving((m) => !m)} title={moving ? 'Stop the orbits' : 'Set them going'}>
          {moving ? 'Pause' : 'Play'}
        </button>
        <button type="button" onClick={() => zoomBy(-400)} aria-label="Nearer">
          +
        </button>
        <button type="button" onClick={() => zoomBy(400)} aria-label="Farther">
          −
        </button>
        <button
          type="button"
          onClick={() => {
            live.current.cam = { ...live.current.cam, yaw: DEFAULT_CAMERA.yaw, pitch: DEFAULT_CAMERA.pitch };
            focus(-1);
          }}
        >
          Back to the star
        </button>
      </div>
      {hover && hover.i !== selected && scene.bodies[hover.i] && (
        <div className="system-3d-tip" style={{ left: hover.x + 12, top: hover.y + 12 }}>
          {scene.bodies[hover.i]!.name ?? (scene.bodies[hover.i]!.gate ? "The gate's world" : KIND[scene.bodies[hover.i]!.kind])}
        </div>
      )}
      <div className="system-3d-card">
        {chosen ? (
          <>
            <strong>{chosen.name ? `${chosen.name}${chosen.gate ? ", the gate's world" : ''}` : chosen.gate ? (system.giant ? `The gate's world, a moon of ${KIND[chosen.kind]!.toLowerCase()}` : `The gate's world: ${BIOME_LABELS[environment.biome].toLowerCase()}`) : KIND[chosen.kind]}</strong>
            <span>
              {chosen.distance < 0.1 ? chosen.distance.toFixed(3) : chosen.distance.toFixed(2)} AU from {system.layout === 'close pair' || system.layout === 'triple' ? 'its stars' : 'its star'}, {orbitTime(chosen.days)} round
            </span>
            <span>
              × {chosen.radius.toFixed(2)} Earth&apos;s size{chosen.moonCount ? `, ${chosen.moonCount} moon${chosen.moonCount > 1 ? 's' : ''}` : ''}
            </span>
            {chosen.gate && <span>{people.length ? `People need a suit: ${people.map((p) => SURVIVAL_MESSAGES[p]).join(', ')}` : 'People can live here unprotected'}</span>}
          </>
        ) : (
          <>
            <strong>{scene.stars.map((s) => s.name[0]!.toUpperCase() + s.name.slice(1)).join(' and ')}</strong>
            <span>
              {system.planets.length} planets{scene.companion ? `; ${scene.companion.name} ${scene.companion.distance < 1 ? scene.companion.distance.toFixed(2) : Math.round(scene.companion.distance)} AU off` : ''}
            </span>
            <span className="hint">Drag to turn, wheel to zoom, click a planet to follow it.</span>
          </>
        )}
      </div>
    </div>
  );
}
