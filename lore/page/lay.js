// Where each entry of the net map stands. Those tied together draw near, all push each other away, and each people keeps to its own side; the same lore always gives the same map.

/** nodes: { r, group }, r its size, group which side it keeps to (-1: none); links: [one, other, how much]; gives [x, y] for each, none over another. */
export function lay(nodes, links, groups, wide = 1.75) {
  const n = nodes.length;
  const [x, y, vx, vy] = [0, 1, 2, 3].map(() => new Float64Array(n));
  const far = 17 * Math.sqrt(n);
  const home = (g) => g < 0 ? [0, 0] : [Math.sin((g / groups) * 2 * Math.PI) * far, -Math.cos((g / groups) * 2 * Math.PI) * far];
  const many = new Float64Array(n);
  const r = Float64Array.from(nodes, (o) => o.r);
  for (const [a, b] of links) many[a]++, many[b]++;
  nodes.forEach((o, i) => {
    // (Each begins at its people's place, on a spiral round it, so nothing is left to chance.)
    const [hx, hy] = home(o.group);
    x[i] = hx * 0.7 + Math.cos(i * 2.4) * 5 * Math.sqrt(i + 1);
    y[i] = hy * 0.7 + Math.sin(i * 2.4) * 5 * Math.sqrt(i + 1);
  });
  const ROUNDS = 180;
  for (let t = 0; t < ROUNDS; t++) {
    const heat = (1 - t / ROUNDS) ** 1.5;
    for (let i = 0; i < n; i++) {
      for (let j = i + 1; j < n; j++) {
        const dx = x[i] - x[j];
        const dy = y[i] - y[j];
        const d2 = dx * dx + dy * dy + 1;
        if (d2 > 90000) continue;
        const push = (heat * (1100 + 22 * r[i] * r[j])) / (d2 * Math.sqrt(d2));
        vx[i] += dx * push;
        vy[i] += dy * push;
        vx[j] -= dx * push;
        vy[j] -= dy * push;
      }
      const [hx, hy] = home(nodes[i].group);
      const hold = nodes[i].group < 0 ? 0.015 : 0.08;
      vx[i] += (hx - x[i]) * hold * heat;
      vy[i] += (hy - y[i]) * hold * heat;
    }
    for (const [a, b, much] of links) {
      const dx = x[b] - x[a];
      const dy = y[b] - y[a];
      const d = Math.hypot(dx, dy) || 1;
      const rest = r[a] + r[b] + 26;
      // (One with many ties is drawn by each of them less.)
      const pull = (((d - rest) / d) * heat * Math.min(1.5, 0.6 + 0.1 * much)) / Math.min(many[a], many[b]);
      const share = many[a] / (many[a] + many[b]);
      vx[a] += dx * pull * (1 - share);
      vy[a] += dy * pull * (1 - share);
      vx[b] -= dx * pull * share;
      vy[b] -= dy * pull * share;
    }
    for (let i = 0; i < n; i++) {
      x[i] += vx[i] *= 0.6;
      y[i] += vy[i] *= 0.6;
    }
  }
  spread(x, wide);
  spread(y, 1);
  apart(r, x, y);
  return nodes.map((_, i) => [x[i], y[i]]);
}

/** Spread evenly over the map's width, or its height, the crowded middle more than the thin edges: half as its place was, half by how many stand before it. */
function spread(at, much) {
  const n = at.length;
  const order = [...at.keys()].sort((a, b) => at[a] - at[b]);
  const [least, most] = [at[order[0]], at[order[n - 1]]];
  const size = 46 * Math.sqrt(n) * much;
  order
    .map((i, k) => [i, ((at[i] - least) / (most - least || 1) + k / Math.max(1, n - 1)) / 2 - 0.5])
    .forEach(([i, s]) => (at[i] = s * size));
}

/** Those that still touch are parted, a little more at each round, until none does. */
function apart(r, x, y, gap = 13) {
  const n = r.length;
  for (let t = 0, again = true; again && t < 400; t++) {
    again = false;
    for (let i = 0; i < n; i++)
      for (let j = i + 1; j < n; j++) {
        const least = r[i] + r[j] + gap;
        const dx = x[j] - x[i] || 0.01;
        const dy = y[j] - y[i];
        if (Math.abs(dx) >= least || Math.abs(dy) >= least) continue;
        const d = Math.hypot(dx, dy);
        if (d >= least - 0.01) continue;
        again = true;
        const by = (least - d) / 2 / d;
        x[i] -= dx * by;
        y[i] -= dy * by;
        x[j] += dx * by;
        y[j] += dy * by;
      }
  }
}
