// The biome explorer (BiomeExplorer.tsx: web/land.html in development, /tools/biomes for admins); or, with anything below, the land
// behind the gate on many planets at once, to look at lib/terrain.ts: each biome on a few seeds at an hour of their day, clear weather.
// ?biomes=forest,desert &seeds=1,2,3 &hour=10 &scale=0.33 &weather=fog &gate (the gate in front) &cols=3
// &crop=x,y,w,h (a part of each scene, in the scene's pixels, at the scale) &variant=lava (one variant for all;
// &variants: each biome's every variant in turn instead of the seeds) &gl (drawn by the graphics card, lib/glLand.ts)
// &compare (each scene twice: SVG, then WebGL2; few at a time: a browser keeps about 16 WebGL contexts)
import { BIOMES, VARIANTS, biomeColors, offsetForHour, seededWorld, type Biome, type Environment, type WeatherKind } from '@stargate/shared';
import { createRoot } from 'react-dom/client';
import '../app.css';
import { GateArt } from '../features/gate/GateArt.tsx';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { BiomeExplorer } from './BiomeExplorer.tsx';

const q = new URLSearchParams(location.search);
const biomes = (q.get('biomes')?.split(',') ?? BIOMES) as Biome[];
const seeds = (q.get('seeds') ?? '4242,7,12487').split(',').map(Number);
const hour = Number(q.get('hour') ?? 10);
const scale = Number(q.get('scale') ?? 1 / 3);
const weather = (q.get('weather') ?? 'clear') as WeatherKind;
const gate = q.has('gate') ? { cx: 960, top: 54, size: 650 } : undefined;
const now = Date.now();
const [cx, cy, cw, ch] = (q.get('crop') ?? '0,0,1920,1080').split(',').map(Number) as [number, number, number, number];

function Tile({ biome, seed, variant, gl = false }: { biome: Biome; seed: number; variant?: string; gl?: boolean }) {
  const world = seededWorld(seed, biome);
  const env: Environment = { biome, detail: 1, mount: 'ramp', ...(variant ? { variant } : {}), ...world, day: { ...world.day, offset: offsetForHour(world.day.minutes, hour, now) } };
  return (
    <div style={{ width: cw * scale, height: ch * scale, position: 'relative', overflow: 'hidden' }}>
      <div style={{ transform: `scale(${scale})`, transformOrigin: '0 0', width: 1920, height: 1080, position: 'absolute', left: -cx * scale, top: -cy * scale }}>
        <PlanetScene
          planet={{ seed, colors: { ...biomeColors(env, seed), sky: '#87ceeb' }, alarm: false }}
          environment={env}
          time={now}
          weather={weather}
          frame={{ width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 }}
          gate={gate}
          gl={gl}
        />
        {gate && (
          <div style={{ position: 'absolute', left: gate.cx - gate.size / 2, top: gate.top }}>
            <GateArt size={gate.size} still />
          </div>
        )}
      </div>
      <div style={{ position: 'absolute', left: 6, top: 4, color: '#fff', font: '12px sans-serif', textShadow: '0 0 3px #000' }}>
        {biome} {variant ?? ''} {seed} {gl ? 'webgl2' : ''}
      </div>
    </div>
  );
}

const Sheet = () => (
  <div style={{ display: 'grid', gridTemplateColumns: `repeat(${q.get('cols') ?? seeds.length}, ${cw * scale}px)`, gap: 4 }}>
    {q.has('variants')
      ? biomes.flatMap((biome) => VARIANTS[biome].map((v) => <Tile key={`${biome}-${v}`} biome={biome} seed={seeds[0]!} variant={v} />))
      : biomes.flatMap((biome) => seeds.flatMap((seed) => (q.has('compare') ? [false, true] : [q.has('gl')]).map((gl) => <Tile key={`${biome}-${seed}-${gl}`} biome={biome} seed={seed} variant={q.get('variant') ?? undefined} gl={gl} />)))}
  </div>
);

createRoot(document.getElementById('root')!).render(q.size > 0 ? <Sheet /> : <BiomeExplorer />);
