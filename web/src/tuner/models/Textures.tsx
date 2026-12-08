// The gate's textures, changed as one looks at it in the 3D model viewer (the owner's request, 2026-12-08; on the hub at /tools/textures): a click on a part of the gate brings up its
// colour; sliders for all of the stone, the back, the patina, the cuts, the worn edges, the light. Undone, held back to how it was, copied out to become the gate's own.
import { useCallback, useEffect, useRef, useState, type CSSProperties } from 'react';
import { NUMBERS, TEXTURE, setTexture, type ColorName, type NumberName, type Rgb, type Stone } from '../../lib/gate3d/texture.ts';
import { rangeFill } from '../../features/rangeFill.ts';
import { SaveDefaults } from '../../features/SaveDefaults.tsx';
import { NONE, PARTS, SLIDERS, fromHex, fromHsl, isEdited, isStone, keepEdits, keptEdits, toHex, toHsl, withColor, withEdits, withNumber, type Edits } from './textures.ts';

/** How long a drag of one slider counts as one change to undo, ms; how long a part just clicked is pointed out. */
const ONE_CHANGE = 900;
const POINTED = 450;

export type Textures = ReturnType<typeof useTextures>;
/** What is changed, what is shown: kept, applied to the gate as it changes. */
export function useTextures() {
  const [edits, setEdits] = useState(keptEdits);
  const [part, setPart] = useState<ColorName | null>(null);
  const [shown, setShown] = useState<Stone | null>(null);
  const [before, setBefore] = useState(false);
  const past = useRef<{ now: Edits; was: Edits[]; by: string; at: number }>({ now: edits, was: [], by: '', at: 0 });
  const [undos, setUndos] = useState(0);
  const change = useCallback((next: (was: Edits) => Edits, by: string) => {
    const p = past.current;
    const now = Date.now();
    if (p.by !== by || now - p.at > ONE_CHANGE) p.was = [...p.was.slice(-99), p.now];
    [p.now, p.by, p.at] = [next(p.now), by, now];
    setEdits(p.now);
    setUndos(p.was.length);
  }, []);
  const undo = useCallback(() => {
    const p = past.current;
    [p.now, p.by] = [p.was.pop() ?? p.now, ''];
    setEdits(p.now);
    setUndos(p.was.length);
  }, []);
  /** Saved: the gate's own from now on, nothing changed of them. */
  const saved = useCallback(() => {
    const { numbers, colors } = withEdits(past.current.now);
    Object.assign(TEXTURE.numbers, numbers);
    Object.assign(TEXTURE.colors, colors);
    past.current = { now: NONE, was: [], by: '', at: 0 };
    setEdits(NONE);
    setUndos(0);
  }, []);
  useEffect(() => keepEdits(edits), [edits]);
  useEffect(() => setTexture(before ? TEXTURE : withEdits(edits), shown), [edits, shown, before]);
  useEffect(() => () => setTexture(), []);
  const pointed = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(pointed.current), []);
  /** A part clicked on the gate: its colour brought up, the part pointed out a moment. */
  const pick = useCallback((stone: Stone | null) => {
    if (!stone) return;
    setPart(stone);
    setShown(stone);
    clearTimeout(pointed.current);
    pointed.current = setTimeout(() => setShown(null), POINTED);
  }, []);
  return { edits, change, saved, undo, undos, part, setPart, setShown, setBefore, pick };
}

const HSL = [['Hue', 360], ['Colour', 100], ['Light', 100]] as const;

