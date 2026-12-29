// Loads the game without a picture, for tests on the command line. SEED=n takes another island, and JET=n another
// aircraft, counted as in src/hangar.rs. With `bare` only the land is made. `like` copies the world of a game that is
// there already, which is much quicker than making it again.
import fs from 'node:fs'; import { wrap } from '../web/v19/core.js';
let mod; export async function core({ seed = +(process.env.SEED ?? 0), jet = +(process.env.JET ?? 3), bare = false, like = null } = {}) {
  mod ??= await WebAssembly.compile(fs.readFileSync(process.env.WASM ?? 'out/ace.wasm')); const x = (await WebAssembly.instantiate(mod, { env: { panic: i => { throw new Error('rattle panic ' + i); } } })).exports, base = Math.ceil(x.heapBase.value / 4096) * 4096;
  x.memory.grow(Math.ceil((base + Number(x.size()) - x.memory.buffer.byteLength) / 65536) + 1);
  let g; const dressed = () => { const call = g.call; g.jet = jet; g.call = (name, ...a) => { if (name === 'start' && call('dress', g.jet, a[0])) for (let s = g.steps.craft; s < g.steps.done;) s = call('build', s); return call(name, ...a); }; return g; };
  if (like) { const from = new Uint8Array(like.memory.buffer), to = new Uint8Array(x.memory.buffer); for (let a = 0; a < from.length; a += 1 << 26) to.set(from.subarray(a, a + (1 << 26)), a); g = wrap(x, base); g.names = like.names; return dressed(); }
  const r = fs.readFileSync('out/land.raw'); g = wrap(x, base, to => { for (let i = 0; i < 2048 * 2048; i++) { to[i * 4] = r[i * 3]; to[i * 4 + 1] = r[i * 3 + 1]; to[i * 4 + 2] = r[i * 3 + 2]; to[i * 4 + 3] = 255; } });
  await g.island(0); g.first = g.chart().famous; if (seed) await g.island(seed); if (bare) return g;
  // WORLD=name flies over a real place that tools/world.mjs has kept.
  if (process.env.WORLD) { const b = fs.readFileSync(`out/worlds/${process.env.WORLD}.bin`), n = b.readUInt32LE(0), h = JSON.parse(b.subarray(4, 4 + n)), mem = new Uint8Array(g.memory.buffer); let o = 4 + n; g.call('real', h.n, h.cold, h.dry * 1000, h.seed); for (const [at, l] of [[g.at(23), 1200], [g.at(5), 16777216], [g.at(38), Math.max(44, h.n * 44)], [g.at(53), h.corners * 8]]) { mem.set(b.subarray(o, o + l), at); o += l; } g.names = h.names; }
  // As the page does it: the types for the mission first, then the mission.
  await g.build(0, 0); dressed(); g.call('start', 9, 0); return g;
}
