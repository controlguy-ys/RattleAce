// Loads the Rattle module and its land, and gives the page a way to call it.
const breathe = () => new Promise(r => { const c = new MessageChannel(); c.port1.onmessage = () => { c.port1.close(); r(); }; c.port2.postMessage(0); });
// What `api_type` in src/main.rs tells of a type, in its order.
const TYPE = ['top', 'load', 'roll', 'angle', 'push', 'short', 'long', 'reach', 'hull', 'seen', 'size', 'light', 'rx', 'rl', 'rt', 'tx', 'tl', 'tt', 'ex', 'el', 'et', 'fx', 'fl', 'ft', 'vl', 'vt', 'wl', 'wt', 'vh', 'vx', 'vy', 'lean', 'fins', 'nose', 'tail', 'px', 'pz', 'pipes', 'flat', 'swing', 'g0x', 'g0z', 'g1x', 'g1z', 'g2x', 'g2z', 'g3x', 'g3z', 'flap', 'ail', 'wy', 'cg'];
// Where things are on the island: `Chart` in src/places.rs.
export function chart(memory, at) {
  const f = new Float32Array(memory.buffer, at, 300), u = new Uint32Array(memory.buffer, at, 2), rows = (a, n, w) => Array.from({ length: n }, (_, i) => [...f.subarray(a + i * w, a + i * w + w)]);
  return { seed: u[0], roads: rows(2, u[1], 4), places: rows(114, 8, 7), famous: rows(170, 16, 3), villages: rows(218, 16, 2), mills: rows(250, 12, 2), cold: f[279], dry: f[280], real: new Uint32Array(memory.buffer, at, 300)[281] };
}
export function wrap(x, base, land) {
  const big = v => BigInt(Math.trunc(v)), call = (name, ...a) => Number(x[name](big(base), ...a.map(big)) ?? 0n), at = n => base + call('span', n), memory = x.memory, span = n => call('span', n), types = new Map();
  const run = async (name, a, from, to, tell) => { let s = from; do { s = call(name, ...a, s); tell?.(s); await breathe(); } while (s && s !== to); };
  const g = { span,
    x, base, call, at, memory, input: new Float32Array(memory.buffer, at(9), 64), report: new Float32Array(memory.buffer, at(10), 1024), chart: () => chart(memory, at(23)),
    type(k) { if (!types.has(k)) types.set(k, Object.fromEntries(TYPE.map((n, i) => [n, (call('type', k, i) | 0) / 1000]))); return types.get(k); },
    // The land of the island with this number, out of the picture of the first one. `build` has to follow.
    async island(seed, tell = () => {}) { land(new Uint8Array(memory.buffer, at(5), 2048 * 2048 * 4)); const n = span(22); if (seed) await run('make', [seed], 0, 0, s => tell((s || n) / n)); else call('make', 0, 0); },
    steps: { first: 0, island: span(34), craft: span(35), done: span(36) }, build: (from, to, tell) => run('build', [], from, to, tell),
    // The stretches of memory that the card has to take over again, once the island or the aircraft have changed.
    shapes: island => [[24, 64, 27], [25, 48, 29], [26, 32, 29]].map(([p, size, m]) => { const from = span(m + (island ? 0 : 1)), to = span(size === 64 ? 20 : 19); return [span(p) + from * size, (to - from) * size]; }), ground: () => [span(31), span(32)],
  };
  return g;
}
export async function load({ dir = 'v24/', progress = () => {} } = {}) {
  const get = async (f, kind) => { const r = await fetch(dir + f); if (!r.ok) throw new Error('missing ' + f); return r[kind](); };
  const [bytes, kernels, land] = await Promise.all([get('ace.wasm', 'arrayBuffer'), get('kernels.json', 'json'), get('land.png', 'blob').then(b => createImageBitmap(b, { colorSpaceConversion: 'none', premultiplyAlpha: 'none' }))]);
  progress('files');
  const x = (await WebAssembly.instantiate(bytes, { env: { panic: i => { throw new Error('rattle panic ' + i); } } })).instance.exports, base = Math.ceil(x.heapBase.value / 4096) * 4096;
  x.memory.grow(Math.ceil((base + Number(x.size()) - x.memory.buffer.byteLength) / 65536) + 1);
  const picture = to => { const c = new OffscreenCanvas(2048, 2048), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(land, 0, 0); to.set(g.getImageData(0, 0, 2048, 2048).data); };
  return Object.assign(wrap(x, base, picture), { kernels, more: () => get('show.json', 'json') });
}
