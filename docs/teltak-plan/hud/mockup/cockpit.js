// A stand-in for the Tel'tak's cockpit behind its HUD's mockup, seen from the pilot's seat: a windshield, its post, a desk. Not the game's: that one is being made again, to its right
// size (the owner, 2026-12-27); the HUD needs of it only where the glass is and where the desk begins.
(() => {
  'use strict';
  const { W, H, rgba } = HAND, OUT = [[150, 0], [1452, 0], [1556, 250], [1384, 566], [1130, 598], [470, 598], [206, 566], [34, 250]];
  // The post between its two panes, before the other seat, and its fork; the beams round the glass.
  const POST = [[[1092, 598], [1064, 250], [1092, 250], [1150, 598]], [[1064, 256], [968, 0], [1000, 0], [1092, 250]], [[1064, 252], [1190, 0], [1224, 0], [1092, 256]]];
  const beam = (g, a, b, w0, w1) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]), n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l], p = (q, k) => [q[0] + n[0] * k, q[1] + n[1] * k], f = g.createLinearGradient(...p(a, -w0), ...p(a, w0)); for (const [t, c] of [[0, '#3a2510'], [0.2, '#c08c42'], [0.5, '#8d5f27'], [0.8, '#6d471b'], [1, '#2a190a']]) f.addColorStop(t, c); g.fillStyle = f; poly(g, [p(a, -w0), p(b, -w1), p(b, w1), p(a, w0)]); g.fill(); };
  const poly = (g, p) => { g.beginPath(); p.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.closePath(); };
  let kept = null; const made = (dark) => {
    const c = document.createElement('canvas'); c.width = W * 1.5; c.height = H * 1.5; const g = c.getContext('2d'); g.scale(1.5, 1.5); const k = dark ? 0.42 : 1;
    const wall = g.createRadialGradient(792, 330, 420, 792, 380, 980); wall.addColorStop(0, '#3a3c42'); wall.addColorStop(1, '#0d0d10'); g.fillStyle = wall; g.beginPath(); g.rect(0, 0, W, H); OUT.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.closePath(); g.fill('evenodd');
    for (const [a, b, w] of [[[34, 250], [-60, 300], 13], [[1556, 250], [1650, 300], 13], [[206, 566], [-40, 800], 15], [[1384, 566], [1630, 800], 15]]) beam(g, a, b, w, w * 1.5);
    beam(g, [1121, 598], [1078, 250], 17, 13); beam(g, [1078, 256], [984, -4], 13, 16); beam(g, [1078, 256], [1207, -4], 13, 16); OUT.forEach((q, i) => { if (i !== 0) beam(g, q, OUT[(i + 1) % OUT.length], 11, 11); });
    // The desk: its top, its edge, its lamps, its front in the dark.
    const top = g.createLinearGradient(0, 600, 0, 690); top.addColorStop(0, '#5a5c62'); top.addColorStop(1, '#34363c'); g.fillStyle = top; poly(g, [[420, 604], [1164, 604], [1330, 690], [254, 690]]); g.fill(); g.fillStyle = '#17171a'; poly(g, [[254, 690], [1330, 690], [1322, 712], [262, 712]]); g.fill();
    const front = g.createLinearGradient(0, 712, 0, H); front.addColorStop(0, '#2a1a0c'); front.addColorStop(1, '#0c0704'); g.fillStyle = front; poly(g, [[276, 712], [1308, 712], [1352, H], [232, H]]); g.fill(); g.strokeStyle = 'rgba(170,118,52,.45)'; g.lineWidth = 2; for (let i = 0; i <= 14; i++) { const x = 300 + i * 70.3; g.beginPath(); g.moveTo(x, 726); g.lineTo(792 + (x - 792) * 1.08, H); g.stroke(); }
    if (dark) { g.globalCompositeOperation = 'source-atop'; g.fillStyle = `rgba(3,2,4,${1 - k})`; g.fillRect(0, 0, W, H); g.globalCompositeOperation = 'source-over'; } g.fillStyle = '#ff9a7c'; g.shadowColor = '#ff7d52'; g.shadowBlur = 12; for (let i = 0; i < 5; i++) g.fillRect(346 + i * 212, 697, 44, 8); return c;
  };
  window.COCKPIT = {
    draw: (g, scene) => { const dark = scene === 'space' || scene === 'orbit'; kept ??= [made(false), made(true)]; g.drawImage(kept[dark ? 1 : 0], 0, 0, W, H); },
    // What marks the world shows on the glass alone, not on its post.
    glass: (g) => { g.beginPath(); g.rect(0, 0, W, 0.1); OUT.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.closePath(); g.clip(); void rgba; void POST; },
  };
})();
