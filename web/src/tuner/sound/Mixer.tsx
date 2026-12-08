// The sound tester's mixer, always in view: each layer solo, muted, louder or quieter; the one-off sounds as they come,
// to hear again or to flag; and the notes that gather it all, to copy for whoever tunes the game.
import { useEffect, useRef, useState } from 'react';
import { audio } from '../../lib/audio.ts';
import type { AmbienceReport } from '../../lib/ambience/engine.ts';
import type { Hit } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';
import type { Which } from './MixTab.tsx';
import { GAME_MIX, forAll, trimKey, type Mix } from '../../lib/ambience/mix.ts';
import { SaveDefaults } from '../../features/SaveDefaults.tsx';
import { mixLines } from './mix.ts';
import { describeHit, nameOf } from './names.ts';
import { Choices, Slider, dB, whenHeard } from './parts.tsx';

type Heard = { id: string; hit: Hit; name: string; where: string; at: number };

const ago = (ms: number) => (ms < 0 ? `in ${Math.ceil(-ms / 1000)} s` : ms < 1500 ? 'now' : ms < 60_000 ? `${Math.round(ms / 1000)} s ago` : `${Math.round(ms / 60_000)} min ago`);

/** The one-off sounds whose levels can always be set. */
const ALWAYS: readonly string[] = ['wings', 'alarm', 'gust'];

/** The newest few, a startled flock as one of its wings and one of its calls. */
function shortened(heard: readonly Heard[]): Heard[] {
  const flock = (h: Heard) => ['wings', 'alarm'].includes(trimKey(h.hit));
  return heard.filter((h, i) => !flock(h) || !heard.slice(0, i).some((o) => trimKey(o.hit) === trimKey(h.hit) && o.at - h.at < 8000)).slice(0, 5);
}

function Level({ name, value, game, set }: { name: string; value: number; /** What it is in the game. */ game: number; set: (v: number) => void }) {
  return (
    <Slider
      label={value === game ? 'as it is' : <button type="button" className="changed" style={{ padding: '0 6px' }} title="Back to what it is in the game" onClick={() => set(game)}>reset</button>}
      title={`${name}: louder or quieter than in the game`}
      value={value}
      min={-18}
      max={18}
      step={1}
      shown={(v) => (v === 0 ? '0 dB' : dB(v))}
      set={set}
    />
  );
}

