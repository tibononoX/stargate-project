// A "?" next to a setting's title, its description shown on demand (the owner's request: no text under the
// options): on hover or keyboard focus, or pinned by a click or tap (phones), under the row, as wide as it. A second
// click, Esc or a tap elsewhere closes it (Esc then leaves the settings window open); closed, it stays so until the
// pointer or the focus leaves the "?".
import { useEffect, useId, useRef, useState } from 'react';

/** auto: shown while hovered or focused; open: pinned; shut: hidden until hover and focus leave. */
type Mode = 'auto' | 'open' | 'shut';

export function HelpTip({ label, children }: { label: string; children: React.ReactNode }) {
  const [mode, setMode] = useState<Mode>('auto');
  const id = useId();
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (mode !== 'open') return;
    const away = (e: PointerEvent) => {
      if (!ref.current?.contains(e.target as Node)) setMode('auto');
    };
    document.addEventListener('pointerdown', away);
    return () => document.removeEventListener('pointerdown', away);
  }, [mode]);
  return (
    <span
      ref={ref}
      className={`helpTip ${mode}`}
      onPointerLeave={() => setMode((m) => (m === 'shut' && !ref.current?.contains(document.activeElement) ? 'auto' : m))}
      onBlur={() => setMode((m) => (m === 'shut' ? 'auto' : m))}
      onKeyDown={(e) => {
        // Before the settings window's own Esc (on the window): this one closes the tip only.
        if (e.key !== 'Escape' || mode === 'shut') return;
        e.stopPropagation();
        setMode('shut');
      }}
    >
      <button
        type="button"
        className="helpTipButton"
        aria-label={`About: ${label}`}
        aria-describedby={id}
        aria-expanded={mode === 'open'}
        onClick={(e) => {
          // Inside a label: the tip, not the label's checkbox.
          e.preventDefault();
          setMode((m) => (m === 'open' ? 'shut' : 'open'));
        }}
      >
        ?
      </button>
      <span role="tooltip" id={id} className="helpTipText">
        {children}
      </span>
    </span>
  );
}
