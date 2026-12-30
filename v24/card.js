// Runs the Rattle kernels on the graphics card. This file only wires them up: which buffers they read and write
// and in what order they run. What they compute is in kernels.json, which the build translates from src/*.rs.
export async function makeCard({ more, call, memory, base, canvas, kernels, progress = () => {} }) {
  const adapter = await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' }); if (!adapter) throw new Error('no-webgpu');
  const L = adapter.limits, span = n => call('span', n), still = span(0), end = span(1), skyAt = span(2), pixSize = Math.ceil(span(3) / 16) * 16, bakeSize = span(4), volAt = span(15);
  if (Math.min(L.maxStorageBufferBindingSize, L.maxBufferSize) < Math.max(pixSize, end)) throw new Error('small-buffers');
  const timing = adapter.features.has('timestamp-query');
  const dev = await adapter.requestDevice({ requiredFeatures: timing ? ['timestamp-query'] : [], requiredLimits: { maxStorageBufferBindingSize: L.maxStorageBufferBindingSize, maxBufferSize: L.maxBufferSize } });
  const card = { dev, name: [adapter.info?.vendor, adapter.info?.architecture].filter(Boolean).join(' '), errors: [], ms: {}, total: 0, lost: false, took: {} };
  dev.lost.then(e => { card.lost = true; card.onlost?.(e); });
  dev.onuncapturederror = e => { if (card.errors.length < 20) { card.errors.push(e.error.message); console.error(e.error.message.slice(0, 1500)); } };
  const U = GPUBufferUsage, T = GPUTextureUsage, C = GPUShaderStage;
  const world = dev.createBuffer({ size: end, usage: U.STORAGE | U.COPY_DST }), pix = dev.createBuffer({ size: pixSize, usage: U.STORAGE | U.COPY_SRC | U.COPY_DST });
  const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat(); ctx.configure({ device: dev, format, alphaMode: 'opaque' });

  // Numbers go in and out of kernels as floats or as plain bits, whichever the translator found better.
  const use = (k, ...a) => `${k.entry}(${a.map(([t, x], i) => k.params[i] === 'p' ? `vec2u(${t === 'f' ? `bitcast<u32>(${x})` : x}, 0u)` : t === 'f' && k.params[i] === 'u' ? `bitcast<u32>(${x})` : t === 'u' && k.params[i] === 'f' ? `bitcast<f32>(${x})` : x).join(', ')})`;
  const ro = { buffer: { type: 'read-only-storage' } };
  const layDraw = dev.createBindGroupLayout({ entries: [{ binding: 0, visibility: C.VERTEX | C.FRAGMENT, ...ro }, { binding: 1, visibility: C.FRAGMENT, ...ro }] });
  const layShow = dev.createBindGroupLayout({ entries: [{ binding: 0, visibility: C.FRAGMENT, ...ro }, { binding: 1, visibility: C.FRAGMENT, ...ro }, { binding: 2, visibility: C.FRAGMENT, buffer: { type: 'uniform' } }] });
  const pl = (...g) => dev.createPipelineLayout({ bindGroupLayouts: g }), M = '@group(0) @binding(0) var<storage, read> M: array<vec4u>;\n';
  let done = 0; const jobs = [], job = p => { const t0 = performance.now(); jobs.push(p.then(q => { card.took[q.label] = Math.round(performance.now() - t0); progress(++done, jobs.length); return q; })); return jobs.at(-1); };

  // Kernels that run for each point: [name, turns]
  const work = {}, FULL = ['see', 'coat', 'earth', 'sun', 'soft', 'shine', 'blend', 'calm', 'compose', 'steady', 'develop', 'spot', 'plume', 'shadow', 'glance', 'deep', 'pile', 'peel'], TOLD = ['swap', 'wrap'];
  const ready = list => { for (const [name, turns] of list) {
    const k = kernels['k_' + name], code = `${M}@group(0) @binding(1) var<storage, read_write> P: array<u32>;
${TOLD.includes(name) ? '' : `@group(1) @binding(0) var gtex: texture_2d<f32>;
@group(1) @binding(1) var stex: texture_2d<f32>;`}
fn glow(n: u32, x: u32, y: u32) -> f32 { ${TOLD.includes(name) ? 'return 0.0;' : 'if (n > 3u) { return textureLoad(stex, vec2u(x, y), 0)[n - 4u]; } return textureLoad(gtex, vec2u(x, y), 0)[n];'} }
override N: u32 = 0u;
${k.code}
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) { ${FULL.includes(name) ? `if (id.x >= S${/steady|develop|pile|peel/.test(name) ? 'O' : 'I'}.x || id.y >= S${/steady|develop|pile|peel/.test(name) ? 'O' : 'I'}.y) { return; }` : ''} ${use(k, ['u', '0u'], ['u', '0u'], ['u', 'id.x'], ['u', 'id.y'], ...(TOLD.includes(name) ? [['u', 'TURN.x']] : turns ? [['u', 'N']] : []))}; }
@group(0) @binding(2) var<uniform> SI4: vec4u;
${TOLD.includes(name) ? '@group(1) @binding(0) var<uniform> TURN: vec4u;' : ''} `.replace(/\bSI\.(x|y)/g, (_, c) => `SI4.${c}`).replace(/\bSO\.(x|y)/g, (_, c) => `SI4.${c === 'x' ? 'z' : 'w'}`);
    const m = dev.createShaderModule({ label: name, code }); work[name] = [];
    for (let n = 0; n < (turns || 1); n++) job(dev.createComputePipelineAsync({ label: name + (turns ? n : ''), layout: 'auto', compute: { module: m, entryPoint: 'main', constants: turns ? { N: n } : {} } })).then(p => { work[name][n] = p; });
  } };
  ready([['sky'], ['env'], ['haze'], ['roll', 4], ['see'], ['coat'], ['earth'], ['sun'], ['soft'], ['shine'], ['blend'], ['calm', 3], ['clouds'], ['drift'], ['compose'], ['steady'], ['shrink', 6], ['spread', 5], ['meter'], ['develop'], ['carve'], ['gather']]);
  // Smoke and flames are squares that a drawing pass puts over one another.
  {
    const kv = kernels.v_puff, kf = kernels.s_puff, own = (k, t) => k.code.replace(/\bftou\b/g, 'ftou_' + t).replace(/\b(tri8|sq8|pair16|mulhi|mulhi64)\b/g, '$1_' + t).replace(t === 'f' ? /\b([STCO])\b(?=\[|: array)/g : /\b([STC])\b(?=\[|: array)/g, `$1_${t}`);
    const code = `${M}@group(0) @binding(1) var<storage, read> P: array<u32>;
struct V { @builtin(position) pos: vec4f, @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f }
${own(kv, 'v')}\n${own(kf, 'f')}
@vertex fn vs(@builtin(vertex_index) at: u32, @builtin(instance_index) nth: u32) -> V { ${use(kv, ['u', '0u'], ['u', 'at'], ['u', 'nth'])}; return V(vec4f(O[0], O[1], O[2], O[3]), vec4f(O[4], O[5], O[6], O[7]), vec4f(O[8], O[9], O[10], O[11]), vec4f(O[12], O[13], O[14], O[15])); }
@fragment fn fs(v: V) -> @location(0) vec4f { ${use(kf, ['u', '0u'], ['u', '0u'], ...['v.pos.x', 'v.pos.y', 'v.a.x', 'v.a.y', 'v.a.z', 'v.a.w', 'v.b.x', 'v.b.y', 'v.b.z', 'v.b.w', 'v.c.x', 'v.c.y', 'v.c.z', 'v.c.w'].map(x => ['f', x]))}; return vec4f(O_f[0], O_f[1], O_f[2], O_f[3]); }`;
    const m = dev.createShaderModule({ label: 'puff', code }), over = { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' };
    job(dev.createRenderPipelineAsync({ label: 'puff', layout: pl(layDraw), vertex: { module: m, entryPoint: 'vs' }, fragment: { module: m, entryPoint: 'fs', targets: [{ format: 'rgba16float', blend: { color: over, alpha: over } }] }, primitive: { topology: 'triangle-list' } })).then(p => { work.puff = p; });
  }
  {
    const k = kernels.s_show, m = dev.createShaderModule({ label: 'show', code: `${M}@group(0) @binding(1) var<storage, read> P: array<u32>;\n@group(0) @binding(2) var<uniform> SCALE: vec4f;\n${k.code}\n@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1), 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f { return unpack4x8unorm(${use(k, ['u', '0u'], ['u', '0u'], ['f', 'p.x * SCALE.x'], ['f', 'p.y * SCALE.y'])} | 0xff000000u); }` });
    job(dev.createRenderPipelineAsync({ label: 'show', layout: pl(layShow), vertex: { module: m, entryPoint: 'vs' }, fragment: { module: m, entryPoint: 'fs', targets: [{ format }] }, primitive: { topology: 'triangle-list' } })).then(p => { work.show = p; });
  }
  await Promise.all(jobs);
  // The kernels of the show are only translated once somebody asks for it. `turns` holds what is told to one kernel for
  // each of its turns: how the sorting goes on, and which row of boxes is next.
  const LOG = 17, turns = []; for (let k = 0; k < LOG; k++) for (let j = k; j >= 0; j--) turns.push(j | (j === k ? 32 : 0)); const SORT = turns.length; for (let n = LOG; n >= 0; n--) turns.push(n);
  let told = null; card.flock = { on: false, ready: false, at: 0, each: 24, rays: 0 };
  card.prepare = async (tell = () => {}) => {
    if (card.flock.ready) return; Object.assign(kernels, await more()); progress = (a, b) => tell(a / b); done = 0; jobs.length = 0; ready([['fly'], ['key'], ['swap'], ['lead'], ['wrap'], ['spot'], ['plume'], ['shadow'], ['glance'], ['peel']]); await Promise.all(jobs);
    const b = dev.createBuffer({ size: turns.length * 256, usage: U.UNIFORM | U.COPY_DST }); turns.forEach((n, i) => dev.queue.writeBuffer(b, i * 256, new Uint32Array([n, 0, 0, 0])));
    told = Object.fromEntries(TOLD.map(k => [k, turns.map((_, i) => dev.createBindGroup({ layout: work[k][0].getBindGroupLayout(1), entries: [{ binding: 0, resource: { buffer: b, offset: i * 256, size: 16 } }] }))])); card.flock.ready = true;
  };
  // Following light to the end takes longest to translate, so it comes by itself.
  card.deepen = async () => { if (card.deep || card.deepening) return; card.deepening = true; jobs.length = 0; ready([['deep'], ['pile']]); await Promise.all(jobs); card.deep = true; };
  const [flockAt, swarmAt, boxesAt, leadAt, goalAt] = [64, 68, 69, 70, 71].map(span), BIRD = 32 * span(65);
  card.goals = list => { dev.queue.writeBuffer(pix, flockAt + goalAt, list); dev.queue.writeBuffer(world, swarmAt + goalAt, list); };
  // What rays read of the flock goes over into the world: those of this picture, and the tree with its order.
  const handOver = (e, all) => { for (const [a, n] of all ? [[0, leadAt + BIRD / 8]] : [[(span(72) & 1) * BIRD, BIRD], [boxesAt, leadAt + BIRD / 8 - boxesAt]]) e.copyBufferToBuffer(pix, flockAt + a, world, swarmAt + a, n); };

  const sizes = dev.createBuffer({ size: 16, usage: U.UNIFORM | U.COPY_DST }), scale = dev.createBuffer({ size: 16, usage: U.UNIFORM | U.COPY_DST });
  const groups = new Map(); let W = 0, H = 0, OW = 0, OH = 0, gtex = null, stex = null;
  // Pipelines have layouts of their own, since not every kernel reads every buffer.
  const bind = (p, target = pix) => {
    const key = p.label + (target === pix ? '' : '*'); if (groups.has(key)) return groups.get(key);
    const name = p.label.replace(/\d$/, ''), code = kernels['k_' + name].code, e = []; if (/\bM\[/.test(code)) e.push({ binding: 0, resource: { buffer: world } }); if (/\bP\[/.test(code)) e.push({ binding: 1, resource: { buffer: target } });
    if (FULL.includes(name)) e.push({ binding: 2, resource: { buffer: sizes } });
    const g = [dev.createBindGroup({ layout: p.getBindGroupLayout(0), entries: e })]; if (name === 'compose') g.push(dev.createBindGroup({ layout: p.getBindGroupLayout(1), entries: [{ binding: 0, resource: gtex.createView() }, { binding: 1, resource: stex.createView() }] })); groups.set(key, g); return g;
  };
  const step = (pass, p, x, y, target) => { pass.setPipeline(p); bind(p, target).forEach((g, i) => pass.setBindGroup(i, g)); pass.dispatchWorkgroups(x, y); };
  const turn = (pass, k, i, x, y) => { const p = work[k][0]; pass.setPipeline(p); pass.setBindGroup(0, bind(p)[0]); pass.setBindGroup(1, told[k][i]); pass.dispatchWorkgroups(x, y); };
  // One picture of the flock: all fly on, some turns of sorting, then the boxes from the last row up.
  const swarm = pass => {
    const f = card.flock, all = f.fresh; step(pass, work.fly[0], 64, 32); let left = all ? SORT : f.each; if (all) { f.at = 0; f.fresh = false; }
    while (left > 0) { if (!f.at) step(pass, work.key[0], 64, 32); const n = Math.min(left, SORT - f.at); for (let i = 0; i < n; i++) turn(pass, 'swap', f.at + i, 32, 32); f.at += n; left -= n; if (f.at === SORT) { step(pass, work.lead[0], 64, 32); f.at = 0; if (all) break; } }
    for (let n = LOG; n >= 0; n--) turn(pass, 'wrap', SORT + LOG - n, Math.ceil(Math.min(2 ** n, 512) / 8), Math.ceil(2 ** n / 4096));
  };
  const groupDraw = dev.createBindGroup({ layout: layDraw, entries: [{ binding: 0, resource: { buffer: world } }, { binding: 1, resource: { buffer: pix } }] });
  const groupShow = dev.createBindGroup({ layout: layShow, entries: [{ binding: 0, resource: { buffer: world } }, { binding: 1, resource: { buffer: pix } }, { binding: 2, resource: { buffer: scale } }] });

  // Hands over stretches of memory that have changed: [where, how many bytes].
  card.send = list => { const part = 32 << 20; for (const [at, n] of list) for (let a = 0; a < n; a += part) dev.queue.writeBuffer(world, at + a, memory.buffer, base + at + a, Math.min(part, n - a)); };
  card.settle = async () => {
    // In pieces, since one huge write can stall a browser.
    card.send([[still, skyAt - still]]);
    const bake = dev.createBuffer({ size: Math.ceil(bakeSize / 16) * 16, usage: U.STORAGE | U.COPY_SRC });
    // The carving goes in strips, so that a slow card is not taken for one that hangs.
    const e = dev.createCommandEncoder(); for (const k of ['carve', 'gather']) { const p = e.beginComputePass(); step(p, work[k][0], 256, 130, bake); p.end(); }
    e.copyBufferToBuffer(bake, volAt, world, skyAt, end - skyAt); dev.queue.submit([e.finish()]); await dev.queue.onSubmittedWorkDone(); bake.destroy(); groups.delete('carve*'); groups.delete('gather*');
  };
  const NAMES = ['air', 'sea', 'flock', 'spot', 'shadow', 'glance', 'deep', 'peel', 'see', 'coat', 'sun', 'soft', 'shine', 'calm', 'clouds', 'smoke', 'puff', 'compose', 'steady', 'halo', 'develop', 'show'], N2 = NAMES.length * 2;
  const qs = timing ? dev.createQuerySet({ type: 'timestamp', count: N2 }) : null, qb = timing ? dev.createBuffer({ size: N2 * 8, usage: U.QUERY_RESOLVE | U.COPY_SRC }) : null, spare = []; let made = 0;
  const stamp = n => timing ? { querySet: qs, beginningOfPassWriteIndex: NAMES.indexOf(n) * 2, endOfPassWriteIndex: NAMES.indexOf(n) * 2 + 1 } : undefined;
  let last = []; const note = t => { last.push(t); if (last.length > 9) last.shift(); card.total = [...last].sort((p, q) => p - q)[last.length >> 1]; card.seen = last.length; }; card.forget = () => { last = []; card.seen = 0; };
  card.busy = 0;
  // Looks at w by h points and finishes a picture of ow by oh. Bits of `mode`: 1 forget the last pictures, 2 fewer rays.
  card.draw = (w, h, ow, oh, mode) => {
    if (card.lost) return;
    if (w !== W || h !== H || ow !== OW || oh !== OH) { mode |= ow !== OW || oh !== OH ? 1 : 16; [W, H, OW, OH] = [w, h, ow, oh]; gtex?.destroy(); stex?.destroy(); [gtex, stex] = [[w, h], [(w + 1) >> 1, (h + 1) >> 1]].map(size => dev.createTexture({ size, format: 'rgba16float', usage: T.RENDER_ATTACHMENT | T.TEXTURE_BINDING })); for (const k of [...groups.keys()]) if (k.startsWith('compose')) groups.delete(k); }
    dev.queue.writeBuffer(sizes, 0, new Uint32Array([w, h, ow, oh])); dev.queue.writeBuffer(scale, 0, new Float32Array([ow / canvas.width, oh / canvas.height, 0, 0]));
    const t0 = performance.now(); call('stage', w, h, ow, oh, mode); dev.queue.writeBuffer(world, 0, memory.buffer, base, card.screens ? still : screensAt); card.screens = false; card.cpu = (card.cpu ?? 2) * .9 + (performance.now() - t0) * .1;
    const ran = new Set(['smoke', 'puff', 'show']), e = dev.createCommandEncoder(), g = n => Math.ceil(n / 8), pass = (name, f) => { ran.add(name); const p = e.beginComputePass({ timestampWrites: stamp(name) }); f(p); p.end(); };
    pass('air', p => { step(p, work.sky[0], 24, 16); step(p, work.env[0], 64, 16); step(p, work.haze[0], 6, 4); });
    pass('sea', p => { for (const q of work.roll) step(p, q, 16, 48); });
    const pit = span(21) !== 0, half = n => g((n + 1) >> 1); const many = card.flock.on && card.flock.ready, frozen = card.still && card.deep; if (many) { const all = card.flock.fresh; pass('flock', swarm); handOver(e, all); } pass('see', p => step(p, work.see[0], g(w), g(h))); if (many) pass('spot', p => step(p, work.spot[0], g(w), g(h))); pass('coat', p => { for (const k of many ? ['coat', 'earth', 'plume'] : ['coat', 'earth']) step(p, work[k][0], g(w), g(h)); }); pass('sun', p => step(p, work.sun[0], g(w), g(h))); if (many) pass('shadow', p => step(p, work.shadow[0], g(w), g(h))); if (frozen) pass('deep', p => step(p, work.deep[0], g(w), g(h)));
    else {
      pass('soft', p => step(p, work.soft[0], half(w), half(h))); pass('shine', p => step(p, work.shine[0], half(w), pit ? half(h) : g(h))); if (many) pass('glance', p => step(p, work.glance[0], g(w), g(h)));
      pass('calm', p => { step(p, work.blend[0], g(w), g(h)); for (const q of mode & 2 ? work.calm.slice(0, 1) : work.calm) step(p, q, g(w), g(h)); });
    }
    pass('clouds', p => { step(p, work.clouds[0], g((w + 1) >> 1), g((h + 1) >> 1)); step(p, work.drift[0], g((w + 1) >> 1), g((h + 1) >> 1)); });
    // Balls of smoke come first, and are drawn at half the size.
    { const balls = span(52), draw = (tex, name, from, n) => { const p = e.beginRenderPass({ colorAttachments: [{ view: tex.createView(), loadOp: 'clear', storeOp: 'store', clearValue: [0, 0, 0, 0] }], timestampWrites: stamp(name) }); if (n) { p.setPipeline(work.puff); p.setBindGroup(0, groupDraw); p.draw(6, n, 0, from); } p.end(); }; draw(stex, 'smoke', 0, balls); draw(gtex, 'puff', balls, span(11) - balls); }
    pass('compose', p => step(p, work.compose[0], g(w), g(h)));
    pass('steady', p => step(p, work[frozen ? 'pile' : 'steady'][0], g(ow), g(oh)));
    pass('halo', p => { work.shrink.forEach((q, i) => step(p, q, g(ow >> (i + 1)), g(oh >> (i + 1)))); step(p, work.meter[0], 1, 1); [...work.spread].map((q, i) => [q, i]).reverse().forEach(([q, i]) => step(p, q, g(ow >> (i + 1)), g(oh >> (i + 1)))); });
    pass('develop', p => step(p, work.develop[0], g(ow), g(oh))); if (card.part && card.flock.ready && card.flock.on) pass('peel', p => step(p, work.peel[0], g(ow), g(oh)));
    { const p = e.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }], timestampWrites: stamp('show') }); p.setPipeline(work.show); p.setBindGroup(0, groupShow); p.draw(3); p.end(); }
    let r = null; if (timing) { r = spare.pop() ?? (made < 4 ? (made++, dev.createBuffer({ size: N2 * 8, usage: U.MAP_READ | U.COPY_DST })) : null); if (r) { e.resolveQuerySet(qs, 0, N2, qb, 0); e.copyBufferToBuffer(qb, 0, r, 0, N2 * 8); } }
    dev.queue.submit([e.finish()]); card.busy++; const sent = performance.now();
    dev.queue.onSubmittedWorkDone().then(() => { card.busy--; if (!timing && !card.busy) note(performance.now() - sent); }, () => {});
    if (r) r.mapAsync(GPUMapMode.READ).then(() => { const t = new BigUint64Array(r.getMappedRange()); NAMES.forEach((n, i) => { card.ms[n] = !ran.has(n) ? 0 : Number(t[i * 2 + 1] - t[i * 2]) / 1e6; }); let all = 0; for (const n of NAMES) all += Math.max(0, card.ms[n]); r.unmap(); spare.push(r); if (all > 0 && all < 2000) note(all); }, () => {});
  };
  const screensAt = span(8); card.idle = () => dev.queue.onSubmittedWorkDone();
  card.read = async (at, n) => { const b = dev.createBuffer({ size: n, usage: U.MAP_READ | U.COPY_DST }), e = dev.createCommandEncoder(); e.copyBufferToBuffer(pix, at, b, 0, n); dev.queue.submit([e.finish()]); await b.mapAsync(GPUMapMode.READ); const r = b.getMappedRange().slice(0); b.destroy(); return r; };
  return card;
}
