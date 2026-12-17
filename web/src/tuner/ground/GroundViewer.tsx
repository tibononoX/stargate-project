// The ground's textures as Play in 3D paints them (tuner/camera/groundPaint.ts; docs/land-up-close-plan/10, phase 2): each material's two variants
// as painted (their brightness, height or relief lit), or one laid on the ground as the land's shader lays it, at its three sizes, in a cover's
// colour, from a few metres to a few hundred across. The same painting and the same reading as the game's: what is seen here is what it draws.
// Keeps nothing in the browser.
import { useEffect, useRef, useState } from 'react';
import { requestProgram } from '../../lib/glProgram.ts';
import { HelpTip } from '../../features/HelpTip.tsx';
import '../../app.css';
import { GROUND_GLSL, GroundPaint, MATERIALS, REPEATS, VARIANTS } from '../camera/groundPaint.ts';

/** The world Play in 3D shows first (camera/planet.ts DEFAULT_SEED), or the one asked for (?seed=). */
const FIRST_SEED = (() => {
  const asked = new URLSearchParams(location.search).get('seed');
  const n = asked === null ? NaN : Number(asked);
  return Number.isInteger(n) && n >= 0 ? n : 3000;
})();
/** Colours to lay a material in: tones of the covers as the game has them (a meadow's, an earth's...), to judge a texture in. */
const TINTS = {
  meadow: [0.36, 0.5, 0.2],
  'dry grass': [0.62, 0.55, 0.3],
  earth: [0.42, 0.32, 0.22],
  'woods floor': [0.33, 0.26, 0.17],
  rock: [0.5, 0.48, 0.45],
  snow: [0.93, 0.95, 0.97],
  sand: [0.82, 0.7, 0.48],
} as const satisfies Record<string, readonly [number, number, number]>;
type Tint = keyof typeof TINTS;
const CHANNELS = ['lit', 'brightness', 'height'] as const;
/** The painted layers' grid: two materials a row, each its variants side by side. */
const COLUMNS = 2 * VARIANTS;
const ROWS = Math.ceil((MATERIALS.length * VARIANTS) / COLUMNS);
type Channel = (typeof CHANNELS)[number];

const VS = `#version 300 es
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
precision highp int;
${GROUND_GLSL}
uniform vec2 u_size;
uniform int u_laid;
uniform int u_channel;
uniform int u_material;
uniform float u_tiles;
uniform float u_width;
uniform vec3 u_tint;
uniform vec3 u_sun;
out vec4 o;
float litBy(vec3 n) { return 0.45 + 0.75 * max(dot(n, u_sun), 0.0); }
void main() {
  vec2 at = gl_FragCoord.xy;
  if (u_laid == 1) {
    // As the land lays it, seen from straight above, u_width m across.
    float px = u_width / u_size.x;
    vec3 p = vec3((at.x - 0.5 * u_size.x) * px, 0.0, (at.y - 0.5 * u_size.y) * px);
    vec4 g = groundOf(ivec2(u_material, 0), vec2(1.0, 0.0), 0.0, p, vec3(px, 0.0, 0.0), vec3(0.0, 0.0, px), vec3(1.0, 0.0, 0.0), px);
    vec3 n = normalize(vec3(0.0, 1.0, 0.0) - g.yzw);
    o = vec4(u_tint * g.x * litBy(n), 1.0);
    return;
  }
  // Painted: COLUMNS tiles a row, each a layer in order (a material's variants side by side), each u_tiles repeats a side, a line between.
  vec2 cell = u_size / vec2(${COLUMNS}.0, ${ROWS}.0);
  ivec2 i = ivec2(floor(at / cell));
  vec2 inTile = (at - vec2(i) * cell) / cell;
  if (min(min(inTile.x, inTile.y), min(1.0 - inTile.x, 1.0 - inTile.y)) * min(cell.x, cell.y) < 1.5) {
    o = vec4(0.07, 0.07, 0.07, 1.0);
    return;
  }
  int layer = (${ROWS - 1} - i.y) * ${COLUMNS} + i.x;
  // (The last row's tiles past the last layer left empty.)
  if (layer >= ${MATERIALS.length * VARIANTS}) {
    o = vec4(0.07, 0.07, 0.07, 1.0);
    return;
  }
  vec2 uv = inTile * (cell / min(cell.x, cell.y)) * u_tiles;
  vec4 t = texture(u_ground, vec3(uv, float(layer)));
  vec3 n = normalize(vec3(-(t.b - 0.5) * 2.0, 1.0, -(t.a - 0.5) * 2.0));
  vec3 c = u_channel == 1 ? vec3(t.r) : u_channel == 2 ? vec3(t.g) : vec3(t.r * 1.4 * litBy(n));
  o = vec4(c, 1.0);
}`;

