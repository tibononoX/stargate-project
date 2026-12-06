// A section of settings that opens and closes, left as it was the last time in this browser (lib/sections.ts): the
// planet editor's and the scene viewer's. Sections nest: one inside another starts closed, the main ones open but those
// marked `closed` (the owner's requests, 2026-12-06). A main one with others inside it opens or closes them all at once.
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type MouseEvent, type ReactNode } from 'react';
import { useSectionOpen } from '../lib/sections.ts';
import { HelpTip } from './HelpTip.tsx';

/** What the sections inside a main one tell it: whether each is open, and how to open or close it. */
type Main = { report(id: string, open: boolean, set: (open: boolean) => void): void; leave(id: string): void };
const Inside = createContext<Main | null>(null);
/** Every section open for now, whatever is kept (a search going through them: viewer/find.ts). */
export const AllOpen = createContext(false);

export function Section(props: { id: string; title: string; className: string; /** A main one that starts closed. */ closed?: boolean; /** What it is about, behind a "?". */ tip?: ReactNode; children: ReactNode }) {
  const allOpen = useContext(AllOpen);
  const main = useContext(Inside);
  // (Inside another, kept under an id of its own: what was kept when they all started open is forgotten.)
  const id = main ? `${props.id}:inside` : props.id;
  const [open, setOpen] = useSectionOpen(id, !main && !props.closed);
  useEffect(() => main?.report(id, open, setOpen), [main, id, open, setOpen]);
  useEffect(() => () => main?.leave(id), [main, id]);

  const sets = useRef(new Map<string, (open: boolean) => void>());
  const [inner, setInner] = useState<Record<string, boolean>>({});
  const report = useCallback<Main['report']>((of, state, set) => {
    sets.current.set(of, set);
    setInner((was) => (was[of] === state ? was : { ...was, [of]: state }));
  }, []);
  const leave = useCallback((of: string) => {
    sets.current.delete(of);
    setInner(({ [of]: _gone, ...rest }) => rest);
  }, []);
  const own = useMemo(() => ({ report, leave }), [report, leave]);
  const states = Object.values(inner);
  const all = (to: boolean) => (e: MouseEvent) => {
    // (In the section's title: not a click on it.)
    e.preventDefault();
    if (to) setOpen(true);
    for (const set of [...sets.current.values()]) set(to);
  };

  return (
    <details
      className={props.className}
      open={open || allOpen}
      onToggle={(e) => {
        const now = e.currentTarget.open;
        if (now !== open && !allOpen) setOpen(now);
      }}
    >
      <summary>
        {props.title}
        {props.tip && <HelpTip label={props.title}>{props.tip}</HelpTip>}
        {/* Either, or both while some are open and some closed. */}
        {states.length > 0 && (
          <span className="section-all">
            {(!open || states.includes(false)) && (
              <button type="button" className="link" onClick={all(true)}>
                Open all
              </button>
            )}
            {open && states.includes(true) && (
              <button type="button" className="link" onClick={all(false)}>
                Collapse all
              </button>
            )}
          </span>
        )}
      </summary>
      <div className="section-body">
        <Inside value={main ?? own}>{props.children}</Inside>
      </div>
    </details>
  );
}
