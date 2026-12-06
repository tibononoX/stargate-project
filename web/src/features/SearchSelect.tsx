// A dropdown for a long list (the owner's request, 2026-12-06): opened, a search box over it, the list narrowing as one
// types. The arrows move through it, Enter picks, Esc or a click elsewhere closes it (Esc no more than it: not the window
// it is in). The short lists stay the browser's own (features/world/controls.tsx `Pick`).
import { useEffect, useId, useRef, useState } from 'react';
import { finds } from '../lib/find.ts';

/** How many choices make a list long. */
export const LONG_LIST = 12;

export function SearchSelect<T extends string>({ label, value, options, onChange }: { label: string; value: T; options: readonly (readonly [T, string])[]; onChange: (v: T) => void }) {
  const id = useId();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [at, setAt] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const shown = options.filter(([, name]) => finds(query, name));
  const here = Math.min(at, shown.length - 1);

  const start = () => {
    setQuery('');
    setAt(Math.max(0, options.findIndex(([v]) => v === value)));
    setOpen(true);
  };
  const close = () => {
    setOpen(false);
    button.current?.focus();
  };
  const pick = (v: T) => {
    if (v !== value) onChange(v);
    close();
  };
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('pointerdown', away);
    return () => document.removeEventListener('pointerdown', away);
  }, [open]);
  useEffect(() => {
    if (open) list.current?.parentElement?.scrollIntoView({ block: 'nearest' });
  }, [open]);
  useEffect(() => {
    if (open) list.current?.children[here]?.scrollIntoView({ block: 'nearest' });
  }, [open, here, query]);

  return (
    <div ref={box} className="searchSelect">
      <button ref={button} type="button" className="link searchSelectValue" aria-haspopup="listbox" aria-expanded={open} aria-label={`${label}: ${options.find(([v]) => v === value)?.[1] ?? ''}`} onClick={() => (open ? close() : start())}>
        {options.find(([v]) => v === value)?.[1] ?? ''}
      </button>
      {open && (
        <div className="searchSelectList">
          <input
            type="text"
            role="combobox"
            aria-label={`Search: ${label}`}
            aria-expanded
            aria-controls={`${id}-list`}
            aria-activedescendant={here >= 0 ? `${id}-${here}` : undefined}
            placeholder="Search"
            autoFocus
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setAt(0);
            }}
            onKeyDown={(e) => {
              if (e.key === 'ArrowDown' || e.key === 'ArrowUp') setAt(Math.max(0, Math.min(shown.length - 1, here + (e.key === 'ArrowDown' ? 1 : -1))));
              else if (e.key === 'Enter' && shown[here]) pick(shown[here][0]);
              else if (e.key === 'Tab') return setOpen(false);
              else if (e.key === 'Escape') close();
              else if (e.key !== 'Enter') return;
              e.preventDefault();
              e.stopPropagation();
            }}
          />
          <ul ref={list} role="listbox" id={`${id}-list`} aria-label={label}>
            {shown.map(([v, name], i) => (
              <li key={v} id={`${id}-${i}`} role="option" aria-selected={v === value} className={i === here ? 'at' : undefined} onPointerMove={() => i !== here && setAt(i)} onClick={() => pick(v)}>
                {name}
              </li>
            ))}
          </ul>
          {shown.length === 0 && <p>Nothing has that name.</p>}
        </div>
      )}
    </div>
  );
}