export function TexturePanel({ textures }: { textures: Textures }) {
  const { edits, change, saved, undo, undos, part, setPart, setShown, setBefore } = textures;
  const [copied, setCopied] = useState(false);
  const { numbers, colors } = withEdits(edits);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== 'z') return;
      e.preventDefault();
      undo();
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  }, [undo]);
  const colour = (name: ColorName, hex: string | null) => change((was) => withColor(was, name, hex), name);
  const copy = async () => {
    const text = `Gate textures: ${JSON.stringify(edits)}`;
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    } catch {
      window.prompt('Copy these:', text);
    }
  };
  const slider = (name: NumberName, label: string, min: number, max: number, step: number) => (
    <label key={name} data-edited={name in edits.numbers || undefined}>
      {label}
      <output>{Number(numbers[name].toFixed(2))}</output>
      <input type="range" className="ui-range" min={min} max={max} step={step} value={numbers[name]} style={rangeFill(numbers[name], min, max)} onChange={(e) => change((was) => withNumber(was, name, Number(e.target.value)), name)} onDoubleClick={() => change((was) => withNumber(was, name, NUMBERS[name]), name)} />
    </label>
  );
  return (
    <div className="textures">
      <p>Click any part of the gate to change its colour. Double-click a slider to put it back.</p>
      {part && <Part key={part} name={part} color={colors[part]} edited={part in edits.colors} set={(hex) => colour(part, hex)} />}
      <div className="models-views">
        <button type="button" disabled={!undos} onClick={undo}>
          Undo
        </button>
        <button type="button" disabled={!isEdited(edits)} onClick={() => change(() => NONE, 'all')}>
          Reset all
        </button>
        <button type="button" disabled={!isEdited(edits)} onPointerDown={() => setBefore(true)} onPointerUp={() => setBefore(false)} onPointerLeave={() => setBefore(false)} onPointerCancel={() => setBefore(false)}>
          Hold: before
        </button>
        <SaveDefaults disabled={!isEdited(edits)} editors={() => ({ textures: withEdits(edits) })} onSaved={saved} />
        <button type="button" disabled={!isEdited(edits)} onClick={copy}>
          {copied ? 'Copied' : 'Copy changes'}
        </button>
      </div>
      {SLIDERS.map((group, i) => (
        <details key={group.title} open={i < 2}>
          <summary>{group.title}</summary>
          {group.sliders.map((s) => slider(...s))}
        </details>
      ))}
      <details>
        <summary>All the colours</summary>
        <ul>
          {(Object.keys(PARTS) as ColorName[]).map((name) => (
            <li key={name}>
              <button type="button" aria-pressed={part === name} data-edited={name in edits.colors || undefined} onClick={() => setPart(name)} onPointerEnter={() => isStone(name) && setShown(name)} onPointerLeave={() => setShown(null)}>
                <i style={{ '--part': toHex(colors[name]) } as CSSProperties} />
                {PARTS[name]}
              </button>
            </li>
          ))}
        </ul>
      </details>
    </div>
  );
}

/** A part's colour: its hue, how coloured, how light; or picked (an eyedropper there, in some browsers). */
function Part({ name, color, edited, set }: { name: ColorName; color: Rgb; edited: boolean; set: (hex: string | null) => void }) {
  // (Kept as it is dragged: a grey has no hue of its own to come back to.)
  const [hsl, setHsl] = useState(() => toHsl(color));
  const hex = toHex(color);
  if (toHex(fromHsl(hsl)) !== hex) setHsl(toHsl(fromHex(hex)));
  const move = (i: number, v: number) => {
    const next = hsl.map((was, n) => (n === i ? v : was)) as [number, number, number];
    setHsl(next);
    set(toHex(fromHsl(next)));
  };
  return (
    <fieldset className="textures-part">
      <legend>{PARTS[name]}</legend>
      <input type="color" aria-label={`${PARTS[name]}: pick a colour`} value={hex} onChange={(e) => set(e.target.value)} />
      <div>
        {HSL.map(([label, max], i) => (
          <label key={label}>
            {label}
            <input type="range" className="ui-range" min={0} max={max} step={i ? 0.5 : 1} value={hsl[i]} style={rangeFill(hsl[i]!, 0, max)} onChange={(e) => move(i, Number(e.target.value))} />
          </label>
        ))}
      </div>
      <button type="button" disabled={!edited} onClick={() => set(null)}>
        Its own colour
      </button>
    </fieldset>
  );
}
