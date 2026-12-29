// A piece of the earth in place of the island: heights from open elevation tiles, water, towns and houses from tiles
// of OpenStreetMap. Everything is laid into the memory of the game as if it were an island of its own.
const HEIGHTS = (z, x, y) => `https://s3.amazonaws.com/elevation-tiles-prod/terrarium/${z}/${x}/${y}.png`, MAP = 'https://tiles.openfreemap.org/planet';
export const CREDIT = '© OpenStreetMap contributors · OpenMapTiles · OpenFreeMap · Terrain Tiles (Mapzen, AWS)';
const N = 2048, CELL = 24, HIGH = 3700, LOW = 300, REACH = 7168, RAD = Math.PI / 180, clamp = (v, a, b) => Math.max(a, Math.min(b, v)), smooth = (a, b, v) => { const t = clamp((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const breathe = () => new Promise(r => { const c = new MessageChannel(); c.port1.onmessage = () => { c.port1.close(); r(); }; c.port2.postMessage(0); });

// Reads the layers with these names out of a vector tile.
export function layers(buf, want) {
  let p = 0; const out = {}, td = new TextDecoder(), dv = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  const V = () => { let r = 0, s = 1, b; do { b = buf[p++]; r += (b & 127) * s; s *= 128; } while (b & 128); return r; }, text = e => td.decode(buf.subarray(p, e));
  const each = (end, f) => { while (p < end) { const k = V(), t = k & 7, n = Math.floor(k / 8); if (t === 2) { const l = V(), e = p + l; f(n, e); p = e; } else if (t === 0) f(n, 0, V()); else if (t === 5) { f(n, 0, dv.getFloat32(p, true)); p += 4; } else { f(n, 0, dv.getFloat64(p, true)); p += 8; } } };
  each(buf.length, (n, e) => {
    if (n !== 3) return; const from = p, keys = [], vals = [], raw = []; let name = '', extent = 4096; each(e, (n, e) => { if (n === 1) name = text(e); }); if (!want.includes(name)) return; p = from;
    each(e, (n, e, v) => { if (n === 3) keys.push(text(e)); else if (n === 4) { let q; each(e, (n, e, v) => { q = n === 1 ? text(e) : n === 6 ? (v % 2 ? -(v + 1) / 2 : v / 2) : v; }); vals.push(q); } else if (n === 5) extent = v; else if (n === 2) { const f = { tags: [], type: 0, path: [] }; each(e, (n, e, v) => { if (n === 3) f.type = v; else if (n === 2) while (p < e) f.tags.push(V()); else if (n === 4) while (p < e) f.path.push(V()); }); raw.push(f); } });
    out[name] = raw.map(f => {
      const about = {}, parts = []; for (let i = 0; i + 1 < f.tags.length; i += 2) about[keys[f.tags[i]]] = vals[f.tags[i + 1]];
      let x = 0, y = 0, now = null; const q = f.path, un = v => v % 2 ? -(v + 1) / 2 : v / 2; for (let i = 0; i < q.length;) { const c = q[i++], what = c & 7; for (let n = c >> 3; n > 0; n--) { if (what === 7) break; x += un(q[i++]); y += un(q[i++]); if (what === 1) parts.push(now = []); now.push(x / extent, y / extent); } }
      return { about, type: f.type, parts };
    });
  });
  return out;
}
const area = r => { let a = 0; for (let i = 0, j = r.length - 2; i < r.length; j = i, i += 2) a += r[j] * r[i + 1] - r[i] * r[j + 1]; return a / 2; };

// The smallest box around a ring that lies along one of its sides.
export function box(r) {
  const a = Math.abs(area(r)); let best = null;
  for (let i = 0, j = r.length - 2; i < r.length; j = i, i += 2) {
    const dx = r[i] - r[j], dz = r[i + 1] - r[j + 1], l = Math.hypot(dx, dz); if (l < 1.5) continue; const c = dx / l, s = dz / l; let u0 = 1e9, u1 = -1e9, v0 = 1e9, v1 = -1e9;
    for (let k = 0; k < r.length; k += 2) { const u = r[k] * c + r[k + 1] * s, v = r[k + 1] * c - r[k] * s; if (u < u0) u0 = u; if (u > u1) u1 = u; if (v < v0) v0 = v; if (v > v1) v1 = v; }
    const size = (u1 - u0) * (v1 - v0); if (!best || size < best.size) { const u = (u0 + u1) / 2, v = (v0 + v1) / 2; best = { size, x: u * c - v * s, z: u * s + v * c, hx: (u1 - u0) / 2, hz: (v1 - v0) / 2, c, s }; }
  }
  if (!best || a < 12) return null;
  // What is bent or hollow fills less than its box.
  const k = Math.sqrt(clamp(a / best.size, .3, 1)); best.hx *= k; best.hz *= k; best.area = a; return best;
}
// Where metres from the middle of the map are in the tiles, and back.
export function frame(lat, lon) {
  const mx = 111320 * Math.cos(lat * RAD), mz = 110940, edge = 85.05;
  const tile = (x, z, zoom) => { const la = clamp(lat - z / mz, -edge, edge) * RAD, n = 2 ** zoom; return [(lon + x / mx + 180) / 360 * n, (1 - Math.asinh(Math.tan(la)) / Math.PI) / 2 * n]; };
  const back = (u, v, zoom) => { const n = 2 ** zoom, la = Math.atan(Math.sinh(Math.PI * (1 - 2 * v / n))) / RAD; let lo = u / n * 360 - 180 - lon; if (lo > 180) lo -= 360; if (lo < -180) lo += 360; return [lo * mx, (lat - la) * mz]; };
  const range = (half, zoom) => { const [a, b] = tile(-half, -half, zoom), [c, d] = tile(half, half, zoom), l = []; for (let y = Math.max(0, Math.floor(b)); y <= Math.min(2 ** zoom - 1, Math.floor(d)); y++) for (let x = Math.floor(a); x <= Math.floor(c); x++) l.push([x, y]); return l; };
  return { tile, back, range };
}
// A few at a time, and once more what did not come.
async function all(list, job, tell) {
  let next = 0, done = 0; const out = [];
  await Promise.all(Array.from({ length: 10 }, async () => { while (next < list.length) { const k = next++; for (let n = 0; ; n++) { try { out[k] = await job(list[k]); break; } catch (e) { if (n === 2) throw e; await new Promise(r => setTimeout(r, 400 * (n + 1))); } } tell(++done / list.length); } })); return out;
}
const get = async url => { const r = await fetch(url, { signal: AbortSignal.timeout(25000), credentials: 'omit', referrerPolicy: 'no-referrer' }); if (r.status === 404 || r.status === 403 || r.status === 204) return null; if (!r.ok) throw new Error(`${r.status}`); return r; };
export const bitmap = async blob => { const b = await createImageBitmap(blob, { colorSpaceConversion: 'none', premultiplyAlpha: 'none' }), c = new OffscreenCanvas(256, 256), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(b, 0, 0); return g.getImageData(0, 0, 256, 256).data; };

export async function earth(g, { lat, lon }, { tell = () => {}, pixels = bitmap } = {}) {
  const F = frame(lat, lon), half = N / 2 * CELL, wrapped = (x, z) => ((x % 2 ** z) + 2 ** z) % 2 ** z;
  // ---- what has to come
  const plan = await (await get(MAP)).json(), url = plan.tiles[0], tile = async (z, x, y, want) => { const r = await get(url.replace('{z}', z).replace('{x}', wrapped(x, z)).replace('{y}', y)); return r ? layers(new Uint8Array(await r.arrayBuffer()), want) : {}; };
  let a = 0, b = 0, c = 0; const say = () => tell('지형과 건물 받는 중', .55 * (a * .35 + b * .2 + c * .45));
  // Towards the poles the tiles cover less and less, so larger ones do.
  const small = Math.round(Math.log2(Math.cos(lat * RAD))), zh = clamp(12 + Math.min(0, small + (Math.abs(lat) > 58 ? 0 : 1)), 8, 12), zm = clamp(11 + Math.min(0, small + 1), 8, 11), reach = Math.min(REACH, 4 * 40075000 * Math.cos(lat * RAD) / 16384), hs = F.range(half + 60, zh), ms = F.range(half, zm), bs = F.range(reach, 14);
  const [H, M, B] = await Promise.all([
    all(hs, async ([x, y]) => { const r = await get(HEIGHTS(zh, wrapped(x, zh), y)); return r ? pixels(await r.blob()) : null; }, k => { a = k; say(); }),
    all(ms, ([x, y]) => tile(zm, x, y, ['aeroway', 'water', 'landuse', 'landcover', 'place', 'mountain_peak']), k => { b = k; say(); }),
    all(bs, ([x, y]) => tile(14, x, y, ['building']), k => { c = k; say(); }),
  ]);
  if (H.every(q => !q)) throw new Error('no heights here');
  tell('지형 만드는 중', .56); await breathe();

  // ---- water, towns and what grows, painted from the shapes of the map into a picture as large as the land
  const paint = (list, zoom, pick) => {
    const cv = new OffscreenCanvas(N, N), q = cv.getContext('2d', { willReadFrequently: true }); q.fillStyle = '#000'; q.fillRect(0, 0, N, N); q.fillStyle = '#fff';
    list.forEach(([tx, ty], k) => { for (const f of pick(M[k])) { if (f.type !== 3) continue; q.beginPath(); for (const r of f.parts) { for (let i = 0; i < r.length; i += 2) { const [x, z] = F.back(tx + r[i], ty + r[i + 1], zoom); q[i ? 'lineTo' : 'moveTo'](x / CELL + N / 2 + .5, z / CELL + N / 2 + .5); } q.closePath(); } q.fill(); } });
    return q.getImageData(0, 0, N, N).data;
  };
  const kind = (layer, ...classes) => m => (m[layer] ?? []).filter(f => classes.includes(f.about.class));
  const water = paint(ms, zm, m => (m.water ?? []).filter(f => !f.about.intermittent && f.about.brunnel !== 'tunnel')); await breathe();
  const ocean = paint(ms, zm, kind('water', 'ocean')); await breathe();
  const urban = paint(ms, zm, kind('landuse', 'residential', 'commercial', 'industrial', 'retail', 'suburb', 'quarter', 'neighbourhood', 'railway', 'school', 'university', 'hospital', 'stadium', 'military', 'garages')); await breathe();
  const sand = paint(ms, zm, kind('landcover', 'sand', 'rock')), green = paint(ms, zm, kind('landcover', 'wood', 'grass', 'farmland', 'wetland')); await breathe();

  // ---- runways: lines that the edges of tiles have cut are joined again
  let strips = []; M.forEach((m, k) => { for (const f of m.aeroway ?? []) if (f.about.class === 'runway' && f.type === 2) for (const r of f.parts) { const a = F.back(ms[k][0] + r[0], ms[k][1] + r[1], zm), b = F.back(ms[k][0] + r.at(-2), ms[k][1] + r.at(-1), zm), l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l > 40) strips.push({ a, b, l }); } });
  strips.sort((p, q) => q.l - p.l);
  for (let i = 0; i < strips.length; i++) for (let again = true; again;) { again = false; const p = strips[i], u = [(p.b[0] - p.a[0]) / p.l, (p.b[1] - p.a[1]) / p.l], on = e => (e[0] - p.a[0]) * u[0] + (e[1] - p.a[1]) * u[1], off = e => Math.abs((e[1] - p.a[1]) * u[0] - (e[0] - p.a[0]) * u[1]); for (let j = i + 1; j < strips.length; j++) { const q = strips[j]; if (off(q.a) > 26 || off(q.b) > 26) continue; const t = [on(q.a), on(q.b)], lo = Math.min(...t), hi = Math.max(...t); if (lo > p.l + 130 || hi < -130) continue; const s = Math.min(0, lo), e = Math.max(p.l, hi), at = d => [p.a[0] + u[0] * d, p.a[1] + u[1] * d]; strips[i] = { a: at(s), b: at(e), l: e - s }; strips.splice(j, 1); again = true; break; } }
  const field = strips.filter(q => q.l > 650 && [q.a, q.b].every(e => Math.max(Math.abs(e[0]), Math.abs(e[1])) < 21600)).map(q => ({ x: (q.a[0] + q.b[0]) / 2, z: (q.a[1] + q.b[1]) / 2, half: Math.min(q.l, 5600) / 2, s: (q.b[0] - q.a[0]) / q.l, c: -(q.b[1] - q.a[1]) / q.l })).map(q => ({ ...q, score: Math.min(q.half * 2, 2600) - Math.hypot(q.x, q.z) * .06 })).sort((p, q) => q.score - p.score).slice(0, 8);
  // Along the runway and across it, as `within` in src/shade.rs has it.
  const beside = (q, x, z) => [Math.abs((x - q.x) * q.s - (z - q.z) * q.c), Math.abs((x - q.x) * q.c + (z - q.z) * q.s)];

  // ---- houses, each as one box
  const plots = []; let seen = 0;
  for (let k = 0; k < bs.length; k++) {
    const [tx, ty] = bs[k];
    for (const f of B[k].building ?? []) {
      if (f.type !== 3) continue; const tall = Number(f.about.render_height) || 0, base = Number(f.about.render_min_height) || 0; if (base > 12 && tall - base < 25) continue; let sign = 0;
      for (const r of f.parts) {
        if (r.length < 6) continue; const way = Math.sign(area(r)); sign ||= way; if (way !== sign) continue; // a yard
        let cx = 0, cy = 0; for (let i = 0; i < r.length; i += 2) { cx += r[i]; cy += r[i + 1]; } cx /= r.length / 2; cy /= r.length / 2; if (cx < 0 || cy < 0 || cx >= 1 || cy >= 1) continue;
        const m = new Array(r.length); for (let i = 0; i < r.length; i += 2) [m[i], m[i + 1]] = F.back(tx + r[i], ty + r[i + 1], 14);
        const q = box(m); if (!q || Math.abs(q.x) > REACH - 20 || Math.abs(q.z) > REACH - 20 || field.some(e => { const [a, b] = beside(e, q.x, q.z), r = Math.hypot(q.hx, q.hz); return a < e.half + 350 + r && b < 75 + r; })) continue; seen++;
        q.high = clamp(tall > 2 ? tall : 5 + Math.min(9, Math.sqrt(q.area) * .28), 4, 840); plots.push(q);
      }
    }
    if (k % 6 === 5) { tell('건물 줄이는 중', .58 + .10 * k / bs.length); await breathe(); }
  }
  // Not all of them fit. The large ones stay as they are, and small neighbors become one.
  const most = g.span(39), rank = q => q.area * (q.high + 4) / (1 + ((q.x * q.x + q.z * q.z) / 2.5e7)); let list = plots;
  if (plots.length > most) {
    plots.sort((a, b) => rank(b) - rank(a)); const keep = Math.floor(most * .72), cells = new Map();
    for (const q of plots.slice(keep)) { const id = Math.floor(q.x / 52) * 4096 + Math.floor(q.z / 52), e = cells.get(id); if (!e) cells.set(id, { ...q, n: q.area, sx: q.x * q.area, sz: q.z * q.area, sh: q.high * q.area, big: q.area }); else { e.n += q.area; e.sx += q.x * q.area; e.sz += q.z * q.area; e.sh += q.high * q.area; if (q.area > e.big) Object.assign(e, { big: q.area, c: q.c, s: q.s, hx: q.hx, hz: q.hz }); } }
    const joined = [...cells.values()].map(e => { const k = Math.sqrt(Math.min(e.n, 1500) / (4 * e.hx * e.hz)); return { ...e, x: e.sx / e.n, z: e.sz / e.n, high: e.sh / e.n, area: e.n, hx: clamp(e.hx * k, 3, 26), hz: clamp(e.hz * k, 3, 26) }; }).sort((a, b) => rank(b) - rank(a));
    list = plots.slice(0, keep).concat(joined.slice(0, most - keep));
  }
  // Where houses stand there is a town, even when the map does not say so.
  const near = new Float32Array(299 * 299); for (const q of plots) { const i = Math.floor((q.x + REACH) / 48), j = Math.floor((q.z + REACH) / 48); if (i >= 0 && j >= 0 && i < 299 && j < 299) near[j * 299 + i] += q.area / 2304; }
  // Streets and yards between them belong to it too.
  for (const [a, b] of [[1, 299], [299, 1]]) for (let j = 0; j < 299; j++) { const l = new Float32Array(299); for (let i = 0; i < 299; i++) l[i] = near[j * b + i * a]; for (let i = 0; i < 299; i++) { let s = 0; for (let d = -2; d <= 2; d++) s += l[clamp(i + d, 0, 298)]; near[j * b + i * a] = s / 5; } }

  // ---- heights
  const T = new Map(hs.map(([x, y], k) => [x * 65536 + y, H[k]])), at = (px, py) => { const t = T.get((px >> 8) * 65536 + (py >> 8)); if (!t) return 0; const k = ((py & 255) * 256 + (px & 255)) * 4; return t[k] * 256 + t[k + 1] + t[k + 2] / 256 - 32768; };
  const h = new Float32Array(N * N), cols = new Float64Array(N); for (let i = 0; i < N; i++) cols[i] = F.tile((i - N / 2) * CELL, 0, zh)[0] * 256 - .5;
  for (let j = 0; j < N; j++) { const v = F.tile(0, (j - N / 2) * CELL, zh)[1] * 256 - .5, y = Math.floor(v), fy = v - y; for (let i = 0; i < N; i++) { const x = Math.floor(cols[i]), fx = cols[i] - x; h[j * N + i] = (at(x, y) * (1 - fx) + at(x + 1, y) * fx) * (1 - fy) + (at(x, y + 1) * (1 - fx) + at(x + 1, y + 1) * fx) * fy; } if (j % 256 === 255) { tell('지형 만드는 중', .68 + .07 * j / N); await breathe(); } }
  // Far from the sea the land is let down, and mountains too high for the game are made a little lower.
  let low = 1e9, top = -1e9, wet = 0, dry = 0, lush = 0; for (let k = 0; k < N * N; k++) { if (ocean[k * 4] > 127) { wet++; continue; } const q = h[k]; if (q < low) low = q; if (q > top) top = q; if (sand[k * 4] > 127) dry++; if (green[k * 4] > 127) lush++; }
  if (top < low) low = top = 0;
  // One wrong point says nothing about how low the land is. Basins below the sea, far from it, are lifted.
  if (wet <= 400) { const q = new Float32Array(16384); for (let k = 0; k < 16384; k++) q[k] = h[k * 256 + 97]; q.sort(); low = q[24]; }
  const down = wet > 400 || low < 60 && low > -4 ? 0 : low - 25, tight = Math.min(1, 2780 / Math.max(top - down, 1));
  const F0 = new Uint8ClampedArray(N * N), px = new Uint8ClampedArray(g.memory.buffer, g.at(5), N * N * 4);
  for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
    const k = j * N + i, w = water[k * 4] / 255, x = (i - N / 2) * CELL, z = (j - N / 2) * CELL; let y = (h[k] - down) * tight, f = 0;
    // Low water is the sea, which mirrors and has waves. Higher up it is painted.
    if (w > .5 && (ocean[k * 4] > 127 || y < 10)) y = clamp(y - 6, -280, -6); else { y = Math.max(y, 0) + 5; const e = Math.floor((x + REACH) / 48), d = Math.floor((z + REACH) / 48), n = e >= 0 && d >= 0 && e < 299 && d < 299 ? Math.min(1, near[d * 299 + e] * 9) : 0; f = Math.max(150 * Math.max(urban[k * 4] / 255, n), w * 255); }
    h[k] = y; F0[k] = f;
  }
  // An airport lies on one level, and the land around it comes up or down to that.
  const crowd = []; for (const q of field) { const c = crowd.find(c => Math.hypot(c[0].x - q.x, c[0].z - q.z) < 5000); if (c) c.push(q); else crowd.push([q]); }
  for (const c of crowd) {
    const l = []; for (const q of c) for (let t = -1; t <= 1; t += .05) { const i = Math.round((q.x + q.s * q.half * t) / CELL + N / 2), j = Math.round((q.z - q.c * q.half * t) / CELL + N / 2); l.push(h[j * N + i]); } l.sort((a, b) => a - b); const level = Math.max(l[l.length >> 1], 7), far = new Map();
    for (const q of c) { q.level = level; const r = q.half + 700, i0 = Math.max(0, Math.floor((q.x - r) / CELL + N / 2)), i1 = Math.min(N - 1, Math.ceil((q.x + r) / CELL + N / 2)), j0 = Math.max(0, Math.floor((q.z - r) / CELL + N / 2)), j1 = Math.min(N - 1, Math.ceil((q.z + r) / CELL + N / 2)); for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) { const [a, b] = beside(q, (i - N / 2) * CELL, (j - N / 2) * CELL), d = Math.max(a - q.half - 140, b - 110, 0); if (d < 520) { const k = j * N + i; far.set(k, Math.min(far.get(k) ?? 1e9, d)); } } }
    for (const [k, d] of far) { const t = smooth(520, 0, d); if (h[k] < 0 && d > 70) continue; h[k] += (level - h[k]) * t; if (d < 1) F0[k] = 0; }
  }
  for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
    const k = j * N + i, x = (i - N / 2) * CELL, z = (j - N / 2) * CELL; let y = h[k], f = F0[k];
    // The piece ends in the sea.
    const edge = smooth(24300, 22300, Math.max(Math.abs(x), Math.abs(z)) + 260 * Math.sin(x * .0013 + z * .0021)); if (edge < 1) { y = y > 0 ? y * edge - 30 * (1 - edge) : y; f *= edge > .5 ? 1 : 0; }
    h[k] = y; const v = clamp((y + LOW) * (65535 / HIGH), 0, 65535) | 0; px[k * 4] = v >> 8; px[k * 4 + 1] = v & 255; px[k * 4 + 2] = f; px[k * 4 + 3] = 255;
  }
  await breathe();
  const ground = (x, z) => { const u = clamp(x / CELL + N / 2, 0, N - 2), v = clamp(z / CELL + N / 2, 0, N - 2), i = Math.floor(u), j = Math.floor(v), a = u - i, b = v - j, k = j * N + i; return (h[k] * (1 - a) + h[k + 1] * a) * (1 - b) + (h[k + N] * (1 - a) + h[k + N + 1] * a) * b; };
  const out = new Float32Array(g.memory.buffer, g.at(38), most * 8); let n = 0;
  for (const q of list) { const foot = ground(q.x, q.z); let least = foot; for (const [a, b] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) least = Math.min(least, ground(q.x + a * q.hx * q.c - b * q.hz * q.s, q.z + a * q.hx * q.s + b * q.hz * q.c)); if (foot < 0) continue; out.set([q.x, q.z, q.hx, q.hz, q.c, q.s, least - 6, foot + q.high], n++ * 8); }

  // ---- names: peaks and towns, not too close to each other
  const names = []; M.forEach((m, k) => { for (const f of [...m.place ?? [], ...m.mountain_peak ?? []]) { if (f.type !== 1) continue; const [x, z] = F.back(ms[k][0] + f.parts[0][0], ms[k][1] + f.parts[0][1], zm), s = f.about['name:ko'] ?? f.about['name:en'] ?? f.about['name:latin'] ?? f.about.name, ele = f.about.ele; if (!s || Math.max(Math.abs(x), Math.abs(z)) > 21500 || ground(x, z) < 0) continue; const order = { city: 0, town: 2, suburb: 3, borough: 3, village: 4, quarter: 5, neighbourhood: 6 }[f.about.class] ?? (ele !== undefined ? 2.6 - Math.min(1.5, ele / 2000) : 7); if (order < 7) names.push({ s, x: x / 1000, z: z / 1000, order: order + (f.about.rank ?? 10) * .04 }); } });
  names.sort((a, b) => a.order - b.order); const spots = []; for (const q of names) if (spots.length < 16 && spots.every(e => e.s !== q.s && Math.hypot(e.x - q.x, e.z - q.z) > 3.2)) spots.push(q);
  // How far down snow lies here, and whether it is a desert.
  const line = lat < -62 ? -700 : clamp(5300 - Math.max(0, Math.abs(lat) - 18) * 82, -500, 5300), cold = clamp(1400 - (line - down) * tight, -4000, 1700), arid = clamp((dry / Math.max(1, dry + lush) - .35) * 2, 0, 1);
  const seed = 1e6 + (Math.round((lat + 90) * 1e3) * 7919 + Math.round((lon + 180) * 1e3)) % 9e8;
  g.call('real', n, cold, arid * 1000, seed);
  const chart = new Float32Array(g.memory.buffer, g.at(23), 300); spots.forEach((q, k) => chart.set([q.x, q.z, 1.5], 170 + k * 3));
  // One starts towards the lower land.
  field.forEach((q, k) => { const rise = w => { let m = -1e9; for (let d = 300; d < 7000; d += 100) m = Math.max(m, (ground(clamp(q.x + w * q.s * (q.half + d), -24000, 24000), clamp(q.z - w * q.c * (q.half + d), -24000, 24000)) - q.level) / (d + 600)); return m; }, w = rise(1) <= rise(-1) ? 1 : -1; chart.set([q.x / 1000, q.z / 1000, Math.atan2(q.s * w, q.c * w), q.half / 1000, .075, 0, q.level], 114 + k * 7); });
  return { names: spots.map(q => q.s), houses: n, runways: field.length, seen, top: Math.round(top), down: Math.round(down), tight, cold, arid };
}
