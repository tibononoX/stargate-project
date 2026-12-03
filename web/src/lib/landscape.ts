// The planet landscape, as the live app draws it (frontend/src/components/graphics/planets/PlanetBackground.jsx):
// a seeded generator (Park-Miller, seed 0 or less handled the same way) draws two hill lines as CSS
// clip-paths. Same seed, same hills: every existing planet keeps its look.

export class SeededRandom {
  private seed: number;

  constructor(seed: number) {
    this.seed = seed % 2147483647;
    if (this.seed <= 0) this.seed += 2147483646;
  }

  next(): number {
    return (this.seed = (this.seed * 16807) % 2147483647);
  }

  nextInt(min: number, max: number): number {
    return Math.floor((this.next() / 2147483647) * (max - min + 1) + min);
  }
}

/** The live app scales the hill heights below 650 px (with a 638 px reference width). */
function band(width: number, low: number, high: number): [number, number] {
  return width > 650 ? [low, high] : [low * (width / 638), high * (width / 638)];
}

function clipPath(seed: number, step: number, [min, max]: [number, number]): string {
  const random = new SeededRandom(seed);
  const points: { x: number; y: number }[] = [];
  for (let x = 0; x <= 100; x += step) points.push({ x, y: random.nextInt(min, max) });
  points.push({ x: 100, y: 100 }, { x: 0, y: 100 }, { x: 0, y: 5 });
  return `polygon(${points.map((p) => `${p.x}% ${p.y}%`).join(', ')})`;
}

export function frontClipPath(seed: number, viewportWidth: number): string {
  return clipPath(seed, 5, band(viewportWidth, 52, 53));
}

export function midClipPath(seed: number, viewportWidth: number): string {
  return clipPath(seed, 10, band(viewportWidth, 38, 48));
}
