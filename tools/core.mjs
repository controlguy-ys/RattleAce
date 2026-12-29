// Loads the game without a picture, for tests on the command line. SEED=n takes another island, and JET=n another
// aircraft, counted as in src/hangar.rs. With `bare` only the land is made.
import fs from 'node:fs'; import { wrap } from '../web/v13/core.js';
export async function core({ seed = +(process.env.SEED ?? 0), jet = +(process.env.JET ?? 3), bare = false } = {}) {
  const x = (await WebAssembly.instantiate(fs.readFileSync('out/ace.wasm'), { env: { panic: i => { throw new Error('rattle panic ' + i); } } })).instance.exports, base = Math.ceil(x.heapBase.value / 4096) * 4096;
  x.memory.grow(Math.ceil((base + Number(x.size()) - x.memory.buffer.byteLength) / 65536) + 1);
  const r = fs.readFileSync('out/land.raw'), g = wrap(x, base, to => { for (let i = 0; i < 2048 * 2048; i++) { to[i * 4] = r[i * 3]; to[i * 4 + 1] = r[i * 3 + 1]; to[i * 4 + 2] = r[i * 3 + 2]; to[i * 4 + 3] = 255; } });
  await g.island(0); g.first = g.chart().famous; if (seed) await g.island(seed); if (bare) return g;
  // WORLD=name flies over a real place that tools/world.mjs has kept.
  if (process.env.WORLD) { const b = fs.readFileSync(`out/worlds/${process.env.WORLD}.bin`), n = b.readUInt32LE(0), h = JSON.parse(b.subarray(4, 4 + n)), mem = new Uint8Array(g.memory.buffer); let o = 4 + n; g.call('real', h.n, h.cold, h.dry * 1000, h.seed); for (const [at, l] of [[g.at(23), 1200], [g.at(5), 16777216], [g.at(38), h.n * 32]]) { mem.set(b.subarray(o, o + l), at); o += l; } g.names = h.names; }
  // As the page does it: the types for the mission first, then the mission.
  await g.build(0, 0); const call = g.call; g.jet = jet; g.call = (name, ...a) => { if (name === 'start' && call('dress', g.jet, a[0])) for (let s = g.steps.craft; s < g.steps.done;) s = call('build', s); return call(name, ...a); }; g.call('start', 9, 0); return g;
}
