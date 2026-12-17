// The galaxy explorer (/galaxyexplorer: its own chunk, for admins, on the hub, noindex, no game session; the owner's request,
// 2026-12-07): the gate system's ideas to try (docs/GATE_SYSTEM.md, a draft). A galaxy of gates made from a seed and some sliders, to look at from
// anywhere; an address dialled glyph by glyph, its sheets drawn as they come; any gate clicked, its address, what is next to it;
// and the ideas checked: how far one gets by short hops, what stellar drift leaves, which gates share an address.
// None of the game's gates: those are each server's own, secret. Nothing kept but which sections are open; the link holds the rest.
import { LORE_ERAS, LORE_FACTIONS, LORE_HELD, seededRandom, type LoreFactionId } from '@stargate/shared';
import { useDeferredValue, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { Check, Group, LogSlider, Pick, SeedRow, Slider } from '../features/world/controls.tsx';
import { HOMES, chart } from '../lib/galaxy/atlas.ts';
import './galaxy.css';
import { hops, nearest, nextGates, sharedAreas } from './measure.ts';
import { LEAST_GATES, MOST_GATES, NET, drawGates, makeGalaxy, type Gate, type Kind, type NetParams } from './net.ts';
import { ADDRESSES, DIAL, GALAXY_RADIUS, LINES, STARS, SUN, addressFinder, apart, areaWidth, fromLetters, lastsFor, meetingLine, offSheet, placeOf, randomAddress, sheetLines, sheetRibs, sheetsOf, toLetters, wormholeWay, type Vec3 } from '../lib/galaxy/system.ts';
import { POWERS, POWER_COLOURS, holderAt, powersIn, territory } from './powers.ts';
import { HOME, moved, onScreen, pixels, zoomed, type View } from './view.ts';

const { system, worlds: CANON } = chart();
const findAddress = addressFinder(system);
/** The Goa'uld with a home: the moved gates are round them. */
const LORDS = POWERS.flatMap((id) => (LORE_FACTIONS[id].kind === "Goa'uld" && HOMES[id] ? [{ name: LORE_FACTIONS[id].name as string, at: HOMES[id] }] : []));

type Show = { colour: 'powers' | 'kind' | 'hops' | 'drift'; era: number; space: boolean; reach: number; years: number; names: boolean; roads: boolean; /** The whole sheets, once the three lines are there. */ sheets: boolean; links: boolean; /** A random number of gates is drawn between these. */ from: number; to: number };
const SHOW: Show = { colour: 'powers', era: 1, space: true, reach: 800, years: 10_000, names: true, roads: false, sheets: false, links: false, from: 20_000, to: 25_000 };

const KINDS: Record<Kind, { label: string; colour: string }> = {
  road: { label: 'On a road', colour: '#6db3ff' },
  branch: { label: 'On a branch', colour: '#3f7fd0' },
  alone: { label: 'Alone', colour: '#a5a3a0' },
  moved: { label: 'Moved', colour: '#f47230' },
  twin: { label: 'Twin', colour: '#ff5fa8' },
  canon: { label: 'Canon world', colour: '#ffe08a' },
};
/** The three sheets' colours. */
const SHEETS = ['#7cc4ff', '#ff8a3d', '#5fe0b0'];
const OUT = '#5b5a5c';
/** A gate in nobody's space. */
const FREE = '#6f7683';
/** The territories' picture: that many squares a side, over that many light years. */
const [CELLS, WIDE] = [640, 2 * GALAXY_RADIUS];
/** The heights a whole sheet is cut at when seen from aside: its surface, with its ribs. */
const STOREYS = [-5000, -2500, 0, 2500, 5000];
const [STAYS, GONE] = ['#5fe0b0', '#8a4a40'];
/** Gates within that of a sheet are on it, light years. */
const ON_SHEET = 250;

const whole = (v: number) => Math.round(v).toLocaleString('en');
const percent = (v: number) => `${(100 * v).toFixed(v > 0.995 || v < 0.1 ? 1 : 0)}%`;
const ly = (v: number) => `${v < 10 ? v.toFixed(1) : whole(v)} light years`;
/** The colour of a share, 0 red to 1 blue, through yellow. */
const shade = (t: number) => `hsl(${Math.round(12 + 200 * Math.min(1, Math.max(0, t)))} 85% 62%)`;

/** The territories, painted: each power's colour over its space, stronger along its borders. */
function paint(map: Int8Array): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = CELLS;
  const c = canvas.getContext('2d')!;
  const picture = c.createImageData(CELLS, CELLS);
  const rgb = POWERS.map((id) => [1, 3, 5].map((i) => parseInt(POWER_COLOURS[id].slice(i, i + 2), 16)));
  map.forEach((holder, i) => {
    if (holder < 0) return;
    const border = map[i - 1] !== holder || map[i + 1] !== holder || map[i - CELLS] !== holder || map[i + CELLS] !== holder;
    picture.data.set([...rgb[holder]!, border ? 200 : 46], 4 * i);
  });
  c.putImageData(picture, 0, 0);
  return canvas;
}

