// The scene viewer's mixer (docs/SOUND_PLAN.md: how each phase of the soundscapes is heard and reviewed): the layers
// playing and their levels, the one-off sounds' tracks (thunder, life's calls) and their loudness as they play, a mute for each, the
// last one-off sounds, and the soundscape's loudness. Read from the
// audio manager twice a second (a readout, not an animation: a timer).
import { useEffect, useState } from 'react';
import { audio } from '../lib/audio.ts';
import type { AmbienceReport } from '../lib/ambience/engine.ts';
import { serverNow } from '../lib/store.ts';

/** The one-off sounds' tracks: their loudness as they play (the layers above show their set level). */
const TRACKS: Record<string, string> = { thunder: 'thunder (its echo with it)', base: "the base's far sounds", life: "life's calls (birds, far animals, alien calls)", ground: "the water's and the ground's events (waves, geysers, the ice, far eruptions)" };

const KINDS: Record<string, string> = { open: 'the open air', undersea: "under the sea (a storm's thunder through the water; its own sounds in phase 4)", cavern: "a cave (a storm's thunder through the rock or its opening; its own sounds in phase 4)", gateRoom: "the SGC's gate room" };

export function AmbienceMixer() {
  const [report, setReport] = useState<AmbienceReport | null>(null);
  const [level, setLevel] = useState<number | null>(null);
  const [muted, setMuted] = useState<Set<string>>(() => new Set());
  useEffect(() => {
    const read = () => {
      setReport(audio.ambienceReport());
      setLevel(audio.ambienceLevel());
    };
    read();
    const timer = setInterval(read, 500);
    return () => clearInterval(timer);
  }, []);
  useEffect(() => audio.setAmbienceMuted(muted), [muted]);
  // Muting is the viewer's alone: the game hears everything.
  useEffect(() => () => audio.setAmbienceMuted([]), []);

  if (!report?.on) return <p className="vw-note">Nothing plays yet: the browser starts the sound at your first click on the page.</p>;
  const now = serverNow();
  const toggle = (id: string) =>
    setMuted((old) => {
      const next = new Set(old);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  return (
    <div className="vw-mixer">
      <p className="vw-note">
        {report.kind ? `Heard as ${KINDS[report.kind] ?? report.kind}. ` : ''}Loudness: {level === null || !Number.isFinite(level) ? 'silent' : `${level.toFixed(1)} dB`} (peak, of full scale).
      </p>
      {report.beds.map((bed) => (
        <label key={bed.id} className="vw-row" style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span style={{ flex: 1 }}>{bed.id}</span>
          <input type="checkbox" checked={!muted.has(bed.id)} onChange={() => toggle(bed.id)} title="Heard (untick to mute it here)" />
          <output>
            {bed.level > 0 ? `${(20 * Math.log10(bed.level)).toFixed(1)} dB` : 'silent'}
            {bed.playing ? '' : ' (not built)'}
          </output>
        </label>
      ))}
      {report.tracks.map((track) => (
        <label key={track.id} className="vw-row" style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span style={{ flex: 1 }}>{TRACKS[track.id]}</span>
          <input type="checkbox" checked={!muted.has(track.id)} onChange={() => toggle(track.id)} title="Heard (untick to mute it here)" />
          <output>{Number.isFinite(track.level) && track.level > -90 ? `${track.level.toFixed(1)} dB now` : 'silent now'}</output>
        </label>
      ))}
      <p className="vw-note">
        {report.hits} one-off sounds so far
        {report.lastHits.length > 0 && `; the last: ${report.lastHits
          .slice(-4)
          .reverse()
          .map((h) => `${h.voice} ${h.at > now ? `in ${Math.round((h.at - now) / 1000)} s` : `${Math.round((now - h.at) / 1000)} s ago`}`)
          .join(', ')}`}
        .
      </p>
    </div>
  );
}
