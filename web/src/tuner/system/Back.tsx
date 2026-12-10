// The way back from the star system viewer and the 3D planet viewer (the owner's request, 2026-12-09: "buttons to go back one menu, including
// going back to the tool hub"): one menu up, then the hub (/).
export function Back({ up }: { up?: { href: string; label: string } }) {
  return (
    <nav className="sv-back" aria-label="Back">
      {up && (
        <a href={up.href} title={`Back to ${up.label.toLowerCase()}`}>
          ‹ {up.label}
        </a>
      )}
      <a href="/" title="Back to the tools' hub">
        {up ? 'Tools' : '‹ Tools'}
      </a>
    </nav>
  );
}
