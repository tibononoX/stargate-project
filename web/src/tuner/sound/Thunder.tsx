// The sound tester's thunder: the land round the gate seen from above, a click striking there; each flash's thunder on
// its way to the gate (a dot, at the speed of sound), the storm's own flashes with them; and one strike heard several ways.
import { seededRandom, stormFlashes, type Environment } from '@stargate/shared';
import { useEffect, useRef, useState, type MouseEvent } from 'react';
import { audio } from '../../lib/audio.ts';
import { stormBase, inWater, thunderAir, thunderOf, thunderSpl, thunderThrough, type Conditions, type Thunder } from '../../lib/ambience/score.ts';
import { THUNDER_TUNING, type ThunderTuning } from '../../lib/ambience/thunder.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { cellBreaking } from './cell.ts';
import { Choices, Slider, whenHeard } from './parts.tsx';

const NEAREST = 0.15;
const FARTHEST = 22;
/** Where a distance (km) is on the map, from the gate at its foot: its scale logarithmic (each tenfold as wide). */
const radius = (km: number) => 10 + (88 * Math.log(Math.max(NEAREST, km) / NEAREST)) / Math.log(FARTHEST / NEAREST);
const distanceAt = (r: number) => Math.min(FARTHEST, NEAREST * (FARTHEST / NEAREST) ** Math.max(0, (r - 10) / 88));
/** A pan (-1 to 1: up to 60° either side) and a distance as a point. */
const point = (km: number, pan: number): [number, number] => [100 + radius(km) * Math.sin((pan * Math.PI) / 3), 100 - radius(km) * Math.cos((pan * Math.PI) / 3)];

/** A flash's brightness over its 260 ms (as shared lightning.ts lightningAt has it). */
const flashAt = (dt: number) => (dt >= 0 && dt < 110 ? 1 - dt / 160 : dt >= 170 && dt < 260 ? 0.55 * (1 - (dt - 170) / 90) : 0);

/**
 * One strike heard several ways, to compare (the owner, 2026-12-05: "make the sounds even more precise", "let me try
 * the 4 options on the SAME strike"): the same flash (its channel, strength, rip), a few figures changed.
 */
const WAYS: { label: string; note: string; tuning?: Partial<ThunderTuning>; rate?: number }[] = [
  { label: 'As it is', note: 'as the game plays it' },
  { label: 'Crisper hits', note: "each piece of the channel's sound smeared over a third as long", tuning: { micro: 0.3 } },
  { label: 'Distinct peals', note: 'the pieces across the line of hearing far louder than the rest', tuning: { beam: 3, along: 0.05, micro: 0.5 } },
  { label: 'Sharper placement', note: 'the far ear 14 dB weaker straight to one side (6 in the game)', tuning: { shadow: 14 } },
  { label: 'More detail up top', note: 'rendered at 48 kHz (24 in the game)', rate: 48000 },
  { label: 'All four', note: 'all four together', tuning: { micro: 0.3, beam: 3, along: 0.05, shadow: 14 }, rate: 48000 },
];

type Flash = { id: number; at: number; pan: number; km: number; ground: boolean; delay: number };