/** The settings in the page's link, those changed only. */
function asLink(net: NetParams, show: Show, dialled: string): string {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(net)) if (v !== NET[k as keyof NetParams]) q.set(k, String(v));
  for (const [k, v] of Object.entries(show)) if (v !== SHOW[k as keyof Show]) q.set(k, String(v));
  if (dialled) q.set('dial', dialled);
  return `${location.origin}${location.pathname}#${q.toString()}`;
}
function fromLink<T extends object>(defaults: T, q: URLSearchParams): T {
  const read = (v: unknown, text: string) => (typeof v === 'number' ? (Number.isFinite(Number(text)) ? Number(text) : v) : typeof v === 'boolean' ? text === 'true' : text);
  return Object.fromEntries(Object.entries(defaults).map(([k, v]) => [k, q.has(k) ? read(v, q.get(k)!) : v])) as T;
}

export function GalaxyExplorer() {
  const [link] = useState(() => new URLSearchParams(location.hash.slice(1)));
  const [net, setNet] = useState(() => {
    const n = fromLink(NET, link);
    return { ...n, gates: drawGates(n.gates, n.gates, () => 0) };
  });
  const [show, setShow] = useState(() => {
    const s = fromLink(SHOW, link);
    return { ...s, era: LORE_ERAS[s.era] ? s.era : SHOW.era };
  });
  const [chosen, setChosen] = useState<LoreFactionId | null>(null);
  const [dialled, setDialled] = useState(() => fromLetters(link.get('dial') ?? '').filter((g, i, all) => g >= 0 && all.indexOf(g) === i).slice(0, 6));
  const [picked, setPicked] = useState<number | null>(null);
  const [view, setView] = useState<View>(HOME);
  const [size, setSize] = useState({ w: 900, h: 700 });
  const [copied, setCopied] = useState('');
  const canvas = useRef<HTMLCanvasElement>(null);
  const drag = useRef<{ x: number; y: number; view: View; turn: boolean; moved: boolean } | null>(null);
  // The fingers (or the mouse) down on the map, and how two of them were when the second came: a pinch.
  const down = useRef(new Map<number, { x: number; y: number }>());
  const pinch = useRef<{ x: number; y: number; apart: number; view: View } | null>(null);
  const fingers = (box: DOMRect) => {
    const [a, b] = [...down.current.values()];
    return a && b ? { x: (a.x + b.x) / 2 - box.left - size.w / 2, y: (a.y + b.y) / 2 - box.top - size.h / 2, apart: Math.max(10, Math.hypot(a.x - b.x, a.y - b.y)) } : null;
  };
  const lift = (id: number) => {
    down.current.delete(id);
    pinch.current = null;
    drag.current = null;
  };
  const change = (to: Partial<NetParams>) => {
    setPicked(null);
    setNet((n) => ({ ...n, ...to }));
  };
  const look = (to: Partial<Show>) => setShow((s) => ({ ...s, ...to }));

  // (The galaxy follows the sliders, which don't wait for it.)
  const laid = useDeferredValue(net);
  const reach = useDeferredValue(show.reach);
  const galaxy = useMemo(() => makeGalaxy(laid, CANON, LORDS), [laid]);
  const places = useMemo(() => galaxy.gates.map((g) => g.at), [galaxy]);
  const next = useMemo(() => nextGates(places), [places]);
  const shared = useMemo(() => sharedAreas(places), [places]);
  const hop = useMemo(() => hops(places, reach), [places, reach]);
  const farthest = hop.reduce((a, b) => Math.max(a, b), 0);
  const reached = hop.filter((h) => h >= 0).length / places.length;
  const lasts = useMemo(() => {
    const random = seededRandom(laid.seed, 212);
    return places.map((p, i) => (i === 0 ? Infinity : lastsFor(p, random)));
  }, [places, laid.seed]);
  const staying = lasts.filter((y) => y > show.years).length / lasts.length;

  const era = useDeferredValue(show.era);
  const powers = useMemo(() => powersIn(era, CANON), [era]);
  const space = useMemo(() => paint(territory(powers, CELLS, WIDE, GALAXY_RADIUS)), [powers]);
  /** Whose space each gate is in; a canon world, who held it. */
  const holders = useMemo(() => galaxy.gates.map((g) => (g.kind === 'canon' ? LORE_HELD[g.name!]?.[era] : null) ?? holderAt(powers, g.at[0], g.at[1])), [galaxy, powers, era]);
  /** The powers there are then, the one with most gates first, and their share of the gates. */
  const ranked = useMemo(() => {
    const count = new Map<LoreFactionId, number>();
    for (const id of holders) if (id) count.set(id, (count.get(id) ?? 0) + 1);
    return powers.map((p) => ({ ...p, share: (count.get(p.id) ?? 0) / holders.length })).sort((a, b) => b.share - a.share);
  }, [powers, holders]);
  const free = 1 - ranked.reduce((sum, p) => sum + p.share, 0);
  const power = ranked.find((p) => p.id === chosen);

  const sheets = useMemo(() => sheetsOf(system, dialled), [dialled]);
  const target = useMemo(() => (dialled.length === 6 ? placeOf(system, dialled) : null), [dialled]);
  const aside = view.tilt > 12;
  /** The sheets: cut at the destination's height (or the disc's) from above, whole from aside. Those dialled while there is no destination yet. */
  const surfaces = useMemo(() => {
    if (target && !show.sheets) return [];
    return sheets.map((s) => (aside ? [...STOREYS.flatMap((z) => sheetLines(system, s, z)), ...sheetRibs(system, s, STOREYS.at(-1)!, 48)] : sheetLines(system, s, target?.[2] ?? 0)));
  }, [sheets, target, aside, show.sheets]);
  /** The lines where they meet two by two, as high as they need to go. */
  const meetings = useMemo(() => LINES.flatMap(([a, b]) => (sheets[a] && sheets[b] ? [{ a, b, pieces: meetingLine(system, sheets[a], sheets[b], Math.max(6000, Math.abs(target?.[2] ?? 0) + 2000)) }] : [])), [sheets, target]);
  /** The wormhole's way there from Earth. */
  const way = useMemo(() => (target ? wormholeWay(system, SUN, dialled).way : null), [target, dialled]);
  /** The gates on every sheet dialled so far. */
  const along = useMemo(() => (sheets.length === 0 || target ? null : new Set(places.flatMap((p, i) => (sheets.every((s) => offSheet(system, s, p) < ON_SHEET) ? [i] : [])))), [sheets, places, target]);
  const pick = picked === null ? undefined : galaxy.gates[picked];
  const beside = useMemo(() => (picked === null ? [] : nearest(places, places[picked]!, 5, picked)), [picked, places]);

  const choose = (i: number, go = false) => {
    const gate = galaxy.gates[i]!;
    setPicked(i);
    setDialled(gate.kind === 'canon' ? fromLetters(CANON.find((w) => w.name === gate.name)!.address) : findAddress(gate.at));
    if (go) setView((v) => ({ ...v, x: gate.at[0], y: gate.at[1], z: gate.at[2], across: Math.min(v.across, 6000) }));
  };
  const dial = (letters: string) => {
    setPicked(null);
    setDialled(fromLetters(letters));
  };

  useEffect(() => {
    history.replaceState(null, '', asLink(net, show, toLetters(dialled)));
  }, [net, show, dialled]);
  // Kept out of search engines, and titled while it is open.
  useEffect(() => {
    const meta = document.createElement('meta');
    meta.name = 'robots';
    meta.content = 'noindex';
    document.head.append(meta);
    const title = document.title;
    document.title = 'Stargate: galaxy explorer';
    return () => {
      meta.remove();
      document.title = title;
    };
  }, []);
  // (Measured before it first shows, or it would show stretched.)
  useLayoutEffect(() => {
    const box = canvas.current!.parentElement!;
    const measure = () => setSize((was) => (was.w === box.clientWidth && was.h === box.clientHeight ? was : { w: box.clientWidth, h: box.clientHeight }));
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(box);
    return () => watch.disconnect();
  }, []);

  const colourOf = (g: Gate, i: number) => {
    if (show.colour === 'hops') return hop[i]! < 0 ? OUT : shade(hop[i]! / (farthest || 1));
    if (show.colour === 'drift') return lasts[i]! > show.years ? STAYS : GONE;
    if (show.colour === 'powers') return holders[i] ? POWER_COLOURS[holders[i]] : FREE;
    return KINDS[g.kind].colour;
  };

  // The map, drawn again whenever something of it changed.
  useEffect(() => {
    const el = canvas.current!;
    const k = devicePixelRatio;
    el.width = size.w * k;
    el.height = size.h * k;
    const c = el.getContext('2d')!;
    c.scale(k, k);
    const at = onScreen(view, size);
    if (show.space) {
      // Laid on the galaxy's plane: the picture's rows go down the x axis, its columns along y.
      const half = WIDE / 2;
      const [o, along, down] = [at([-half, -half, 0]), at([-half, half, 0]), at([half, -half, 0])];
      c.save();
      c.transform((along[0] - o[0]) / CELLS, (along[1] - o[1]) / CELLS, (down[0] - o[0]) / CELLS, (down[1] - o[1]) / CELLS, o[0], o[1]);
      c.drawImage(space, 0, 0);
      c.restore();
    }
    const trace = (line: readonly Vec3[]) => {
      c.beginPath();
      line.forEach((p, i) => (i === 0 ? c.moveTo(...at(p)) : c.lineTo(...at(p))));
      c.stroke();
    };
    const label = (x: number, y: number, text: string, colour: string, font = "12px 'Exo 2', sans-serif") => {
      c.font = font;
      c.lineWidth = 3;
      c.strokeStyle = 'rgba(14, 15, 20, 0.85)';
      c.strokeText(text, x, y);
      c.fillStyle = colour;
      c.fillText(text, x, y);
    };
    const ring = (p: Vec3, r: number, colour: string, name?: string) => {
      const [x, y] = at(p);
      c.strokeStyle = colour;
      c.lineWidth = 2;
      c.beginPath();
      c.arc(x, y, r, 0, 7);
      c.stroke();
      if (name) label(x + r + 4, y - r, name, colour);
    };
    // The Sun's way round the galaxy, and its edge.
    c.strokeStyle = 'rgba(255, 255, 255, 0.13)';
    for (const r of [-SUN[0], 52_000]) trace(Array.from({ length: 121 }, (_, i): Vec3 => [r * Math.cos((i / 60) * Math.PI), r * Math.sin((i / 60) * Math.PI), 0]));
    if (show.roads) {
      c.strokeStyle = 'rgba(109, 179, 255, 0.5)';
      galaxy.roads.forEach(trace);
    }
    const spots = places.map(at);
    const near = spots.flatMap(([x, y], i) => (x > -4 && y > -4 && x < size.w + 4 && y < size.h + 4 ? [i] : []));
    if (show.links && near.length < 2500) {
      c.strokeStyle = 'rgba(255, 255, 255, 0.16)';
      c.beginPath();
      for (const i of near)
        for (const j of near)
          if (j > i && apart(places[i]!, places[j]!) <= show.reach) {
            c.moveTo(...spots[i]!);
            c.lineTo(...spots[j]!);
          }
      c.stroke();
    }
    // Seen from aside, the canon worlds far off the plane stand on a stem.
    if (aside) {
      c.strokeStyle = 'rgba(255, 224, 138, 0.3)';
      c.lineWidth = 1;
      for (const w of CANON) if (Math.abs(w.at[2]) > 1500) trace([w.at, [w.at[0], w.at[1], 0]]);
    }
    const dot = Math.min(4.5, 0.75 + pixels(view, size) * 22);
    for (const i of near) {
      const [g, [x, y], lit] = [galaxy.gates[i]!, spots[i]!, along?.has(i)];
      const r = dot * (lit ? 1.5 : 1) * (g.kind === 'twin' || g.kind === 'canon' ? 1.6 : g.kind === 'moved' ? 1.15 : 1);
      c.globalAlpha = (along && !lit) || (power && holders[i] !== power.id) ? 0.16 : 0.9;
      c.fillStyle = lit ? '#ffffff' : colourOf(g, i);
      if (r < 1.6) c.fillRect(x - r, y - r, 2 * r, 2 * r);
      else {
        c.beginPath();
        c.arc(x, y, r, 0, 7);
        c.fill();
      }
    }
    c.globalAlpha = 1;
    surfaces.forEach((pieces, i) => {
      c.strokeStyle = SHEETS[i]!;
      c.lineWidth = aside || target ? 1 : 1.8;
      c.globalAlpha = aside || target ? 0.35 : 1;
      pieces.forEach(trace);
      c.globalAlpha = 1;
    });
    // A line where two sheets meet wears both their colours.
    for (const { a, b, pieces } of meetings) {
      c.lineWidth = 2.6;
      c.strokeStyle = SHEETS[a]!;
      pieces.forEach(trace);
      c.strokeStyle = SHEETS[b]!;
      c.setLineDash([9, 9]);
      pieces.forEach(trace);
      c.setLineDash([]);
    }
    if (way) {
      c.strokeStyle = '#ffffff';
      c.lineWidth = 4;
      trace(way);
    }
    if (target && aside) {
      c.strokeStyle = 'rgba(255, 255, 255, 0.7)';
      c.lineWidth = 1.2;
      trace([target, [target[0], target[1], 0]]);
    }
    // Those with room for their name: the powers', then the canon worlds' in the list's order.
    const used: (readonly [number, number])[] = [at(SUN)];
    if (show.space)
      for (const p of ranked) {
        const home = HOMES[p.id];
        if (!home || (power && power.id !== p.id)) continue;
        const [x, y] = at([home[0], home[1], 0]);
        if (used.some((u) => Math.abs(u[0] - x) < 60 && Math.abs(u[1] - y) < 16)) continue;
        used.push([x - 30, y]);
        c.textAlign = 'center';
        label(x, y + 5, LORE_FACTIONS[p.id].name, '#ffffff', "600 15px 'Exo 2', sans-serif");
        c.textAlign = 'left';
      }
    if (show.names) {
      for (const i of near) {
        const [g, p] = [galaxy.gates[i]!, spots[i]!];
        if (g.kind !== 'canon' || i === 0 || used.some((u) => Math.abs(u[0] - p[0]) < 115 && Math.abs(u[1] - p[1]) < 24)) continue;
        used.push(p);
        label(p[0] + 6, p[1] + 4, g.name!, KINDS.canon.colour);
      }
    }
    if (show.colour === 'kind') for (const [i] of shared) ring(places[i]!, 8, KINDS.twin.colour);
    ring(SUN, 7, '#ffffff', 'Earth');
    if (target) ring(target, 12, '#ffffff');
  });

  const zoom = (by: number, x = 0, y = 0) => setView((v) => zoomed(v, size, by, x, y));
  const wide = 130 / pixels(view, size);
  const ten = 10 ** Math.floor(Math.log10(wide));
  const ruler = [5, 2, 1].map((n) => n * ten).find((n) => n <= wide) ?? ten;

  const copy = async (what: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(`${what} copied.`);
    } catch {
      setCopied("Couldn't copy: the browser refused.");
    }
  };
  const notes = () =>
    [
      `Galaxy: ${asLink(net, show, toLetters(dialled))}`,
      ...Object.entries(net).map(([k, v]) => `${k}: ${v}`),
      `era: ${LORE_ERAS[show.era]!.name}; ${ranked.slice(0, 8).map((p) => `${LORE_FACTIONS[p.id].name} ${percent(p.share)}`).join(', ')}; nobody's ${percent(free)}`,
      `next gate, median: ${ly(next[next.length >> 1] ?? 0)}`,
      `reached from Earth by hops of ${ly(show.reach)}: ${percent(reached)}, ${farthest} hops at most`,
      `still answering after ${whole(show.years)} years: ${percent(staying)}`,
      `pairs of gates sharing an address: ${shared.length}`,
    ].join('\n');

  const isNet = net.layout === 'net';
  const parts = net.roads + net.branches + net.alone + net.moved || 1;
  const share = (v: number) => `${((100 * v) / parts).toFixed(0)}%`;
  const key = (colour: string, text: string) => (
    <span key={text}>
      <i style={{ background: colour }} />
      {text}
    </span>
  );

  return (
    <div className="gx">
      <div className="gx-map">
        <canvas
          ref={canvas}
          aria-label="The galaxy's gates"
          onContextMenu={(e) => e.preventDefault()}
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            down.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
            const two = fingers(e.currentTarget.getBoundingClientRect());
            pinch.current = two && { ...two, view };
            drag.current = two ? null : { x: e.clientX, y: e.clientY, view, turn: e.button === 2 || e.shiftKey, moved: false };
          }}
          onPointerMove={(e) => {
            if (down.current.has(e.pointerId)) down.current.set(e.pointerId, { x: e.clientX, y: e.clientY });
            const [was, now] = [pinch.current, fingers(e.currentTarget.getBoundingClientRect())];
            if (was && now) return setView(moved(zoomed(was.view, size, was.apart / now.apart, was.x, was.y), size, now.x - was.x, now.y - was.y));
            const d = drag.current;
            if (!d) return;
            const [dx, dy] = [e.clientX - d.x, e.clientY - d.y];
            if (!d.moved && Math.hypot(dx, dy) < 4) return;
            d.moved = true;
            setView(d.turn ? { ...d.view, turn: d.view.turn + dx * 0.4, tilt: Math.min(90, Math.max(0, d.view.tilt - dy * 0.4)) } : moved(d.view, size, dx, dy));
          }}
          onPointerUp={(e) => {
            const d = drag.current;
            lift(e.pointerId);
            if (!d || d.moved || d.turn) return;
            // The gate nearest to the click.
            const box = e.currentTarget.getBoundingClientRect();
            const at = onScreen(view, size);
            let [best, hit] = [12, -1];
            places.forEach((p, i) => {
              const [x, y] = at(p);
              const far = Math.hypot(x - (e.clientX - box.left), y - (e.clientY - box.top));
              if (far < best) [best, hit] = [far, i];
            });
            if (hit >= 0) choose(hit);
          }}
          onPointerCancel={(e) => lift(e.pointerId)}
          onWheel={(e) => {
            const box = e.currentTarget.getBoundingClientRect();
            zoom(Math.exp(e.deltaY * 0.0012), e.clientX - box.left - size.w / 2, e.clientY - box.top - size.h / 2);
          }}
        />
        <div className="gx-views">
          <button type="button" onClick={() => setView((v) => ({ ...HOME, tilt: v.tilt, stretch: v.stretch }))}>Whole galaxy</button>
          <button type="button" onClick={() => setView((v) => ({ ...HOME, x: SUN[0], y: SUN[1], z: SUN[2], across: 12_000, tilt: v.tilt, stretch: v.stretch }))}>Around Earth</button>
          <button type="button" onClick={() => setView((v) => ({ ...v, tilt: v.tilt > 45 ? 0 : 88 }))}>{view.tilt > 45 ? 'From above' : 'From the side'}</button>
          {target && <button type="button" onClick={() => setView((v) => ({ ...v, x: target[0], y: target[1], z: target[2], across: 6000 }))}>Go to the address</button>}
          <button type="button" aria-label="Zoom in" onClick={() => zoom(0.6)}>+</button>
          <button type="button" aria-label="Zoom out" onClick={() => zoom(1 / 0.6)}>−</button>
          <span className="gx-hint">Drag to move, scroll to zoom, right-drag to turn. Click a gate for its address.</span>
        </div>
        <div className="gx-legend">
          {show.colour === 'powers' && [key(FREE, "Nobody's"), <span key="powers">The other colours are the powers&apos;, as on the list</span>]}
          {show.colour === 'kind' && (Object.keys(KINDS) as Kind[]).filter((k) => isNet || k === 'alone' || k === 'twin' || k === 'canon').map((k) => key(KINDS[k].colour, KINDS[k].label))}
          {show.colour === 'hops' && [key(shade(0), 'Few hops from Earth'), key(shade(1), `${farthest} hops`), key(OUT, 'Out of reach')]}
          {show.colour === 'drift' && [key(STAYS, 'Still answers'), key(GONE, 'Drifted away')]}
        </div>
        <div className="gx-scale" style={{ width: ruler * pixels(view, size) }}>{whole(ruler)} ly{aside && view.stretch > 1 && <small>heights × {view.stretch}</small>}</div>
      </div>

      <div className="gx-panel world-panel">
        <Group id="gx-about" title="What is this?">
          <p className="gx-about">A map of how the Milky Way&apos;s stargates could really work. Each glyph is a direction, set by a quasar far behind that constellation. Two glyphs draw a sheet across the galaxy, and three sheets meet at one place: the gate you dialled.</p>
          <p className="gx-about">Pick a canon world or dial six glyphs, click any gate for its address, or change how the Ancients laid them out. It&apos;s an experiment: the gates are made up, not the game&apos;s.</p>
        </Group>

        <Group id="gx-powers" title="Who holds what" tip="Who ruled which worlds comes from the show. Where each power's space lies, and how strong it was, is our reading of it.">
          <Slider label={LORE_ERAS[show.era]!.name} value={show.era} min={0} max={LORE_ERAS.length - 1} step={1} shown={LORE_ERAS[show.era]!.years} onChange={(to) => look({ era: to, colour: 'powers' })} />
          <div className="gx-powers">
            {ranked.map((p) => (
              <button key={p.id} type="button" aria-pressed={chosen === p.id} onClick={() => { setChosen(chosen === p.id ? null : p.id); look({ colour: 'powers' }); }}>
                <i style={{ background: POWER_COLOURS[p.id] }} />
                {LORE_FACTIONS[p.id].name}
                <span>{p.share < 0.001 ? `${Math.round(p.share * holders.length)} gate${Math.round(p.share * holders.length) === 1 ? '' : 's'}` : percent(p.share)}</span>
              </button>
            ))}
          </div>
          <p className="vw-note">{percent(free)} of the gates are nobody&apos;s. Click a power to see it alone.</p>
          {power && (
            <>
              <p className="gx-about">{LORE_FACTIONS[power.id].about}</p>
              <div className="gx-row">
                {CANON.map((w, i) => (LORE_HELD[w.name]?.[era] === power.id ? <button key={w.name} type="button" onClick={() => choose(i, true)}>{w.name}</button> : null))}
              </div>
            </>
          )}
        </Group>

        <Group id="gx-count" title="How many gates">
          <Slider label="Gates in the galaxy" value={net.gates} min={LEAST_GATES} max={MOST_GATES} step={1} shown={whole(net.gates)} onChange={(gates) => change({ gates })} />
          <div className="gx-row gx-draw">
            <button type="button" onClick={() => change({ gates: drawGates(show.from, show.to, Math.random) })}>Random</button>
            <label>
              between
              <input type="number" min={LEAST_GATES} max={MOST_GATES} step={500} value={show.from || ''} onChange={(e) => look({ from: e.target.valueAsNumber || 0 })} />
            </label>
            <label>
              and
              <input type="number" min={LEAST_GATES} max={MOST_GATES} step={500} value={show.to || ''} onChange={(e) => look({ to: e.target.valueAsNumber || 0 })} />
            </label>
          </div>
        </Group>

        <Group id="gx-dial" title="Dial" tip="Two glyphs draw a sheet, and the gates on every sheet so far stay lit. Where two sheets meet is a line through space, up and down too. All six glyphs give three lines, which cross at the gate: see them from the side. In white, the wormhole’s way there from Earth: it joins the line that runs the closest to it, and follows it in. Stargate Galaxy’s tunnel bends as it does.">
          <div className="gx-dialled" role="img" aria-label={`Dialled: ${dialled.map((g) => DIAL[g]!.label).join(', ') || 'nothing'}`}>
            {Array.from({ length: 6 }, (_, i) => {
              const glyph = dialled[i] === undefined ? undefined : DIAL[dialled[i]];
              return (
                <span key={i} title={glyph?.label} style={{ borderColor: SHEETS[i >> 1]! }}>
                  {glyph?.letter}
                </span>
              );
            })}
          </div>
          <div className="gx-glyphs">
            {DIAL.map((g, i) => (
              <button key={g.id} type="button" title={g.label} aria-label={g.label} disabled={dialled.includes(i) || dialled.length === 6} onClick={() => setDialled((d) => [...d, i])}>
                {g.letter}
              </button>
            ))}
          </div>
          <div className="gx-row">
            <button type="button" disabled={dialled.length === 0} onClick={() => dial(toLetters(dialled.slice(0, -1)))}>Back one</button>
            <button type="button" disabled={dialled.length === 0} onClick={() => dial('')}>Clear</button>
            <button type="button" onClick={() => dial(toLetters(randomAddress(Math.random)))}>Random address</button>
          </div>
          <Pick label="Canon world" value={CANON.find((w) => w.address === toLetters(dialled))?.name ?? ''} options={[['', 'None'], ...CANON.map((w) => [w.name, w.name] as const)]} onChange={(name) => dial(CANON.find((w) => w.name === name)?.address ?? '')} />
          <dl className="gx-facts">
            {along && (
              <>
                <dt>Gates on {sheets.length === 1 ? 'this sheet' : 'both sheets'}</dt>
                <dd>{whole(along.size)} of {whole(places.length)}</dd>
              </>
            )}
            {target && (
              <>
                <dt>From Earth</dt>
                <dd>{ly(apart(target, SUN))}</dd>
                <dt>From the centre</dt>
                <dd>{ly(Math.hypot(target[0], target[1]))}</dd>
                <dt>Height</dt>
                <dd>{ly(Math.abs(target[2]))} {target[2] < 0 ? 'below' : 'above'}</dd>
                <dt>The address covers</dt>
                <dd>{whole(STARS / ADDRESSES)} stars, {ly(areaWidth(target))} wide</dd>
              </>
            )}
          </dl>
        </Group>

        {pick && picked !== null && target && (
          <Group id="gx-gate" title={pick.kind === 'canon' ? pick.name! : 'The gate you clicked'}>
            <dl className="gx-facts">
              <dt>In the space of</dt>
              <dd>{holders[picked] ? LORE_FACTIONS[holders[picked]].name : 'nobody'}</dd>
              <dt>Kind</dt>
              <dd>{KINDS[pick.kind].label}{pick.kind === 'moved' ? `, ${pick.name}'s domain` : ''}</dd>
              <dt>Its address lands</dt>
              <dd>{ly(apart(target, pick.at))} away</dd>
              <dt>By hops of {whole(show.reach)} ly</dt>
              <dd>{hop[picked]! < 0 ? 'out of reach' : `${hop[picked]} from Earth`}</dd>
              <dt>Leaves its address&apos;s area</dt>
              <dd>{lasts[picked] === Infinity ? 'never' : `in ${whole(lasts[picked]!)} years`}</dd>
            </dl>
            <p className="vw-note">Next to it:</p>
            <div className="gx-row">
              {beside.map(({ index, far }) => {
                const g = galaxy.gates[index]!;
                return (
                  <button key={index} type="button" onClick={() => choose(index, true)}>
                    {g.kind === 'canon' ? g.name : KINDS[g.kind].label}, {far < 10 ? far.toFixed(1) : whole(far)} ly
                  </button>
                );
              })}
            </div>
          </Group>
        )}

        <Group id="gx-check" title="Check the ideas">
          <LogSlider label="Reach of the first gates" value={show.reach} lo={2} hi={4} shown={ly(show.reach)} onChange={(reach) => look({ reach, colour: 'hops' })} />
          <dl className="gx-facts">
            <dt>Reached from Earth, hop by hop</dt>
            <dd>{percent(reached)}</dd>
            <dt>The farthest takes</dt>
            <dd>{farthest} hops</dd>
          </dl>
          <LogSlider label="Years of stellar drift" value={show.years} lo={2} hi={6} shown={`${whole(show.years)} years`} onChange={(years) => look({ years, colour: 'drift' })} />
          <dl className="gx-facts">
            <dt>Addresses that still work</dt>
            <dd>{percent(staying)}</dd>
          </dl>
          <dl className="gx-facts">
            <dt>Next gate, for half of them, within</dt>
            <dd>{ly(next[next.length >> 1] ?? 0)}</dd>
            <dt>For nine in ten, within</dt>
            <dd>{ly(next[Math.floor(next.length * 0.9)] ?? 0)}</dd>
            <dt>Pairs sharing an address</dt>
            <dd>{shared.length} ({shared.filter(([, j]) => galaxy.gates[j]!.kind !== 'twin').length} by chance)</dd>
          </dl>
          {shared.length > 0 && (
            <div className="gx-row">
              <button type="button" onClick={() => choose(shared[(shared.findIndex(([i, j]) => i === picked || j === picked) + 1) % shared.length]![0], true)}>Go to the next pair</button>
            </div>
          )}
        </Group>

        <Group id="gx-look" title="Show">
          <Pick label="Colours" value={show.colour} options={[['powers', 'Who holds it'], ['kind', 'What kind of gate'], ['hops', 'Hops from Earth'], ['drift', 'Stellar drift']]} onChange={(colour) => look({ colour })} />
          <Check label="Territories" checked={show.space} onChange={(to) => look({ space: to })} />
          <Check label="Canon names" checked={show.names} onChange={(names) => look({ names })} />
          <Check label="Whole sheets" checked={show.sheets} shown={show.sheets ? 'with the three lines' : ''} onChange={(to) => look({ sheets: to })} />
          <Check label="Roads" checked={show.roads} onChange={(roads) => look({ roads })} />
          <Check label="Hops" checked={show.links} shown={show.links ? 'zoom in to see them' : ''} onChange={(links) => look({ links })} />
          <Slider label="Tilt" value={Math.round(view.tilt)} min={0} max={90} step={1} shown={`${Math.round(view.tilt)}°`} onChange={(tilt) => setView((v) => ({ ...v, tilt }))} />
          <Slider label="Heights stretched" value={view.stretch} min={1} max={10} step={1} shown={view.stretch === 1 ? 'true scale' : `× ${view.stretch}`} onChange={(stretch) => setView((v) => ({ ...v, stretch }))} />
        </Group>

        <Group id="gx-net" title="The galaxy" tip="How the gates are laid out. The canon worlds stay where their addresses put them.">
          <SeedRow seed={net.seed} onSeed={(seed) => change({ seed })} />
          <Pick label="Layout" value={net.layout} options={[['net', 'Hubs and roads'], ['even', 'Spread evenly']]} onChange={(layout) => change({ layout })} />
          <Slider label="Twins placed on purpose" value={net.twins} min={0} max={100} step={1} onChange={(twins) => change({ twins })} />
          {isNet && (
            <>
              <Check label="Canon hubs" checked={net.canonHubs} shown={net.canonHubs ? 'the roads go to them' : ''} title="The roads go to the canon worlds too" onChange={(canonHubs) => change({ canonHubs })} />
              <Slider label="Hubs" value={net.hubs} min={5} max={400} step={1} onChange={(hubs) => change({ hubs })} />
              <Slider label="Gates on roads" value={net.roads} min={0} max={100} step={1} shown={share(net.roads)} onChange={(roads) => change({ roads })} />
              <Slider label="Gates on branches" value={net.branches} min={0} max={100} step={1} shown={share(net.branches)} onChange={(branches) => change({ branches })} />
              <Slider label="Gates alone" value={net.alone} min={0} max={100} step={1} shown={share(net.alone)} onChange={(alone) => change({ alone })} />
              <Slider label="Gates moved by others" value={net.moved} min={0} max={100} step={1} shown={share(net.moved)} onChange={(m) => change({ moved: m })} />
              <Slider label="Domains they were moved to" value={net.domains} min={1} max={LORDS.length} step={1} onChange={(domains) => change({ domains })} />
              <Slider label="Length of a branch" value={net.branch} min={3} max={60} step={1} shown={`${net.branch} gates`} onChange={(branch) => change({ branch })} />
              <Slider label="Between two gates of a branch" value={net.step} min={60} max={1500} step={10} shown={ly(net.step)} onChange={(step) => change({ step })} />
              <Slider label="Keeping to the spiral arms" value={net.arms} min={0} max={1.5} step={0.05} shown={percent(net.arms / 1.5)} onChange={(arms) => change({ arms })} />
              <Slider label="Empty centre" value={net.centre} min={0} max={20_000} step={500} shown={ly(net.centre)} onChange={(centre) => change({ centre })} />
            </>
          )}
          <div className="gx-row">
            <button type="button" onClick={() => change(NET)}>Start over</button>
            <button type="button" onClick={() => void copy('Link', asLink(net, show, toLetters(dialled)))}>Copy the link</button>
            <button type="button" onClick={() => void copy('Notes', notes())}>Copy as notes</button>
          </div>
          <p className="vw-note" role="status">{copied}</p>
        </Group>
      </div>
    </div>
  );
}
