// A map of the world to point at: drawn from the same open tiles as the land, moved and zoomed by mouse or fingers.
import { layers, CREDIT } from './real.js';
const $ = i => document.getElementById(i), RAD = Math.PI / 180, clamp = (v, a, b) => Math.max(a, Math.min(b, v)), MOST = 84;
const X = lon => (lon + 180) / 360, Y = lat => (1 - Math.asinh(Math.tan(lat * RAD)) / Math.PI) / 2, LON = x => ((x % 1 + 1) % 1) * 360 - 180, LAT = y => Math.atan(Math.sinh(Math.PI * (1 - 2 * y))) / RAD;
export function makeGlobe({ go }) {
  const box = $('globe'), c = box.querySelector('canvas'), q = c.getContext('2d'), tiles = new Map(); let url = null, at = [X(127), Y(30)], zoom = 2, mark = null, asked = false;
  const wide = () => 512 * 2 ** zoom, least = () => Math.log2(Math.max(c.clientHeight, 200) / 512), hold = () => { zoom = clamp(zoom, least(), 11.5); const h = c.clientHeight / 2 / wide(); at = [(at[0] % 1 + 1) % 1, clamp(at[1], h, 1 - h)]; };
  function redraw() { if (asked) return; asked = true; requestAnimationFrame(() => { asked = false; if (box.open) draw(); }); }
  async function fetchTile(z, x, y, key) {
    const t = { names: [], picture: null }; tiles.set(key, t);
    try {
      url ??= (await (await fetch('https://tiles.openfreemap.org/planet', { credentials: 'omit', referrerPolicy: 'no-referrer' })).json()).tiles[0]; const r = await fetch(url.replace('{z}', z).replace('{x}', x).replace('{y}', y), { credentials: 'omit', referrerPolicy: 'no-referrer' }); if (!r.ok && r.status !== 404) throw new Error(r.status); const l = r.ok ? layers(new Uint8Array(await r.arrayBuffer()), ['water', 'boundary', 'place', 'landcover', 'aeroway']) : {}, S = 512, cv = new OffscreenCanvas(S, S), g = cv.getContext('2d');
      const path = f => { g.beginPath(); for (const p of f.parts) for (let i = 0; i < p.length; i += 2) g[i ? 'lineTo' : 'moveTo'](p[i] * S, p[i + 1] * S); }; g.fillStyle = '#3d4a3a'; g.fillRect(0, 0, S, S);
      for (const f of l.landcover ?? []) { const k = { ice: '#c9d3da', wood: '#34432f', sand: '#76694a', rock: '#55544c' }[f.about.class]; if (k && f.type === 3) { g.fillStyle = k; path(f); g.fill('evenodd'); } } g.fillStyle = '#12273a'; for (const f of l.water ?? []) if (f.type === 3) { path(f); g.fill('evenodd'); }
      for (const f of l.boundary ?? []) if (f.type === 2 && f.about.admin_level <= (z > 4 ? 4 : 2) && !f.about.maritime) { g.strokeStyle = f.about.admin_level <= 2 ? 'rgba(243,241,234,.55)' : 'rgba(243,241,234,.22)'; g.lineWidth = 1.2; path(f); g.stroke(); } g.strokeStyle = '#ffd27a'; g.lineWidth = 3; for (const f of l.aeroway ?? []) if (f.about.class === 'runway' && f.type === 2) { path(f); g.stroke(); }
      for (const f of l.place ?? []) { const s = f.about['name:ko'] ?? f.about['name:en'] ?? f.about['name:latin'] ?? f.about.name, o = { country: 0, city: 2, town: 4, island: 4, village: 6 }[f.about.class]; if (s && o !== undefined && f.type === 1) t.names.push({ s, x: (x + f.parts[0][0]) / 2 ** z, y: (y + f.parts[0][1]) / 2 ** z, o: o + (f.about.rank ?? 9) * .1 }); }
      t.picture = cv; $('globe-name').classList.remove('bad');
    } catch { tiles.delete(key); if (!t.picture) { $('globe-name').textContent = '지도를 받지 못했습니다'; $('globe-name').classList.add('bad'); } return; } redraw();
  }
  function draw() {
    const d = Math.min(devicePixelRatio || 1, 2), w = c.clientWidth, h = c.clientHeight; if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) { c.width = Math.round(w * d); c.height = Math.round(h * d); } hold(); q.setTransform(d, 0, 0, d, 0, 0); q.fillStyle = '#12273a'; q.fillRect(0, 0, w, h);
    const W = wide(), x0 = at[0] * W - w / 2, y0 = at[1] * W - h / 2, z = clamp(Math.round(zoom), 0, 11), n = 2 ** z, s = W / n, names = [];
    for (let j = Math.max(0, Math.floor(y0 / s)); j <= Math.min(n - 1, Math.floor((y0 + h) / s)); j++) for (let i = Math.floor(x0 / s); i <= Math.floor((x0 + w) / s); i++) {
      const e = (i % n + n) % n, key = `${z}/${e}/${j}`, t = tiles.get(key); if (!t) fetchTile(z, e, j, key); const X0 = i * s - x0, Y0 = j * s - y0;
      if (t?.picture) { q.drawImage(t.picture, X0, Y0, s + .6, s + .6); for (const a of t.names) names.push({ ...a, px: a.x * W + (i - e) * s - x0, py: a.y * W - y0 }); }
      // Until it is there, a part of a larger one.
      else for (let u = 1; u <= z; u++) { const k = 2 ** u, p = tiles.get(`${z - u}/${Math.floor(e / k)}/${Math.floor(j / k)}`); if (p?.picture) { q.drawImage(p.picture, e % k * 512 / k, j % k * 512 / k, 512 / k, 512 / k, X0, Y0, s + .6, s + .6); break; } }
    }
    q.textAlign = 'center'; q.lineJoin = 'round'; const used = []; for (const a of names.sort((a, b) => a.o - b.o)) { if (used.length > 34) break; q.font = `${a.o < 2 ? 700 : 500} ${a.o < 2 ? 14 : 12.5}px "IBM Plex Sans KR", sans-serif`; const l = q.measureText(a.s).width / 2 + 5; if (a.px < 0 || a.px > w || used.some(b => Math.abs(b.px - a.px) < l + b.l && Math.abs(b.py - a.py) < 18)) continue; used.push({ ...a, l }); q.lineWidth = 3; q.strokeStyle = 'rgba(6,11,16,.8)'; q.strokeText(a.s, a.px, a.py); q.fillStyle = a.o < 2 ? '#fff' : '#d8dcd4'; q.fillText(a.s, a.px, a.py); }
    if (mark) for (const k of [-1, 0, 1]) { const x = (X(mark.lon) + k) * W - x0, y = Y(mark.lat) * W - y0, r = 24.5 / 40075 / Math.cos(mark.lat * RAD) * W; if (x < -r - 20 || x > w + r + 20) continue; q.strokeStyle = '#ff6a2b'; q.lineWidth = 2; if (r > 9) q.strokeRect(x - r, y - r, r * 2, r * 2); q.beginPath(); q.arc(x, y, 5, 0, 7); q.fillStyle = '#ff6a2b'; q.fill(); q.strokeStyle = '#fff'; q.lineWidth = 1.5; q.stroke(); }
    if (tiles.size > 260) for (const k of [...tiles.keys()].slice(0, 100)) if (!k.startsWith(z + '/')) tiles.delete(k);
  }
  const tell = () => { $('globe-name').textContent = mark ? `${mark.lat.toFixed(4)}, ${mark.lon.toFixed(4)}` : ''; $('globe-go').disabled = !mark; };
  const spot = (x, y) => { const b = c.getBoundingClientRect(), W = wide(); return [at[0] + (x - b.x - b.width / 2) / W, at[1] + (y - b.y - b.height / 2) / W]; };
  const nearer = (by, x, y) => { const a = spot(x, y); zoom += by; hold(); const b = spot(x, y); at = [at[0] + a[0] - b[0], at[1] + a[1] - b[1]]; redraw(); };
  const middle = by => { const b = c.getBoundingClientRect(); nearer(by, b.x + b.width / 2, b.y + b.height / 2); };
  const down = new Map(); let moved = 0;
  c.addEventListener('pointerdown', e => { c.setPointerCapture(e.pointerId); if (!down.size) moved = 0; else moved = 99; down.set(e.pointerId, [e.clientX, e.clientY]); });
  c.addEventListener('pointermove', e => { const o = down.get(e.pointerId); if (!o) return; const p = [e.clientX, e.clientY], W = wide(); if (down.size === 1) { moved += Math.hypot(p[0] - o[0], p[1] - o[1]); if (moved > 6) at = [at[0] - (p[0] - o[0]) / W, at[1] - (p[1] - o[1]) / W]; } else { const t = [...down].find(([k]) => k !== e.pointerId)[1], a = Math.hypot(o[0] - t[0], o[1] - t[1]), b = Math.hypot(p[0] - t[0], p[1] - t[1]); nearer(Math.log2(Math.max(b, 8) / Math.max(a, 8)), (p[0] + t[0]) / 2, (p[1] + t[1]) / 2); } down.set(e.pointerId, p); redraw(); });
  c.addEventListener('pointerup', e => { if (down.delete(e.pointerId) && !down.size && moved <= 6) { const [x, y] = spot(e.clientX, e.clientY); mark = { lat: +clamp(LAT(clamp(y, 0, 1)), -MOST, MOST).toFixed(4), lon: +LON(x).toFixed(4) }; tell(); redraw(); } }); c.addEventListener('pointercancel', e => down.delete(e.pointerId));
  c.addEventListener('wheel', e => { e.preventDefault(); nearer(-clamp(e.deltaY, -160, 160) / 260, e.clientX, e.clientY); }, { passive: false });
  $('globe-in').onclick = () => middle(1); $('globe-out').onclick = () => middle(-1); $('globe-go').onclick = () => { box.close(); go(mark); }; box.querySelector('[data-close]').onclick = () => box.close(); $('globe-credit').textContent = CREDIT.split(' · Terrain')[0]; addEventListener('resize', redraw);
  return { open(where) { box.showModal(); if (where) { mark = { lat: where.lat, lon: where.lon }; at = [X(mark.lon), Y(mark.lat)]; zoom = 6; } tell(); redraw(); } };
}