export function GroundViewer() {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [seed, setSeed] = useState(FIRST_SEED);
  const [laid, setLaid] = useState(false);
  const [channel, setChannel] = useState<Channel>('lit');
  const [tiles, setTiles] = useState(1);
  const [material, setMaterial] = useState(0);
  const [tint, setTint] = useState<Tint>('meadow');
  const [width, setWidth] = useState(12);
  const [sunHeight, setSunHeight] = useState(35);
  const [took, setTook] = useState<number | null>(null);
  const [broken, setBroken] = useState<string | null>(null);
  const state = useRef({ seed, laid, channel, tiles, material, tint, width, sunHeight });
  state.current = { seed, laid, channel, tiles, material, tint, width, sunHeight };
  const redraw = useRef<() => void>(() => {});

  useEffect(() => {
    const gl = canvas.current!.getContext('webgl2');
    if (!gl) {
      setBroken('This browser has no WebGL2: nothing to show.');
      return;
    }
    const paint = new GroundPaint(gl);
    const ref = requestProgram(gl, VS, FS);
    let waiting = 0;
    const draw = () => {
      const s = state.current;
      const c = canvas.current;
      if (!c) return;
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      const [w, h] = [Math.round(c.clientWidth * dpr), Math.round(c.clientHeight * dpr)];
      if (c.width !== w || c.height !== h) Object.assign(c, { width: w, height: h });
      const p = ref.get();
      if (!p || !paint.ready(s.seed)) {
        if (ref.failed) setBroken('Its shader did not compile (the console says why).');
        // (Not an animation: waiting a frame for the card's compiling and painting.)
        else waiting = requestAnimationFrame(draw);
        return;
      }
      setTook(paint.took);
      gl.viewport(0, 0, w, h);
      gl.useProgram(p.program);
      paint.bind(p.u);
      const a = (s.sunHeight * Math.PI) / 180;
      gl.uniform2f(p.u.u_size!, w, h);
      gl.uniform1i(p.u.u_laid!, s.laid ? 1 : 0);
      gl.uniform1i(p.u.u_channel!, CHANNELS.indexOf(s.channel));
      gl.uniform1i(p.u.u_material!, s.material);
      gl.uniform1f(p.u.u_tiles!, s.tiles);
      gl.uniform1f(p.u.u_width!, s.width);
      gl.uniform3fv(p.u.u_tint!, TINTS[s.tint]);
      gl.uniform3f(p.u.u_sun!, Math.cos(a) * 0.6, Math.sin(a), Math.cos(a) * 0.8);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    redraw.current = draw;
    draw();
    const resized = new ResizeObserver(() => draw());
    resized.observe(canvas.current!);
    return () => {
      cancelAnimationFrame(waiting);
      resized.disconnect();
    };
  }, []);
  useEffect(() => redraw.current(), [seed, laid, channel, tiles, material, tint, width, sunHeight]);

  const row = { display: 'flex', gap: 8, alignItems: 'center', margin: '0 0 10px' } as const;
  return (
    <div style={{ display: 'flex', height: '100vh', color: '#ddd', font: '14px system-ui, sans-serif' }}>
      {/* (The world panel's class: its "?" tips styled as the planet editor's, app.css.) */}
      <div className="world-panel" style={{ width: 280, padding: 16, overflow: 'auto', flex: 'none', fontSize: 14 }}>
        <h1 style={{ fontSize: 18, margin: '0 0 14px' }}>
          Ground textures{' '}
          <HelpTip label="Ground textures">
            The ground&apos;s textures in Stargate Galaxy, painted in code by the graphics card once a world is made, from its seed: grey and shape alone,
            each place&apos;s colours laid on them as the land is drawn. Each material is laid at three sizes ({REPEATS.join(', ')} m a repeat),
            each in small hexagons showing their own part of it, chosen at random: it never repeats, near or far. The two strongest materials
            of a place are read there ({MATERIALS.length} in all), the higher of the two showing where they meet; its heights are what its depth is seen by.
          </HelpTip>
        </h1>
        <label style={row}>
          World
          <input type="number" min={0} value={seed} onChange={(e) => setSeed(Math.max(0, Math.round(Number(e.target.value) || 0)))} style={{ width: 90 }} />
          <HelpTip label="World">Each world paints its own: the same materials, their grain its own.</HelpTip>
        </label>
        <div style={row} role="radiogroup" aria-label="Show">
          <label>
            <input type="radio" checked={!laid} onChange={() => setLaid(false)} /> As painted
          </label>
          <label>
            <input type="radio" checked={laid} onChange={() => setLaid(true)} /> Laid
          </label>
          <HelpTip label="Show">
            As painted: every material, a row each, its two variants side by side. Laid: one material on the ground as Stargate Galaxy lays it, at its three
            sizes together, in a cover&apos;s colour, seen from above.
          </HelpTip>
        </div>
        {!laid ? (
          <>
            <label style={row}>
              Channel
              <select value={channel} onChange={(e) => setChannel(e.target.value as Channel)}>
                {CHANNELS.map((c) => (
                  <option key={c} value={c}>
                    {c === 'lit' ? 'Lit relief' : c === 'brightness' ? 'Brightness' : 'Height'}
                  </option>
                ))}
              </select>
            </label>
            <label style={row}>
              Repeats a side
              <input type="range" className="ui-range" min={1} max={4} step={1} value={tiles} onChange={(e) => setTiles(Number(e.target.value))} />
              <output>{tiles}</output>
              <HelpTip label="Repeats a side">More than one shows where a texture meets itself: no seam should be seen.</HelpTip>
            </label>
          </>
        ) : (
          <>
            <label style={row}>
              Material
              <select value={material} onChange={(e) => setMaterial(Number(e.target.value))}>
                {MATERIALS.map((m, i) => (
                  <option key={m} value={i}>
                    {m}
                  </option>
                ))}
              </select>
            </label>
            <label style={row}>
              Colour
              <select value={tint} onChange={(e) => setTint(e.target.value as Tint)}>
                {Object.keys(TINTS).map((t) => (
                  <option key={t} value={t}>
                    {t}
                  </option>
                ))}
              </select>
            </label>
            <label style={row}>
              Across
              <input type="range" className="ui-range" min={0} max={1} step={0.01} value={Math.log(width / 2) / Math.log(200)} onChange={(e) => setWidth(Math.round(2 * Math.pow(200, Number(e.target.value)) * 10) / 10)} />
              <output>{width} m</output>
              <HelpTip label="Across">How wide the ground shown is: its smaller sizes fade into their mean as a pixel grows, as they do far off in the game.</HelpTip>
            </label>
          </>
        )}
        <label style={row}>
          Sun
          <input type="range" className="ui-range" min={5} max={90} step={1} value={sunHeight} onChange={(e) => setSunHeight(Number(e.target.value))} />
          <output>{sunHeight}°</output>
        </label>
        {took !== null && <p style={{ opacity: 0.7, margin: 0 }}>Painted in {took.toFixed(0)} ms</p>}
        {broken && <p style={{ color: '#f88' }}>{broken}</p>}
      </div>
      <div style={{ flex: 1, minWidth: 0, position: 'relative' }}>
        <canvas ref={canvas} style={{ width: '100%', height: '100%', display: 'block' }} />
        {!laid &&
          MATERIALS.flatMap((m, k) =>
            Array.from({ length: VARIANTS }, (_, v) => {
              const at = k * VARIANTS + v;
              return (
                <span key={`${m}${v}`} style={{ position: 'absolute', left: `calc(${((at % COLUMNS) * 100) / COLUMNS}% + 8px)`, top: `calc(${(Math.floor(at / COLUMNS) * 100) / ROWS}% + 6px)`, background: '#000a', padding: '1px 6px', borderRadius: 3, pointerEvents: 'none' }}>
                  {m} {v + 1}
                </span>
              );
            }),
          )}
      </div>
    </div>
  );
}