export function Mixer({ world, place, name: scene, mix, set, which, hear, changed, flag }: { world: SoundWorld; /** The place's key: another one starts afresh. */ place: string; name: string; mix: Mix; set: (patch: Partial<Mix>) => void; which: Which; hear: (which: Which) => void; /** Whether the mix is not the game's. */ changed: boolean; flag: (what: string) => void }) {
  const [report, setReport] = useState<AmbienceReport | null>(null);
  const [muted, setMuted] = useState<ReadonlySet<string>>(new Set());
  const [solo, setSolo] = useState<string | null>(null);
  const [heard, setHeard] = useState<Heard[]>([]);
  // Each kind of one-off sound heard here, in the order they came (their sliders stay where they are).
  const [kinds, setKinds] = useState<readonly string[]>(ALWAYS);
  // The list as it was when the pointer came over it: its buttons don't move under it.
  const [held, setHeld] = useState<Heard[] | null>(null);
  const here = useRef(world);
  here.current = world;
  useEffect(() => {
    const read = () => {
      const next = audio.ambienceReport();
      setReport(next);
      const hits = next?.lastHits ?? [];
      // The one-off sounds as they come, the newest first (the report keeps the last ten).
      setHeard((old) => {
        const fresh = hits.filter((h) => !old.some((o) => o.id === h.id));
        if (fresh.length === 0) return old;
        return [...fresh.map((h) => ({ id: h.id, hit: h.hit, at: h.at, ...describeHit(h.hit, here.current) })), ...old].sort((a, b) => b.at - a.at).slice(0, 40);
      });
      setKinds((old) => {
        const more = [...new Set(hits.map((h) => trimKey(h.hit)))].filter((key) => key !== 'thunder' && !old.includes(key));
        return more.length > 0 ? [...old, ...more] : old;
      });
    };
    read();
    const timer = setInterval(read, 300);
    return () => clearInterval(timer);
  }, []);
  // Another place: its own sounds.
  useEffect(() => {
    setHeard([]);
    setHeld(null);
    setKinds(ALWAYS);
    setMuted(new Set());
    setSolo(null);
  }, [place]);

  const ids = [...(report?.beds.map((b) => b.id) ?? []), ...(report?.tracks.map((t) => t.id) ?? [])];
  const silent = solo !== null && ids.includes(solo) ? ids.filter((id) => id !== solo) : [...muted];
  const silentKey = silent.join();
  useEffect(() => audio.setAmbienceMuted(silent), [silentKey, report?.on]);
  useEffect(() => () => audio.setAmbienceMuted([]), []);

  const own = (key: string, name: string) => <Level name={name} value={mix.trims[key] ?? 0} game={GAME_MIX.trims[key] ?? 0} set={(v) => set({ trims: { ...mix.trims, [key]: v } })} />;
  const toggle = (id: string) =>
    setMuted((old) => {
      const next = new Set(old);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  const switches = (id: string, name: string) => (
    <>
      <button type="button" className={solo === id ? 'on' : ''} aria-pressed={solo === id} title={`Hear only: ${name}`} aria-label={`Hear only: ${name}`} onClick={() => setSolo(solo === id ? null : id)}>
        S
      </button>
      <button type="button" className={muted.has(id) ? 'on' : ''} aria-pressed={muted.has(id)} title={`Mute: ${name}`} aria-label={`Mute: ${name}`} onClick={() => toggle(id)}>
        M
      </button>
    </>
  );
  const now = Date.now();
  return (
    <>
      <h2>The mixer</h2>
      <p className="note">S: hear only this. M: mute it. The slider makes it louder or quieter here only.</p>
      {changed && <Choices label="Which mix is heard" options={[['mine', 'Hear your mix'], ['game', "Hear the game's"]]} value={which} pick={hear} />}
      {!report?.on && <p>Press Play, or click a scene.</p>}
      {report?.beds.map((bed) => {
        const name = nameOf(bed.id, world);
        return (
          <div key={bed.id} className={`st-layer${silent.includes(bed.id) ? ' quiet' : ''}`}>
            {switches(bed.id, name)}
            <span>{name}</span>
            <output>{bed.level > 0 && bed.playing ? `${(20 * Math.log10(bed.level)).toFixed(0)} dB` : 'too faint'}</output>
            {own(bed.id, name)}
          </div>
        );
      })}
      {report?.tracks.map((track) => (
        <div key={track.id} className={`st-layer${silent.includes(track.id) ? ' quiet' : ''}`}>
          {switches(track.id, nameOf(track.id))}
          <span>{nameOf(track.id)}</span>
          <output>{Number.isFinite(track.level) && track.level > -80 ? `${track.level.toFixed(0)} dB` : 'silent'}</output>
          {track.id === 'thunder' && <Level name="Thunder" value={mix.families.thunder ?? 0} game={GAME_MIX.families.thunder ?? 0} set={(v) => set({ families: { ...mix.families, thunder: v } })} />}
        </div>
      ))}

      <h3>Just heard</h3>
      <div className="st-just" onPointerEnter={() => setHeld(shortened(heard))} onPointerLeave={() => setHeld(null)}>
        {heard.length === 0 && <p className="note">Birds, thunder, waves and the rest appear here as they come.</p>}
        {(held ?? shortened(heard)).map((h) => (
          <div key={h.id} className="st-heard">
            <span>
              {h.name}
              <small>
                {h.where}, {ago(now - h.at)}
              </small>
            </span>
            <button type="button" title="Hear this exact sound again" onClick={() => whenHeard(() => audio.ambiencePlay({ ...h.hit, id: `${h.hit.id}:again${Date.now()}`, at: Date.now() + (h.hit.voice === 'thunder' ? 400 : 50) }))}>
              Again
            </button>
            <button type="button" title="Add this exact sound to your notes" onClick={() => flag(`${h.name} (${h.where}) in "${scene}", seed ${world.seed}, sound ${h.hit.id}`)}>
              Flag
            </button>
          </div>
        ))}
      </div>

      <details open>
        <summary>Their levels</summary>
        {kinds.map((key) => (
          <div key={key} className="st-layer" style={{ gridTemplateColumns: '1fr' }}>
            <span>{nameOf(key, world)}</span>
            {own(key, nameOf(key, world))}
          </div>
        ))}
      </details>
    </>
  );
}

export type Notes = { text: string; flags: string[] };

/** The notes as text: the levels moved, the sounds flagged, what was written, and the place it was heard in. */
export function notesText(place: string, setup: unknown, mix: Mix, notes: Notes, world?: SoundWorld): string {
  const moved = mixLines(mix, (key) => nameOf(key, world));
  return [
    'Sound tester notes',
    ...(notes.text.trim() ? ['', notes.text.trim()] : []),
    ...(moved.length > 0 ? ['', "My mix, against the game's:", ...moved.map((line) => `- ${line}`)] : []),
    ...(notes.flags.length > 0 ? ['', 'Sounds I flagged:', ...notes.flags.map((f) => `- ${f}`)] : []),
    '',
    `Listening to: ${place}`,
    JSON.stringify(setup),
  ].join('\n');
}

export function NotesPanel({ notes, mix, set, copyText, moved, clear, saved }: { notes: Notes; mix: Mix; set: (n: Notes) => void; copyText: () => string; moved: number; clear: () => void; /** The mix is the game's now. */ saved: () => void }) {
  const [said, setSaid] = useState('');
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(copyText());
      setSaid('Copied: paste it to Claude.');
      setTimeout(() => setSaid(''), 6000);
    } catch {
      // (Left there until it is copied.)
      setSaid('The browser would not copy: select the text below.');
    }
  };
  return (
    <>
      <h3>Your notes</h3>
      <textarea placeholder="What sounds wrong, or right?" aria-label="Your notes" value={notes.text} onChange={(e) => set({ ...notes, text: e.target.value })} />
      {notes.flags.map((f, i) => (
        <div key={`${i}:${f}`} className="st-heard" style={{ gridTemplateColumns: 'minmax(0, 1fr) auto' }}>
          <small style={{ overflowWrap: 'anywhere' }}>{f}</small>
          <button type="button" aria-label="Remove this flag" onClick={() => set({ ...notes, flags: notes.flags.filter((_, k) => k !== i) })}>
            Remove
          </button>
        </div>
      ))}
      <div className="st-row">
        <SaveDefaults
          disabled={moved === 0}
          editors={() => ({ mix: forAll(mix) })}
          onSaved={() => {
            Object.assign(GAME_MIX, forAll(mix));
            saved();
          }}
        />
        <button type="button" onClick={() => void copy()}>
          Copy my notes
        </button>
        <button type="button" onClick={clear} disabled={moved === 0 && !notes.text && notes.flags.length === 0}>
          Clear, the game&apos;s mix back
        </button>
      </div>
      <p className="note" role="status">
        {said || (moved > 0 ? `Your mix goes in them: ${moved} thing${moved > 1 ? 's' : ''} moved.` : 'Your mix and the sounds you flag go in them.')}
      </p>
      {said.startsWith('The browser') && <textarea readOnly value={copyText()} aria-label="Your notes, to copy" style={{ minHeight: 160 }} onFocus={(e) => e.target.select()} />}
    </>
  );
}
