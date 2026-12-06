// A section of settings that opens and closes, left as it was the last time in this browser (lib/sections.ts): the
// planet editor's and the scene viewer's. Sections nest: one inside another starts closed (the owner's request,
// 2026-12-06), the others open.
import { createContext, useContext, type ReactNode } from 'react';
import { useSectionOpen } from '../lib/sections.ts';

const Inside = createContext(false);

export function Section(props: { id: string; title: ReactNode; className: string; children: ReactNode }) {
  const inside = useContext(Inside);
  // (Kept under an id of its own: what was kept when they all started open is forgotten.)
  const [open, setOpen] = useSectionOpen(inside ? `${props.id}:inside` : props.id, !inside);
  return (
    <details
      className={props.className}
      open={open}
      onToggle={(e) => {
        const now = e.currentTarget.open;
        if (now !== open) setOpen(now);
      }}
    >
      <summary>{props.title}</summary>
      <div className="section-body">
        <Inside value={true}>{props.children}</Inside>
      </div>
    </details>
  );
}
