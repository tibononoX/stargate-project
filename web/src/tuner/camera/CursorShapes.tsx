// The mouse drawn over Play in 3D's view (cursor.ts) while the view holds the real one: an arrow, a hand over what can be pressed. Their tips at 0, 0.
// And the mark in the middle of the view through his eyes, at the DHD: a dot, a ring round it over what can be pressed.
export const CursorShapes = () => (
  <>
    <svg className="arrow" width="20" height="26" viewBox="-2 -2 20 26">
      <path d="M0 0V17.4L4.2 13.5L7 20.1L10.3 18.7L7.5 12.2L13 11.9Z" />
    </svg>
    <svg className="hand" width="24" height="28" viewBox="-9 -2 24 28">
      <path d="M-2 1.6C-2 .5-1.1-.4 0-.4S2 .5 2 1.6V9.2C2.2 8.3 5.6 8 5.8 9.9C6.5 8.9 9.2 9.2 9.4 11C10.2 10.2 12.6 10.5 12.6 12.6V17.6C12.6 21.3 10.2 23.6 6.8 23.6H3.4C1 23.6-.6 22.7-1.9 20.7L-6.6 14.3C-7.3 13.3-7 12.1-6 11.6C-5.1 11.1-4.1 11.4-3.4 12.2L-2 13.8Z" />
      <path className="lines" d="M2 9.2V13M5.8 9.9V13.2M9.4 11V13.8" />
    </svg>
    <svg className="mark" width="24" height="24" viewBox="-12 -12 24 24">
      <circle className="edge" r="9" />
      <circle className="ring" r="9" />
      <circle r="2.6" />
    </svg>
  </>
);
