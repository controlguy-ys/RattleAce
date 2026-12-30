// A piece of the earth in place of the island: heights from open elevation tiles, water, towns and houses from tiles
// of OpenStreetMap. Everything is laid into the memory of the game as if it were an island of its own.
import { spans, tower, towers } from './works.js';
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
  best.area = a; return best;
}
// The outline of a house without corners that stand out by less than `least` metres, going round as `ring` in src/town.rs does.
export function outline(m, least) {
  const p = []; for (let i = 0; i < m.length; i += 2) if (!p.length || Math.hypot(m[i] - p.at(-1)[0], m[i + 1] - p.at(-1)[1]) > .3) p.push([m[i], m[i + 1]]); if (p.length > 1 && Math.hypot(p[0][0] - p.at(-1)[0], p[0][1] - p.at(-1)[1]) < .3) p.pop();
  const out = i => { const n = p.length, a = p[(i + n - 1) % n], b = p[i], c = p[(i + 1) % n], l = Math.hypot(c[0] - a[0], c[1] - a[1]) || 1e-9; return Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / l; };
  while (p.length > 4) { let best = p.length > 28 ? 1e9 : least, at = -1; for (let i = 0; i < p.length; i++) { const d = out(i); if (d < best) { best = d; at = i; } } if (at < 0) break; p.splice(at, 1); }
  let a = 0; for (let i = 0, j = p.length - 1; i < p.length; j = i++) a += p[j][0] * p[i][1] - p[i][0] * p[j][1]; if (a > 0) p.reverse(); return p;
}
const NAMED = { white: 0xe8e8e4, black: 0x1c1c1e, gray: 0x808080, grey: 0x808080, silver: 0xb8bcc0, beige: 0xcfc4ab, brown: 0x6e4a34, red: 0x9a3a2c, maroon: 0x5c2622, tan: 0xbfa27c, yellow: 0xd0b24a, orange: 0xc0702e, blue: 0x3c5c8c, green: 0x4c7050, teal: 0x2f6a6a, navy: 0x26304a };
// A color of the map as a number, kept away from white and from what glares, or nought.
export const ink = s => { const q = /^#([0-9a-f]{6})$/i.exec(s ?? ''), w = /^#([0-9a-f])([0-9a-f])([0-9a-f])$/i.exec(s ?? ''); let c = q ? parseInt(q[1], 16) : w ? parseInt(w[1] + w[1] + w[2] + w[2] + w[3] + w[3], 16) : NAMED[String(s ?? '').toLowerCase().replace(/^(light|dark)/, '')] ?? 0; if (!c) return 0; const [r, g, b] = [c >> 16, c >> 8 & 255, c & 255], m = (r + g + b) / 3, f = v => Math.round(clamp((m + (v - m) * .8) * .84 + 14, 24, 222)); return f(r) << 16 | f(g) << 8 | f(b); };
// The paint of high flats, in the colors that they have in the east.
const FLATS = [0xd9d3c6, 0xcfc9bd, 0xe0dcd3, 0xc9c5bc, 0xd4cbb8, 0xc4c6c6];
// Heights that nobody has entered, made up from the size of a house, its shape, and what is known of those around it.
export function guess(plots, lat, lon) {
  const cells = new Map(), key = (x, z) => Math.floor(x / 260) * 4096 + Math.floor(z / 260); for (const q of plots) if (q.known && q.base === 0 && q.high > 6 && q.high < 160) { const k = key(q.x, q.z), l = cells.get(k); if (l) l.push(q.high); else cells.set(k, [q.high]); }
  const dense = new Map(); for (const q of plots) { const k = key(q.x, q.z); dense.set(k, (dense.get(k) ?? 0) + q.area); }
  const around = (x, z) => { const l = []; for (const a of [-260, 0, 260]) for (const b of [-260, 0, 260]) { const c = cells.get(key(x + a, z + b)); if (c) l.push(...c); } if (l.length < 4) return 0; l.sort((p, q) => p - q); return l[l.length >> 1]; }, memo = new Map(), mid = (x, z) => { const k = key(x, z); if (!memo.has(k)) memo.set(k, around(x, z)); return memo.get(k); };
  // Rows of high flats, as they stand in the cities of east Asia.
  const east = lat > 18 && lat < 46 && lon > 100 && lon < 146;
  for (const q of plots) {
    if (q.known) continue; const luck = (a => a - Math.floor(a))(Math.sin(q.x * 12.9898 + q.z * 78.233) * 43758.5453), full = Math.min(1, (dense.get(key(q.x, q.z)) ?? 0) / 24000), long = Math.max(q.hx, q.hz) * 2, wide = Math.min(q.hx, q.hz) * 2, near = mid(q.x, q.z);
    let h = q.area < 60 ? 3.2 + 3 * luck : q.area < 150 ? 5.5 + 6 * luck * (.4 + full) : q.area < 400 ? 7 + 13 * luck * (.35 + full) : q.area < 1500 ? 9 + 20 * luck * (.4 + full) : 9 + 14 * luck;
    if (long > 34 && wide > 8 && wide < 22 && long / wide > 2.6) { h = east ? 34 + 34 * luck : 13 + 12 * luck; if (east && !q.ink) q.ink = FLATS[Math.floor(luck * 97) % FLATS.length]; } if (near && q.area > 110) h = h * .55 + near * (.75 + .5 * luck) * .45; q.high = Math.max(3, h);
  }
}
// Many a famous house is drawn twice: once as a whole, as high as its needle, and once part by part. The whole would hide
// the parts, so it goes, or is cut down to where they begin when they do not cover its foot.
export function husks(plots) {
  const cells = new Map(), key = (x, z) => Math.floor(x / 64) * 4096 + Math.floor(z / 64), same = new Set(); plots = plots.filter(q => { const k = `${q.x.toFixed(1)} ${q.z.toFixed(1)} ${q.area.toFixed(0)} ${q.base} ${q.high}`; return !same.has(k) && same.add(k); }); for (const q of plots) { const k = key(q.x, q.z), l = cells.get(k); if (l) l.push(q); else cells.set(k, [q]); }
  const inside = (m, x, z) => { let on = false; for (let i = 0, j = m.length - 2; i < m.length; j = i, i += 2) if (m[i + 1] > z !== m[j + 1] > z && x < (m[j] - m[i]) * (z - m[i + 1]) / (m[j + 1] - m[i + 1]) + m[i]) on = !on; return on; };
  return plots.filter(q => {
    if (q.base > 0 || !q.known || q.high < 25 || q.area < 120) return true; const r = Math.hypot(q.hx, q.hz); let n = 0, low = 0, top = 0, least = 1e9;
    for (let a = Math.floor((q.x - r) / 64); a <= Math.floor((q.x + r) / 64); a++) for (let b = Math.floor((q.z - r) / 64); b <= Math.floor((q.z + r) / 64); b++) for (const p of cells.get(a * 4096 + b) ?? []) { if (p === q || p.area > .95 * q.area || !p.known || !inside(q.ring, p.x, p.z)) continue; n++; top = Math.max(top, p.high); if (p.base < 4) low += p.area; else least = Math.min(least, p.base); }
    if (n < 2 || least > 1e8 || top < .85 * q.high || top > 1.04 * q.high) return true; if (low > .4 * q.area) return false; q.high = Math.max(6, Math.min(q.high, least)); return true;
  });
}
// Some tiles of heights hold single points, or rows of them, that are hundreds of metres off, mostly along cliffs. A point that is far from
// what lies around it, farther than that differs in itself, takes the middle of its neighbors. Three times, as such points stand together.
export function calm(t) {
  const H = k => t[k * 4] * 256 + t[k * 4 + 1] + t[k * 4 + 2] / 256 - 32768, near = [-257, -256, -255, -1, 1, 255, 256, 257], l = new Float64Array(8);
  for (let n = 0; n < 3; n++) for (let j = 1; j < 255; j++) for (let i = 1; i < 255; i++) { const k = j * 256 + i, v = H(k); if (Math.abs(v - (H(k - 1) + H(k + 1)) / 2) < 40 && Math.abs(v - (H(k - 256) + H(k + 256)) / 2) < 40) continue; for (let e = 0; e < 8; e++) l[e] = H(k + near[e]); l.sort(); const mid = (l[3] + l[4]) / 2; if (Math.abs(v - mid) < 45 + 1.3 * (l[5] - l[2])) continue; const w = Math.max(0, mid + 32768); t[k * 4] = w >> 8; t[k * 4 + 1] = w & 255; t[k * 4 + 2] = (w - Math.floor(w)) * 256; }
  return t;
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

// Roads by what they are: how wide, and what the card takes them for. The large ones get lanes.
const ROADS = { motorway: [15, 8], trunk: [14, 8], primary: [13, 8], secondary: [10.5, 7], tertiary: [8.5, 7], busway: [7, 7], minor: [6, 6], service: [4.2, 6], raceway: [11, 7], rail: [4.6, 5] }, DECKS = 5200, FACES = 560000, SQ = 4096, FINE = 2 * REACH / SQ;
// What is mown. The rest of what the map calls grass is land as nature has it, and what it calls parks are whole mountains.
const LAWNS = new Set(['park', 'garden', 'grass', 'golf_course', 'village_green', 'recreation_ground', 'allotments', 'flowerbed', 'shrubbery']);
// The streets of the town, its parks and pitches, as one byte for every three and a half metres: how far inside a road a place
// is in the upper half, and in the lower what lies there; the large roads tell how near their middle it is.
async function streets(g, B, bs, F, flying, town, tell) {
  const to = new Uint8Array(g.memory.buffer, g.at(57), SQ * SQ), H = SQ / 2, on = v => (v + REACH) / FINE;
  const L = B.map((m, k) => { const [tx, ty] = bs[k], a = F.back(tx, ty, 14), b = F.back(tx + 1, ty + 1, 14); return { m, tx, ty, box: [a[0], a[1], b[0], b[1]].map(on) }; });
  // ---- what lies there, painted in four parts
  const lands = new OffscreenCanvas(H, H).getContext('2d', { willReadFrequently: true });
  for (let part = 0; part < 4; part++) {
    const [i0, j0] = [(part & 1) * H, (part >> 1) * H], near = L.filter(({ box: [a, b, c, d] }) => c > i0 - 20 && a < i0 + H + 20 && d > j0 - 20 && b < j0 + H + 20);
    lands.globalCompositeOperation = 'source-over'; lands.fillStyle = '#000'; lands.fillRect(0, 0, H, H); lands.globalCompositeOperation = 'lighten';
    const fill = (color, pick) => { lands.fillStyle = color; for (const { m, tx, ty } of near) for (const f of pick(m)) { if (f.type !== 3) continue; const p = new Path2D(); for (const r of f.parts) { for (let i = 0; i < r.length; i += 2) { const [x, z] = F.back(tx + r[i], ty + r[i + 1], 14); p[i ? 'lineTo' : 'moveTo'](on(x) - i0, on(z) - j0); } p.closePath(); } lands.fill(p, 'evenodd'); } };
    fill('#f00', m => [...(m.landcover ?? []).filter(f => LAWNS.has(f.about.subclass)), ...(m.landuse ?? []).filter(f => f.about.class === 'cemetery')]); fill('#0f0', m => (m.landcover ?? []).filter(f => f.about.class === 'wood')); fill('#00f', m => (m.landuse ?? []).filter(f => ['pitch', 'track', 'playground'].includes(f.about.class)));
    const b = lands.getImageData(0, 0, H, H).data;
    for (let j = 0; j < H; j++) for (let i = 0, k = j * H * 4, o = (j + j0) * SQ + i0, bare = 0; i < H; i++, k += 4, o++) { if (!(i & 31)) bare = town((i + i0) * FINE - REACH, (j + j0) * FINE - REACH) ? 4 : 0; to[o] = b[k + 2] > 127 ? 3 : b[k + 1] > 127 ? 2 : b[k] > 127 ? 1 : bare; }
    tell('길 그리는 중', .69 + part * .015); await breathe();
  }
  // ---- roads over it: every point near a piece of road learns how far from its middle it is. A canvas takes seconds for this
  const lay = (ax, az, bx, bz, w, kind) => {
    const r = (w + 6.5) / 2 / FINE, dx = bx - ax, dz = bz - az, l = dx * dx + dz * dz, j1 = Math.min(SQ - 1, Math.floor(Math.max(az, bz) + r - .5)), lo = Math.min(ax, bx) - r, hi = Math.max(ax, bx) + r, wide = Math.abs(dz) > 1e-6 ? r * Math.sqrt(l) / Math.abs(dz) : 1e9;
    for (let j = Math.max(0, Math.ceil(Math.min(az, bz) - r - .5)); j <= j1; j++) {
      const v = j + .5 - az, mid = wide < 1e9 ? ax + v * dx / dz : ax, i1 = Math.min(SQ - 1, Math.floor(Math.min(hi, mid + wide) - .5));
      for (let i = Math.max(0, Math.ceil(Math.max(lo, mid - wide) - .5)); i <= i1; i++) {
        const u = i + .5 - ax, s = l ? Math.min(1, Math.max(0, (u * dx + v * dz) / l)) : 0, d = Math.sqrt((u - s * dx) ** 2 + (v - s * dz) ** 2); if (d > r) continue;
        const o = j * SQ + i, was = to[o], e = Math.min(15, Math.max(0, Math.floor((.03 + (w + 6 - 2 * d * FINE) * .0733) * 16))), low = kind === 8 ? 8 + Math.min(7, Math.max(0, Math.floor(7.6 * (1 - 2 * d * FINE / w)))) : kind; to[o] = Math.max(was >> 4, e) << 4 | Math.max(was & 15, low);
      }
    }
  };
  for (const { m, tx, ty } of L) for (const f of m.transportation ?? []) {
    const q = ROADS[f.about.class]; if (!q || f.type !== 2 || f.about.brunnel === 'tunnel' || flying.has(f) || f.about.class === 'rail' && f.about.service) continue; const w = q[0] * (f.about.ramp ? .55 : 1);
    for (const r of f.parts) for (let i = 0, a; i < r.length; i += 2) { const b = F.back(tx + r[i], ty + r[i + 1], 14).map(on); if (a) lay(a[0], a[1], b[0], b[1], w, q[1]); a = b; }
  }
  tell('길 그리는 중', .75); await breathe();
}
// Bridges and roads on stilts: pieces that the edges of tiles have cut are joined, and each rises from its ends.
function bridges(B, bs, F, room) {
  // Tiles reach a little over their edges. Cut at the edge itself, two pieces meet in one point, however far apart their corners are.
  const cut = r => {
    const out = []; let p = null;
    for (let i = 2; i < r.length; i += 2) {
      const x = r[i - 2], y = r[i - 1], dx = r[i] - x, dy = r[i + 1] - y; let s = 0, e = 1;
      for (const [o, d] of [[x, dx], [y, dy]]) { if (Math.abs(d) < 1e-12) { if (o < 0 || o > 1) e = -1; continue; } const u = -o / d, v = (1 - o) / d; s = Math.max(s, Math.min(u, v)); e = Math.min(e, Math.max(u, v)); }
      if (e <= s) { p = null; continue; } if (!p || s > 0) out.push(p = [[x + dx * s, y + dy * s]]); p.push([x + dx * e, y + dy * e]); if (e < 1) p = null;
    }
    return out;
  };
  const lines = []; B.forEach((m, k) => { for (const f of m.transportation ?? []) { const q = ROADS[f.about.class]; if (!q || f.type !== 2 || f.about.brunnel !== 'bridge' || f.about.class === 'service') continue; for (const r of f.parts) for (const c of cut(r)) lines.push({ p: c.map(([x, y]) => F.back(bs[k][0] + x, bs[k][1] + y, 14)), wide: q[0] * (f.about.ramp ? .6 : 1) + 1.5, rail: f.about.class === 'rail', of: [f] }); } });
  const gap = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
  for (let i = 0; i < lines.length; i++) for (let again = true; again;) {
    again = false; const a = lines[i]; if (!a) break;
    for (let j = i + 1; j < lines.length; j++) {
      const b = lines[j]; if (!b || Math.abs(a.wide - b.wide) > 4 || a.rail !== b.rail) continue; const [s, e, u, v] = [a.p[0], a.p.at(-1), b.p[0], b.p.at(-1)];
      // Two lanes that meet at the end of a bridge are not one that turns back.
      const [s2, e2, u2, v2] = [a.p[1], a.p.at(-2), b.p[1], b.p.at(-2)], on = (a, m, n, b) => gap(m, n) < 4 && (m[0] - a[0]) * (b[0] - n[0]) + (m[1] - a[1]) * (b[1] - n[1]) > 0;
      if (on(e2, e, u, u2)) a.p.push(...b.p.slice(1)); else if (on(e2, e, v, v2)) a.p.push(...b.p.reverse().slice(1)); else if (on(v2, v, s, s2)) a.p.unshift(...b.p.slice(0, -1)); else if (on(u2, u, s, s2)) a.p.unshift(...b.p.reverse().slice(0, -1)); else continue;
      a.of.push(...b.of); lines[j] = null; again = true;
    }
  }
  // The longest and widest are built as long as there is room. The others stay roads on the ground.
  const list = [], flying = new Set(); for (const l of lines) { if (!l) continue; l.long = 0; l.count = 0; for (let i = 1; i < l.p.length; i++) { const d = gap(l.p[i - 1], l.p[i]); l.long += d; l.count += Math.max(1, Math.ceil(d / 55)); } if (l.long > 38) list.push(l); }
  list.sort((a, b) => b.long * b.wide - a.long * a.wide); const out = []; for (const l of list) if (l.count <= room) { room -= l.count; out.push(l); for (const f of l.of) flying.add(f); }
  return { list: out, flying };
}
// Great deserts, south and north, west and east. The map says little of them, so that what it does not call green is dry there.
const DESERTS = [[14, 31.5, -17, 34], [14, 33, 34, 57], [25, 36, 57, 73], [37, 46, 52, 72], [36, 46, 75, 111], [-32, -19, 114, 143], [-30, -17, 11.5, 23], [-29, -14, -76, -67.5], [30, 38, -118.5, -105]];
export async function earth(g, { lat, lon }, { tell = () => {}, pixels = bitmap } = {}) {
  const F = frame(lat, lon), half = N / 2 * CELL, wrapped = (x, z) => ((x % 2 ** z) + 2 ** z) % 2 ** z;
  // ---- what has to come
  const plan = await (await get(MAP)).json(), url = plan.tiles[0], tile = async (z, x, y, want) => { const r = await get(url.replace('{z}', z).replace('{x}', wrapped(x, z)).replace('{y}', y)); return r ? layers(new Uint8Array(await r.arrayBuffer()), want) : {}; };
  let a = 0, b = 0, c = 0; const say = () => tell('지형과 건물 받는 중', .55 * (a * .35 + b * .2 + c * .45));
  // Towards the poles the tiles cover less and less, so larger ones do.
  const small = Math.round(Math.log2(Math.cos(lat * RAD))), zh = clamp(12 + Math.min(0, small + (Math.abs(lat) > 58 ? 0 : 1)), 8, 12), zm = clamp(11 + Math.min(0, small + 1), 8, 11), reach = Math.min(REACH, 4 * 40075000 * Math.cos(lat * RAD) / 16384), hs = F.range(half + 60, zh), ms = F.range(half, zm), bs = F.range(reach, 14);
  const [H, M, B] = await Promise.all([
    all(hs, async ([x, y]) => { const r = await get(HEIGHTS(zh, wrapped(x, zh), y)); return r ? calm(await pixels(await r.blob())) : null; }, k => { a = k; say(); }),
    all(ms, ([x, y]) => tile(zm, x, y, ['aeroway', 'water', 'landuse', 'landcover', 'place', 'mountain_peak']), k => { b = k; say(); }),
    all(bs, ([x, y]) => tile(14, x, y, ['building', 'transportation', 'landuse', 'landcover']), k => { c = k; say(); }),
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
  { const w = paint(ms, zm, kind('landcover', 'wood')), to = new Uint8Array(g.memory.buffer, g.at(58), 1024 * 1024); for (let j = 0; j < 1024; j++) for (let i = 0; i < 1024; i++) { const k = (j * 2 * N + i * 2) * 4; to[j * 1024 + i] = (w[k] + w[k + 4] + w[k + N * 4] + w[k + N * 4 + 4]) >> 2; } await breathe(); }
  const sand = paint(ms, zm, kind('landcover', 'sand', 'rock')), green = paint(ms, zm, kind('landcover', 'wood', 'grass', 'farmland', 'wetland')); await breathe();

  // ---- runways: lines that the edges of tiles have cut are joined again
  let strips = []; M.forEach((m, k) => { for (const f of m.aeroway ?? []) if (f.about.class === 'runway' && f.type === 2) for (const r of f.parts) { const a = F.back(ms[k][0] + r[0], ms[k][1] + r[1], zm), b = F.back(ms[k][0] + r.at(-2), ms[k][1] + r.at(-1), zm), l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l > 40) strips.push({ a, b, l }); } });
  strips.sort((p, q) => q.l - p.l);
  for (let i = 0; i < strips.length; i++) for (let again = true; again;) { again = false; const p = strips[i], u = [(p.b[0] - p.a[0]) / p.l, (p.b[1] - p.a[1]) / p.l], on = e => (e[0] - p.a[0]) * u[0] + (e[1] - p.a[1]) * u[1], off = e => Math.abs((e[1] - p.a[1]) * u[0] - (e[0] - p.a[0]) * u[1]); for (let j = i + 1; j < strips.length; j++) { const q = strips[j]; if (off(q.a) > 26 || off(q.b) > 26) continue; const t = [on(q.a), on(q.b)], lo = Math.min(...t), hi = Math.max(...t); if (lo > p.l + 130 || hi < -130) continue; const s = Math.min(0, lo), e = Math.max(p.l, hi), at = d => [p.a[0] + u[0] * d, p.a[1] + u[1] * d]; strips[i] = { a: at(s), b: at(e), l: e - s }; strips.splice(j, 1); again = true; break; } }
  const field = strips.filter(q => q.l > 650 && [q.a, q.b].every(e => Math.max(Math.abs(e[0]), Math.abs(e[1])) < 21600)).map(q => ({ x: (q.a[0] + q.b[0]) / 2, z: (q.a[1] + q.b[1]) / 2, half: Math.min(q.l, 5600) / 2, s: (q.b[0] - q.a[0]) / q.l, c: -(q.b[1] - q.a[1]) / q.l })).map(q => ({ ...q, score: Math.min(q.half * 2, 2600) - Math.hypot(q.x, q.z) * .06 })).sort((p, q) => q.score - p.score).slice(0, 8);
  // Along the runway and across it, as `within` in src/shade.rs has it.
  const beside = (q, x, z) => [Math.abs((x - q.x) * q.s - (z - q.z) * q.c), Math.abs((x - q.x) * q.c + (z - q.z) * q.s)];

  // The great iron tower of Paris is all holes, so it is built apart and what the map has of it left out.
  const iron = [(2.29448 - lon) * 111320 * Math.cos(lat * RAD), (lat - 48.85826) * 110940], paris = Math.max(Math.abs(iron[0]), Math.abs(iron[1])) < REACH - 200;

  // ---- houses, each with its own outline. Of those that are drawn in parts only the parts count
  let plots = [], seen = 0;
  for (let k = 0; k < bs.length; k++) {
    const [tx, ty] = bs[k];
    for (const f of B[k].building ?? []) {
      if (f.type !== 3) continue; if (f.about.hide_3d === true || f.about.hide_3d === 'true') continue; const tall = Number(f.about.render_height) || 0, base = Number(f.about.render_min_height) || 0, color = ink(f.about.colour); if (tall - base < 1.5) continue; let sign = 0;
      for (const r of f.parts) {
        if (r.length < 6) continue; const way = Math.sign(area(r)); sign ||= way; if (way !== sign) continue; // a yard
        let cx = 0, cy = 0; for (let i = 0; i < r.length; i += 2) { cx += r[i]; cy += r[i + 1]; } cx /= r.length / 2; cy /= r.length / 2; if (cx < 0 || cy < 0 || cx >= 1 || cy >= 1) continue;
        const m = new Array(r.length); for (let i = 0; i < r.length; i += 2) [m[i], m[i + 1]] = F.back(tx + r[i], ty + r[i + 1], 14);
        const q = box(m); if (!q || paris && Math.hypot(q.x - iron[0], q.z - iron[1]) < 85 || Math.abs(q.x) > REACH - 20 || Math.abs(q.z) > REACH - 20 || field.some(e => { const [a, b] = beside(e, q.x, q.z), r = Math.hypot(q.hx, q.hz); return a < e.half + 350 + r && b < 75 + r; })) continue; seen++;
        q.base = base; q.ink = color; q.ring = m;
        // Five metres is what the tiles say of a house whose height nobody has entered.
        q.known = tall > 2 && tall !== 5; q.high = clamp(tall, 3, 840); plots.push(q);
      }
    }
    if (k % 6 === 5) { tell('건물 줄이는 중', .58 + .10 * k / bs.length); await breathe(); }
  }
  plots = husks(plots); const great = towers(plots, lat, lon, REACH); plots = great.plots; guess(plots, lat, lon); tell('건물 줄이는 중', .68); await breathe();
  // Not all of them fit. The large ones stay as they are, and small neighbors become one.
  const most = g.span(39) - DECKS, rank = q => q.area * (q.high + 4) / (1 + ((q.x * q.x + q.z * q.z) / 7e6) ** 1.5) * (q.base > 0 ? 9 : 1); let list = plots;
  if (plots.length > most) {
    plots.sort((a, b) => rank(b) - rank(a)); const keep = Math.floor(most * .80), cells = new Map();
    for (const q of plots.slice(keep)) { const id = Math.floor(q.x / 52) * 4096 + Math.floor(q.z / 52), e = cells.get(id); if (!e) cells.set(id, { ...q, n: q.area, sx: q.x * q.area, sz: q.z * q.area, sh: q.high * q.area, big: q.area }); else { e.n += q.area; e.sx += q.x * q.area; e.sz += q.z * q.area; e.sh += q.high * q.area; if (q.area > e.big) Object.assign(e, { big: q.area, c: q.c, s: q.s, hx: q.hx, hz: q.hz, ink: q.ink }); } }
    const joined = [...cells.values()].map(e => { const k = Math.sqrt(Math.min(e.n, 1500) / (4 * e.hx * e.hz)); return { ...e, ring: null, base: 0, x: e.sx / e.n, z: e.sz / e.n, high: e.sh / e.n, area: e.n, hx: clamp(e.hx * k, 3, 26), hz: clamp(e.hz * k, 3, 26) }; }).sort((a, b) => rank(b) - rank(a));
    list = plots.slice(0, keep).concat(joined.slice(0, most - keep));
  }
  // Where houses stand there is a town, even when the map does not say so.
  const near = new Float32Array(299 * 299); for (const q of plots) { const i = Math.floor((q.x + REACH) / 48), j = Math.floor((q.z + REACH) / 48); if (i >= 0 && j >= 0 && i < 299 && j < 299) near[j * 299 + i] += q.area / 2304; }
  // Streets and yards between them belong to it too.
  for (const [a, b] of [[1, 299], [299, 1]]) for (let j = 0; j < 299; j++) { const l = new Float32Array(299); for (let i = 0; i < 299; i++) l[i] = near[j * b + i * a]; for (let i = 0; i < 299; i++) { let s = 0; for (let d = -2; d <= 2; d++) s += l[clamp(i + d, 0, 298)]; near[j * b + i * a] = s / 5; } }

  // Bare ground in the middle of a town is no field.
  const wide = new Float32Array(60 * 60); for (let j = 0; j < 299; j++) for (let i = 0; i < 299; i++) wide[Math.floor(j / 5) * 60 + Math.floor(i / 5)] += Math.min(near[j * 299 + i], 1) / 25; const soft = wide.map((_, k) => { let s = 0, n = 0; for (let b = -2; b <= 2; b++) for (let a = -2; a <= 2; a++) { const i = k % 60 + a, j = Math.floor(k / 60) + b; if (i >= 0 && j >= 0 && i < 60 && j < 60) { s += wide[j * 60 + i]; n++; } } return s / n; });
  const over = bridges(B, bs, F, g.span(56)); await streets(g, B, bs, F, over.flying, (x, z) => soft[clamp(Math.floor((z + REACH) / 240), 0, 59) * 60 + clamp(Math.floor((x + REACH) / 240), 0, 59)] > .05, tell);

  // ---- heights
  const T = new Map(hs.map(([x, y], k) => [x * 65536 + y, H[k]])), at = (px, py) => { const t = T.get((px >> 8) * 65536 + (py >> 8)); if (!t) return 0; const k = ((py & 255) * 256 + (px & 255)) * 4; return t[k] * 256 + t[k + 1] + t[k + 2] / 256 - 32768; };
  const h = new Float32Array(N * N), cols = new Float64Array(N); for (let i = 0; i < N; i++) cols[i] = F.tile((i - N / 2) * CELL, 0, zh)[0] * 256 - .5;
  for (let j = 0; j < N; j++) { const v = F.tile(0, (j - N / 2) * CELL, zh)[1] * 256 - .5, y = Math.floor(v), fy = v - y; for (let i = 0; i < N; i++) { const x = Math.floor(cols[i]), fx = cols[i] - x; h[j * N + i] = (at(x, y) * (1 - fx) + at(x + 1, y) * fx) * (1 - fy) + (at(x, y + 1) * (1 - fx) + at(x + 1, y + 1) * fx) * fy; } if (j % 256 === 255) { tell('지형 만드는 중', .68 + .07 * j / N); await breathe(); } }
  // A narrow peak on level ground is no hill but a wrong point or a tower, and goes. A hill goes on falling further out.
  for (const [R, least] of [[5, 16], [9, 30]]) { const round = r => Array.from({ length: 16 }, (_, k) => Math.round(r * Math.sin(k * Math.PI / 8)) * N + Math.round(r * Math.cos(k * Math.PI / 8))), ring = round(R), wide = round(R * 1.7), M = Math.ceil(R * 1.7) + 1; for (let j = M; j < N - M; j++) for (let i = M; i < N - M; i++) { const k = j * N + i, y = h[k]; if (y - h[k + R] < least || y - h[k - R] < least || y - h[k + R * N] < least || y - h[k - R * N] < least) continue; let lo = 1e9, hi = -1e9, near = 0, far = 0; for (const o of ring) { const v = h[k + o]; near += v / 16; if (v < lo) lo = v; if (v > hi) hi = v; } if (y - hi < least || hi - lo > Math.max(26, .5 * (y - hi))) continue; for (const o of wide) far += h[k + o] / 16; if (near - far > .22 * (y - near)) continue; for (let b = 1 - R; b < R; b++) for (let c = 1 - R; c < R; c++) if (b * b + c * c < R * R) h[k + b * N + c] = Math.min(h[k + b * N + c], hi); } }
  // The heights were taken from above, so that high houses are hills in them. Around those the ground is cut down to what lies about it, though by no more than they are high, and less by slim ones.
  { const S = Math.ceil(REACH / CELL) + 14, W = 2 * S, o = N / 2 - S, near = new Float32Array(W * W), R = 10; for (const q of plots) { if (q.high < 26 || q.base > 0) continue; const r = (Math.hypot(q.hx, q.hz) + 55) / CELL, x = q.x / CELL + S, z = q.z / CELL + S; for (let j = Math.max(0, Math.ceil(z - r)); j <= Math.min(W - 1, z + r); j++) for (let i = Math.max(0, Math.ceil(x - r)); i <= Math.min(W - 1, x + r); i++) near[j * W + i] = Math.max(near[j * W + i], q.high * Math.min(1, Math.min(q.hx, q.hz) / 28)); }
    // The least of R points to each side, for all at once: the least from the last mark on, and that up to the next one. `up` takes the most instead.
    const E = 2 * R + 1, P = W + 2 * R, l = new Float32Array(P), f = new Float32Array(P), e = new Float32Array(P), run = (a, step, line, up) => { const q = up ? -1 : 1; for (let n = 0; n < W; n++) { l.fill(1e9); for (let i = 0, k = n * line; i < W; i++, k += step) l[i + R] = a[k] * q; for (let i = 0; i < P; i++) f[i] = i % E && f[i - 1] < l[i] ? f[i - 1] : l[i]; for (let i = P - 1; i >= 0; i--) e[i] = i < P - 1 && (i + 1) % E && e[i + 1] < l[i] ? e[i + 1] : l[i]; for (let i = 0, k = n * line; i < W; i++, k += step) a[k] = (e[i] < f[i + 2 * R] ? e[i] : f[i + 2 * R]) * q; } };
    const was = new Float32Array(W * W); for (let j = 0; j < W; j++) for (let i = 0; i < W; i++) was[j * W + i] = h[(j + o) * N + i + o]; const a = was.slice(); run(a, 1, W); run(a, W, 1); run(a, 1, W, true); run(a, W, 1, true);
    for (let j = 1; j < W - 1; j++) for (let i = 1; i < W - 1; i++) { const k = j * W + i; let s = 0, m = 0; for (let b = -1; b <= 1; b++) for (let c = -1; c <= 1; c++) { const v = near[k + b * W + c]; if (v) { s++; m = Math.max(m, v); } } if (s) h[(j + o) * N + i + o] = was[k] - Math.min(Math.max(0, was[k] - a[k] - 1.5), m * 1.1 + 4) * s / 9; } }
  await breathe();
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
  // ---- bridges: where each point of them is and how high
  const lines = [], later = []; for (const { p, wide, rail, long } of over.list) {
    if (p.some(e => Math.max(Math.abs(e[0]), Math.abs(e[1])) > REACH - 40) && long < 300) continue; const at = []; let d = 0; for (let i = 1; i < p.length; i++) { const l = Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]), m = Math.max(1, Math.ceil(l / 55)); for (let k = i === 1 ? 0 : 1; k <= m; k++) at.push([p[i - 1][0] + (p[i][0] - p[i - 1][0]) * k / m, p[i - 1][1] + (p[i][1] - p[i - 1][1]) * k / m, d + l * k / m]); d += l; }
    const g0 = ground(...at[0]), g1 = ground(...at.at(-1)), wet = at.some(e => ground(e[0], e[1]) < 0), high = wet ? Math.min(19, 7 + long * .012) : Math.min(7.5, 3 + long * .02), slope = wet ? .05 : .065, y0 = g0 < 0 ? high + 4 : g0 + .6, y1 = g1 < 0 ? high + 4 : g1 + .6;
    for (const e of at) { const s = e[2] / d, lift = Math.min(g0 < 0 ? high : e[2] * slope, g1 < 0 ? high : (d - e[2]) * slope, high); e[3] = Math.max(y0 + (y1 - y0) * s + (g0 < 0 && s < .5 || g1 < 0 && s > .5 ? 0 : lift), ground(e[0], e[1]) + .8); }
    lines.push({ at, wide, rail, long, wet });
  }
  // The great ones hang from their towers, and stand on no piers.
  const works = [...spans(lines, list, lat, lon, ground, REACH, (...q) => later.push(q)), ...great.list.map(t => tower(t, ground, (...q) => later.push(q)))].slice(0, g.span(61)); works.forEach((q, k) => new Float32Array(g.memory.buffer, g.at(60) + k * 96, 24).set(q)); new Uint32Array(g.memory.buffer, g.at(62), 1)[0] = works.length;
  const STEP = 11, out = new Float32Array(g.memory.buffer, g.at(38), g.span(39) * STEP), whole = new Uint32Array(g.memory.buffer, g.at(38), g.span(39) * STEP), rings = new Float32Array(g.memory.buffer, g.at(53), g.span(54) * 2); let n = 0, used = 0, spent = 0;
  for (const q of list) { const foot = ground(q.x, q.z); let least = foot; for (const [a, b] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) least = Math.min(least, ground(q.x + a * q.hx * q.c - b * q.hz * q.s, q.z + a * q.hx * q.s + b * q.hz * q.c)); if (q.gone || foot < 0 && !(q.known && q.high > 9)) continue; const base = Math.max(foot, 1); least = Math.max(least, -9);
    // What is nearly a box is one. The rest keeps its corners, as long as there is room for them.
    const p = q.ring && outline(q.ring, clamp(Math.hypot(q.x, q.z) / 2200, 1.1, 3)), own = p && p.length > 2 && spent < FACES - 90000 && used + p.length <= rings.length / 2 && !(p.length === 4 && q.area > .94 * 4 * q.hx * q.hz), k = own ? 1 : q.ring ? Math.sqrt(clamp(q.area / (4 * q.hx * q.hz), .3, 1)) : 1;
    // The card holds only so many triangles.
    spent += own ? 3 * p.length + 6 : 18; if (spent > FACES) break;
    out.set([q.x, q.z, q.hx * k, q.hz * k, q.c, q.s, q.base > 3 ? base + q.base : least - 6, base + q.high], n * STEP); whole.set([used, own ? p.length : 0, q.ink ? q.ink | (FLATS.includes(q.ink) ? 1 << 24 : 0) : 0], n * STEP + 8); if (own) for (const [x, z] of p) rings.set([x, z], used++ * 2); n++; }


  // ---- decks of the bridges: from where to where, and how wide. Each stretch is a box to run into, with a pier here and there
  const deck = new Float32Array(g.memory.buffer, g.at(55), g.span(56) * 8); let nd = 0; const block = (x, z, hx, hz, c, s, lo, hi) => { if (n >= g.span(39)) return; out.set([x, z, hx, hz, c, s, lo, hi], n * STEP); whole.set([0xffffffff, 0, 0], n * STEP + 8); n++; };
  for (const q of later) block(...q);
  for (const { at, wide, rail, wet, drop } of lines) {
    if (drop) continue;
    for (let i = 1; i < at.length && nd < g.span(56); i++) { const [a, b] = [at[i - 1], at[i]], l = Math.hypot(b[0] - a[0], b[1] - a[1]); if (l < 1 || Math.max(Math.abs(a[0]), Math.abs(a[1]), Math.abs(b[0]), Math.abs(b[1])) > REACH - 30) continue; const c = (b[0] - a[0]) / l, s = (b[1] - a[1]) / l, foot = ground(b[0], b[1]), y = (a[3] + b[3]) / 2, pier = !b.free && b[3] - foot > 6 && (i % (wet ? 2 : 1) === 0 || l > 40);
      deck.set([a[0], a[1], a[3], b[0], b[1], b[3], rail ? -wide : wide, pier ? Math.max(foot, -14) - 3 : b.of >= 0 ? 2e4 + b.of : 1e4], nd++ * 8); if (y - Math.max(ground((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), 0) > 4) block((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, l / 2 + .5, wide / 2, c, s, Math.min(a[3], b[3]) - 2, Math.max(a[3], b[3]) + 1); if (pier) block(b[0], b[1], 1.6, wide * .34, c, s, foot - 6, b[3] - 2); }
  }
  new Uint32Array(g.memory.buffer, g.at(59), 1)[0] = nd;
  if (paris) { const y = ground(...iron), c = Math.SQRT1_2, at = (hx, lo, hi, a = 0, b = 0) => block(iron[0] + a * c - b * c, iron[1] + a * c + b * c, hx, hx, c, c, y + lo, y + hi); for (const [a, b] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) at(13, -5, 58, a * 44, b * 44); at(33, 56, 63); for (const [a, b] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) at(8, 60, 116, a * 20, b * 20); at(19, 114, 121); at(8, 118, 280); at(3, 280, 330); whole.set([0xfffffffe], (n - 1) * STEP + 8); }

  // ---- names: peaks and towns, not too close to each other
  const names = []; M.forEach((m, k) => { for (const f of [...m.place ?? [], ...m.mountain_peak ?? []]) { if (f.type !== 1) continue; const [x, z] = F.back(ms[k][0] + f.parts[0][0], ms[k][1] + f.parts[0][1], zm), s = f.about['name:ko'] ?? f.about['name:en'] ?? f.about['name:latin'] ?? f.about.name, ele = f.about.ele; if (!s || Math.max(Math.abs(x), Math.abs(z)) > 21500 || ground(x, z) < 0) continue; const order = { city: 0, town: 2, suburb: 3, borough: 3, village: 4, quarter: 5, neighbourhood: 6 }[f.about.class] ?? (ele !== undefined ? 2.6 - Math.min(1.5, ele / 2000) : 7); if (order < 7) names.push({ s, x: x / 1000, z: z / 1000, order: order + (f.about.rank ?? 10) * .04 }); } });
  names.sort((a, b) => a.order - b.order); const spots = []; for (const q of names) if (spots.length < 16 && spots.every(e => e.s !== q.s && Math.hypot(e.x - q.x, e.z - q.z) > 3.2)) spots.push(q);
  // How far down snow lies here, and whether it is a desert.
  const SNOW = [[0, 5000], [18, 5300], [28, 5000], [34, 3100], [46, 2650], [60, 1300], [70, 300], [80, -500], [91, -500]], up = Math.abs(lat), at_ = SNOW.findIndex(q => q[0] > up), [s0, s1] = [SNOW[at_ - 1], SNOW[at_]], line = lat < -62 ? -700 : s0[1] + (s1[1] - s0[1]) * (up - s0[0]) / (s1[0] - s0[0]), cold = clamp(1400 - (line - down) * tight, -4000, 1700), arid = Math.max(clamp((dry / Math.max(1, dry + lush) - .35) * 2, 0, 1), DESERTS.some(([a, b, c, d]) => lat > a && lat < b && lon > c && lon < d) ? clamp(1.25 - 2.2 * lush / Math.max(1, N * N - wet), 0, 1) : 0);
  const seed = 1e6 + (Math.round((lat + 90) * 1e3) * 7919 + Math.round((lon + 180) * 1e3)) % 9e8;
  g.call('real', n, cold, arid * 1000, seed);
  const chart = new Float32Array(g.memory.buffer, g.at(23), 300); spots.forEach((q, k) => chart.set([q.x, q.z, 1.5], 170 + k * 3));
  // One starts towards the lower land.
  field.forEach((q, k) => { const rise = w => { let m = -1e9; for (let d = 300; d < 7000; d += 100) m = Math.max(m, (ground(clamp(q.x + w * q.s * (q.half + d), -24000, 24000), clamp(q.z - w * q.c * (q.half + d), -24000, 24000)) - q.level) / (d + 600)); return m; }, w = rise(1) <= rise(-1) ? 1 : -1; chart.set([q.x / 1000, q.z / 1000, Math.atan2(q.s * w, q.c * w), q.half / 1000, .075, 0, q.level], 114 + k * 7); });
  return { works, names: spots.map(q => q.s), houses: n, runways: field.length, seen, top: Math.round(top), down: Math.round(down), tight, cold, arid };
}
