// The performance log in Settings > Display (lib/sessionLog.ts, lib/sessionRecorder.ts): off unless the player
// turns it on; while on, what the last second cost and a mark for the moment it slows down; the sessions kept in
// the browser (the last five), each saved as a file to send to the author if the player wishes, or deleted.
import { useEffect, useState } from 'react';
import { clearSessionLog, deleteKeptSession, keptSessions, markSessionLog, saveSessionLog, sessionLogState, subscribeSessionLog } from '../lib/sessionRecorder.ts';
import { CHUNK_SECONDS, LOGS_KEPT } from '../lib/sessionLog.ts';
import type { StoredSession } from '../lib/sessionStore.ts';
import { HelpTip } from './HelpTip.tsx';
import { useStore } from '../lib/store.ts';

const when = (ms: number) => new Date(ms).toLocaleString([], { weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
const hours = (h: number) => `${String(Math.floor(h)).padStart(2, '0')}:${String(Math.floor((h % 1) * 60)).padStart(2, '0')}`;
const length = (seconds: number) =>
  seconds < 60 ? `${seconds} s` : seconds < 3600 ? `${Math.round(seconds / 60)} min` : `${Math.floor(seconds / 3600)} h ${Math.round((seconds % 3600) / 60)} min`;

export function SessionLogPanel() {
  const on = useStore((s) => s.settings.sessionLog);
  const overlay = useStore((s) => s.settings.perfOverlay);
  const setSettings = useStore((s) => s.setSettings);
  const [, setVersion] = useState(0);
  useEffect(() => subscribeSessionLog(() => setVersion((n) => n + 1)), []);
  const [words, setWords] = useState('');
  const [kept, setKept] = useState<StoredSession[]>([]);
  const [busy, setBusy] = useState(false);
  const state = sessionLogState();
  const { last } = state;

  // The sessions kept, again after each change of them and each write of this one; this one first even before
  // its first write.
  const [listed, setListed] = useState(0);
  const relist = () => setListed((n) => n + 1);
  const writes = Math.floor(state.kept / CHUNK_SECONDS);
  useEffect(() => {
    let live = true;
    void keptSessions().then((list) => live && setKept(list));
    return () => {
      live = false;
    };
  }, [listed, on, state.id, writes]);
  const sessions: StoredSession[] =
    state.id !== null && state.since !== null && !kept.some((k) => k.id === state.id)
      ? [{ id: state.id, started: state.since, updated: Date.now(), header: {}, seconds: state.kept, marks: state.marks }, ...kept].slice(0, LOGS_KEPT)
      : kept;

  const act = (job: () => Promise<void> | void) => async () => {
    setBusy(true);
    try {
      await job();
    } finally {
      setBusy(false);
      relist();
    }
  };

  return (
    <div className="form">
      <h2 className="settingsHeading">Performance log</h2>
      <label className="settingsRow">
        <span>
          Record a performance log
          <HelpTip label="Record a performance log">
            To find what slows the game down on your machine: every second, how fast it draws and what that costs, what
            the scene shows, and your browser, screen and device as the browser reports them. No name, email or chat.
            Kept in your browser only, the last {LOGS_KEPT} sessions (two hours each at most), never sent: save one as a
            file to send it to the author if you wish.
          </HelpTip>
        </span>
        <input type="checkbox" checked={on} onChange={(e) => setSettings({ sessionLog: e.target.checked })} />
      </label>
      <label className="settingsRow">
        <span>
          Show a performance overlay{on ? '' : ' (while it records)'}
          <HelpTip label="Show a performance overlay">
            The log&apos;s figures of the last second and a graph of the last minute, in the top left corner instead of
            the frame rate counter, while the log records.
          </HelpTip>
        </span>
        <input type="checkbox" checked={overlay} disabled={!on} onChange={(e) => setSettings({ perfOverlay: e.target.checked })} />
      </label>
      {on &&
        (last ? (
          <dl className="sessionReadout">
            <dt>Frames</dt>
            <dd>
              {last.fps} a second drawn ({last.gap.median} ms apart, worst {last.gap.max}), {last.beats} game beats
            </dd>
            <dt>Page&apos;s work</dt>
            <dd>
              {last.main.mean} ms a frame (95% under {last.main.p95}, worst {last.main.max})
            </dd>
            <dt>Game clock</dt>
            <dd>
              {last.browserAnimations
                ? `the browser runs the ${last.animations.held + last.animations.running} animations, ${last.beatWork} ms/s of its own`
                : `${last.hold} ms/s moving ${last.animations.held + last.animations.running} animations, ${last.beatWork} ms/s of its own`}
            </dd>
            <dt>Scene</dt>
            <dd>
              {last.scene.renders} redraws ({last.scene.ms} ms), {last.nodes} elements, {last.graphicsCard ? `${last.canvases} canvases (the graphics card draws)` : 'drawn by the browser'}
            </dd>
            {last.planet !== null && (
              <>
                <dt>Planet</dt>
                <dd>
                  #{last.planet}
                  {last.hour !== null && `, ${hours(last.hour)} local, sun ${last.sun}° (${last.phase})`}
                  {last.weather && `, ${last.weather.kind}`}
                </dd>
              </>
            )}
          </dl>
        ) : (
          <p className="settingsNote">Starting...</p>
        ))}
      {on && state.since !== null && (
        <>
          <p className="settingsNote">
            This session since {when(state.since)}: {length(state.kept)} recorded.
            {state.marks > 0 && ` ${state.marks} mark${state.marks > 1 ? 's' : ''} set.`}
          </p>
          <div className="row">
            <input type="text" value={words} maxLength={200} placeholder="What you see (optional)" onChange={(e) => setWords(e.target.value)} />
            <button
              type="button"
              onClick={() => {
                markSessionLog(words);
                setWords('');
              }}
            >
              Mark now
            </button>
          </div>
        </>
      )}
      {sessions.length > 0 && (
        <ul className="sessionList">
          {sessions.map((k) => {
            const current = k.id === state.id;
            return (
              <li key={k.id}>
                <span>
                  {when(k.started)}, {length(current ? state.kept : k.seconds)}
                  {current ? ' (this session)' : ''}
                  {(current ? state.marks : k.marks) > 0 && `, ${current ? state.marks : k.marks} mark${(current ? state.marks : k.marks) > 1 ? 's' : ''}`}
                </span>
                <span className="row">
                  <button type="button" disabled={busy} onClick={act(() => saveSessionLog(k.id))}>
                    Save
                  </button>
                  <button type="button" className="link" disabled={busy} onClick={act(() => (current ? clearSessionLog() : deleteKeptSession(k.id)))}>
                    {current ? 'Clear' : 'Delete'}
                  </button>
                </span>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
