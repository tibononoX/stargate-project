// The camera match (the owner's request, 2026-12-11): a picture of the real thing with a 3D model drawn over it, its camera moved by hand
// until they lie on one another, as the measuring rig then takes it (camera.ts). The pictures are opened from this computer and stay in
// this page (in development the owner's references are listed already: web/references.ts); the cameras are kept in the browser, one a
// picture by its name, and given as a file to whoever measures.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import '../../app.css';
import { HelpTip } from '../../features/HelpTip.tsx';
import { rangeFill } from '../../features/rangeFill.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { inOne, makeJumper } from '../ships/jumper.ts';
import { STRIDE } from '../ships/mesh.ts';
import { SHAPE } from '../ships/shape.ts';
import { dollied, fovOf, looking, orbited, pivotOf, slid, widened, type MatchCamera } from './camera.ts';
import { MatchRenderer, type Look, type Placed } from './glMatch.ts';
import './match.css';

/** Where the cameras are kept in the browser. */
const KEY = 'cameraMatch';
type Kept = MatchCamera & { w: number; h: number; flip?: boolean };
/** A picture, its size once loaded (0 until then). */
type Picture = { name: string; url: string; w: number; h: number };
/** The stage's own zoom, and how far the picture's middle is from the stage's, px. */
type View = { zoom: number; x: number; y: number };

function readKept(): Record<string, Kept> {
  try {
    return (JSON.parse(localStorage.getItem(KEY) ?? '{}') as { cameras?: Record<string, Kept> }).cameras ?? {};
  } catch {
    return {};
  }
}

/** A first camera for a picture so big: the jumper aslant from its front and port side. */
const first = (w: number, h: number): Kept => ({ ...looking([0, SHAPE.tall / 2, 0], 14, 40, -8, 35, w, h), w, h });

/** The file the rig reads: the cameras, and the shape of the model they were fitted on. */
const exported = (cams: Record<string, Kept>) => JSON.stringify({ tool: 'camera match', model: 'jumper', shape: SHAPE, cameras: cams }, null, 1);

/** A number typed or stepped, given back as it changes. */
function NumberBox({ label, value, digits, step, set }: { label: string; value: number; digits: number; step: number; set: (v: number) => void }) {
  const [text, setText] = useState(value.toFixed(digits));
  const [editing, setEditing] = useState(false);
  useEffect(() => {
    if (!editing) setText(value.toFixed(digits));
  }, [value, digits, editing]);
  return (
    <label>
      {label}
      <input
        type="number"
        step={step}
        value={text}
        onFocus={() => setEditing(true)}
        onBlur={() => setEditing(false)}
        onChange={(e) => {
          setText(e.target.value);
          const v = Number(e.target.value);
          if (e.target.value.trim() !== '' && Number.isFinite(v)) set(v);
        }}
      />
    </label>
  );
}

