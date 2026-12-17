// Play in 3D in Chromium browsers only (the owner, 2026-12-14: "We're dropping firefox support for now"): Firefox and the browsers made from it (Floorp,
// LibreWolf, Waterfox: all say "Firefox/" in their user agent) get this page in its place, as it starts (cameraMain.tsx), before its planet is made.
/** Whether a browser is Firefox or made from it, by its user agent. (Firefox on an iPhone is Safari's engine, "FxiOS/": not it.) */
export const isFirefox = (agent: string): boolean => /\bFirefox\//.test(agent);

/** The page in Play in 3D's place: what holds, the browsers to open it in, the way back. */
export function NoFirefox() {
  return (
    <main style={{ position: 'fixed', inset: 0, boxSizing: 'border-box', padding: '36vh 24px 0', textAlign: 'center', font: "15px 'Exo 2', sans-serif", color: 'rgb(200, 196, 190)', background: 'rgb(12, 12, 14)' }}>
      <h1 style={{ margin: '0 0 14px', font: "600 22px 'Exo 2', sans-serif", color: 'rgb(232, 228, 220)' }}>Stargate Galaxy doesn't run in Firefox for now</h1>
      <p style={{ margin: '0 0 28px' }}>Open it in a Chromium browser: Chrome, Edge, Brave, Opera or Vivaldi.</p>
      <a href="/" style={{ color: 'rgb(150, 190, 230)' }}>
        Back to the hub
      </a>
    </main>
  );
}
