// Stargate Galaxy, the 3D game, at the web app's hands: the server gives its own page at its address (server app.ts serveGalaxy; the game is rust/, its page
// rust/site/page). One comes here only from a link on another site (the browser held the cookie back: asked again from here, it is sent), or where the site
// was built without the game (in development).
export {};

void fetch('/assets/tools/galaxy/index.html', { method: 'HEAD' })
  .then((r) => r.ok, () => false)
  .then((there) => {
    if (there) location.replace(location.pathname + location.search);
    else document.getElementById('root')!.textContent = 'This site was built without Stargate Galaxy (rust/tools/web.mjs).';
  });
