// Loads the Rattle module and its land, and gives the page a way to call it.
export async function load({ dir = 'v7/', progress = () => {} } = {}) {
  const get = async (f, kind) => { const r = await fetch(dir + f); if (!r.ok) throw new Error('missing ' + f); return r[kind](); };
  const [bytes, kernels, land] = await Promise.all([get('ace.wasm', 'arrayBuffer'), get('kernels.json', 'json'), get('land.png', 'blob').then(b => createImageBitmap(b, { colorSpaceConversion: 'none', premultiplyAlpha: 'none' }))]);
  progress('files');
  const x = (await WebAssembly.instantiate(bytes, { env: { panic: i => { throw new Error('rattle panic ' + i); } } })).instance.exports;
  const base = Math.ceil(x.heapBase.value / 4096) * 4096, big = v => BigInt(Math.trunc(v)), size = Number(x.size());
  x.memory.grow(Math.ceil((base + size - x.memory.buffer.byteLength) / 65536) + 1);
  const call = (name, ...a) => Number(x[name](big(base), ...a.map(big)) ?? 0n), at = n => base + call('span', n), memory = x.memory;
  { const c = new OffscreenCanvas(2048, 2048), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(land, 0, 0); new Uint8Array(memory.buffer, at(5), 2048 * 2048 * 4).set(g.getImageData(0, 0, 2048, 2048).data); }
  return { x, base, call, at, memory, kernels, input: new Float32Array(memory.buffer, at(9), 64), report: new Float32Array(memory.buffer, at(10), 1024) };
}