export function ThunderTab({ world, env, seed, c }: { world: SoundWorld; env: Environment; seed: number; c: Conditions }) {
  const [kind, setKind] = useState<'ground' | 'cloud' | 'cell'>('ground');
  const [flashes, setFlashes] = useState<Flash[]>([]);
  const [last, setLast] = useState('');
  const sky = useRef<HTMLDivElement>(null);
  const dots = useRef(new Map<number, SVGCircleElement>());
  const now = useRef(flashes);
  now.current = flashes;
  const add = (flash: Flash) => setFlashes((old) => [...old.filter((f) => Date.now() < f.at + f.delay * 1000 + 3000 && f.id !== flash.id), flash].slice(-24));

  // The flashes' light, and each thunder nearing the gate, on the beat.
  useEffect(
    () =>
      onBeat(() => {
        const time = Date.now();
        let light = 0;
        for (const f of now.current) {
          const gone = time - f.at;
          light = Math.max(light, flashAt(gone) * Math.min(1, 3 / f.km));
          const dot = dots.current.get(f.id);
          if (!dot) continue;
          const left = f.km * (1 - gone / 1000 / f.delay);
          const [x, y] = point(Math.max(NEAREST, left), f.pan);
          dot.setAttribute('cx', x.toFixed(2));
          dot.setAttribute('cy', y.toFixed(2));
          dot.style.opacity = left > 0 ? '1' : '0';
        }
        if (sky.current) sky.current.style.opacity = light > 0 ? String(0.1 + 0.55 * light) : '0';
      }, 'sound tester thunder'),
    [],
  );

  // The storm's own flashes, as the scene would show them.
  const speed = Math.round(c.speed);
  useEffect(() => {
    if (c.lightning <= 0) return;
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      const now = Date.now();
      const f = stormFlashes(seed, now + 1, now + 60_000, c.lightning, c.weather.power)[0];
      if (!f) return void (timer = setTimeout(next, 30_000));
      timer = setTimeout(() => {
        if (f.distance <= FARTHEST) add({ id: f.id, at: f.at, pan: Math.max(-0.85, Math.min(0.85, (f.x - 0.5) * 1.6)), km: f.distance, ground: f.ground, delay: (f.distance * 1000) / speed });
        next();
      }, Math.max(0, f.at - now));
    };
    next();
    return () => clearTimeout(timer);
  }, [c.lightning, c.weather.power, seed, speed]);

  const say = (th: Thunder, how: string) => {
    const nearest = th.bolt.kind === 'ground' ? th.distance : Math.hypot(th.distance, th.bolt.cloud);
    const energy = th.bolt.energy ?? 1;
    const through = thunderThrough(world, th);
    setLast(
      `${how}: about ${Math.round(thunderSpl(nearest, thunderAir(env.atmosphere, c.speed)) + 10 * Math.log10(energy))} dB for real, ${(20 * Math.log10(th.level)).toFixed(1)} dB in the game; its energy ×${energy.toFixed(1)}${th.bolt.positive ? ' (a positive one)' : ''}, rip ${(th.bolt.rip ?? 1).toFixed(1)}${
        !through ? '' : through.level <= 0 ? '. Not heard here: the mountain takes it' : `. Here ${(20 * Math.log10(through.level)).toFixed(0)} dB more, its highs to ${Math.round(through.cutoff)} Hz`
      }.`,
    );
  };
  const strike = (km: number, pan: number) =>
    whenHeard(() => {
      const time = Date.now();
      if (kind === 'cell') {
        const struck = cellBreaking(world, env, seed, c, km, pan, time & 0x7fffffff, time);
        struck.forEach(({ after, pan: side, ground, hit }, i) => {
          audio.ambiencePlay(hit);
          setTimeout(() => add({ id: time + i, at: time + after, pan: side, km: hit.thunder.distance, ground, delay: hit.thunder.delay }), after);
        });
        setLast(`A cell breaking out ${km.toFixed(1)} km off: ${struck.length} flashes in ${Math.round(struck.at(-1)!.after / 1000)} s, the first heard after ${struck[0]!.hit.thunder.delay.toFixed(1)} s.`);
        return;
      }
      const thunder = inWater(world, thunderOf(seed, time & 0x7fffffff, km, c.speed, pan, kind, thunderAir(env.atmosphere, c.speed), stormBase(world, c)));
      audio.ambiencePlay({ id: `strike:${time}`, at: time + thunder.delay * 1000, voice: 'thunder', pan, thunder });
      add({ id: time, at: time, pan, km: thunder.distance, ground: kind === 'ground', delay: thunder.delay });
      say(thunder, `${kind === 'ground' ? 'A strike' : 'A flash in the cloud'} ${thunder.distance.toFixed(1)} km off, heard after ${thunder.delay.toFixed(1)} s`);
    });
  const strikeAt = (e: MouseEvent<HTMLButtonElement>) => {
    // (A key press has no place: overhead.)
    if (e.detail === 0) return strike(1, 0);
    const box = e.currentTarget.getBoundingClientRect();
    const x = ((e.clientX - box.left) / box.width) * 200 - 100;
    const y = 100 - ((e.clientY - box.top) / box.height) * 100;
    strike(distanceAt(Math.hypot(x, y)), Math.max(-1, Math.min(1, (Math.atan2(x, y) * 3) / Math.PI)));
  };

  // One flash, kept until another is asked for, played at once.
  const [compared, setCompared] = useState({ km: 0.3, id: 1, pan: 0 });
  const [echo, setEcho] = useState(THUNDER_TUNING.echo);
  const [roll, setRoll] = useState(THUNDER_TUNING.cloud);
  const another = (km = compared.km) => setCompared({ km, id: Date.now() & 0x7fffffff, pan: 1.1 * (seededRandom(Date.now() & 0x7fffffff, 3)() - 0.5) });
  const hear = (way: (typeof WAYS)[number]) =>
    whenHeard(() => {
      const thunder = inWater(world, thunderOf(seed, compared.id, compared.km, c.speed, compared.pan, 'ground', thunderAir(env.atmosphere, c.speed), stormBase(world, c)));
      audio.ambiencePlay({ id: `compare:${Date.now()}`, at: Date.now() + 400, voice: 'thunder', pan: compared.pan, thunder: { ...thunder, tuning: { ...way.tuning, echo, cloud: roll }, ...(way.rate ? { rate: way.rate } : {}) } });
      say(thunder, `${way.label} (${way.note})`);
    });

  return (
    <>
      <h2>Thunder</h2>
      <p className="note">Click where the lightning strikes. The gate is at the bottom; the dot is the sound on its way to you.</p>
      <Choices label="Kind of flash" options={[['ground', 'A strike to the ground'], ['cloud', 'A flash in the cloud'], ['cell', 'A whole cell breaking out']]} value={kind} pick={setKind} />
      <button type="button" className="st-strike" onClick={strikeAt} aria-label="The land round the gate: click to strike there">
        <svg viewBox="0 0 200 100" aria-hidden="true">
          {[0.3, 1, 3, 10].map((km) => (
            <g key={km}>
              <circle cx={100} cy={100} r={radius(km)} fill="none" stroke="rgb(110, 108, 112)" strokeWidth={0.3} strokeDasharray="1.5 1.5" />
              <text x={100} y={99 - radius(km)} fontSize={3.6} textAnchor="middle" fill="rgb(170, 168, 172)">
                {km} km
              </text>
            </g>
          ))}
          <path d="M96 100 a4 4 0 0 1 8 0" fill="none" stroke="rgb(238, 127, 79)" strokeWidth={1.4} />
          {flashes.map((f) => {
            const [x, y] = point(f.km, f.pan);
            return (
              <g key={f.id}>
                {f.ground ? <path d={`M${x + 1} ${y - 6} l-2.4 3.6 h2 l-1.6 3`} fill="none" stroke="rgb(244, 246, 255)" strokeWidth={0.8} /> : <ellipse cx={x} cy={y - 2} rx={4} ry={1.8} fill="rgba(220, 225, 255, 0.5)" />}
                <circle
                  r={1.1}
                  fill="rgb(255, 160, 115)"
                  ref={(dot) => {
                    if (dot) dots.current.set(f.id, dot);
                    else dots.current.delete(f.id);
                  }}
                />
              </g>
            );
          })}
        </svg>
        <div ref={sky} className="st-flash" />
      </button>
      <div className="st-row">
        {[0.3, 1, 3, 8, 15].map((km) => (
          <button key={km} type="button" onClick={() => strike(km, 1.4 * (Math.random() - 0.5))}>
            {km} km
          </button>
        ))}
        <span className="note">{c.lightning > 0 ? "The storm's own flashes show too." : 'No storm over the gate now: only yours.'}</span>
      </div>
      <p className="note">{last}</p>
      <details>
        <summary>One strike, several ways</summary>
        <p className="note">The same flash each time, played at once without its delay; only how it is made changes.</p>
        <div className="st-row">
          <Choices label="Its distance" options={['0.3', '1', '3', '8'].map((km) => [km, `${km} km`] as const)} value={String(compared.km)} pick={(km) => another(Number(km))} />
          <button type="button" onClick={() => another()}>
            Another flash
          </button>
        </div>
        <div className="st-row">
          {WAYS.map((way) => (
            <button key={way.label} type="button" title={way.note} onClick={() => hear(way)}>
              {way.label}
            </button>
          ))}
        </div>
        <Slider label="The land's echo" value={echo} step={0.05} shown={(v) => `${v.toFixed(2)}${v === THUNDER_TUNING.echo ? ' (now)' : ''}`} set={setEcho} />
        <Slider label="Its long roll" value={roll} max={1.5} step={0.05} shown={(v) => `${v.toFixed(2)}${v === THUNDER_TUNING.cloud ? ' (now)' : ''}`} set={setRoll} />
      </details>
    </>
  );
}