export function CameraMatch() {
  const [pics, setPics] = useState<Picture[]>([]);
  const [current, setCurrent] = useState<string | null>(null);
  const [cams, setCams] = useState<Record<string, Kept>>(readKept);
  const [look, setLook] = useState<Look>({ fill: 0.3, lines: 1, hidden: 0 });
  const [keep, setKeep] = useState(true);
  const [view, setView] = useState<View>({ zoom: 1, x: 0, y: 0 });
  const [size, setSize] = useState({ W: 800, H: 600 });
  const [said, setSaid] = useState('');
  const stage = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const renderer = useRef<MatchRenderer | null>(null);
  const jumper = useMemo(() => inOne(makeJumper()), []);
  const pic = pics.find((p) => p.name === current && p.w > 0) ?? null;
  const cam: Kept | null = pic ? (cams[pic.name] ?? first(pic.w, pic.h)) : null;

  // Where the picture is on the stage: as big as fits, times the stage's own zoom; mirrored if asked.
  const placed: Placed | null = useMemo(() => {
    if (!pic) return null;
    const s = Math.min(size.W / pic.w, size.H / pic.h) * 0.96 * view.zoom;
    const ox = (size.W - pic.w * s) / 2 + view.x;
    const oy = (size.H - pic.h * s) / 2 + view.y;
    return cam?.flip ? { W: size.W, H: size.H, ox: ox + pic.w * s, oy, sx: -s, sy: s, dpr: window.devicePixelRatio || 1 } : { W: size.W, H: size.H, ox, oy, sx: s, sy: s, dpr: window.devicePixelRatio || 1 };
  }, [pic, size, view, cam?.flip]);

  const setCam = useCallback(
    (next: (c: Kept) => MatchCamera & Partial<Kept>) => {
      if (!pic) return;
      setCams((all) => {
        const was = all[pic.name] ?? first(pic.w, pic.h);
        return { ...all, [pic.name]: { ...was, ...next(was), w: pic.w, h: pic.h } };
      });
    },
    [pic],
  );
  const setCamNow = useRef(setCam);
  setCamNow.current = setCam;
  useEffect(() => {
    try {
      localStorage.setItem(KEY, JSON.stringify({ cameras: cams }));
    } catch {
      // (Full or forbidden: kept in the page only.)
    }
  }, [cams]);

  // Drawn on the next beat of the clock after anything changed, then left alone.
  const latest = useRef({ cam, placed, look });
  latest.current = { cam, placed, look };
  const dirty = useRef(false);
  const stopBeat = useRef<(() => void) | null>(null);
  const paint = useCallback(() => {
    dirty.current = true;
    if (stopBeat.current) return;
    stopBeat.current = onBeat(() => {
      const r = renderer.current;
      const { cam: c, placed: p, look: l } = latest.current;
      if (!dirty.current || !r || !c || !p || r.failed) {
        stopBeat.current?.();
        stopBeat.current = null;
        return;
      }
      if (r.draw(c, p, l)) dirty.current = false;
    }, 'camera match');
  }, []);
  useEffect(() => {
    const c = canvas.current;
    if (!c) return;
    const r = MatchRenderer.create(c, jumper, STRIDE);
    renderer.current = r;
    paint();
    return () => {
      r?.dispose();
      renderer.current = null;
    };
  }, [jumper, paint]);
  useEffect(() => paint(), [cam, placed, look, paint]);
  useEffect(
    () => () => {
      stopBeat.current?.();
      stopBeat.current = null;
    },
    [],
  );

  useEffect(() => {
    const el = stage.current;
    if (!el) return;
    const fit = () => setSize({ W: el.clientWidth, H: el.clientHeight });
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    fit();
    // The wheel: nearer and further; with Ctrl, the stage's own zoom round the pointer.
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      if (e.ctrlKey) {
        const box = el.getBoundingClientRect();
        const [px, py] = [e.clientX - box.left - box.width / 2, e.clientY - box.top - box.height / 2];
        setView((v) => {
          const zoom = Math.max(1, Math.min(16, v.zoom * Math.exp(-e.deltaY * 0.0015)));
          const k = zoom / v.zoom;
          return zoom === 1 ? { zoom, x: 0, y: 0 } : { zoom, x: px * (1 - k) + k * v.x, y: py * (1 - k) + k * v.y };
        });
      } else setCamNow.current((c) => dollied(c, Math.exp(e.deltaY * (e.shiftKey ? 0.0002 : 0.001))));
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => {
      ro.disconnect();
      el.removeEventListener('wheel', wheel);
    };
  }, []);

  const load = (files: FileList | null) => {
    for (const file of Array.from(files ?? [])) {
      if (!file.type.startsWith('image/')) continue;
      const url = URL.createObjectURL(file);
      const img = new Image();
      img.onload = () => {
        setPics((all) => {
          const old = all.find((p) => p.name === file.name);
          if (old) URL.revokeObjectURL(old.url);
          return [...all.filter((p) => p.name !== file.name), { name: file.name, url, w: img.naturalWidth, h: img.naturalHeight }];
        });
        setCurrent((c) => c ?? file.name);
      };
      img.src = url;
    }
  };

  // In development, the owner's reference pictures (web/references.ts), each loaded when it is picked.
  useEffect(() => {
    if (!import.meta.env.DEV) return;
    let gone = false;
    fetch('/__references/')
      .then((r) => (r.ok ? (r.json() as Promise<unknown>) : []))
      .then((names) => {
        if (gone || !Array.isArray(names)) return;
        const listed = names.filter((n): n is string => typeof n === 'string');
        setPics((all) => [...listed.filter((n) => !all.some((p) => p.name === n)).map((n) => ({ name: n, url: `/__references/${n.split('/').map(encodeURIComponent).join('/')}`, w: 0, h: 0 })), ...all]);
        setCurrent((c) => c ?? listed[0] ?? null);
      })
      .catch(() => {});
    return () => {
      gone = true;
    };
  }, []);
  const wanted = pics.find((p) => p.name === current);
  useEffect(() => {
    if (!wanted || wanted.w > 0) return;
    const img = new Image();
    img.onload = () => setPics((all) => all.map((p) => (p.name === wanted.name ? { ...p, w: img.naturalWidth, h: img.naturalHeight } : p)));
    img.src = wanted.url;
  }, [wanted]);

  const drag = useRef<{ x: number; y: number; how: 'turn' | 'slide' | 'view' } | null>(null);
  const down = (e: React.PointerEvent<HTMLDivElement>) => {
    e.currentTarget.focus();
    e.currentTarget.setPointerCapture(e.pointerId);
    drag.current = { x: e.clientX, y: e.clientY, how: e.button === 1 ? 'view' : e.button === 2 || e.shiftKey ? 'slide' : 'turn' };
    e.preventDefault();
  };
  const move = (e: React.PointerEvent<HTMLDivElement>) => {
    const d = drag.current;
    if (!d || !placed) return;
    const [dx, dy] = [e.clientX - d.x, e.clientY - d.y];
    [d.x, d.y] = [e.clientX, e.clientY];
    if (d.how === 'view') setView((v) => ({ ...v, x: v.x + dx, y: v.y + dy }));
    else if (d.how === 'slide') setCam((c) => slid(c, dx / placed.sx, dy / placed.sy));
    else {
      const k = e.ctrlKey ? 0.04 : 0.25;
      setCam((c) => orbited(c, -dx * k * Math.sign(placed.sx), -dy * k));
    }
  };
  const lift = () => {
    drag.current = null;
  };
  const keys = (e: React.KeyboardEvent) => {
    if (!pic) return;
    const k = e.shiftKey ? 4 : 1;
    const turn = (yaw: number, pitch: number) => (e.ctrlKey ? setCam((c) => slid(c, yaw * 4, -pitch * 4)) : setCam((c) => orbited(c, yaw, pitch)));
    const steps: Record<string, () => void> = {
      ArrowLeft: () => turn(-0.25 * k, 0),
      ArrowRight: () => turn(0.25 * k, 0),
      ArrowUp: () => turn(0, 0.25 * k),
      ArrowDown: () => turn(0, -0.25 * k),
      '+': () => setCam((c) => dollied(c, 0.995 ** k)),
      '=': () => setCam((c) => dollied(c, 0.995 ** k)),
      '-': () => setCam((c) => dollied(c, 1.005 ** k)),
      '[': () => setCam((c) => widened(c, pic.h, fovOf(c, pic.h) - 0.1 * k, keep)),
      ']': () => setCam((c) => widened(c, pic.h, fovOf(c, pic.h) + 0.1 * k, keep)),
      q: () => setCam((c) => ({ ...c, roll: c.roll - 0.1 * k })),
      e: () => setCam((c) => ({ ...c, roll: c.roll + 0.1 * k })),
    };
    const step = steps[e.key.length === 1 ? e.key.toLowerCase() : e.key] ?? steps[e.key];
    if (step) {
      step();
      e.preventDefault();
    }
  };

  const slider = (label: string, value: number, [min, max, step]: readonly [number, number, number], set: (v: number) => void) => (
    <label>
      {label}
      <input type="range" className="ui-range" min={min} max={max} step={step} value={value} style={rangeFill(value, min, max)} onChange={(e) => set(Number(e.target.value))} />
    </label>
  );
  const box = (label: string, value: boolean, set: (v: boolean) => void) => (
    <label>
      <input type="checkbox" checked={value} onChange={(e) => set(e.target.checked)} /> {label}
    </label>
  );
  const kept = Object.keys(cams);
  const elsewhere = kept.filter((n) => !pics.some((p) => p.name === n));
  const pivot = cam ? pivotOf(cam) : null;
  const download = () => {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([exported(cams)], { type: 'application/json' }));
    a.download = 'camera-match.json';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 5000);
    setSaid(`${kept.length} camera${kept.length === 1 ? '' : 's'} saved as a file.`);
  };
  const loadKept = (files: FileList | null) => {
    const file = files?.[0];
    if (!file) return;
    void file.text().then((text) => {
      try {
        const read = (JSON.parse(text) as { cameras?: Record<string, Kept> }).cameras ?? {};
        setCams((all) => ({ ...all, ...read }));
        setSaid(`${Object.keys(read).length} cameras read.`);
      } catch {
        setSaid('That file holds no cameras.');
      }
    });
  };

  return (
    <div className="match">
      <div
        className="match-stage"
        ref={stage}
        tabIndex={0}
        role="application"
        aria-label="The picture with the model over it: drag to turn round it, the arrows to turn by a little"
        data-empty={pic ? undefined : ''}
        onKeyDown={keys}
        onPointerDown={down}
        onPointerMove={move}
        onPointerUp={lift}
        onPointerCancel={lift}
        onMouseDown={(e) => e.button === 1 && e.preventDefault()}
        onContextMenu={(e) => e.preventDefault()}
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          e.preventDefault();
          load(e.dataTransfer.files);
        }}
      >
        {pic && placed && (
          <img
            src={pic.url}
            alt={pic.name}
            draggable={false}
            style={{ left: cam?.flip ? placed.ox - pic.w * Math.abs(placed.sx) : placed.ox, top: placed.oy, width: pic.w * Math.abs(placed.sx), height: pic.h * placed.sy, transform: cam?.flip ? 'scaleX(-1)' : undefined }}
          />
        )}
        <canvas ref={canvas} />
      </div>
      <form className="match-panel" onSubmit={(e) => e.preventDefault()}>
        <h1>
          Camera match{' '}
          <HelpTip label="How to fit it">
            Pick a picture of the real jumper (or open some), then move the camera until the model lies on it: drag to turn round it, right-drag or Shift-drag to slide it,
            the wheel to come nearer (Shift: finer). Ctrl-drag turns finer. Ctrl and the wheel zoom on the picture, the middle button moves it. The arrows turn by a
            quarter of a degree (Shift: one), Ctrl and the arrows slide by a few pixels, + and - come nearer and go back, [ and ] see narrower or wider, Q and E turn the
            picture. Its outline is yellow, its folds pink. Each picture keeps its camera in this browser, by its file's name; save them as a file to give them on.
          </HelpTip>
        </h1>
        <fieldset>
          <legend>Pictures</legend>
          <div className="match-pictures">
            {pics.map((p) => (
              <button key={p.name} type="button" aria-pressed={p.name === current} data-kept={cams[p.name] ? '' : undefined} onClick={() => setCurrent(p.name)}>
                {p.name}
              </button>
            ))}
          </div>
          <label className="match-file">
            Open pictures…
            <input type="file" accept="image/*" multiple onChange={(e) => load(e.target.files)} />
          </label>
          {elsewhere.length > 0 && <p className="match-facts">Cameras kept for pictures not open: {elsewhere.join(', ')}.</p>}
        </fieldset>
        {pic && cam && (
          <fieldset>
            <legend>The camera</legend>
            <div className="match-numbers">
              <NumberBox label="Round (°)" value={cam.yaw} digits={2} step={0.25} set={(v) => setCam((c) => orbited(c, v - c.yaw, 0))} />
              <NumberBox label="Up (°)" value={cam.pitch} digits={2} step={0.25} set={(v) => setCam((c) => orbited(c, 0, v - c.pitch))} />
              <NumberBox label="Picture turned (°)" value={cam.roll} digits={2} step={0.1} set={(v) => setCam((c) => ({ ...c, roll: v }))} />
              <NumberBox label="Distance (m)" value={cam.dist} digits={2} step={0.05} set={(v) => v > 0 && setCam((c) => dollied(c, v / c.dist))} />
              <NumberBox label="Field of view (°)" value={fovOf(cam, pic.h)} digits={2} step={0.1} set={(v) => setCam((c) => widened(c, pic.h, v, keep))} />
            </div>
            {box('Keep its size when widening', keep, setKeep)}
            {slider(`Lens centre across: ${Math.round(cam.cx - pic.w / 2)} px`, cam.cx - pic.w / 2, [-pic.w / 2, pic.w / 2, 1], (v) => setCam((c) => ({ ...c, cx: pic.w / 2 + v })))}
            {slider(`Lens centre up: ${Math.round(pic.h / 2 - cam.cy)} px`, pic.h / 2 - cam.cy, [-pic.h / 2, pic.h / 2, 1], (v) => setCam((c) => ({ ...c, cy: pic.h / 2 - v })))}
            {box('The picture mirrored', !!cam.flip, (v) => setCam((c) => ({ ...c, flip: v })))}
            <div className="match-buttons">
              <button type="button" onClick={() => setCams(({ [pic.name]: _gone, ...rest }) => rest)}>
                Start again
              </button>
              <button type="button" onClick={() => setView({ zoom: 1, x: 0, y: 0 })}>
                The whole picture
              </button>
            </div>
            <p className="match-facts">
              Eye at {cam.e.map((v) => v.toFixed(2)).join(', ')} m, turning round {pivot!.map((v) => v.toFixed(2)).join(', ')} m; focal length {cam.f.toFixed(0)} px; {pic.w}×{pic.h} px.
            </p>
          </fieldset>
        )}
        <fieldset>
          <legend>Drawn</legend>
          {slider(`The model: ${Math.round(look.fill * 100)}%`, look.fill, [0, 1, 0.05], (v) => setLook({ ...look, fill: v }))}
          {slider(`Its edges: ${Math.round(look.lines * 100)}%`, look.lines, [0, 1, 0.05], (v) => setLook({ ...look, lines: v }))}
          {slider(`Edges behind it: ${Math.round(look.hidden * 100)}%`, look.hidden, [0, 1, 0.05], (v) => setLook({ ...look, hidden: v }))}
        </fieldset>
        <fieldset>
          <legend>
            Kept: {kept.length} camera{kept.length === 1 ? '' : 's'}
          </legend>
          <div className="match-buttons">
            <button
              type="button"
              onClick={() =>
                void navigator.clipboard.writeText(exported(cams)).then(
                  () => setSaid(`${kept.length} camera${kept.length === 1 ? '' : 's'} copied.`),
                  () => setSaid('The clipboard refused.'),
                )
              }
            >
              Copy them all
            </button>
            <button type="button" onClick={download}>
              Save as a file
            </button>
            <label className="match-file">
              Read a file…
              <input type="file" accept="application/json,.json" onChange={(e) => loadKept(e.target.files)} />
            </label>
          </div>
          {said && <p className="match-facts">{said}</p>}
        </fieldset>
      </form>
    </div>
  );
}
