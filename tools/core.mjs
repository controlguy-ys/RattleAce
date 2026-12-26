// Loads the game without a picture, for tests on the command line.
import fs from 'node:fs';
export async function core(names = false) {
  const x = (await WebAssembly.instantiate(fs.readFileSync('out/ace.wasm'), { env: { panic: i => { throw new Error('rattle panic ' + i); } } })).instance.exports, base = Math.ceil(x.heapBase.value / 4096) * 4096, big = v => BigInt(Math.trunc(v));
  x.memory.grow(Math.ceil((base + Number(x.size()) - x.memory.buffer.byteLength) / 65536) + 1); const call = (n, ...a) => Number(x[n](big(base), ...a.map(big)) ?? 0n), at = n => base + call('span', n);
  const r = fs.readFileSync('out/land.raw'), px = new Uint32Array(x.memory.buffer, at(5), 2048 * 2048); for (let i = 0; i < px.length; i++) px[i] = r[i * 3] | r[i * 3 + 1] << 8 | r[i * 3 + 2] << 16;
  for (let s = 0; ;) { s = call('build', s); if (!s) break; } return { call, at, memory: x.memory, input: new Float32Array(x.memory.buffer, at(9), 64), report: new Float32Array(x.memory.buffer, at(10), 1024) };
}
